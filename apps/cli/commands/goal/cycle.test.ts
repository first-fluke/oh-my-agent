import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { Command } from "commander";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { beginAgentRun, finishAgentRun } from "../../state/agent-results.js";
import { createCommandSurface } from "../../utils/command-surface.js";
import { registerGoal } from "./command.js";
import { REVIEW_ROUNDS, TASK_ATTEMPTS } from "./cycle.js";

const REVIEWS = "20261225-101500-reviews";

describe("goal cycle", () => {
  let root: string;
  let previousExitCode: typeof process.exitCode;
  let output: string[];

  beforeEach(() => {
    previousExitCode = process.exitCode;
    process.exitCode = 0;
    root = mkdtempSync(join(tmpdir(), "oma-goal-cycle-"));
    mkdirSync(join(root, ".agents", "results"), { recursive: true });
    vi.spyOn(process, "cwd").mockReturnValue(root);
    output = [];
    for (const stream of ["log", "error"] as const)
      vi.spyOn(console, stream).mockImplementation((...values) => {
        output.push(values.join(" "));
      });
  });

  afterEach(() => {
    vi.restoreAllMocks();
    process.exitCode = previousExitCode;
    rmSync(root, { recursive: true, force: true });
  });

  /** One run of a review; `exitCode` 1 is a reviewer that broke off. */
  function review(taskId: string, sessionId = REVIEWS, exitCode = 0): void {
    const run = beginAgentRun({
      root,
      workspace: root,
      agentId: "qa-reviewer",
      taskId,
      sessionId,
      vendor: "native",
    });
    finishAgentRun(root, run.runId, exitCode, {
      status: "completed",
      changedFiles: [],
      unresolved: [],
      artifacts: [],
      verificationSkipped: "review by reading",
    });
  }

  function plan(sessionId: string, extra: Record<string, unknown> = {}): void {
    writeFileSync(
      join(root, ".agents", "results", `plan-${sessionId}.json`),
      JSON.stringify({
        tasks: [{ id: "task-3", agent: "qa", dependencies: [] }],
        ...extra,
      }),
    );
  }

  async function ask(taskId: string, ...more: string[]): Promise<string> {
    const session = more.includes("--session-id")
      ? []
      : ["--session-id", REVIEWS];
    output = [];
    process.exitCode = 0;
    const program = new Command().exitOverride();
    registerGoal(program);
    await program.parseAsync(
      createCommandSurface(program).normalize([
        "goal",
        "cycle",
        "--task-id",
        taskId,
        ...session,
        ...more,
      ]),
      { from: "user" },
    );
    return output.join("\n");
  }

  it("counts the finished runs of a review and stops at the limit", async () => {
    expect(await ask("verify")).toContain("Review round 1/2 may start");
    review("verify");
    expect(await ask("verify")).toContain("Review round 2/2 may start");
    // Asking is not a round: an agent may ask again after a compaction.
    expect(await ask("verify")).toContain("Review round 2/2 may start");
    expect(process.exitCode).toBe(0);
    review("verify");
    expect(await ask("verify")).toContain("No review round is left");
    expect(process.exitCode).toBe(3);
  });

  it("counts every review and every session for itself", async () => {
    review("verify");
    review("verify");
    review("release", "20261224-090000-reviews");
    expect(await ask("release")).toContain(
      `Review round 1/2 may start: no run of release in session ${REVIEWS} yet`,
    );
  });

  it("does not count a reviewer that broke off as a round, but as an attempt", async () => {
    review("verify", REVIEWS, 1);
    review("verify", REVIEWS, 1);
    expect(await ask("verify")).toContain("Review round 1/2 may start");
    review("verify", REVIEWS, 1);
    expect(await ask("verify")).toContain("3 of 3 attempts used");
    expect(process.exitCode).toBe(3);
  });

  it("goes on counting in a new session of the same plan", async () => {
    plan("first", { lineage_id: "first" });
    review("task-3", "first");
    review("task-3", "first");
    plan("second", { lineage_id: "first" });
    expect(await ask("task-3", "--session-id", "second")).toContain(
      "No review round is left",
    );
  });

  it("names a task that the plan does not have", async () => {
    plan("first");
    expect(await ask("review", "--session-id", "first")).toBe(
      "The plan of first has no task review",
    );
    expect(process.exitCode).toBe(1);
  });

  it("takes another limit from the user", async () => {
    for (let round = 0; round < 3; round++) review("verify");
    expect(JSON.parse(await ask("verify", "--max", "4", "--json"))).toEqual({
      sessionId: REVIEWS,
      taskId: "verify",
      finished: 3,
      max: 4,
      runs: 3,
      left: true,
    });
    await ask("verify", "--max", "0");
    expect(process.exitCode).toBe(1);
  });

  it("has the limits that dispatch.md tells agents", () => {
    const limits = readFileSync(
      join(__dirname, "../../../../.agents/skills/_shared/core/dispatch.md"),
      "utf8",
    );
    const limit = (what: string) =>
      Number(new RegExp(`^\\| ${what}[^|]*\\| (\\d+)`, "m").exec(limits)?.[1]);
    expect(limit("Review rounds")).toBe(REVIEW_ROUNDS);
    expect(limit("Attempts of one task")).toBe(TASK_ATTEMPTS);
  });
});
