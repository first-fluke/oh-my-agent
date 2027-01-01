import { createHash } from "node:crypto";
import {
  type CodeFingerprint,
  captureCodeFingerprint,
} from "../../../.agents/hooks/core/code-fingerprint.js";
import { isEventRecord } from "../../../.agents/hooks/core/event-contract.js";
import { openSessions } from "../../../.agents/hooks/core/keyword-detector.js";
import { currentMemoryAdapter } from "../../../.agents/hooks/core/memory-adapter.js";
import type { HandlerCtx } from "../../../.agents/hooks/core/types.js";
import type { MemoryProvider } from "../types/memory.js";
import {
  emitEventWithMemory,
  type OmaEvent,
  projectIdentity,
  readEvents,
} from "./events.js";
import { type HandoffScope, resolveHandoffScope } from "./handoff-scope.js";

const digest = (...parts: unknown[]) =>
  createHash("sha256").update(JSON.stringify(parts)).digest("hex");

function isGate(event: OmaEvent) {
  return event.kind === "gate.passed" || event.kind === "gate.failed";
}

function isCount(value: unknown): value is number {
  return typeof value === "number" && Number.isSafeInteger(value) && value >= 0;
}

// Only machine observations are evidence. A block reason, output tail or
// transcript may contain arbitrary content and must never reach a checkpoint.
function recordedCode(payload: unknown): CodeFingerprint | undefined {
  if (!isEventRecord(payload)) return;
  const { head, treeHash, dirty, staged, unstaged, untracked } = payload;
  if (
    typeof head !== "string" ||
    !/^(?:[a-f0-9]{40}|[a-f0-9]{64})$/.test(head) ||
    typeof treeHash !== "string" ||
    !/^[a-f0-9]{64}$/.test(treeHash) ||
    typeof dirty !== "boolean" ||
    !isCount(staged) ||
    !isCount(unstaged) ||
    !isCount(untracked)
  )
    return;
  return { head, treeHash, dirty, staged, unstaged, untracked };
}

function gateEvidence(event?: OmaEvent) {
  const code = recordedCode(event?.payload);
  const gate = event?.payload?.gate;
  if (
    !event ||
    !code ||
    (gate !== "test" && gate !== "lint" && gate !== "typecheck")
  )
    return;
  if (event.kind === "gate.passed") return { gate, code, cause: "passed" };
  const cause = event.payload?.reason;
  if (
    cause === "code_changed_during_gate" ||
    cause === "gate_timeout" ||
    cause === "gate_failed"
  )
    return { gate, code, cause };
}

interface Stream {
  sid: string;
  vendor?: string;
  vendorSid?: string;
}

async function capture(
  projectDir: string,
  stream: Stream,
  events: OmaEvent[],
  handoff: HandoffScope,
  gateEvent?: OmaEvent,
  provider?: MemoryProvider,
) {
  if (events.some((e) => e.kind === "session.ended")) return;
  const { sid, vendor, vendorSid } = stream;
  const sameWork = events.filter(
    (e) =>
      e.handoff?.repo === handoff.repo &&
      e.handoff.work === handoff.work &&
      e.handoff.branch === handoff.branch &&
      e.handoff.writer === handoff.writer &&
      e.handoff.profile === handoff.profile,
  );
  const previous = (kind: string) => sameWork.findLast((e) => e.kind === kind);
  const write = async (
    kind: string,
    payload: Record<string, unknown>,
    identity: unknown = payload,
  ) => {
    const causalityKey = digest(
      handoff.repo,
      handoff.work,
      handoff.branch,
      kind,
      identity,
    );
    if (previous(kind)?.causalityKey === causalityKey) return;
    const event = { kind, vendor, vendorSid, handoff, causalityKey, payload };
    const adapter = currentMemoryAdapter();
    if (!provider && adapter?.emit) await adapter.emit(sid, event);
    else
      await emitEventWithMemory(projectDir, sid, event, provider, {
        defer: true,
      });
  };

  const gate = gateEvidence(gateEvent ?? sameWork.findLast(isGate));
  if (gateEvent && gate && gate.cause !== "passed") {
    const failure = {
      cause: gate.cause,
      gate: gate.gate,
      base: gate.code.head,
      fingerprint: gate.code.treeHash,
      resolution: "unknown",
    };
    await write(
      "attempt.failed",
      { ...failure, evidence: gateEvent.eventId },
      failure,
    );
  }
  // A drift verdict fingerprints the *old* tree. Snapshot the current one
  // without attributing a verdict to code that the gate never checked.
  const snapshot =
    gateEvent && gate?.cause === "code_changed_during_gate"
      ? recordedCode(gateEvent.payload?.after)
      : gateEvent && gate?.code;
  const code = snapshot ?? (await captureCodeFingerprint(projectDir));
  if (
    !code.head ||
    !code.treeHash ||
    (!code.dirty && !previous("work.checkpoint") && !gate)
  )
    return;
  const verified =
    gate &&
    gate.cause !== "code_changed_during_gate" &&
    gate.code.head === code.head &&
    gate.code.treeHash === code.treeHash;
  await write("work.checkpoint", {
    base: code.head,
    fingerprint: code.treeHash,
    staged: code.staged,
    unstaged: code.unstaged,
    untracked: code.untracked,
    verification: verified ? `${gate.gate}: ${gate.cause}` : "unknown",
    next: "unknown",
  });
}

/** Called after a committed gate or just before a terminal event. */
export async function captureLifecycleEvent(
  projectDir: string,
  sid: string,
  event: OmaEvent,
  provider?: MemoryProvider,
): Promise<void> {
  if (!isGate(event) && event.kind !== "session.ended") return;
  try {
    const events = readEvents(projectDir, sid);
    const owner = events.find((e) => e.kind === "session.created");
    await capture(
      projectDir,
      {
        sid,
        vendor: owner?.vendor ?? event.vendor,
        vendorSid: owner?.vendorSid ?? event.vendorSid,
      },
      events,
      event.handoff ?? resolveHandoffScope(projectDir, sid),
      isGate(event) ? event : undefined,
      provider,
    );
  } catch {
    // A failed checkpoint never changes a gate's verdict or prevents closure.
  }
}

/** Resolve ownership before persistent-mode can remove the workflow's files. */
export async function withStopCapture<T>(
  ctx: HandlerCtx,
  run: () => Promise<T>,
): Promise<T> {
  const { cwd, sid: vendorSid } = ctx;
  if (!vendorSid || vendorSid === "unknown") return run();
  const vendor = ctx.host ?? ctx.vendor;
  const streams = new Map<string, string | undefined>();
  try {
    for (const sid of openSessions(cwd, vendorSid).keys()) {
      const events = readEvents(cwd, sid);
      const owner = events.find((e) => e.kind === "session.created");
      if (owner?.vendor !== vendor || owner.vendorSid !== vendorSid) continue;
      streams.set(sid, events.findLast(isGate)?.eventId);
    }
    if (!streams.size) {
      // No active index lookup or claim. Another chat can own active.main.
      const id = digest(projectIdentity(cwd).projectId, vendor, vendorSid);
      streams.set(`handoff-${id}`, undefined);
    }
  } catch {
    return run();
  }
  try {
    return await run();
  } finally {
    for (const [sid, priorGate] of streams) {
      try {
        const events = readEvents(cwd, sid);
        if (events.findLast(isGate)?.eventId !== priorGate) continue;
        await capture(
          cwd,
          { sid, vendor, vendorSid },
          events,
          resolveHandoffScope(cwd, sid),
        );
      } catch {
        // A checkpoint is optional, even when the handler returned a block.
      }
    }
  }
}
