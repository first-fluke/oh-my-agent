import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  parseSearchResults,
  recallFacts,
  recallTelemetry,
  recordRecallTelemetry,
  safeRecallQuery,
} from "../../../.agents/hooks/core/agentmemory-client.ts";
import { withMemoryAdapter } from "../../../.agents/hooks/core/memory-adapter.ts";
import {
  createAgentMemoryScope,
  handoffAgentMemoryScope,
} from "./agentmemory-scope.js";
import { recallAgentMemoryForHook } from "./hook-agentmemory.js";
import {
  createAgentMemoryProvider,
  parseMemoryRecallResults,
} from "./memory-provider.js";

const { auth, post, get } = vi.hoisted(() => ({
  auth: vi.fn(() => ({})),
  post: vi.fn(),
  get: vi.fn(),
}));
vi.mock("../io/http.js", () => ({ http: { post, get } }));
vi.mock("./agentmemory-auth.js", () => ({ agentMemoryAuthHeaders: auth }));
vi.mock("../../../.agents/hooks/core/session-storage.ts", () => ({
  projectIdentity: (projectDir: string) => ({
    projectDir,
    profile: "0",
    projectId: "a".repeat(64),
  }),
}));

const now = Date.parse("2026-01-01T00:00:00Z");
const day = 86400000;
const endpoint = "https://memory.invalid";
const projectDir = "/workspace/private";
const handoff = {
  version: 1 as const,
  profile: "0",
  repo: "a".repeat(32),
  work: "b".repeat(32),
  branch: "c".repeat(32),
  writer: "d".repeat(32),
};
const local = createAgentMemoryScope(projectDir, { OMA_PROFILE: "0" });
const scope = handoffAgentMemoryScope(local, handoff);
function memory(
  narrative: string,
  score: number,
  ageDays = 0,
  concept = scope.concept,
) {
  return {
    layer: "memory",
    sessionId: "memory",
    score,
    observation: {
      sessionId: "memory",
      narrative,
      timestamp: now - ageDays * day,
      concepts: [concept],
      type: "decision",
    },
  };
}
beforeEach(() => {
  vi.useFakeTimers({ now });
  vi.stubEnv("OMA_PROFILE", "0");
  vi.stubEnv("AGENTMEMORY_URL", endpoint);
  vi.stubEnv("OMA_RECALL_MIN_SCORE", undefined);
  vi.stubEnv("OMA_RECALL_MAX_AGE_DAYS", undefined);
});
afterEach(() => {
  vi.unstubAllEnvs();
  vi.useRealTimers();
  vi.clearAllMocks();
});

