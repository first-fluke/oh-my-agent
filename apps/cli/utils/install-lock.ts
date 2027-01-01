import {
  closeSync,
  constants,
  mkdirSync,
  openSync,
  readFileSync,
  unlinkSync,
  writeSync,
} from "node:fs";
import { hostname } from "node:os";
import { join } from "node:path";
import { isProcessAlive } from "./process-alive.js";

export type LockMeta = {
  pid: number;
  hostname: string;
  startedAt: string; // ISO
  uid: number;
};

export type AcquireResult =
  | { ok: true; release: () => void }
  | { ok: false; held: LockMeta; reason: "active" | "stale-but-uncleared" };

/**
 * Once the lock's recorded pid is confirmed DEAD on this host (ESRCH), wait this
 * short grace before reclaiming it. The grace exists only to let an orphaned
 * child subprocess of a SIGKILLed install/update (npm/git/file copy) finish —
 * the lock guards fast, synchronous reconciliation, so a long wait is
 * unnecessary and would block the next install for no reason after a crash. An
 * ambiguous (EPERM "exists but can't signal") pid is treated as alive and never
 * reclaimed, regardless of this grace.
 */
export const DEAD_PID_GRACE_MS = 60_000; // 60 seconds

/** Lock path: <installRoot>/.agents/_install.lock (transient runtime lock) */
export function lockPath(installRoot: string): string {
  return join(installRoot, ".agents", "_install.lock");
}

function writeLockFile(path: string): void {
  const meta: LockMeta = {
    pid: process.pid,
    hostname: hostname(),
    startedAt: new Date().toISOString(),
    uid: typeof process.getuid === "function" ? process.getuid() : 0,
  };

  const dir = join(path, "..");
  mkdirSync(dir, { recursive: true });

  // Atomic create via O_EXCL — throws EEXIST if already present
  const fd = openSync(
    path,
    constants.O_WRONLY | constants.O_CREAT | constants.O_EXCL,
    0o600,
  );
  try {
    const payload = JSON.stringify(meta, null, 2);
    writeSync(fd, payload);
  } finally {
    closeSync(fd);
  }
}

function readLockFile(path: string): LockMeta | null {
  try {
    const content = readFileSync(path, "utf-8");
    const parsed = JSON.parse(content) as unknown;
    if (
      parsed &&
      typeof parsed === "object" &&
      !Array.isArray(parsed) &&
      typeof (parsed as Record<string, unknown>).pid === "number" &&
      typeof (parsed as Record<string, unknown>).hostname === "string" &&
      typeof (parsed as Record<string, unknown>).startedAt === "string" &&
      typeof (parsed as Record<string, unknown>).uid === "number"
    ) {
      return parsed as LockMeta;
    }
    return null;
  } catch {
    return null;
  }
}

/**
 * Try to acquire the install lock (atomic via O_EXCL). An existing lock is
 * reclaimed only when its recorded pid is confirmed dead on THIS host and the
 * lock is older than DEAD_PID_GRACE_MS. A live pid, an ambiguous (EPERM) pid,
 * or a foreign hostname is never auto-cleared.
 */
export function acquireLock(installRoot: string): AcquireResult {
  const path = lockPath(installRoot);
  const remove = (): boolean => {
    try {
      unlinkSync(path);
      return true;
    } catch {
      return false;
    }
  };

  for (let retried = false; ; retried = true) {
    try {
      writeLockFile(path);
      return { ok: true, release: () => void remove() };
    } catch (err) {
      if ((err as NodeJS.ErrnoException).code !== "EEXIST") throw err;
    }
    const held = readLockFile(path);
    // Unreadable: treat it as active.
    if (!held)
      return {
        ok: false,
        held: {
          pid: -1,
          hostname: "unknown",
          startedAt: new Date().toISOString(),
          uid: 0,
        },
        reason: "active",
      };
    // Another host can be a real concurrent run on a shared filesystem.
    const stale =
      held.hostname === hostname() &&
      !isProcessAlive(held.pid) &&
      Date.now() - new Date(held.startedAt).getTime() > DEAD_PID_GRACE_MS;
    if (!stale) return { ok: false, held, reason: "active" };
    if (retried || !remove())
      return { ok: false, held, reason: "stale-but-uncleared" };
  }
}

const INSTALL_LOCK_SIGNALS = ["SIGINT", "SIGTERM"] as const;
type InstallLockSignal = (typeof INSTALL_LOCK_SIGNALS)[number];

const SIGNAL_EXIT_CODE: Record<InstallLockSignal, number> = {
  SIGINT: 130,
  SIGTERM: 143,
};

/**
 * Wrap a lock release so it is idempotent and runs on SIGINT/SIGTERM before exit.
 * Call the returned function from a `finally` block for normal completion paths.
 */
export function bindInstallLockRelease(release: () => void): () => void {
  let released = false;
  const handlers = new Map<InstallLockSignal, () => void>();

  const releaseOnce = (): void => {
    if (released) return;
    released = true;
    for (const signal of INSTALL_LOCK_SIGNALS) {
      const handler = handlers.get(signal);
      if (handler) process.removeListener(signal, handler);
    }
    handlers.clear();
    release();
  };

  for (const signal of INSTALL_LOCK_SIGNALS) {
    const handler = (): void => {
      releaseOnce();
      process.exit(SIGNAL_EXIT_CODE[signal]);
    };
    handlers.set(signal, handler);
    process.once(signal, handler);
  }

  return releaseOnce;
}
