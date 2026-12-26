import {
  appendFileSync,
  mkdirSync,
  mkdtempSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  type AgentRun,
  beginAgentRun,
  finishAgentRun,
} from "./agent-results.js";
import { activateWorkflowSession, readEvents } from "./events.js";
import { judgeSessionId, verifyJudgeArtifacts } from "./judge-verifier.js";

const SID = "20261207-120000";
const JUDGE_BODY = [
  "## JUDGE Result — Iteration 1",
  "",
  "| Criterion | Status | Evidence |",
  "|-----------|--------|----------|",
  "| C1 | PASS | `bun test` exit 0, 13/13 passed |",
  "",
  "verdict: COMPLETED",
  "",
].join("\n");

describe("oma-mode judge gate", () => {
  let root: string;
  let env: NodeJS.ProcessEnv;

  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "oma-judge-gate-"));
    mkdirSync(join(root, ".agents/results"), { recursive: true });
    mkdirSync(join(root, ".agents/state/memories"), { recursive: true });
    writeFileSync(join(root, "app.ts"), "export const answer = 42;\n");
    // An empty global home keeps the developer's own config out of the plan.
    env = { OMA_RUNTIME_VENDOR: "claude", OMA_HOME: join(root, ".oma-home") };
  });

  afterEach(() => {
    rmSync(root, { recursive: true, force: true });
  });

  const reportPath = (iteration = 1): string =>
    `.agents/results/result-judge-${SID}-iter${iteration}.md`;

  const writeReport = (iteration = 1, body = JUDGE_BODY): void => {
    writeFileSync(join(root, reportPath(iteration)), body);
  };

  const recordFallback = (iteration = 1): void => {
    writeFileSync(
      join(root, `.agents/state/memories/session-oma-mode-${SID}.md`),
      `# Session\n\njudge-inline-fallback at iteration ${iteration}\n`,
    );
  };

  const judgeClaim = (iteration = 1, extra: Record<string, unknown> = {}) => ({
    status: "completed",
    changedFiles: [],
    unresolved: [],
    artifacts: [reportPath(iteration)],
    verificationSkipped:
      "judge run: each criterion's command output is recorded in the report",
    ...extra,
  });

  /** A finished judge run whose claim binds the report it wrote. */
  const judge = (
    options: {
      agentId?: string;
      iteration?: number;
      sessionId?: string;
      vendor?: string;
      runtimeVendor?: string;
      model?: string;
      body?: string;
      claim?: Record<string, unknown>;
    } = {},
  ): AgentRun => {
    const iteration = options.iteration ?? 1;
    const run = beginAgentRun({
      root,
      workspace: root,
      agentId: options.agentId ?? "judge",
      taskId: `judge-iter${iteration}`,
      sessionId: options.sessionId ?? judgeSessionId(SID),
      vendor: options.vendor ?? "native",
      runtimeVendor: options.runtimeVendor,
      dispatch: options.model
        ? { prompt: "judge brief", model: options.model }
        : undefined,
    });
    writeReport(iteration, options.body);
    return finishAgentRun(
      root,
      run.runId,
      0,
      judgeClaim(iteration, options.claim),
    );
  };

  const implementer = (
    agentId: string,
    vendor: string,
    model?: string,
    runtimeVendor?: string,
  ): AgentRun => {
    const run = beginAgentRun({
      root,
      workspace: root,
      agentId,
      taskId: `impl-${agentId}`,
      sessionId: SID,
      vendor,
      runtimeVendor,
      dispatch: model ? { prompt: "implement", model } : undefined,
    });
    return finishAgentRun(root, run.runId, 0, {
      status: "completed",
      changedFiles: ["app.ts"],
      unresolved: [],
      artifacts: [],
      verificationSkipped: "fixture run without an executable check",
    });
  };

  const verify = (iteration?: number) =>
    verifyJudgeArtifacts({ projectDir: root, sessionId: SID, iteration, env });

  describe("independent judge run", () => {
    it("passes when a finished judge run binds the report", async () => {
      const run = judge();
      const result = await verify();
      expect(result).toMatchObject({
        ok: true,
        iteration: 1,
        report: reportPath(),
        verdict: "COMPLETED",
        mode: "independent",
        judge: { runId: run.runId, agentId: "judge", vendor: "claude" },
        problems: [],
        remediation: null,
        emitted: false,
      });
    });

    it("accepts the receipt of a session in which a qa-reviewer judged", async () => {
      judge({ agentId: "qa-reviewer" });
      expect(await verify()).toMatchObject({
        ok: true,
        mode: "independent",
        judge: { agentId: "qa-reviewer" },
        // The judge is not one of those who did the work.
        implementers: [{ agentId: "this session" }],
      });
    });

    it("accepts a judge kept in the session itself when no plan forbids it", async () => {
      judge({ sessionId: SID });
      expect((await verify()).mode).toBe("independent");
    });

    it("reads a FAIL verdict without failing the gate", async () => {
      judge({ body: "| C1 | FAIL | exit 1 |\n\nverdict: FAIL\n" });
      expect(await verify()).toMatchObject({ ok: true, verdict: "FAIL" });
    });

    it("checks the latest iteration by default and a named one on request", async () => {
      judge({ iteration: 1 });
      judge({ iteration: 2, body: "verdict: PARTIAL\n" });
      expect(await verify()).toMatchObject({
        ok: true,
        iteration: 2,
        verdict: "PARTIAL",
      });
      expect(await verify(1)).toMatchObject({
        ok: true,
        iteration: 1,
        verdict: "COMPLETED",
      });
    });

    it("starts a judge run beside a frozen route plan that does not list it", async () => {
      writeFileSync(
        join(root, `.agents/results/plan-${SID}.json`),
        JSON.stringify({
          tasks: [
            { id: "T1", agent: "backend", title: "impl", scope: ["app.ts"] },
          ],
        }),
      );
      expect(() => judge({ sessionId: SID })).toThrow("Unknown plan task");
      judge();
      expect((await verify()).ok).toBe(true);
    });
  });

  describe("missing or unbound judge", () => {
    it("fails when the session has no judge report", async () => {
      const result = await verify();
      expect(result.ok).toBe(false);
      expect(result.report).toBeNull();
      expect(result.problems).toEqual([
        `no judge report for session ${SID}: expected ${reportPath()}`,
      ]);
      expect(result.remediation).toContain("Dispatch the judge again");
    });

    it("fails when the named iteration has no report", async () => {
      judge({ iteration: 1 });
      const result = await verify(2);
      expect(result.ok).toBe(false);
      expect(result.problems[0]).toContain("no judge report for iteration 2");
    });

    it("fails for a report that no run receipt binds", async () => {
      writeReport();
      const result = await verify();
      expect(result).toMatchObject({ ok: false, mode: null, judge: null });
      expect(result.problems[0]).toContain(
        `no judge run receipt exists in session ${SID}-judge`,
      );
    });

    it("fails when the judge run never listed the report as an artifact", async () => {
      judge({ claim: { artifacts: [] } });
      const result = await verify();
      expect(result.ok).toBe(false);
      expect(result.problems[0]).toContain(
        "its claim does not list the report in artifacts",
      );
    });

    it("does not accept an implementer's receipt as the judge", async () => {
      const run = beginAgentRun({
        root,
        workspace: root,
        agentId: "backend-engineer",
        taskId: "judge-iter1",
        sessionId: judgeSessionId(SID),
        vendor: "native",
      });
      writeReport();
      finishAgentRun(root, run.runId, 0, judgeClaim());
      const result = await verify();
      expect(result.ok).toBe(false);
      expect(result.judge).toBeNull();
    });

    it("does not accept another session's judge", async () => {
      judge({ sessionId: "20261207-999999-judge" });
      expect((await verify()).ok).toBe(false);
    });
  });

  describe("limit of judgments", () => {
    it("passes the fifth and fails the sixth, and says to stop", async () => {
      judge({ iteration: 5 });
      expect((await verify()).ok).toBe(true);

      judge({ iteration: 6 });
      const result = await verify();
      expect(result).toMatchObject({ ok: false, mode: null, iteration: 6 });
      expect(result.problems).toEqual([
        "iteration 6 is past the limit of 5: stop and report the open criteria as partial",
      ]);
      expect(result.remediation).toContain("Start no further route");
      expect(result.remediation).not.toContain("Dispatch");
    });

    it("holds for the inline fallback too", async () => {
      writeReport(6);
      recordFallback(6);
      expect((await verify()).ok).toBe(false);
    });
  });

  describe("stale or invalid judge evidence", () => {
    it("fails when the workspace changed after the judge finished", async () => {
      judge();
      appendFileSync(join(root, "app.ts"), "export const late = true;\n");
      const result = await verify();
      expect(result.ok).toBe(false);
      expect(result.problems).toHaveLength(1);
      expect(result.problems[0]).toMatch(
        /^the workspace changed after judge run \S+ finished \(app\.ts\); /,
      );
    });

    it("stays valid when only run evidence and session notes change", async () => {
      judge();
      writeFileSync(
        join(root, `.agents/state/memories/session-oma-mode-${SID}.md`),
        "criteria: C1 PASS\n",
      );
      writeFileSync(join(root, ".agents/results/notes.md"), "notes\n");
      expect((await verify()).ok).toBe(true);
    });

    it("fails when the report was edited after the run recorded it", async () => {
      judge();
      appendFileSync(join(root, reportPath()), "\nverdict: COMPLETED\n");
      const result = await verify();
      expect(result.ok).toBe(false);
      expect(result.problems[0]).toContain("the judge report changed after");
    });

    it("fails while the judge run is still open", async () => {
      const run = beginAgentRun({
        root,
        workspace: root,
        agentId: "judge",
        taskId: "judge-iter1",
        sessionId: judgeSessionId(SID),
        vendor: "native",
      });
      writeReport();
      expect((await verify()).ok).toBe(false);
      finishAgentRun(root, run.runId, 0, judgeClaim());
      expect((await verify()).ok).toBe(true);
    });

    it("fails when the judge run did not complete", async () => {
      judge({ claim: { status: "blocked", unresolved: ["no shell access"] } });
      const result = await verify();
      expect(result.ok).toBe(false);
      expect(result.problems[0]).toContain(
        "finished as blocked: no shell access",
      );
    });

    it("fails when the judge reports product changes of its own", async () => {
      judge({ claim: { changedFiles: ["app.ts", reportPath()] } });
      const result = await verify();
      expect(result.ok).toBe(false);
      expect(result.problems).toHaveLength(1);
      expect(result.problems[0]).toContain("reports product changes (app.ts)");
    });

    it.each([
      ["an empty report", "\n", "is empty"],
      ["a report without a verdict", "| C1 | PASS |\n", "has no verdict line"],
    ])("fails for %s", async (_name, body, problem) => {
      judge({ body });
      const result = await verify();
      expect(result.ok).toBe(false);
      expect(result.verdict).toBeNull();
      expect(result.problems[0]).toContain(problem);
    });
  });

  describe("inline fallback", () => {
    it("passes with a downgrade warning when the fallback is on record", async () => {
      writeReport();
      recordFallback();
      const result = await verify();
      expect(result).toMatchObject({
        ok: true,
        mode: "inline-fallback",
        judge: null,
      });
      expect(result.warnings).toEqual([
        "judge ran inline in the implementing session at iteration 1; the verdict is not independent",
      ]);
    });

    it("requires the record for the same iteration", async () => {
      writeReport(1);
      writeReport(12);
      recordFallback(1);
      expect((await verify(12)).ok).toBe(false);
      expect((await verify(1)).ok).toBe(true);
    });

    it("still requires a report with a verdict", async () => {
      writeReport(1, "inline notes\n");
      recordFallback();
      const result = await verify();
      expect(result.ok).toBe(false);
      expect(result.mode).toBeNull();
    });
  });

  describe("same vendor and model warning", () => {
    it("warns once, without blocking, when judge and implementer match", async () => {
      implementer("backend-engineer", "claude", "claude-opus");
      judge({ vendor: "claude", model: "claude-opus" });
      const result = await verify();
      expect(result.ok).toBe(true);
      expect(result.warnings).toEqual([
        "the judge and implementer backend-engineer share vendor claude and model claude-opus; the verdict is not an independent model's opinion",
      ]);
    });

    it("stays silent for a different model on the same vendor", async () => {
      implementer("backend-engineer", "claude", "claude-opus");
      judge({ vendor: "claude", model: "claude-sonnet" });
      expect((await verify()).warnings).toEqual([]);
    });

    it("stays silent for a different vendor", async () => {
      implementer("backend-engineer", "codex");
      judge({ vendor: "claude" });
      expect((await verify()).warnings).toEqual([]);
    });

    it("warns when the vendor matches and no model is recorded", async () => {
      implementer("backend-engineer", "claude");
      judge({ vendor: "claude" });
      expect((await verify()).warnings).toEqual([
        "the judge and implementer backend-engineer share vendor claude, with no different model recorded; the verdict is not an independent model's opinion",
      ]);
    });

    it("treats this session as the implementer when no other role ran", async () => {
      // A native judge runs on the coordinator's own runtime vendor.
      judge({ vendor: "native" });
      const result = await verify();
      expect(result.implementers).toEqual([
        { runId: null, agentId: "this session", vendor: "claude", model: null },
      ]);
      expect(result.warnings).toHaveLength(1);
      expect(result.warnings[0]).toContain("implementer this session");
    });

    // An Orca worker begins its own run, so its receipt names its own vendor
    // even though the coordinator that verifies runs on another one.
    it("uses the vendor a native run recorded, not the verifying session's", async () => {
      implementer("backend-engineer", "native", undefined, "claude");
      judge({ vendor: "native", runtimeVendor: "codex" });
      const result = await verify();
      expect(result.ok).toBe(true);
      expect(result.judge?.vendor).toBe("codex");
      expect(result.implementers[0]?.vendor).toBe("claude");
      expect(result.warnings).toEqual([]);
    });

    it("warns when native judge and implementer recorded the same vendor", async () => {
      implementer("backend-engineer", "native", undefined, "codex");
      judge({ vendor: "native", runtimeVendor: "codex" });
      const result = await verify();
      expect(result.judge?.vendor).toBe("codex");
      expect(result.warnings).toEqual([
        "the judge and implementer backend-engineer share vendor codex, with no different model recorded; the verdict is not an independent model's opinion",
      ]);
    });

    it("names only the implementers that match, once per role", async () => {
      implementer("backend-engineer", "codex");
      implementer("frontend-engineer", "claude");
      implementer("frontend-engineer", "claude");
      judge({ vendor: "claude" });
      const result = await verify();
      expect(result.implementers.map((entry) => entry.agentId)).toEqual([
        "backend-engineer",
        "frontend-engineer",
      ]);
      expect(result.warnings).toHaveLength(1);
      expect(result.warnings[0]).toContain(
        "implementer frontend-engineer share",
      );
    });
  });

  describe("failure events and input validation", () => {
    it("appends gate.failed to the active session unless told not to", async () => {
      activateWorkflowSession({
        projectDir: root,
        sid: "oma-mode-l1",
        workflow: "oma-mode",
      });
      const silent = await verifyJudgeArtifacts({
        projectDir: root,
        sessionId: SID,
        emitOnFail: false,
        env,
      });
      expect(silent.emitted).toBe(false);

      const result = await verify();
      expect(result.emitted).toBe(true);
      const event = readEvents(root, "oma-mode-l1").at(-1);
      expect(event?.kind).toBe("gate.failed");
      expect(event?.payload).toMatchObject({
        workflow: "oma-mode",
        gate: "judge-artifacts",
        reason: "judge_unverified",
        sessionId: SID,
      });
    });

    it("emits nothing when the gate passes", async () => {
      activateWorkflowSession({
        projectDir: root,
        sid: "oma-mode-l1",
        workflow: "oma-mode",
      });
      judge();
      const before = readEvents(root, "oma-mode-l1").length;
      expect((await verify()).emitted).toBe(false);
      expect(readEvents(root, "oma-mode-l1")).toHaveLength(before);
    });

    it("rejects a session id that could leave the results directory", async () => {
      await expect(
        verifyJudgeArtifacts({ projectDir: root, sessionId: "../x", env }),
      ).rejects.toThrow("Invalid session id");
    });

    it("rejects a non-positive iteration", async () => {
      await expect(verify(0)).rejects.toThrow("positive integer");
    });
  });
});
