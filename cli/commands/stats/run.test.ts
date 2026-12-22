import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { listAllSessionUsage } from "../../io/session-cost.js";
import { aggregateCost, stats } from "./run.js";

vi.mock("../../io/session-cost.js", async (original) => ({
  ...(await original<typeof import("../../io/session-cost.js")>()),
  listAllSessionUsage: vi.fn(),
}));

describe("usage summary", () => {
  it("separates measured tokens from prompt estimates and prices only input", () => {
    vi.mocked(listAllSessionUsage).mockReturnValue([
      {
        sessionId: "s",
        agentId: "a",
        vendor: "codex",
        tokens: 1000,
        recordedAt: "now",
        usageSource: "native-transcript",
        tokenBreakdown: {
          input: 100,
          cacheRead: 500,
          cacheWrite: 0,
          output: 400,
        },
      },
      {
        sessionId: "s",
        agentId: "b",
        vendor: "codex",
        tokens: 10,
        recordedAt: "now",
        state: "reserved",
        usageSource: "prompt-estimate",
      },
      {
        sessionId: "old",
        agentId: "c",
        vendor: "codex",
        tokens: 20,
        recordedAt: "then",
      },
    ]);
    const cost = aggregateCost("/fixture");
    expect(cost).toMatchObject({
      totalTokens: 1030,
      actualTokens: 1000,
      estimatedTokens: 30,
      reservedSpawns: 1,
      totalSpawns: 3,
    });
    expect(cost.estimatedUsd).toBeCloseTo(0.00065);
  });
});

describe("metrics of repeated runs", () => {
  let root: string;
  const git = (...args: string[]) =>
    execFileSync(
      "git",
      [
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "-c",
        "commit.gpgsign=false",
        ...args,
      ],
      {
        cwd: root,
      },
    );
  const commit = (n: number) => {
    writeFileSync(join(root, `${n}.txt`), "line\n");
    git("add", `${n}.txt`);
    git("commit", "--quiet", "-m", `feat: ${n}`);
  };
  const run = async () => {
    const log = vi.spyOn(console, "log").mockImplementation(() => {});
    await stats(true);
    return JSON.parse(String(log.mock.calls.at(-1)?.[0]));
  };

  beforeEach(() => {
    vi.mocked(listAllSessionUsage).mockReturnValue([]);
    root = mkdtempSync(join(tmpdir(), "oma-stats-"));
    git("init", "--quiet");
    vi.spyOn(process, "cwd").mockReturnValue(root);
    for (let n = 0; n <= 10; n++) commit(n);
  });
  afterEach(() => {
    vi.restoreAllMocks();
    rmSync(root, { recursive: true, force: true });
  });

  it("adds each commit once and does not count the run as a session", async () => {
    const store = join(root, ".agents", "state", "memories");
    mkdirSync(store, { recursive: true });
    writeFileSync(join(store, "result-backend-s1.md"), "Status: completed\n");

    expect(await run()).toMatchObject({
      linesAdded: 10,
      sessions: 0,
      skillsUsed: { backend: 1 },
    });
    expect(await run()).toMatchObject({
      linesAdded: 10,
      sessions: 0,
      skillsUsed: { backend: 1 },
    });
    commit(11);
    expect((await run()).linesAdded).toBe(11);
  });

  it("does not add the recent commits again to metrics of an older version", async () => {
    const dir = join(root, ".agents", "state");
    mkdirSync(dir, { recursive: true });
    writeFileSync(
      join(dir, "metrics.json"),
      JSON.stringify({
        ...(await run()),
        linesAdded: 500,
        lastCommit: undefined,
      }),
    );
    expect((await run()).linesAdded).toBe(500);
    commit(11);
    expect((await run()).linesAdded).toBe(501);
  });
});
