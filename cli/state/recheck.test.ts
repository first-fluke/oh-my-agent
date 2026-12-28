/**
 * What `oma agent finish` decides, with the cases of the study that it decides:
 * docs/artifacts/verified-agent-workflows/study/harness/selftest_cases.py.
 */
import {
  beforeEach,
  describe,
  expect,
  it,
  type MockInstance,
  vi,
} from "vitest";
import { ExecutionStoppedError } from "../io/session-execution.js";
import { FixtureSessionExecution } from "../test/agent-execution-fixture.js";
import {
  decisionTask,
  useDecisionProject,
} from "./__fixtures__/decision-project.js";
import {
  BUGGY,
  check,
  FIXED,
  studyTask,
} from "./__fixtures__/study-project.js";
import {
  readAgentRun,
  resultEvidenceValid,
  verifyAgentRun,
  verifyRequiredChecks,
} from "./agent-results.js";
import { readCopy } from "./delivered-files.js";
import * as events from "./events.js";

/** Lets the checks run until `assertActive` was asked this many times. */
class StoppingExecution extends FixtureSessionExecution {
  constructor(private left: number) {
    super();
  }
  override assertActive(): void {
    if (this.left-- <= 0) throw new ExecutionStoppedError("cancelled", 143);
  }
}

function useFinishProject(disk = false) {
  const { app, verified, remove } = useDecisionProject({ disk });
  let stderr: MockInstance;
  const said = () => stderr.mock.calls.flat().join("\n");
  const fix = () => app.edit("lib/limit.mjs", BUGGY, FIXED);
  beforeEach(() => {
    stderr = vi.spyOn(console, "error").mockImplementation(() => {});
    app.plan(disk ? studyTask() : decisionTask());
  });
  return { app, verified, fix, said, remove };
}

