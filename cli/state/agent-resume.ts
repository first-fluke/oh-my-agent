import { randomUUID } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, unlinkSync } from "node:fs";
import { hostname } from "node:os";
import { join, resolve } from "node:path";
import { withStateIndexLock } from "../../.agents/hooks/core/state-index-lock.ts";
import type { CheckExecution } from "../io/command-execution.js";
import { isProcessAlive } from "../utils/process-alive.js";
import {
  type AgentRun,
  canRepairEvidence,
  classifyRunFailure,
  evidenceFailureHandoff,
  goalRuns,
  listAgentRuns,
  publishDecision,
} from "./agent-results.js";
import { claimedLater } from "./delivered-files.js";
import { atomicWriteJson } from "./events.js";
import { runtimeStateDir } from "./project-runtime.js";
import { isRecorded, Recheck } from "./recheck.js";
import {
  type Evidence,
  evidenceRoot,
  FilesNow,
  listed,
  runProblem,
  weigh,
} from "./run-evidence.js";
import {
  loadSessionPlanSnapshot,
  type SessionPlanSnapshot,
  sessionPlanPath,
} from "./task-contract.js";
import { trackedFiles } from "./tree-snapshot.js";

export interface ResumeTask {
  taskId: string;
  agentId: string;
  workspace: string;
  vendor?: string;
  prompt?: string;
  readOnly?: boolean;
  editOnly?: boolean;
  model?: string;
  previousRunId?: string;
  dependsOn: string[];
  status: "reused" | "ready" | "running" | "blocked" | "completed" | "failed";
  /** What a `ready` task waits for: checks that OMA runs itself, or an agent. */
  due?: "recheck" | "agent";
  /** Checks that OMA ran for this decision. */
  checksRun: number;
  /** The files that changed since the checks of the claim ran. */
  changed: string[];
  /** What the agent of the last run wants a person to know. */
  notes: string[];
  reason: string;
}
/** Derived from plans and run evidence; persisted reports are never recovery input. */
export interface ResumeProgressReport {
  sessionId: string;
  tasks: ResumeTask[];
  /** Checks that OMA ran in all. One can serve several tasks. */
  checksRun: number;
  ok: boolean;
}
type Verdict = Pick<ResumeTask, "status" | "due" | "reason"> &
  Partial<Pick<ResumeTask, "changed">>;

export interface ResumeRules {
  maxAttempts?: number;
  /** False: decide by the inputs alone, and name what nobody has checked. */
  recheck?: boolean;
}

const accepted = ({ status }: Pick<ResumeTask, "status">) =>
  ["reused", "completed"].includes(status);

/** Pure scheduling decision: no subprocesses, record writes, or hidden retries. */
export function planSessionResume(
  root: string,
  sessionId: string,
  rules: ResumeRules = {},
): ResumeProgressReport {
  const schedule = new Schedule(root, sessionId, rules);
  for (const task of schedule.tasks) schedule.set(task, schedule.judge(task));
  return schedule.report;
}

/** The tasks of a session, parents first, and what the records say about them. */
class Schedule {
  readonly snapshot: SessionPlanSnapshot;
  readonly report: ResumeProgressReport;
  readonly recheck: boolean;
  private readonly lineageId: string;
  private readonly maxAttempts: number;
  private runs: AgentRun[] = [];
  now = new FilesNow(() => this.runs);

  constructor(
    private readonly root: string,
    private readonly sessionId: string,
    { maxAttempts = 3, recheck = true }: ResumeRules,
  ) {
    const snapshot = loadSessionPlanSnapshot(root, sessionId);
    if (!snapshot)
      throw new Error("Resume requires a session plan with task contracts");
    if (!Number.isSafeInteger(maxAttempts) || maxAttempts < 1)
      throw new Error("max-attempts must be a positive integer");
    const { plan } = snapshot;
    if (!plan.tasks.length)
      throw new Error("Resume requires a nonempty task plan");
    this.snapshot = snapshot;
    this.recheck = recheck;
    this.lineageId = plan.lineage_id ?? sessionId;
    this.maxAttempts = Math.min(maxAttempts, plan.max_attempts);
    this.look();

    const ordered = new Map<string, ResumeTask>();
    // The plan has no cycles, and no dependency on a task that it does not have.
    const visit = (id: string) => {
      const definition = plan.tasks.find((task) => task.id === id);
      if (!definition || ordered.has(id)) return;
      const dependsOn = snapshot.taskContract(id)?.dependencies ?? [];
      for (const parent of dependsOn) visit(parent);
      const previous = this.latest(id);
      ordered.set(id, {
        taskId: id,
        agentId: previous?.agentId ?? definition.agent ?? "",
        workspace:
          previous?.workspace ?? resolve(root, definition.workspace ?? "."),
        vendor: previous?.vendor === "native" ? undefined : previous?.vendor,
        prompt:
          definition.task ??
          previous?.dispatch?.prompt ??
          definition.description,
        readOnly: previous?.dispatch?.readOnly,
        editOnly: previous?.dispatch?.editOnly,
        model: previous?.dispatch?.model,
        previousRunId: previous?.runId,
        dependsOn,
        status: "ready",
        checksRun: 0,
        changed: [],
        notes: [],
        reason: "Task has not run",
      });
    };
    for (const { id } of plan.tasks) visit(id);
    this.report = {
      sessionId,
      tasks: [...ordered.values()],
      checksRun: 0,
      ok: false,
    };
  }

