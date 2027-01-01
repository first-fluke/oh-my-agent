import { randomUUID } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, unlinkSync } from "node:fs";
import { hostname } from "node:os";
import { join, resolve } from "node:path";
import { withStateIndexLock } from "../../../.agents/hooks/core/state-index-lock.ts";
import type { CheckExecution } from "../io/command-execution.js";
import { joinNames } from "../utils/join-names.js";
import { isProcessAlive } from "../utils/process-alive.js";
import {
  type AgentRun,
  canRepairEvidence,
  classifyRunFailure,
  evidenceFailureHandoff,
  goalRuns,
  isAtWork,
  listAgentRuns,
  publishDecision,
  restoreCommands,
} from "./agent-results.js";
import { claimedLater } from "./delivered-files.js";
import { atomicWriteJson } from "./events.js";
import { type ChangedDelivery, claimedAs, hasLeft } from "./file-claims.js";
import { runtimeStateDir } from "./project-runtime.js";
import { isRecorded, Recheck } from "./recheck.js";
import {
  type Evidence,
  evidenceRoot,
  FilesNow,
  listed,
  rerunHint,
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
  /** Run failed checks again, wherever they failed, although no file changed. */
  rerunFailed?: boolean;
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
  schedule.judgeAll();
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
  now: FilesNow;
  private readonly known = new Map<ResumeTask, Evidence>();
  /** Tasks for which this command can do no more, whatever others do. */
  readonly over = new Set<ResumeTask>();
  /** Runs whose recheck has not settled them. Another one would not either. */
  readonly unsettled = new Set<string>();

  constructor(
    private readonly root: string,
    private readonly sessionId: string,
    { maxAttempts = 3, recheck = true, rerunFailed = false }: ResumeRules,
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
    this.now = new FilesNow(
      () => this.runs,
      rerunFailed ? new Date().toISOString() : undefined,
    );
    this.look(this.now);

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
        // Until somebody has judged it, nothing counts on this task.
        status: "blocked",
        checksRun: 0,
        changed: [],
        notes: [],
        reason: "Nobody has decided about this task yet",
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
    this.known.clear();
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

  /** A task and all that it builds on, also through others. */
  private chain(task: ResumeTask, seen = new Set<ResumeTask>()) {
    seen.add(task);
    for (const parent of this.parents(task, (one) => !seen.has(one)))
      this.chain(parent, seen);
    return [...seen];
  }

  /** What the last run of a task proves on the files as they are. */
  private evidence(task: ResumeTask): Evidence {
    const run = this.latest(task.taskId);
    const evidence =
      this.known.get(task) ??
      (run
        ? weigh(run, this.now, this.parentRuns(task))
        : { state: "refused" as const });
    this.known.set(task, evidence);
    return evidence;
  }

  /**
   * What keeps the claim of a task from being accepted, whatever its parents
   * are: its checks, its work, or only files that nobody stands for.
   */
  lacks(task: ResumeTask): Pick<ResumeTask, "due"> & {
    files: ChangedDelivery[];
  } {
    const evidence = this.evidence(task);
    if (evidence.state === "current") return { files: [] };
    if (evidence.state === "refused") return { due: "agent", files: [] };
    const { files } = evidence;
    if (evidence.state === "changed") return { files };
    // Without a recheck, the inputs alone decide.
    if (!this.recheck && evidence.inputsCurrent) return { files };
    const { runId = "" } = this.latest(task.taskId) ?? {};
    return this.recheck && !this.unsettled.has(runId)
      ? { due: "recheck", files }
      : { due: "agent", files: [] };
  }

  /**
   * Whether a claim of a task can settle these files of another one, because its
   * last run has left them as they are. When no agent is going to run for it any
   * more, that is only the claim that it has.
   */
  private canSettle(
    task: ResumeTask,
    files: ChangedDelivery[],
    { taskId }: ResumeTask,
  ): boolean {
    if (files.length === 0) return true;
    const last = this.latest(task.taskId);
    const owner = this.latest(taskId);
    if (!last || !owner) return false;
    const { due } = this.lacks(task);
    return files.every(
      (file) =>
        hasLeft(last, owner, file) &&
        (due === "agent" || claimedAs(last, file.name) === file.current),
    );
  }

  /**
   * What holds a task up in a parent, and in all that this one builds on. Files
   * that the last run of the task has left changed do not: only its own claim
   * can settle them, and otherwise both would wait for each other for ever.
   */
  private holdUps(task: ResumeTask, parent = task) {
    return this.chain(parent).flatMap((one) => {
      if (one === task || accepted(one)) return [];
      const { due, files } = this.lacks(one);
      const settled = !this.over.has(one) && this.canSettle(task, files, one);
      if (settled && !due) return [];
      return [{ task: one, onlyRecheck: settled && due === "recheck" }];
    });
  }

  /** The parents that a task has to wait for. */
  hindrances(task: ResumeTask): ResumeTask[] {
    // Whoever goes before a parent has to know whether the checks between them
    // hold. So a task between them can have its recheck before that parent, too.
    const children =
      this.lacks(task).due === "recheck"
        ? this.tasks.filter(
            (one) => one.status === "ready" && this.chain(one).includes(task),
          )
        : [];
    return this.parents(
      task,
      (parent) =>
        !accepted(parent) &&
        [task, ...children].every(
          (one) => this.holdUps(one, parent).length > 0,
        ),
    );
  }

  /** The runs for the goal of a task. They count as its attempts. */
  private history({ taskId }: ResumeTask): AgentRun[] {
    const { plan } = this.snapshot;
    const goalId = plan.tasks.find(({ id }) => id === taskId)?.goal_id;
    return goalRuns(this.runs, this.lineageId, goalId ?? taskId);
  }

  /** What is wrong with the last run of a task, and what a person can try. */
  problem(task: ResumeTask): string {
    const run = this.latest(task.taskId);
    if (!run) return "Task has not run";
    const evidence = this.evidence(task);
    return [
      runProblem(run, this.now, this.parentRuns(task)),
      ...(evidence.state === "refused" && evidence.failed
        ? [rerunHint(run, evidence.failed)]
        : []),
    ].join(". ");
  }

  /** What is wrong with the claim or the files of a task whose checks hold. */
  private evidenceFailure(task: ResumeTask): string | undefined {
    const history = this.history(task);
    const last = history.at(-1);
    if (
      !last ||
      classifyRunFailure(last, this.now) !== "WORKFLOW_EVIDENCE_FAILURE"
    )
      return undefined;
    const { max_attempts } = this.snapshot.plan;
    const repairLeft = canRepairEvidence(history, max_attempts);
    return evidenceFailureHandoff(last, repairLeft, this.now);
  }

  /** Why no agent may start for a task. */
  private obstacle(task: ResumeTask): string | undefined {
    const contract = this.snapshot.taskContract(task.taskId);
    if (contract?.retry_policy !== "safe")
      return "A current contract with retry_policy=safe is required for automatic execution";
    if (!task.prompt || !task.agentId)
      return "No replayable prompt/agent is recorded in the run or plan";
    return this.history(task).length >= this.maxAttempts
      ? "Attempt limit reached"
      : undefined;
  }

  /**
   * The verdict for a task when the last run of another one has left its files
   * as they are, and that one is not done. Then it goes first, or a person has
   * to settle it first. Nothing when it waits for this task itself.
   */
  private leftByAnother(
    task: ResumeTask,
    files: ChangedDelivery[],
  ): Verdict | undefined {
    const owner = this.latest(task.taskId);
    if (!owner || files.length === 0) return undefined;
    const others = this.tasks.filter(
      (one) =>
        one !== task && !accepted(one) && this.canSettle(one, files, task),
    );
    // One without an end can have changed any file. Another one says that it did.
    const ended = (one: ResumeTask) =>
      this.latest(one.taskId)?.finishedAt !== undefined;
    const known = [
      ...others.filter(ended),
      ...others.filter((one) => !ended(one)),
    ];
    const ready = known.find(({ status }) => status === "ready");
    const other =
      ready ??
      known.find((one) =>
        this.holdUps(one).every(
          (held) => held.onlyRecheck || !this.chain(held.task).includes(task),
        ),
      );
    if (!other) return undefined;

    const { taskId } = other;
    const names = listed(files.map(({ name }) => name));
    const many = files.length > 1;
    const cause = ended(other)
      ? `its last run has left ${names} changed`
      : `its last run ${other.status === "running" ? "has no end on record" : "stopped without a claim"}, and ${names} ${many ? "are" : "is"} not what was claimed`;
    const after = `This task holds again once OMA has accepted a claim of ${taskId} that names the ${many ? "files" : "file"}`;
    if (ready)
      return {
        status: "ready",
        due: "recheck",
        reason: `${taskId} goes first, because ${cause}. ${after}`,
      };
    const restore = restoreCommands(
      files.map((file) => ({ ...file, owner })),
      this.runs,
    );
    return {
      status: "blocked",
      reason: [
        `${taskId} has to be settled first, because ${cause}. ${after}`,
        ...(restore.length > 0
          ? [
              `Only when nobody goes on with ${taskId}: ${joinNames(restore)} ${restore.length > 1 ? "bring" : "brings"} the claimed content back`,
            ]
          : []),
      ].join(". "),
    };
  }

  /**
   * Judge these tasks until nothing changes any more. A task can depend on a
   * later one that has left its files changed, so one round is not enough. All
   * of them begin as blocked, and whatever waits in a circle stays so.
   */
  judgeAll(tasks = this.tasks): void {
    for (const task of tasks) task.status = "blocked";
    let changed = true;
    // A status only gets better in this, so it ends long before the last round.
    for (let round = 0; changed && round <= 2 * tasks.length; round++) {
      changed = false;
      for (const task of tasks) {
        const { status } = task;
        this.set(task, this.judge(task));
        changed ||= task.status !== status;
      }
    }
  }

  set(task: ResumeTask, { changed = [], ...verdict }: Verdict): void {
    delete task.due;
    Object.assign(task, verdict);
    // The files that made a recheck necessary stay in the report of a command.
    if (changed.length > 0 || task.checksRun === 0) task.changed = changed;
    task.notes = this.latest(task.taskId)?.notes ?? [];
    this.report.ok = this.tasks.every(accepted);
  }

  /**
   * Decide about a task on the runs and files as they are. In the last look,
   * only files that Git has count around the inputs: the checks of two tasks can
   * write the same report, each in its own way.
   */
  judge(task: ResumeTask, lastLook = false): Verdict {
    const run = this.latest(task.taskId);
    if (run && isAtWork(run))
      return {
        status: "running",
        reason:
          "An attempt is still active or has no process liveness evidence",
      };
    const names = (tasks: ResumeTask[]) =>
      listed(tasks.map(({ taskId }) => taskId));
    const waiting = this.hindrances(task);
    const stuck = waiting.filter(
      (parent) =>
        parent.status !== "ready" &&
        this.holdUps(task, parent).some(({ onlyRecheck }) => !onlyRecheck),
    );
    const evidence = this.evidence(task);
    const changed = evidence.state === "open" ? evidence.changed : [];
    const { due, files } = this.lacks(task);
    const left = this.leftByAnother(task, files);
    const blocked: Verdict | undefined =
      stuck.length > 0
        ? {
            status: "blocked",
            changed,
            reason: [
              `A dependency is blocked, failed or still running: ${names(stuck)}`,
              ...(left?.status === "blocked" ? [left.reason] : []),
            ].join(". "),
          }
        : undefined;

    if (this.recheck && (evidence.state === "current" || due === "recheck")) {
      if (blocked) return blocked;
      if (waiting.length > 0)
        return {
          status: "ready",
          due: "recheck",
          changed,
          reason: `Dependency evidence changed (${names(waiting)}); dependent work must be verified again`,
        };
      const settled =
        lastLook &&
        run &&
        evidence.state === "open" &&
        evidence.inputsCurrent &&
        evidence.files.length === 0 &&
        trackedFiles(evidenceRoot(run), changed).length === 0;
      if (evidence.state === "open" && !settled) {
        const next =
          left?.reason ??
          `somebody has to decide about ${listed(files.map(({ name }) => name))}: not what was claimed`;
        return {
          status: "ready",
          due: "recheck",
          changed,
          reason: [
            `A recheck is due, because ${evidence.because}`,
            ...(evidence.elsewhere.length > 0
              ? [`OMA runs ${listed(evidence.elsewhere)} once more here`]
              : []),
            ...(files.length > 0 ? [`After that, ${next}`] : []),
          ].join(". "),
        };
      }
      return this.reused(run);
    }
    let problem: string | undefined;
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
    }

    if (left && !due) return blocked ?? { ...left, changed };
    const failure = this.evidenceFailure(task);
    if (failure) return { status: "blocked", reason: failure };
    problem ??= this.problem(task);
    const obstacle = this.obstacle(task);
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
    /** What this command did for tasks whose parents were not accepted yet. */
    const done = new Map<ResumeTask, Verdict>();
    /** Accept a task, or note that it is as soon as its parents are. */
    const accept = (task: ResumeTask, verdict: Verdict) => {
      done.set(task, verdict);
      const waits = schedule.hindrances(task).length > 0;
      set(task, waits ? schedule.judge(task) : verdict);
    };
    /** Run the open checks of a task, and decide about its claim after that. */
    const recheck = async (task: ResumeTask) => {
      const run = schedule.latest(task.taskId);
      if (!run) return;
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
      if (evidence.state === "current" && task.checksRun > 0)
        accept(task, {
          status: "completed",
          changed,
          reason: [
            `Accepted after a recheck, because ${decision.run.recheck?.because}`,
            ...claimedLater(decision.run, decision.now),
          ].join(". "),
        });
      else if (evidence.state === "open" && evidence.inputsCurrent) {
        schedule.over.add(task);
        set(task, {
          status: "blocked",
          changed: evidence.changed,
          reason: `The checks passed, but something goes on changing: ${evidence.because}. Resume again when nobody works in this folder`,
        });
      } else {
        if (evidence.state === "open") schedule.unsettled.add(run.runId);
        const verdict = schedule.judge(task);
        set(task, { ...verdict, changed });
      }
    };

    const block = (task: ResumeTask, { changed = [], reason }: Verdict) =>
      set(task, {
        status: "blocked",
        changed,
        reason: `Evidence or dependencies changed during resume; new verification is required. ${reason}`,
      });
    /** The tasks for which this command has started an agent, each one once. */
    const started = new Set<ResumeTask>();
    let acted = false;
    /** Do what can be done for a task now. The rest waits for another round. */
    const turn = async (task: ResumeTask) => {
      if (!schedule.snapshot.isCurrent()) {
        schedule.over.add(task);
        return set(task, {
          status: "blocked",
          reason:
            "Plan changed during resume; review the new plan before retrying",
        });
      }
      const verdict = schedule.judge(task);
      set(task, (accepted(verdict) && done.get(task)) || verdict);
      if (schedule.hindrances(task).length > 0) return;
      // The evidence of a claim can be complete before anybody records it.
      const run = schedule.latest(task.taskId);
      const recorded =
        !schedule.recheck || (run && isRecorded(run, schedule.now));
      if (
        schedule.lacks(task).due === "recheck" ||
        (accepted(task) && !recorded)
      ) {
        await recheck(task);
        acted = true;
        // An agent has to wait for more than a check does.
        if (schedule.hindrances(task).length > 0) return;
      }
      if (task.due !== "agent" || !dispatch) return;
      if (started.has(task)) {
        schedule.over.add(task);
        return block(task, task);
      }

      const code = await dispatch(task);
      started.add(task);
      acted = true;
      schedule.look();
      const latest = schedule.latest(task.taskId);
      const renewed = latest && latest.runId !== task.previousRunId;
      if (renewed && code === 0) {
        const { due, files } = schedule.lacks(task);
        if (due === "recheck") await recheck(task);
        else if (!due && files.length === 0)
          accept(task, {
            status: "completed",
            reason: "New acceptance evidence recorded",
          });
        if (done.has(task) || schedule.over.has(task)) return;
      }
      schedule.over.add(task);
      set(task, {
        status: "failed",
        reason: `Retry did not produce new valid acceptance evidence${renewed ? `. ${schedule.problem(task)}` : ""}`,
      });
    };

    // A task can wait for a later one that has left its files changed. So there
    // is another round for what is open, as long as something gets done.
    schedule.judgeAll();
    const open = () =>
      tasks.filter((task) => !accepted(task) && !schedule.over.has(task));
    const progress = () => started.size + done.size - open().length;
    let before: number;
    let round = tasks;
    do {
      before = progress();
      for (const task of round) await turn(task);
      round = open();
    } while (progress() > before);
    schedule.judgeAll(round);

    // A later task can change the files around an earlier one, or its inputs.
    // So there is one more round of rechecks, parents first. What fails in it
    // is blocked.
    if (acted) schedule.look();
    const ran = checks.checksRun;
    for (const task of tasks.filter(accepted)) {
      const { status, reason } = task;
      const verdict: Verdict = schedule.snapshot.isCurrent()
        ? schedule.judge(task)
        : { status: "blocked", reason: "The plan has changed" };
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
        const verdict = schedule.judge(task, true);
        if (!accepted(verdict)) block(task, verdict);
      }
    atomicWriteJson(progressReportPath, report);
    return report;
  } finally {
    release();
  }
}
