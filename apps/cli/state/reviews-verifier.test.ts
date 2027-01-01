import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { beginAgentRun, finishAgentRun } from "./agent-results.js";
import { activateWorkflowSession, readEvents } from "./events.js";
import { reviewsSessionId, verifyReviewRuns } from "./reviews-verifier.js";

const SID = "20261225-101500";
const RECORD = {
  plan: { due: true, why: "4 tasks" },
  verify: { due: true, why: "always" },
  refine: { due: false, why: "31 changed lines" },
  flow: { due: false, why: "only the API changed" },
  release: { due: true, why: "migration 0042 adds an index" },
};

describe("ultrawork review gate", () => {
  let root: string;

  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "oma-review-gate-"));
    mkdirSync(join(root, ".agents/results"), { recursive: true });
    mkdirSync(join(root, ".agents/state/memories"), { recursive: true });
    writeFileSync(join(root, "app.ts"), "export const answer = 42;\n");
  });

  afterEach(() => {
    rmSync(root, { recursive: true, force: true });
  });

  const record = (entries: Record<string, unknown> = RECORD): void => {
    writeFileSync(
      join(root, `.agents/results/reviews-${SID}.json`),
      JSON.stringify(entries),
    );
  };

  /** A reviewer run for one row, finished unless `claim` is null. */
  const review = (
    taskId: string,
    options: {
      agentId?: string;
      sessionId?: string;
      claim?: Record<string, unknown> | null;
    } = {},
  ): string => {
    const run = beginAgentRun({
      root,
      workspace: root,
      agentId: options.agentId ?? "qa-reviewer",
      taskId,
      sessionId: options.sessionId ?? reviewsSessionId(SID),
      vendor: "native",
    });
    if (options.claim !== null)
      finishAgentRun(root, run.runId, 0, {
        status: "completed",
        changedFiles: [],
        unresolved: [],
        artifacts: [],
        verificationSkipped: "review by reading the diff and the outputs",
        ...options.claim,
      });
    return run.runId;
  };

  const verify = () =>
    verifyReviewRuns({ projectDir: root, sessionId: SID, emitOnFail: false });

  const rows = async () =>
    Object.fromEntries(
      (await verify()).reviews.map((row) => [row.id, row.status]),
    );

  it("passes when each due review has a finished run of its own", async () => {
    record();
    const ids = ["plan", "verify", "release"].map((id) => review(id));
    // Repairs after a review change the workspace; the review still ran.
    writeFileSync(join(root, "app.ts"), "export const answer = 43;\n");

    const result = await verify();

    expect(result).toMatchObject({ ok: true, due: 3, done: 3, problems: [] });
    expect(result.reviews).toMatchObject([
      { id: "plan", status: "pass", runId: ids[0] },
      { id: "verify", status: "pass", runId: ids[1] },
      { id: "refine", status: "skip", why: "31 changed lines" },
      { id: "flow", status: "skip", why: "only the API changed" },
      { id: "release", status: "pass", runId: ids[2] },
    ]);
  });

  it("fails a due review that no run of its own did", async () => {
    record();
    // One reviewer did all of them under one task id.
    review("verify");

    const result = await verify();

    expect(result).toMatchObject({ ok: false, due: 3, done: 1 });
    expect(result.problems).toEqual([
      `plan: no qa-reviewer run with task id plan in session ${SID}-reviews`,
      `release: no qa-reviewer run with task id release in session ${SID}-reviews`,
    ]);
    expect(result.remediation).toContain(`session ${SID}-reviews`);
  });

  it("counts only a reviewer run in the session of the reviews", async () => {
    record();
    review("plan", { sessionId: SID });
    review("verify", { agentId: "backend-engineer" });
    review("release");

    expect(await rows()).toMatchObject({ plan: "fail", verify: "fail" });
  });

  it("takes the newest run of a review", async () => {
    record();
    review("plan");
    review("plan", { claim: null });
    review("verify", { claim: { status: "failed" } });
    review("verify");
    review("release", {
      claim: { status: "partial", unresolved: ["ran out of time"] },
    });

    const result = await verify();

    expect(result.reviews.map((row) => row.status)).toEqual([
      "fail",
      "pass",
      "skip",
      "skip",
      "fail",
    ]);
    expect(result.problems[0]).toContain("has not finished");
    expect(result.problems[1]).toContain(
      "finished as partial: ran out of time",
    );
  });

  it("fails a reviewer that edited the change", async () => {
    record();
    review("plan");
    review("verify", { claim: { changedFiles: ["app.ts"] } });
    review("release");

    const result = await verify();

    expect(result.problems).toEqual([
      expect.stringMatching(
        /^verify: run .* reports product changes \(app\.ts\)/,
      ),
    ]);
  });

  it("fails a record that leaves a review open", async () => {
    record({
      verify: { due: false, why: "small change" },
      refine: { due: false },
      flow: { due: false, why: "only the API changed" },
      release: { due: false, why: "no migration" },
    });

    const result = await verify();

    expect(result.problems).toEqual([
      "plan: the record does not say whether it is due",
      "verify: `verify` is always due",
      "refine: its entry needs `due` (true or false) and `why` (the reason in words)",
    ]);
  });

  it("fails when there is no record of the due reviews", async () => {
    review("verify");

    const result = await verify();

    expect(result).toMatchObject({ ok: false, reviews: [] });
    expect(result.problems).toEqual([
      `no record of the due reviews: expected .agents/results/reviews-${SID}.json`,
    ]);
  });

  it("appends gate.failed to the active session when it fails", async () => {
    activateWorkflowSession({
      projectDir: root,
      sid: "ultrawork-l1",
      workflow: "ultrawork",
    });
    record();

    const result = await verifyReviewRuns({
      projectDir: root,
      sessionId: SID,
    });

    expect(result.emitted).toBe(true);
    expect(readEvents(root, "ultrawork-l1").at(-1)).toMatchObject({
      kind: "gate.failed",
      payload: { gate: "review-runs", reason: "reviews_unverified" },
    });
  });

  it("rejects a session id that could leave the results directory", async () => {
    await expect(
      verifyReviewRuns({ projectDir: root, sessionId: "../x" }),
    ).rejects.toThrow("Invalid session id");
  });
});
