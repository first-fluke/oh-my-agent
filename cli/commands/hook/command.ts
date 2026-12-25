import type { Command } from "commander";
import { STANDALONE_HOOK_VENDORS } from "../../constants/standalone-hooks.js";
import { VENDORS } from "../../constants/vendors.js";
import pkg from "../../package.json";
import { runAction } from "../../utils/cli-framework.js";
import { extractSessionId, normalizeInput } from "./adapters.js";
import {
  BACKGROUND_UPDATE_COMMAND,
  detectCliVersionGap,
  maybeStartBackgroundCliUpdate,
  runBackgroundCliUpdate,
} from "./cli-version.js";
import { runBridgeHook, runHookDispatch } from "./dispatch.js";
import {
  shouldYieldToHostRegistration,
  shouldYieldToProject,
} from "./foreign-host.js";
import {
  PROBE_VENDORS,
  type ProbeVendor,
  renderProbeMatrix,
  renderProbeMatrixMarkdown,
  runHookProbe,
} from "./probe.js";
import type { HookRequest, Vendor } from "./types.js";

const PROBE_FORMATS = ["text", "md", "json"] as const;
type ProbeFormat = (typeof PROBE_FORMATS)[number];

function parseFormat(value: string | undefined): ProbeFormat {
  const normalized = (value ?? "text").trim().toLowerCase();
  if (!PROBE_FORMATS.includes(normalized as ProbeFormat)) {
    throw new Error(
      `invalid format: ${value}. Expected one of ${PROBE_FORMATS.join(", ")}`,
    );
  }
  return normalized as ProbeFormat;
}

function parseVendors(value: string | undefined): ProbeVendor[] | undefined {
  if (!value) return undefined;
  const requested = value
    .split(",")
    .map((vendor) => vendor.trim().toLowerCase())
    .filter(Boolean);
  const invalid = requested.filter(
    (vendor) => !PROBE_VENDORS.includes(vendor as ProbeVendor),
  );
  if (invalid.length > 0) {
    throw new Error(
      `unknown vendor(s): ${invalid.join(", ")}. Valid: ${PROBE_VENDORS.join(", ")}`,
    );
  }
  return requested as ProbeVendor[];
}

// Vendors write the hook payload and close stdin immediately; if the write end
// of the pipe is held open (observed with Codex UserPromptSubmit spawns), an
// unbounded read blocks until the vendor's hook timeout kills the process.
// Fail-open: after this budget, dispatch with whatever has been received.
const STDIN_READ_TIMEOUT_MS = 2_000;

async function readAllStdin(): Promise<string> {
  if (process.stdin.isTTY) return "";
  return new Promise((resolve) => {
    const chunks: Buffer[] = [];
    let settled = false;
    const finish = () => {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      process.stdin.pause();
      resolve(Buffer.concat(chunks).toString("utf-8"));
    };
    const timer = setTimeout(finish, STDIN_READ_TIMEOUT_MS);
    process.stdin.on("data", (chunk: Buffer) => chunks.push(chunk));
    process.stdin.on("end", finish);
    process.stdin.on("error", finish);
  });
}

