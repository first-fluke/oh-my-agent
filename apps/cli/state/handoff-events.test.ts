import { beforeEach, expect, it, vi } from "vitest";
import { emitEvent } from "../../../.agents/hooks/core/state-emit.ts";
import { emitEventWithMemory } from "./events.js";
import { withSelectedHookMemory } from "./hook-memory.js";

const f = vi.hoisted(() => ({
  order: [] as string[],
  scope: {
    version: 1,
    profile: "0",
    repo: "a".repeat(32),
    work: "b".repeat(32),
    branch: "c".repeat(32),
    writer: "d".repeat(32),
  },
  provider: { name: "agentmemory" },
  fail: false,
}));
vi.mock("./semantic-memory.js", () => ({
  createMemoryProvider: () => f.provider,
}));
vi.mock("./handoff-projection.js", () => ({
  indexHandoff: () => f.order.push("index"),
}));
vi.mock("./handoff-scope.js", () => ({ resolveHandoffScope: () => f.scope }));
vi.mock("./handoff-capture.js", () => ({
  captureLifecycleEvent: () => f.order.push("capture"),
}));
vi.mock("./memory-delivery.js", () => ({
  prepareMemoryDelivery: () => {
    f.order.push("intent");
    return { provider: f.provider };
  },
  scheduleMemoryDrain: () => f.order.push("schedule"),
  deliverPreparedMemory: () => f.order.push("deliver"),
}));
vi.mock("../../../.agents/hooks/core/state-core.ts", () => ({
  SEMANTIC_EVENT_KINDS: new Set([
    "decision.made",
    "session.ended",
    "gate.failed",
  ]),
  createEventId: () => "event-1",
  emitEvent: (_dir: string, _sid: string, event: unknown) => {
    f.order.push("append");
    if (f.fail) throw new Error("L1 unavailable");
    return event;
  },
}));
const decision = {
  kind: "decision.made",
  payload: { subject: "db", decision: "sql", rationale: "constraints" },
};
const hook = () =>
  withSelectedHookMemory(
    "root",
    () => emitEvent("root", "sid", decision),
    async () => "agentmemory",
  );
beforeEach(() => {
  f.fail = false;
  f.order = [];
});
it("persists a single intent before the injected hook commits and defers AgentMemory", async () => {
  expect((await hook()).handoff).toEqual(f.scope);
  expect(f.order).toEqual(["intent", "append", "index", "schedule"]);
});
it("does not publish a failed append", async () => {
  f.fail = true;
  await expect(hook()).rejects.toThrow("L1 unavailable");
  expect(f.order).toEqual(["intent", "append"]);
});
it("keeps local evidence when selecting the provider fails", async () => {
  await withSelectedHookMemory(
    "root",
    () => emitEvent("root", "sid", decision),
    async () => {
      throw new Error("invalid config");
    },
  );
  expect(f.order).toEqual(["append"]);
});
it("captures before ending and after committing the gate", async () => {
  for (const kind of ["gate.failed", "session.ended"]) {
    f.order = [];
    await emitEventWithMemory("root", "sid", { kind });
    expect(f.order.indexOf("capture") < f.order.indexOf("append")).toBe(
      kind === "session.ended",
    );
    expect(f.order).toContain("capture");
  }
});
