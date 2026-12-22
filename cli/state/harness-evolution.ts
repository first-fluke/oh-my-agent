import {
  closeSync,
  existsSync,
  mkdirSync,
  openSync,
  writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { AGENTS_DIR } from "../constants/paths.js";
import type { AgentRun } from "./agent-results.js";

interface HarnessEvolutionEvidence {
  schemaVersion: 1;
  runId: string;
  agentId: string;
  taskId: string;
  sessionId: string;
  status: AgentRun["status"];
  finishedAt?: string;
  checks: Array<{ checkId?: string; exitCode: number | null }>;
  output?: AgentRun["output"];
}

/** Records references only. It never copies captured output or invokes a model. */
export function recordHarnessEvolutionEvidence(
  root: string,
  run: AgentRun,
): void {
  if (run.status === "running") return;
  const path = join(
    root,
    AGENTS_DIR,
    "state",
    "harness-evolution",
    "evidence",
    `${run.runId}.json`,
  );
  if (existsSync(path)) return;
  mkdirSync(dirname(path), { recursive: true, mode: 0o700 });
  const evidence: HarnessEvolutionEvidence = {
    schemaVersion: 1,
    runId: run.runId,
    agentId: run.agentId,
    taskId: run.taskId,
    sessionId: run.sessionId,
    status: run.status,
    finishedAt: run.finishedAt,
    checks: run.checks.map(({ checkId, exitCode }) => ({ checkId, exitCode })),
    output: run.output,
  };
  try {
    const fd = openSync(path, "wx", 0o600);
    try {
      writeFileSync(fd, `${JSON.stringify(evidence, null, 2)}\n`);
    } finally {
      // writeFileSync does not own an fd supplied by the caller.
      try {
        closeSync(fd);
      } catch {
        /* best effort */
      }
    }
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
  }
}
