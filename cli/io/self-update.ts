import { execSync, spawn } from "node:child_process";
import { existsSync, realpathSync } from "node:fs";
import { join, resolve } from "node:path";
import process from "node:process";
import pc from "picocolors";
import { toPosixPath } from "../utils/fs-utils.js";
import { http } from "./http.js";

export const PACKAGE_NAME = "oh-my-agent";
const VERSION_RE = /^(\d+)\.(\d+)\.(\d+)(?:[-+].*)?$/;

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
            updateMessage: "Installed via Homebrew. Updating in background...",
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
      updateMessage: "Installed via pnpm. Updating in background...",
    };
  }
  if (realPath.includes("/.yarn/global")) {
    return {
      packageManager: "yarn",
      isGlobal: true,
      updateCommand: `yarn global add ${packageTarget}`,
      updateMessage: "Installed via yarn. Updating in background...",
    };
  }
  if (realPath.includes("/.bun/install/global")) {
    return {
      packageManager: "bun",
      isGlobal: true,
      updateCommand: `bun add -g ${packageTarget}`,
      updateMessage: "Installed via bun. Updating in background...",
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
        updateMessage: "Installed via npm. Updating in background...",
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
    return typeof res.data?.version === "string" ? res.data.version : null;
  } catch {
    return null;
  }
}

export interface SelfUpdateResult {
  /** True when a background upgrade was spawned. */
  triggered: boolean;
  /** Latest version reported by registry, when known. */
  latest?: string;
  /** Reason an upgrade was not spawned (for logging/tests). */
  reason?:
    | "disabled"
    | "skipped-env"
    | "fetch-failed"
    | "up-to-date"
    | "non-upgradable"
    | "spawn-failed";
}

export interface SelfUpdateOptions {
  currentVersion: string;
  /** Set false to honor user opt-out via config. */
  enabled: boolean;
  /** Called when the background upgrade spawn succeeds. */
  onSpawnStart?: (msg: string) => void;
  /** Called when the user is on an outdated install we cannot upgrade. */
  onNotice?: (msg: string) => void;
}

/**
 * Run the self-update check. Spawns the upgrade command detached so the
 * current process exits cleanly; the new version takes effect on next run.
 */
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
  if (!latest) return { triggered: false, reason: "fetch-failed" };
  if (!isOutdated(opts.currentVersion, latest)) {
    return { triggered: false, reason: "up-to-date", latest };
  }

  // Pin the version that passed the registry check. Resolving `@latest` again
  // in the package manager can hit a stale dist-tag cache immediately after a
  // release and silently reinstall the old version.
  const info = getInstallationInfo(process.argv[1], latest);
  if (!info.updateCommand) {
    opts.onNotice?.(
      pc.yellow(
        `global oh-my-agent ${opts.currentVersion} → ${latest} available. ${info.updateMessage ?? "Update manually."}`,
      ),
    );
    return { triggered: false, reason: "non-upgradable", latest };
  }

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
    const child = spawn(info.updateCommand, {
      stdio: "ignore",
      shell: true,
      detached: true,
      env,
    });
    child.unref();
    opts.onSpawnStart?.(
      pc.cyan(
        `global oh-my-agent ${opts.currentVersion} → ${latest} updating in background. New version applies on next run.`,
      ),
    );
    return { triggered: true, latest };
  } catch {
    const updateHint = info.npmPrefix
      ? `Update the npm installation at ${info.npmPrefix}.`
      : `Run: ${info.updateCommand}`;
    opts.onNotice?.(
      pc.yellow(
        `global oh-my-agent ${opts.currentVersion} → ${latest} available. ${updateHint}`,
      ),
    );
    return { triggered: false, reason: "spawn-failed", latest };
  }
}