  get tasks(): ResumeTask[] {
    return this.report.tasks;
  }

  /** Read the runs again, and the files if nobody has done that. */
  look(now = this.now.again()): void {
    this.runs = listAgentRuns(this.root);
    this.now = now;
  }

  /** The last run of a task in this session. */
  latest(taskId: string): AgentRun | undefined {
    return this.runs.findLast(
      (run) => run.sessionId === this.sessionId && run.taskId === taskId,
    );
  }

  /** The tasks that this one builds on, or those among them that fit. */
  parents(task: ResumeTask, fits = (_: ResumeTask) => true): ResumeTask[] {
    return this.tasks.filter(
      (parent) => task.dependsOn.includes(parent.taskId) && fits(parent),
    );
  }

  parentRuns(task: ResumeTask): AgentRun[] {
    return this.parents(task).flatMap(
      ({ taskId }) => this.latest(taskId) ?? [],
    );
  }

  /** The last run of each task. A check can serve several of them. */
  lastRuns(): AgentRun[] {
    return this.tasks.flatMap(({ taskId }) => this.latest(taskId) ?? []);
  }

  set(task: ResumeTask, verdict: Verdict): void {
    delete task.due;
    Object.assign(task, verdict);
    task.notes = this.latest(task.taskId)?.notes ?? [];
    this.report.ok = this.tasks.every(accepted);
  }

  /**
   * Decide about a task on the runs and files as they are. After its recheck,
   * it cannot help any more that a check is open. In the last look, only files
   * that Git has count around the inputs: the checks of two tasks can write the
   * same report, each in its own way.
   */
  judge(task: ResumeTask, when?: "after recheck" | "last look"): Verdict {
    const run = this.latest(task.taskId);
    if (
      run?.status === "running" &&
      (!run.runnerPid || isProcessAlive(run.runnerPid))
    )
      return {
        status: "running",
        reason:
          "An attempt is still active or has no process liveness evidence",
      };
    const parents = this.parentRuns(task);
    const names = (tasks: ResumeTask[]) =>
      listed(tasks.map(({ taskId }) => taskId));
    const waiting = this.parents(task, (parent) => !accepted(parent));
    const stuck = waiting.filter(({ status }) => status !== "ready");
    const blocked: Verdict | undefined =
      stuck.length > 0
        ? {
            status: "blocked",
            reason: `A dependency is blocked, failed or still running: ${names(stuck)}`,
          }
        : undefined;

    const evidence = run
      ? weigh(run, this.now, parents)
      : ({ state: "refused" } as const);
    const changed = evidence.state === "open" ? evidence.changed : [];
    let problem = "Task has not run";
    if (
      this.recheck &&
      (evidence.state === "current" || evidence.state === "open") &&
      when !== "after recheck"
    ) {
      if (blocked) return blocked;
      if (waiting.length > 0)
        return {
          status: "ready",
          due: "recheck",
          changed,
          reason: `Dependency evidence changed (${names(waiting)}); dependent work must be verified again`,
        };
      const settled =
        when === "last look" &&
        run &&
        evidence.state === "open" &&
        evidence.inputsCurrent &&
        evidence.files.length === 0 &&
        trackedFiles(evidenceRoot(run), changed).length === 0;
      if (evidence.state === "open" && !settled)
        return {
          status: "ready",
          due: "recheck",
          changed,
          reason: [
            `A recheck is due, because ${evidence.because}`,
            ...(evidence.files.length > 0
              ? [
                  `After that, somebody has to decide about ${listed(evidence.files.map(({ name }) => name))}: not what was claimed`,
                ]
              : []),
          ].join(". "),
        };
      return this.reused(run);
    }
    if (
      !this.recheck &&
      run?.status === "completed" &&
      (evidence.state === "current" ||
        (evidence.state === "open" &&
          evidence.inputsCurrent &&
          evidence.files.length === 0))
    ) {
      const renewed = this.parents(task, ({ status, taskId }) =>
        status === "completed"
          ? (this.latest(taskId)?.finishedAt ?? "") > run.startedAt
          : status !== "reused",
      );
      if (renewed.length === 0)
        return { ...this.reused(run, evidence), changed };
      problem = `Dependency evidence changed (${names(renewed)}); dependent work must be verified again`;
    } else if (run) problem = runProblem(run, this.now, parents);

    const goalId =
      this.snapshot.plan.tasks.find(({ id }) => id === task.taskId)?.goal_id ??
      task.taskId;
    const history = goalRuns(this.runs, this.lineageId, goalId);
    const last = history.at(-1);
    if (
      last &&
      classifyRunFailure(last, this.now) === "WORKFLOW_EVIDENCE_FAILURE"
    )
      return {
        status: "blocked",
        reason: evidenceFailureHandoff(
          last,
          canRepairEvidence(history, this.snapshot.plan.max_attempts),
          this.now,
        ),
      };
    const obstacle =
      this.snapshot.taskContract(task.taskId)?.retry_policy !== "safe"
        ? "A current contract with retry_policy=safe is required for automatic execution"
        : !task.prompt || !task.agentId
          ? "No replayable prompt/agent is recorded in the run or plan"
          : history.length >= this.maxAttempts
            ? "Attempt limit reached"
            : undefined;
    if (obstacle)
      return { status: "blocked", changed, reason: `${obstacle}. ${problem}` };
    return (
      blocked ?? { status: "ready", due: "agent", changed, reason: problem }
    );
  }

