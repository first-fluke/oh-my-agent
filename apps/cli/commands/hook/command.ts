import type { Command } from "commander";
import { VENDORS } from "../../constants/vendors.js";
import pkg from "../../package.json";
import { runAction } from "../../utils/cli-framework.js";
import {
  BACKGROUND_UPDATE_COMMAND,
  runBackgroundCliUpdate,
} from "./cli-version.js";
import {
  PROBE_VENDORS,
  type ProbeVendor,
  renderProbeMatrix,
  renderProbeMatrixMarkdown,
  runHookProbe,
} from "./probe.js";
import { runHook, runHookScript } from "./run.js";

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
        await runHookScript({
          vendor: options.vendor as string,
          script: options.script as string,
        });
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
    .option("--background", "Run the host's background shell check")
    .option(
      "--raw",
      "Print the handler result as JSON, for the pi, opencode, kilo and commandcode bridges",
    )
    .action(
      runAction(async (options) => {
        await runHook({
          vendor: options.vendor as string,
          event: options.event as string,
          raw: options.raw === true,
          background: options.background === true,
        });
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
