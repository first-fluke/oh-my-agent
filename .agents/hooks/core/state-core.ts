// Canonical state storage/reducer shared by the CLI and standalone hooks.
import {
  appendFileSync,
  closeSync,
  existsSync,
  fsyncSync,
  mkdirSync,
  openSync,
  readFileSync,
  renameSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import {
  HANDOFF_KINDS,
  type HandoffScope,
  isHandoffScope,
  validateEventPayload,
} from "./event-contract.ts";
import {
  ensureProfile,
  ensureSessionStorage,
  indexPath,
  projectIdentity,
  readableIndexPath,
  sessionDir,
} from "./session-storage.ts";
import {
  withSessionWriteLock,
  withStateIndexLock,
} from "./state-index-lock.ts";

export * from "./session-storage.ts";

export const INDEX_SCHEMA_VERSION = 1;

export const SEMANTIC_EVENT_KINDS = new Set([
  ...HANDOFF_KINDS,
  "workflow.phase",
  "gate.passed",
  "gate.failed",
  "session.ended",
  "decision.missing",
]);

export type EventKind =
  | "work.checkpoint"
  | "attempt.failed"
  | "boundary"
  | "session.created"
  | "workflow.phase"
  | "gate.passed"
  | "gate.failed"
  | "blocker.raised"
  | "decision.made"
  | "decision.missing"
  | "skill.routed"
  | "session.ended";

export interface LastSessionMarker {
  vendor: string;
  vendorSid: string;
  ts: string;
}

export interface StateIndex {
  schemaVersion: 1;
  lastSession?: LastSessionMarker;
  /** Bounded per-chat history of successfully rendered work cards. */
  handoffCards?: Record<string, { generation: number; rendered: string[] }>;
  active: Record<string, string>;
}

export interface OmaEvent {
  eventId: string;
  ts: string;
  sid: string;
  kind: EventKind | string;
  writerPid: number;
  vendor?: string;
  vendorSid?: string;
  parentEventId?: string;
  causalityKey?: string;
  handoff?: HandoffScope;
  payload?: Record<string, unknown>;
}

export interface SessionMeta {
  sid: string;
  schemaVersion: 1;
  workflow?: string;
  category: string;
  status: "active" | "completed" | "failed";
  createdAt?: string;
  projectId?: string;
  projectDir?: string;
  profile?: string;
  currentPhase?: string;
  gatesPassedBy: Array<Record<string, unknown>>;
  pendingPeerReviews: Array<Record<string, unknown>>;
}

export function eventsPath(projectDir: string, sid: string): string {
  return join(sessionDir(projectDir, sid), "events.jsonl");
}

export function metaPath(projectDir: string, sid: string): string {
  return join(sessionDir(projectDir, sid), "meta.json");
}

export function defaultIndex(): StateIndex {
  return { schemaVersion: INDEX_SCHEMA_VERSION, active: {} };
}

/** The newest id of this process; events are read in the order of their ids. */
let lastEventId = "";

export function createEventId(now = Date.now()): string {
  const time = now.toString(36).padStart(10, "0");
  let random = Math.random().toString(36).slice(2, 10).padEnd(8, "0");
  // Two events of one millisecond must not swap: the second one counts up.
  if (lastEventId.startsWith(time) && random <= lastEventId.slice(10)) {
    random = (Number.parseInt(lastEventId.slice(10), 36) + 1)
      .toString(36)
      .padStart(8, "0")
      .slice(-8);
  }
  const id = `${time}${random}`;
  if (id > lastEventId) lastEventId = id;
  return id;
}

export function ensureParent(path: string): void {
  mkdirSync(dirname(path), { recursive: true });
}

function fsyncParent(path: string): void {
  try {
    const fd = openSync(dirname(path), "r");
    try {
      fsyncSync(fd);
    } finally {
      closeSync(fd);
    }
  } catch {
    // Some filesystems do not support directory fsync.
  }
}

export function atomicWriteJson(path: string, value: unknown): void {
  ensureParent(path);
  const tmp = `${path}.${process.pid}.${Date.now()}.tmp`;
  writeFileSync(tmp, `${JSON.stringify(value, null, 2)}\n`, {
    encoding: "utf-8",
    mode: 0o600,
  });
  // Open read-write ("r+"): fsyncSync on a read-only handle fails with EPERM
  // on Windows, which aborts the metadata write even though the durable
  // JSONL event was already appended. See issue #613.
  const fd = openSync(tmp, "r+");
  try {
    fsyncSync(fd);
  } finally {
    closeSync(fd);
  }
  renameSync(tmp, path);
  fsyncParent(path);
}

/**
 * Preserve a corrupt index for forensics instead of silently discarding every
 * active session. Best-effort: a concurrent reader may win the rename; the
 * loser still falls back to the default index.
 */
function quarantineCorruptIndex(path: string): void {
  const target = `${path}.corrupt-${Date.now()}`;
  try {
    renameSync(path, target);
    process.stderr.write(
      `[oma] _index.json was corrupt; quarantined to ${target}\n`,
    );
  } catch {
    process.stderr.write(
      "[oma] _index.json is corrupt and could not be quarantined; resetting\n",
    );
  }
  process.stderr.write(
    "[oma]   hint: run 'oma state repair' to re-derive active pointers from events\n",
  );
}

export function readIndex(projectDir: string): StateIndex {
  const path = readableIndexPath(projectDir);
  if (!existsSync(path)) return defaultIndex();
  let raw: string;
  try {
    raw = readFileSync(path, "utf-8");
  } catch {
    // Transient read error (not provably corrupt) — do not quarantine.
    return defaultIndex();
  }
  try {
    const parsed = JSON.parse(raw) as Partial<StateIndex> | null;
    if (
      parsed === null ||
      typeof parsed !== "object" ||
      (parsed.active !== undefined &&
        (typeof parsed.active !== "object" ||
          parsed.active === null ||
          Array.isArray(parsed.active)))
    ) {
      throw new Error("invalid index shape");
    }
    return {
      schemaVersion: INDEX_SCHEMA_VERSION,
      active: parsed.active ?? {},
      lastSession: parsed.lastSession,
      ...(parsed.handoffCards &&
      typeof parsed.handoffCards === "object" &&
      !Array.isArray(parsed.handoffCards)
        ? { handoffCards: parsed.handoffCards }
        : {}),
    };
  } catch {
    quarantineCorruptIndex(path);
    return defaultIndex();
  }
}

export function updateIndex(
  projectDir: string,
  mutate: (index: StateIndex) => void,
  maxRetries = 3,
): StateIndex {
  ensureProfile();
  return withStateIndexLock(projectDir, () => {
    const path = indexPath(projectDir);
    for (let attempt = 0; attempt < maxRetries; attempt++) {
      const before = existsSync(path) ? statSync(path).mtimeMs : null;
      const next = readIndex(projectDir);
      mutate(next);
      const after = existsSync(path) ? statSync(path).mtimeMs : null;
      if (before !== after) continue;
      atomicWriteJson(path, next);
      return next;
    }
    // Retain best-effort compatibility with older, non-locking hook writers.
    process.stderr.write(
      `[oma] _index.json CAS retries exhausted (${maxRetries}); leaving it stale.\n`,
    );
    process.stderr.write(
      "[oma]   hint: run 'oma state repair' to re-derive active pointers\n",
    );
    return readIndex(projectDir);
  });
}

export function getActiveSid(
  index: StateIndex,
  category = "main",
): string | null {
  return index.active[category] ?? index.active.main ?? null;
}

export function setActiveSession(
  projectDir: string,
  category: string,
  sid: string,
): StateIndex {
  // Validate ownership without creating an empty session for an active pointer.
  sessionDir(projectDir, sid);
  return updateIndex(projectDir, (index) => {
    index.active[category] = sid;
  });
}

/**
 * Claim an active-session slot WITHOUT stomping a live different session
 * (M12c). Unconditional setActiveSession on every matched workflow let two
 * simultaneous sessions clobber each other's pointer. The claim decision runs
 * inside the index lock; `isLive` is injected by the caller (keyword-detector
 * derives it from the session's events.jsonl) so this module stays agnostic.
 * The non-claiming session still gets its own sid + session.created event.
 *
 * Returns true when the slot was claimed (empty, stale, or already ours).
 */
export function claimActiveSession(
  projectDir: string,
  category: string,
  sid: string,
  isLive: (existingSid: string) => boolean,
): boolean {
  sessionDir(projectDir, sid);
  let claimed = false;
  updateIndex(projectDir, (index) => {
    const current = index.active[category];
    if (!current || current === sid || !isLive(current)) {
      index.active[category] = sid;
      claimed = true;
    }
  });
  return claimed;
}

export function setLastSession(
  projectDir: string,
  vendor: string,
  vendorSid: string,
): StateIndex {
  return updateIndex(projectDir, (index) => {
    index.lastSession = { vendor, vendorSid, ts: new Date().toISOString() };
  });
}

export function emitEvent(
  projectDir: string,
  sid: string,
  event: Omit<Partial<OmaEvent>, "sid"> & { kind: string },
  beforeAppend?: (event: OmaEvent) => void,
): OmaEvent {
  const enriched = withSessionWriteLock(projectDir, sid, () =>
    appendEvent(projectDir, sid, event, beforeAppend),
  );
  // Migration acquires index before session. Release the session lock before
  // updating the index so a concurrent migration can finish its path switch.
  if (enriched.kind === "session.ended") {
    updateIndex(projectDir, (index) => {
      for (const [category, activeSid] of Object.entries(index.active)) {
        if (activeSid === sid) delete index.active[category];
      }
    });
  }
  return enriched;
}

function appendEvent(
  projectDir: string,
  sid: string,
  event: Omit<Partial<OmaEvent>, "sid"> & { kind: string },
  beforeAppend?: (event: OmaEvent) => void,
): OmaEvent {
  if (event.handoff !== undefined && !isHandoffScope(event.handoff))
    throw new Error("Invalid handoff scope");
  const payloadIssues = validateEventPayload(event.kind, event.payload);
  if (payloadIssues.length) {
    throw new Error(
      `Invalid ${event.kind} event payload: ${payloadIssues.join("; ")}`,
    );
  }
  const enriched: OmaEvent = {
    eventId: event.eventId ?? createEventId(),
    ts: event.ts ?? new Date().toISOString(),
    sid,
    kind: event.kind,
    writerPid: event.writerPid ?? process.pid,
    vendor: event.vendor,
    vendorSid: event.vendorSid,
    parentEventId: event.parentEventId,
    causalityKey: event.causalityKey,
    handoff: event.handoff,
    payload: event.payload,
  };
  if (
    event.handoff &&
    event.causalityKey &&
    (event.kind === "work.checkpoint" || event.kind === "attempt.failed")
  ) {
    const scope = event.handoff;
    const events = readEvents(projectDir, sid);
    if (
      events.some(
        (candidate) =>
          candidate.sid === sid && candidate.kind === "session.ended",
      )
    )
      throw new Error("Cannot checkpoint an ended session");
    const prior = events.findLast(
      (candidate) =>
        candidate.sid === sid &&
        candidate.kind === event.kind &&
        candidate.handoff?.repo === scope.repo &&
        candidate.handoff.profile === scope.profile &&
        candidate.handoff.work === scope.work &&
        candidate.handoff.branch === scope.branch &&
        candidate.handoff.writer === scope.writer,
    );
    if (prior?.causalityKey === event.causalityKey) return prior;
  }
  beforeAppend?.(enriched);
  const path = eventsPath(projectDir, sid);
  try {
    ensureSessionStorage(projectDir, sid);
    ensureParent(path);
    appendFileSync(path, `${JSON.stringify(enriched)}\n`, {
      encoding: "utf-8",
      mode: 0o600,
    });
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e);
    process.stderr.write(`[oma] L1 events.jsonl write failed: ${msg}\n`);
    process.stderr.write(`[oma]   path=${path}\n`);
    process.stderr.write(
      "[oma]   hint: run 'oma doctor' to diagnose disk/permission/corruption\n",
    );
    throw e;
  }
  if (
    event.kind === "session.created" ||
    event.kind === "workflow.phase" ||
    event.kind === "gate.passed" ||
    event.kind === "gate.failed" ||
    event.kind === "session.ended"
  ) {
    refreshMetaUnlocked(projectDir, sid);
  }
  return enriched;
}

