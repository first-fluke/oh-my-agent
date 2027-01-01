import { createHash } from "node:crypto";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { hostname, tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { FixtureSessionExecution } from "../test/agent-execution-fixture.js";
import { testTask } from "./__fixtures__/task-contract.js";
import {
  agentResultInstructions,
  beginAgentRun,
  finishAgentRun,
  verifyRequiredChecks,
} from "./agent-results.js";
import {
  planSessionResume,
  type ResumeTask,
  resumeSession,
} from "./agent-resume.js";
import { atomicWriteJson } from "./events.js";
import { runtimeStateDir } from "./project-runtime.js";

const planReadHook = vi.hoisted(() => ({
  callback: undefined as ((file: string) => void) | undefined,
}));
vi.mock("node:fs", async (importOriginal) => {
  const fs = await importOriginal<typeof import("node:fs")>();
  return {
    ...fs,
    readFileSync: (
      file: Parameters<typeof fs.readFileSync>[0],
      options?: Parameters<typeof fs.readFileSync>[1],
    ) => {
      const contents = fs.readFileSync(file, options);
      planReadHook.callback?.(String(file));
      return contents;
    },
  };
});

describe("session recovery", () => {
  let root: string;
  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "oma-resume-"));
    mkdirSync(join(root, ".agents/results"), { recursive: true });
    writeFileSync(join(root, "a.txt"), "a");
    writeFileSync(join(root, "b.txt"), "b");
    plan();
  });
  afterEach(() => {
    planReadHook.callback = undefined;
    process.env.OMA_PROFILE = "0";
    rmSync(root, { recursive: true, force: true });
  });
  const plan = (
    extraA: Record<string, unknown> = {},
    extraB: Record<string, unknown> = {},
  ) =>
    writeFileSync(
      join(root, ".agents/results/plan-s1.json"),
      JSON.stringify({
        tasks: [
          testTask("A", { inputs: ["a.txt"], ...extraA }),
          testTask("B", { inputs: ["b.txt"], dependencies: ["A"], ...extraB }),
        ],
      }),
    );
  const start = (id: string, previous?: string, managed = false) =>
    beginAgentRun({
      root,
      workspace: root,
      agentId: "qa-reviewer",
      sessionId: "s1",
      taskId: id,
      vendor: "test",
      managed,
      resumedFrom: previous,
      dispatch: { prompt: `Perform ${id}` },
    });
  const finish = (id: string, previous?: string) => {
    const run = start(id, previous);
    verifyRequiredChecks(root, run.runId);
    return finishAgentRun(root, run.runId, 0, {
      status: "completed",
      changedFiles: [],
      unresolved: [],
      artifacts: [],
    });
  };
  const dispatch = async (task: ResumeTask) => {
    finish(task.taskId, task.previousRunId);
    return 0;
  };
  const resume = (args: Partial<Parameters<typeof resumeSession>[0]> = {}) =>
    resumeSession({
      root,
      sessionId: "s1",
      execution: new FixtureSessionExecution(),
      ...args,
    });

  it("uses normalized task definitions from the validated plan", () => {
    plan({ id: " A " });
    expect(
      planSessionResume(root, "s1").tasks.map((task) => task.taskId),
    ).toEqual(["A", "B"]);
  });

  it("keeps task definitions and contracts from one snapshot during scheduling", () => {
    planReadHook.callback = (file) => {
      if (file !== join(root, ".agents/results/plan-s1.json")) return;
      planReadHook.callback = undefined;
      plan(
        { task: "Replacement A", retry_policy: "manual" },
        { task: "Replacement B", dependencies: [] },
      );
    };
    const original = planSessionResume(root, "s1");
    expect(original.tasks).toMatchObject([
      { taskId: "A", prompt: "Perform A", status: "ready", dependsOn: [] },
      { taskId: "B", prompt: "Perform B", status: "ready", dependsOn: ["A"] },
    ]);
    const replacement = planSessionResume(root, "s1");
    expect(replacement.tasks).toMatchObject([
      { taskId: "A", prompt: "Replacement A", status: "blocked" },
      { taskId: "B", prompt: "Replacement B", status: "ready", dependsOn: [] },
    ]);
  });

  it("blocks dispatch when the plan changes while scheduling the resume", async () => {
    planReadHook.callback = (file) => {
      if (file !== join(root, ".agents/results/plan-s1.json")) return;
      planReadHook.callback = undefined;
      plan({ task: "Replacement A" });
    };
    const calls: string[] = [];
    const report = await resume({
      dispatch: async (task) => {
        calls.push(task.taskId);
        return dispatch(task);
      },
    });
    expect(calls).toEqual([]);
    expect(report.ok).toBe(false);
    expect(
      report.tasks.every(
        (task) =>
          task.status === "blocked" && task.reason.includes("Plan changed"),
      ),
    ).toBe(true);
  });

  it("recomputes scheduling instead of reading the persisted progress report", async () => {
    const progressReportPath = join(
      runtimeStateDir(root, "agent-resume"),
      "s1.json",
    );
    mkdirSync(runtimeStateDir(root, "agent-resume"), { recursive: true });
    writeFileSync(progressReportPath, '{"ok":true,"tasks":"stale progress"}');
    const calls: string[] = [];
    const report = await resume({
      dispatch: async (task) => {
        calls.push(task.taskId);
        return dispatch(task);
      },
    });
    expect(calls).toEqual(["A", "B"]);
    expect(report.ok).toBe(true);
    expect(JSON.parse(readFileSync(progressReportPath, "utf8"))).toEqual(
      report,
    );
  });

  it("checks verified tasks again when files around them change", async () => {
    finish("A");
    finish("B");
    expect(
      planSessionResume(root, "s1").tasks.map((task) => task.status),
    ).toEqual(["reused", "reused"]);
    writeFileSync(join(root, "a.txt"), "changed");
    expect(planSessionResume(root, "s1").tasks).toMatchObject([
      { status: "ready", due: "recheck", changed: ["a.txt"] },
      { status: "ready", due: "recheck", changed: ["a.txt"] },
    ]);
    const report = await resume({
      dispatch: async () => {
        throw new Error("No agent is needed");
      },
    });
    expect(report).toMatchObject({
      ok: true,
      tasks: [{ status: "completed" }, { status: "completed" }],
    });
  });
  it("reuses verified tasks when only unrelated files change and no check may run", async () => {
    finish("A");
    finish("B");
    writeFileSync(join(root, "unrelated.txt"), "new");
    const { tasks } = await resume({ recheck: false });
    expect(tasks.map((task) => task.status)).toEqual(["reused", "reused"]);
  });
  it("reruns affected work and its dependents in dependency order when no check may run", async () => {
    finish("A");
    finish("B");
    writeFileSync(join(root, "a.txt"), "changed");
    const calls: string[] = [];
    const report = await resume({
      recheck: false,
      dispatch: async (task) => {
        calls.push(task.taskId);
        return dispatch(task);
      },
    });
    expect(calls).toEqual(["A", "B"]);
    expect(report.ok).toBe(true);
    expect(
      JSON.parse(
        readFileSync(
          join(runtimeStateDir(root, "agent-resume"), "s1.json"),
          "utf8",
        ),
      ).ok,
    ).toBe(true);
  });
  it("does not dispatch dependents after a failed retry", async () => {
    const calls: string[] = [];
    const report = await resume({
      dispatch: async (task) => {
        calls.push(task.taskId);
        return 1;
      },
    });
    expect(calls).toEqual(["A"]);
    expect(report.tasks.map((task) => task.status)).toEqual([
      "failed",
      "blocked",
    ]);
  });
  it("does not report completion when a later task invalidates reused evidence", async () => {
    finish("A");
    const report = await resume({
      recheck: false,
      dispatch: async (task) => {
        writeFileSync(join(root, "a.txt"), "invalidated by B");
        return dispatch(task);
      },
    });
    expect(report.ok).toBe(false);
    expect(report.tasks).toMatchObject([
      {
        status: "blocked",
        reason: expect.stringContaining(
          "The claim of the last run does not hold any more: a.txt is not as it was when acceptance ran",
        ),
      },
      {
        status: "blocked",
        reason: expect.stringContaining(
          "A dependency is blocked, failed or still running: A",
        ),
      },
    ]);
  });
  it("recovers a dead managed attempt and retains its ancestry", async () => {
    const dead = start("A", undefined, true);
    atomicWriteJson(
      join(runtimeStateDir(root, "agent-runs"), `${dead.runId}.json`),
      { ...dead, runnerPid: 2147483647 },
    );
    expect(planSessionResume(root, "s1").tasks[0]).toMatchObject({
      status: "ready",
      reason: "The last run stopped without a claim",
    });
    const report = await resume({ dispatch });
    expect(report.ok).toBe(true);
  });
  it("never duplicates a live attempt or guesses that a native attempt stopped", () => {
    start("A", undefined, true);
    start("B");
    expect(
      planSessionResume(root, "s1").tasks.map((task) => task.status),
    ).toEqual(["running", "running"]);
  });
  it("blocks retries without a safety declaration and enforces attempt limits", () => {
    plan({ retry_policy: "manual" });
    expect(planSessionResume(root, "s1").tasks[0]?.status).toBe("blocked");
    plan();
    const first = finishAgentRun(root, start("A").runId, 1);
    finishAgentRun(root, start("A", first.runId).runId, 1);
    expect(
      planSessionResume(root, "s1", { maxAttempts: 2 }).tasks[0]?.reason,
    ).toMatch(
      /^Attempt limit reached\. The last run is failed: its agent ended with exit code 1; /,
    );
  });
  it("rejects dependency cycles before dispatch", () => {
    plan({ dependencies: ["B"] });
    expect(() => planSessionResume(root, "s1")).toThrow("Cycle");
  });
  it("counts independent run IDs against the same attempt budget", () => {
    finishAgentRun(root, start("A").runId, 1);
    finishAgentRun(root, start("A").runId, 1);
    expect(
      planSessionResume(root, "s1", { maxAttempts: 2 }).tasks[0]?.reason,
    ).toContain("Attempt limit reached");
  });
  it("shares a logical goal budget across predeclared task IDs", () => {
    plan({ goal_id: "same-goal" }, { goal_id: "same-goal", dependencies: [] });
    finishAgentRun(root, start("A").runId, 1);
    finishAgentRun(root, start("A").runId, 1);
    expect(
      planSessionResume(root, "s1", { maxAttempts: 2 }).tasks[1]?.reason,
    ).toBe("Attempt limit reached. Task has not run");
  });
  it("rechecks a shared goal budget between dispatches", async () => {
    plan({ goal_id: "same-goal" }, { goal_id: "same-goal", dependencies: [] });
    const calls: string[] = [];
    const report = await resume({
      maxAttempts: 1,
      dispatch: async (task) => {
        calls.push(task.taskId);
        return dispatch(task);
      },
    });
    expect(calls).toEqual(["A"]);
    expect(report.tasks[1]).toMatchObject({
      status: "blocked",
      reason: "Attempt limit reached. Task has not run",
    });
  });
  it("blocks product replay when checks pass but the claim is invalid", async () => {
    const run = start("A");
    verifyRequiredChecks(root, run.runId);
    finishAgentRun(root, run.runId, 0, { status: "completed" });
    const calls: string[] = [];
    const report = await resume({
      dispatch: async (task) => {
        calls.push(task.taskId);
        return 0;
      },
    });
    expect(calls).toEqual([]);
    expect(report.tasks[0]).toMatchObject({ status: "blocked" });
    expect(report.tasks[0]?.reason).toContain("WORKFLOW_EVIDENCE_FAILURE");
    expect(report.tasks[0]?.reason).toContain(
      "its claim does not hold: Missing or invalid structured result:",
    );
    expect(report.tasks[0]?.reason).toContain("a claim that corrects this");
  });
  describe("a delivered file that changed after the claim", () => {
    const name = ".agents/results/a.patch";
    const hash = (text: string) =>
      createHash("sha256").update(text).digest("hex");
    const reason = () => planSessionResume(root, "s1").tasks[0]?.reason;
    const claim = {
      status: "completed",
      changedFiles: [],
      unresolved: [],
      artifacts: [name],
    };
    let first: string;
    beforeEach(() => {
      writeFileSync(join(root, name), "both hunks");
      first = start("A").runId;
      verifyRequiredChecks(root, first);
      finishAgentRun(root, first, 0, claim);
      writeFileSync(join(root, name), "one hunk");
    });

    it("blocks and names the file, both hashes and both ways out", () => {
      expect(planSessionResume(root, "s1").tasks[0]?.status).toBe("blocked");
      expect(reason()).toContain("WORKFLOW_EVIDENCE_FAILURE");
      expect(reason()).toContain(
        `${name} (SHA-256 at the claim ${hash("both hunks")}, now ${hash("one hunk")})`,
      );
      expect(reason()).toContain(
        `oma agent restore ${first} --dry-run shows what changed`,
      );
      expect(reason()).toContain(
        `oma agent restore ${first} brings it back byte for byte`,
      );
      expect(reason()).toContain("A new run of task A");
      expect(reason()).not.toContain("report partial");
    });
    it("says so when the file is gone", () => {
      rmSync(join(root, name));
      expect(reason()).toContain("now there is no such file");
    });
    it("says so when there is no copy of the claimed content", () => {
      const copies = join(runtimeStateDir(root, "agent-runs"), "files");
      rmSync(copies, { recursive: true });
      expect(reason()).toContain(
        `The claimed content was right: bring it back byte for byte, and the claim holds again. OMA has no copy of ${name}, so that one is up to you.`,
      );
      expect(reason()).not.toContain("oma agent restore");
    });
    it("says so when a run elsewhere has claimed what is there now", () => {
      writeFileSync(
        join(root, ".agents/results/plan-s2.json"),
        JSON.stringify({ tasks: [testTask("B", { inputs: ["b.txt"] })] }),
      );
      const { runId } = beginAgentRun({
        root,
        workspace: root,
        agentId: "qa-reviewer",
        sessionId: "s2",
        taskId: "B",
        vendor: "test",
      });
      verifyRequiredChecks(root, runId);
      finishAgentRun(root, runId, 0, claim);
      expect(reason()).toContain(
        `But run ${runId} of task B in session s2 has claimed the content of ${name} that is there now. Bringing the old one back would break that claim, so oma agent restore ${first} leaves this file as it is: take the second way for it.`,
      );
    });
    it("holds again with the claimed content", () => {
      writeFileSync(join(root, name), "both hunks");
      expect(planSessionResume(root, "s1").tasks[0]?.status).toBe("reused");
    });
    it("holds after a new run claims the new content", () => {
      const repair = start("A");
      expect(repair.evidenceRepair).toBe(true);
      expect(agentResultInstructions(root, repair)).toContain(hash("one hunk"));
      verifyRequiredChecks(root, repair.runId);
      finishAgentRun(root, repair.runId, 0, claim);
      expect(planSessionResume(root, "s1").tasks[0]?.status).toBe("reused");
    });
    const repair = (hunks: string, artifacts = [name]) => {
      const { runId } = start("A");
      verifyRequiredChecks(root, runId);
      const run = finishAgentRun(root, runId, 0, { ...claim, artifacts });
      writeFileSync(join(root, name), hunks);
      return run;
    };
    it("offers another repair after an accepted one, within the attempts", () => {
      repair("no hunk");
      expect(reason()).toContain("claim it in a new run");
      const { runId, evidenceRepair } = repair("three hunks");
      expect(evidenceRepair).toBe(true);
      // The plan allows three attempts.
      expect(reason()).toContain(
        `oma agent restore ${runId} brings it back byte for byte`,
      );
      expect(reason()).not.toContain("claim it in a new run");
      expect(reason()).toContain("Task A cannot get a new run");
      expect(() => start("A")).toThrow("Attempt limit reached");
    });
    it("does not accept a repair that leaves the file out", () => {
      expect(repair("one hunk", [])).toMatchObject({
        status: "partial",
        unresolved: [
          `The claim of a repair has to name each file in question, in artifacts, or in changedFiles when it is gone: ${name}`,
        ],
      });
      // Its checks hold, so no agent starts. And there is only one repair.
      expect(planSessionResume(root, "s1").tasks[0]?.status).toBe("blocked");
      expect(reason()).toContain("WORKFLOW_EVIDENCE_FAILURE");
      expect(() => start("A")).toThrow("Task A cannot get a new run");
    });
  });
  it("holds one coordinator lease and releases it after completion", async () => {
    let unblock: () => void = () => {};
    const paused = new Promise<void>((resolve) => {
      unblock = resolve;
    });
    const first = resume({
      dispatch: async (task) => {
        await paused;
        return dispatch(task);
      },
    });
    await expect(resume({ dispatch })).rejects.toThrow("already owns");
    unblock();
    await first;
    expect((await resume({ dispatch })).ok).toBe(true);
  });

  it("ignores old project leases and checkpoints in every profile", async () => {
    const legacy = join(root, ".agents/state/agent-resume");
    mkdirSync(legacy, { recursive: true });
    atomicWriteJson(join(legacy, "s1.lease.json"), {
      pid: process.pid,
      host: hostname(),
      token: "legacy-coordinator",
    });
    atomicWriteJson(join(legacy, "s1.json"), { old: true });
    const report = await resume({ dispatch });
    expect(report.ok).toBe(true);
    expect(
      existsSync(join(runtimeStateDir(root, "agent-resume"), "s1.json")),
    ).toBe(true);
    expect(
      existsSync(join(runtimeStateDir(root, "agent-resume"), "s1.lease.json")),
    ).toBe(false);
    expect(
      JSON.parse(readFileSync(join(legacy, "s1.lease.json"), "utf8")).token,
    ).toBe("legacy-coordinator");
    expect(JSON.parse(readFileSync(join(legacy, "s1.json"), "utf8"))).toEqual({
      old: true,
    });
    process.env.OMA_PROFILE = "1";
    expect(
      existsSync(join(runtimeStateDir(root, "agent-resume"), "s1.json")),
    ).toBe(false);
    expect((await resume({ dispatch })).ok).toBe(true);
  });

  it("does not parse or replace a malformed old project lease", async () => {
    const legacy = join(root, ".agents/state/agent-resume");
    mkdirSync(legacy, { recursive: true });
    writeFileSync(join(legacy, "s1.lease.json"), "invalid old lease");
    const report = await resume({ dispatch });
    expect(report.ok).toBe(true);
    expect(
      existsSync(join(runtimeStateDir(root, "agent-resume"), "s1.json")),
    ).toBe(true);
    expect(existsSync(join(legacy, "s1.json"))).toBe(false);
    expect(readFileSync(join(legacy, "s1.lease.json"), "utf8")).toBe(
      "invalid old lease",
    );
  });
});
