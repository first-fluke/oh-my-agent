import { readFileSync } from "node:fs";
import { join, posix } from "node:path";
import { z } from "zod";
import { AGENTS_RESULTS_DIR } from "../constants/paths.js";
import { normalizeAgentId } from "../platform/agent-config/agent-ids.js";
import { type AgentRun, listAgentRuns } from "./agent-results.js";
import { emitEventWithMemory, getActiveSid, readIndex } from "./events.js";
import { isGeneratedEvidencePath } from "./tree-snapshot.js";

/**
 * Deterministic gate for the `/ultrawork` reviews. The workflow gives each due
 * row of its review table to a reviewer of its own and writes down which rows
 * are due. A final report cannot show that those reviewers ran, so this reads
 * that record and the run receipts.
 *
 * A receipt names no agent, so an agent that begins and finishes several runs
 * itself is not detected.
 *
 * Pure artifact inspection: no command is executed and no model is called.
 */

/** The rows of the review table in ultrawork.md, by their task ids. */
export const REVIEW_IDS = [
  "plan",
  "verify",
  "refine",
  "flow",
  "release",
] as const;

export type ReviewId = (typeof REVIEW_IDS)[number];

export interface ReviewRow {
  id: ReviewId;
  status: "pass" | "fail" | "skip";
  /** The reason that the record gives for due or not due. */
  why: string | null;
  runId: string | null;
  problem: string | null;
}

export interface ReviewsVerificationResult {
  ok: boolean;
  sessionId: string;
  /** Project-relative path of the record of the due reviews. */
  record: string;
  reviews: ReviewRow[];
  /** Due reviews, and those of them with a finished run of their own. */
  due: number;
  done: number;
  problems: string[];
  remediation: string | null;
  /** True when a gate.failed L1 event was appended for this failure. */
  emitted: boolean;
}

const SESSION_ID = /^[\w-]+$/;

const EntrySchema = z.object({
  due: z.boolean(),
  why: z.string().trim().min(1),
});

/** Receipt session of the reviews; it has no plan, so a review can repeat. */
export function reviewsSessionId(sessionId: string): string {
  return `${sessionId}-reviews`;
}

function recordPath(sessionId: string): string {
  return posix.join(
    AGENTS_RESULTS_DIR.replaceAll("\\", "/"),
    `reviews-${sessionId}.json`,
  );
}

function remediation(sessionId: string): string {
  return (
    "Each due review needs a finished run of a new reviewer (ultrawork.md, How a review runs): " +
    `session ${reviewsSessionId(sessionId)}, the id of the review as the task id. ` +
    "Do not report a review as passed while this check names it."
  );
}

function readRecord(
  projectDir: string,
  record: string,
): Record<string, unknown> | string {
  let text: string;
  try {
    text = readFileSync(join(projectDir, record), "utf8");
  } catch {
    return `no record of the due reviews: expected ${record}`;
  }
  try {
    const parsed: unknown = JSON.parse(text);
    if (parsed && typeof parsed === "object" && !Array.isArray(parsed))
      return parsed as Record<string, unknown>;
  } catch {
    // Reported below.
  }
  return `${record} is not a JSON object`;
}

/** First reason the run is not a finished review, or null. */
function invalidRunReason(run: AgentRun): string | null {
  const id = `run ${run.runId}`;
  if (run.status === "running") return `${id} has not finished`;
  if (run.status !== "completed" || run.exitCode !== 0)
    return `${id} finished as ${run.status}${run.unresolved[0] ? `: ${run.unresolved[0]}` : ""}`;
  const changed = run.changedFiles.find(
    (file) => !isGeneratedEvidencePath(file),
  );
  if (changed)
    return `${id} reports product changes (${changed}); a reviewer that edits the change is not independent of it`;
  return null;
}

/**
 * The newest run of a row counts: a repeated review replaces the earlier one.
 * The workspace may differ from the one it saw, because the findings of a
 * review are repaired and later phases change the code.
 */
function reviewRow(
  id: ReviewId,
  entry: unknown,
  runs: AgentRun[],
  sessionId: string,
): ReviewRow {
  const row: ReviewRow = {
    id,
    status: "fail",
    why: null,
    runId: null,
    problem: null,
  };
  if (entry === undefined) {
    row.problem = "the record does not say whether it is due";
    return row;
  }
  const parsed = EntrySchema.safeParse(entry);
  if (!parsed.success) {
    row.problem =
      "its entry needs `due` (true or false) and `why` (the reason in words)";
    return row;
  }
  row.why = parsed.data.why;
  if (!parsed.data.due) {
    if (id === "verify") row.problem = "`verify` is always due";
    else row.status = "skip";
    return row;
  }
  const run = runs.filter((candidate) => candidate.taskId === id).at(-1);
  if (!run) {
    row.problem = `no qa-reviewer run with task id ${id} in session ${reviewsSessionId(sessionId)}`;
    return row;
  }
  row.runId = run.runId;
  row.problem = invalidRunReason(run);
  if (!row.problem) row.status = "pass";
  return row;
}

export async function verifyReviewRuns(args: {
  projectDir: string;
  sessionId: string;
  emitOnFail?: boolean;
}): Promise<ReviewsVerificationResult> {
  const { projectDir, sessionId } = args;
  if (!SESSION_ID.test(sessionId))
    throw new Error(`Invalid session id: ${sessionId}`);

  const result: ReviewsVerificationResult = {
    ok: false,
    sessionId,
    record: recordPath(sessionId),
    reviews: [],
    due: 0,
    done: 0,
    problems: [],
    remediation: null,
    emitted: false,
  };

  const record = readRecord(projectDir, result.record);
  let runs: AgentRun[] = [];
  try {
    runs = listAgentRuns(projectDir).filter(
      (run) =>
        run.sessionId === reviewsSessionId(sessionId) &&
        normalizeAgentId(run.agentId) === "qa",
    );
  } catch (error) {
    result.problems.push((error as Error).message);
  }

  if (typeof record === "string") result.problems.push(record);
  else {
    result.reviews = REVIEW_IDS.map((id) =>
      reviewRow(id, record[id], runs, sessionId),
    );
    for (const row of result.reviews)
      if (row.problem) result.problems.push(`${row.id}: ${row.problem}`);
  }
  // A row is due unless the record validly says that it is not.
  result.due = result.reviews.filter((row) => row.status !== "skip").length;
  result.done = result.reviews.filter((row) => row.status === "pass").length;

  result.ok = result.problems.length === 0;
  if (!result.ok) {
    result.remediation = remediation(sessionId);
    if (args.emitOnFail !== false) {
      const activeSid = getActiveSid(readIndex(projectDir), "main");
      if (activeSid) {
        try {
          await emitEventWithMemory(projectDir, activeSid, {
            kind: "gate.failed",
            payload: {
              workflow: "ultrawork",
              gate: "review-runs",
              reason: "reviews_unverified",
              summary: result.problems[0],
              sessionId,
              problems: result.problems,
              remediation: result.remediation,
            },
          });
          result.emitted = true;
        } catch {
          // The event trail is best-effort; the verdict above stands without it.
        }
      }
    }
  }
  return result;
}