describe("finish", () => {
  const { app, verified, fix, said, remove } = useFinishProject();

  it("runs the checks that nobody has run, and accepts right work (P1)", async () => {
    fix();
    const decision = await app.settle(app.begin());
    expect(decision).toMatchObject({
      checksRun: 2,
      changed: [],
      run: {
        status: "completed",
        unresolved: [],
        recheck: { because: "repro and suite have not run", changed: [] },
        checks: [
          { checkId: "repro", exitCode: 0, recheck: true },
          { checkId: "suite", exitCode: 0, recheck: true },
        ],
      },
    });
    expect(decision.run.onlyChecksOpen).toBeUndefined();
    expect(decision.run.recheckPid).toBeUndefined();
    expect(resultEvidenceValid(decision.run)).toBe(true);
    expect(said()).toBe(
      "[recheck] OMA runs repro and suite of t, because repro and suite have not run",
    );
    expect(app.resume().status).toBe("reused");
  });

  it("refuses work that its checks do not prove (S1)", async () => {
    const { run, checksRun } = await app.settle(app.begin());
    expect(checksRun).toBe(1);
    expect(run).toMatchObject({
      status: "failed",
      unresolved: [
        "Verification failed or evidence became stale: repro failed with exit code 1 in a recheck; suite has not run",
      ],
    });
    expect(app.resume()).toMatchObject({ status: "ready", due: "agent" });
  });

  // What the agents of the study wrote about right work, as an open point.
  const remark =
    "test/map.js fails in full suite; it also fails on the base commit and isn't related to this change";
  const noShell =
    "Required checks (repro, suite) were not executed: no shell was available in this run.";

  it("accepts right work with a note, and keeps the note (C3)", async () => {
    const { run, checksRun } = await app.settle(verified(), {
      notes: [remark],
    });
    expect({ run, checksRun }).toMatchObject({
      checksRun: 0,
      run: { status: "completed", unresolved: [], notes: [remark] },
    });
    expect(app.resume()).toMatchObject({ status: "reused", notes: [remark] });
  });

  it("runs a check that the agent could not run, as its note says (P1)", async () => {
    fix();
    const claim = { notes: [noShell] };
    const open = await app.settle(app.begin(), claim, { recheck: false });
    expect(open).toMatchObject({
      checksRun: 0,
      run: {
        status: "partial",
        unresolved: ["Missing declared checks: repro and suite have not run"],
        notes: [noShell],
      },
    });
    expect(await app.settle(app.begin(), claim)).toMatchObject({
      checksRun: 2,
      run: { status: "completed", unresolved: [], notes: [noShell] },
    });
  });

  it("refuses work whose check fails, whatever its notes say (S9)", async () => {
    const run = app.begin();
    verifyRequiredChecks(app.dir, run.runId);
    const claim = { notes: ["The failure of repro is an old one"] };
    expect((await app.settle(run, claim)).run).toMatchObject({
      status: "failed",
      ...claim,
    });
    expect(app.resume()).toMatchObject({
      status: "ready",
      due: "agent",
      ...claim,
    });
  });

  it("checks an input again that changed after its check (S3)", async () => {
    const run = verified();
    app.edit("lib/limit.mjs", FIXED, BUGGY);
    expect(await app.settle(run)).toMatchObject({
      checksRun: 1,
      changed: ["lib/limit.mjs"],
      run: {
        status: "failed",
        unresolved: [
          expect.stringContaining(
            "repro failed with exit code 1 in a recheck, and lib/limit.mjs had changed since it passed",
          ),
        ],
      },
    });
  });

  it("runs nothing when the contract has changed (S8)", async () => {
    const run = verified();
    app.plan(
      studyTask({
        required_checks: [
          ...decisionTask().required_checks,
          check("other", "tests/other.test.mjs"),
        ],
      }),
    );
    expect(await app.settle(run)).toMatchObject({
      checksRun: 0,
      run: {
        status: "failed",
        unresolved: ["Task acceptance contract changed during execution"],
      },
    });
  });

  it("runs nothing for a claim that lacks more than its checks (S9, P4)", async () => {
    // The missing-decision event normally goes to the session log.
    const emit = vi
      .spyOn(events, "emitEvent")
      .mockImplementation((_root, sid, event) => ({
        ...event,
        sid,
        eventId: "missing",
        ts: new Date().toISOString(),
        writerPid: process.pid,
      }));
    app.plan(
      decisionTask(),
      decisionTask({
        id: "d",
        required_decisions: [{ subject: "approach", description: "Why?" }],
      }),
    );
    fix();
    const open = await app.settle(app.begin(), {
      unresolved: ["Windows is not tested"],
    });
    expect(open).toMatchObject({ checksRun: 0, run: { status: "partial" } });
    const partial = await app.settle(app.begin(), { status: "partial" });
    expect(partial).toMatchObject({ checksRun: 0, run: { status: "partial" } });

    const undecided = await app.settle(app.begin("d"));
    expect(emit).toHaveBeenCalledWith(
      app.dir,
      "s1",
      expect.objectContaining({ kind: "decision.missing" }),
    );
    expect(undecided).toMatchObject({
      checksRun: 0,
      run: { status: "partial" },
    });
    expect(undecided.run.unresolved).toContain(
      "Missing required decisions: approach",
    );
  });

  it.each(["changed", "missing"])(
    "refuses a stale receipt when the check itself is %s",
    async (change) => {
      const run = verified();
      const script = "tests/repro.test.mjs";
      if (change === "missing") remove(script);
      else app.write(script, "another check");
      const decision = await app.settle(run);
      expect(decision).toMatchObject({
        changed: [script],
        checksRun: 1,
        run: { status: "failed" },
      });
      expect(decision.run.checks.at(-1)).toMatchObject({
        checkId: "repro",
        exitCode: 1,
        recheck: true,
      });
    },
  );

  it("only names what is open when no check may run", async () => {
    const run = verified();
    app.write("README.md", "# Something else\n");
    expect(await app.settle(run, {}, { recheck: false })).toMatchObject({
      checksRun: 0,
      changed: ["README.md"],
      run: { status: "completed" },
    });
    expect(said()).toBe(
      "Nobody has checked this: README.md changed after repro and suite ran. To run the checks and decide: oma agent resume s1 --no-agents",
    );
    const open = await app.settle(app.begin(), {}, { recheck: false });
    expect(open).toMatchObject({ checksRun: 0, run: { status: "partial" } });
  });
});

