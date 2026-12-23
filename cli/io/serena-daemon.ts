import { spawn, spawnSync } from "node:child_process";
import {
  constants,
  existsSync,
  mkdirSync,
  openSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
  truncateSync,
  writeFileSync,
} from "node:fs";
import http from "node:http";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import {
  type SerenaAgentInterface,
  serenaDaemonMcpArgs,
  serenaUsageEnv,
} from "../vendors/serena.js";
import { recordDaemonFailure } from "./serena-daemon/failure.js";
import { removeAbandonedAsks } from "./serena-daemon/handshake-claim.js";
import { endLeftoverServers } from "./serena-daemon/leftover-servers.js";
import {
  legacySerenaRegistryIsIdle,
  migrateLegacySerenaRegistryIfIdle,
  sweepStaleRegistryTempFiles,
} from "./serena-daemon/legacy-registry-migration.js";
import { daemonLifecycleEnv } from "./serena-daemon/lifecycle-env.js";
import {
  DAEMON_LOG_MAX_BYTES,
  DAEMON_LOG_PATTERN,
  type DaemonRecord,
  type DaemonRegistry,
  daemonKey,
  daemonLogPath,
  omaStateDir,
  readRegistry,
  SerenaRegistryLockTimeout,
  SerenaRegistryReadError,
  waitForLock,
  withRegistryLock,
  writeRegistry,
} from "./serena-daemon/registry.js";

export {
  _setOmaStateDirForTests,
  DAEMON_LOG_MAX_BYTES,
  type DaemonRecord,
  type DaemonRegistry,
  daemonKey,
  daemonRegistryPath,
  omaStateDir,
  readRegistry,
} from "./serena-daemon/registry.js";

import { isProcessAlive } from "../utils/process-alive.js";

/** Poll interval while waiting for a starting daemon to answer. */
export const STARTUP_CHECK_INTERVAL_MS = 1000;

/** Per-probe timeout when checking whether a daemon port is listening. */
export const STARTUP_PROBE_TIMEOUT_MS = Number.parseInt(
  process.env.OH_MY_AG_BRIDGE_PROBE_TIMEOUT_MS ?? "2000",
  10,
);

/**
 * Per-project Serena daemons.
 *
 * Serena's stdio transport gives every agent session its own Python process
 * plus a full language-server stack, so cost scales with (sessions × servers).
 * A shared HTTP server collapses that to one stack per project no matter how
 * many sessions are open.
 *
 * Sharing has to be scoped per project, not per machine: `SerenaAgent` holds a
 * single `_active_project`, and `session_id` only tracks which prompts a client
 * has already been shown. A server started WITHOUT `--project` exposes the
 * `activate_project` tool, so any session can swap the project out from under
 * every other one — the failure mode of the original machine-wide bridge.
 * Pinning `--project` removes that tool from the tool set entirely (verified:
 * 22 tools with it pinned vs 24 without, and `activate_project` answers
 * "Unknown tool"), which makes concurrent sessions safe.
 *
 * Daemons are keyed by project, Serena context, and explicit agent interface.
 * Sessions with different tool surfaces never share a server.
 *
 * Cold-start numbers (measured, serena 1.6.1, this repo): the HTTP port binds
 * ~8s after spawn — Python interpreter + imports — while language-server init
 * runs as an async task behind it. `initialize` answered 247ms after bind and
 * the first `find_symbol` 2.3s after (the call waits internally for LSP init).
 * So the only wait a client ever sees is the ~8s port wait on the very first
 * session of a project, well inside MCP client startup timeouts (Claude Code
 * 30s, Codex 90s via `startup_timeout_sec`). Messages the client writes during
 * that window sit unread in the stdin pipe until the proxy attaches, so
 * nothing is dropped.
 */

/**
 * Walk up from `cwd` for the project root, matching what serena's
 * `--project-from-cwd` resolves to: the nearest `.serena/project.yml`, else the
 * nearest `.git`, else `cwd` itself. Sessions started in different
 * subdirectories of one repo must land on the same daemon.
 */
export function resolveProjectRoot(cwd: string): string {
  let dir = resolve(cwd);
  for (let i = 0; i < 30; i++) {
    if (existsSync(join(dir, ".serena", "project.yml"))) return dir;
    const parent = dirname(dir);
    if (parent === dir) break;
    dir = parent;
  }

  dir = resolve(cwd);
  for (let i = 0; i < 30; i++) {
    if (existsSync(join(dir, ".git"))) return dir;
    const parent = dirname(dir);
    if (parent === dir) break;
    dir = parent;
  }

  return resolve(cwd);
}

/**
 * True when `root` is the filesystem root or the home directory. A client
 * started outside any project (an app launched from `/`) resolves there, and a
 * daemon indexing it is a whole stack spent on no project at all.
 */
export function isUnservableProjectRoot(
  root: string,
  home: string = homedir(),
): boolean {
  const dir = resolve(root);
  return dirname(dir) === dir || dir === resolve(home);
}

/** Port window for daemons. Wide enough that collisions are rare, bounded so probing terminates. */
const PORT_BASE = 12341;
const PORT_RANGE = 100;

