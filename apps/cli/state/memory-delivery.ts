import {
  type OmaEvent,
  SEMANTIC_EVENT_KINDS,
} from "../../../.agents/hooks/core/state-core.ts";
import {
  currentOmaInvocation,
  startOmaDetached,
} from "../platform/oma-invocation.js";
import type {
  MemoryDeliveryTarget,
  MemoryProvider,
  MemoryRetryDrainResult,
} from "../types/memory.js";
import { loadProviders } from "../utils/providers.js";
import { projectHandoff } from "./handoff-projection.js";
import {
  createMemoryDeliveryTarget,
  memoryDeliveryTargetMatches,
  sameMemoryDeliveryTarget,
} from "./memory-delivery-target.js";
import {
  reconcileMemoryDeliveryOutbox,
  writeMemoryDeliveryIntent,
} from "./memory-outbox.js";
import { claimMemoryRetries } from "./memory-retry-claims.js";
import {
  acknowledgeMemoryRetryLine,
  acquireMemoryRetryDrainLock,
  type MemoryRetryLine,
  memoryRetryTarget,
  parseMemoryRetryLine,
  readMemoryRetryQueue,
  recordMemoryRetryReceipt,
  retryObservePath,
} from "./memory-retry-queue.js";
import { createMemoryProvider } from "./semantic-memory.js";

/** A durable intent bound to one event, destination, and provider instance. */
export interface PreparedMemoryDelivery {
  readonly event: OmaEvent;
  readonly target: MemoryDeliveryTarget;
  readonly provider: MemoryProvider;
}

/**
 * Build a human-readable narrative for events worth recalling across vendor /
 * session boundaries. AgentMemory indexes the curated facts separately
 * from the sanitized observations.
 *
 * Returns null for events that should not become durable facts.
 */
function rememberContentForEvent(
  event: OmaEvent,
): { content: string; importance: number } | null {
  const payload = event.payload ?? {};
  const str = (key: string): string => {
    const value = payload[key];
    return typeof value === "string" && value.trim() ? value.trim() : "";
  };

  if (event.kind === "work.checkpoint" || event.kind === "attempt.failed") {
    return {
      content: `${event.kind} ${event.ts} ${JSON.stringify(payload)}`,
      importance: 6,
    };
  }
  if (event.kind === "decision.made") {
    const subject = str("subject");
    // scm.* decisions (commit splits, merges, pushes) are durably recorded in
    // git history already; remembering each one as a fact crowds real
    // cross-session decisions out of the bounded boundary recall window. They
    // still reach `observe`, so the session timeline keeps the full record.
    if (subject.startsWith("scm.")) return null;
    const decision = str("decision");
    const rationale = str("rationale");
    if (!subject && !decision) return null;
    const content = [
      subject ? `Decision [${subject}]:` : "Decision:",
      decision,
      rationale ? `Rationale: ${rationale}` : "",
    ]
      .filter(Boolean)
      .join(" ");
    return { content, importance: 8 };
  }

  if (event.kind === "blocker.raised") {
    const summary = str("summary");
    if (!summary) return null;
    const severity = str("severity");
    const remediation = str("remediation");
    const content = [
      `Blocker: ${summary}`,
      severity ? `(severity: ${severity})` : "",
      remediation ? `Remediation: ${remediation}` : "",
    ]
      .filter(Boolean)
      .join(" ");
    return { content, importance: 7 };
  }

  return null;
}

function supportsRememberKind(
  kind: string,
  provider: MemoryProvider["name"],
): boolean {
  return (
    provider !== "none" &&
    (provider !== "honcho" ||
      ["decision.made", "blocker.raised"].includes(kind))
  );
}

function canRememberEvent(event: OmaEvent, provider: MemoryProvider): boolean {
  return (
    provider.enabled !== false &&
    typeof provider.remember === "function" &&
    supportsRememberKind(event.kind, provider.name)
  );
}

async function tryMemoryDelivery(
  deliver: () => Promise<boolean>,
): Promise<boolean> {
  try {
    return await deliver();
  } catch {
    return false;
  }
}

/** Restrict the lock to synchronous local changes, including durable receipts. */
async function withMemoryQueueLock<T>(
  projectDir: string,
  update: () => T,
  timeoutMs = 30_000,
): Promise<T> {
  const release = await acquireMemoryRetryDrainLock(projectDir, timeoutMs);
  try {
    return update();
  } finally {
    release();
  }
}