export function readEvents(projectDir: string, sid: string): OmaEvent[] {
  const path = eventsPath(projectDir, sid);
  if (!existsSync(path)) return [];
  const events: OmaEvent[] = [];
  for (const line of readFileSync(path, "utf-8").split("\n")) {
    if (!line.trim()) continue;
    try {
      const event = JSON.parse(line) as OmaEvent;
      if (event.sid && event.kind && event.eventId && event.ts)
        events.push(event);
    } catch {
      // Bad lines are ignored by the library; doctor/state repair can quarantine.
    }
  }
  return sortEvents(events);
}

export function sortEvents(events: OmaEvent[]): OmaEvent[] {
  return [...events].sort((a, b) => {
    const ts = a.ts.localeCompare(b.ts);
    if (ts !== 0) return ts;
    return a.eventId.localeCompare(b.eventId);
  });
}

/** Read a string field from an event payload, falling back when missing/blank. */

export function eventPayloadText(
  event: OmaEvent,
  key: string,
  fallback = "",
): string {
  const value = event.payload?.[key];
  return typeof value === "string" && value.trim() ? value : fallback;
}

export function deriveMeta(sid: string, events: OmaEvent[]): SessionMeta {
  const meta: SessionMeta = {
    sid,
    schemaVersion: INDEX_SCHEMA_VERSION,
    category: "main",
    status: "active",
    gatesPassedBy: [],
    pendingPeerReviews: [],
  };
  for (const event of sortEvents(events)) {
    if (event.kind === "session.created") {
      meta.createdAt = meta.createdAt ?? event.ts;
      meta.workflow = String(event.payload?.workflow ?? meta.workflow ?? "");
      meta.category = String(event.payload?.category ?? meta.category);
    } else if (event.kind === "workflow.phase") {
      meta.currentPhase = String(event.payload?.phase ?? "");
    } else if (event.kind === "gate.passed") {
      meta.gatesPassedBy.push({ ts: event.ts, ...(event.payload ?? {}) });
    } else if (event.kind === "session.ended") {
      const status = event.payload?.status;
      if (status === "failed" || status === "completed") meta.status = status;
    }
  }
  return meta;
}

