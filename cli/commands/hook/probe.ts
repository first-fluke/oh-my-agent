import { existsSync, mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { dispatchedHandlerIds } from "./dispatch.js";
import {
  classifyInjection,
  deriveStatus,
  readActiveSid,
  readChainOrder,
  readEventKinds,
  runTurn,
} from "./probe/inspect.js";
import type { HookProbeMatrix, VendorProbeResult } from "./probe/types.js";
import {
  PROBE_VENDORS,
  type ProbeVendor,
  VENDOR_CASES,
} from "./probe/vendor-cases.js";

/**
 * Cross-runtime hook compatibility probe (design 013, D63 / PR 0).
 *
 * Sends each vendor's stdin shape through the same dispatch the installed hooks
 * use, inside an isolated temp project, then reports a capability matrix: hook invocation, stdin acceptance, stdout injection field,
 * L1 event recording, and the close-reopen snapshot flush.
 *
 * SCOPE (important): this exercises OMA's OWN hook behavior — does OMA accept
 * the vendor stdin shape and emit a well-formed injection + L1 events? It does
 * NOT run the real vendor CLI, so a PASS does NOT prove the vendor consumes the
 * injection or executes the hook at runtime. That remains per-vendor live/manual
 * verification. Known gaps: grok ignores passive-hook stdout (no prompt-time
 * injection channel); agy (antigravity) loads hooks from a separate hooks.json
 * and its JSON-hook execution may be feature-flag gated.
 */

export {
  renderProbeMatrix,
  renderProbeMatrixMarkdown,
} from "./probe/render.js";
export type {
  HookProbeMatrix,
  ProbeStatus,
  VendorProbeResult,
} from "./probe/types.js";
export { PROBE_VENDORS, type ProbeVendor } from "./probe/vendor-cases.js";

export async function probeVendor(
  vendor: ProbeVendor,
  sourceProjectDir: string,
): Promise<VendorProbeResult> {
  const notes: string[] = [];
  const probeDir = mkdtempSync(join(tmpdir(), `oma-hook-probe-${vendor}-`));
  // resolveProjectRoot pins to the dir containing `.git`; a marker isolates state.
  mkdirSync(join(probeDir, ".git"), { recursive: true });

  const { chain, fromVariants } = readChainOrder(sourceProjectDir, vendor);
  if (!fromVariants) notes.push("variant file missing; chain order unknown");

  try {
    // A host whose prompt chain has no state-boundary runs it at session start.
    const { promptEvent } = VENDOR_CASES[vendor];
    const events =
      fromVariants && !chain.includes("state-boundary.ts")
        ? ["SessionStart", promptEvent]
        : [promptEvent];
    // An explicit invocation: bare "work" is ordinary vocabulary and no
    // longer triggers the work workflow.
    const first = `${vendor}-session-1`;
    const prompted =
      (await runTurn(vendor, events, probeDir, first, "work mode")).at(-1) ??
      "";
    const injection = classifyInjection(vendor, prompted);
    const stdinAccepted = prompted.trim().length > 0;

    // Close-reopen: a fresh vendor session id must keep the OMA sid and flush
    // an L1 snapshot containing the existing sid.
    const sid = readActiveSid(probeDir);
    const second = `${vendor}-session-2`;
    const reopened = (
      await runTurn(vendor, events, probeDir, second, "go")
    ).join("\n");
    const reopenFlush =
      sid !== null &&
      readActiveSid(probeDir) === sid &&
      reopened.includes("[OMA STATE SNAPSHOT]") &&
      reopened.includes(`sid: ${sid}`);
    if (!reopenFlush) notes.push("close-reopen snapshot flush failed");

    const kinds = sid ? readEventKinds(probeDir, sid) : [];
    const eventsRecorded =
      kinds.includes("session.created") && kinds.includes("boundary");
    if (!eventsRecorded) notes.push("L1 events not recorded");

    const base: Omit<VendorProbeResult, "status"> = {
      vendor,
      invoked: dispatchedHandlerIds(vendor, promptEvent).length > 0,
      stdinAccepted,
      injection,
      eventsRecorded,
      reopenFlush,
      chainOrder: chain,
      notes,
    };
    return { ...base, status: deriveStatus(base) };
  } finally {
    rmSync(probeDir, { recursive: true, force: true });
  }
}

export async function runHookProbe(
  options: {
    vendors?: ProbeVendor[];
    projectDir?: string;
    hooksDir?: string;
  } = {},
): Promise<HookProbeMatrix> {
  const projectDir = options.projectDir ?? process.cwd();
  const hooksDir =
    options.hooksDir ?? join(projectDir, ".agents", "hooks", "core");
  if (!existsSync(join(hooksDir, "state-boundary.ts"))) {
    throw new Error(
      `OMA hooks not found at ${hooksDir}. Run from a project with .agents/hooks/core or pass --hooks-dir.`,
    );
  }
  const vendors = options.vendors ?? PROBE_VENDORS;
  const results: VendorProbeResult[] = [];
  // One at a time: a turn sets the vendor's environment variables.
  for (const vendor of vendors) {
    results.push(await probeVendor(vendor, projectDir));
  }
  return {
    hooksDir,
    generatedFromVariants: results.every((r) => r.chainOrder.length > 0),
    results,
  };
}
