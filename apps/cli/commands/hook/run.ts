// `oma hook run` without its command line: what a host's hook does. It starts
// at every tool call of an agent, so it imports only what each of them needs.

import {
  extractCwd,
  extractSessionId,
} from "../../../../packages/hook-core/adapters.js";
import {
  STANDALONE_HOOK_VENDORS,
  type StandaloneHookVendor,
} from "../../../../packages/hook-core/standalone-hooks.js";
import { VENDORS } from "../../constants/vendors.js";
import pkg from "../../package.json";
import {
  detectCliVersionGap,
  maybeStartBackgroundCliUpdate,
} from "./cli-version.js";
import { runBridgeHook, runHookDispatch } from "./dispatch.js";
import {
  shouldYieldToHostRegistration,
  shouldYieldToProject,
} from "./foreign-host.js";
import type { HookRequest, Vendor } from "./types.js";

// Vendors write the hook payload and close stdin immediately; if the write end
// of the pipe is held open (observed with Codex UserPromptSubmit spawns), an
// unbounded read blocks until the vendor's hook timeout kills the process.
// Fail-open: after this budget, dispatch with whatever has been received.
const STDIN_READ_TIMEOUT_MS = 2_000;

export async function readAllStdin(): Promise<string> {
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

export interface HookCall {
  vendor: string;
  event: string;
  /** Print the handler result as JSON, for the bridges. */
  raw?: boolean;
  background?: boolean;
}

function bridgeOf(vendor: string): StandaloneHookVendor | undefined {
  return STANDALONE_HOOK_VENDORS.find((name) => name === vendor);
}

function isVendor(vendor: string): vendor is Vendor {
  return (VENDORS as readonly string[]).includes(vendor);
}

export async function runHook(call: HookCall): Promise<void> {
  const vendor = call.vendor.trim().toLowerCase();
  const nativeEvent = call.event.trim();

  const bridge = bridgeOf(vendor);
  if (call.raw && bridge) {
    const rawStdin = await readAllStdin();
    const { output } = await runBridgeHook({
      vendor: bridge,
      nativeEvent,
      rawStdin,
      cwd: process.cwd(),
      sid: extractSessionId(vendor as Vendor, rawStdin),
    });
    process.stdout.write(output);
    return;
  }

  if (!isVendor(vendor)) {
    process.stderr.write(
      `oma hook: unknown vendor "${vendor}". Valid: ${VENDORS.join(", ")}\n`,
    );
    // fail-open: exit 0, write nothing to stdout
    return;
  }

  let rawStdin = "";
  try {
    rawStdin = await readAllStdin();
  } catch {
    // fail-open: proceed with empty stdin
  }

  const cwd = process.cwd();

  // Grok and Cursor also load other vendors' hook files; when the host
  // has its own oma registration, that one handles this event.
  if (shouldYieldToHostRegistration({ vendor, rawStdin, cwd })) return;

  const sid = extractSessionId(vendor, rawStdin);

  // Resolve the root from the payload cwd first, as runHookDispatch
  // does, so every check reads the same project when a vendor reports
  // its project directory only in the payload or its env.
  const payloadCwd = extractCwd(vendor, rawStdin) || cwd;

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
    ...(call.background ? { background: true } : {}),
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
}

/** `oma hook script`: one handler, for a host that registers each on its own. */
export async function runHookScript(call: {
  vendor: string;
  script: string;
}): Promise<void> {
  const { runStandaloneHookScript } = await import("./standalone.js");
  const vendor = call.vendor.trim().toLowerCase() as Vendor;
  try {
    const rawStdin = await readAllStdin();
    const response = await runStandaloneHookScript({
      vendor,
      script: call.script,
      rawStdin,
      cwd: process.cwd(),
      sid: extractSessionId(vendor, rawStdin),
    });
    if (response.output) process.stdout.write(response.output);
  } catch {
    process.stderr.write("oma hook script: handler failed (fail-open)\n");
  }
}

/** The words behind `oma hook` as the installed hooks and the bridges write them. */
const RUN_CALL =
  /^run --vendor (\w+) --event (\w+)(?: --matcher [!-~]+)?( --raw| --background)?$/;
const SCRIPT_CALL = /^script --vendor (\w+) --script ([\w-]+\.ts)$/;

/**
 * Runs a hook that a host has started. False for all other words: they are for
 * the command line parser, which takes longer to load than a hook to run.
 */
export async function runInstalledHook(
  words: readonly string[],
): Promise<boolean> {
  const call = words.join(" ");
  const [, vendor = "", event, mode] = RUN_CALL.exec(call) ?? [];
  const [, bridge = "", script] = SCRIPT_CALL.exec(call) ?? [];
  let run: () => Promise<void>;
  if (event && (isVendor(vendor) || (mode === " --raw" && bridgeOf(vendor))))
    run = () =>
      runHook({
        vendor,
        event,
        raw: mode === " --raw",
        background: mode === " --background",
      });
  else if (script && bridgeOf(bridge))
    run = () => runHookScript({ vendor: bridge, script });
  else return false;
  try {
    await run();
  } catch (error) {
    console.error(error instanceof Error ? error.message : String(error));
    process.exitCode = 1;
  }
  return true;
}