/** Stable starting port for a key, so repeated runs converge without a registry read. */
export function preferredPort(key: string): number {
  let hash = 2166136261;
  for (let i = 0; i < key.length; i++) {
    hash ^= key.charCodeAt(i);
    hash = Math.imul(hash, 16777619);
  }
  return PORT_BASE + (Math.abs(hash) % PORT_RANGE);
}

/** True when something answers on the port — any HTTP status counts as "listening". */
export function probePort(port: number): Promise<boolean> {
  return new Promise((done) => {
    const req = http.get(
      { hostname: "127.0.0.1", port, path: "/mcp" },
      (res) => {
        res.resume();
        done(true);
        req.destroy();
      },
    );
    req.setTimeout(STARTUP_PROBE_TIMEOUT_MS, () => {
      req.destroy();
      done(false);
    });
    req.on("error", () => done(false));
    req.end();
  });
}

export interface EnsureDaemonOptions {
  root: string;
  context: string;
  agentInterface?: SerenaAgentInterface;
  runtimeRevision?: string;
  /** Test seam for stopping a verified, unused stale daemon. */
  stopDaemon?: (pid: number) => Promise<void>;
  /** Overall budget for "is it up, else start it and wait". */
  timeoutMs?: number;
  /** Injected for tests. */
  spawnDaemon?: (
    port: number,
    root: string,
    context: string,
    agentInterface?: SerenaAgentInterface,
  ) => number | null;
  /** Injected for tests. */
  probe?: (port: number) => Promise<boolean>;
  /** Poll interval while waiting on a daemon; injected for tests. */
  pollIntervalMs?: number;
  /** Process-table scan used by the opening sweep; injected for tests. */
  listDaemons?: () => RunningDaemon[];
  /**
   * How long to wait on a registered daemon that is alive but not answering
   * before giving up on it for this session. Defaults to
   * {@link BUSY_DAEMON_WAIT_MS}; injected for tests.
   */
  busyWaitMs?: number;
}

/**
 * How long a session waits for a registered daemon that is alive but not
 * answering its port. Covers both a daemon another session spawned moments ago
 * (~8s cold start) and one whose main thread is pinned by a long tool call —
 * a probe times out after 2s, which a `search_for_pattern` over a big repo can
 * exceed while holding the GIL. Bounded so a wedged daemon produces a startup
 * error instead of hanging the client or duplicating its language servers.
 */
export const BUSY_DAEMON_WAIT_MS = 20_000;

/**
 * Minimum age before an unresponsive daemon with live clients is considered
 * wedged rather than cold-starting. Covers slow Python/uv cold starts on
 * Windows while still recovering long-lived hung daemons automatically.
 */
export const UNRESPONSIVE_DAEMON_MIN_AGE_MS = 60_000;

/** Give a signalled idle daemon time to exit before forcing termination. */
const DAEMON_STOP_GRACE_MS = 5_000;

function waitingForDaemonExit(
  record: DaemonRecord | undefined,
  nowMs = Date.now(),
): boolean {
  return (
    record?.stoppingAt !== undefined &&
    nowMs - Date.parse(record.stoppingAt) < DAEMON_STOP_GRACE_MS
  );
}

/** Default sweep interval for the fallback background GC watcher. */
export const GC_WATCHER_INTERVAL_MS = 5 * 60_000;

type WaitOutcome = "up" | "died" | "unresponsive";

async function waitForRegisteredDaemon(
  record: DaemonRecord,
  untilMs: number,
  probe: (port: number) => Promise<boolean>,
  pollIntervalMs: number,
): Promise<WaitOutcome> {
  for (;;) {
    if (await probe(record.port)) return "up";
    if (!isProcessAlive(record.pid)) return "died";
    if (Date.now() >= untilMs) return "unresponsive";
    await new Promise((r) => setTimeout(r, pollIntervalMs));
  }
}

export interface DaemonHandle {
  url: string;
  port: number;
  /** True when this call started the daemon rather than reusing one. */
  started: boolean;
  /** Previous PID terminated when recovering an unresponsive daemon. */
  recoveredFromPid?: number;
}

type DaemonIdentity = Pick<DaemonRecord, "pid" | "port" | "startedAt">;

function isSameDaemon(
  record: DaemonIdentity,
  expected: DaemonIdentity,
): boolean {
  return (
    record.pid === expected.pid &&
    record.port === expected.port &&
    record.startedAt === expected.startedAt
  );
}

