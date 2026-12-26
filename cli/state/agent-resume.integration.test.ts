/**
 * What `oma agent resume` decides after the claims, with the cases of the study:
 * docs/artifacts/verified-agent-workflows/study/harness/selftest_cases.py.
 */
import { rmSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  BUGGY,
  check,
  FIXED,
  studyTask,
  useStudyProject,
} from "./__fixtures__/study-project.js";
import {
  readAgentRun,
  resultEvidenceValid,
  updateAgentRun,
  verifyRequiredChecks,
} from "./agent-results.js";
import { restoreDelivered } from "./delivered-files.js";
import { runtimeStateDir } from "./project-runtime.js";

// These cases are about decisions. How a check runs in a process group of its
// own, and how that ends, is in execution-lifecycle.integration.test.ts.
vi.mock("../io/owned-process.js", async () =>
  (await import("../test/agent-execution-fixture.js")).ownedProcessFixture(),
);
vi.mock("../io/subagent-process.js", async () =>
  (await import("../test/agent-execution-fixture.js")).subagentProcessFixture(),
);

const usage = check("usage", "docs/usage.check.mjs");
/** Task `c` of the study: an example for the users of what `t` has made. */
const child = studyTask({
  id: "c",
  required_checks: [usage],
  inputs: ["docs"],
  dependencies: ["t"],
});
const comment = ["// Admits a request", "// Admits requests"] as const;

