import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { validateEventPayload } from "../../../.agents/hooks/core/event-contract.ts";
import { onBoundary } from "../../../.agents/hooks/core/state-boundary.ts";
import type { StateIndex } from "../../../.agents/hooks/core/state-core.ts";
import type { OmaEvent } from "./events.js";
import { lookupLocalHandoff } from "./handoff-recall.js";
import { deriveHandoffScope } from "./handoff-scope.js";
import { withSelectedHookMemory } from "./hook-memory.js";

// The same owned-session and event reducer as production, with the directory,
// context, event log, HEAD and wall clock all held in memory.
const log = vi.hoisted(() => ({
  events: [] as OmaEvent[],
  head: vi.fn(),
  refs: vi.fn(),
  index: { schemaVersion: 1, active: {} } as StateIndex,
  recall: vi.fn(),
}));
vi.mock("node:fs", async (importOriginal) => ({
  ...(await importOriginal<typeof import("node:fs")>()),
  existsSync: () => true,
  readdirSync: log.refs,
}));
vi.mock("../io/git.js", () => ({ getHeadCommit: log.head }));
vi.mock(
  "../../../.agents/hooks/core/session-storage.ts",
  async (importOriginal) => ({
    ...(await importOriginal<
      typeof import("../../../.agents/hooks/core/session-storage.ts")
    >()),
    profileDir: () => "/profile",
    profileSlot: () => "0",
    ownedSessionContext: (sid: string) =>
      sid === "unowned"
        ? null
        : {
            projectDir: "/old",
            projectId: "old",
            profile: "0",
          },
  }),
);
vi.mock("./handoff-scope.js", async (original) => ({
  ...(await original<typeof import("./handoff-scope.js")>()),
  resolveHandoffScope: () => scope,
}));
vi.mock("./hook-memory-provider.js", () => ({
  openHookMemory: vi.fn(() => ({ recall: log.recall })),
}));
vi.mock("./hook-agentmemory.js", () => ({
  recallAgentMemoryForHook: log.recall,
}));
vi.mock("../../../.agents/hooks/core/state-core.ts", () => ({
  getActiveSid: () => null,
  readIndex: () => structuredClone(log.index),
  updateIndex: (_: string, mutate: (index: StateIndex) => void) =>
    mutate(log.index),
  readEvents: (_dir: string, sid: string) =>
    log.events.filter((event) => event.sid === sid),
}));

const head = "a".repeat(40);
const otherHead = "b".repeat(40);
const input = {
  namespace: "home",
  profile: "0",
  projectId: "old",
  sid: "one",
  origin: "git@example.org:owner/repo.git",
  commonDir: "/old/.git",
  branch: "main",
  explicit: "issue:42",
};
const scope = deriveHandoffScope({ ...input, projectId: "cold", sid: "new" });
const snapshot = {
  base: head,
  fingerprint: "1".repeat(64),
  staged: 1,
  unstaged: 2,
  untracked: 0,
  verification: "unknown",
  next: "unknown",
};
const decision = {
  subject: "API",
  decision: "use JSON",
  rationale: "compatibility",
};
function add(
  id: string,
  secondsAgo: number,
  change: Partial<typeof input> = {},
  kind = "work.checkpoint",
  payload: Record<string, unknown> = snapshot,
) {
  const owner = { ...input, ...change };
  const event = {
    eventId: id,
    ts: new Date(Date.now() - secondsAgo * 1000).toISOString(),
    writerPid: 1,
    sid: owner.sid,
    vendor: "claude",
    kind,
    handoff: deriveHandoffScope(owner),
    payload,
  };
  log.events.push(event);
  return event;
}
const lookup = () => lookupLocalHandoff("/cold", scope);
const ids = () => lookup().events.map((e) => e.eventId);
beforeEach(() => {
  vi.useFakeTimers();
  vi.setSystemTime(new Date("2026-04-01T00:00:00Z"));
  vi.stubEnv("OMA_RECALL_MAX_AGE_DAYS", undefined);
  log.events = [];
  log.index = { schemaVersion: 1, active: {} };
  log.recall.mockReset();
  log.head.mockReset().mockReturnValue(head);
  log.refs
    .mockReset()
    .mockImplementation(() => log.events.map((e) => `${e.sid}.ref`));
});
afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllEnvs();
});