/** Launch a detached serena HTTP server. Returns its pid, or null if spawn failed. */
function spawnDaemonProcess(
  port: number,
  root: string,
  context: string,
  agentInterface?: SerenaAgentInterface,
): number | null {
  mkdirSync(omaStateDir(), { recursive: true });
  // Fresh per start, and O_APPEND so the cleanup sweep can empty it in place
  // while the daemon keeps writing.
  const log = openSync(
    daemonLogPath(port),
    constants.O_WRONLY |
      constants.O_CREAT |
      constants.O_TRUNC |
      constants.O_APPEND,
  );

  // Detached on purpose: the daemon outlives the session that happened to start
  // it, so one client exiting does not tear serena out from under its peers.
  const child = spawn(
    "serena",
    serenaDaemonMcpArgs(context, root, port, agentInterface),
    {
      cwd: root,
      detached: true,
      env: {
        ...process.env,
        ...serenaUsageEnv(),
        ...daemonLifecycleEnv(port, root, context, agentInterface),
      },
      stdio: ["ignore", log, log],
      // On Windows a detached console app pops open its own console window;
      // this suppresses it. No-op elsewhere. (Windows behaviour is untested —
      // these are the standard flags, but the detach semantics differ.)
      windowsHide: true,
    },
  );

  // A missing executable reports failure asynchronously through `error`.
  // Always consume it: pid is undefined in that case, so the caller can return
  // null and report unavailability instead of crashing on an unhandled event.
  child.once("error", () => {});
  if (typeof child.pid !== "number") return null;
  child.unref();
  return child.pid;
}

/**
 * Stop a daemon and everything under it.
 *
 * On Windows the recorded pid is the `serena.exe` trampoline, which runs the
 * venv `python.exe` launcher, which runs the real interpreter. `process.kill`
 * there is a TerminateProcess on that one pid only, so the server process
 * could outlive it and keep the port. `taskkill /T` takes the whole tree.
 */
export function terminateDaemonTree(
  pid: number,
  platform: NodeJS.Platform = process.platform,
  signal: NodeJS.Signals = "SIGTERM",
): void {
  if (platform !== "win32") {
    // Detached daemons are process-group leaders on POSIX; signalling -pid
    // takes down wedged language-server children too, falling back to pid when
    // the daemon is not its own group leader.
    try {
      process.kill(-pid, signal);
    } catch (error) {
      const code = (error as NodeJS.ErrnoException).code;
      if (code === "ESRCH" || code === "EPERM") {
        process.kill(pid, signal);
      } else {
        throw error;
      }
    }
    return;
  }
  const result = spawnSync("taskkill", ["/PID", String(pid), "/T", "/F"], {
    encoding: "utf-8",
    timeout: 10_000,
    windowsHide: true,
  });
  if (result.status !== 0 && isProcessAlive(pid))
    throw new Error(
      `taskkill failed for Serena daemon ${pid}: ${(result.stderr || result.stdout || "").trim()}`,
    );
}