  private reused(run?: AgentRun, unchecked?: Evidence): Verdict {
    return {
      status: "reused",
      reason: [
        "Acceptance evidence and declared inputs remain current",
        ...(run?.recheck
          ? [
              `OMA accepted this after a recheck (${run.recheck.at}), because ${run.recheck.because}`,
            ]
          : []),
        ...(run ? claimedLater(run, this.now) : []),
        ...(unchecked?.state === "open"
          ? [`Nobody has checked this: ${unchecked.because}`]
          : []),
      ].join(". "),
    };
  }
}

function acquireResumeLease(root: string, sessionId: string): () => void {
  const file = join(
    runtimeStateDir(root, "agent-resume"),
    `${sessionId}.lease.json`,
  );
  const token = randomUUID();
  withStateIndexLock(root, () => {
    if (existsSync(file)) {
      const previous = JSON.parse(readFileSync(file, "utf8")) as {
        pid: number;
        host: string;
      };
      if (
        previous.host !== hostname() ||
        !Number.isSafeInteger(previous.pid) ||
        previous.pid <= 0 ||
        isProcessAlive(previous.pid)
      )
        throw new Error("A resume coordinator already owns this session");
    }
    mkdirSync(runtimeStateDir(root, "agent-resume"), {
      recursive: true,
      mode: 0o700,
    });
    atomicWriteJson(file, { pid: process.pid, host: hostname(), token });
  });
  return () =>
    withStateIndexLock(root, () => {
      if (
        existsSync(file) &&
        JSON.parse(readFileSync(file, "utf8")).token === token
      )
        unlinkSync(file);
    });
}

