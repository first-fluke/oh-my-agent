import { spawn } from "node:child_process";
import { randomUUID } from "node:crypto";
import fs from "node:fs";
import { resolve } from "node:path";
import {
  type CheckExecution,
  CommandExecution,
} from "../../io/command-execution.js";
import {
  ownedProcessSpawnOptions,
  stopOwnedProcess,
  stopUnidentifiedOwnedChild,
} from "../../io/owned-process.js";
import type {
  ExecutionOptions,
  SessionExecution,
} from "../../io/session-execution.js";
import {
  forgetSubagentProcess,
  recordSubagentProcess,
  type SubagentProcessRecord,
} from "../../io/subagent-process.js";
import {
  planSessionResume,
  type ResumeTask,
  resumeSession,
} from "../../state/agent-resume.js";
import { resolveProjectRoot } from "../../utils/fs-utils.js";
import { beginSessionExecution } from "./common.js";

type Dispatch = Omit<
  ResumeTask,
  "changed" | "checksRun" | "dependsOn" | "due" | "notes" | "reason" | "status"
>;

/** Run one `agent spawn` child under the session budget; resolves with its exit code. */
export function dispatchResume(
  task: Dispatch,
  sessionId: string,
  root: string,
  execution: SessionExecution,
  { recheck = true, stdout = "inherit" as "inherit" | 2 } = {},
): Promise<number | null> {
  execution.assertActive();
  const entry = process.argv[1];
  if (!entry || !task.prompt)
    throw new Error("Cannot locate the CLI entry or replay prompt");
  const args = [
    resolve(entry),
    "agent",
    "spawn",
    task.agentId,
    task.prompt,
    sessionId,
    "--workspace",
    task.workspace,
    "--task-id",
    task.taskId,
  ];
  if (task.vendor) args.push("--vendor", task.vendor);
  if (task.readOnly) args.push("--read-only");
  if (task.editOnly) args.push("--edit-only");
  if (task.model) args.push("--model-id", task.model);
  if (task.previousRunId) args.push("--resumed-from", task.previousRunId);
  if (!recheck) args.push("--no-recheck");
  return new Promise((resolve, reject) => {
    execution.assertActive();
    const child = spawn(process.execPath, args, {
      cwd: root,
      stdio: ["ignore", stdout, "inherit"],
      shell: false,
      ...ownedProcessSpawnOptions(),
      env: execution.childEnv(),
    });
    child.once("error", () => {});
    const pidFile = `${execution.stateFile}.resume-${randomUUID()}.pid`;
    let record: SubagentProcessRecord | undefined;
    try {
      if (child.pid) fs.writeFileSync(pidFile, String(child.pid));
      record = child.pid
        ? recordSubagentProcess(pidFile, child.pid, root, {
            sessionId,
            isolatedProcessGroup: process.platform !== "win32",
          })
        : undefined;
    } catch (error) {
      const stopped = record
        ? stopOwnedProcess(record)
        : stopUnidentifiedOwnedChild(child);
      void stopped.then(() => reject(error), reject);
      return;
    }
    let stopping: Promise<boolean> | undefined;
    const stop = () =>
      (stopping ??= record
        ? stopOwnedProcess(record, { graceMs: 5000 }).then(
            (result) => result.stopped,
          )
        : stopUnidentifiedOwnedChild(child, { graceMs: 5000 }).then(() => {
            console.warn(
              `[resume] Process tree cleanup unverified; retained ${pidFile}`,
            );
            return false;
          }));
    const unregister = execution.onStop(() => {
      void stop();
    });
    let settled = false;
    const finish = async (code: number | null) => {
      if (settled) return;
      settled = true;
      if (await stop()) {
        fs.rmSync(pidFile, { force: true });
        forgetSubagentProcess(pidFile);
      }
      unregister();
      resolve(code);
    };
    child.once("error", () => {
      void finish(null);
    });
    child.once("exit", (code) => {
      void finish(code);
    });
  });
}
export async function resumeAgents(
  sessionId: string,
  options: ExecutionOptions & {
    root?: string;
    dryRun?: boolean;
    maxAttempts?: string;
    recheck?: boolean;
    rerunFailed?: boolean;
    agents?: boolean;
  },
): Promise<void> {
  const root = options.root ?? resolveProjectRoot(process.cwd());
  const { recheck, rerunFailed } = options;
  if (recheck === false && rerunFailed)
    throw new Error(
      "--no-recheck runs no checks, and --rerun-failed runs the failed ones again: choose one of them",
    );
  const rules = {
    maxAttempts: Number(options.maxAttempts ?? 3),
    recheck,
    rerunFailed,
  };
  if (options.dryRun) {
    const report = planSessionResume(root, sessionId, rules);
    console.log(JSON.stringify(report, null, 2));
    return;
  }
  // The work of a session can be decided about after its time is over. So
  // without agents, only the limit of this command itself counts.
  const session =
    options.agents === false
      ? undefined
      : beginSessionExecution(sessionId, root, options);
  const execution: CheckExecution & { dispose(): void } =
    session ?? new CommandExecution(options);
  try {
    const report = await resumeSession({
      root,
      sessionId,
      ...rules,
      execution,
      dispatch:
        session &&
        ((task) =>
          dispatchResume(task, sessionId, root, session, {
            recheck: options.recheck,
            // The report alone goes to stdout.
            stdout: 2,
          })),
    });
    console.log(JSON.stringify(report, null, 2));
    if (!report.ok) process.exitCode = 1;
    execution.assertActive();
  } finally {
    execution.dispose();
  }
}
