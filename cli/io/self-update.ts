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
  isGlobal: boolean;
  updateCommand?: string;
  updateMessage?: string;
  npmPrefix?: string;
}

/**
 * Detect how oh-my-agent was installed by inspecting the realpath of argv[1].
 * Returns the package manager and the command used to upgrade it.
 */
export function getInstallationInfo(
  argvPath = process.argv[1],
  targetVersion = "latest",
): InstallationInfo {
  if (!argvPath) return { packageManager: "unknown", isGlobal: false };

  const packageTarget = VERSION_RE.test(targetVersion)
    ? `${PACKAGE_NAME}@${targetVersion}`
    : `${PACKAGE_NAME}@latest`;

  if (process.env.IS_BINARY === "true") {
    return {
      packageManager: "binary",
      isGlobal: true,
      updateMessage:
        "Running as a standalone binary. Download the latest release from GitHub.",
    };
  }

  let realPath: string;
  try {
    realPath = toPosixPath(realpathSync(argvPath));
  } catch {
    return { packageManager: "unknown", isGlobal: false };
  }

  if (realPath.includes("/.npm/_npx") || realPath.includes("/npm/_npx")) {
    return {
      packageManager: "npx",
      isGlobal: false,
      updateMessage: "Running via npx, auto-update not applicable.",
    };
  }
  if (
    realPath.includes("/.pnpm/_pnpx") ||
    realPath.includes("/.cache/pnpm/dlx")
  ) {
    return {
      packageManager: "pnpx",
      isGlobal: false,
      updateMessage: "Running via pnpx, auto-update not applicable.",
    };
  }
  if (realPath.includes("/.bun/install/cache")) {
    return {
      packageManager: "bunx",
      isGlobal: false,
      updateMessage: "Running via bunx, auto-update not applicable.",
    };
  }

  if (process.platform === "darwin") {
    try {
      const brewPrefix = execSync(`brew --prefix ${PACKAGE_NAME}`, {
        encoding: "utf8",
        stdio: ["ignore", "pipe", "ignore"],
      }).trim();
      if (brewPrefix) {
        const brewRealPath = toPosixPath(realpathSync(brewPrefix));
        if (realPath.startsWith(brewRealPath)) {
          return {
            packageManager: "homebrew",
            isGlobal: true,
            updateCommand: `brew upgrade ${PACKAGE_NAME}`,
          };
        }
      }
    } catch {
      // brew not installed, or oh-my-agent not installed via brew
    }
  }

  if (
    realPath.includes("/.pnpm/global") ||
    realPath.includes("/.local/share/pnpm")
  ) {
    return {
      packageManager: "pnpm",
      isGlobal: true,
      updateCommand: `pnpm add -g ${packageTarget}`,
    };
  }
  if (realPath.includes("/.yarn/global")) {
    return {
      packageManager: "yarn",
      isGlobal: true,
      updateCommand: `yarn global add ${packageTarget}`,
    };
  }
  if (realPath.includes("/.bun/install/global")) {
    return {
      packageManager: "bun",
      isGlobal: true,
      updateCommand: `bun add -g ${packageTarget}`,
    };
  }
  const onWindows = process.platform === "win32";
  const npmGlobalDirectory = `${onWindows ? "" : "/lib"}/node_modules/${PACKAGE_NAME}/`;
  const npmGlobalIndex = realPath.lastIndexOf(npmGlobalDirectory);
  // mise owns its versioned npm packages. A global install under a mise-managed
  // Node runtime still belongs to npm and uses that Node installation's prefix.
  if (
    npmGlobalIndex !== -1 &&
    !realPath.includes(`/installs/npm-${PACKAGE_NAME}/`)
  ) {
    const npmPrefix = resolve(realPath.slice(0, npmGlobalIndex + 1));
    // Windows puts global and project packages in node_modules; only the
    // global install has its npm command shim beside that directory.
    if (
      !onWindows ||
      ["oma.cmd", `${PACKAGE_NAME}.cmd`].some((name) =>
        existsSync(join(npmPrefix, name)),
      )
    ) {
      return {
        packageManager: "npm",
        isGlobal: true,
        updateCommand: `npm install -g ${packageTarget}`,
        npmPrefix,
      };
    }
  }

  // Nothing matched: a source checkout, an `npm link` target, or a
  // version-manager shim. Guessing a package manager here is how a second
  // global copy lands in a prefix that PATH resolves before the working one —
  // an upgrade must not install anything the user did not ask for.
  return {
    packageManager: "unknown",
    isGlobal: false,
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

/** Upgrade the invoking installation, then check what the next run will use. */
export async function maybeSelfUpdate(
  opts: SelfUpdateOptions,
): Promise<SelfUpdateResult> {
  if (!opts.enabled) return { triggered: false, reason: "disabled" };
  if (process.env.OMA_SKIP_VERSION_CHECK === "1") {
    return { triggered: false, reason: "skipped-env" };
  }
  if (process.env.NODE_ENV === "development") {
    return { triggered: false, reason: "skipped-env" };
  }

  const latest = await fetchLatestVersion();
  if (!latest) {
    opts.onNotice?.(
      pc.yellow(
        "Could not check the published CLI version in the npm registry.",
      ),
    );
    return { triggered: false, reason: "fetch-failed" };
  }
  if (!isOutdated(opts.currentVersion, latest)) {
    const expected = isOutdated(latest, opts.currentVersion)
      ? opts.currentVersion
      : latest;
    return {
      triggered: false,
      reason: checkPathVersion(expected, opts.onNotice)
        ? "up-to-date"
        : "path-conflict",
      latest,
    };
  }

  // Pin the version that passed the registry check. Resolving `@latest` again
  // in the package manager can hit a stale dist-tag cache immediately after a
  // release and silently reinstall the old version.
  const cliPath = process.argv[1];
  const info = getInstallationInfo(cliPath, latest);
  if (!cliPath || !info.updateCommand) {
    opts.onNotice?.(
      pc.yellow(
        `global oh-my-agent ${opts.currentVersion} → ${latest} available. ${info.updateMessage ?? "Update manually."}`,
      ),
    );
    return {
      triggered: false,
      reason: checkPathVersion(latest, opts.onNotice)
        ? "non-upgradable"
        : "path-conflict",
      latest,
    };
  }

  let triggered = false;
  let exitCode: number | null;
  try {
    const env = info.npmPrefix
      ? {
          ...Object.fromEntries(
            Object.entries(process.env).filter(
              ([key]) => key.toLowerCase() !== "npm_config_prefix",
            ),
          ),
          npm_config_prefix: info.npmPrefix,
        }
      : undefined;
    const command = info.updateCommand;
    opts.onSpawnStart?.(
      pc.cyan(
        `Updating oh-my-agent ${opts.currentVersion} to ${latest} via ${info.packageManager}.`,
      ),
    );
    exitCode = await new Promise<number | null>((resolve, reject) => {
      const child = spawn(command, {
        stdio: ["ignore", "inherit", "inherit"],
        shell: true,
        env,
      });
      triggered = true;
      child.once("error", reject);
      child.once("close", resolve);
    });
  } catch {
    opts.onNotice?.(
      pc.yellow(
        `Could not start the oh-my-agent ${latest} update via ${info.packageManager}. Installation: ${cliPath}.`,
      ),
    );
    return { triggered, reason: "spawn-failed", latest };
  }

  if (exitCode !== 0) {
    opts.onNotice?.(
      pc.yellow(
        `oh-my-agent ${latest} update via ${info.packageManager} ${exitCode === null ? "was interrupted" : `exited with code ${exitCode}`}. Installation: ${cliPath}.`,
      ),
    );
    return { triggered, reason: "update-failed", latest };
  }

  const installed = readVersion(() =>
    execFileSync(process.execPath, [cliPath, "--version"], PROBE_OPTIONS),
  );
  if (!installed || isOutdated(installed, latest)) {
    opts.onNotice?.(
      pc.yellow(
        `The package manager finished, but ${cliPath} ${installed ? `still reports ${installed}` : "did not report a version"}. Expected oh-my-agent ${latest} or newer.`,
      ),
    );
    return { triggered, reason: "verification-failed", latest };
  }
  if (!checkPathVersion(latest, opts.onNotice)) {
    return { triggered, reason: "path-conflict", latest };
  }

  opts.onNotice?.(pc.green(`Verified oh-my-agent ${installed} at ${cliPath}.`));
  return { triggered, latest };
}