async function stopStaleDaemon(pid: number): Promise<void> {
  terminateDaemonTree(pid, process.platform, "SIGTERM");
  const deadline = Date.now() + 5000;
  while (isProcessAlive(pid) && Date.now() < deadline) {
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  if (isProcessAlive(pid) && process.platform !== "win32") {
    try {
      terminateDaemonTree(pid, process.platform, "SIGKILL");
    } catch {
      // already gone
    }
    const killDeadline = Date.now() + 2000;
    while (isProcessAlive(pid) && Date.now() < killDeadline) {
      await new Promise((resolve) => setTimeout(resolve, 100));
    }
  }
  if (isProcessAlive(pid))
    throw new Error("Stale Serena daemon did not stop; retry after it exits");
}

function matchesRunningDaemon(
  record: RunningDaemon,
  proc: RunningDaemon,
): boolean {
  const rootMatches =
    proc.root === record.root ||
    (process.platform === "win32" &&
      proc.root.toLowerCase() === record.root.toLowerCase());
  return (
    proc.pid === record.pid &&
    rootMatches &&
    proc.context === record.context &&
    proc.agentInterface === record.agentInterface &&
    proc.port === record.port
  );
}

/**
 * True when an unresponsive registered daemon may be verified and restarted:
 * either it has no live attached clients, or it is past the startup window
 * (so a 20s HTTP timeout means a wedged process rather than a cold start).
 */
function isEligibleForUnresponsiveRecovery(
  record: DaemonRecord,
  nowMs: number,
): boolean {
  if (!(record.clients ?? []).some(isProcessAlive)) return true;
  const startedMs = Date.parse(record.startedAt);
  if (Number.isNaN(startedMs)) return false;
  return nowMs - startedMs >= UNRESPONSIVE_DAEMON_MIN_AGE_MS;
}

/**
 * Return a reachable shared daemon for (root, context), starting one if needed.
 *
 * Runtime changes are deferred while the daemon has live clients. New callers
 * share that loaded runtime without changing its recorded revision. Once all
 * clients detach, the next acquisition replaces it with the requested revision.
 *
 * Returns null when no daemon could be made reachable. Callers report this
 * failure without spawning a private stack alongside a potentially live one.
 */
export async function ensureSerenaDaemon(
  opts: EnsureDaemonOptions,
): Promise<DaemonHandle | null> {
  omaStateDir();
  const { root, context, agentInterface } = opts;
  const timeoutMs = opts.timeoutMs ?? 120_000;
  const spawnFn = opts.spawnDaemon ?? spawnDaemonProcess;
  const probe = opts.probe ?? probePort;
  const pollIntervalMs = opts.pollIntervalMs ?? STARTUP_CHECK_INTERVAL_MS;
  const busyWaitMs = opts.busyWaitMs ?? BUSY_DAEMON_WAIT_MS;
  const key = daemonKey(root, context, agentInterface);
  const deadline = Date.now() + timeoutMs;
  const recoveredPids = new Set<number>();
  let recoveredFromPid: number | undefined;

  const urlFor = (port: number) => `http://127.0.0.1:${port}/mcp`;
  const reuse = (probed: DaemonRecord): DaemonHandle | null =>
    withRegistryLock((registry) => {
      const record = registry[key];
      if (
        !record ||
        record.stoppingAt ||
        !isSameDaemon(record, probed) ||
        !isProcessAlive(record.pid)
      )
        return null;
      attachClientTo(record);
      return { url: urlFor(record.port), port: record.port, started: false };
    });
  const canReuseActiveRuntime = (record: DaemonRecord): boolean =>
    isProcessAlive(record.pid) && (record.clients ?? []).some(isProcessAlive);

  // Also sweep on bridge start, so cleanup catches up immediately after sleep
  // or when the periodic task was unavailable.
  reclaimIdleDaemons(
    Date.now(),
    undefined,
    opts.listDaemons,
    opts.runtimeRevision ? key : undefined,
  );

  while (Date.now() < deadline) {
    // Fast path: a live registration that still answers.
    const known = readRegistry()[key];
    if (known && waitingForDaemonExit(known) && isProcessAlive(known.pid)) {
      await new Promise((resolve) => setTimeout(resolve, pollIntervalMs));
      continue;
    }
    if (
      !opts.runtimeRevision &&
      known &&
      !known.stoppingAt &&
      isProcessAlive(known.pid) &&
      (await probe(known.port))
    ) {
      const handle = reuse(known);
      if (handle) return handle;
      continue;
    }

    // Registered, alive, not answering: still starting (another session
    // spawned it moments ago), busy (main thread pinned by a long tool call),
    // or wedged. Wait boundedly first; if it remains unresponsive AND is
    // eligible for recovery (idle or past startup grace), verify its exact
    // process identity under the lock and restart only this project's daemon
    // tree instead of leaving every subsequent session stuck forever.
    let unresponsivePid: number | undefined;
    if (
      known &&
      !known.stoppingAt &&
      isProcessAlive(known.pid) &&
      (!opts.runtimeRevision ||
        known.runtimeRevision === opts.runtimeRevision ||
        canReuseActiveRuntime(known))
    ) {
      const outcome = await waitForRegisteredDaemon(
        known,
        Math.min(deadline, Date.now() + busyWaitMs),
        probe,
        pollIntervalMs,
      );
      if (outcome === "up" && !opts.runtimeRevision) {
        const handle = reuse(known);
        if (handle) return handle;
        continue;
      }
      if (outcome === "unresponsive") {
        if (
          !recoveredPids.has(known.pid) &&
          isEligibleForUnresponsiveRecovery(known, Date.now())
        ) {
          unresponsivePid = known.pid;
        } else {
          // Leave a fresh/busy daemon registered so a later connection can reuse it.
          return null;
        }
      }
      // "died" (or eligible unresponsive): fall through under lock.
    }

    const release = await waitForLock(Math.min(timeoutMs, 30_000));
    if (!release) return null;

    let spawned: DaemonRecord | null = null;
    try {
      // Re-check under the lock: another session may have just started it.
      const registry = readRegistry();
      let current: DaemonRecord | undefined = registry[key];
      if (
        current &&
        waitingForDaemonExit(current) &&
        isProcessAlive(current.pid)
      )
        continue;
      if (
        current &&
        (current.stoppingAt ||
          (opts.runtimeRevision &&
            current.runtimeRevision !== opts.runtimeRevision &&
            !canReuseActiveRuntime(current)))
      ) {
        if (isProcessAlive(current.pid)) {
          const matches = (opts.listDaemons ?? listRunningDaemons)().some(
            (proc) =>
              current !== undefined && matchesRunningDaemon(current, proc),
          );
          if (!matches)
            throw new Error(
              "Cannot verify stale Serena process identity; run oma doctor",
            );
          await (opts.stopDaemon ?? stopStaleDaemon)(current.pid);
        }
        delete registry[key];
        writeRegistry(registry);
        current = undefined;
      }
      if (
        current &&
        isProcessAlive(current.pid) &&
        (await probe(current.port))
      ) {
        attachClientTo(current);
        writeRegistry(registry);
        return {
          url: urlFor(current.port),
          port: current.port,
          started: false,
        };
      }
      // Someone else registered a live daemon while we waited for the lock;
      // go around and wait on it instead of racing it for the port.
      if (current && isProcessAlive(current.pid)) {
        if (
          unresponsivePid !== undefined &&
          current.pid === unresponsivePid &&
          !recoveredPids.has(current.pid) &&
          isEligibleForUnresponsiveRecovery(current, Date.now())
        ) {
          const matches = (opts.listDaemons ?? listRunningDaemons)().some(
            (proc) =>
              current !== undefined && matchesRunningDaemon(current, proc),
          );
          if (!matches) return null;
          recoveredPids.add(current.pid);
          try {
            await (opts.stopDaemon ?? stopStaleDaemon)(current.pid);
          } catch {
            return null;
          }
          recoveredFromPid = current.pid;
          delete registry[key];
          writeRegistry(registry);
          current = undefined;
        } else {
          if (current.pid === known?.pid) return null;
          continue;
        }
      }

      // Pick a free port, skipping ones another key owns or anything already bound.
      const taken = new Set(
        Object.entries(registry)
          .filter(
            ([otherKey, record]) =>
              otherKey !== key && isProcessAlive(record.pid),
          )
          .map(([, record]) => record.port),
      );

      let port: number | null = null;
      const first = preferredPort(key);
      for (let i = 0; i < PORT_RANGE; i++) {
        const candidate = PORT_BASE + ((first - PORT_BASE + i) % PORT_RANGE);
        if (taken.has(candidate)) continue;
        if (await probe(candidate)) continue; // occupied by something else
        port = candidate;
        break;
      }
      if (port === null) {
        recordDaemonFailure({ root, reason: "no_free_port" });
        return null;
      }

      const pid = agentInterface
        ? spawnFn(port, root, context, agentInterface)
        : spawnFn(port, root, context);
      if (pid === null) {
        recordDaemonFailure({ root, reason: "spawn_failed", port });
        return null;
      }

      spawned = {
        root,
        context,
        ...(agentInterface ? { agentInterface } : {}),
        port,
        pid,
        startedAt: new Date().toISOString(),
        runtimeRevision: opts.runtimeRevision,
        clients: [process.pid],
      };
      registry[key] = spawned;
      try {
        writeRegistry(registry);
      } catch (error) {
        try {
          await (opts.stopDaemon ?? stopStaleDaemon)(pid);
        } catch {
          // Preserve the registry error even if the daemon cannot be stopped.
        }
        throw error;
      }
    } finally {
      // Release before the startup wait: the record is written, so a peer
      // arriving now sees a live pid and waits on it rather than spawning.
      // Holding the lock through the ~8s cold start would block every other
      // session's attach/detach for that long.
      release();
    }
    if (!spawned) return null;

    for (;;) {
      if (await probe(spawned.port)) {
        return {
          url: urlFor(spawned.port),
          port: spawned.port,
          started: true,
          ...(recoveredFromPid !== undefined ? { recoveredFromPid } : {}),
        };
      }
      if (!isProcessAlive(spawned.pid)) {
        // Died during startup (bad project.yml, missing binary, port race).
        // Forget it only while the registration is still ours: if the record
        // now points at another live process, that one is the daemon.
        const expected = spawned;
        withRegistryLock((registry) => {
          const record = registry[key];
          if (record && isSameDaemon(record, expected)) delete registry[key];
        });
        recordDaemonFailure({
          root,
          reason: "died_during_startup",
          port: spawned.port,
          pid: spawned.pid,
        });
        return null;
      }
      if (Date.now() >= deadline) break;
      await new Promise((r) => setTimeout(r, pollIntervalMs));
    }

    detachClient(key, process.pid, spawned);
    recordDaemonFailure({
      root,
      reason: "startup_timeout",
      port: spawned.port,
      pid: spawned.pid,
    });
    return null;
  }

  return null;
}

/**
 * PIDs of shared daemons that currently have at least one live client.
 *
 * The serena reaper's activity signals (log writes, mtime, cpu) cannot see MCP
 * clients: a daemon whose sessions are merely between tool calls looks idle to
 * all three. The reaper feeds this set in as an activity floor so it never
 * strips the warm LSP stack out from under attached sessions — serena would
 * self-heal, but the rebuild cost is exactly what sharing exists to avoid.
 */
export function daemonPidsWithLiveClients(): Set<number> {
  const pids = new Set<number>();
  for (const record of Object.values(readRegistry())) {
    if (!isProcessAlive(record.pid)) continue;
    if ((record.clients ?? []).some(isProcessAlive)) pids.add(record.pid);
  }
  return pids;
}

/** Drop registrations whose process is gone. Used by `oma doctor` / reap paths. */
export function pruneRegistry(): DaemonRecord[] {
  return withRegistryLock((registry) => {
    const removed: DaemonRecord[] = [];
    for (const [key, record] of Object.entries(registry)) {
      if (!isProcessAlive(record.pid)) {
        removed.push(record);
        delete registry[key];
      }
    }
    return removed;
  });
}

/** A `serena start-mcp-server` HTTP daemon found in the process table. */
export interface RunningDaemon {
  pid: number;
  port: number;
  root: string;
  context: string;
  agentInterface?: SerenaAgentInterface;
}

// Windows command lines quote arguments that contain spaces, so a project
// path may arrive as `"C:\Users\Jane Doe\app"`.
const DAEMON_COMMAND_PATTERN =
  /serena\S*\s+start-mcp-server\b(?=.*--transport\s+streamable-http\b)(?=.*--port\s+(\d+))(?=.*--project\s+("[^"]*"|\S+))(?=.*--context\s+(\S+))/;
// POSIX ps flattens argv without quotes. OMA passes --context after --project.
const POSIX_PROJECT_PATTERN = /(?:^|\s)--project\s+(.+?)\s+--context\s+\S+/;

function matchDaemonCommand(
  pid: number,
  command: string,
  posix = false,
): RunningDaemon | null {
  const [, portText, rawRoot, context] =
    command.match(DAEMON_COMMAND_PATTERN) ?? [];
  if (!portText || !rawRoot || !context) return null;
  const port = Number.parseInt(portText, 10);
  if (port < PORT_BASE || port >= PORT_BASE + PORT_RANGE) return null;
  const project =
    (posix && POSIX_PROJECT_PATTERN.exec(command)?.[1]) || rawRoot;
  const root = project.replace(/^"(.*)"$/, "$1");
  const agentInterface =
    /(?:^|\s)--agent-interface(?:\s+|=)(tools|repl)\b/.exec(command)?.[1];
  return {
    pid,
    port,
    root,
    context,
    ...(agentInterface === "repl" || agentInterface === "tools"
      ? { agentInterface }
      : {}),
  };
}

/**
 * Parse `ps -ww -axo pid,command` output for daemons shaped like the ones
 * {@link spawnDaemonProcess} launches: HTTP transport, pinned project, a port
 * inside our window. Pure, so the scan is testable without a process table.
 */
export function parseRunningDaemons(psOutput: string): RunningDaemon[] {
  const found: RunningDaemon[] = [];
  for (const line of psOutput.split("\n")) {
    const row = line.trim().match(/^(\d+)\s+(.*)$/);
    const [, pidText, command] = row ?? [];
    if (!pidText || !command) continue;
    const daemon = matchDaemonCommand(
      Number.parseInt(pidText, 10),
      command,
      true,
    );
    if (daemon) found.push(daemon);
  }
  return found;
}

/**
 * Parse `<pid> <ppid> <command line>` rows from Win32_Process.
 *
 * On Windows one daemon is a chain of processes with the same arguments: the
 * `serena.exe` trampoline (the pid the registry records), the venv
 * `python.exe` launcher, and the interpreter. Only the head of each chain is
 * the daemon. Reporting the children too would make the sweep adopt them as
 * unregistered duplicates and later kill the server out from under its
 * clients.
 */
export function parseWindowsDaemons(output: string): RunningDaemon[] {
  const matched: { daemon: RunningDaemon; ppid: number }[] = [];
  for (const line of output.split(/\r?\n/)) {
    const row = line.trim().match(/^(\d+)\s+(\d+)\s+(.*)$/);
    const [, pidText, ppidText, command] = row ?? [];
    if (!pidText || !ppidText || !command) continue;
    const daemon = matchDaemonCommand(Number.parseInt(pidText, 10), command);
    if (daemon) matched.push({ daemon, ppid: Number.parseInt(ppidText, 10) });
  }
  const byPid = new Map(matched.map((entry) => [entry.daemon.pid, entry]));
  return matched
    .filter(({ daemon, ppid }) => {
      const parent = byPid.get(ppid)?.daemon;
      return !(
        parent &&
        parent.port === daemon.port &&
        parent.root === daemon.root &&
        parent.context === daemon.context &&
        parent.agentInterface === daemon.agentInterface
      );
    })
    .map(({ daemon }) => daemon);
}

const WINDOWS_PROCESS_QUERY = [
  "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8",
  "Get-CimInstance Win32_Process -Filter \"CommandLine LIKE '%start-mcp-server%'\" | ForEach-Object { '{0} {1} {2}' -f $_.ProcessId, $_.ParentProcessId, $_.CommandLine }",
].join("; ");

/** Best-effort process-table scan; empty when the scan itself fails. */
export function listRunningDaemons(
  platform: NodeJS.Platform = process.platform,
): RunningDaemon[] {
  try {
    if (platform === "win32") {
      const result = spawnSync(
        "powershell.exe",
        ["-NoProfile", "-NonInteractive", "-Command", WINDOWS_PROCESS_QUERY],
        { encoding: "utf-8", timeout: 15_000, windowsHide: true },
      );
      return parseWindowsDaemons(result.stdout ?? "");
    }
    const result = spawnSync("ps", ["-ww", "-axo", "pid,command"], {
      encoding: "utf-8",
      timeout: 5_000,
    });
    return parseRunningDaemons(result.stdout ?? "");
  } catch {
    return [];
  }
}

/** Key under which a second live daemon for an already-served project is parked. */
function duplicateKey(key: string, pid: number): string {
  return `${key}::duplicate::${pid}`;
}

/**
 * Bring daemons that are running but missing from the registry back under
 * management, so the grace period applies to them too.
 *
 * A daemon can only leave the registry while alive through a bug (the
 * startup-race prune this module used to have, or a lost concurrent write),
 * but once it has, nothing else will ever stop it: the reaper refuses to kill
 * serena roots, and `oma cleanup` cannot tell an in-use detached daemon from
 * an abandoned one. So every sweep re-adopts them.
 *
 * Their clients are unknown, so they start idle: a session that is using one
 * re-attaches on its next start, and one nobody comes back for is reclaimed
 * after the grace period. When the project already has a live registered
 * daemon the stray is a duplicate — parked under its own key so it too ages
 * out, while new sessions keep converging on the registered one.
 */
function adoptUnregisteredDaemons(
  registry: DaemonRegistry,
  running: RunningDaemon[],
  nowMs: number,
): DaemonRecord[] {
  const registered = new Set(Object.values(registry).map((r) => r.pid));
  const adopted: DaemonRecord[] = [];
  const now = new Date(nowMs).toISOString();

  for (const proc of running) {
    if (registered.has(proc.pid) || !isProcessAlive(proc.pid)) continue;
    const key = daemonKey(proc.root, proc.context, proc.agentInterface);
    const record: DaemonRecord = {
      root: proc.root,
      context: proc.context,
      ...(proc.agentInterface ? { agentInterface: proc.agentInterface } : {}),
      port: proc.port,
      pid: proc.pid,
      startedAt: now,
      clients: [],
      idleSince: now,
    };
    const current = registry[key];
    const slot =
      current && isProcessAlive(current.pid)
        ? duplicateKey(key, proc.pid)
        : key;
    registry[slot] = record;
    registered.add(proc.pid);
    adopted.push(record);
  }
  return adopted;
}

/**
 * How long a daemon with no attached clients is kept alive.
 *
 * Not zero: restarting an agent, or closing one session and opening another, is
 * routine, and tearing the daemon down on the last detach would throw away a
 * warm language-server stack that costs ~15-25s to rebuild. Not unbounded
 * either — before sharing, everything died with the session, so an abandoned
 * daemon holding a full LSP stack forever would be a regression.
 */
export const DAEMON_IDLE_GRACE_MS = 10 * 60_000;

/** Register this process as a client of `key`, so the daemon is not reclaimed. */
export function attachClient(key: string, pid = process.pid): void {
  withRegistryLock((registry) => {
    const record = registry[key];
    if (record && !record.stoppingAt) attachClientTo(record, pid);
  });
}

/** In-place attach for callers already holding the lock. */
function attachClientTo(record: DaemonRecord, pid = process.pid): void {
  const clients = new Set((record.clients ?? []).filter(isProcessAlive));
  clients.add(pid);
  record.clients = [...clients];
  record.idleSince = undefined;
}

/**
 * Detach this process. When it was the last live client the daemon is marked
 * idle; reclamation itself is left to {@link reclaimIdleDaemons} so a quick
 * restart can re-attach inside the grace period.
 */
export function detachClient(
  key: string,
  pid = process.pid,
  expected?: DaemonIdentity,
): void {
  try {
    withRegistryLock((registry) => {
      const record = registry[key];
      if (
        !record ||
        record.stoppingAt ||
        !record.clients?.includes(pid) ||
        (expected && !isSameDaemon(record, expected))
      )
        return;

      const clients = (record.clients ?? []).filter(
        (client) => client !== pid && isProcessAlive(client),
      );
      record.clients = clients;
      record.idleSince =
        clients.length === 0 ? new Date().toISOString() : undefined;
    });
  } catch (error) {
    if (
      !(error instanceof SerenaRegistryLockTimeout) &&
      !(error instanceof SerenaRegistryReadError)
    )
      throw error;
  }
}

/**
 * Stop daemons whose clients are all gone and whose grace period has expired,
 * forget registrations whose process already died, and end the language servers
 * such a process left behind.
 *
 * Called by the periodic daemon cleanup task and opportunistically whenever
 * a bridge starts.
 *
 * `nowMs` and `kill` are injectable for tests: the grace period must be
 * steppable, and a test that lets the real `process.kill` fire would have to
 * spawn a live victim process — child handles in a vitest worker are exactly
 * the kind of thing that wedges its teardown on slow CI runners.
 */
export function reclaimIdleDaemons(
  nowMs = Date.now(),
  kill: (pid: number, signal: NodeJS.Signals) => void = (pid, signal) => {
    terminateDaemonTree(pid, process.platform, signal);
  },
  listDaemons: () => RunningDaemon[] = listRunningDaemons,
  /** The acquiring caller handles this key's stop-and-wait under its startup lock. */
  protectedKey?: string,
): DaemonRecord[] {
  omaStateDir();
  // The process scan runs outside the lock: it is the slow part (~tens of ms)
  // and only reads the process table.
  const running = listDaemons();
  // Read before the sweep prunes anything: a record whose daemon already died
  // still pins the legacy registry while one of its clients is alive.
  const legacyIdle = legacySerenaRegistryIsIdle();

  const reclaimedDaemons = withRegistryLock((registry) => {
    const reclaimed: DaemonRecord[] = [];

    adoptUnregisteredDaemons(registry, running, nowMs);

    for (const [key, record] of Object.entries(registry)) {
      if (!isProcessAlive(record.pid)) {
        if (record.stoppingAt) reclaimed.push(record);
        delete registry[key];
        continue;
      }
      if (key === protectedKey || waitingForDaemonExit(record, nowMs)) continue;

      const clients = (record.clients ?? []).filter(isProcessAlive);
      if (clients.length > 0) {
        // Re-attached, or a client died without detaching: either way it is busy.
        if (clients.length !== (record.clients ?? []).length) {
          record.clients = clients;
          record.idleSince = undefined;
        }
        continue;
      }

      // Idle. Start the clock if this is the first time we noticed.
      if (!record.idleSince) {
        record.clients = [];
        record.idleSince = new Date(nowMs).toISOString();
        continue;
      }

      const idleMs = nowMs - Date.parse(record.idleSince);
      if (Number.isNaN(idleMs) || idleMs < DAEMON_IDLE_GRACE_MS) continue;

      // A stale registry PID may have been reused by an unrelated process.
      // A periodic task must verify the current command before signalling it.
      const sameDaemon = running.some((proc) =>
        matchesRunningDaemon(record, proc),
      );
      if (!sameDaemon) continue;

      try {
        kill(record.pid, record.stoppingAt ? "SIGKILL" : "SIGTERM");
        record.stoppingAt = new Date(nowMs).toISOString();
      } catch {
        // A signal can race with exit, or fail while the daemon stays alive.
      }
      if (!isProcessAlive(record.pid)) {
        reclaimed.push(record);
        delete registry[key];
      }
    }

    sweepDaemonLogs(registry, running, nowMs);
    sweepStaleRegistryTempFiles(nowMs);
    removeAbandonedAsks();
    return reclaimed;
  });

  endLeftoverServers(running, kill);
  // Outside the lock: the migration acquires that same legacy registry lock.
  if (legacyIdle) migrateLegacySerenaRegistryIfIdle();
  return reclaimedDaemons;
}

export function daemonGcWatcherPidPath(): string {
  return join(omaStateDir(), "serena-daemon-gc-watcher.pid");
}

/** True when another live GC watcher already holds the watcher PID file. */
export function isDaemonGcWatcherRunning(): boolean {
  try {
    const raw = readFileSync(daemonGcWatcherPidPath(), "utf8").trim();
    const pid = Number.parseInt(raw, 10);
    return isProcessAlive(pid);
  } catch {
    return false;
  }
}

/** True when the registry still tracks at least one live Serena daemon. */
export function hasLiveRegisteredDaemons(): boolean {
  return Object.values(readRegistry()).some((record) =>
    isProcessAlive(record.pid),
  );
}

export interface WatchDaemonGcOptions {
  intervalMs?: number;
  reclaim?: () => DaemonRecord[];
  hasLiveDaemons?: () => boolean;
  sleep?: (ms: number) => Promise<void>;
  maxTicks?: number;
}

/**
 * Fallback idle-daemon cleanup loop for machines where the OS scheduler
 * (Task Scheduler / launchd / systemd) is unavailable.
 *
 * Keeps at most one watcher per state directory and exits automatically as
 * soon as no live shared Serena daemons remain in the registry.
 */
export async function runSerenaDaemonGcWatch(
  opts: WatchDaemonGcOptions = {},
): Promise<number> {
  const pidFile = daemonGcWatcherPidPath();
  if (isDaemonGcWatcherRunning()) return 0;

  mkdirSync(omaStateDir(), { recursive: true });
  writeFileSync(pidFile, `${process.pid}\n`);

  const intervalMs = opts.intervalMs ?? GC_WATCHER_INTERVAL_MS;
  const reclaim = opts.reclaim ?? (() => reclaimIdleDaemons());
  const hasLiveDaemons = opts.hasLiveDaemons ?? hasLiveRegisteredDaemons;
  const sleep =
    opts.sleep ??
    ((ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms)));

  let sweeps = 0;
  try {
    for (;;) {
      reclaim();
      sweeps++;
      if (!hasLiveDaemons()) break;
      if (opts.maxTicks !== undefined && sweeps >= opts.maxTicks) break;
      await sleep(intervalMs);
    }
    return sweeps;
  } finally {
    try {
      const recorded = readFileSync(pidFile, "utf8").trim();
      if (recorded === String(process.pid)) rmSync(pidFile, { force: true });
    } catch {
      // best-effort cleanup
    }
  }
}

/**
 * Bound the per-port daemon logs: empty a live daemon's oversized log and
 * delete logs no daemon owns. A log touched within the grace period may
 * belong to a daemon still starting, before it is registered.
 */
function sweepDaemonLogs(
  registry: DaemonRegistry,
  running: RunningDaemon[],
  nowMs: number,
): void {
  const livePorts = new Set([
    ...Object.values(registry).map((record) => record.port),
    ...running.map((daemon) => daemon.port),
  ]);
  let names: string[];
  try {
    names = readdirSync(omaStateDir());
  } catch {
    return;
  }
  for (const name of names) {
    const match = DAEMON_LOG_PATTERN.exec(name);
    if (!match) continue;
    const file = join(omaStateDir(), name);
    try {
      const stat = statSync(file);
      if (livePorts.has(Number(match[1]))) {
        if (stat.size > DAEMON_LOG_MAX_BYTES) truncateSync(file, 0);
      } else if (nowMs - stat.mtimeMs > DAEMON_IDLE_GRACE_MS) {
        rmSync(file, { force: true });
      }
    } catch {
      // Removed concurrently, or unreadable: leave it for the next sweep.
    }
  }
}
