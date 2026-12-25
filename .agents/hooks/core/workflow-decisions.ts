/**
 * oh-my-agent — which decisions a /work or /ultrawork run has not recorded.
 *
 * An agent records them with `oma state emit`, and it can forget one. The run
 * receipts show what was due: a review that finished has a verdict, and a repair
 * after it has a choice. The Stop hook asks for the missing ones when the run
 * ends, and `oma state verify` names them where no Stop hook does.
 */

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import {
  isNonblankEventText,
  validateEventEnvelope,
} from "./event-contract.ts";
import { notesDir } from "./fs-utils.ts";
import { projectStateDir, readEvents } from "./state-core.ts";

export interface MissingDecision {
  /** Its workflow and checkpoint, such as `work.qa-verdict`. */
  subject: string;
  /** What it is about, such as `review round 2`. */
  instanceId: string;
}

interface DueDecision extends MissingDecision {
  /** From when to when it was on, as far as the receipts say. */
  from: string;
  to?: string;
}

/** What this module reads of a run receipt. Its times are ISO strings in UTC. */
interface AgentRun {
  sessionId: string;
  lineageId?: string;
  taskId: string;
  goalId?: string;
  agentId: string;
  status: string;
  startedAt: string;
  finishedAt?: string;
}

const isReview = ({ agentId }: AgentRun) => /^qa(?:-reviewer)?$/.test(agentId);

/** True for two attempts of the same task. */
const sameTask = (a: AgentRun, b: AgentRun) =>
  (a.goalId ?? a.taskId) === (b.goalId ?? b.taskId) &&
  (a.lineageId ?? a.sessionId) === (b.lineageId ?? b.sessionId);

/** The ids of the tasks in the plan of a session; none without a plan. */
function planTaskIds(projectDir: string, sessionId: string): string[] {
  try {
    const file = join(
      projectDir,
      ".agents",
      "results",
      `plan-${sessionId}.json`,
    );
    const { tasks } = JSON.parse(readFileSync(file, "utf-8")) as {
      tasks: { id: string }[];
    };
    return tasks.map(({ id }) => id);
  } catch {
    return [];
  }
}

/**
 * The ids of this run: the session, and the id that a loaded plan or an
 * interrupted run gave it. The notes under such an id name the session.
 */
function runIds(projectDir: string, sid: string): string[] {
  const dir = notesDir(projectDir);
  if (!existsSync(dir)) return [sid];
  const named = readdirSync(dir).flatMap((file) => {
    const id = /^session-(?:work|ultrawork|oma-mode)-(.+)\.md$/.exec(file)?.[1];
    return id && readFileSync(join(dir, file), "utf-8").includes(sid)
      ? [id]
      : [];
  });
  return [...new Set([sid, ...named])];
}

/** The runs of tasks that stand in the plan of these ids, reviews included. */
function plannedRuns(projectDir: string, ids: string[]): AgentRun[] {
  const dir = join(projectStateDir(projectDir), "agent-runs");
  if (!existsSync(dir)) return [];
  const plans = new Map(ids.map((id) => [id, planTaskIds(projectDir, id)]));
  return readdirSync(dir)
    .filter((file) => /^(?!_).*(?<!\.claim)\.json$/.test(file))
    .flatMap((file): AgentRun[] => {
      try {
        return [JSON.parse(readFileSync(join(dir, file), "utf-8"))];
      } catch {
        return [];
      }
    })
    .filter(({ sessionId, taskId }) => plans.get(sessionId)?.includes(taskId));
}

/** A verdict for each review round, and a choice for each one with a repair. */
function dueInWork(runs: AgentRun[], completed: boolean): DueDecision[] {
  const work = runs.filter((run) => !isReview(run));
  const reviews = runs
    .filter((run) => isReview(run) && run.status === "completed")
    .map((run) => ({ ...run, finishedAt: run.finishedAt ?? run.startedAt }))
    .sort((a, b) => a.finishedAt.localeCompare(b.finishedAt));
  // A plan can hold other tasks for `qa`. The review repeats, or it comes last.
  const rounds = reviews
    .map((review) => reviews.filter((run) => sameTask(run, review)))
    .reduce((most, some) => (some.length >= most.length ? some : most), [])
    .map(({ finishedAt }) => finishedAt);
  if (rounds.length === 0 && completed && runs.length > 0)
    return [
      {
        subject: "work.qa-verdict",
        instanceId: "the review of the merged result",
        from: "",
      },
    ];

  return rounds.flatMap((from, index) => {
    const to = rounds[index + 1];
    const repaired = work.some(
      (run) =>
        run.startedAt >= from &&
        (!to || run.startedAt < to) &&
        work.some(
          (earlier) => earlier.startedAt < from && sameTask(earlier, run),
        ),
    );
    return [
      "work.qa-verdict",
      ...(repaired ? ["work.remediation-choice"] : []),
    ].map((subject) => ({
      subject,
      instanceId: `review round ${index + 1}`,
      from,
      to,
    }));
  });
}

function dueInUltrawork(runs: AgentRun[], completed: boolean): DueDecision[] {
  return [
    ...(completed || runs.length > 0
      ? [
          {
            subject: "ultrawork.plan-approved",
            instanceId: "the approved plan",
          },
        ]
      : []),
    ...(completed
      ? [
          {
            subject: "ultrawork.refine-outcome",
            instanceId: "the REFINE phase",
          },
        ]
      : []),
  ].map((decision) => ({ ...decision, from: "" }));
}

/**
 * The decisions that a run of `workflow` in session `sid` should have recorded
 * by now and has not. `completed` is false for a run that ended before its last
 * step. /oma-mode is asked for those of the workflow that it ran.
 */
export function missingDecisions(args: {
  projectDir: string;
  sid: string;
  workflow: string;
  completed: boolean;
}): MissingDecision[] {
  const { projectDir, sid, workflow, completed } = args;
  const ids = runIds(projectDir, sid);
  const made = ids
    .flatMap((id) => readEvents(projectDir, id).filter((e) => e.sid === id))
    .filter(
      (event) =>
        event.kind === "decision.made" &&
        validateEventEnvelope(event).length === 0 &&
        isNonblankEventText(event.payload?.instanceId),
    );
  const ranUltrawork =
    workflow === "ultrawork" ||
    (workflow === "oma-mode" &&
      made.some(
        ({ payload }) =>
          String(payload?.subject).startsWith("ultrawork.") ||
          (payload?.subject === "oma-mode.route-selection" &&
            /\bultrawork\b/i.test(String(payload.decision))),
      ));
  const planned = plannedRuns(projectDir, ids);
  const due = ranUltrawork
    ? dueInUltrawork(planned, completed)
    : dueInWork(planned, completed);

  return [...new Set(due.map(({ subject }) => subject))].flatMap((subject) => {
    const expected = due.filter((decision) => decision.subject === subject);
    const recorded = made.filter(
      ({ ts, payload }) =>
        payload?.subject === subject && ts >= (expected[0]?.from ?? ""),
    );
    // One that came late counts for an earlier round.
    const lacking =
      expected.length -
      new Set(recorded.map(({ payload }) => payload?.instanceId)).size;
    return expected
      .filter(
        ({ from, to }) =>
          !recorded.some(({ ts }) => ts >= from && (!to || ts < to)),
      )
      .slice(0, Math.max(0, lacking))
      .map(({ instanceId }) => ({ subject, instanceId }));
  });
}
