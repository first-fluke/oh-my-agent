import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import type { HookVariant } from "../../../platform/hooks-composer/variant-types.js";
import { eventsPath, readableIndexPath } from "../../../state/events.js";
import { withQwenHookEvents } from "../../../vendors/qwen/hooks.js";
import { runHookDispatch } from "../dispatch.js";
import type { ProbeStatus, VendorProbeResult } from "./types.js";
import { type ProbeVendor, VENDOR_CASES } from "./vendor-cases.js";

/** One prompt turn through the same dispatch the installed hooks use. */
export async function runTurn(
  vendor: ProbeVendor,
  events: readonly string[],
  projectDir: string,
  vendorSid: string,
  prompt: string,
): Promise<string[]> {
  const { input, env } = VENDOR_CASES[vendor].build(
    projectDir,
    vendorSid,
    prompt,
  );
  const outer = Object.keys(env).map((key) => [key, process.env[key]] as const);
  Object.assign(process.env, env);
  try {
    const outputs: string[] = [];
    for (const nativeEvent of events) {
      const response = await runHookDispatch({
        vendor,
        nativeEvent,
        rawStdin: JSON.stringify(input),
        cwd: projectDir,
        sid: vendorSid,
      });
      outputs.push(response.output);
    }
    return outputs;
  } finally {
    for (const [key, value] of outer) {
      if (value === undefined) delete process.env[key];
      else process.env[key] = value;
    }
  }
}

export function classifyInjection(
  vendor: ProbeVendor,
  raw: string,
): { ok: boolean; field: string } {
  const trimmed = raw.trim();
  if (!trimmed) return { ok: false, field: "(no output)" };
  if (vendor === "kiro" || vendor === "kimi") {
    // Kiro and Kimi inject context as plain stdout (exit 0 → appended to
    // context), not a JSON envelope — so don't attempt to JSON.parse them.
    return { ok: true, field: "stdout" };
  }
  let parsed: Record<string, unknown>;
  try {
    parsed = JSON.parse(trimmed) as Record<string, unknown>;
  } catch {
    return { ok: false, field: "(invalid json)" };
  }

  if (vendor === "antigravity") {
    // agy injects via PreInvocation `injectSteps[].ephemeralMessage`.
    const steps = parsed.injectSteps;
    const first = Array.isArray(steps)
      ? (steps[0] as Record<string, unknown> | undefined)
      : undefined;
    return {
      ok: typeof (first?.ephemeralMessage ?? first?.userMessage) === "string",
      field: "injectSteps[].ephemeralMessage",
    };
  }

  const vendorCase = VENDOR_CASES[vendor];
  if (vendorCase.usesHookSpecificOutput) {
    const hso = parsed.hookSpecificOutput as
      | Record<string, unknown>
      | undefined;
    const ok =
      typeof hso?.additionalContext === "string" &&
      hso?.hookEventName === vendorCase.expectedHookEvent;
    return {
      ok,
      field: "hookSpecificOutput.additionalContext",
    };
  }

  const fields = vendorCase.injectionFields;
  const ok = fields.every((field) => typeof parsed[field] === "string");
  return {
    ok,
    field: fields.join(" + "),
  };
}

export function readChainOrder(
  projectDir: string,
  vendor: ProbeVendor,
): { chain: string[]; fromVariants: boolean } {
  const variantPath = join(
    projectDir,
    ".agents",
    "hooks",
    "variants",
    `${vendor}.json`,
  );
  if (!existsSync(variantPath)) return { chain: [], fromVariants: false };
  try {
    const variant = withQwenHookEvents(
      JSON.parse(readFileSync(variantPath, "utf-8")) as HookVariant,
    );
    const entry = variant.events?.[VENDOR_CASES[vendor].promptEvent];
    const list = Array.isArray(entry) ? entry : entry ? [entry] : [];
    const chain = list
      .map((item) => (item as { hook?: string }).hook)
      .filter((hook): hook is string => typeof hook === "string");
    return { chain, fromVariants: true };
  } catch {
    return { chain: [], fromVariants: false };
  }
}

export function readActiveSid(projectDir: string): string | null {
  const path = readableIndexPath(projectDir);
  if (!existsSync(path)) return null;
  try {
    const index = JSON.parse(readFileSync(path, "utf-8")) as {
      active?: Record<string, string>;
    };
    return index.active?.main ?? null;
  } catch {
    return null;
  }
}

export function readEventKinds(projectDir: string, sid: string): string[] {
  const path = eventsPath(projectDir, sid);
  if (!existsSync(path)) return [];
  return readFileSync(path, "utf-8")
    .trim()
    .split("\n")
    .filter(Boolean)
    .map((line) => {
      try {
        return (JSON.parse(line) as { kind?: string }).kind ?? "";
      } catch {
        return "";
      }
    });
}

export function deriveStatus(
  result: Omit<VendorProbeResult, "status">,
): ProbeStatus {
  if (!result.invoked || !result.stdinAccepted) return "failed";
  if (result.injection.ok && result.eventsRecorded && result.reopenFlush) {
    return "verified";
  }
  return "partial";
}
