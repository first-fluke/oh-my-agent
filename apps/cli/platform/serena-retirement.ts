import { spawnSync } from "node:child_process";
import {
  existsSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { setTimeout } from "node:timers/promises";
import { listProcesses } from "../io/process-list.js";
import { restoreSerena } from "../io/serena-adapter.js";
import { foreignHomeReason } from "../utils/account-home.js";
import { omaPaths } from "../utils/oma-home.js";
import { isProcessAlive } from "../utils/process-alive.js";
import { isRecord } from "../utils/type-guards.js";

/**
 * Up to version 28 OMA ran Serena: a server for each project that all sessions
 * shared, and timers that ended the unused ones. This takes them away.
 */

const stateFolder = () => omaPaths().serena;
/** Before OMA had a home of its own. Other things lie here, too. */
const olderStateFolder = () => join(homedir(), ".config", "oma");

/** The servers that still run, by the lists of the releases that started them. */
function runningServers() {
  return [stateFolder(), olderStateFolder()].flatMap((folder) => {
    let records: unknown;
    try {
      records = JSON.parse(
        readFileSync(join(folder, "serena-daemons.json"), "utf8"),
      );
    } catch {
      return [];
    }
    return Object.values(isRecord(records) ? records : {}).flatMap((record) => {
      if (!isRecord(record) || !isProcessAlive(record.pid)) return [];
      const { pid, port, clients } = record;
      // The processes of the sessions that use it.
      const used = Array.isArray(clients) && clients.some(isProcessAlive);
      return [{ pid: Number(pid), port: Number(port), used }];
    });
  });
}

const isUsed = () => runningServers().some(({ used }) => used);

const rest = (ms: number) =>
  Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);

/** Reaches the whole group where the server leads one, as OMA started it. */
function signal(pid: number, name: "SIGTERM" | "SIGKILL"): void {
  for (const target of [-pid, pid])
    try {
      process.kill(target, name);
      return;
    } catch {
      // No such group, or it is gone.
    }
}

function endServer(pid: number, port: number): void {
  // Another process can have got the number since.
  const isServer = new RegExp(
    `^\\s*${pid}\\s.*serena\\S*\\s+start-mcp-server\\b.*--port\\s+${port}\\b`,
    "m",
  );
  if (!isServer.test(listProcesses())) return;
  if (process.platform === "win32") {
    // The number is that of `serena.exe`, which started the server.
    spawnSync("taskkill", ["/PID", String(pid), "/T", "/F"], {
      timeout: 10_000,
      windowsHide: true,
    });
  } else {
    // Serena ends its language servers first.
    signal(pid, "SIGTERM");
    for (let i = 0; i < 50 && isProcessAlive(pid); i++) rest(100);
    if (isProcessAlive(pid)) signal(pid, "SIGKILL");
  }
  for (let i = 0; i < 20 && isProcessAlive(pid); i++) rest(100);
  if (isProcessAlive(pid))
    throw new Error(`Serena's server (process ${pid}) does not end`);
}

/** What the timers are called in launchd, systemd and the Task Scheduler. */
const TIMERS = [
  {
    label: "dev.oma.serena-reaper",
    unit: "oma-serena-reaper",
    task: "OMA Serena Reaper",
  },
  {
    label: "dev.oma.serena-daemon-gc",
    unit: "oma-serena-daemon-gc",
    task: "OMA Serena Daemon GC",
  },
];

/** From another home folder this would reach the timer of the account. */
function run(command: string, ...args: string[]): void {
  if (foreignHomeReason()) return;
  spawnSync(command, args, {
    stdio: "ignore",
    timeout: 10_000,
    windowsHide: true,
  });
}

/** The timers for Serena that are set up on this computer. */
export function serenaTimers(): { path: string; remove: () => void }[] {
  const { platform } = process;
  return TIMERS.flatMap(({ label, unit, task }) => {
    const path = join(
      homedir(),
      ...(platform === "darwin"
        ? ["Library", "LaunchAgents", `${label}.plist`]
        : platform === "win32"
          ? [".serena", `${unit}.task.xml`]
          : [".config", "systemd", "user", `${unit}.timer`]),
    );
    if (!existsSync(path)) return [];
    const remove = () => {
      // systemd reads in the file what it has to undo.
      if (platform === "linux")
        run("systemctl", "--user", "disable", "--now", `${unit}.timer`);
      rmSync(path, { force: true });
      rmSync(path.replace(/\.timer$/, ".service"), { force: true });
      // launchd ends the timer's process, too. That can be this one.
      if (platform === "darwin")
        run("launchctl", "bootout", `gui/${process.getuid?.()}/${label}`);
      if (platform === "win32") run("schtasks", "/delete", "/tn", task, "/f");
    };
    return [{ path, remove }];
  });
}

/**
 * Take away what OMA set up on this computer for Serena, and say what that was.
 *
 * A session from before the switch can still use one of OMA's servers. Then
 * nothing happens yet: a timer calls this again every five minutes. Serena
 * itself, its contexts and all `.serena/` folders stay.
 */
export function retireSerena(): string[] {
  if (isUsed()) return [];
  for (const { pid, port } of runningServers()) endServer(pid, port);
  const done = restoreSerena();
  rmSync(stateFolder(), { recursive: true, force: true, maxRetries: 5 });
  const older = olderStateFolder();
  if (existsSync(older))
    for (const name of readdirSync(older))
      if (/^\.?serena-/.test(name))
        rmSync(join(older, name), { recursive: true, force: true });
  // Last, because a timer that calls this ends with it.
  const timers = serenaTimers();
  for (const { remove } of timers) remove();
  if (timers.length > 0) done.push("removed OMA's timers for Serena");
  return done;
}

/**
 * Wait until no session uses Serena. Older releases start this where the system
 * has no timers, unless the file names a process that already waits.
 */
export async function untilSerenaIsUnused(): Promise<void> {
  while (isUsed()) {
    if (existsSync(stateFolder()))
      writeFileSync(
        join(stateFolder(), "serena-daemon-gc-watcher.pid"),
        `${process.pid}\n`,
      );
    await setTimeout(5 * 60_000);
  }
}
