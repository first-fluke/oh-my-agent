/**
 * Why the last shared Serena daemon could not be started.
 *
 * The reason lives in `serena-daemon-<port>.log`, which nothing pointed at and
 * which the cleanup sweep deletes ten minutes after the daemon is gone. The
 * daemon therefore copies the tail of that log into state when a start fails,
 * so the bridge can name the log and `oma doctor` can still explain the failure
 * after the sweep has removed it.
 */

import {
  closeSync,
  fstatSync,
  mkdirSync,
  openSync,
  readFileSync,
  readSync,
} from "node:fs";
import { join } from "node:path";
import { atomicWriteFileSync } from "../../utils/safe-write.js";
import { isRecord } from "../../utils/type-guards.js";
import { daemonLogPath, omaStateDir } from "./registry.js";

/** Log lines kept with a failure and shown by the bridge and doctor. */
export const DAEMON_LOG_TAIL_LINES = 20;

export interface DaemonFailure {
  /** ISO time the failure was recorded. */
  at: string;
  /** Project root the daemon was started for. */
  root: string;
  /** Why the start failed, e.g. `died_during_startup`. */
  reason: string;
  port?: number;
  pid?: number;
  /** Daemon log the tail was read from; the sweep may delete it later. */
  logPath?: string;
  /** Last lines of that log at the time of the failure. */
  logTail: string[];
}

export function daemonFailurePath(): string {
  return join(omaStateDir(), "serena-daemon-last-failure.json");
}

/**
 * Bytes read from the end of a daemon log. Bounded on purpose: a live log
 * grows to 20 MB before it is emptied, and this also runs while the registry
 * lock is held.
 */
const LOG_TAIL_BYTES = 64 * 1024;

/** Last non-empty lines of a daemon log; empty when it cannot be read. */
export function readLogTail(
  path: string,
  lines: number = DAEMON_LOG_TAIL_LINES,
): string[] {
  let fd: number | undefined;
  try {
    fd = openSync(path, "r");
    const size = fstatSync(fd).size;
    const start = Math.max(0, size - LOG_TAIL_BYTES);
    const buffer = Buffer.alloc(size - start);
    readSync(fd, buffer, 0, buffer.length, start);
    return buffer
      .toString("utf-8")
      .split(/\r?\n/)
      .filter((line) => line.trim() !== "")
      .slice(-lines);
  } catch {
    return [];
  } finally {
    if (fd !== undefined) {
      try {
        closeSync(fd);
      } catch {
        // Nothing useful to do; the tail was already read or abandoned.
      }
    }
  }
}

/**
 * Record why a daemon could not be started, with the tail of its log. Never
 * throws: diagnostics must not turn a daemon failure into a crash.
 */
export function recordDaemonFailure(input: {
  root: string;
  reason: string;
  port?: number;
  pid?: number;
}): DaemonFailure {
  const failure: DaemonFailure = {
    at: new Date().toISOString(),
    root: input.root,
    reason: input.reason,
    ...(input.port === undefined ? {} : { port: input.port }),
    ...(input.pid === undefined ? {} : { pid: input.pid }),
    logTail: [],
  };
  try {
    if (input.port !== undefined) {
      // The log is read here because the sweep deletes it once the daemon is
      // gone: ten minutes later the tail is all that is left of the reason.
      failure.logPath = daemonLogPath(input.port);
      failure.logTail = readLogTail(failure.logPath);
    }
    mkdirSync(omaStateDir(), { recursive: true });
    atomicWriteFileSync(
      daemonFailurePath(),
      `${JSON.stringify(failure, null, 2)}\n`,
    );
  } catch {
    // Best-effort: an unreadable state directory must not mask the failure
    // the caller is already reporting.
  }
  return failure;
}

/** The last recorded daemon failure, or null when there is none. */
export function readLastDaemonFailure(): DaemonFailure | null {
  try {
    const parsed: unknown = JSON.parse(
      readFileSync(daemonFailurePath(), "utf-8"),
    );
    if (!isRecord(parsed)) return null;
    if (typeof parsed.at !== "string" || typeof parsed.root !== "string")
      return null;
    return {
      at: parsed.at,
      root: parsed.root,
      reason: typeof parsed.reason === "string" ? parsed.reason : "unknown",
      ...(typeof parsed.port === "number" ? { port: parsed.port } : {}),
      ...(typeof parsed.pid === "number" ? { pid: parsed.pid } : {}),
      ...(typeof parsed.logPath === "string"
        ? { logPath: parsed.logPath }
        : {}),
      logTail: Array.isArray(parsed.logTail)
        ? parsed.logTail.filter(
            (line): line is string => typeof line === "string",
          )
        : [],
    };
  } catch {
    return null;
  }
}

/**
 * Human-readable lines for a failure: what failed, which log explains it, and
 * the tail captured before the sweep could delete that log.
 */
export function formatDaemonFailure(failure: DaemonFailure): string[] {
  const lines = [
    `Last shared Serena daemon start failed at ${failure.at} for ${failure.root} (${failure.reason}).`,
  ];
  if (failure.logPath === undefined) {
    lines.push("No daemon log was written for that attempt.");
    return lines;
  }
  lines.push(`Daemon log: ${failure.logPath}`);
  if (failure.logTail.length === 0) {
    lines.push("That log is empty or could not be read.");
    return lines;
  }
  lines.push(`Last ${failure.logTail.length} line(s) of that log:`);
  for (const line of failure.logTail) lines.push(`  ${line}`);
  return lines;
}