export function refreshMeta(projectDir: string, sid: string): SessionMeta {
  return withSessionWriteLock(projectDir, sid, () =>
    refreshMetaUnlocked(projectDir, sid),
  );
}

function refreshMetaUnlocked(projectDir: string, sid: string): SessionMeta {
  ensureSessionStorage(projectDir, sid);
  const meta = {
    ...deriveMeta(sid, readEvents(projectDir, sid)),
    ...projectIdentity(projectDir),
  };
  atomicWriteJson(metaPath(projectDir, sid), meta);
  return meta;
}

/**
 * Home override the vendor process runs under, as an event payload fragment.
 * Launchers such as Orca give each account its own home, so a vendor session's
 * transcript is only reachable later if the event records where it lives.
 */
export function vendorHomePayload(
  vendor: string | undefined,
  env: NodeJS.ProcessEnv = process.env,
): { vendorHome?: string } {
  const home =
    vendor === "codex"
      ? env.CODEX_HOME
      : vendor === "claude"
        ? env.CLAUDE_CONFIG_DIR
        : undefined;
  const trimmed = home?.trim();
  return trimmed ? { vendorHome: trimmed } : {};
}

export function activateWorkflowSession(args: {
  projectDir: string;
  workflow: string;
  category?: string;
  sid: string;
  vendor?: string;
  vendorSid?: string;
}): void {
  const category = args.category ?? "main";
  setActiveSession(args.projectDir, category, args.sid);
  emitEvent(args.projectDir, args.sid, {
    kind: "session.created",
    vendor: args.vendor,
    vendorSid: args.vendorSid,
    payload: {
      workflow: args.workflow,
      category,
      ...vendorHomePayload(args.vendor),
    },
  });
}
