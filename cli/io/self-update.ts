import { execFileSync, execSync, spawn } from "node:child_process";
import { existsSync, realpathSync } from "node:fs";
import { join, resolve } from "node:path";
import process from "node:process";
import pc from "picocolors";
import { toPosixPath } from "../utils/fs-utils.js";
import { http } from "./http.js";

export const PACKAGE_NAME = "oh-my-agent";
const VERSION_RE = /^(\d+)\.(\d+)\.(\d+)(?:-[\w.-]+)?(?:\+[\w.-]+)?$/;
const PROBE_OPTIONS = {
  encoding: "utf8",
  stdio: "pipe",
  timeout: 5_000,
} as const;

export type PackageManager =
  | "npm"
  | "yarn"
  | "pnpm"
  | "pnpx"
  | "bun"
  | "bunx"
  | "homebrew"
  | "npx"
  | "binary"
  | "unknown";

export interface InstallationInfo {
  packageManager: PackageManager;
  updateCommand?: string;
  updateMessage?: string;
  npmPrefix?: string;
}

/** Path parts of a package manager's one-off run, which nothing upgrades. */
const ONE_OFF_RUNS: readonly [PackageManager, ...string[]][] = [
  ["npx", "/.npm/_npx", "/npm/_npx"],
  ["pnpx", "/.pnpm/_pnpx", "/.cache/pnpm/dlx"],
  ["bunx", "/.bun/install/cache"],
];

/** Package manager, its global install command, and the paths it installs to. */
const GLOBAL_INSTALLS: readonly [PackageManager, string, ...string[]][] = [
  ["pnpm", "pnpm add -g", "/.pnpm/global", "/.local/share/pnpm"],
  ["yarn", "yarn global add", "/.yarn/global"],
  ["bun", "bun add -g", "/.bun/install/global"],
];

function isHomebrewInstall(realPath: string): boolean {
  if (process.platform !== "darwin") return false;
  try {
    const prefix = execSync(`brew --prefix ${PACKAGE_NAME}`, {
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
    }).trim();
    return (
      prefix !== "" && realPath.startsWith(toPosixPath(realpathSync(prefix)))
    );
  } catch {
    // brew not installed, or oh-my-agent not installed via brew
    return false;
  }
}

/** Prefix of the npm installation that owns `realPath`, when it is global. */
function npmGlobalPrefix(realPath: string): string | undefined {
  const onWindows = process.platform === "win32";
  const index = realPath.lastIndexOf(
    `${onWindows ? "" : "/lib"}/node_modules/${PACKAGE_NAME}/`,
  );
  // mise owns its versioned npm packages. A global install under a mise-managed
  // Node runtime still belongs to npm and uses that Node installation's prefix.
  if (index === -1 || realPath.includes(`/installs/npm-${PACKAGE_NAME}/`))
    return undefined;
  const prefix = resolve(realPath.slice(0, index + 1));
  // Windows puts global and project packages in node_modules; only the global
  // install has its npm command shim beside that directory.
  return !onWindows ||
    ["oma.cmd", `${PACKAGE_NAME}.cmd`].some((name) =>
      existsSync(join(prefix, name)),
    )
    ? prefix
    : undefined;
}

/**
 * Detect how oh-my-agent was installed by inspecting the realpath of argv[1].
 * Returns the package manager and the command used to upgrade it.
 */
