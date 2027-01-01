import { beforeEach, describe, expect, it, vi } from "vitest";
import type { OmaEvent } from "./events.js";
import { captureLifecycleEvent, withStopCapture } from "./handoff-capture.js";

const h = vi.hoisted(() => ({
  sessions: new Map<string, string>(),
  events: [] as OmaEvent[],
  snapshot: vi.fn(),
  append: vi.fn(),
  scope: {
    version: 1 as const,
    profile: "0",
    repo: "a".repeat(32),
    work: "b".repeat(32),
    branch: "c".repeat(32),
    writer: "d".repeat(32),
  },
}));
vi.mock("../../../.agents/hooks/core/keyword-detector.js", () => ({
  openSessions: () => h.sessions,
}));
vi.mock("../../../.agents/hooks/core/code-fingerprint.js", () => ({
  captureCodeFingerprint: h.snapshot,
}));
vi.mock("./handoff-scope.js", () => ({ resolveHandoffScope: () => h.scope }));
vi.mock("./events.js", () => ({
  readEvents: (_: string, sid: string) =>
    h.events.filter((event) => event.sid === sid),
  emitEventWithMemory: h.append,
  projectIdentity: (dir: string) => ({ projectId: dir }),
}));

const ctx = { cwd: "/work", vendor: "claude" as const, sid: "vendor-one" };
const code = {
  head: "a".repeat(40),
  treeHash: "e".repeat(64),
  dirty: true,
  staged: 1,
  unstaged: 2,
  untracked: 3,
};
function record(event: Partial<OmaEvent>): OmaEvent {
  const item = {
    kind: "session.created",
    ts: "2026-01-01T00:00:00Z",
    writerPid: 1,
    eventId: "e".repeat(20) + h.events.length,
    sid: "workflow",
    vendor: ctx.vendor,
    vendorSid: ctx.sid,
    handoff: h.scope,
    ...event,
  };
  h.events.push(item);
  return item;
}
const stop = () => withStopCapture(ctx, async () => null);
beforeEach(() => {
  h.sessions.clear();
  h.events.length = 0;
  h.snapshot.mockReset().mockResolvedValue(code);
  h.append
    .mockReset()
    .mockImplementation(async (_: string, sid: string, event: OmaEvent) =>
      record({ ...event, sid }),
    );
});

