import { type ChildProcess, spawn } from "node:child_process";
import { dirname, resolve } from "node:path";
import { resolveOmaInvocation } from "../utils/oma-invocation.js";
import { stabilizeLaunch, stablePathEntries } from "../utils/stable-node.js";

/**
 * Absolute argv that re-runs the oma currently executing: the runtime binary
 * plus its entry script.
 *
 * Background services must not resolve bare `oma` through their own PATH: a
 * service PATH has no version-manager shims (mise, nvm, …), so it can land on
 * a stale global install. The entry is made absolute because a service runs
 * from another working directory. Installers re-render on each run, so a
 * moved or upgraded install is repointed the next time oma installs the
 * service.
 */
export function currentOmaInvocation(
  execPath: string = process.execPath,
  script: string | undefined = process.argv[1],
): string[] {
  // Never persist a per-patch Node or OMA folder: it vanishes on the next
  // upgrade. Prefer the stable `oma` bin (shims, volta bin) over node + script.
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

/** Service PATH with the pinned runtime's directory first. */
export function pinnedServicePath(
  invocation: readonly string[],
  fallbackPath: string,
): string {
  const [bin] = invocation;
  if (!bin || bin === "oma") return fallbackPath;
  return [...stablePathEntries(dirname(bin)), fallbackPath].join(":");
}

export function escapeXml(value: string): string {
  return value
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

/** launchd `ProgramArguments` entries for the invocation plus `args`. */
export function launchdProgramArguments(
  invocation: readonly string[],
  args: readonly string[],
): string {
  return [...invocation, ...args]
    .map((arg) => `<string>${escapeXml(arg)}</string>`)
    .join("");
}

/** systemd `ExecStart` value; every word is quoted so paths may hold spaces. */
export function systemdExecStart(
  invocation: readonly string[],
  args: readonly string[],
): string {
  const words = [...invocation, ...args].map(
    (arg) =>
      `"${arg.replace(/\\/g, "\\\\").replace(/"/g, '\\"').replace(/%/g, "%%").replace(/\$/g, "$$$$")}"`,
  );
  // A bare `oma` fallback still needs a PATH lookup, which ExecStart lacks.
  return invocation[0] === "oma"
    ? `/usr/bin/env ${words.join(" ")}`
    : words.join(" ");
}

/**
 * Run a console program without a window. Task Scheduler starts tasks on the
 * user's desktop, where `oma.cmd` or `node.exe` opens a terminal every time.
 * The task's last result is then always 0, whatever the program returned.
 */
export const WINDOWS_NO_CONSOLE = ["conhost.exe", "--headless"] as const;

/** Windows Task Scheduler `<Command>` / `<Arguments>` pair, without a window. */
export function windowsTaskExec(
  invocation: readonly string[],
  args: readonly string[],
): { command: string; arguments: string } {
  const [conhost, ...options] = WINDOWS_NO_CONSOLE;
  const [command = "oma", ...rest] = invocation;
  return {
    command: conhost,
    arguments: escapeXml(
      [
        ...options,
        ...[command, ...rest].map((arg) => `"${arg}"`),
        ...args.map((arg) =>
          /[\s"]/.test(arg)
            ? `"${arg.replace(/(\\*)"/g, '$1$1\\"').replace(/(\\+)$/, "$1$1")}"`
            : arg,
        ),
      ].join(" "),
    ),
  };
}
