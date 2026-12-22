import { lstatSync, readFileSync } from "node:fs";
import path from "node:path";
import { ALL_CLI_VENDORS } from "../../constants/vendors.js";
import type { CliConfig } from "../../platform/agent-config.js";

const MAX_FALLBACK_VENDORS = 3;
const MAX_HANDOFF_BYTES = 32 * 1024;

export type FailoverTerminalReason =
  "quota" | "rate-limit" | "transient-infrastructure";
/** The run a checkpoint belongs to. */
export interface FailoverAttempt {
  root: string;
  runId: string;
  sessionId: string;
  agentId: string;
  vendor: string;
}

/** Fallback vendors in the order named; `veto` adds a caller's own rule. */
export function parseFallbackVendors(
  value: string | string[] = [],
  primaryVendor: string,
  veto?: (vendor: string, accepted: number) => string | false,
): { vendors: string[]; rejected: string[] } {
  const vendors: string[] = [];
  const rejected: string[] = [];
  for (const name of String(value).toLowerCase().split(",")) {
    const vendor = name.trim();
    if (!vendor) continue;
    const reason =
      vendor === primaryVendor || vendors.includes(vendor)
        ? "duplicate or primary vendor"
        : !(ALL_CLI_VENDORS as readonly string[]).includes(vendor)
          ? "unknown vendor"
          : veto?.(vendor, vendors.length);
    if (reason) rejected.push(`${vendor}: ${reason}`);
    else vendors.push(vendor);
  }
  return { vendors, rejected };
}

/**
 * Spawn failover needs an explicit cli-config entry per vendor: this avoids
 * silently selecting an API/provider route the user did not configure.
 */
export const resolveFailoverCandidates = (
  value: string | string[] | undefined,
  primaryVendor: string,
  config: CliConfig | null,
) =>
  parseFallbackVendors(value, primaryVendor, (vendor, accepted) => {
    if (accepted >= MAX_FALLBACK_VENDORS)
      return `chain limit is ${MAX_FALLBACK_VENDORS}`;
    // pi could silently choose another provider and model.
    if (vendor === "pi")
      return "multi-provider proxy fallback is not supported";
    return (
      !Object.hasOwn(config?.vendors ?? {}, vendor) &&
      "no explicit cli-config vendor entry"
    );
  });

const REASONS: Array<[FailoverTerminalReason, RegExp]> = [
  ["quota", /\b(quota|usage limit|insufficient[_ -]?quota)\b/i],
  ["rate-limit", /\b(429|rate[ -]?limit(?:ed|ing)?)\b/i],
  [
    "transient-infrastructure",
    /\b(502|503|504|temporar(?:y|ily)|service unavailable|connection reset|econnreset|etimedout)\b/i,
  ],
];

/** Classify the last stderr line; stdout could echo "429" from the task itself. */
export function classifyFailoverTerminal(
  exitCode: number | null,
  stderr: string,
): FailoverTerminalReason | undefined {
  if (!exitCode || [130, 137, 143].includes(exitCode)) return undefined;
  const line = stderr.trimEnd().split("\n").at(-1)?.trim() ?? "";
  return /^(error|fatal|request failed|api error|http error)\b/i.test(line)
    ? REASONS.find(([, pattern]) => pattern.test(line))?.[0]
    : undefined;
}

export const failoverHandoffPath = (root: string, runId: string) =>
  path.join(root, `.agents/results/failover-handoff-${runId}.md`);

const checkpointHeader = (attempt: FailoverAttempt) => [
  "FAILOVER_HANDOFF: safe-to-resume",
  `Run: ${attempt.runId}`,
  `Session: ${attempt.sessionId}`,
  `Agent: ${attempt.agentId}`,
  `Vendor: ${attempt.vendor}`,
];

/** Path of a checkpoint that this exact attempt wrote, if there is one. */
export function findSafeFailoverHandoff(
  attempt: FailoverAttempt & { startedAtMs: number },
): string | undefined {
  const file = failoverHandoffPath(attempt.root, attempt.runId);
  try {
    const stat = lstatSync(file);
    if (
      !stat.isFile() ||
      stat.size > MAX_HANDOFF_BYTES ||
      stat.mtimeMs < attempt.startedAtMs
    )
      return undefined;
    const lines = readFileSync(file, "utf8").split(/\r?\n/);
    return checkpointHeader(attempt).every((line) => lines.includes(line))
      ? file
      : undefined;
  } catch {
    return undefined;
  }
}

export function failoverCheckpointInstructions(
  attempt: FailoverAttempt,
): string {
  const file = failoverHandoffPath(attempt.root, attempt.runId);
  return `## Failover checkpoint\nAt safe task boundaries before a provider request, update ${JSON.stringify(file)} when another agent may safely continue from the workspace without repeating any external side effect. If a quota, rate-limit, or temporary provider failure prevents completion, leave that checkpoint in place only when it still accurately describes state. It must start with:\n${checkpointHeader(attempt).join("\n")}\nThen record completed work, evidence paths, and remaining work. Include this file in the result claim artifacts. Do not create or retain this checkpoint when side-effect state is unknown.\n`;
}

export const buildFailoverPrompt = (
  task: string,
  handoff: string,
  reason: FailoverTerminalReason,
) =>
  `## Vendor failover handoff\nThe prior vendor stopped because of ${reason}. Its agent wrote a checkpoint at ${JSON.stringify(handoff)}. Read that checkpoint and inspect the workspace before acting. Continue only the remaining work. Do not repeat network, billing, publishing, deletion, or other external side effects unless their prior state is verified.\n\n## Original task\n${task}`;
