import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type {
  MemoryObservePayload,
  MemoryObserveReceipt,
} from "../types/memory.js";
import {
  createAgentMemoryScope,
  filterAgentMemoryResults,
  handoffAgentMemoryScope,
} from "./agentmemory-scope.js";
import {
  createAgentMemoryProvider,
  createNoneMemoryProvider,
} from "./memory-provider.js";

const { get, post } = vi.hoisted(() => ({ get: vi.fn(), post: vi.fn() }));
vi.mock("../io/http.js", () => ({ http: { get, post } }));
vi.mock("./agentmemory-auth.js", () => ({
  agentMemoryAuthHeaders: () => ({}),
}));
vi.mock("../../../.agents/hooks/core/session-storage.ts", () => ({
  projectIdentity: (projectDir: string) => ({
    projectDir,
    profile: "1",
    projectId: projectDir,
  }),
}));

const env = { AGENTMEMORY_URL: "https://memory.invalid", OMA_PROFILE: "1" };
const projectDir = "/removed/worktree";
const handoff = {
  version: 1 as const,
  profile: "1",
  repo: "a".repeat(32),
  work: "b".repeat(32),
  branch: "c".repeat(32),
  writer: "d".repeat(32),
};
const eventId = "event-1001";
const payload: MemoryObservePayload = {
  sessionId: "sid",
  source: "oma-workflow",
  content: "sanitized",
  timestamp: "2025-01-01T00:00:00.000Z",
  eventId,
  handoff,
  projectDir,
};
const provider = () => createAgentMemoryProvider({ env, projectDir });
const completed = { status: "accepted", state: "completed", eventId };
const duplicate = { ...completed, status: "duplicate", deduplicated: true };

beforeEach(() => {
  vi.useFakeTimers({ now: 2_000_000_000_000 });
  get.mockResolvedValue({
    status: 200,
    headers: {},
    data: { service: "agentmemory", version: "0.9.39" },
  });
});
afterEach(() => {
  vi.useRealTimers();
  vi.resetAllMocks();
});

describe("AgentMemory capture acknowledgements", () => {
  it.each([
    [201, completed, true],
    [200, duplicate, true],
    [200, { ...duplicate, state: "dead" }, false],
    [200, { ...duplicate, state: "pending" }, false],
    [202, { ...completed, state: "retrying" }, false],
    [201, { ...completed, success: false }, false],
    [201, { ...completed, eventId: "other-1001" }, false],
    [201, { ...completed, durableAfterMs: 1000 }, false],
    [200, { success: true }, false],
    [204, {}, false],
    [401, completed, false],
  ] as const)("handles %i %j", async (status, data, accepted) => {
    post.mockResolvedValueOnce({ status, data });
    expect(await provider().observe(payload)).toBe(accepted);
  });

  it("retains a completed receipt until a duplicate confirms durability on the same boot", async () => {
    const receipts: MemoryObserveReceipt[] = [];
    const onReceipt = (receipt: MemoryObserveReceipt) => {
      receipts.push(receipt);
    };
    const send = (status: number, bootId: string) => {
      post.mockResolvedValueOnce({
        status,
        data: {
          ...(status === 201 ? completed : duplicate),
          bootId,
          durableAfterMs: 1000,
          acceptedAt: new Date().toISOString(),
        },
      });
      return provider().observe({
        ...payload,
        receipt: receipts.at(-1),
        onReceipt,
      });
    };
    expect(await send(201, "boot0001")).toBe(false);
    vi.advanceTimersByTime(1100);
    expect(await send(200, "boot0002")).toBe(false);
    vi.advanceTimersByTime(500);
    expect(await send(200, "boot0002")).toBe(false);
    vi.advanceTimersByTime(500);
    expect(await send(200, "boot0002")).toBe(true);
    for (const [url, body] of post.mock.calls) {
      expect(url).toBe(`${env.AGENTMEMORY_URL}/agentmemory/observe`);
      expect(body).toMatchObject({ eventId, timestamp: payload.timestamp });
      expect(body.cwd).not.toContain(projectDir);
    }
  });

  it("keeps one-shot imports usable when the server advertises delayed persistence", async () => {
    post.mockImplementationOnce((_url: string, body: { eventId: string }) => ({
      status: 201,
      data: {
        ...completed,
        eventId: body.eventId,
        bootId: "boot0001",
        durableAfterMs: 500,
      },
    }));
    expect(
      await provider().observe({
        sessionId: "sid",
        source: "oma-memory-import:codex",
        content: "imported",
      }),
    ).toBe(true);
  });

  it("retains the original path owner and timestamp on pre-handoff replay", async () => {
    const local = createAgentMemoryScope(projectDir, env);
    post.mockResolvedValueOnce({ status: 201, data: completed });
    expect(await provider().observe({ ...payload, handoff: undefined })).toBe(
      true,
    );
    expect(post.mock.calls[0]?.[1]).toMatchObject({
      eventId,
      timestamp: payload.timestamp,
      project: local.project,
      cwd: projectDir,
    });
  });

  it("derives a stable safe ID when replaying legacy event IDs", async () => {
    post.mockResolvedValue({ status: 202, data: { state: "retrying" } });
    const legacy = { ...payload, eventId: "unsafe / id" };
    await provider().observe(legacy);
    vi.advanceTimersByTime(15000);
    await provider().observe(legacy);
    expect(post.mock.calls[0]?.[1].eventId).toMatch(/^[a-zA-Z0-9_.:-]{8,128}$/);
    expect(post.mock.calls[0]?.[1]).toEqual(post.mock.calls[1]?.[1]);
  });
});

