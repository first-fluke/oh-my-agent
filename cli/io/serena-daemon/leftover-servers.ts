import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { isProcessAlive } from "../../utils/process-alive.js";
import { isRecord } from "../../utils/type-guards.js";
import { omaStateDir } from "./registry.js";

/**
 * Language servers that outlived their daemon.
 *
 * A server normally ends when its daemon's pipe closes. One that hangs does not
 * notice, and nothing in the process table links it to OMA any more. So each
 * daemon writes the processes of its language servers to a file of its own next
 * to the registry (cli/assets/serena/oma_lifecycle.py), and the cleanup sweep
 * ends those that are left once that daemon is gone.
 */
const FILE_PATTERN = /^serena-daemon-\d+\.servers\.json$/;

/** A process id is reused, so it names a process only together with the rest. */
export interface ProcessMark {
  pid: number;
  /** Start time in seconds since 1970. */
  started: number;
  /** Name of the executable; empty for a process that has ended (zombie). */
  name: string;
}

interface ServersFile {
  daemon: ProcessMark;
  port: number;
  servers: ProcessMark[];
}

/** `ps` prints whole seconds, and Linux derives them from the boot time. */
const START_TOLERANCE_SECONDS = 2;
/** From this length on, `ps` may have cut the name off. */
const CUT_NAME_LENGTH = 15;

function isProcessMark(value: unknown): value is ProcessMark {
  return (
    isRecord(value) &&
    Number.isSafeInteger(value.pid) &&
    (value.pid as number) > 1 &&
    typeof value.started === "number" &&
    typeof value.name === "string" &&
    value.name !== ""
  );
}

function readServersFile(file: string): ServersFile | undefined {
  try {
    const value: unknown = JSON.parse(readFileSync(file, "utf8"));
    return isRecord(value) &&
      isProcessMark(value.daemon) &&
      typeof value.port === "number" &&
      Array.isArray(value.servers) &&
      value.servers.every(isProcessMark)
      ? (value as unknown as ServersFile)
      : undefined;
  } catch {
    return undefined;
  }
}

function isSameProcess(recorded: ProcessMark, current: ProcessMark): boolean {
  const [before, now] = [
    recorded.name.toLowerCase(),
    current.name.toLowerCase(),
  ];
  return (
    recorded.pid === current.pid &&
    Math.abs(Math.floor(recorded.started) - current.started) <=
      START_TOLERANCE_SECONDS &&
    (before === now ||
      (now.length >= CUT_NAME_LENGTH && before.startsWith(now)))
  );
}

/** Parse `ps -o pid=,stat=,lstart=,ucomm=` printed in UTC. */
export function parsePosixProcesses(output: string): ProcessMark[] {
  return output.split("\n").flatMap((line) => {
    const [, pid, state, started, name] =
      /^\s*(\d+)\s+(\S+)\s+(\w{3}\s+\w{3}\s+\d+\s+[\d:]+\s+\d{4})\s+(.+?)\s*$/.exec(
        line,
      ) ?? [];
    if (!pid || !state || !started || !name) return [];
    return [
      {
        pid: Number(pid),
        started: Date.parse(`${started} UTC`) / 1000,
        name: state.startsWith("Z") ? "" : name,
      },
    ];
  });
}

/** Parse `<pid> <start in seconds since 1970> <image name>` rows. */
export function parseWindowsProcesses(output: string): ProcessMark[] {
  return output.split(/\r?\n/).flatMap((line) => {
    const [, pid, started, name] =
      /^\s*(\d+)\s+(\d+)\s+(.+?)\s*$/.exec(line) ?? [];
    if (!pid || !started || !name) return [];
    return [{ pid: Number(pid), started: Number(started), name }];
  });
}

/** Look up living processes by id. Empty when the system does not tell. */
export function lookUpProcesses(pids: number[]): ProcessMark[] {
  if (process.platform === "win32") {
    const filter = pids.map((pid) => `ProcessId = ${pid}`).join(" OR ");
    const { stdout } = spawnSync(
      "powershell.exe",
      [
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        `Get-CimInstance Win32_Process -Filter '${filter}' | ForEach-Object { '{0} {1} {2}' -f $_.ProcessId, ([DateTimeOffset]$_.CreationDate).ToUnixTimeSeconds(), $_.Name }`,
      ],
      { encoding: "utf8", timeout: 15_000, windowsHide: true },
    );
    return parseWindowsProcesses(stdout ?? "");
  }
  const { stdout } = spawnSync(
    "ps",
    ["-o", "pid=,stat=,lstart=,ucomm=", "-p", pids.join(",")],
    {
      encoding: "utf8",
      timeout: 5_000,
      env: { ...process.env, LC_ALL: "C", TZ: "UTC0" },
    },
  );
  return parsePosixProcesses(stdout ?? "");
}

/**
 * End the language servers of daemons that are gone. Returns what was ended.
 *
 * Costs one directory listing while every daemon runs or left nothing. Only
 * when a daemon is gone and one of its ids is still in use are those ids
 * looked up. An answer that does not cover the daemon changes nothing.
 */
export function endLeftoverServers(
  running: { port: number }[],
  kill: (pid: number, signal: NodeJS.Signals) => void,
  lookUp: (pids: number[]) => ProcessMark[] = lookUpProcesses,
): ProcessMark[] {
  let names: string[];
  try {
    names = readdirSync(omaStateDir());
  } catch {
    return [];
  }
  const ended: ProcessMark[] = [];
  for (const name of names.filter((entry) => FILE_PATTERN.test(entry))) {
    const file = join(omaStateDir(), name);
    const record = readServersFile(file);
    if (!record) continue;
    const { daemon, port, servers } = record;
    const daemonIdInUse = isProcessAlive(daemon.pid);
    if (daemonIdInUse && running.some((other) => other.port === port)) continue;

    const inUse = servers.filter(({ pid }) => isProcessAlive(pid));
    if (inUse.length > 0) {
      const current = lookUp(
        [...inUse, ...(daemonIdInUse ? [daemon] : [])].map(({ pid }) => pid),
      );
      const holder = current.find(({ pid }) => pid === daemon.pid);
      if (current.length === 0 || (daemonIdInUse && !holder)) continue;
      if (holder && isSameProcess(daemon, holder)) continue;

      const left = inUse.filter((server) =>
        current.some((other) => isSameProcess(server, other)),
      );
      for (const server of left) {
        try {
          // It did not react to its closed pipe, so it is not asked politely.
          kill(server.pid, "SIGKILL");
          ended.push(server);
        } catch {
          // Ended together with one killed before, or not ours to signal.
        }
      }
      // The next sweep sees whether they are gone, and removes the file.
      if (left.length > 0) continue;
    } else if (daemonIdInUse) {
      continue;
    }
    rmSync(file, { force: true });
  }
  return ended;
}
