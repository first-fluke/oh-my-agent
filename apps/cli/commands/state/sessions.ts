import { existsSync, readdirSync, readFileSync } from "node:fs";
import { isAbsolute, join } from "node:path";
import {
  profileSlot,
  projectIdentity,
} from "../../../../.agents/hooks/core/session-storage.js";
import {
  deriveMeta,
  isValidSid,
  listSessionIds,
  type OmaEvent,
  readIndex,
  type SessionMeta,
  sessionArchiveRoots,
  sessionDir,
  sessionsDir,
  sortEvents,
} from "../../state/events.js";
import { resolveProjectRoot } from "../../utils/fs-utils.js";

/** The events of a live or archived session directory; damaged lines are skipped. */
function readEventLog(dir: string): OmaEvent[] {
  const path = join(dir, "events.jsonl");
  if (!existsSync(path)) return [];
  return sortEvents(
    readFileSync(path, "utf-8")
      .split("\n")
      .map(parseEventLine)
      .filter((event) => event !== null),
  );
}

/** One line of events.jsonl, or null when it is damaged. */
export function parseEventLine(line: string): OmaEvent | null {
  try {
    const event = JSON.parse(line) as OmaEvent;
    return event.sid && event.kind && event.eventId && event.ts ? event : null;
  } catch {
    return null;
  }
}

function readMeta(dir: string, sid: string): SessionMeta {
  try {
    return JSON.parse(readFileSync(join(dir, "meta.json"), "utf-8"));
  } catch {
    return deriveMeta(sid, readEventLog(dir));
  }
}

const newestFirst = (a: SessionMeta, b: SessionMeta) =>
  (b.createdAt ?? "").localeCompare(a.createdAt ?? "");

export function collectState(projectDir = resolveProjectRoot()) {
  const sessions = listSessionIds(projectDir)
    .map((sid) => readMeta(sessionDir(projectDir, sid), sid))
    .sort(newestFirst);
  return { index: readIndex(projectDir), sessions };
}

/** The profile's sessions across projects; unreadable ownership is skipped. */
function listProfileSessions() {
  const root = sessionsDir();
  const sids = existsSync(root) ? readdirSync(root).filter(isValidSid) : [];
  return sids.flatMap((sid) => {
    const dir = join(root, sid);
    try {
      const saved = JSON.parse(
        readFileSync(join(dir, "context.json"), "utf-8"),
      );
      const context = projectIdentity(saved.projectDir);
      return saved.schemaVersion === 1 &&
        isAbsolute(saved.projectDir) &&
        saved.projectId === context.projectId &&
        saved.profile === context.profile
        ? [{ sid, dir, context }]
        : [];
    } catch {
      return [];
    }
  });
}

/** Read every valid session in the selected profile without creating storage. */
export function collectGlobalState(
  filters: { project?: string; search?: string } = {},
) {
  const project =
    filters.project && projectIdentity(filters.project).projectDir;
  const search = filters.search?.trim().toLowerCase() ?? "";
  const sessions = listProfileSessions()
    .map(({ sid, dir, context }) => ({
      sid,
      context,
      meta: deriveMeta(sid, readEventLog(dir)),
    }))
    .filter(
      ({ sid, context, meta }) =>
        (!project ||
          context.projectId === filters.project ||
          context.projectDir === project) &&
        [
          sid,
          context.projectId,
          context.projectDir,
          meta.workflow,
          meta.status,
          meta.currentPhase,
        ].some((value) => value?.toLowerCase().includes(search)),
    )
    .sort((a, b) => newestFirst(a.meta, b.meta));
  return { profile: profileSlot(), sessions };
}

export function collectArchivedState(projectDir = resolveProjectRoot()) {
  const directories = (dir: string) =>
    existsSync(dir)
      ? readdirSync(dir, { withFileTypes: true })
          .filter((entry) => entry.isDirectory())
          .map((entry) => entry.name)
      : [];
  const sessions = sessionArchiveRoots(projectDir).flatMap((root) =>
    directories(root).flatMap((bucket) =>
      directories(join(root, bucket)).map((sid) => {
        const archivePath = join(root, bucket, sid);
        return { bucket, sid, archivePath, meta: readMeta(archivePath, sid) };
      }),
    ),
  );
  return { sessions: sessions.sort((a, b) => newestFirst(a.meta, b.meta)) };
}

export function viewSession(sid: string, projectDir = resolveProjectRoot()) {
  const live = sessionDir(projectDir, sid);
  const archivePath = existsSync(live)
    ? undefined
    : collectArchivedState(projectDir).sessions.find(
        (session) => session.sid === sid,
      )?.archivePath;
  const events = readEventLog(archivePath ?? live);
  return {
    meta: deriveMeta(sid, events),
    events,
    archived: archivePath !== undefined,
    archivePath,
  };
}

export function parseOlderThan(value: string): number {
  const [, amount, unit] = /^(\d+)([dhm]?)$/i.exec(value.trim()) ?? [];
  if (!amount)
    throw new Error("older-than must be a duration like 90d, 24h, or 30m");
  const minutes = { m: 1, h: 60 }[unit?.toLowerCase() ?? ""] ?? 24 * 60;
  return Number(amount) * minutes * 60_000;
}
