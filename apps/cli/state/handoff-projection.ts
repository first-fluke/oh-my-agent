import { existsSync, mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import {
  HANDOFF_KINDS,
  type HandoffScope,
  isHandoffScope,
  validateEventEnvelope,
} from "../../../.agents/hooks/core/event-contract.ts";
import { redactHandoffText } from "../../../.agents/hooks/core/inject-log.ts";
import {
  isValidSid,
  ownedSessionContext,
  profileDir,
  profileSessionIds,
  profileSlot,
} from "../../../.agents/hooks/core/session-storage.ts";
import {
  type OmaEvent,
  readEvents,
} from "../../../.agents/hooks/core/state-core.ts";
import { handoffWriter } from "./handoff-scope.js";

const fields: Record<string, string[]> = {
  "decision.made": ["subject", "decision", "rationale"],
  "blocker.raised": ["summary", "severity", "remediation"],
  "work.checkpoint": [
    "fingerprint",
    "base",
    "verification",
    "next",
    "staged",
    "unstaged",
    "untracked",
  ],
  "attempt.failed": [
    "cause",
    "evidence",
    "resolution",
    "gate",
    "fingerprint",
    "base",
  ],
};

function safeText(text: string): string {
  return redactHandoffText(text).replace(/\s+/g, " ").trim().slice(0, 512);
}

/** The allowlist applies both to the local view and the remote envelope. */
export function projectHandoff(event: OmaEvent): OmaEvent | null {
  if (!HANDOFF_KINDS.has(event.kind) || validateEventEnvelope(event).length)
    return null;
  // Child receipts include run details and may contain raw command output.
  if (event.payload?.agentId && event.payload.runId) return null;
  const payload: Record<string, unknown> = {};
  for (const key of fields[event.kind] ?? []) {
    const value = event.payload?.[key];
    if (typeof value === "string") payload[key] = safeText(value);
    if (typeof value === "number" && Number.isSafeInteger(value))
      payload[key] = value;
  }
  if (event.kind === "decision.made" && event.payload?.promoted === true)
    payload.promoted = true;
  if (event.kind === "work.checkpoint" && event.payload?.closed === true)
    payload.closed = true;
  const { eventId, ts, sid, kind, writerPid, handoff } = event;
  return {
    eventId,
    ts,
    sid,
    kind,
    writerPid,
    vendor: event.vendor && safeText(event.vendor),
    handoff,
    payload,
  };
}

export function rankHandoffs(
  scope: HandoffScope,
  events: OmaEvent[],
): OmaEvent[] {
  const seen = new Set<string>();
  const exact: OmaEvent[] = [],
    related: OmaEvent[] = [],
    facts: OmaEvent[] = [];
  // Directories and deliveries have no causal order. Use the L1 timestamp
  // and event id, then the writer to break ties between independent streams.
  const ordered = [...events].sort(
    (a, b) =>
      Date.parse(b.ts) - Date.parse(a.ts) ||
      b.eventId.localeCompare(a.eventId) ||
      (b.handoff?.writer ?? "").localeCompare(a.handoff?.writer ?? ""),
  );
  for (const event of ordered) {
    const candidate = event.handoff;
    if (
      !isHandoffScope(candidate) ||
      candidate.profile !== scope.profile ||
      candidate.repo !== scope.repo
    )
      continue;
    const projected = projectHandoff(event);
    if (!projected) continue;
    const id = `${candidate.writer}:${event.eventId}`;
    if (seen.has(id)) continue;
    seen.add(id);
    if (candidate.work === scope.work && candidate.branch === scope.branch)
      exact.push(projected);
    else if (candidate.work === scope.work && scope.work !== scope.branch)
      related.push(projected);
    else if (projected.payload?.promoted === true) facts.push(projected);
  }
  return [...exact, ...related, ...facts];
}

function root(scope: HandoffScope): string {
  if (!isHandoffScope(scope) || scope.profile !== profileSlot())
    throw new Error("Invalid handoff owner");
  return join(profileDir(), "handoff", "v1", scope.repo);
}

function ownedEvents(sid: string): OmaEvent[] {
  const owner = ownedSessionContext(sid);
  if (!owner) return [];
  const writer = handoffWriter(owner.projectId, sid);
  return readEvents(owner.projectDir, sid).filter(
    (event) =>
      event.sid === sid &&
      event.handoff?.profile === owner.profile &&
      event.handoff.writer === writer &&
      validateEventEnvelope(event).length === 0,
  );
}

// Immutable session references instead of a shared read/modify/write head.
// A missing, forged or stale pointer grants no access without matching L1.
function publish(event: OmaEvent): void {
  const scope = event.handoff;
  if (!scope || !projectHandoff(event)) return;
  const directory = root(scope);
  const buckets = [scope.work];
  if (event.kind === "decision.made" && event.payload?.promoted === true)
    buckets.push("facts");
  for (const bucket of buckets) {
    const dir = join(directory, bucket);
    mkdirSync(dir, { recursive: true, mode: 0o700 });
    writeFileSync(join(dir, `${event.sid}.ref`), "", {
      flag: "a",
      mode: 0o600,
    });
  }
}

export function indexHandoff(event: OmaEvent): void {
  if (!event.handoff || !isValidSid(event.sid)) return;
  const owner = ownedSessionContext(event.sid);
  if (
    owner &&
    event.handoff.writer === handoffWriter(owner.projectId, event.sid)
  )
    publish(event);
}

/** Repair only. Never infer historical ownership from a checkout's current branch. */
export function rebuildHandoffIndex(): void {
  for (const sid of profileSessionIds()) {
    for (const event of ownedEvents(sid)) publish(event);
  }
}

export function readHandoffs(scope: HandoffScope): OmaEvent[] {
  const directory = root(scope);
  const ids = new Set<string>();
  for (const bucket of [scope.work, "facts"]) {
    const path = join(directory, bucket);
    if (existsSync(path))
      for (const file of readdirSync(path)) {
        if (file.endsWith(".ref") && isValidSid(file.slice(0, -4)))
          ids.add(file.slice(0, -4));
      }
  }
  return rankHandoffs(scope, [...ids].flatMap(ownedEvents));
}
