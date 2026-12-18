import { existsSync } from "node:fs";
import { isAbsolute, win32 } from "node:path";
import {
  executableSearchDirs,
  findExecutable,
} from "../../utils/find-executable.js";
import { resolveOmaInvocation } from "../../utils/oma-invocation.js";
import { isTransientPath } from "../../utils/persistent-path.js";
import { resolveStableNode } from "../../utils/stable-node.js";

export type ScheduleInvocation = ReturnType<typeof resolveOmaInvocation>;

/** Swap a per-patch Node path (mise/nvm/scoop/…) for its stable entry. */
export function stabilizeLauncher(command: string): string {
  return command === "oma" ? command : resolveStableNode(command).command;
}

function absolute(value: string): boolean {
  return isAbsolute(value) || win32.isAbsolute(value);
}

function installedOma(): string | undefined {
  for (const dir of executableSearchDirs()) {
    const candidate = findExecutable("oma", {
      env: { PATH: dir, PATHEXT: process.env.PATHEXT },
    });
    if (candidate && absolute(candidate) && !isTransientPath(candidate))
      return candidate;
  }
  return undefined;
}

function stable(invocation: ScheduleInvocation): boolean {
  return [invocation.command, ...invocation.prefixArgs].every(
    (arg) => absolute(arg) && !isTransientPath(arg),
  );
}

/** Retain an existing stable launcher when this CLI is running from a cache. */
export function resolveScheduleInvocation(
  registered?: readonly string[] | null,
): ScheduleInvocation | null {
  const current = resolveOmaInvocation();
  if (stable(current))
    return { ...current, command: stabilizeLauncher(current.command) };
  if (
    current.command === "oma" &&
    /(?:^|[\\/])oma(?:\.exe)?$/.test(process.execPath) &&
    !isTransientPath(process.execPath)
  )
    return { command: process.execPath, prefixArgs: [] };
  if (registered) {
    const commandIndex = registered.findIndex(
      (arg) => arg === "schedule" || arg === "schedule:run",
    );
    if (commandIndex > 0) {
      const existing = {
        command: registered[0] ?? "",
        prefixArgs: registered.slice(1, commandIndex),
      };
      if (
        stable(existing) &&
        findExecutable(existing.command) &&
        existing.prefixArgs.every((arg) => existsSync(arg))
      )
        return { ...existing, command: stabilizeLauncher(existing.command) };
    }
  }
  const command = installedOma();
  return command ? { command, prefixArgs: [] } : null;
}

/** Adapters must validate before writing files, bootout, or /Create /F. */
export function persistentScheduleCommand(command: string[]): string[] | null {
  if (command[0] === "oma") {
    const executable = installedOma();
    return executable ? [executable, ...command.slice(1)] : null;
  }
  const index = command.findIndex(
    (arg) => arg === "schedule" || arg === "schedule:run",
  );
  const launcher = index > 0 ? command.slice(0, index) : command.slice(0, 1);
  if (
    launcher.length === 0 ||
    !launcher.every((arg) => absolute(arg) && !isTransientPath(arg))
  )
    return null;
  const [first = "", ...rest] = command;
  return [stabilizeLauncher(first), ...rest];
}
