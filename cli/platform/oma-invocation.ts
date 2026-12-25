import { type ChildProcess, spawn } from "node:child_process";
import { resolve } from "node:path";
import { resolveOmaInvocation } from "../utils/oma-invocation.js";
import { stabilizeLaunch } from "../utils/stable-node.js";

/**
 * Absolute argv that re-runs the oma currently executing: the runtime binary
 * plus its entry script, for a process with another working directory.
 */
export function currentOmaInvocation(
  execPath: string = process.execPath,
  script: string | undefined = process.argv[1],
): string[] {
  // A per-patch Node or OMA folder vanishes with an upgrade. Prefer the
  // stable `oma` bin (shims, volta bin) over node + script.
  const { command, prefixArgs } = stabilizeLaunch(
    resolveOmaInvocation(execPath, script),
  );
  return [command, ...prefixArgs.map((arg) => resolve(arg))];
}

/**
 * Start `oma <args>` in a process that can outlive this one. It runs the
 * installed oma, which can be newer than this process after an update.
 */
export function startOmaDetached(
  args: readonly string[],
  cwd: string,
  invocation: readonly string[] = currentOmaInvocation(),
): ChildProcess {
  const [command = "oma", ...rest] = [...invocation, ...args];
  const options = {
    cwd,
    detached: true,
    stdio: "ignore",
    windowsHide: true,
  } as const;
  // npm installs `oma.cmd` on Windows. Node throws "spawn EINVAL" for a `.cmd`
  // unless a shell starts it.
  if (process.platform === "win32" && !/\.exe$/i.test(command)) {
    const line = [command, ...rest].map((word) => `"${word}"`).join(" ");
    return spawn(line, { ...options, shell: true });
  }
  return spawn(command, rest, options);
}

/**
 * Run a console program without a window. Task Scheduler starts tasks on the
 * user's desktop, where `oma.cmd` or `node.exe` opens a terminal every time.
 * The task's last result is then always 0, whatever the program returned.
 */
export const WINDOWS_NO_CONSOLE = ["conhost.exe", "--headless"] as const;