describe("AgentMemory work ownership", () => {
  it("separates similar facts by work even when the daemon ignores sessionId and importance", async () => {
    post.mockResolvedValue({ status: 201, data: { success: true } });
    const write = (scope: typeof handoff) =>
      provider().remember?.({
        sessionId: "same",
        content: "same text",
        handoff: scope,
      });
    expect(await write(handoff)).toBe(true);
    expect(await write({ ...handoff, work: "0".repeat(32) })).toBe(true);
    expect(await write({ ...handoff, branch: "1".repeat(32) })).toBe(true);
    expect(await write({ ...handoff, writer: "2".repeat(32) })).toBe(true);
    const [first, other, parallel, same] = post.mock.calls.map(
      ([, body]) => body,
    );
    expect(first.project).not.toBe(other.project);
    expect(first.project).not.toBe(parallel.project);
    expect(first.concepts).not.toEqual(other.concepts);
    expect(first.project).toBe(same.project);
    expect(first).toEqual({
      content: "same text",
      type: "fact",
      project: first.project,
      concepts: first.concepts,
    });
    expect(await write({ ...handoff, profile: "2" })).toBe(false);
    expect(await write({ ...handoff, repo: "unsanitized" })).toBe(false);
    expect(post).toHaveBeenCalledTimes(4);
    post.mockResolvedValueOnce({ status: 201, data: { success: false } });
    expect(await write(handoff)).toBe(false);
  });

  it("denies missing, malformed or conflicting ownership even with an own marker", () => {
    const local = createAgentMemoryScope(projectDir, env);
    const own = handoffAgentMemoryScope(local, handoff);
    const observation = { sessionId: "memory", concepts: [own.concept] };
    const valid = { observation };
    const results = [
      valid,
      { observation: {} },
      { observation, project: local.project },
      { observation, concepts: [local.concept] },
      { observation, sessionId: 1 },
      { observation: { ...observation, concepts: [own.concept, 0] } },
      {
        observation: { ...observation, concepts: [own.concept, local.concept] },
      },
    ];
    expect(filterAgentMemoryResults({ results }, own)).toEqual({
      results: [valid],
    });
    expect(filterAgentMemoryResults({ results }, local)).toEqual({
      results: [],
    });
  });

  it("keeps the disabled provider offline", async () => {
    expect(await createNoneMemoryProvider().observe(payload)).toBe(false);
    expect(get).not.toHaveBeenCalled();
    expect(post).not.toHaveBeenCalled();
  });
});