describe("resume without agents", () => {
  const app = useStudyProject();
  /** A run whose checks passed, and whose claim was accepted. */
  const accepted = (taskId?: string, artifacts: string[] = []) => {
    if (app.read("lib/limit.mjs").includes(BUGGY))
      app.edit("lib/limit.mjs", BUGGY, FIXED);
    const run = app.begin(taskId);
    verifyRequiredChecks(app.dir, run.runId);
    const finished = app.finish(run, { artifacts });
    if (finished.status !== "completed") throw new Error("Not accepted");
    return finished;
  };
  beforeEach(() => {
    vi.spyOn(console, "error").mockImplementation(() => {});
    app.plan(studyTask());
  });
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("accepts a claim again after an edit somewhere else (C1)", async () => {
    const { runId } = accepted();
    expect(await app.decide()).toMatchObject({
      ok: true,
      checksRun: 0,
      tasks: [{ status: "reused", changed: [], checksRun: 0 }],
    });
    app.write("README.md", "# Edited after the claim\n");
    app.commit();
    const because = "README.md changed after repro and suite ran";
    // A dry run changes nothing and runs nothing.
    const due = {
      status: "ready",
      due: "recheck",
      changed: ["README.md"],
      checksRun: 0,
      reason: `A recheck is due, because ${because}`,
    };
    expect(app.resume()).toMatchObject(due);
    expect(app.resume()).toMatchObject(due);
    expect(readAgentRun(app.dir, runId).checks).toHaveLength(2);

    expect(await app.decide()).toMatchObject({
      ok: true,
      checksRun: 2,
      tasks: [
        {
          status: "completed",
          changed: ["README.md"],
          checksRun: 2,
          reason: `Accepted after a recheck, because ${because}`,
        },
      ],
    });
    const { checks, recheck } = readAgentRun(app.dir, runId);
    expect(checks.map((receipt) => receipt.recheck)).toEqual([
      undefined,
      undefined,
      true,
      true,
    ]);
    // Later, nobody takes the claim for one that was never in doubt.
    expect(await app.decide()).toMatchObject({
      checksRun: 0,
      tasks: [
        {
          status: "reused",
          reason: `Acceptance evidence and declared inputs remain current. OMA accepted this after a recheck (${recheck?.at}), because ${because}`,
        },
      ],
    });
  });

  it("finds a change around the declared inputs that breaks the task (S12)", async () => {
    app.plan(studyTask({ inputs: ["lib/limit.mjs", "tests"] }));
    const { runId } = accepted();
    app.edit("lib/util.mjs", "offset = 0", "offset = 1");
    const failed = {
      status: "ready",
      due: "agent",
      reason:
        "The claim of the last run does not hold any more: repro failed with exit code 1 in a recheck, and lib/util.mjs had changed since it passed; lib/util.mjs changed after suite ran",
    };
    expect(await app.decide()).toMatchObject({
      ok: false,
      checksRun: 1,
      tasks: [{ ...failed, changed: ["lib/util.mjs"], checksRun: 1 }],
    });
    // `oma agent status` goes by this.
    expect(resultEvidenceValid(readAgentRun(app.dir, runId), false)).toBe(
      false,
    );
    // The check would fail again, so it does not run again.
    expect(app.resume()).toMatchObject(failed);
    expect(await app.decide()).toMatchObject({ ok: false, checksRun: 0 });
    // Without the change, everything is as it was when the checks passed.
    app.edit("lib/util.mjs", "offset = 1", "offset = 0");
    expect(await app.decide()).toMatchObject({ ok: true, checksRun: 1 });
  });

  it("decides by the declared inputs alone when no check may run", async () => {
    app.plan(studyTask({ inputs: ["lib/limit.mjs", "tests"] }));
    accepted();
    app.edit("lib/util.mjs", "offset = 0", "offset = 1");
    expect(await app.decide({ recheck: false })).toMatchObject({
      ok: true,
      checksRun: 0,
      tasks: [
        {
          status: "reused",
          changed: ["lib/util.mjs"],
          reason:
            "Acceptance evidence and declared inputs remain current. Nobody has checked this: lib/util.mjs changed after repro and suite ran",
        },
      ],
    });
  });

  it("looks for an agent when a changed input breaks the task (S6)", async () => {
    accepted();
    app.edit("lib/limit.mjs", FIXED, BUGGY);
    expect(await app.decide()).toMatchObject({
      ok: false,
      checksRun: 1,
      tasks: [{ status: "ready", due: "agent", changed: ["lib/limit.mjs"] }],
    });
  });

  it("keeps apart what a change breaks and what it does not (C3)", async () => {
    app.plan(
      studyTask(),
      studyTask({
        id: "o",
        required_checks: [check("other", "tests/other.test.mjs")],
        inputs: ["lib/other.mjs", "tests/other.test.mjs"],
      }),
    );
    accepted();
    accepted("o");
    app.edit("lib/other.mjs", "x * 2", "x * 3");
    expect(await app.decide()).toMatchObject({
      ok: false,
      tasks: [
        { taskId: "t", status: "completed", changed: ["lib/other.mjs"] },
        { taskId: "o", status: "ready", due: "agent" },
      ],
    });
  });

  describe("with a task that builds on another", () => {
    beforeEach(() => app.plan(studyTask(), child));

    it("accepts both when the parent changes and nothing breaks (P2)", async () => {
      accepted();
      accepted("c");
      app.edit("lib/limit.mjs", ...comment);
      expect(app.resume("c")).toMatchObject({
        status: "ready",
        due: "recheck",
        reason:
          "Dependency evidence changed (t); dependent work must be verified again",
      });
      expect(await app.decide()).toMatchObject({
        ok: true,
        checksRun: 3,
        tasks: [
          { taskId: "t", status: "completed", checksRun: 2 },
          { taskId: "c", status: "completed", checksRun: 1 },
        ],
      });
    });

    it("finds that the change of the parent breaks the child (S7)", async () => {
      accepted();
      accepted("c");
      app.edit("lib/limit.mjs", FIXED, `count > 0 && ${FIXED}`);
      expect(await app.decide()).toMatchObject({
        tasks: [
          { taskId: "t", status: "completed" },
          {
            taskId: "c",
            status: "ready",
            due: "agent",
            reason:
              "The claim of the last run does not hold any more: usage failed with exit code 1 in a recheck, and lib/limit.mjs had changed since it passed",
          },
        ],
      });
    });

    it("checks the child after a new run of its parent, also with the same files", async () => {
      accepted();
      accepted("c");
      accepted();
      expect(app.resume("c")).toMatchObject({
        status: "ready",
        due: "recheck",
        reason: "A recheck is due, because t has a new result since usage ran",
      });
      expect(await app.decide()).toMatchObject({
        ok: true,
        checksRun: 1,
        tasks: [{ status: "reused" }, { status: "completed" }],
      });
      expect(app.resume("c").status).toBe("reused");
    });

    it("runs no check of the child while its parent is not accepted", async () => {
      accepted();
      accepted("c");
      app.edit("lib/limit.mjs", FIXED, BUGGY);
      expect(await app.decide()).toMatchObject({
        checksRun: 1,
        tasks: [
          { taskId: "t", status: "ready", due: "agent" },
          { taskId: "c", status: "ready", checksRun: 0 },
        ],
      });
    });
  });

  it("runs a check once that several tasks have in common", async () => {
    app.plan(
      studyTask(),
      studyTask({ id: "u", inputs: ["lib/util.mjs", "tests"] }),
    );
    const first = accepted();
    const second = accepted("u");
    app.write("README.md", "# Edited after the claims\n");
    expect(await app.decide()).toMatchObject({
      ok: true,
      checksRun: 2,
      tasks: [
        { status: "completed", checksRun: 2 },
        { status: "completed", checksRun: 2 },
      ],
    });
    // Each run has its own receipts, with the hashes of its own inputs.
    const receipts = [first, second].map(
      ({ runId }) => readAgentRun(app.dir, runId).checks[2],
    );
    expect(receipts[0]?.startedAt).toBe(receipts[1]?.startedAt);
    expect(receipts[0]?.after).not.toBe(receipts[1]?.after);
  });

  describe("with checks that write around other tasks", () => {
    const writing = (id: string, script: string) =>
      studyTask({
        id,
        inputs: ["lib/limit.mjs", "tests"],
        required_checks: [
          check(
            `check-${id}`,
            "-e",
            `const fs = require("node:fs"); ${script}`,
          ),
        ],
      });
    /** A formatter that wants this end for a file around both tasks. */
    const formatting = (id: string, end: string) =>
      writing(
        id,
        `const old = fs.readFileSync("lib/other.mjs", "utf8");
const text = old.replace(/;?\\n$/, ${JSON.stringify(end)});
if (text !== old) fs.writeFileSync("lib/other.mjs", text);`,
      );

    it("does not accept what a check has changed after the last recheck", async () => {
      app.plan(formatting("a", ";\n"), formatting("b", "\n"));
      accepted("a");
      accepted("b");
      expect(await app.decide()).toMatchObject({
        ok: false,
        tasks: [
          {
            status: "blocked",
            changed: ["lib/other.mjs"],
            reason: expect.stringContaining(
              "lib/other.mjs changed after check-a ran",
            ),
          },
          { status: "completed" },
        ],
      });
      expect(app.resume("a")).toMatchObject({ due: "recheck" });
    });

    it("counts what an agent edits between two runs of a formatter", () => {
      app.plan(studyTask(), formatting("b", "\n"));
      accepted();
      const run = app.begin("b");
      verifyRequiredChecks(app.dir, run.runId);
      app.write("lib/other.mjs", "export const double = (x) => x * 3;\n");
      verifyRequiredChecks(app.dir, run.runId);
      app.finish(run);
      expect(app.resume()).toMatchObject({
        due: "recheck",
        changed: ["lib/other.mjs"],
      });
    });

    it("lets the checks of two tasks write the same report", async () => {
      const report = (id: string) =>
        writing(id, `fs.writeFileSync("cover.out", "${id}\\n");`);
      app.plan(report("a"), report("b"));
      accepted("a");
      accepted("b");
      expect((await app.decide()).ok).toBe(true);
    });

    it("knows the reports that the checks of the other tasks write", async () => {
      const report = (id: string) =>
        writing(
          id,
          `fs.writeFileSync("report-${id}.txt", String(process.hrtime.bigint()));`,
        );
      app.plan(report("a"), report("b"));
      accepted("a");
      accepted("b");
      expect((await app.decide()).ok).toBe(true);
      expect(await app.decide()).toMatchObject({
        ok: true,
        checksRun: 0,
        tasks: [{ status: "reused" }, { status: "reused" }],
      });
      // An edit of a person counts, also in a report.
      app.write("report-b.txt", "by hand\n");
      expect(app.resume("a")).toMatchObject({
        due: "recheck",
        changed: ["report-b.txt"],
      });
    });
  });

  it("names an open point as the reason, and does not decide about it", async () => {
    app.edit("lib/limit.mjs", BUGGY, FIXED);
    const claim = (...unresolved: string[]) => {
      const run = app.begin();
      verifyRequiredChecks(app.dir, run.runId);
      app.finish(run, { unresolved });
      return app.resume();
    };
    const due = { status: "ready", due: "agent", notes: [] };
    expect(claim("Not tested on Windows")).toMatchObject({
      ...due,
      reason:
        'The last run is partial: it has the open point "Not tested on Windows"',
    });
    expect(claim("Not tested on Windows", "No migration")).toMatchObject({
      ...due,
      reason:
        'The last run is partial: it has the open points "Not tested on Windows" and "No migration"',
    });
    expect(await app.decide()).toMatchObject({
      ok: false,
      checksRun: 0,
      tasks: [due],
    });
  });

  it("runs nothing for a delivered file that changed (S10, S11)", async () => {
    const patch = ".agents/results/t.patch";
    app.write(patch, "both hunks\n");
    const run = accepted("t", [patch]);
    app.write(patch, "one hunk\n");
    app.write("README.md", "# Edited after the claim\n");
    expect(await app.decide()).toMatchObject({
      ok: false,
      checksRun: 0,
      tasks: [{ status: "blocked", reason: expect.stringContaining(patch) }],
    });
    // With the claimed content, only the other file is left to look at.
    restoreDelivered(run);
    expect(app.resume()).toMatchObject({
      due: "recheck",
      changed: ["README.md"],
    });
    expect(await app.decide()).toMatchObject({ ok: true, checksRun: 2 });
  });

  describe("with records of older releases", () => {
    const stale = "Verification failed or evidence became stale";
    const missing =
      "Missing declared checks: create acceptance_criteria and required_checks in the session plan, then verify a new run";

    it("checks an accepted claim once, because nobody can tell what changed", async () => {
      app.age(accepted());
      expect(await app.decide({ recheck: false })).toMatchObject({ ok: true });
      expect(await app.decide()).toMatchObject({
        ok: true,
        checksRun: 2,
        tasks: [
          {
            changed: [],
            reason:
              "Accepted after a recheck, because nobody can tell what changed around the inputs after repro and suite ran",
          },
        ],
      });
      expect(await app.decide()).toMatchObject({ ok: true, checksRun: 0 });
    });

    it("accepts a claim that lacked nothing but its checks", async () => {
      app.edit("lib/limit.mjs", BUGGY, FIXED);
      const run = app.finish(app.begin());
      app.age(run, { status: "partial", unresolved: [missing] });
      expect(await app.decide()).toMatchObject({ ok: true, checksRun: 2 });
      expect(readAgentRun(app.dir, run.runId)).toMatchObject({
        status: "completed",
        unresolved: [],
      });
    });

    it("runs a check that failed only when its inputs have changed since", async () => {
      const run = app.begin();
      verifyRequiredChecks(app.dir, run.runId);
      app.age(app.finish(run), { status: "failed", unresolved: [stale] });
      expect(await app.decide({ recheck: false })).toMatchObject({ ok: false });
      app.edit("lib/limit.mjs", BUGGY, FIXED);
      expect(await app.decide()).toMatchObject({ ok: true, checksRun: 2 });
    });

    it("still refuses one with an open point of its agent", async () => {
      app.edit("lib/limit.mjs", BUGGY, FIXED);
      const run = app.finish(app.begin(), { unresolved: ["Not on Windows"] });
      app.age(run);
      expect(await app.decide()).toMatchObject({ ok: false, checksRun: 0 });
      const both = app.begin();
      verifyRequiredChecks(app.dir, both.runId);
      app.write("tests/late.test.mjs", "");
      app.age(app.finish(both), {
        status: "failed",
        unresolved: ["Not on Windows", stale],
      });
      expect(await app.decide()).toMatchObject({ ok: false, checksRun: 0 });
    });
  });

  it("runs the checks when nobody can tell what changed", async () => {
    accepted();
    const snapshots = join(runtimeStateDir(app.dir, "agent-runs"), "snapshots");
    rmSync(snapshots, { recursive: true });
    expect(app.resume()).toMatchObject({ status: "ready", due: "recheck" });
    expect(await app.decide()).toMatchObject({ ok: true, checksRun: 2 });
    expect(app.resume().status).toBe("reused");
  });

  it("records a decision that somebody stopped after the last check", async () => {
    app.edit("lib/limit.mjs", BUGGY, FIXED);
    const { run } = await app.settle(app.begin());
    const unresolved = [
      "Missing declared checks: repro and suite have not run",
    ];
    updateAgentRun(app.dir, run.runId, (record) => {
      Object.assign(record, {
        status: "partial",
        unresolved,
        onlyChecksOpen: true,
      });
      delete record.recheck;
    });
    expect(app.resume().status).toBe("reused");
    expect(await app.decide({ recheck: false })).toMatchObject({ ok: false });
    expect(await app.decide()).toMatchObject({
      ok: true,
      checksRun: 0,
      tasks: [{ status: "reused" }],
    });
    expect(readAgentRun(app.dir, run.runId)).toMatchObject({
      status: "completed",
      unresolved: [],
      recheck: { because: unresolved[0] },
    });
  });

  describe("with agents", () => {
    const other = studyTask({ id: "o", inputs: ["tests"] });
    beforeEach(() => app.plan(studyTask(), other));

    it("checks once more what an agent could have broken after it was accepted", async () => {
      accepted();
      const report = await app.decide({
        dispatch: async (task) => {
          app.write("README.md", "# Written by the agent of o\n");
          accepted(task.taskId);
          return 0;
        },
      });
      expect(report).toMatchObject({
        ok: true,
        // The new run of `o` has receipts of its own.
        checksRun: 2,
        tasks: [
          { status: "completed", changed: ["README.md"], checksRun: 2 },
          {
            status: "completed",
            reason: "New acceptance evidence recorded",
            checksRun: 0,
          },
        ],
      });
    });

    it("blocks what an agent has broken after it was accepted", async () => {
      app.plan(studyTask({ inputs: ["lib/limit.mjs", "tests"] }), other);
      accepted();
      const report = await app.decide({
        dispatch: async () => {
          app.edit("lib/util.mjs", "offset = 0", "offset = 1");
          return 1;
        },
      });
      expect(report.tasks).toMatchObject([
        {
          status: "blocked",
          changed: ["lib/util.mjs"],
          reason: expect.stringMatching(
            /^Evidence or dependencies changed during resume; new verification is required\. .*repro failed with exit code 1 in a recheck, and lib\/util\.mjs had changed since it passed/,
          ),
        },
        { status: "failed" },
      ]);
    });

    it("runs the checks that a new agent left out", async () => {
      app.plan(studyTask());
      const report = await app.decide({
        dispatch: async (task) => {
          app.edit("lib/limit.mjs", BUGGY, FIXED);
          app.finish(app.begin(task.taskId));
          return 0;
        },
      });
      expect(report).toMatchObject({
        ok: true,
        checksRun: 2,
        tasks: [
          {
            status: "completed",
            reason:
              "Accepted after a recheck, because repro and suite have not run",
          },
        ],
      });
    });
  });
});

describe("resume in a project below the root of its repository", () => {
  const app = useStudyProject("app");
  beforeEach(() => {
    vi.spyOn(console, "error").mockImplementation(() => {});
  });
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("does not take the files above for inputs", async () => {
    app.plan(studyTask({ inputs: ["."] }));
    app.edit("lib/limit.mjs", BUGGY, FIXED);
    const run = app.begin();
    verifyRequiredChecks(app.dir, run.runId);
    expect(app.finish(run).status).toBe("completed");
    app.write("../shared.txt", "beside the project\n");
    expect(app.resume()).toMatchObject({
      status: "ready",
      due: "recheck",
      changed: ["../shared.txt"],
      reason:
        "A recheck is due, because ../shared.txt changed after repro and suite ran",
    });
    expect(await app.decide()).toMatchObject({ ok: true, checksRun: 2 });
  });
});
