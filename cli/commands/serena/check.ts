import { spawn } from "node:child_process";
import { chmodSync, mkdirSync, realpathSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { projectDart } from "../../io/dart-sdk.js";
import { SERENA_ASSETS } from "../../io/serena-adapter.js";
import { validateSerenaConfigs } from "../../io/serena-config.js";
import {
  daemonKey,
  detachClient,
  ensureSerenaDaemon,
  resolveProjectRoot,
} from "../../io/serena-daemon.js";
import { prepareSerenaRuntime } from "../../io/serena-managed-runtime.js";
import { scheduleSerenaDaemonCleanup } from "../../platform/serena-daemon-gc-service.js";
import { serenaTransportMode } from "../../utils/config.js";
import { toPosixPath } from "../../utils/fs-utils.js";
import { loadProviders } from "../../utils/providers.js";
import { stabilizeLaunch } from "../../utils/stable-node.js";
import { checkDartPackage } from "./dart-package.js";

export interface DartCheckOptions {
  project: string;
  dartSdk?: string;
  timeout: string;
  staged?: boolean;
}

export async function checkDart(options: DartCheckOptions): Promise<number> {
  const root = realpathSync(resolveProjectRoot(process.cwd()));
  const key = daemonKey(root, "oma", "repl");
  let attached = false;
  try {
    const omaCode = loadProviders(root).code_intelligence === "oma-code";
    if (!omaCode && serenaTransportMode(root) !== "bridge")
      throw new Error(
        "oma serena check requires serena.mode: bridge to reuse the shared server",
      );
    const seconds = Number(options.timeout);
    if (!Number.isInteger(seconds) || seconds < 1 || seconds > 120)
      throw new Error("--timeout must be between 1 and 120");
    const project =
      relative(root, realpathSync(resolve(root, options.project))) || ".";
    if (
      project === ".." ||
      project.startsWith("../") ||
      project.startsWith("..\\")
    )
      throw new Error("--project must be inside the repository");
    if (omaCode) {
      const dart = options.dartSdk
        ? realpathSync(options.dartSdk)
        : projectDart(root);
      if (!dart)
        throw new Error(
          "A project Dart SDK is required for package checks; configure mise or dart_executable",
        );
      return await checkDartPackage({
        root,
        folder: toPosixPath(project),
        dart,
        seconds,
        staged: options.staged,
      });
    }
    validateSerenaConfigs(root);
    const runtime = prepareSerenaRuntime(root, true);
    // The patch is in place, but upstream renamed something it needs: fail
    // closed with the recorded reason instead of a missing-tool error.
    const disabled = runtime.adapter.disabled?.find(
      (entry) => entry.part === "dart",
    );
    if (disabled)
      throw new Error(`OMA Dart adapter disabled: ${disabled.reason}`);
    const sdk = options.dartSdk ? realpathSync(options.dartSdk) : runtime.sdk;
    if (!sdk || sdk !== runtime.sdk)
      throw new Error("--dart-sdk differs from the configured Serena SDK");
    const python = runtime.adapter.python;
    if (!python) throw new Error("Serena's Python interpreter is unavailable");
    // Idle cleanup must also cover a daemon that starts after this check times out.
    scheduleSerenaDaemonCleanup();
    const daemon = await ensureSerenaDaemon({
      root,
      context: "oma",
      agentInterface: "repl",
      runtimeRevision: runtime.runtimeRevision,
      timeoutMs: seconds * 1000,
    });
    if (!daemon)
      throw new Error("Shared Serena is unavailable; run oma doctor");
    attached = true;
    const args = [
      join(SERENA_ASSETS, "dart_check.py"),
      "--root",
      root,
      "--url",
      daemon.url,
      "--project",
      project,
      "--dart-sdk",
      sdk,
      "--timeout",
      String(seconds),
      ...(options.staged ? ["--staged"] : []),
    ];
    return await new Promise<number>((resolveResult, reject) => {
      const child = spawn(python, args, {
        cwd: root,
        stdio: "inherit",
      });
      const timer = setTimeout(
        () => child.kill("SIGKILL"),
        (seconds + 5) * 1000,
      );
      child.once("error", (error) => {
        clearTimeout(timer);
        reject(error);
      });
      child.once("exit", (code) => {
        clearTimeout(timer);
        resolveResult(code === 0 || code === 1 ? code : 2);
      });
    });
  } catch (error) {
    console.error(
      `Serena Dart check incomplete: ${error instanceof Error ? error.message : error}`,
    );
    return 2;
  } finally {
    if (attached) detachClient(key);
  }
}

/**
 * Migrate existing hooks to the managed CLI without building a local bundle.
 *
 * Windows gets two files, as npm does for its commands: Git Bash, which runs
 * git hooks, starts the shell script; cmd.exe and PowerShell need the `.cmd`.
 */
export function installDartCheckLauncher(
  path = join(homedir(), ".local/bin/oma-dart-check"),
  runtime = process.execPath,
  entrypoint = process.argv[1],
  platform: NodeJS.Platform = process.platform,
): string {
  if (!entrypoint) throw new Error("OMA entrypoint was not found");
  const quote = (value: string) => `'${value.replaceAll("'", "'\\''")}'`;
  // The launcher outlives this process: never bake a per-patch Node or OMA path.
  const launch = stabilizeLaunch({
    command: runtime,
    prefixArgs: [realpathSync(entrypoint)],
  });
  const words = [launch.command, ...launch.prefixArgs];
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(
    path,
    `#!/bin/sh\nexec ${words.map(quote).join(" ")} serena check "$@"\n`,
  );
  chmodSync(path, 0o755);
  if (platform === "win32") {
    // cmd.exe reads the file in its own code page, so a home folder with other
    // characters must not be spelled out.
    const home = `${homedir()}\\`;
    const quoteCmd = (value: string) => {
      const inHome = value.startsWith(home);
      const rest = (inHome ? value.slice(home.length) : value).replaceAll(
        "%",
        "%%",
      );
      return `"${inHome ? "%USERPROFILE%\\" : ""}${rest}"`;
    };
    writeFileSync(
      `${path}.cmd`,
      `@${words.map(quoteCmd).join(" ")} serena check %*\r\n`,
    );
  }
  return path;
}
