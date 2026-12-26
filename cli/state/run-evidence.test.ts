import { beforeEach, describe, expect, it } from "vitest";
import {
  BUGGY,
  check,
  FIXED,
  studyTask,
  useStudyProject,
} from "./__fixtures__/study-project.js";
import { verifyAgentRun, verifyRequiredChecks } from "./agent-results.js";
import { changedDuring, listed } from "./run-evidence.js";

describe("the reason why a claim does not hold", () => {
  const app = useStudyProject();
  /** An accepted run of the task, with the bug fixed. */
  const accepted = (taskId?: string) => {
    if (app.read("lib/limit.mjs").includes(BUGGY))
      app.edit("lib/limit.mjs", BUGGY, FIXED);
    const run = app.begin(taskId);
    verifyRequiredChecks(app.dir, run.runId);
    const finished = app.finish(run);
    if (finished.status !== "completed") throw new Error("Not accepted");
    return finished;
  };
  beforeEach(() => app.plan(studyTask()));

  it("names the checks that have not run", () => {
    const run = app.begin();
    expect(app.finish(run)).toMatchObject({
      status: "partial",
      unresolved: ["Missing declared checks: repro and suite have not run"],
    });
    expect(app.resume()).toMatchObject({
      status: "ready",
      due: "recheck",
      reason: "A recheck is due, because repro and suite have not run",
    });
  });

  it("names a check that failed", () => {
    const run = app.begin();
    verifyRequiredChecks(app.dir, run.runId);
    expect(app.finish(run)).toMatchObject({
      status: "failed",
      unresolved: [
        "Verification failed or evidence became stale: repro failed with exit code 1",
      ],
    });
    expect(app.resume()).toMatchObject({
      status: "ready",
      due: "agent",
      reason:
        "The last run is failed: repro failed with exit code 1. If something else than the files is the reason, such as a sandbox, an old login or a service that was down, settle that and run repro again: oma agent resume s1 --no-agents --rerun-failed",
    });
  });

  it("names a failed command that is not a check of the contract", () => {
    const command = [process.execPath, "tests/other.test.mjs"];
    app.edit("lib/other.mjs", "* 2", "* 3");
    app.edit("lib/limit.mjs", BUGGY, FIXED);
    const run = app.begin();
    verifyAgentRun(app.dir, run.runId, command);
    verifyRequiredChecks(app.dir, run.runId);
    expect(app.finish(run).unresolved).toEqual([
      `Verification failed or evidence became stale: ${command.join(" ")} failed with exit code 1`,
    ]);
  });

  it("names an input that changed before the claim", () => {
    app.edit("lib/limit.mjs", BUGGY, FIXED);
    const run = app.begin();
    verifyRequiredChecks(app.dir, run.runId);
    app.edit("lib/limit.mjs", FIXED, BUGGY);
    app.write("tests/late.test.mjs", "");
    app.write("README.md", "not an input\n");
    expect(app.finish(run).unresolved).toEqual([
      "Verification failed or evidence became stale: lib/limit.mjs and tests/late.test.mjs are not as they were when repro and suite ran; README.md changed after repro and suite ran",
    ]);
  });

  it("names an input that changed after the claim, also when it is committed", () => {
    accepted();
    app.edit("lib/util.mjs", "0", "1");
    const due = {
      status: "ready",
      due: "recheck",
      changed: ["lib/util.mjs"],
      reason:
        "A recheck is due, because lib/util.mjs is not as it was when repro and suite ran",
    };
    expect(app.resume()).toMatchObject(due);
    app.commit();
    expect(app.resume()).toMatchObject(due);
    app.edit("lib/util.mjs", "1", "0");
    expect(app.resume()).toMatchObject({
      status: "reused",
      reason: "Acceptance evidence and declared inputs remain current",
    });
  });

  it("names a changed file when the contract declares no inputs", () => {
    app.plan(studyTask({ inputs: undefined }));
    accepted();
    app.write("docs/new.md", "new\n");
    expect(app.resume().reason).toBe(
      "A recheck is due, because docs/new.md is not as it was when repro and suite ran",
    );
  });

  it("names the files that changed around the inputs", () => {
    app.plan(studyTask({ inputs: ["lib/limit.mjs", "tests"] }));
    accepted();
    app.edit("lib/util.mjs", "0", "1");
    expect(app.resume()).toMatchObject({
      status: "ready",
      due: "recheck",
      changed: ["lib/util.mjs"],
      reason:
        "A recheck is due, because lib/util.mjs changed after repro and suite ran",
    });
  });

  it("names the tasks that a task waits for", () => {
    app.plan(
      studyTask(),
      studyTask({
        id: "c",
        required_checks: [check("usage", "docs/usage.check.mjs")],
        inputs: ["docs"],
        dependencies: ["t"],
      }),
    );
    accepted();
    accepted("c");
    app.edit("lib/util.mjs", "0", "1");
    expect(app.resume("c")).toMatchObject({
      status: "ready",
      reason:
        "Dependency evidence changed (t); dependent work must be verified again",
    });
    app.begin();
    expect(app.resume("c")).toMatchObject({
      status: "blocked",
      reason: "A dependency is blocked, failed or still running: t",
    });
  });

  it("asks for a contract when the plan has none", () => {
    app.plan(studyTask({ required_checks: undefined }));
    const run = app.begin();
    const how =
      "create acceptance_criteria and required_checks in the session plan, then verify a new run";
    verifyAgentRun(app.dir, run.runId, [process.execPath, "--version"]);
    expect(app.finish(run).unresolved).toEqual([
      `Verification failed or evidence became stale: ${how}`,
    ]);
    expect(app.finish(app.begin()).unresolved).toEqual([
      `Missing declared checks: ${how}`,
    ]);
  });

  it("keeps the open points of the agent, and what the checks say now", () => {
    const run = app.begin();
    app.finish(run, { unresolved: ["Windows is not tested"] });
    expect(app.resume().reason).toBe(
      'The last run is partial: it has the open point "Windows is not tested"; repro and suite have not run',
    );
  });

  it("names the input that a repair of the evidence changed", () => {
    app.edit("lib/limit.mjs", BUGGY, FIXED);
    const run = app.begin();
    verifyRequiredChecks(app.dir, run.runId);
    app.finish(run, { status: undefined });
    const repair = app.begin();
    expect(repair.evidenceRepair).toBe(true);
    app.edit("lib/util.mjs", "0", "1");
    app.write("README.md", "not an input\n");
    expect(app.finish(repair).unresolved).toContain(
      "Evidence repair changed product inputs (lib/util.mjs); preserve the product and report the unresolved work",
    );
  });

  it("cannot name files for a record of an older release", () => {
    app.age(accepted());
    const nobody =
      "nobody can tell what changed around the inputs after repro and suite ran";
    expect(app.resume()).toMatchObject({
      status: "ready",
      due: "recheck",
      changed: [],
      reason: `A recheck is due, because ${nobody}`,
    });
    app.edit("lib/util.mjs", "0", "1");
    expect(app.resume().reason).toBe(
      `A recheck is due, because one of the inputs (lib/limit.mjs, lib/util.mjs and tests) is not as it was when repro and suite ran; ${nobody}`,
    );
  });

  it("goes by the hash of the whole tree without declared inputs", () => {
    app.plan(studyTask({ inputs: undefined }));
    app.age(accepted());
    expect(app.resume().status).toBe("reused");
  });

  it("knows what a check itself has changed", () => {
    const write =
      'require("node:fs").appendFileSync("lib/limit.mjs", "// formatted\\n")';
    app.plan(
      studyTask({
        required_checks: [{ ...check("format", "-e", write) }],
      }),
    );
    const run = app.begin();
    const [receipt] = verifyRequiredChecks(app.dir, run.runId);
    expect(receipt?.before).not.toBe(receipt?.after);
    expect(receipt && changedDuring(run, receipt)).toEqual(["lib/limit.mjs"]);
  });
});

describe("listed", () => {
  it("stays short with many names", () => {
    const names = Array.from({ length: 12 }, (_, index) => `${index}.ts`);
    expect(listed(names.slice(0, 2))).toBe("0.ts and 1.ts");
    expect(listed(names)).toMatch(/^0\.ts, .*9\.ts and 2 more$/);
  });
});