export function getInstallationInfo(
  argvPath = process.argv[1],
  targetVersion = "latest",
): InstallationInfo {
  if (!argvPath) return { packageManager: "unknown" };
  if (process.env.IS_BINARY === "true") {
    return {
      packageManager: "binary",
      updateMessage:
        "Running as a standalone binary. Download the latest release from GitHub.",
    };
  }
  let realPath: string;
  try {
    realPath = toPosixPath(realpathSync(argvPath));
  } catch {
    return { packageManager: "unknown" };
  }
  const under = (paths: string[]) =>
    paths.some((path) => realPath.includes(path));

  for (const [packageManager, ...paths] of ONE_OFF_RUNS)
    if (under(paths))
      return {
        packageManager,
        updateMessage: `Running via ${packageManager}, auto-update not applicable.`,
      };
  if (isHomebrewInstall(realPath))
    return {
      packageManager: "homebrew",
      updateCommand: `brew upgrade ${PACKAGE_NAME}`,
    };

  const target = `${PACKAGE_NAME}@${VERSION_RE.test(targetVersion) ? targetVersion : "latest"}`;
  for (const [packageManager, command, ...paths] of GLOBAL_INSTALLS)
    if (under(paths))
      return { packageManager, updateCommand: `${command} ${target}` };
  const npmPrefix = npmGlobalPrefix(realPath);
  if (npmPrefix)
    return {
      packageManager: "npm",
      updateCommand: `npm install -g ${target}`,
      npmPrefix,
    };

  // Nothing matched: a source checkout, an `npm link` target, or a
  // version-manager shim. Guessing a package manager here is how a second
  // global copy lands in a prefix that PATH resolves before the working one —
  // an upgrade must not install anything the user did not ask for.
  return {
    packageManager: "unknown",
    updateMessage:
      "Cannot tell how this copy was installed; update it with the command you used to install it.",
  };
}

/**
 * Compare two semver strings (X.Y.Z, ignoring prerelease/build metadata).
 * Returns true when `latest` is strictly greater than `current`.
 */
export function isOutdated(current: string, latest: string): boolean {
  const a = current.match(VERSION_RE);
  const b = latest.match(VERSION_RE);
  if (!a || !b) return false;
  for (let i = 1; i <= 3; i++) {
    const ai = Number(a[i]);
    const bi = Number(b[i]);
    if (ai < bi) return true;
    if (ai > bi) return false;
  }
  return false;
}

/**
 * Fetch the latest version from npm registry. Returns null on any failure
 * (network, parse, timeout) so callers can fail open.
 */
export async function fetchLatestVersion(
  packageName: string = PACKAGE_NAME,
  timeoutMs = 2000,
): Promise<string | null> {
  try {
    const res = await http.get<{ version?: string }>(
      `https://registry.npmjs.org/${packageName}/latest`,
      { timeout: timeoutMs },
    );
    const version = res.data?.version;
    return typeof version === "string" && VERSION_RE.test(version)
      ? version
      : null;
  } catch {
    return null;
  }
}

export interface SelfUpdateResult {
  /** True when the package manager was launched. See reason for failures. */
  triggered: boolean;
  /** Latest version reported by registry, when known. */
  latest?: string;
  /** Why the CLI update was skipped or could not be verified. */
  reason?:
    | "disabled"
    | "skipped-env"
    | "fetch-failed"
    | "up-to-date"
    | "non-upgradable"
    | "spawn-failed"
    | "update-failed"
    | "verification-failed"
    | "path-conflict";
}

export interface SelfUpdateOptions {
  currentVersion: string;
  /** Set false to honor user opt-out via config. */
  enabled: boolean;
  /** Called when starting the package manager. */
  onSpawnStart?: (msg: string) => void;
  /** Reports the verified version or a problem that needs attention. */
  onNotice?: (msg: string) => void;
}

function readVersion(run: () => string): string | undefined {
  try {
    const version = run().trim();
    if (VERSION_RE.test(version)) return version;
  } catch {
    // A launcher can exist and still fail to run.
  }
  return undefined;
}

function checkPathVersion(
  latest: string,
  onNotice: SelfUpdateOptions["onNotice"],
): boolean {
  let path: string;
  try {
    const locate =
      process.platform === "win32" ? "where.exe oma" : "command -v oma";
    path = execSync(locate, PROBE_OPTIONS).trim().split(/\r?\n/, 1)[0] ?? "";
    if (!path) return true;
  } catch {
    // An explicit invocation can work without an oma launcher on PATH.
    return true;
  }

  const version = readVersion(() => execSync("oma --version", PROBE_OPTIONS));
  if (version && !isOutdated(version, latest)) return true;

  onNotice?.(
    pc.yellow(
      `PATH selects ${path} (${version ?? "version check failed"}). Expected oma ${latest} or newer. Update that installation or put the intended oma first on PATH.`,
    ),
  );
  return false;
}