describe("handoff capture", () => {
  it("uses a stable non-active SID per host, chat and worktree, coalescing unchanged stops", async () => {
    await stop();
    await stop();
    expect(h.events).toHaveLength(1);
    expect(h.events[0]).toMatchObject({
      kind: "work.checkpoint",
      payload: {
        fingerprint: code.treeHash,
        base: code.head,
        staged: 1,
        unstaged: 2,
        untracked: 3,
        verification: "unknown",
        next: "unknown",
      },
    });
    expect(h.append).toHaveBeenCalledWith(
      ctx.cwd,
      expect.stringMatching(/^handoff-/),
      expect.anything(),
      undefined,
      { defer: true },
    );
    for (const other of [
      { host: "opencode" },
      { sid: "vendor-two" },
      { cwd: "/work-2" },
    ]) {
      await withStopCapture({ ...ctx, ...other }, async () => null);
    }
    expect(new Set(h.events.map((e) => e.sid)).size).toBe(4);
  });

  it("skips anonymous stops, unavailable Git, and initially clean work", async () => {
    await withStopCapture({ ...ctx, sid: "unknown" }, async () => null);
    h.snapshot.mockResolvedValueOnce({
      head: null,
      dirty: false,
      treeHash: null,
    });
    await stop();
    h.snapshot.mockResolvedValueOnce({
      ...code,
      dirty: false,
      staged: 0,
      unstaged: 0,
      untracked: 0,
    });
    await stop();
    expect(h.append).not.toHaveBeenCalled();
  });

  it("records the transition to clean after changed work", async () => {
    await stop();
    h.snapshot.mockResolvedValue({
      ...code,
      dirty: false,
      staged: 0,
      unstaged: 0,
      untracked: 0,
      head: "f".repeat(40),
    });
    await stop();
    await stop();
    expect(h.events).toHaveLength(2);
    expect(h.events.at(-1)?.payload?.staged).toBe(0);
  });

  it("does not use a workflow that another chat owns", async () => {
    h.sessions.set("workflow", "work");
    record({ vendorSid: "another" });
    await stop();
    expect(h.events.at(-1)?.sid).toMatch(/^handoff-/);
  });

  it("retains an explicitly disabled provider across nested pre-end capture", async () => {
    const created = record({});
    const provider = {
      name: "none" as const,
      enabled: false,
      status: vi.fn(),
      observe: vi.fn(),
    };
    await captureLifecycleEvent(
      ctx.cwd,
      created.sid,
      { ...created, kind: "session.ended" },
      provider,
    );
    expect(h.append.mock.calls[0]?.[3]).toBe(provider);
    expect(provider.status).not.toHaveBeenCalled();
  });

  it.each(["gate_timeout", "code_changed_during_gate", "gate_failed"])(
    "captures %s from gate evidence without gate logs or an invented resolution",
    async (cause) => {
      h.sessions.set("workflow", "work");
      record({});
      await withStopCapture(ctx, async () => {
        const gate = record({
          kind: "gate.failed",
          payload: {
            ...code,
            gate: "test",
            reason: cause,
            summary: "SECRET TRANSCRIPT",
            output: "RAW DIFF",
          },
        });
        await captureLifecycleEvent(ctx.cwd, gate.sid, gate);
        return { type: "block", reason: "SECRET TRANSCRIPT" };
      });
      const attempt = h.events.find((e) => e.kind === "attempt.failed");
      expect(attempt).toMatchObject({
        sid: "workflow",
        payload: {
          cause,
          gate: "test",
          evidence: h.events[1]?.eventId,
          resolution: "unknown",
        },
      });
      expect(JSON.stringify(h.append.mock.calls)).not.toMatch(
        /TRANSCRIPT|RAW DIFF/,
      );
      expect(h.events.filter((e) => e.kind === "work.checkpoint")).toHaveLength(
        1,
      );
      expect(h.snapshot).toHaveBeenCalledTimes(
        cause === "code_changed_during_gate" ? 1 : 0,
      );
    },
  );

  it("uses both recorded snapshots on drift and coalesces duplicate failures", async () => {
    const after = { ...code, treeHash: "b".repeat(64) };
    for (let i = 0; i < 2; i++) {
      const gate = record({
        kind: "gate.failed",
        payload: {
          ...code,
          gate: "lint",
          reason: "code_changed_during_gate",
          after,
        },
      });
      await captureLifecycleEvent(ctx.cwd, gate.sid, gate);
    }
    expect(h.snapshot).not.toHaveBeenCalled();
    expect(h.append).toHaveBeenCalledTimes(2);
    expect(
      h.events.find((e) => e.kind === "attempt.failed")?.payload?.fingerprint,
    ).toBe(code.treeHash);
    expect(
      h.events.find((e) => e.kind === "work.checkpoint")?.payload,
    ).toMatchObject({
      fingerprint: after.treeHash,
      verification: "unknown",
    });
  });

  it("does not carry a passing gate forward when the code changes", async () => {
    h.sessions.set("workflow", "work");
    record({});
    const gate = record({
      kind: "gate.passed",
      payload: { ...code, gate: "lint" },
    });
    await captureLifecycleEvent(ctx.cwd, gate.sid, gate);
    expect(h.events.at(-1)?.payload?.verification).toMatch(/passed/);
    await stop();
    expect(h.append).toHaveBeenCalledTimes(1);
    h.snapshot.mockResolvedValue({ ...code, treeHash: "b".repeat(64) });
    await captureLifecycleEvent(ctx.cwd, gate.sid, {
      ...gate,
      kind: "session.ended",
      payload: { status: "completed" },
    });
    expect(h.events.at(-1)?.payload?.verification).toBe("unknown");
  });

  it("never appends a checkpoint to an ended workflow or falls back after its state is removed", async () => {
    h.sessions.set("workflow", "work");
    record({});
    await withStopCapture(ctx, async () => {
      h.sessions.clear();
      record({ kind: "session.ended", payload: { status: "completed" } });
    });
    expect(h.append).not.toHaveBeenCalled();
  });

  it("preserves the stop verdict if capture fails", async () => {
    h.append.mockRejectedValue(new Error("disk unavailable"));
    const blocked = { type: "block", reason: "do not stop" };
    expect(await withStopCapture(ctx, async () => blocked)).toBe(blocked);
  });
});
