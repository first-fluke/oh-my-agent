import { expect, it, vi } from "vitest";
import { emitEvent } from "../../../.agents/hooks/core/state-core.ts";

const store = vi.hoisted(() => ({ events: "", locked: false }));
vi.mock("node:fs", async (original) => ({
  ...(await original<typeof import("node:fs")>()),
  existsSync: () => true,
  readFileSync: () => store.events,
  appendFileSync: (_: string, line: string) => {
    if (!store.locked) throw new Error("append outside session lock");
    store.events += line;
  },
  mkdirSync: vi.fn(),
}));
vi.mock("../../../.agents/hooks/core/session-storage.ts", () => ({
  sessionDir: () => "session",
  ensureSessionStorage: vi.fn(),
}));
vi.mock("../../../.agents/hooks/core/state-index-lock.ts", () => ({
  withSessionWriteLock: (_: string, _sid: string, run: () => unknown) => {
    store.locked = true;
    try {
      return run();
    } finally {
      store.locked = false;
    }
  },
}));
it("rechecks a racing capture and closure under the session lock before writing an intent", () => {
  const intent = vi.fn(() => expect(store.locked).toBe(true));
  const attempt = {
    kind: "attempt.failed",
    causalityKey: "same",
    handoff: {
      version: 1 as const,
      profile: "0",
      repo: "a".repeat(32),
      work: "b".repeat(32),
      branch: "c".repeat(32),
      writer: "d".repeat(32),
    },
    payload: {
      cause: "gate_timeout",
      resolution: "unknown",
      evidence: "gate-id",
    },
  };
  const first = emitEvent("root", "sid", attempt, intent);
  expect(emitEvent("root", "sid", attempt, intent)).toEqual(first);
  expect(intent).toHaveBeenCalledOnce();
  store.events += `${JSON.stringify({ ...first, kind: "session.ended", payload: { status: "completed" } })}\n`;
  expect(() =>
    emitEvent("root", "sid", { ...attempt, causalityKey: "changed" }, intent),
  ).toThrow(/ended/);
  expect(intent).toHaveBeenCalledOnce();
  expect(store.locked).toBe(false);
});
