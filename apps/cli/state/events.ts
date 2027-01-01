import { HANDOFF_KINDS } from "../../../.agents/hooks/core/event-contract.ts";
import {
  createEventId,
  emitEvent,
  type OmaEvent,
} from "../../../.agents/hooks/core/state-core.ts";
import type { MemoryProvider } from "../types/memory.js";
import { indexHandoff } from "./handoff-projection.js";
import { resolveHandoffScope } from "./handoff-scope.js";
import { openHub } from "./hub-hooks.js";
import {
  deliverPreparedMemory,
  type PreparedMemoryDelivery,
  prepareMemoryDelivery,
  scheduleMemoryDrain,
} from "./memory-delivery.js";

export * from "../../../.agents/hooks/core/state-core.ts";
export { retryObservePath } from "./memory-retry-queue.js";

/** Append the L1 event between the delivery intent and optional remote delivery. */
export async function emitEventWithMemory(
  projectDir: string,
  sid: string,
  event: Omit<Partial<OmaEvent>, "sid"> & { kind: string },
  provider?: MemoryProvider,
  options?: { defer: boolean },
): Promise<OmaEvent> {
  const gate = event.kind === "gate.failed" || event.kind === "gate.passed";
  const end = event.kind === "session.ended";
  const curated = HANDOFF_KINDS.has(event.kind);
  let handoff = event.handoff;
  if (!handoff && (gate || end || curated)) {
    try {
      handoff = resolveHandoffScope(projectDir, sid);
    } catch {
      // A broken optional trust binding must never prevent local evidence.
    }
  }
  const normalized: OmaEvent = {
    eventId: event.eventId ?? createEventId(),
    ts: event.ts ?? new Date().toISOString(),
    sid,
    kind: event.kind,
    writerPid: event.writerPid ?? process.pid,
    vendor: event.vendor,
    vendorSid: event.vendorSid,
    parentEventId: event.parentEventId,
    causalityKey: event.causalityKey,
    handoff,
    payload: event.payload,
  };
  if (end) {
    const { captureLifecycleEvent } = await import("./handoff-capture.js");
    await captureLifecycleEvent(projectDir, sid, normalized, provider);
    normalized.ts = event.ts ?? new Date().toISOString();
    normalized.eventId = event.eventId ?? createEventId();
  }
  let prepared: PreparedMemoryDelivery | undefined;
  const prepare = () => {
    prepared = prepareMemoryDelivery(projectDir, normalized, provider);
  };
  // Coalesced captures decide whether to append while holding the session lock.
  const coalesce =
    event.kind === "work.checkpoint" || event.kind === "attempt.failed";
  const hub =
    curated && handoff ? await openHub(projectDir, handoff) : undefined;
  let queued = false;
  if (!coalesce) prepare();
  const committed = emitEvent(
    projectDir,
    sid,
    normalized,
    coalesce || hub
      ? (row) => {
          if (coalesce) prepare();
          queued = hub?.prepare(row) ?? false;
        }
      : undefined,
  );
  if (queued) hub?.schedule(true);
  if (curated) {
    try {
      indexHandoff(committed);
    } catch {
      // A later rebuild uses committed events as its sole source.
    }
  }
  if (gate) {
    const { captureLifecycleEvent } = await import("./handoff-capture.js");
    await captureLifecycleEvent(projectDir, sid, committed, provider);
  }
  if (prepared) {
    if (
      (options?.defer ?? !provider) &&
      prepared.provider.name === "agentmemory" &&
      prepared.provider.deliveryIdentity?.identity === undefined
    )
      await scheduleMemoryDrain(projectDir);
    else await deliverPreparedMemory(projectDir, prepared);
  }
  return committed;
}
