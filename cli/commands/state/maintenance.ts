import {
  appendFileSync,
  cpSync,
  existsSync,
  mkdirSync,
  readFileSync,
  renameSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import {
  deriveMeta,
  listSessionIds,
  readEvents,
  readIndex,
  refreshMeta,
  type SessionMeta,
  sessionArchiveRoot,
  sessionDir,
  updateIndex,
} from "../../state/events.js";
import { resolveProjectRoot } from "../../utils/fs-utils.js";
import { collectState, parseEventLine, parseOlderThan } from "./sessions.js";

function sessionTimestampMs(projectDir: string, meta: SessionMeta): number {
  return (
    Date.parse(meta.createdAt ?? "") ||
    statSync(sessionDir(projectDir, meta.sid)).mtimeMs
  );
}

export function repairStateSessions({
  projectDir = resolveProjectRoot(),
  dryRun = false,
} = {}) {
  const repairedMeta: string[] = [];
  const quarantinedEvents: Array<{
    sid: string;
    invalidLines: number;
    badPath: string;
  }> = [];
  const sids = listSessionIds(projectDir);
  for (const sid of sids) {
    const dir = sessionDir(projectDir, sid);
    const log = join(dir, "events.jsonl");
    const lines = existsSync(log)
      ? readFileSync(log, "utf-8")
          .split("\n")
          .filter((line) => line.trim())
      : [];
    const invalid = lines.filter((line) => !parseEventLine(line));
    if (invalid.length > 0) {
      const badPath = join(dir, "events.bad.jsonl");
      quarantinedEvents.push({ sid, invalidLines: invalid.length, badPath });
      if (!dryRun) {
        const valid = lines.filter((line) => parseEventLine(line));
        writeFileSync(log, valid.map((line) => `${line}\n`).join(""));
        appendFileSync(badPath, `${invalid.join("\n")}\n`);
      }
    }
    try {
      JSON.parse(readFileSync(join(dir, "meta.json"), "utf-8"));
    } catch {
      repairedMeta.push(sid);
      if (!dryRun) refreshMeta(projectDir, sid);
    }
  }

  const removedActive = Object.entries(readIndex(projectDir).active)
    .filter(([, sid]) => !sids.includes(sid))
    .map(([category, sid]) => ({ category, sid }));
  const [newest] = sids
    .map((sid) => deriveMeta(sid, readEvents(projectDir, sid)))
    .sort(
      (a, b) =>
        Number(b.status === "active") - Number(a.status === "active") ||
        sessionTimestampMs(projectDir, b) - sessionTimestampMs(projectDir, a),
    );
  const reassignedActive = removedActive.flatMap(({ category, sid }) =>
    category === "main" && newest
      ? [{ category, from: sid, to: newest.sid }]
      : [],
  );
  if (!dryRun && removedActive.length > 0)
    updateIndex(projectDir, (index) => {
      for (const { category, sid } of removedActive) {
        // A hook may have replaced this pointer since repair inspected it.
        if (index.active[category] !== sid) continue;
        if (category === "main" && newest) index.active.main = newest.sid;
        else delete index.active[category];
      }
    });
  return {
    dryRun,
    repairedMeta,
    quarantinedEvents,
    removedActive,
    reassignedActive,
    unchanged:
      repairedMeta.length + quarantinedEvents.length + removedActive.length ===
      0,
  };
}

interface SweepOptions {
  projectDir?: string;
  olderThan: string;
  dryRun?: boolean;
  now?: Date;
}

/** Sort sessions into those past the cutoff and the reasons to keep the rest. */
function sweep(options: SweepOptions, keepOpen: boolean) {
  const projectDir = options.projectDir ?? resolveProjectRoot();
  const cutoff =
    (options.now ?? new Date()).getTime() - parseOlderThan(options.olderThan);
  const { index, sessions } = collectState(projectDir);
  const active = new Set(Object.values(index.active));
  const groups = Object.groupBy(sessions, (session) => {
    if (active.has(session.sid)) return "active";
    if (keepOpen && session.status === "active") return "open";
    return sessionTimestampMs(projectDir, session) > cutoff
      ? "recent"
      : "expired";
  });
  const sids = (group: keyof typeof groups) =>
    (groups[group] ?? []).map((session) => session.sid);
  return {
    projectDir,
    expired: groups.expired ?? [],
    report: {
      cutoff: new Date(cutoff).toISOString(),
      dryRun: options.dryRun === true,
      skippedActive: sids("active"),
      skippedRecent: sids("recent"),
      ...(keepOpen && { skippedOpen: sids("open") }),
    },
  };
}

export function purgeStateSessions(options: SweepOptions) {
  const { projectDir, expired, report } = sweep(options, false);
  const purged = expired.map((session) => session.sid);
  if (!report.dryRun)
    for (const sid of purged)
      rmSync(sessionDir(projectDir, sid), { recursive: true, force: true });
  return { ...report, purged };
}

export function archiveStateSessions(options: SweepOptions) {
  const { projectDir, expired, report } = sweep(options, true);
  const archived = expired.map(({ sid, createdAt }) => {
    const created = new Date(createdAt ?? Date.now());
    const bucket = Number.isNaN(created.getTime())
      ? "unknown"
      : created.toISOString().slice(0, 7);
    return { sid, to: join(sessionArchiveRoot(projectDir), bucket, sid) };
  });
  if (!report.dryRun)
    for (const { sid, to } of archived) {
      if (existsSync(to)) throw new Error(`Archive already exists: ${to}`);
      mkdirSync(dirname(to), { recursive: true });
      const from = sessionDir(projectDir, sid);
      try {
        renameSync(from, to);
      } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "EXDEV") throw error;
        // Legacy project sessions may live on a different volume from home.
        cpSync(from, to, { recursive: true, errorOnExist: true, force: false });
        rmSync(from, { recursive: true });
      }
    }
  return { ...report, archived };
}