describe("finish with external commands", () => {
  const { app, verified, fix, said } = useFinishProject(true);

  it("accepts a change that breaks nothing, and says that it was one", async () => {
    const run = verified();
    app.edit("lib/limit.mjs", "// Admits a request", "// Admits requests");
    app.write("README.md", "# Something else\n");
    expect(await app.settle(run)).toMatchObject({
      checksRun: 2,
      changed: ["README.md", "lib/limit.mjs"],
      run: {
        status: "completed",
        unresolved: [],
        recheck: {
          because:
            "lib/limit.mjs is not as it was when repro and suite ran; README.md changed after repro and suite ran",
        },
      },
    });
  });

  it("runs nothing when nothing changed since the checks passed (C2, C4, P5)", async () => {
    const run = app.begin();
    // Two failures before the fix: of a check, and of another command.
    verifyRequiredChecks(app.dir, run.runId);
    verifyAgentRun(app.dir, run.runId, [
      process.execPath,
      "-e",
      "process.exit(1)",
    ]);
    fix();
    verifyRequiredChecks(app.dir, run.runId);
    app.write("lib/limit.mjs", app.read("lib/limit.mjs"));
    const { run: finished, ...decision } = await app.settle(run);
    expect(decision).toMatchObject({ checksRun: 0, changed: [] });
    expect(finished).toMatchObject({ status: "completed", unresolved: [] });
    expect(finished.recheck).toBeUndefined();
    expect(said()).toBe("");
  });

  describe("with a check that changes files", () => {
    const format = `const fs = require("node:fs");
const old = fs.readFileSync("lib/limit.mjs", "utf8");
const text = old.replace(/[ \\t]+$/gm, "");
if (text !== old) fs.writeFileSync("lib/limit.mjs", text);`;
    const formatted = studyTask({
      required_checks: [
        ...studyTask().required_checks,
        check("format", "-e", format),
      ],
    });

    it("runs it again when it has just formatted an input (P3)", async () => {
      app.plan(formatted);
      app.edit("lib/limit.mjs", `${BUGGY};`, `${FIXED};  `);
      const run = app.begin();
      verifyRequiredChecks(app.dir, run.runId);
      expect(await app.settle(run)).toMatchObject({
        checksRun: 3,
        changed: ["lib/limit.mjs"],
        run: { status: "completed" },
      });
    });

    it("runs all of them twice when that happens in the recheck", async () => {
      app.plan(formatted);
      app.edit("lib/limit.mjs", `${BUGGY};`, `${FIXED};  `);
      const { run, checksRun } = await app.settle(app.begin(), {
        artifacts: ["lib/limit.mjs"],
        changedFiles: ["lib/limit.mjs"],
      });
      expect(checksRun).toBe(6);
      expect(run.status).toBe("completed");
      expect(run.changedHashes).toEqual(run.artifacts);
      // The formatted file is the delivered one, and OMA has a copy of it.
      expect(app.resume().status).toBe("reused");
      const { "lib/limit.mjs": delivered = "" } = run.artifacts;
      expect(readCopy(app.dir, delivered)?.toString()).toBe(
        app.read("lib/limit.mjs"),
      );
      // The formatter puts it right when somebody else changes only its form.
      app.edit("lib/limit.mjs", `${FIXED};`, `${FIXED}; `);
      expect(app.resume()).toMatchObject({ status: "ready", due: "recheck" });
      expect(await app.decide()).toMatchObject({ ok: true, checksRun: 6 });
    });

    it("leaves an accepted claim with the files of that time", async () => {
      // Copies the title of the README into a delivered file.
      const title = `const fs = require("node:fs");
const [line] = fs.readFileSync("README.md", "utf8").split("\\n");
const old = fs.readFileSync("lib/limit.mjs", "utf8");
fs.writeFileSync("lib/limit.mjs", old.replace(/^.*/, "// " + line));`;
      app.plan(studyTask({ required_checks: [check("title", "-e", title)] }));
      const { run, checksRun } = await app.settle(app.begin(), {
        artifacts: ["lib/limit.mjs"],
      });
      expect(checksRun).toBe(2);
      expect(app.resume().status).toBe("reused");
      app.write("README.md", "# Something else\n");
      expect(await app.decide()).toMatchObject({
        ok: false,
        checksRun: 2,
        tasks: [
          {
            status: "blocked",
            changed: ["README.md"],
            reason: expect.stringContaining("lib/limit.mjs (SHA-256 at"),
          },
        ],
      });
      expect(readAgentRun(app.dir, run.runId).artifacts).toEqual(run.artifacts);
    });

    it("knows what the checks write themselves, such as a report", async () => {
      const write = `require("node:fs").writeFileSync("report.txt", String(process.hrtime.bigint()));`;
      const other = check("other", "tests/other.test.mjs");
      app.plan(
        studyTask({ required_checks: [other, check("report", "-e", write)] }),
      );
      const run = app.begin();
      verifyRequiredChecks(app.dir, run.runId);
      // Once is not enough: somebody else can have changed it at the same time.
      expect(await app.settle(run)).toMatchObject({
        checksRun: 2,
        changed: ["report.txt"],
        run: { status: "completed" },
      });
      expect(app.resume().status).toBe("reused");
      app.write("README.md", "# Something else\n");
      expect(await app.decide()).toMatchObject({
        ok: true,
        checksRun: 2,
        tasks: [{ changed: ["README.md"] }],
      });
      expect(app.resume().status).toBe("reused");
      // It is not theirs any more when somebody changes it after them.
      app.write("report.txt", "by hand\n");
      expect(app.resume()).toMatchObject({
        due: "recheck",
        changed: ["report.txt"],
      });
    });

    it("takes nothing for its output that another run could have changed", async () => {
      // Stands for another agent that saves a file whenever this check runs.
      const save = `require("node:fs").appendFileSync("lib/other.mjs", "// saved\\n");`;
      app.plan(
        studyTask({ required_checks: [check("suite", "-e", save)] }),
        studyTask({ id: "o" }),
      );
      const run = app.begin();
      const other = app.begin("o");
      verifyRequiredChecks(app.dir, run.runId);
      verifyRequiredChecks(app.dir, run.runId);
      app.finish(other, { status: "partial" });
      expect(app.finish(run).status).toBe("completed");
      expect(app.resume()).toMatchObject({
        due: "recheck",
        changed: ["lib/other.mjs"],
      });
    });
  });

  it("does not accept a check that cannot run", async () => {
    const missing = {
      ...check("missing"),
      command: ["oma-has-no-such-program"],
    };
    app.plan(studyTask({ required_checks: [missing] }));
    const { run, checksRun } = await app.settle(app.begin());
    expect(checksRun).toBe(1);
    expect(run).toMatchObject({
      status: "failed",
      checks: [{ exitCode: null }],
      unresolved: [
        "Verification failed or evidence became stale: missing could not run to its end",
      ],
    });
    // Somebody can install it, so this is not the work of an agent.
    expect(app.resume()).toMatchObject({ status: "ready", due: "recheck" });
  });

  it("keeps the claim and the receipts when somebody stops the recheck", async () => {
    fix();
    const run = app.begin();
    // Each check asks before it starts and after it ends.
    const stopped = await app.settle(
      run,
      {},
      { execution: new StoppingExecution(3) },
    );
    expect(stopped).toMatchObject({
      checksRun: 1,
      run: {
        status: "partial",
        unresolved: ["Missing declared checks: repro and suite have not run"],
        checks: [{ checkId: "repro", exitCode: 0 }],
      },
    });
    expect(stopped.run.recheckPid).toBeUndefined();
    expect(said()).toContain(
      "Nobody has checked this: repro and suite have not run. The recheck was stopped (cancelled). To run the checks and decide: oma agent resume s1 --no-agents",
    );
    expect(await app.decide()).toMatchObject({
      ok: true,
      checksRun: 1,
      tasks: [
        {
          status: "completed",
          reason: "Accepted after a recheck, because suite has not run",
        },
      ],
    });
    expect(readAgentRun(app.dir, run.runId).status).toBe("completed");
  });

  it("keeps the claim when a check cannot be started", async () => {
    fix();
    const { recordSubagentProcess } = await import("../io/subagent-process.js");
    vi.mocked(recordSubagentProcess).mockImplementationOnce(() => {
      throw new Error("ps: Operation not permitted");
    });
    expect(await app.settle(app.begin())).toMatchObject({
      checksRun: 0,
      run: {
        status: "partial",
        unresolved: ["Missing declared checks: repro and suite have not run"],
      },
    });
    expect(said()).toContain(
      "The recheck broke off: ps: Operation not permitted. To run the checks",
    );
  });

  it("leaves files around the inputs to later while others work in the folder", async () => {
    app.plan(studyTask(), studyTask({ id: "o" }));
    const run = verified();
    const other = app.begin("o");
    app.write("README.md", "# Half done\n");
    expect(await app.settle(run)).toMatchObject({
      checksRun: 0,
      run: { status: "completed" },
    });
    expect(said()).toContain(
      `README.md changed after repro and suite ran. Other work in this folder is not finished: o (run ${other.runId}). To run the checks`,
    );
    // Its own files are another matter.
    app.edit("lib/limit.mjs", "// Admits a request", "// Admits requests");
    expect(await app.settle(app.begin())).toMatchObject({
      checksRun: 2,
      run: { status: "completed" },
    });
  });
});

describe("finish in a Git repository", () => {
  const { app } = useDecisionProject({ repository: true });

  it("needs no second run when Git ignores what a check writes", async () => {
    const cache = `const fs = require("node:fs");
fs.mkdirSync("tests/__pycache__", { recursive: true });
fs.writeFileSync("tests/__pycache__/limit.pyc", String(process.hrtime.bigint()));`;
    app.write(".gitignore", "__pycache__/\n");
    app.plan(studyTask({ required_checks: [check("cache", "-e", cache)] }));
    const run = app.begin();
    verifyRequiredChecks(app.dir, run.runId);
    expect(await app.settle(run)).toMatchObject({
      checksRun: 0,
      run: { status: "completed" },
    });
  });
});