export function registerHook(program: Command): void {
  program
    .command("hook:script")
    .description(
      "Run one installed hook handler through the CLI memory adapter",
    )
    .requiredOption("--vendor <v>", "Standalone hook vendor")
    .requiredOption("--script <name>", "Installed hook handler filename")
    .action(
      runAction(async (options) => {
        const { runStandaloneHookScript } = await import("./standalone.js");
        const vendor = String(options.vendor).trim().toLowerCase() as Vendor;
        try {
          const rawStdin = await readAllStdin();
          const response = await runStandaloneHookScript({
            vendor,
            script: String(options.script),
            rawStdin,
            cwd: process.cwd(),
            sid: extractSessionId(vendor, rawStdin),
          });
          if (response.output) process.stdout.write(response.output);
        } catch {
          process.stderr.write("oma hook script: handler failed (fail-open)\n");
        }
      }),
    );
  // ---------------------------------------------------------------------------
  // oma hook — canonical ABI for vendor hook dispatch (design 019).
  // Each vendor hook event invokes: oma hook run --vendor <v> --event <e> [--matcher <m>]
  // stdin = vendor raw payload; stdout = vendor dialect or empty; exit always 0.
  // ---------------------------------------------------------------------------
  program
    .command("hook")
    .description(
      "Dispatch a vendor hook event through the centralised oma hook router",
    )
    .requiredOption(
      "--vendor <v>",
      `Vendor identity (one of: ${VENDORS.join(", ")})`,
    )
    .requiredOption(
      "--event <e>",
      "Native hook event name from the vendor registration",
    )
    .option(
      "--matcher <m>",
      "Optional tool name / matcher forwarded from the hook registration",
    )
    .option(
      "--raw",
      "Print the handler result as JSON, for the pi, opencode, kilo and commandcode bridges",
    )
    .action(
      runAction(async (options) => {
        const vendorRaw = (options.vendor as string).trim().toLowerCase();
        const nativeEvent = (options.event as string).trim();

        const bridge = STANDALONE_HOOK_VENDORS.find((v) => v === vendorRaw);
        if (options.raw && bridge) {
          const rawStdin = await readAllStdin();
          const { output } = await runBridgeHook({
            vendor: bridge,
            nativeEvent,
            rawStdin,
            cwd: process.cwd(),
            sid: extractSessionId(vendorRaw as Vendor, rawStdin),
          });
          process.stdout.write(output);
          return;
        }

        // Validate --vendor against the VENDORS whitelist.
        if (!VENDORS.includes(vendorRaw as (typeof VENDORS)[number])) {
          process.stderr.write(
            `oma hook: unknown vendor "${vendorRaw}". Valid: ${VENDORS.join(", ")}\n`,
          );
          // fail-open: exit 0, write nothing to stdout
          return;
        }

        const vendor = vendorRaw as Vendor;

        let rawStdin = "";
        try {
          rawStdin = await readAllStdin();
        } catch {
          // fail-open: proceed with empty stdin
        }

        const cwd = process.cwd();

        // Grok and Cursor also load other vendors' hook files; when the host
        // has its own oma registration, that one handles this event.
        if (shouldYieldToHostRegistration({ vendor, rawStdin, cwd })) {
          return;
        }

        const sid = extractSessionId(vendor, rawStdin);

        // Resolve the root from the payload cwd first, as runHookDispatch
        // does, so every check reads the same project when a vendor reports
        // its project directory only in the payload or its env.
        const payloadCwd =
          normalizeInput(vendor, nativeEvent, rawStdin)?.cwd || cwd;

        // The project install of this vendor handles the event.
        if (shouldYieldToProject(vendor, payloadCwd)) return;

        // The routing tables are embedded in this CLI, so a CLI older than
        // the project skips what the project expects. One file read; the
        // updater loads only when the CLI is older, and is never awaited.
        const cliVersionGap = detectCliVersionGap({
          cwd: payloadCwd,
          cliVersion: pkg.version,
        });
        const cliUpdateStarted =
          cliVersionGap !== null &&
          (await maybeStartBackgroundCliUpdate(cliVersionGap)) === "started";

        const req: HookRequest = {
          vendor,
          nativeEvent,
          rawStdin,
          cwd,
          sid,
          ...(cliVersionGap ? { cliVersionGap, cliUpdateStarted } : {}),
        };

        try {
          const response = await runHookDispatch(req);
          if (response.output) {
            process.stdout.write(response.output);
          }
        } catch {
          // fail-open: any error → write nothing to stdout, warn to stderr.
          // A legitimate block result is NOT an error — it returns normally.
          process.stderr.write(
            `oma hook: dispatch error for vendor=${vendor} event=${nativeEvent} (fail-open)\n`,
          );
        }
        // Always exit 0 (process.exitCode default is 0).
      }),
    );

  // Internal: the detached child `oma hook` starts when the CLI is older than
  // the project. Runs only the CLI self-update, never the asset update.
  program
    // The parser still knows one colon name; the command surface answers to
    // `hook cli-update`, the words the child runs.
    .command(BACKGROUND_UPDATE_COMMAND.join(":"), { hidden: true })
    .description("Internal: background CLI self-update started by oma hook")
    .requiredOption("--project <dir>", "Project root that requested it")
    .action(
      runAction(async (options) => {
        await runBackgroundCliUpdate(String(options.project), pkg.version);
      }),
    );

  program
    .command("hook:probe")
    .description("Probe per-vendor L1 hook compatibility and print a matrix")
    .option(
      "--vendor <list>",
      `Comma-separated vendors (default: ${PROBE_VENDORS.join(",")})`,
    )
    .option("--format <fmt>", "Output format: text | md | json", "text")
    .option("--hooks-dir <dir>", "Override the .agents/hooks/core directory")
    .action(
      runAction(async (options) => {
        const format = parseFormat(options.format as string | undefined);
        const matrix = await runHookProbe({
          vendors: parseVendors(options.vendor as string | undefined),
          hooksDir: options.hooksDir as string | undefined,
        });

        if (format === "json") {
          console.log(JSON.stringify(matrix, null, 2));
        } else if (format === "md") {
          console.log(renderProbeMatrixMarkdown(matrix));
        } else {
          console.log(renderProbeMatrix(matrix));
        }

        if (matrix.results.some((result) => result.status === "failed")) {
          process.exitCode = 1;
        }
      }),
    );
}
