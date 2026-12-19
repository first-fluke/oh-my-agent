import { readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import {
  type DaemonFailure,
  readLastDaemonFailure,
} from "../../io/serena-daemon/failure.js";
import { serenaRegistryDirectories } from "../../io/serena-daemon/registry.js";
import {
  DAEMON_IDLE_GRACE_MS,
  type DaemonRecord,
  pruneRegistry,
  readRegistry,
} from "../../io/serena-daemon.js";
import { isSerenaLockActive } from "../../io/serena-lock.js";
import { isRecord } from "../../utils/type-guards.js";

/**
 * Doctor view of the shared serena daemon fleet (`oma bridge`).
 *
 * Prune dead registrations when the registries are healthy. Inspect both
 * locations without writes when either file is unreadable or both are active.
 */

export interface SerenaDaemonSummary {
  root: string;
  context: string;
  port: number;
  pid: number;
  /** Clients whose process is still alive right now. */
  liveClients: number;
  /** Minutes since the last client detached; undefined while clients remain. */
  idleMinutes?: number;
  /** True when past the idle grace — the next cleanup sweep will reclaim it. */
  pendingReclaim: boolean;
  registry?: SerenaRegistrySummary["location"];
  pidAlive?: boolean;
  liveClientPids?: number[];
}

interface SerenaRegistrySummary {
  location: "legacy" | "canonical";
  path: string;
  status: "missing" | "idle" | "active" | "unreadable";
  lockHeld: boolean;
  registeredDaemons: number | null;
  liveDaemons: number;
}

export interface SerenaDaemonDoctorCheck {
  daemons: SerenaDaemonSummary[];
  /** Registrations whose daemon process was found dead and removed. */
  prunedCount: number;
  issues: string[];
  /**
   * Why the last daemon start failed, with the log tail captured before the
   * sweep deleted the log. Advisory only: not counted in `issues`.
   */
  lastFailure: DaemonFailure | null;
  /** Present when pruning and runtime selection were skipped. */
  registries?: SerenaRegistrySummary[];
}

function isPid(value: unknown): value is number {
  return (
    typeof value === "number" &&
    Number.isInteger(value) &&
    value > 0 &&
    value <= 2 ** 31 - 1
  );
}

function isAlive(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error) {
    return (error as NodeJS.ErrnoException).code !== "ESRCH";
  }
}

function summarize(
  record: DaemonRecord,
  nowMs: number,
  registry?: SerenaRegistrySummary["location"],
): SerenaDaemonSummary {
  const liveClientPids = (record.clients ?? []).filter(isAlive);
  const liveClients = liveClientPids.length;

  let idleMinutes: number | undefined;
  let pendingReclaim = false;
  if (liveClients === 0 && record.idleSince) {
    const idleMs = nowMs - Date.parse(record.idleSince);
    if (!Number.isNaN(idleMs)) {
      idleMinutes = Math.max(0, Math.floor(idleMs / 60_000));
      pendingReclaim = idleMs >= DAEMON_IDLE_GRACE_MS;
    }
  }

  return {
    root: record.root,
    context: record.context,
    port: record.port,
    pid: record.pid,
    liveClients,
    idleMinutes,
    pendingReclaim: registry === undefined && pendingReclaim,
    ...(registry
      ? { registry, pidAlive: isAlive(record.pid), liveClientPids }
      : {}),
  };
}

function isDaemonRecord(value: unknown): value is DaemonRecord {
  return (
    isRecord(value) &&
    typeof value.root === "string" &&
    typeof value.context === "string" &&
    typeof value.startedAt === "string" &&
    isPid(value.pid) &&
    typeof value.port === "number" &&
    Number.isInteger(value.port) &&
    value.port > 0 &&
    value.port <= 65_535 &&
    (value.idleSince === undefined || typeof value.idleSince === "string") &&
    (value.clients === undefined ||
      (Array.isArray(value.clients) && value.clients.every(isPid)))
  );
}

