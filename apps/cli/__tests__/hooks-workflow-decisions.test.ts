import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { emitEvent } from "../../../.agents/hooks/core/state-core.ts";
import { missingDecisions } from "../../../.agents/hooks/core/workflow-decisions.ts";
import { beginAgentRun, finishAgentRun } from "../state/agent-results.js";

describe("the decisions that a run has not recorded", () => {
  const sid = "20261225-101500";
  let root: string;
  let clock: number;

  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "oma-run-decisions-"));
    mkdirSync(join(root, ".agents", "results"), { recursive: true });
    // Every step is a second after the one before, however fast this runs.
    vi.useFakeTimers({ toFake: ["Date"] });
    clock = Date.now();
    emitEvent(root, sid, { kind: "session.created" });
    plan(sid, "api", "review");
  });

  afterEach(() => {
    vi.useRealTimers();
    rmSync(root, { recursive: true, force: true });
  });

  function next(): void {
    clock += 1_000;
    vi.setSystemTime(clock);
  }

  function plan(sessionId: string, ...ids: string[]): void {
    writeFileSync(
      join(root, ".agents", "results", `plan-${sessionId}.json`),
      JSON.stringify({ tasks: ids.map((id) => ({ id })) }),
    );
  }

  /** Runs of these tasks, one after the other. `review` is one of `qa`. */
  function ran(taskIds: string[], sessionId = sid): void {
    for (const taskId of taskIds) {
      next();
      const { runId } = beginAgentRun({
        root,
        workspace: root,
        agentId: taskId === "review" ? "qa-reviewer" : "backend-engineer",
        taskId,
        sessionId,
        vendor: "native",
      });
      next();
      finishAgentRun(root, runId, 0, {
        status: "completed",
        changedFiles: [],
        unresolved: [],
        artifacts: [],
        verificationSkipped: "nothing to run",
      });
    }
  }

  function decided(
    subject: string,
    instanceId: string,
    { decision = "yes", sid: session = sid } = {},
  ): void {
    next();
    emitEvent(root, session, {
      kind: "decision.made",
      payload: { subject, instanceId, decision, rationale: "it holds" },
    });
  }

  const missing = (workflow = "work", completed = true) =>
    missingDecisions({ projectDir: root, sid, workflow, completed }).map(
      ({ subject, instanceId }) => `${subject}: ${instanceId}`,
    );

  it("asks a small job for nothing while another chat works on its plan", () => {
    const other = "20261225-120000";
    plan(other, "api", "review");
    ran(["api", "review"], other);
    expect(missing()).toEqual([]);
    expect(missing("oma-mode")).toEqual([]);
  });

  it("wants a verdict for a finished plan, but not for one that broke off", () => {
    ran(["api"]);
    expect(missing()).toEqual([
      "work.qa-verdict: the review of the merged result",
    ]);
    expect(missing("work", false)).toEqual([]);
  });

  it("wants a verdict for each review round, and a choice for each repair", () => {
    ran(["api", "review", "api", "review"]);
    expect(missing()).toEqual([
      "work.qa-verdict: review round 1",
      "work.qa-verdict: review round 2",
      "work.remediation-choice: review round 1",
    ]);

    decided("work.qa-verdict", "plan 1, round 2");
    expect(missing("work", false)).toEqual([
      "work.qa-verdict: review round 1",
      "work.remediation-choice: review round 1",
    ]);
  });

  it("takes a late record for an earlier round, but the same one only once", () => {
    ran(["api", "review", "api", "review"]);
    decided("work.remediation-choice", "round 1");
    decided("work.qa-verdict", "round 2");
    decided("work.qa-verdict", "round 2");
    expect(missing()).toEqual(["work.qa-verdict: review round 1"]);

    decided("work.qa-verdict", "round 1");
    expect(missing()).toEqual([]);
  });

  it("does not take a second attempt before the review for a repair", () => {
    ran(["api", "api", "review"]);
    decided("work.qa-verdict", "round 1");
    expect(missing()).toEqual([]);
  });

  it("follows a run that keeps the id of its plan and names the session", () => {
    const loaded = "20261220-164500";
    plan(loaded, "api", "review");
    ran(["api", "review"], loaded);
    decided("ultrawork.plan-approved", "plan 1", { sid: loaded });
    const notes = join(root, ".agents", "state", "memories");
    mkdirSync(notes, { recursive: true });
    writeFileSync(
      join(notes, `session-work-${loaded}.md`),
      `# ${loaded}\nSession of the hook: ${sid}\n`,
    );
    expect(missing()).toEqual(["work.qa-verdict: review round 1"]);
    expect(missing("ultrawork")).toEqual([
      "ultrawork.refine-outcome: the REFINE phase",
    ]);

    decided("work.qa-verdict", "round 1", { sid: loaded });
    expect(missing()).toEqual([]);
  });

  it("wants the plan of /ultrawork, and at the end the outcome of REFINE", () => {
    expect(missing("ultrawork", false)).toEqual([]);
    ran(["api"]);
    expect(missing("ultrawork", false)).toEqual([
      "ultrawork.plan-approved: the approved plan",
    ]);

    decided("ultrawork.plan-approved", "plan 1");
    expect(missing("ultrawork", false)).toEqual([]);
    expect(missing("ultrawork")).toEqual([
      "ultrawork.refine-outcome: the REFINE phase",
    ]);
  });

  it("asks /oma-mode for the decisions of the workflow that it ran", () => {
    ran(["api", "review"]);
    expect(missing("oma-mode")).toEqual(["work.qa-verdict: review round 1"]);

    decided("oma-mode.route-selection", "iteration 1", {
      decision: "ultrawork workflow",
    });
    expect(missing("oma-mode")).toEqual([
      "ultrawork.plan-approved: the approved plan",
      "ultrawork.refine-outcome: the REFINE phase",
    ]);
  });
});
