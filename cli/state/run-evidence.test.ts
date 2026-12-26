import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import {
  BUGGY,
  check,
  FIXED,
  studyTask,
  useStudyProject,
} from "./__fixtures__/study-project.js";
import {
  type AgentRun,
  verifyAgentRun,
  verifyRequiredChecks,
} from "./agent-results.js";
import { runtimeStateDir } from "./project-runtime.js";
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
    expect(app.resume().reason).toBe(
      "The last run is partial: repro and suite have not run",
    );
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
    expect(app.resume().reason).toBe(
      "The last run is failed: repro failed with exit code 1",
    );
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
      "Verification failed or evidence became stale: lib/limit.mjs and tests/late.test.mjs are not as they were when repro and suite ran",
    ]);
  });

  it("names an input that changed after the claim, also when it is committed", () => {
    accepted();
    app.edit("lib/util.mjs", "0", "1");
    const reason =
      "The evidence of the last run is old: lib/util.mjs is not as it was when repro and suite ran";
    expect(app.resume()).toMatchObject({ status: "ready", reason });
    app.commit();
    expect(app.resume()).toMatchObject({ status: "ready", reason });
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
      "The evidence of the last run is old: docs/new.md is not as it was when repro and suite ran",
    );
  });

  it("names the files around the inputs that nobody has checked (S12)", () => {
    app.plan(studyTask({ inputs: ["lib/limit.mjs", "tests"] }));
    accepted();
    app.edit("lib/util.mjs", "0", "1");
    expect(app.resume()).toMatchObject({
      status: "reused",
      reason:
        "Acceptance evidence and declared inputs remain current. lib/util.mjs changed after repro and suite ran. It is not among the declared inputs, so nobody has checked that",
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
      reason: "A dependency is blocked or still running: t",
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
      "The last run is partial: Windows is not tested; repro and suite have not run",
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

  it("goes by the declared inputs for a record of an older release", () => {
    const run = accepted();
    const file = join(
      runtimeStateDir(app.dir, "agent-runs"),
      `${run.runId}.json`,
    );
    const {
      tree: _,
      checks,
      ...old
    }: AgentRun = JSON.parse(readFileSync(file, "utf8"));
    writeFileSync(
      file,
      JSON.stringify({
        ...old,
        checks: checks.map(({ tree: _, ...receipt }) => receipt),
      }),
    );
    app.write("README.md", "not an input\n");
    expect(app.resume()).toMatchObject({
      status: "reused",
      reason: "Acceptance evidence and declared inputs remain current",
    });
    app.edit("lib/util.mjs", "0", "1");
    expect(app.resume()).toMatchObject({
      status: "ready",
      reason:
        "The evidence of the last run is old: one of the inputs (lib/limit.mjs, lib/util.mjs and tests) is not as it was when repro and suite ran",
    });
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