/** The environment that makes npm write to the prefix the CLI runs from. */
function npmEnvironment(prefix: string): NodeJS.ProcessEnv {
  return {
    ...Object.fromEntries(
      Object.entries(process.env).filter(
        ([key]) => key.toLowerCase() !== "npm_config_prefix",
      ),
    ),
    npm_config_prefix: prefix,
  };
}

/** Upgrade the invoking installation, then check what the next run will use. */
export async function maybeSelfUpdate(
  opts: SelfUpdateOptions,
): Promise<SelfUpdateResult> {
  if (!opts.enabled) return { triggered: false, reason: "disabled" };
  if (
    process.env.OMA_SKIP_VERSION_CHECK === "1" ||
    process.env.NODE_ENV === "development"
  )
    return { triggered: false, reason: "skipped-env" };

  const latest = await fetchLatestVersion();
  let triggered = false;
  const stop = (
    reason: SelfUpdateResult["reason"],
    notice?: string,
  ): SelfUpdateResult => {
    if (notice) opts.onNotice?.(pc.yellow(notice));
    return { triggered, reason, ...(latest ? { latest } : {}) };
  };
  if (!latest)
    return stop(
      "fetch-failed",
      "Could not check the published CLI version in the npm registry.",
    );
  if (!isOutdated(opts.currentVersion, latest)) {
    const expected = isOutdated(latest, opts.currentVersion)
      ? opts.currentVersion
      : latest;
    return stop(
      checkPathVersion(expected, opts.onNotice)
        ? "up-to-date"
        : "path-conflict",
    );
  }

  // Pin the version that passed the registry check. Resolving `@latest` again
  // in the package manager can hit a stale dist-tag cache immediately after a
  // release and silently reinstall the old version.
  const cliPath = process.argv[1];
  const info = getInstallationInfo(cliPath, latest);
  const command = info.updateCommand;
  if (!cliPath || !command) {
    opts.onNotice?.(
      pc.yellow(
        `global oh-my-agent ${opts.currentVersion} → ${latest} available. ${info.updateMessage ?? "Update manually."}`,
      ),
    );
    return stop(
      checkPathVersion(latest, opts.onNotice)
        ? "non-upgradable"
        : "path-conflict",
    );
  }

  opts.onSpawnStart?.(
    pc.cyan(
      `Updating oh-my-agent ${opts.currentVersion} to ${latest} via ${info.packageManager}.`,
    ),
  );
  let exitCode: number | null;
  try {
    exitCode = await new Promise<number | null>((resolve, reject) => {
      const child = spawn(command, {
        stdio: ["ignore", "inherit", "inherit"],
        shell: true,
        env: info.npmPrefix ? npmEnvironment(info.npmPrefix) : undefined,
      });
      triggered = true;
      child.once("error", reject);
      child.once("close", resolve);
    });
  } catch {
    return stop(
      "spawn-failed",
      `Could not start the oh-my-agent ${latest} update via ${info.packageManager}. Installation: ${cliPath}.`,
    );
  }
  if (exitCode !== 0)
    return stop(
      "update-failed",
      `oh-my-agent ${latest} update via ${info.packageManager} ${exitCode === null ? "was interrupted" : `exited with code ${exitCode}`}. Installation: ${cliPath}.`,
    );

  const installed = readVersion(() =>
    execFileSync(process.execPath, [cliPath, "--version"], PROBE_OPTIONS),
  );
  if (!installed || isOutdated(installed, latest))
    return stop(
      "verification-failed",
      `The package manager finished, but ${cliPath} ${installed ? `still reports ${installed}` : "did not report a version"}. Expected oh-my-agent ${latest} or newer.`,
    );
  if (!checkPathVersion(latest, opts.onNotice)) return stop("path-conflict");

  opts.onNotice?.(pc.green(`Verified oh-my-agent ${installed} at ${cliPath}.`));
  return { triggered, latest };
}
