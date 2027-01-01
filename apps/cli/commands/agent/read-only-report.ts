import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { getResultsPath } from "../../io/memory.js";
import { nativeResultOutput } from "../../io/native-transcript/identity.js";
import {
  reviewerNote,
  reviewerStop,
} from "../../io/runtime-dispatch/reviewer-launch.js";
import type { AgentClaim, AgentRun } from "../../state/agent-results.js";

/** What a read-only agent needs to know beyond its result contract. */
export function readOnlyInstructions(vendor: string): string {
  const report =
    "Your last message is saved as the report of this run, and nothing before it is: write the whole report there, and the result line at its end.";
  return [report, reviewerNote(vendor)].filter(Boolean).join(" ");
}

/** The result of an agent whose CLI ended it early, before it could give one. */
export function stoppedClaim(
  vendor: string,
  log: string,
): AgentClaim | undefined {
  const reason = reviewerStop(vendor, log);
  return reason
    ? {
        status: "partial",
        changedFiles: [],
        unresolved: [reason],
        artifacts: [],
      }
    : undefined;
}

/**
 * Every other agent writes its report itself. This one can write no file, so
 * its answer is saved under the same name, where `oma verify` and the
 * workflows look for it. Returns what to print about it.
 */
export function saveReadOnlyReport(
  run: Pick<
    AgentRun,
    "agentId" | "taskId" | "runId" | "sessionId" | "artifactRoot"
  >,
  vendor: string,
  log: string,
): string {
  const report = nativeResultOutput(vendor, log)
    .split(/\r?\n/)
    .filter((line) => !line.startsWith("OMA_RESULT_JSON: "))
    .join("\n")
    .trim();
  if (!report) return "No report: the last message holds only the result line";
  const file = join(
    getResultsPath(run.artifactRoot),
    `result-${run.agentId}-${run.taskId}-${run.runId}-${run.sessionId}.md`,
  );
  try {
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, `${report}\n`);
    return `Report: ${file}`;
  } catch (error) {
    // A coordinator in a sandbox of its own may not write there.
    return `The report is only in the log: ${(error as Error).message}`;
  }
}