describe("local work heads", () => {
  it("does not load the delivery adapter for disabled recall", async () => {
    log.recall.mockResolvedValue([]);
    await withSelectedHookMemory(
      "/cold",
      () => onBoundary("/cold", "codex", "disabled", "Thanks"),
      async () => "none",
    );
    expect(log.recall).not.toHaveBeenCalled();
  });
  it("renders local evidence on a stalled cold search and rehydrates it after compaction", async () => {
    add("latest", 60);
    add("ended", 30, {}, "session.ended", { status: "completed" });
    const started = Promise.withResolvers<AbortSignal>();
    log.recall.mockImplementationOnce(
      (_query, _limit, _dir, _scope, signal) => {
        started.resolve(signal);
        return new Promise(() => {});
      },
    );
    const boundary = (prompt: string, compact = false) =>
      withSelectedHookMemory(
        "/cold",
        () => onBoundary("/cold", "codex", "cold-chat", prompt, compact),
        async () => "agentmemory",
      );
    const response = boundary("이어서 해줘");
    const signal = await started.promise;
    await vi.advanceTimersByTimeAsync(200);
    expect(signal.aborted).toBe(true);
    const card = await response;
    expect(card).toContain('L1 "claude"');
    expect(card).toContain('verification "unknown"');
    expect(card).toContain('staged "1"');
    expect(await boundary("continue")).toBeNull();
    expect(await boundary("", true)).toBe(card);
    expect(log.recall).toHaveBeenCalledOnce();
    expect(log.index.active).toEqual({});
  });
  it("finds an ended Claude session in a cold checkout without prompt, index or active SID", () => {
    add("current", 30);
    add("ended", 10, {}, "session.ended", { status: "completed" });
    expect(ids()).toEqual(["current"]);
    expect(log.head).toHaveBeenCalledWith("/cold");
    expect(log.refs.mock.calls.map(([p]) => p.replaceAll("\\", "/"))).toEqual([
      `/profile/handoff/v1/${scope.repo}/${scope.work}`,
      `/profile/handoff/v1/${scope.repo}/facts`,
    ]);
  });
  it("keeps one latest head per conflicting writer, irrespective of arrival order, ties and duplicates", () => {
    const first = add("same", 10);
    add("same", 10, { sid: "two" }, "work.checkpoint", {
      ...snapshot,
      fingerprint: "2".repeat(64),
    });
    add("old", 80);
    log.events.push(first);
    const initial = lookup().events;
    expect(initial).toHaveLength(2);
    expect(new Set(initial.map((e) => e.handoff?.writer)).size).toBe(2);
    log.events.reverse();
    expect(lookup().events).toEqual(initial);
  });
  it("keeps the exact head ahead of newer notes without promoting sibling branches", () => {
    add("exact", 100);
    add("sibling", 1, { branch: "other" });
    add("newer", 30, {}, "decision.made", decision);
    expect(ids()).toEqual(["exact", "newer", "sibling"]);
  });
  it("won't fall back to a superseded head or attach an old writer's blockers after a checkout change", () => {
    add("latest", 10, {}, "work.checkpoint", { ...snapshot, base: otherHead });
    add("old", 30);
    add("blocked", 20, {}, "blocker.raised", { summary: "old" });
    add("ok", 40, { sid: "two" });
    expect(ids()).toEqual(["ok"]);
    expect(lookup().staleHead).toBe(true);
    log.head.mockReturnValue(null);
    expect(ids()).toEqual([]);
  });
  it("requires matching HEAD on related issue branches, preserving exact priority and promoted repository decisions", () => {
    add("exact", 80);
    add("same issue", 50, { branch: "feature" });
    add("no evidence", 30, { branch: "unverified" }, "decision.made", decision);
    add("wrong HEAD", 20, { branch: "other" }, "work.checkpoint", {
      ...snapshot,
      base: otherHead,
    });
    add("parallel", 10, { explicit: "issue:99" });
    add("fork", 10, { origin: "git@example.org:fork/repo.git" });
    add("promoted", 5, { explicit: "issue:99" }, "decision.made", {
      ...decision,
      promoted: true,
    });
    expect(ids()).toEqual(["exact", "same issue", "promoted"]);
    expect(lookup().staleHead).toBe(false);
  });
  it("orders by actual L1 time across offsets and disallows old-base failed attempts", () => {
    const current = add("latest", 10);
    current.ts = "2026-03-31T14:59:50-09:00";
    add("previous", 120);
    add("timeout", 20, {}, "attempt.failed", {
      cause: "gate_timeout",
      resolution: "unknown",
      evidence: "test",
      base: otherHead,
    });
    expect(ids()).toEqual(["latest"]);
  });
  it("rejects invalid closure flags and ignores future heads and closures", () => {
    expect(
      validateEventPayload("work.checkpoint", { ...snapshot, closed: "false" }),
    ).toContain("payload.closed must be a boolean");
    add("future", -60, {}, "work.checkpoint", { ...snapshot, base: otherHead });
    add("future closure", -120, { sid: "another" }, "work.checkpoint", {
      ...snapshot,
      closed: true,
    });
    add("valid", 30);
    expect(ids()).toEqual(["valid"]);
    expect(lookup().closed).toBe(false);
  });
  it("treats explicit work closure as terminal across writers even if the marker ages out", () => {
    add("late", 10, { sid: "two" });
    add("closed", 40 * 86400, {}, "work.checkpoint", {
      ...snapshot,
      closed: true,
    });
    add("fact", 20, { explicit: "issue:5" }, "decision.made", {
      ...decision,
      promoted: true,
    });
    expect(lookup().closed).toBe(true);
    expect(ids()).toEqual(["fact"]);
  });
  it("expires old and future records, respecting the explicit TTL and disable switch", () => {
    add("future", -500, { sid: "bad" });
    add("recent", 3600);
    add("old", 40 * 86400, { sid: "old" });
    expect(ids()).toEqual(["recent"]);
    vi.stubEnv("OMA_RECALL_MAX_AGE_DAYS", "0.01");
    expect(ids()).toEqual([]);
    vi.stubEnv("OMA_RECALL_MAX_AGE_DAYS", "0");
    expect(ids()).toEqual(["recent", "old"]);
  });
  it("doesn't accept a forged writer or an unowned session as authority", () => {
    add("valid", 30);
    add("invalid", 10, { projectId: "forged" }, "work.checkpoint", {
      ...snapshot,
      closed: true,
    });
    add("unowned", 10, { sid: "unowned" }, "work.checkpoint", {
      ...snapshot,
      closed: true,
    });
    expect(ids()).toEqual(["valid"]);
    expect(lookup().closed).toBe(false);
  });
});
