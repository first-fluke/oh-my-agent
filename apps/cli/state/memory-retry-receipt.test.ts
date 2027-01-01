import { describe, expect, it, vi } from "vitest";
import {
  acknowledgeMemoryRetryLine,
  readMemoryRetryQueue,
  recordMemoryRetryReceipt,
} from "./memory-retry-queue.js";

const io = vi.hoisted(() => ({ ack: "", line: "" }));
vi.mock("node:fs", () => ({
  existsSync: () => true,
  openSync: () => 1,
  readFileSync: (path: string) =>
    path.endsWith(".ack.jsonl") ? io.ack : io.line,
  writeFileSync: (_fd: number, value: string) => {
    io.ack += value;
  },
  fsyncSync: vi.fn(),
  closeSync: vi.fn(),
}));
vi.mock("../../../.agents/hooks/core/state-core.ts", () => ({
  ensureParent: vi.fn(),
}));
vi.mock("./project-runtime.js", () => ({ runtimeStateDir: () => "/retry" }));

describe("delayed observe receipts", () => {
  it("survives a retry without acknowledging incomplete work or leaking to a sibling event", () => {
    const root = "/project";
    io.line = ["event-1001", "event-1002"]
      .map((eventId) =>
        JSON.stringify({
          sid: "sid",
          eventId,
          kind: "decision.made",
          ts: "2025-01-01T00:00:00.000Z",
          memoryTarget: {
            version: 1,
            profile: "0",
            projectId: "a".repeat(64),
            projectDir: root,
            provider: "agentmemory",
            destination: { identity: "test" },
          },
          memoryDelivery: { observe: true, remember: true },
        }),
      )
      .join("\n");
    const [first] = readMemoryRetryQueue(root);
    if (!first) throw new Error("missing retry");
    const receipt = { bootId: "boot0001", durableAt: 2000000000000 };
    recordMemoryRetryReceipt(root, first, receipt);
    acknowledgeMemoryRetryLine(root, first, "remember");
    io.ack += "interrupted";
    const pending = readMemoryRetryQueue(root);
    expect(pending).toHaveLength(2);
    expect(pending[0]).toMatchObject({ receipt, delivered: ["remember"] });
    expect(pending[1]?.receipt).toBeUndefined();
    acknowledgeMemoryRetryLine(root, first, "observe");
    expect(readMemoryRetryQueue(root)).toEqual([pending[1]]);
  });
});
