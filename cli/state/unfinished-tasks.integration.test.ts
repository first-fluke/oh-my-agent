/**
 * What `oma agent resume` does when the last run of an unfinished task has left
 * a delivered file of other tasks changed. Only its next claim can settle that,
 * so it goes on before the tasks that it builds on are accepted again.
 */
import { rmSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  check,
  studyTask,
  useStudyProject,
} from "./__fixtures__/study-project.js";
import {
  type AgentClaim,
  type AgentRun,
  handover,
  updateAgentRun,
  verifyRequiredChecks,
} from "./agent-results.js";
import type { ResumeProgressReport, ResumeTask } from "./agent-resume.js";
import { restoreDelivered } from "./delivered-files.js";

// How a check runs in a process group of its own, and how that ends, is in
// execution-lifecycle.integration.test.ts.
vi.mock("../io/owned-process.js", async () =>
  (await import("../test/agent-execution-fixture.js")).ownedProcessFixture(),
);
vi.mock("../io/subagent-process.js", async () =>
  (await import("../test/agent-execution-fixture.js")).subagentProcessFixture(),
);

describe("resume after an unfinished task", () => {
  const app = useStudyProject();
  const log = "CHANGELOG.md";
  const partial: Partial<AgentClaim> = {
    status: "partial",
    unresolved: ["The example is missing"],
  };

  /** Tasks without `inputs`, so every change of a file counts for all of them. */
  const plan = (...tasks: Record<string, unknown>[]) =>
    app.plan(
      ...tasks.map((task) =>
        studyTask({
          required_checks: [check("suite", "-e", "0")],
          inputs: undefined,
          ...task,
        }),
      ),
    );
  /** What an agent does: a line in the changelog, the checks, the claim. */
  const work = (id: string, claim: Partial<AgentClaim> = {}) => {
    const run = app.begin(id);
    app.write(log, `${app.read(log)}line ${run.sequence}\n`);
    verifyRequiredChecks(app.dir, run.runId);
    return app.finish(run, { artifacts: [log], ...claim });
  };
  /** Three tasks in a row, and the first two are accepted. */
  const begin = (three: Record<string, unknown> = {}) => {
    plan(
      { id: "one" },
      { id: "two", dependencies: ["one"] },
      { id: "three", dependencies: ["two"], ...three },
    );
    return { one: work("one"), two: work("two") };
  };
  /** An agent for `resume` to start. */
  const agent = (does: (task: ResumeTask) => unknown = (t) => work(t.taskId)) =>
    vi.fn(async (task: ResumeTask) => {
      does(task);
      return 0;
    });
  const started = (dispatch: ReturnType<typeof agent>) =>
    dispatch.mock.calls.map(([{ taskId }]) => taskId);
  const statuses = ({ tasks }: ResumeProgressReport) =>
    tasks.map(({ status, due }) => (due ? `${status}, ${due}` : status));
  const reasons = ({ tasks }: ResumeProgressReport) =>
    tasks.map(({ reason }) => reason);
  /** Give a run without an end the process of its agent. */
  const setProcess = ({ runId }: AgentRun, pid: number) =>
    updateAgentRun(app.dir, runId, (record) => {
      record.runnerPid = pid;
    });
  const DEAD = 2147483647;

  const left = `its last run has left ${log} changed`;
  const holdsAgain =
    "This task holds again once OMA has accepted a claim of three that names the file";

  beforeEach(() => {
    vi.spyOn(console, "error").mockImplementation(() => {});
    app.write(log, "");
    app.commit();
  });
  afterEach(() => {
    vi.restoreAllMocks();
  });

  describe("goes on with it before the tasks that it builds on", () => {
    it.each<[string, string, () => unknown]>([
      ["names the file, but is partial", left, () => work("three", partial)],
      [
        "does not name the file",
        left,
        () => work("three", { ...partial, artifacts: [] }),
      ],
      [
        "ended with the computer",
        `its last run stopped without a claim, and ${log} is not what was claimed`,
        () => {
          setProcess(app.begin("three"), DEAD);
          app.write(log, "half a line\n");
        },
      ],
    ])("whose last run %s", async (_, cause, last) => {
      begin();
      last();
      const goesFirst = `three goes first, because ${cause}. ${holdsAgain}`;
      expect(app.resume("one").reason).toBe(
        `A recheck is due, because ${log} is not as it was when suite ran. After that, ${goesFirst}`,
      );
      // Without agents, OMA can run nothing but the check of the first two.
      const decided = await app.decide();
      expect(statuses(decided)).toEqual([
        "ready, recheck",
        "ready, recheck",
        "ready, agent",
      ]);
      expect(reasons(decided).slice(0, 2)).toEqual([goesFirst, goesFirst]);

      const dispatch = agent();
      const done = await app.decide({ dispatch });
      expect(started(dispatch)).toEqual(["three"]);
      expect(statuses(done)).toEqual(["completed", "completed", "completed"]);
      expect(await app.decide()).toMatchObject({ ok: true, checksRun: 0 });
    });

    it("when it only waits for its check", async () => {
      begin();
      const run = app.begin("three");
      app.write(log, "of three\n");
      app.finish(run, { artifacts: [log] });
      const done = await app.decide();
      expect(done).toMatchObject({ ok: true, checksRun: 1 });
      expect(statuses(done)).toEqual(["completed", "completed", "completed"]);
      expect(await app.decide()).toMatchObject({ ok: true, checksRun: 0 });
    });

    it("when a task between them has nothing to do with the file", async () => {
      plan(
        { id: "one" },
        { id: "two", dependencies: ["one"] },
        { id: "three", dependencies: ["two"] },
      );
      work("one");
      const between = app.begin("two");
      verifyRequiredChecks(app.dir, between.runId);
      app.finish(between);
      work("three", partial);
      const dispatch = agent();
      expect(await app.decide({ dispatch })).toMatchObject({ ok: true });
      expect(started(dispatch)).toEqual(["three"]);
    });

    it("when a task that has never run stands before it", async () => {
      plan(
        { id: "one" },
        { id: "two", dependencies: ["one"] },
        { id: "new", dependencies: ["two"] },
        { id: "three", dependencies: ["one"] },
      );
      work("one");
      work("two");
      work("three", partial);
      const dispatch = agent();
      expect(await app.decide({ dispatch })).toMatchObject({ ok: true });
      expect(started(dispatch)).toEqual(["three", "new"]);
    });

    it("when it brings the claimed content back", async () => {
      const { two } = begin();
      work("three", partial);
      const dispatch = agent(({ taskId }) => {
        const run = app.begin(taskId);
        restoreDelivered(two);
        verifyRequiredChecks(app.dir, run.runId);
        app.finish(run);
      });
      expect(await app.decide({ dispatch })).toMatchObject({ ok: true });
    });

    it("when no check may run", async () => {
      const inputs = ["lib"];
      plan(
        { id: "one", inputs },
        { id: "three", inputs, dependencies: ["one"] },
      );
      work("one");
      work("three", partial);
      const recheck = false;
      expect(await app.decide({ recheck })).toMatchObject({
        tasks: [
          {
            status: "ready",
            due: "recheck",
            reason: `three goes first, because ${left}. ${holdsAgain}`,
          },
          { status: "ready", due: "agent" },
        ],
      });
      expect(await app.decide({ recheck, dispatch: agent() })).toMatchObject({
        ok: true,
        checksRun: 0,
      });
    });
  });

  it.each<[string, string, () => unknown, number?]>([
    [
      "is manual",
      left,
      () => {
        begin({ retry_policy: "manual" });
        work("three", partial);
      },
    ],
    [
      "has no attempt left",
      left,
      () => {
        begin();
        work("three", partial);
      },
      1,
    ],
    [
      "may be at work",
      `its last run has no end on record, and ${log} is not what was claimed`,
      () => {
        begin();
        app.begin("three");
        app.write(log, "of three\n");
      },
    ],
    [
      "waits for a person",
      left,
      () => {
        plan(
          { id: "one" },
          { id: "two", dependencies: ["one"] },
          { id: "zero", retry_policy: "manual" },
          { id: "three", dependencies: ["two", "zero"] },
        );
        work("one");
        work("two");
        work("three", partial);
      },
    ],
  ])(
    "names it as the one to settle when it %s",
    async (_, cause, setup, maxAttempts) => {
      setup();
      const dispatch = agent();
      const decided = await app.decide({ dispatch, maxAttempts });
      expect(dispatch).not.toHaveBeenCalled();
      expect(statuses(decided).slice(0, 2)).toEqual(["blocked", "blocked"]);
      for (const reason of reasons(decided).slice(0, 2)) {
        expect(reason).toContain(
          `three has to be settled first, because ${cause}. ${holdsAgain}. Only when nobody goes on with three: oma agent restore `,
        );
        expect(reason).not.toContain("WORKFLOW_EVIDENCE_FAILURE");
      }
    },
  );

  describe("asks a person about the file", () => {
    const asks = (about = log) => ({
      status: "blocked",
      reason: expect.stringMatching(
        `^WORKFLOW_EVIDENCE_FAILURE.*${about} \\(SHA-256 at the claim`,
      ),
    });

    it("when the next run of the task does not name it either", async () => {
      begin();
      work("three", partial);
      const dispatch = agent(({ taskId }) => work(taskId, { artifacts: [] }));
      const { tasks } = await app.decide({ dispatch });
      expect(started(dispatch)).toEqual(["three"]);
      expect(tasks[0]).toMatchObject(asks());
      expect(tasks[2]?.status).toBe("blocked");
    });

    it("when somebody has changed it after the last run", async () => {
      begin();
      work("three", partial);
      app.write(log, "by a person\n");
      const dispatch = agent();
      const { tasks } = await app.decide({ dispatch });
      expect(dispatch).not.toHaveBeenCalled();
      expect(tasks[0]).toMatchObject(asks());
    });

    it("when the last run has found it so", async () => {
      begin();
      app.write(log, "by a person\n");
      app.finish(app.begin("three"), partial);
      const dispatch = agent();
      const { tasks } = await app.decide({ dispatch });
      expect(dispatch).not.toHaveBeenCalled();
      expect(tasks[0]).toMatchObject(asks());
      expect(handover(app.dir, app.begin("three"))).not.toContain(log);
    });

    it("when it is the report of another task", async () => {
      const report = ".agents/results/result-one.md";
      plan({ id: "one" }, { id: "three", dependencies: ["one"] });
      app.write(report, "Two findings\n");
      work("one", { artifacts: [report] });
      app.write(report, "No findings\n");
      work("three", { ...partial, artifacts: [report] });
      const { tasks } = await app.decide();
      expect(tasks[0]).toMatchObject(asks(report));
    });

    // Three has broken the check of two. So two needs an agent, which waits for
    // one, one waits for three, and three waits for two.
    it("when all of them would wait for each other", async () => {
      const usage = "docs/usage.md";
      const reads = `require("node:fs").readFileSync("${usage}")`;
      plan(
        { id: "one" },
        {
          id: "two",
          dependencies: ["one"],
          required_checks: [check("docs", "-e", reads)],
        },
        { id: "three", dependencies: ["two"] },
      );
      work("one");
      const two = work("two");
      rmSync(join(app.dir, usage));
      work("three", partial);
      const dispatch = agent(({ taskId }) => {
        app.write(usage, "Again\n");
        work(taskId);
      });
      const decided = await app.decide({ dispatch });
      expect(dispatch).not.toHaveBeenCalled();
      expect(statuses(decided)).toEqual(["blocked", "blocked", "blocked"]);
      expect(decided.tasks[0]).toMatchObject(asks());
      restoreDelivered(two);
      expect(await app.decide({ dispatch })).toMatchObject({ ok: true });
      expect(started(dispatch)).toEqual(["two", "three"]);
    });
  });

  describe("tells the next run of the task", () => {
    const words = "An earlier run has worked on this task. The last run";
    const claims =
      "Your claim has to name it as it is then, in artifacts or in changedFiles, because nobody else stands for it. Or bring the claimed content back: oma agent restore";

    it("which files the last one has left changed", () => {
      const { two } = begin();
      work("three", { ...partial, artifacts: [] });
      expect(handover(app.dir, app.begin("three"))).toBe(
        `${words} is partial: it has the open point "The example is missing". It has left a delivered file of one and two changed: ${log}. ${claims} ${two.runId} ${log}.`,
      );
    });

    it("which files one without an end can have changed", () => {
      const { two } = begin();
      const last = app.begin("three");
      app.write(log, "of three\n");
      const next = app.begin("three");
      expect(handover(app.dir, next)).toBe(
        `${words} has no claim on record. It has perhaps left a delivered file of one and two changed: ${log}. ${claims} ${two.runId} ${log}.`,
      );
      // While that one is at work, it has not left anything yet.
      setProcess(last, process.pid);
      expect(handover(app.dir, next)).toBe("");
    });
  });
});
