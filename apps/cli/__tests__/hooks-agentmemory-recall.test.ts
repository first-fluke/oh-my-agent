import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  parseSearchResults,
  recallFacts,
} from "../../../.agents/hooks/core/agentmemory-client.ts";
import { createAgentMemoryScope } from "../state/agentmemory-scope.js";
import { withSelectedHookMemory } from "../state/hook-memory.js";

const post = vi.hoisted(() => vi.fn());
vi.mock("../io/http.js", () => ({ http: { post } }));
vi.mock("../state/agentmemory-auth.js", () => ({
  agentMemoryAuthHeaders: () => ({}),
}));
vi.mock("../state/semantic-memory.js", () => ({
  createMemoryProvider: () => undefined,
}));
vi.mock("../../../.agents/hooks/core/session-storage.ts", () => ({
  projectIdentity: (projectDir: string) => ({
    projectDir,
    projectId: projectDir.includes("team-d") ? "d".repeat(64) : "b".repeat(64),
    profile: "0",
  }),
}));

function recallFromCliHook(
  query: string,
  limit = 5,
  projectDir = "/work/team-b/app",
) {
  return withSelectedHookMemory(
    projectDir,
    () => recallFacts(query, limit, projectDir),
    async () => "agentmemory",
  );
}

describe("CLI-backed hooks recallFacts", () => {
  beforeEach(() => {
    vi.stubEnv("AGENTMEMORY_URL", "https://memory.invalid");
  });
  afterEach(() => {
    vi.unstubAllEnvs();
    post.mockReset();
  });

  it("short-circuits an empty query without touching the network", async () => {
    await expect(recallFromCliHook("   ", 5)).resolves.toEqual([]);
    expect(post).not.toHaveBeenCalled();
  });

  it("never rejects when the daemon transport fails", async () => {
    post.mockRejectedValueOnce(new Error("offline"));
    await expect(recallFromCliHook("adopt recall", 5)).resolves.toEqual([]);
    expect(post).toHaveBeenCalledOnce();
  });

  it("maps enriched results and filters the raw-observe noise floor", async () => {
    const scope = createAgentMemoryScope("/work/team-b/app");
    post.mockResolvedValueOnce({
      status: 200,
      data: {
        format: "full",
        results: [
          {
            score: 9.3,
            observation: {
              narrative: "Decision [x]: adopt recall.",
              facts: ["adopt recall"],
              title: "Decision adopt recall",
              type: "decision",
              concepts: [scope.concept],
            },
          },
          {
            // Raw `/observe` envelope — must be dropped by the score floor.
            score: 0.0066,
            observation: {
              narrative: "",
              facts: [],
              title: "oma-workflow",
              concepts: [scope.concept],
            },
          },
          {
            // No narrative; falls back to joined facts text.
            score: 4.1,
            observation: {
              facts: ["fact a", "fact b"],
              type: "fact",
              concepts: [scope.concept],
            },
          },
        ],
      },
    });

    const facts = await recallFromCliHook("adopt recall", 5);
    expect(facts).toEqual([
      { text: "Decision [x]: adopt recall.", source: "decision", score: 9.3 },
      { text: "fact a; fact b", source: "fact", score: 4.1 },
    ]);
  });

  it("separates same-name projects when a daemon returns mixed and unscoped results", async () => {
    const b = createAgentMemoryScope("/work/team-b/app");
    const d = createAgentMemoryScope("/work/team-d/app");
    post.mockResolvedValue({
      status: 200,
      data: {
        results: [
          {
            score: 8,
            observation: {
              narrative: "B database decision",
              concepts: [b.concept],
            },
          },
          {
            score: 9,
            observation: {
              narrative: "D database decision",
              concepts: [d.concept],
            },
          },
          {
            score: 100,
            observation: { narrative: "Legacy fact with no owner" },
          },
        ],
      },
    });

    expect(await recallFromCliHook("네 진행", 5, b.projectDir)).toEqual([
      { text: "B database decision", score: 8, source: undefined },
    ]);
    expect(await recallFromCliHook("네 진행", 5, d.projectDir)).toEqual([
      { text: "D database decision", score: 9, source: undefined },
    ]);
    expect(b.project).not.toBe(d.project);

    expect(post.mock.calls.map(([, body]) => body)).toEqual([
      {
        query: "네 진행",
        limit: 5,
        project: b.project,
        targetLayer: "memory",
        format: "full",
      },
      {
        query: "네 진행",
        limit: 5,
        project: d.project,
        targetLayer: "memory",
        format: "full",
      },
    ]);
  });
});

describe("parseSearchResults recall TTL", () => {
  const NOW = Date.parse("2026-06-13T00:00:00Z");
  const body = (results: unknown[]) => JSON.stringify({ results });

  afterEach(() => {
    delete process.env.OMA_RECALL_MAX_AGE_DAYS;
  });

  it("drops facts older than the TTL while keeping fresh and undated ones", () => {
    const facts = parseSearchResults(
      body([
        {
          score: 8,
          observation: {
            narrative: "stale decision",
            type: "decision",
            timestamp: "2026-01-01T00:00:00Z", // ~5 months old → dropped
          },
        },
        {
          score: 8,
          observation: {
            narrative: "fresh decision",
            type: "decision",
            timestamp: "2026-06-10T00:00:00Z", // 3 days old → kept
          },
        },
        {
          score: 8,
          observation: { narrative: "undated decision", type: "decision" }, // unknown age → kept
        },
      ]),
      5,
      NOW,
    );
    expect(facts.map((f) => f.text)).toEqual([
      "fresh decision",
      "undated decision",
    ]);
  });

  it("disables TTL filtering when OMA_RECALL_MAX_AGE_DAYS is 0", () => {
    process.env.OMA_RECALL_MAX_AGE_DAYS = "0";
    const facts = parseSearchResults(
      body([
        {
          score: 8,
          observation: {
            narrative: "ancient decision",
            type: "decision",
            timestamp: "2020-01-01T00:00:00Z",
          },
        },
      ]),
      5,
      NOW,
    );
    expect(facts.map((f) => f.text)).toEqual(["ancient decision"]);
  });

  it("normalises epoch-seconds timestamps", () => {
    const fiveMonthsAgoSec = Math.floor(
      Date.parse("2026-01-01T00:00:00Z") / 1000,
    );
    const facts = parseSearchResults(
      body([
        {
          score: 8,
          observation: {
            narrative: "stale epoch decision",
            type: "decision",
            timestamp: fiveMonthsAgoSec,
          },
        },
      ]),
      5,
      NOW,
    );
    expect(facts).toEqual([]);
  });
});
