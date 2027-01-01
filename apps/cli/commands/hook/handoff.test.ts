import { describe, expect, it, vi } from "vitest";
import { normalizeInput } from "../../../../packages/hook-core/adapters.js";
import { runConfiguredHookChain } from "./dispatch.js";

const capture = vi.hoisted(() =>
  vi.fn(async (_: unknown, run: () => Promise<unknown>) => run()),
);
vi.mock("../../state/handoff-capture.js", () => ({ withStopCapture: capture }));
vi.mock("../../state/hook-memory.js", () => ({
  withSelectedHookMemory: (_: string, run: () => unknown) => run(),
}));

describe("host stop capture", () => {
  it("wraps a blocking chain even though later handlers are skipped", async () => {
    const blocked = { type: "block" as const, reason: "failed" };
    const later = vi.fn();
    const result = await runConfiguredHookChain(
      [
        { id: "gate", timeoutMs: 1000, run: async () => blocked },
        { id: "later", timeoutMs: 1000, run: later },
      ],
      { kind: "stop", cwd: "/root", responseText: "RAW TRANSCRIPT" },
      { vendor: "claude", host: "opencode", cwd: "/root", sid: "me" },
    );
    expect(result).toBe(blocked);
    expect(later).not.toHaveBeenCalled();
    expect(capture).toHaveBeenCalledTimes(1);
    expect(capture.mock.calls[0]?.[0]).toMatchObject({
      host: "opencode",
      sid: "me",
    });
    expect(capture.mock.calls[0]?.[0]).not.toHaveProperty("responseText");
  });

  it.each(["SubagentStop", "SessionEnd", "PreCompact"])(
    "does not promote %s to a parent Stop",
    (event) => {
      expect(normalizeInput("claude", event, "{}")).toBeNull();
    },
  );

  it.each([
    { agent_id: "worker" },
    { parentSessionId: "parent" },
    { subagentType: "qa" },
  ])(
    "does not let a child Stop run the parent's gates or checkpoint",
    (payload) => {
      expect(
        normalizeInput("codex", "Stop", JSON.stringify(payload)),
      ).toBeNull();
    },
  );
});
