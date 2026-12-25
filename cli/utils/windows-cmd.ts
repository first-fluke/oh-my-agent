import path from "node:path";
import { findExecutable } from "./find-executable.js";

/** Characters special to cmd.exe when parsing command lines and batch `%*`. */
const CMD_META_RE = /([()\][%!^"`<>&|;,=*?\t ])/g;
const BATCH_EXT_RE = /\.(?:cmd|bat)$/i;

export interface PreparedCommand {
  command: string;
  args: string[];
  windowsVerbatimArguments?: boolean;
}

export interface PrepareCommandOptions {
  cwd?: string;
  env?: NodeJS.ProcessEnv;
  platform?: NodeJS.Platform;
}

/**
 * Quote and escape one argument for a `.cmd`/`.bat` file started through
 * `cmd.exe /d /s /c`.
 *
 * The argument passes through three parsers in sequence:
 *   1. `cmd.exe /d /s /c` (consumes the first layer of `^` escapes),
 *   2. the batch file's `%*` expansion (consumes the second layer of `^`),
 *   3. the target program's `CommandLineToArgvW` (consumes `"` and `\"`).
 */
export function escapeCmdBatchArg(arg: string): string {
  if (/[\r\n\0]/.test(arg)) {
    throw new Error(
      "Arguments passed to a Windows .cmd/.bat script cannot contain CR, LF, or NUL",
    );
  }
  const quoted = `"${arg
    .replace(/(\\*)"/g, '$1$1\\"')
    .replace(/(\\*)$/, "$1$1")}"`;
  return quoted.replace(CMD_META_RE, "^$1").replace(CMD_META_RE, "^$1");
}

function resolveWindowsExecutable(
  command: string,
  cwd: string | undefined,
  env: NodeJS.ProcessEnv,
): string {
  const hasDirectory = command.includes("/") || command.includes("\\");
  const probe =
    hasDirectory && cwd && !path.win32.isAbsolute(command)
      ? path.resolve(cwd, command)
      : command;
  return findExecutable(probe, { env, platform: "win32" }) ?? command;
}

/**
 * Prepare `(command, args)` for `execFileSync` / `spawnSync` (`shell: false`).
 *
 * On Windows (Node 20.12.2+), spawning a `.cmd`/`.bat` npm shim directly with
 * `shell: false` fails with `ENOENT`/`EINVAL`. Resolve the executable via
 * `findExecutable` and, when it is a `.cmd`/`.bat` script, wrap it in
 * `cmd.exe /d /s /c` with `windowsVerbatimArguments: true` and double-escaped
 * arguments. Native `.exe` binaries and POSIX commands are returned unchanged.
 */
export function prepareCommand(
  command: string,
  args: readonly string[],
  options: PrepareCommandOptions = {},
): PreparedCommand {
  const platform = options.platform ?? process.platform;
  if (platform !== "win32") return { command, args: [...args] };

  const env = options.env ?? process.env;
  const resolved = resolveWindowsExecutable(command, options.cwd, env);
  if (!BATCH_EXT_RE.test(resolved)) {
    return { command: resolved, args: [...args] };
  }
  if (/["\r\n\0]/.test(resolved)) {
    throw new Error(
      `Cannot invoke Windows batch script with unsafe path: ${resolved}`,
    );
  }
  const cmdLine = [`"${resolved}"`, ...args.map(escapeCmdBatchArg)].join(" ");
  const comspec = env.ComSpec || env.COMSPEC || "cmd.exe";
  return {
    command: comspec,
    args: ["/d", "/s", "/c", `"${cmdLine}"`],
    windowsVerbatimArguments: true,
  };
}
