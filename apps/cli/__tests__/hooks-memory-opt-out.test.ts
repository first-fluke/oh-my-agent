import {
  closeSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  openSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { validateEventEnvelope } from "../../../.agents/hooks/core/event-contract.ts";
import {
  type HookMemoryAdapter,
  withMemoryAdapter,
} from "../../../.agents/hooks/core/memory-adapter.ts";
import {
  type OmaEvent,
  readEvents,
} from "../../../.agents/hooks/core/state-core.ts";
import { emitEvent } from "../../../.agents/hooks/core/state-emit.ts";
import { drainMemoryRetryQueue } from "../commands/memory/retry-drain.js";
import { retryObservePath } from "../state/events.js";
import { withSelectedHookMemory } from "../state/hook-memory.js";
import { createMemoryDeliveryTarget } from "../state/memory-delivery-target.js";
import { readMemoryRetryQueue } from "../state/memory-retry-queue.js";
import * as semanticMemory from "../state/semantic-memory.js";
import type { MemoryProvider } from "../types/memory.js";

vi.mock("node:os", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:os")>();
  return { ...actual, homedir: vi.fn(actual.homedir) };
});

describe("hook observation delivery", () => {
  let projectDir: string;
  const sid = "oma-hook-memory";
  const decision = {
    kind: "decision.made",
    payload: {
      subject: "database",
      decision: "Postgres",
      rationale: "Use relational constraints",
    },
  };

  beforeEach(() => {
    projectDir = mkdtempSync(join(tmpdir(), "oma-hook-memory-opt-out-"));
    mkdirSync(join(projectDir, ".agents"), { recursive: true });
    writeFileSync(
      join(projectDir, ".agents", "oma-config.yaml"),
      "providers:\n  semantic_memory: agentmemory\n",
    );
    vi.mocked(homedir).mockReturnValue(projectDir);
    vi.stubEnv("OMA_NO_AGENTMEMORY", undefined);
    vi.stubEnv("AGENTMEMORY_URL", undefined);
  });

  afterEach(() => {
    vi.unstubAllEnvs();
    vi.restoreAllMocks();
    rmSync(projectDir, { recursive: true, force: true });
  });

  /** Stored events of the session and the envelope errors of each one. */
  function storedEvents(): {
    events: unknown[];
    envelopeErrors: unknown[];
  } {
    const events = readEvents(projectDir, sid);
    return {
      events,
      envelopeErrors: events.map((stored) => validateEventEnvelope(stored)),
    };
  }

  /** What storedEvents() returns when `event` is the only, valid event. */
  function onlyValidEvent(event: OmaEvent): {
    events: unknown[];
    envelopeErrors: unknown[];
  } {
    return {
      events: [JSON.parse(JSON.stringify(event))],
      envelopeErrors: [[]],
    };
  }

  it("keeps valid L1 evidence without retries when AgentMemory is explicitly disabled", async () => {
    vi.stubEnv("OMA_NO_AGENTMEMORY", "1");
    const event = await emitEvent(projectDir, sid, decision);
    expect(storedEvents()).toEqual(onlyValidEvent(event));
    expect(existsSync(join(projectDir, ".agents/state/retry"))).toBe(false);
  });

  it.each([true, false])(
    "hands a semantic event to the injected adapter once when observe returns %s",
    async (observed) => {
      const observe = vi.fn(async () => observed);
      const adapter: HookMemoryAdapter = {
        recall: async () => [],
        observe,
      };
      const event = await withMemoryAdapter(adapter, () =>
        emitEvent(projectDir, sid, decision),
      );
      expect(storedEvents()).toEqual(onlyValidEvent(event));
      expect(observe).toHaveBeenCalledExactlyOnceWith({
        sessionId: sid,
        content: `${JSON.stringify(event)}\n`,
        source: "oma-workflow",
        projectDir,
      });
      // The adapter owns retries; the hook writes no queue of its own.
      expect(existsSync(join(projectDir, ".agents/state/retry"))).toBe(false);
    },
  );

  it.each([undefined, "http://127.0.0.1:1"])(
    "keeps a missing or unreachable endpoint retryable: %s",
    async (url) => {
      vi.stubEnv("AGENTMEMORY_URL", url);
      const event = await withSelectedHookMemory(projectDir, () =>
        emitEvent(projectDir, sid, decision),
      );
      expect(storedEvents()).toEqual(onlyValidEvent(event));
      expect(readMemoryRetryQueue(projectDir)).toHaveLength(1);
      expect(
        JSON.parse(readMemoryRetryQueue(projectDir)[0]?.line ?? "{}"),
      ).toMatchObject({
        eventId: event.eventId,
        memoryTarget: { provider: "agentmemory" },
        memoryDelivery: { observe: true, remember: true },
      });
    },
  );

  it("drains later observations after an interrupted retry tail and keeps open append writers", async () => {
    const retryPath = retryObservePath(projectDir);
    mkdirSync(dirname(retryPath), { recursive: true });
    const truncated = '{"eventId":"interrupted"';
    writeFileSync(retryPath, truncated);
    const fd = openSync(retryPath, "a");
    const remember = vi.fn(async () => true);
    const provider: MemoryProvider = {
      name: "agentmemory",
      deliveryIdentity: { identity: "hook-test" },
      status: async () => ({ provider: "agentmemory", reachable: true }),
      observe: async () => false,
      remember,
    };
    vi.spyOn(semanticMemory, "createMemoryProvider").mockReturnValue(provider);
    const target = createMemoryDeliveryTarget(projectDir, provider);
    let event: OmaEvent;
    try {
      event = await withSelectedHookMemory(projectDir, () =>
        emitEvent(projectDir, sid, decision),
      );
      writeFileSync(
        fd,
        `${JSON.stringify({
          ...event,
          eventId: "open-writer",
          memoryDelivery: { observe: true, remember: false },
          memoryTarget: target,
        })}\n`,
      );
    } finally {
      closeSync(fd);
    }
    expect(storedEvents()).toEqual(onlyValidEvent(event));
    const observed: string[] = [];
    remember.mockClear();
    provider.observe = async (payload) => {
      observed.push(JSON.parse(payload.content).eventId);
      return true;
    };
    expect(
      await drainMemoryRetryQueue({
        projectDir,
        provider,
      }),
    ).toMatchObject({ total: 3, drained: 2, retained: 1, invalid: 1 });
    expect(observed).toEqual([event.eventId, "open-writer"]);
    expect(remember).not.toHaveBeenCalled();
    expect(readMemoryRetryQueue(projectDir).map(({ line }) => line)).toEqual([
      truncated,
    ]);
    expect(readFileSync(retryPath, "utf-8")).toContain(event.eventId);
  });
});