describe("AgentMemory memory-layer recall", () => {
  it("keeps multilingual symbols while excluding quoted paths and short credential assignments", () => {
    expect(
      safeRecallQuery(
        '수정 parseState .env.local SERVICE_TOKEN=short "C:\\Users\\example\\private folder\\project.ts" API_KEY: "short key" src/file.ts',
      ),
    ).toBe("수정 parseState file.ts");
  });

  it("recognizes normalized ranks in both parsers without admitting raw observations", () => {
    const data = {
      results: [
        null,
        { ...memory("wrong layer", 8), layer: "observation" },
        { score: 0.006, observation: { title: "oma-workflow" } },
        { score: 61 / 62, observation: { title: "unmarked" } },
        memory("raw fallback unrelated", 0.34),
        memory("distant raw hit", 0.1),
        memory("rank 3", 61 / 63),
        memory("rank 2", 61 / 62),
        memory("old", 9, 31),
      ],
    };
    const expected = [
      { text: "rank 2", source: "decision", score: 61 / 62 },
      { text: "rank 3", source: "decision", score: 61 / 63 },
    ];
    expect(parseSearchResults(JSON.stringify(data), 5)).toEqual(expected);
    expect(parseMemoryRecallResults(data, 5)).toEqual(expected);
  });

  it("ranks owned lexical matches by freshness, deduplicating before limiting", async () => {
    const before = recallTelemetry();
    const foreign = handoffAgentMemoryScope(local, {
      ...handoff,
      branch: "f".repeat(32),
    });
    post.mockResolvedValueOnce({
      status: 200,
      data: {
        results: [
          memory("state.ts foreign branch", 50, 1, foreign.concept),
          memory("global fact", 15, 2),
          memory("parseState old", 8, 10),
          memory("parseState fresh", 0.28, 1),
          memory("PARSESTATE   fresh", 0.25, 4),
          memory("state.ts parseState", 61 / 64, 5),
          memory("parseState expired", 8, 40),
          memory("noise", 0.001),
        ],
      },
    });
    const query =
      "src/state.ts parseState token=private-value Bearer private-credential https://user:pass@host.test /workspace/private";
    const results = await recallAgentMemoryForHook(
      query,
      3,
      projectDir,
      handoff,
    );
    expect(results.map((result) => result.text)).toEqual([
      "state.ts parseState",
      "parseState fresh",
      "parseState old",
    ]);
    const [url, body, options] = post.mock.calls[0] ?? [];
    expect(url).toBe(`${endpoint}/agentmemory/search`);
    expect(body).toMatchObject({
      query: "state.ts parseState",
      project: scope.project,
      targetLayer: "memory",
      format: "full",
    });
    expect(body).not.toHaveProperty("cwd");
    expect(options.signal).toBeInstanceOf(AbortSignal);
    expect(options.timeout).toBeLessThanOrEqual(200);
    expect(recallTelemetry()).toMatchObject({
      scope: before.scope + 1,
      age: before.age + 1,
      score: before.score + 1,
    });
  });

  it("honors explicit age and score overrides even for normalized ranks", () => {
    vi.stubEnv("OMA_RECALL_MAX_AGE_DAYS", "0");
    vi.stubEnv("OMA_RECALL_MIN_SCORE", "1");
    const data = {
      results: [
        memory("old", 2, 400),
        memory("rank", 61 / 62),
        memory("keyword", 0.3),
      ],
    };
    expect(parseMemoryRecallResults(data, 3).map((fact) => fact.text)).toEqual([
      "old",
    ]);
    vi.stubEnv("OMA_RECALL_MIN_SCORE", "0.25");
    vi.stubEnv("OMA_RECALL_MAX_AGE_DAYS", "1");
    expect(parseMemoryRecallResults(data, 3).map((fact) => fact.text)).toEqual([
      "rank",
      "keyword",
    ]);
  });

  it("keeps a single deadline across adapter startup and cancels stalled HTTP", async () => {
    const before = recallTelemetry();
    const ready = Promise.withResolvers<void>();
    post.mockImplementationOnce(() => new Promise(() => {}));
    const result = withMemoryAdapter(
      {
        observe: vi.fn(),
        async recall(query, limit, dir, owner, signal) {
          await ready.promise;
          return recallAgentMemoryForHook(
            query,
            limit,
            dir ?? projectDir,
            owner,
            signal,
          );
        },
      },
      () => recallFacts("parseState", 3, projectDir, handoff),
    );
    await vi.advanceTimersByTimeAsync(125);
    ready.resolve();
    await vi.advanceTimersByTimeAsync(74);
    const signal = post.mock.calls[0]?.[2].signal;
    expect(signal.aborted).toBe(false);
    await vi.advanceTimersByTimeAsync(1);
    expect(signal.aborted).toBe(true);
    await expect(result).resolves.toEqual([]);
    expect(recallTelemetry().timeout).toBe(before.timeout + 1);
    expect(vi.getTimerCount()).toBe(0);
  });

  it("falls back while an adapter is still loading and prevents a late request", async () => {
    const before = recallTelemetry();
    const ready = Promise.withResolvers<void>();
    const done = vi.fn();
    const result = withMemoryAdapter(
      {
        observe: vi.fn(),
        async recall(query, limit, _dir, owner, signal) {
          await ready.promise;
          return recallAgentMemoryForHook(
            query,
            limit,
            projectDir,
            owner,
            signal,
          );
        },
      },
      () => recallFacts("parseState", 3, projectDir, handoff),
    ).then(done);
    await vi.advanceTimersByTimeAsync(200);
    expect(done).toHaveBeenCalledWith([]);
    ready.resolve();
    await result;
    expect(post).not.toHaveBeenCalled();
    expect(auth).not.toHaveBeenCalled();
    expect(recallTelemetry().timeout).toBe(before.timeout + 1);
  });

  it("cancels direct provider search with no separate health request", async () => {
    post.mockImplementationOnce(() => new Promise(() => {}));
    const result = createAgentMemoryProvider({ projectDir }).recall?.({
      query: "parseState",
    });
    await vi.advanceTimersByTimeAsync(200);
    expect(get).not.toHaveBeenCalled();
    expect(post.mock.calls[0]?.[2].signal.aborted).toBe(true);
    await expect(result).resolves.toEqual([]);
  });

  it("skips expired calls before auth, and counts only status and rendered fact totals", async () => {
    const before = recallTelemetry();
    await recallAgentMemoryForHook(
      "parseState",
      5,
      projectDir,
      handoff,
      AbortSignal.abort(),
    );
    await recallAgentMemoryForHook("   ", 5, projectDir);
    expect(auth).not.toHaveBeenCalled();
    post.mockResolvedValueOnce({
      status: 401,
      data: { error: "private-value" },
    });
    await expect(
      recallAgentMemoryForHook("parseState", 5, projectDir, handoff),
    ).resolves.toEqual([]);
    recordRecallTelemetry("injected", 2);
    expect(recallTelemetry()).toEqual({
      ...before,
      skipped: before.skipped + 1,
      timeout: before.timeout + 1,
      auth: before.auth + 1,
      injected: before.injected + 2,
    });
    expect(Object.values(recallTelemetry()).every(Number.isInteger)).toBe(true);
    expect(vi.getTimerCount()).toBe(0);
  });
});