export async function resumeSession(
  args: ResumeRules & {
    root: string;
    sessionId: string;
    /** Start an agent for a task. Without this, only decide. */
    dispatch?: (task: ResumeTask) => Promise<number | null>;
    /** The time limit of the checks that OMA runs itself. */
    execution: CheckExecution;
  },
): Promise<ResumeProgressReport> {
  const { root, sessionId, dispatch, execution } = args;
  // Validate identity before constructing lease/progress report paths.
  sessionPlanPath(root, sessionId);
  const release = acquireResumeLease(root, sessionId);
  try {
    const schedule = new Schedule(root, sessionId, args);
    const { report, tasks } = schedule;
    const checks = new Recheck(root, execution);
    // This file reports progress for inspection. Each invocation recomputes
    // scheduling from the validated plan and run evidence instead of reading it.
    const progressReportPath = join(
      runtimeStateDir(root, "agent-resume"),
      `${sessionId}.json`,
    );
    const set = (task: ResumeTask, verdict: Verdict) => {
      schedule.set(task, verdict);
      atomicWriteJson(progressReportPath, report);
    };
    /**
     * Run the open checks of a task, and decide about its claim after that.
     * Returns false when that has to wait for others in the folder.
     */
    const recheck = async (task: ResumeTask): Promise<boolean> => {
      const run = schedule.latest(task.taskId);
      if (!run) return true;
      const { evidence, changed, ...decision } = await checks.decide(
        run,
        schedule.now,
        schedule.parentRuns(task),
        schedule.lastRuns(),
      );
      schedule.look(decision.now);
      task.checksRun += decision.checksRun;
      report.checksRun = checks.checksRun;
      if (decision.run.status !== run.status)
        publishDecision(root, decision.run);
      if (evidence.state === "current")
        set(
          task,
          decision.checksRun > 0
            ? {
                status: "completed",
                changed,
                reason: [
                  `Accepted after a recheck, because ${decision.run.recheck?.because}`,
                  ...claimedLater(decision.run, decision.now),
                ].join(". "),
              }
            : schedule.judge(task),
        );
      else if (evidence.state === "open" && evidence.inputsCurrent) {
        set(task, {
          status: "blocked",
          changed: evidence.changed,
          reason: `The checks passed, but something goes on changing: ${evidence.because}. Resume again when nobody works in this folder`,
        });
        return false;
      } else set(task, { ...schedule.judge(task, "after recheck"), changed });
      return true;
    };

    let acted = false;
    for (const task of tasks) {
      if (!schedule.snapshot.isCurrent()) {
        set(task, {
          status: "blocked",
          reason:
            "Plan changed during resume; review the new plan before retrying",
        });
        continue;
      }
      set(task, schedule.judge(task));
      if (schedule.parents(task, (parent) => !accepted(parent)).length > 0)
        continue;
      // The evidence of a claim can be complete before anybody records it.
      const run = schedule.latest(task.taskId);
      const recorded =
        !schedule.recheck || (run && isRecorded(run, schedule.now));
      if (task.due === "recheck" || (accepted(task) && !recorded)) {
        await recheck(task);
        acted = true;
      }
      if (task.due !== "agent" || !dispatch) continue;
      const code = await dispatch(task);
      acted = true;
      schedule.look();
      const latest = schedule.latest(task.taskId);
      const renewed = latest && latest.runId !== task.previousRunId;
      const verdict = renewed && code === 0 && schedule.judge(task);
      let decided = true;
      if (verdict && verdict.due === "recheck") decided = await recheck(task);
      else if (verdict && verdict.status === "reused")
        set(task, {
          status: "completed",
          reason: "New acceptance evidence recorded",
        });
      if (decided && !accepted(task))
        set(task, {
          status: "failed",
          reason: `Retry did not produce new valid acceptance evidence${renewed ? `. ${runProblem(latest, schedule.now)}` : ""}`,
        });
    }

    const block = (task: ResumeTask, { changed = [], reason }: Verdict) =>
      set(task, {
        status: "blocked",
        changed,
        reason: `Evidence or dependencies changed during resume; new verification is required. ${reason}`,
      });
    // A later task can change the files around an earlier one, or its inputs.
    // So there is one more round of rechecks, parents first. What fails in it
    // is blocked.
    if (acted) schedule.look();
    const ran = checks.checksRun;
    for (const task of tasks.filter(accepted)) {
      const { status, reason } = task;
      const verdict = schedule.snapshot.isCurrent()
        ? schedule.judge(task)
        : { status: "blocked" as const, reason: "The plan has changed" };
      if (verdict.due === "recheck") await recheck(task);
      else if (verdict.status !== "reused") set(task, verdict);
      else if (status === "completed") {
        // What this command did for the task says more than "reused".
        const { changed = [] } = verdict;
        if (!schedule.recheck && changed.length > 0)
          set(task, {
            status,
            changed,
            reason: `${reason}. Nobody has checked what changed after that: ${listed(changed)}`,
          });
      }
      if (!accepted(task)) block(task, task);
    }
    // The checks of that round can have changed files too, such as those of two
    // formatters that do not agree. More rounds would never settle that, so
    // this only looks.
    if (checks.checksRun > ran)
      for (const task of tasks.filter(accepted)) {
        const verdict = schedule.judge(task, "last look");
        if (!accepted(verdict)) block(task, verdict);
      }
    atomicWriteJson(progressReportPath, report);
    return report;
  } finally {
    release();
  }
}
