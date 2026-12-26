/**
 * What `oma agent resume` decides about delivered files that are not as claimed:
 * the checks come first, then a later claim, and then a person.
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
  type AgentClaim,
  type AgentRun,
  readAgentRun,
  resultEvidenceValid,
  updateAgentRun,
  verifyRequiredChecks,
} from "./agent-results.js";
import { restoreDelivered } from "./delivered-files.js";

// How a check runs in a process group of its own, and how that ends, is in
// execution-lifecycle.integration.test.ts.
vi.mock("../io/owned-process.js", async () =>
  (await import("../test/agent-execution-fixture.js")).ownedProcessFixture(),
);
vi.mock("../io/subagent-process.js", async () =>
  (await import("../test/agent-execution-fixture.js")).subagentProcessFixture(),
);

describe("resume", () => {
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

  describe("with a delivered file that has changed", () => {
    const patch = ".agents/results/t.patch";
    const blocked = (checksRun: number, file = patch) => ({
      ok: false,
      checksRun,
      tasks: [
        {
          status: "blocked",
          reason: expect.stringMatching(
            `^WORKFLOW_EVIDENCE_FAILURE.*${file} \\(SHA-256 at the claim`,
          ),
        },
      ],
    });

    it("runs its checks first when anything else has changed (S10, S11)", async () => {
      app.write(patch, "both hunks\n");
      const run = accepted("t", [patch]);
      app.write(patch, "one hunk\n");
      expect(await app.decide()).toMatchObject(blocked(0));
      app.write("README.md", "# Edited after the claim\n");
      expect(app.resume()).toMatchObject({
        status: "ready",
        due: "recheck",
        changed: ["README.md"],
        reason: `A recheck is due, because README.md changed after repro and suite ran. After that, somebody has to decide about ${patch}: not what was claimed`,
      });
      expect(await app.decide()).toMatchObject(blocked(2));
      // Their receipts count, so nothing but the file is left to decide.
      expect(await app.decide()).toMatchObject(blocked(0));
      restoreDelivered(run);
      expect(await app.decide()).toMatchObject({ ok: true, checksRun: 0 });
    });

    it("records on which files the claim holds after that", async () => {
      app.plan(studyTask({ inputs: undefined }));
      app.write(patch, "both hunks\n");
      const run = accepted("t", [patch]);
      app.write(patch, "one hunk\n");
      app.write("README.md", "# Edited after the claim\n");
      expect(await app.decide()).toMatchObject(blocked(2));
      restoreDelivered(run);
      expect(await app.decide()).toMatchObject({ ok: true, checksRun: 0 });
      const settled = readAgentRun(app.dir, run.runId);
      expect(resultEvidenceValid(settled)).toBe(true);
      expect(app.resume().reason).toBe(
        `Acceptance evidence and declared inputs remain current. OMA accepted this after a recheck (${settled.recheck?.at}), because its checks had to run again after the claim`,
      );
    });

    it.each([
      ["safe", {}],
      ["safe, without inputs", { inputs: undefined }],
      ["manual", { retry_policy: "manual" }],
      ["manual, without inputs", { retry_policy: "manual", inputs: undefined }],
    ])("starts no agent for work whose checks pass: %s", async (_, extra) => {
      const file = "lib/limit.mjs";
      app.plan(studyTask(extra));
      const run = accepted("t", [file]);
      const dispatch = vi.fn(async () => 0);
      // A person corrects the comment in the file that the agent has fixed.
      app.edit(file, "// Admits a request", "// Admits requests");
      expect(await app.decide({ dispatch })).toMatchObject(blocked(2, file));
      expect(dispatch).not.toHaveBeenCalled();
      expect(app.read(file)).toContain("// Admits requests");
      restoreDelivered(run);
      expect(await app.decide({ dispatch })).toMatchObject({ ok: true });
      expect(dispatch).not.toHaveBeenCalled();
    });

    it("names it when a check fails, because that is where to look", async () => {
      const file = "lib/limit.mjs";
      app.plan(studyTask({ inputs: undefined }));
      accepted("t", [file]);
      app.edit(file, FIXED, BUGGY);
      expect(await app.decide()).toMatchObject({
        checksRun: 1,
        tasks: [
          {
            status: "ready",
            due: "agent",
            reason: expect.stringContaining(
              `The claim of the last run does not hold any more: the delivered file ${file} is not what was claimed; repro failed with exit code 1 in a recheck, and ${file} had changed since it passed; ${file} is not as it was when suite ran`,
            ),
          },
        ],
      });
    });

    describe("and a run that repairs the evidence", () => {
      const log = "CHANGELOG.md";
      /** The checks have passed again since somebody has changed the file. */
      const begin = async (change = () => app.write(log, "by a person\n")) => {
        const required_checks = [check("suite", "-e", "0")];
        app.plan(studyTask({ inputs: undefined, required_checks }));
        app.write(log, "by an agent\n");
        accepted("t", [log]);
        change();
        const { tasks } = await app.decide();
        if (tasks[0]?.status !== "blocked") throw new Error("Not blocked");
        return app.begin();
      };
      const finish = (run: AgentRun, claim: Partial<AgentClaim>) => {
        verifyRequiredChecks(app.dir, run.runId);
        return app.finish(run, claim);
      };
      const product = (files: string) =>
        `Evidence repair changed product inputs${files}; preserve the product and report the unresolved work`;

      it("lets it write the file again, and claim it", async () => {
        const run = await begin();
        const repair = { evidenceRepair: true, filesInQuestion: [log] };
        expect(run).toMatchObject(repair);
        app.write(log, "by an agent\nby a person\n");
        const { status } = finish(run, { artifacts: [log] });
        expect(status).toBe("completed");
        expect(app.resume().status).toBe("reused");
      });

      it("lets it write nothing else", async () => {
        const run = await begin();
        app.write(log, "by an agent\nby a person\n");
        app.write("README.md", "# By the way\n");
        expect(finish(run, { artifacts: [log] })).toMatchObject({
          status: "failed",
          unresolved: [product(" (README.md)")],
        });
      });

      it("refuses it when nobody can tell what it has written", async () => {
        const run = await begin();
        updateAgentRun(app.dir, run.runId, (record) => {
          delete record.tree;
        });
        app.write(log, "by an agent\nby a person\n");
        expect(finish(run, { artifacts: [log] })).toMatchObject({
          status: "failed",
          unresolved: [product("")],
        });
      });

      // It is changed, not gone, so the claim has to be bound to it.
      it("does not accept that it only calls the file changed", async () => {
        const run = await begin();
        expect(finish(run, { changedFiles: [log] })).toMatchObject({
          status: "partial",
          unresolved: [expect.stringMatching(`when it is gone: ${log}$`)],
        });
      });

      it("accepts that it calls a file changed that is gone", async () => {
        const run = await begin(() => rmSync(join(app.dir, log)));
        const { status, changedHashes } = finish(run, { changedFiles: [log] });
        expect({ status, changedHashes }).toEqual({
          status: "completed",
          changedHashes: { [log]: null },
        });
        expect(app.resume().status).toBe("reused");
      });
    });
  });

  // Three tasks in a row without `inputs`, and each of them adds its line.
  describe("with a file that several tasks write", () => {
    const log = "CHANGELOG.md";
    const names = ["one", "two", "three"];
    const plan = (extra: Record<string, unknown> = {}) =>
      app.plan(
        ...names.map((id) =>
          studyTask({
            id,
            required_checks: [check("suite", "-e", "0")],
            inputs: undefined,
            ...extra,
          }),
        ),
      );
    const run = (id: string, text: string, artifacts = [log]) => {
      app.write(log, text);
      return accepted(id, artifacts);
    };
    /** The runs of all three, as they claimed their work. */
    const all = () =>
      names.map((id, index) =>
        run(id, `${names.slice(0, index + 1).join("\n")}\n`),
      );

    it.each([["safe"], ["manual"]])(
      "accepts them all, for the last one stands for it (%s)",
      async (retry_policy) => {
        plan({ retry_policy });
        const [one, two, three] = all();
        const dispatch = vi.fn(async () => 0);
        const report = await app.decide({ dispatch });
        // One run of the check serves them all.
        expect(report).toMatchObject({ ok: true, checksRun: 1 });
        const because = `${log} is not as it was when suite ran`;
        const by = `${log} has changed since this claim, and run ${three?.runId} of task three has claimed it as it is now`;
        const said = (reason: string) => ({ status: "completed", reason });
        expect(report.tasks).toMatchObject([
          said(`Accepted after a recheck, because ${because}. ${by}`),
          said(`Accepted after a recheck, because ${because}. ${by}`),
          { status: "reused" },
        ]);
        for (const { runId = "" } of [one ?? {}, two ?? {}])
          expect(readAgentRun(app.dir, runId).recheck).toMatchObject({
            because,
            claimedBy: { [log]: three?.runId },
          });
        expect(await app.decide({ dispatch })).toMatchObject({
          ok: true,
          checksRun: 0,
          tasks: names.map(() => ({ status: "reused" })),
        });
        expect(dispatch).not.toHaveBeenCalled();
      },
    );

    it("asks only about the report that a person has edited", async () => {
      plan();
      const report = ".agents/results/result-one.md";
      app.write(report, "Two findings\n");
      const first = run("one", "one\n", [log, report]);
      run("two", "one\ntwo\n");
      run("three", "one\ntwo\nthree\n");
      app.write(report, "No findings\n");
      const decided = await app.decide();
      expect(decided.tasks.map(({ status }) => status)).toEqual([
        "blocked",
        "completed",
        "reused",
      ]);
      const [reason = ""] = decided.tasks.map((task) => task.reason);
      expect(reason).toContain(`${report} (SHA-256 at the claim`);
      expect(reason).not.toContain(`${log} (`);
      expect(reason).toContain(`oma agent restore ${first.runId} ${report}`);
      expect(restoreDelivered(first, [report])).toMatchObject([
        { asClaimed: true },
      ]);
      expect(await app.decide()).toMatchObject({ ok: true, checksRun: 0 });
    });

    it("asks once for all of them when a person has edited it", async () => {
      plan();
      const [, , three] = all();
      if (!three) throw new Error("No third run");
      app.write(log, "one\ntwo\nthree\nby a person\n");
      const { tasks } = await app.decide();
      for (const { status, reason } of tasks) {
        expect(status).toBe("blocked");
        expect(reason).toContain(`oma agent restore ${three.runId}`);
      }
      restoreDelivered(three);
      expect(await app.decide()).toMatchObject({ ok: true, checksRun: 1 });

      // Or one of them claims it, and stands for the others.
      app.write(log, "one\ntwo\nthree\nby a person\n");
      expect(await app.decide()).toMatchObject({ ok: false });
      const repair = run("one", app.read(log));
      expect(repair.evidenceRepair).toBe(true);
      expect(await app.decide()).toMatchObject({ ok: true, checksRun: 0 });
    });

    it("accepts them without another round when their inputs leave it out", async () => {
      plan({ inputs: ["lib", "tests"] });
      const [one, , three] = all();
      const decided = await app.decide({ recheck: false });
      expect(decided).toMatchObject({ ok: true, checksRun: 0 });
      expect(decided.tasks[0]).toMatchObject({
        status: "reused",
        changed: [log],
        reason: expect.stringMatching(
          `run ${three?.runId} of task three has claimed it as it is now\\. Nobody has checked this: ${log} changed after suite ran$`,
        ),
      });
      expect(readAgentRun(app.dir, one?.runId ?? "").recheck).toBeUndefined();
      // With the content of a person, somebody has to decide.
      app.write(log, "by a person\n");
      expect(await app.decide({ recheck: false })).toMatchObject({
        ok: false,
        checksRun: 0,
        tasks: names.map(() => ({ status: "blocked" })),
      });
    });
  });
});
