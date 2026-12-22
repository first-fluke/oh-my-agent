/**
 * Shared stdin parsing for the Antigravity CLI (agy) hook contract.
 *
 * agy's hooks (PreInvocation / PreToolUse / PostInvocation / Stop) deliver a
 * common envelope — `conversationId`, `workspacePaths`, `transcriptPath`,
 * `artifactDirectoryPath` — and, unlike every other vendor, DO NOT include the
 * user prompt or a `hook_event_name` field on stdin. The prompt must be
 * recovered from the transcript. Field names are camelCase.
 *
 * Ref: antigravity.google/docs/hooks — "Input/Output Contract".
 */
import { existsSync, readFileSync } from "node:fs";

/**
 * agy is identified by its stdin shape (no hook_event_name to key off): a
 * `workspacePaths` array plus a `conversationId` string. No other supported
 * vendor sends this pair.
 */
export function isAgyInput(input: Record<string, unknown>): boolean {
  return (
    Array.isArray(input.workspacePaths) &&
    typeof input.conversationId === "string"
  );
}

/** agy's project dir is the first mounted workspace path. */
export function agyProjectDir(input: Record<string, unknown>): string | null {
  const ws = input.workspacePaths;
  if (Array.isArray(ws) && typeof ws[0] === "string") return ws[0];
  return null;
}

/** agy's stable session identifier is the conversation UUID. */
export function agyConversationId(
  input: Record<string, unknown>,
): string | null {
  return typeof input.conversationId === "string" ? input.conversationId : null;
}

type Step = Record<string, unknown>;

function parseSteps(path: string): Array<Step | null> {
  return readFileSync(path, "utf-8")
    .split("\n")
    .map((line) => {
      try {
        return JSON.parse(line) as Step;
      } catch {
        return null; // blank or malformed line
      }
    });
}

function stepContent(
  step: Step | null | undefined,
  type: string,
): string | undefined {
  return step?.type === type && typeof step.content === "string"
    ? step.content
    : undefined;
}

/**
 * Content of the last step of `type` in an agy transcript.jsonl (one JSON step
 * per line), or "" when there is none. With `resetOn`, blank steps are skipped
 * and a later step of that type discards what was found. Content marked
 * truncated is read from transcript_full.jsonl, by step index, else by line.
 */
function lastStepContent(
  transcriptPath: unknown,
  type: string,
  resetOn?: string,
): string {
  if (typeof transcriptPath !== "string" || !existsSync(transcriptPath)) {
    return "";
  }
  try {
    const steps = parseSteps(transcriptPath);
    const line = steps.findLastIndex((step) => {
      const content = stepContent(step, type);
      return resetOn === undefined
        ? content !== undefined
        : step?.type === resetOn || Boolean(content?.trim());
    });
    const step = steps[line];
    const content = stepContent(step, type) ?? "";
    const truncated = step?.truncated_fields;
    const fullPath = transcriptPath.replace(
      /transcript\.jsonl$/,
      "transcript_full.jsonl",
    );
    if (
      !Array.isArray(truncated) ||
      !truncated.includes("content") ||
      fullPath === transcriptPath ||
      !existsSync(fullPath)
    ) {
      return content;
    }
    const full = parseSteps(fullPath);
    const index = step?.step_index;
    const byIndex =
      typeof index === "number"
        ? full.find(
            (s) =>
              s?.step_index === index && stepContent(s, type) !== undefined,
          )
        : undefined;
    return stepContent(byIndex ?? full[line], type) ?? content;
  } catch {
    return "";
  }
}

function stripUserRequestEnvelope(raw: string): string {
  const match = raw.match(/<USER_REQUEST>\s*([\s\S]*?)\s*<\/USER_REQUEST>/);
  if (match?.[1] !== undefined) return match[1].trim();
  return raw
    .replace(/<ADDITIONAL_METADATA>[\s\S]*?<\/ADDITIONAL_METADATA>/g, "")
    .replace(/<USER_SETTINGS_CHANGE>[\s\S]*$/g, "")
    .trim();
}

/**
 * The latest user prompt of an agy transcript, without the metadata blocks agy
 * wraps around it, else `fallbackLastUserInput`, else "".
 */
export function readAgyPrompt(
  transcriptPath: unknown,
  fallbackLastUserInput?: unknown,
): string {
  const prompt = stripUserRequestEnvelope(
    lastStepContent(transcriptPath, "USER_INPUT"),
  );
  if (prompt || typeof fallbackLastUserInput !== "string") return prompt;
  return stripUserRequestEnvelope(fallbackLastUserInput);
}

/**
 * The assistant response after the last user turn of an agy transcript, so
 * "workflow done" also works on agy, whose Stop payload has no response.
 */
export function readAgyResponse(transcriptPath: unknown): string {
  return lastStepContent(
    transcriptPath,
    "PLANNER_RESPONSE",
    "USER_INPUT",
  ).trim();
}

const NON_BLOCKING_STOP_REASONS = new Set([
  "USER_CANCELED",
  "ERROR",
  "MAX_FORCED_INVOCATIONS",
  "MAX_TOKEN_BUDGET_EXCEEDED",
]);

/**
 * True when an agy Stop payload indicates user cancellation, an executor error,
 * or an exhausted forced-continuation/token budget — cases where a Stop hook
 * must NOT force `decision: "continue"`.
 */
export function isAgyNonBlockingStopReason(
  input: Record<string, unknown>,
): boolean {
  if (
    typeof input.terminationReason === "string" &&
    NON_BLOCKING_STOP_REASONS.has(input.terminationReason)
  ) {
    return true;
  }
  if (typeof input.error === "string" && input.error.trim().length > 0) {
    return true;
  }
  return false;
}
