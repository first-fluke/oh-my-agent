import { beforeEach, expect, it, vi } from "vitest";
import { withMemoryAdapter } from "../../../.agents/hooks/core/memory-adapter.ts";
import { onBoundary } from "../../../.agents/hooks/core/state-boundary.ts";
import type {
  OmaEvent,
  StateIndex,
} from "../../../.agents/hooks/core/state-core.ts";

const h = vi.hoisted(() => ({
  index: { schemaVersion: 1, active: {} } as StateIndex,
  own: false,
  emit: vi.fn(),
  recall: vi.fn(),
  read: vi.fn(),
  local: vi.fn(),
  render: vi.fn(),
}));
vi.mock("node:fs", async (original) => ({
  ...(await original<typeof import("node:fs")>()),
  existsSync: () => h.own,
  readdirSync: () => ["work-state-chat.json"],
  readFileSync: () => JSON.stringify({ omaSid: "own", activatedAt: event.ts }),
}));
vi.mock("../../../.agents/hooks/core/state-core.ts", async (original) => ({
  ...(await original<
    typeof import("../../../.agents/hooks/core/state-core.ts")
  >()),
  readIndex: () => structuredClone(h.index),
  updateIndex: (_: string, mutate: (index: StateIndex) => void) => {
    mutate(h.index);
    return h.index;
  },
  readEvents: () =>
    h.own
      ? [
          {
            kind: "session.created",
            sid: "own",
            vendor: "codex",
            vendorSid: "chat",
          },
        ]
      : [],
  vendorHomePayload: () => ({}),
}));
vi.mock("../../../.agents/hooks/core/state-emit.ts", () => ({
  emitEvent: h.emit,
}));
vi.mock("../../../.agents/hooks/core/vendor-renderer.ts", () => ({
  renderHandoffCard: h.render,
}));
vi.mock("../../../.agents/hooks/core/inject-log.ts", () => ({
  writeInjectLog: vi.fn(),
  redactSecrets: (text: string) => text,
}));
vi.mock("../../../.agents/hooks/core/agentmemory-client.ts", () => ({
  recallFacts: h.recall,
  recordRecallTelemetry: vi.fn(),
}));

const scope = {
  version: 1 as const,
  profile: "0",
  repo: "a".repeat(32),
  work: "b".repeat(32),
  branch: "c".repeat(32),
  writer: "d".repeat(32),
};
const event: OmaEvent = {
  sid: "other-worktree",
  vendor: "claude",
  ts: "2026-01-02T01:00:00Z",
  kind: "work.checkpoint",
  handoff: scope,
  eventId: "checkpoint1",
  writerPid: 1,
};
const boundary = (
  prompt = "이어서 해줘",
  compact = false,
  host = "codex",
  sid = "chat",
) =>
  withMemoryAdapter(
    {
      local: h.local,
      observe: vi.fn(),
      recall: vi.fn(),
    },
    () =>
      onBoundary(
        "project",
        host === "kiro" ? "kiro" : "codex",
        sid,
        prompt,
        compact,
        host,
      ),
  );
beforeEach(() => {
  vi.resetAllMocks();
  h.own = false;
  h.index = { schemaVersion: 1, active: {} };
  h.local.mockResolvedValue({ scope, read: h.read });
  h.read.mockReturnValue({ events: [event], closed: false, staleHead: false });
  h.recall.mockResolvedValue([]);
  h.render.mockImplementation(({ events, facts, ownSid }) =>
    events.length || facts.length ? "card" : (ownSid ?? ""),
  );
});
it("finds exact local work on a cold Korean prompt without lexical or active SID hits", async () => {
  expect(await boundary()).toBe("card");
  expect(h.render).toHaveBeenCalledWith(
    expect.objectContaining({
      events: [event],
      priorSid: event.sid,
      ownSid: undefined,
    }),
  );
  expect(h.index.active).toEqual({});
  expect(h.emit).not.toHaveBeenCalled();
  expect(h.recall).toHaveBeenCalledWith(
    expect.stringContaining("이어서 해줘"),
    5,
    "project",
    scope,
  );
});
it("deduplicates across alternating hosts by scoped work and compaction generation", async () => {
  expect(await boundary()).toBe("card");
  expect(await boundary("continue", false, "opencode")).toBe("card");
  expect(await boundary()).toBeNull();
  expect(await boundary("", true)).toBe("card");
  expect(await boundary()).toBeNull();
  h.local.mockResolvedValueOnce({
    scope: { ...scope, branch: "0".repeat(32) },
    read: h.read,
  });
  expect(await boundary()).toBe("card");
  expect(await boundary()).toBeNull();
  expect(h.render).toHaveBeenCalledTimes(4);
});
it("retries empty startup and failed render on the first prompt", async () => {
  h.read.mockReturnValueOnce({ events: [], closed: false, staleHead: false });
  expect(await boundary("")).toBeNull();
  expect(h.recall).not.toHaveBeenCalled();
  h.render.mockReturnValueOnce("");
  expect(await boundary()).toBeNull();
  expect(await boundary()).toBe("card");
});
it("announces a newly opened workflow without replaying the earlier work card", async () => {
  expect(await boundary()).toBe("card");
  h.own = true;
  expect(await boundary()).toBe("own");
  expect(h.read).toHaveBeenCalledOnce();
  expect(h.recall).toHaveBeenCalledOnce();
  expect(h.emit).toHaveBeenCalledWith(
    "project",
    "own",
    expect.objectContaining({ kind: "boundary" }),
  );
  expect(await boundary()).toBeNull();
});
it("publishes one result for concurrent renders and keeps stateless Kiro turns independent", async () => {
  expect((await Promise.all([boundary(), boundary()])).filter(Boolean)).toEqual(
    ["card"],
  );
  for (let i = 0; i < 2; i++)
    expect(await boundary("continue", false, "kiro", "unknown")).toBe("card");
});
it.each(["closed", "staleHead"])(
  "suppresses remote resurrection of %s work",
  async (flag) => {
    h.read.mockReturnValue({ events: [], [flag]: true });
    expect(await boundary()).toBeNull();
    expect(h.recall).not.toHaveBeenCalled();
  },
);