/** The delivery is reserved, but no queue transaction spans a network call. */
async function deliverMemoryRetryEntry(
  projectDir: string,
  entry: MemoryRetryLine,
  provider: MemoryProvider,
): Promise<boolean> {
  const record = parseMemoryRetryLine(entry.line);
  if (!record || provider.enabled === false) return false;
  const target = memoryRetryTarget(entry);
  if (!target || !memoryDeliveryTargetMatches(projectDir, target, provider))
    return false;
  const { delivery } = record;
  const agent = provider.name === "agentmemory";
  // Old v1 rows may still contain raw fields. Never forward them on retry.
  const { eventId, ts, sid, kind, writerPid } = record.event;
  if (
    agent &&
    record.event.handoff !== undefined &&
    !projectHandoff(record.event)
  )
    return false;
  const event = agent
    ? (projectHandoff(record.event) ?? { eventId, ts, sid, kind, writerPid })
    : record.event;
  let observed =
    !delivery.observe || entry.delivered?.includes("observe") === true;
  let remembered =
    !delivery.remember || entry.delivered?.includes("remember") === true;
  if (!observed && provider.observeEvents !== false) {
    observed = await tryMemoryDelivery(() =>
      provider.observe({
        ...(agent && {
          eventId,
          timestamp: ts,
          handoff: event.handoff,
          receipt: entry.receipt,
          onReceipt: (receipt) =>
            withMemoryQueueLock(projectDir, () =>
              recordMemoryRetryReceipt(projectDir, entry, receipt),
            ),
        }),
        sessionId: event.sid,
        content: `${JSON.stringify(event)}\n`,
        source: "oma-workflow",
        projectDir: target.projectDir,
        profile: target.profile,
      }),
    );
    if (observed)
      await withMemoryQueueLock(projectDir, () =>
        acknowledgeMemoryRetryLine(projectDir, entry, "observe"),
      );
  }
  const memo = rememberContentForEvent(event);
  const remember = provider.remember;
  if (!remembered && memo && remember && canRememberEvent(event, provider)) {
    remembered = await tryMemoryDelivery(() =>
      remember.call(provider, {
        ...(agent && event.handoff && { handoff: event.handoff }),
        sessionId: event.sid,
        projectDir: target.projectDir,
        profile: target.profile,
        ...memo,
      }),
    );
    if (remembered)
      await withMemoryQueueLock(projectDir, () =>
        acknowledgeMemoryRetryLine(projectDir, entry, "remember"),
      );
  }
  return observed && remembered;
}

function resolveEventMemoryProvider(
  projectDir: string,
  provider?: MemoryProvider,
): MemoryProvider {
  if (provider) return provider;
  try {
    return createMemoryProvider({ projectDir });
  } catch (error) {
    console.warn(`[state] Memory provider unavailable: ${String(error)}`);
    const selected = loadProviders(projectDir).semantic_memory;
    // Retain intent with an unresolved destination; never guess after config repair.
    return {
      name: selected,
      enabled: selected !== "none",
      observeEvents: selected === "agentmemory",
      deliveryIdentity: { endpoint: null },
      status: async () => ({ provider: selected, reachable: false }),
      observe: async () => false,
      remember: async () => false,
    };
  }
}

/** Persist intent synchronously so the caller can append L1 before delivery. */
export function prepareMemoryDelivery(
  projectDir: string,
  event: OmaEvent,
  provider?: MemoryProvider,
): PreparedMemoryDelivery | undefined {
  if (!SEMANTIC_EVENT_KINDS.has(event.kind)) return undefined;
  try {
    provider = resolveEventMemoryProvider(projectDir, provider);
    if (provider.enabled === false) return undefined;
    if (provider.name === "agentmemory" && !projectHandoff(event))
      return undefined;
    if (
      provider.name === "honcho" &&
      (event.kind === "work.checkpoint" || event.kind === "attempt.failed")
    )
      return undefined;
    const delivery = {
      observe: provider.name !== "none" && provider.observeEvents !== false,
      remember:
        rememberContentForEvent(event) !== null &&
        canRememberEvent(event, provider),
    };
    if (!delivery.observe && !delivery.remember) return undefined;
    const target = createMemoryDeliveryTarget(projectDir, provider);
    writeMemoryDeliveryIntent(projectDir, event, delivery, target);
    return { event, target, provider };
  } catch (error) {
    // Optional delivery storage or provider failure must not cancel L1.
    console.warn(
      `[state] Memory delivery intent unavailable: ${String(error)}`,
    );
    return undefined;
  }
}