function inspectRegistry(
  location: SerenaRegistrySummary["location"],
  directory: string,
  nowMs: number,
) {
  const path = join(directory, "serena-daemons.json");
  const lockPath = join(directory, "serena-daemons.lock");
  const issues: string[] = [];
  const daemons: SerenaDaemonSummary[] = [];
  let registeredDaemons: number | null = null;
  let exists = true;
  try {
    if (!statSync(path).isFile()) throw new Error("Invalid registry file");
    const data: unknown = JSON.parse(readFileSync(path, "utf8"));
    if (!isRecord(data)) throw new Error("Invalid registry mapping");
    const records = Object.values(data);
    registeredDaemons = records.length;
    for (const record of records) {
      if (!isDaemonRecord(record)) continue;
      daemons.push(summarize(record, nowMs, location));
    }
    if (daemons.length !== registeredDaemons)
      issues.push(
        `Invalid records in the ${location} Serena registry at ${path}.`,
      );
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") {
      exists = false;
      registeredDaemons = 0;
    } else {
      issues.push(`Cannot read the ${location} Serena registry at ${path}.`);
    }
  }

  let lockHeld = false;
  try {
    lockHeld = isSerenaLockActive(lockPath, { readOnly: true });
  } catch {
    issues.push(`Cannot read the ${location} Serena lock at ${lockPath}.`);
  }
  const liveDaemons = daemons.filter((daemon) => daemon.pidAlive).length;
  const activeDaemons = daemons.filter(
    (daemon) => daemon.pidAlive || daemon.liveClients > 0,
  );
  const active = lockHeld || activeDaemons.length > 0;
  const summary: SerenaRegistrySummary = {
    location,
    path,
    status:
      issues.length > 0
        ? "unreadable"
        : active
          ? "active"
          : exists
            ? "idle"
            : "missing",
    lockHeld,
    registeredDaemons,
    liveDaemons,
  };
  return {
    summary,
    issues,
    active,
    daemons: activeDaemons,
  };
}

export function collectSerenaDaemonCheck(
  nowMs = Date.now(),
): SerenaDaemonDoctorCheck {
  // Never throws, and independent of which registries are readable below.
  const lastFailure = readLastDaemonFailure();
  try {
    const { canonical, legacy } = serenaRegistryDirectories();
    const snapshots = [inspectRegistry("canonical", canonical, nowMs)];
    if (legacy) snapshots.push(inspectRegistry("legacy", legacy, nowMs));
    const unreadable = snapshots.flatMap((snapshot) => snapshot.issues);
    const issues: string[] = [];
    if (unreadable.length > 0)
      issues.push(
        `${unreadable.join(" ")} Rerun 'oma doctor' once any registry lock clears. If the issue persists, check file access and restore valid state after the related sessions exit.`,
      );
    if (snapshots.length > 1 && snapshots.every((snapshot) => snapshot.active))
      issues.push(
        "Both Serena registries are active. Close their client sessions and stop any remaining Serena servers through their launchers. Then preview migration with 'oma home migrate --dry-run'.",
      );
    if (issues.length === 0) {
      try {
        const prunedCount = pruneRegistry().length;
        const daemons = Object.values(readRegistry()).map((record) =>
          summarize(record, nowMs),
        );
        const overdue = daemons.filter((daemon) => daemon.pendingReclaim);
        if (overdue.length > 0) {
          issues.push(
            `${overdue.length} idle serena daemon(s) past the reclaim grace — freed on the next cleanup sweep`,
          );
        }
        return { daemons, prunedCount, issues, lastFailure };
      } catch (error) {
        const message = error instanceof Error ? error.message : String(error);
        issues.push(`Could not check the Serena registry. ${message}`);
      }
    }
    return {
      daemons: snapshots.flatMap((snapshot) => snapshot.daemons),
      prunedCount: 0,
      issues,
      lastFailure,
      registries: snapshots.map((snapshot) => snapshot.summary),
    };
  } catch (error) {
    return {
      daemons: [],
      prunedCount: 0,
      issues: [error instanceof Error ? error.message : String(error)],
      lastFailure,
      registries: [],
    };
  }
}
