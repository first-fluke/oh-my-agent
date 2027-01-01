import { resolve } from "node:path";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { MemoryProvider } from "../types/memory.js";
import {
  drainMemoryDeliveries,
  scheduleMemoryDrain,
} from "./memory-delivery.js";
import { createMemoryDeliveryTarget } from "./memory-delivery-target.js";
import type { MemoryRetryLine } from "./memory-retry-queue.js";

const fake = vi.hoisted(() => ({
  locked: false,
  claims: "",
  pending: [] as MemoryRetryLine[],
  ack: vi.fn(),
  reconcile: vi.fn(),
  launch: vi.fn(),
}));

vi.mock("node:fs", async (original) => ({
  ...(await original<typeof import("node:fs")>()),
  readFileSync: () => {
    if (!fake.claims) throw Object.assign(new Error(), { code: "ENOENT" });
    return fake.claims;
  },
}));
vi.mock("../../../.agents/hooks/core/state-core.ts", () => ({
  atomicWriteJson: (_path: string, data: unknown) => {
    fake.claims = JSON.stringify(data);
  },
}));
vi.mock("../../../.agents/hooks/core/session-storage.ts", () => ({
  projectIdentity: (projectDir: string) => ({
    projectDir,
    projectId: "a".repeat(64),
    profile: "0",
  }),
}));
vi.mock("../utils/process-alive.js", () => ({
  isProcessAlive: (pid: number) => pid === process.pid,
}));
vi.mock("../platform/oma-invocation.js", () => ({
  startOmaDetached: fake.launch,
  currentOmaInvocation: () => ["runtime", "cli.js"],
}));
vi.mock("./memory-outbox.js", () => ({
  reconcileMemoryDeliveryOutbox: fake.reconcile,
}));
vi.mock("./semantic-memory.js", () => ({}));
vi.mock("./memory-retry-queue.js", async (original) => ({
  ...(await original<typeof import("./memory-retry-queue.js")>()),
  acquireMemoryRetryDrainLock: async () => {
    if (fake.locked) throw new Error("nested lock");
    fake.locked = true;
    return () => {
      fake.locked = false;
    };
  },
  retryObservePath: () => "queue",
  readMemoryRetryQueue: () => fake.pending,
  readMemoryRetryEntries: () => fake.pending,
  acknowledgeMemoryRetryLine: fake.ack,
}));

const projectDir = resolve("fixture");
const provider = {
  name: "agentmemory",
  deliveryIdentity: { endpoint: "http://memory.test" },
  status: vi.fn(),
  observe: vi.fn(),
  remember: vi.fn(),
} satisfies MemoryProvider;
const drain = () => drainMemoryDeliveries({ projectDir, provider });
function pending(id: string): MemoryRetryLine {
  const target = createMemoryDeliveryTarget(projectDir, provider);
  return {
    target,
    deliveryId: id,
    line: JSON.stringify({
      sid: "sid",
      eventId: id,
      ts: "2026-10-01T00:00:00.000Z",
      writerPid: 7,
      kind: "decision.made",
      payload: { subject: "storage", decision: "local", rationale: "offline" },
      memoryDelivery: { observe: true, remember: true },
      memoryTarget: target,
    }),
  };
}

describe("memory delivery claims", () => {
  const networkLocks: boolean[] = [];
  const recordLock = async () => {
    networkLocks.push(fake.locked);
    return true;
  };

  beforeEach(() => {
    vi.resetAllMocks();
    fake.claims = "";
    fake.locked = false;
    fake.pending = [pending("decision-1")];
    networkLocks.length = 0;
    vi.mocked(provider.observe).mockImplementation(recordLock);
    vi.mocked(provider.remember).mockImplementation(recordLock);
    const localWrite = () => {
      if (!fake.locked) throw new Error("unlocked queue write");
    };
    fake.ack.mockImplementation(localWrite);
    fake.reconcile.mockImplementation(localWrite);
  });

  it("unlocks before both requests and ACKs duplicate rows once", async () => {
    fake.pending.push(pending("decision-1"));
    expect(await drain()).toMatchObject({ drained: 2, retained: 0 });
    expect(networkLocks).toEqual([false, false]);
    expect(fake.ack).toHaveBeenCalledTimes(2);
    expect(fake.locked).toBe(false);
  });

  it("skips an in-flight delivery while allowing an unrelated one to finish", async () => {
    const started = Promise.withResolvers<void>();
    const finish = Promise.withResolvers<boolean>();
    vi.mocked(provider.observe).mockImplementationOnce(async () => {
      started.resolve();
      return finish.promise;
    });
    const first = drain();
    await started.promise;
    fake.pending = [pending("decision-1"), pending("decision-2")];
    try {
      expect(await drain()).toMatchObject({ drained: 1, retained: 1 });
    } finally {
      finish.resolve(true);
      await first;
    }
    expect(provider.observe).toHaveBeenCalledTimes(2);
    expect(provider.remember).toHaveBeenCalledTimes(2);
  });

  it("reclaims interrupted work and releases the claim on an ACK failure", async () => {
    fake.claims = JSON.stringify([{ pid: -1, ids: ["decision-1"] }]);
    fake.ack.mockImplementationOnce(() => {
      throw new Error("interrupted");
    });
    await expect(drain()).rejects.toThrow("interrupted");
    expect(await drain()).toMatchObject({ drained: 1 });
    expect(fake.locked).toBe(false);
  });

  it("does not take claims or reconcile a dry run or disabled provider", async () => {
    await drainMemoryDeliveries({ projectDir, provider, dryRun: true });
    await drainMemoryDeliveries({
      projectDir,
      provider: { ...provider, enabled: false },
    });
    expect(fake.claims).toBe("");
    expect(fake.reconcile).not.toHaveBeenCalled();
    expect(networkLocks).toEqual([]);
  });

  it("reconciles before launching a detached retry outside the lock", async () => {
    const unref = vi.fn();
    fake.launch.mockImplementation(() => {
      expect(fake.locked).toBe(false);
      expect(fake.reconcile).toHaveBeenCalledOnce();
      return { once: vi.fn(), unref };
    });
    await scheduleMemoryDrain(projectDir);
    expect(fake.launch).toHaveBeenCalledWith(
      ["memory", "retry", "drain"],
      projectDir,
      ["runtime", "cli.js"],
    );
    expect(unref).toHaveBeenCalledOnce();
    expect(networkLocks).toEqual([]);
  });
});