/** Reconcile before returning, then let the existing CLI drain outlive the hook. */
export async function scheduleMemoryDrain(projectDir: string): Promise<void> {
  try {
    await withMemoryQueueLock(
      projectDir,
      () => reconcileMemoryDeliveryOutbox(projectDir),
      1000,
    );
    const invocation = currentOmaInvocation();
    // An embedded caller without an OMA entrypoint must not execute a PATH fallback.
    if (invocation[0] === "oma") return;
    const child = startOmaDetached(
      ["memory", "retry", "drain"],
      projectDir,
      invocation,
    );
    child.once("error", () => {
      // The committed queue is still available to the next drain.
    });
    child.unref();
  } catch {
    // A failed reconciliation or launch leaves the intent or queue retryable.
  }
}

async function processMemoryDeliveries(args: {
  projectDir: string;
  provider: MemoryProvider;
  dryRun?: boolean;
  prepared?: PreparedMemoryDelivery;
}): Promise<MemoryRetryDrainResult> {
  const { projectDir, provider, prepared } = args;
  const shouldDeliver =
    !args.dryRun && provider.name !== "none" && provider.enabled !== false;
  function select() {
    if (shouldDeliver) reconcileMemoryDeliveryOutbox(projectDir);
    const pending = readMemoryRetryQueue(projectDir);
    const selected = prepared
      ? pending.find((entry) => {
          const record = parseMemoryRetryLine(entry.line);
          const target = memoryRetryTarget(entry);
          return (
            record?.event.eventId === prepared.event.eventId &&
            record.event.sid === prepared.event.sid &&
            target !== undefined &&
            sameMemoryDeliveryTarget(target, prepared.target)
          );
        })
      : undefined;
    const lines = prepared ? (selected ? [selected] : []) : pending;
    let invalid = 0;
    const batches = new Map<
      string,
      { entry: MemoryRetryLine; count: number }
    >();
    for (const entry of lines) {
      const { deliveryId, target } = entry;
      if (!deliveryId || !target || !parseMemoryRetryLine(entry.line)) {
        invalid += 1;
        continue;
      }
      if (
        !shouldDeliver ||
        !memoryDeliveryTargetMatches(projectDir, target, provider)
      )
        continue;
      const batch = batches.get(deliveryId);
      if (batch) batch.count++;
      else batches.set(deliveryId, { entry, count: 1 });
    }
    const claim = claimMemoryRetries(projectDir, batches.keys());
    return { total: lines.length, invalid, batches, claim };
  }
  const { total, invalid, batches, claim } = shouldDeliver
    ? await withMemoryQueueLock(projectDir, select, prepared ? 1000 : 30_000)
    : select();
  let drained = 0;
  if (claim) {
    try {
      for (const id of claim.ids) {
        const batch = batches.get(id);
        if (
          batch &&
          (await deliverMemoryRetryEntry(projectDir, batch.entry, provider))
        )
          drained += batch.count;
      }
    } finally {
      await withMemoryQueueLock(projectDir, claim.release);
    }
  }
  return {
    retryPath: retryObservePath(projectDir),
    total,
    drained,
    retained: total - drained,
    invalid,
    dryRun: args.dryRun === true,
  };
}

/** Complete a prepared delivery after its event has been appended to L1. */
export async function deliverPreparedMemory(
  projectDir: string,
  prepared: PreparedMemoryDelivery,
): Promise<void> {
  try {
    await processMemoryDeliveries({
      projectDir,
      provider: prepared.provider,
      prepared,
    });
  } catch (error) {
    console.warn(`[state] Memory delivery deferred: ${String(error)}`);
  }
}

/** Deliver an existing L1 event without appending it again or draining other events. */
export async function deliverEventMemory(
  projectDir: string,
  event: OmaEvent,
  provider?: MemoryProvider,
): Promise<OmaEvent> {
  const prepared = prepareMemoryDelivery(projectDir, event, provider);
  if (prepared) await deliverPreparedMemory(projectDir, prepared);
  return event;
}

/** Drain pending deliveries, or inspect them without recovery or writes. */
export async function drainMemoryDeliveries(args: {
  projectDir: string;
  provider?: MemoryProvider;
  dryRun?: boolean;
}): Promise<MemoryRetryDrainResult> {
  return processMemoryDeliveries({
    projectDir: args.projectDir,
    provider:
      args.provider ?? createMemoryProvider({ projectDir: args.projectDir }),
    dryRun: args.dryRun,
  });
}
