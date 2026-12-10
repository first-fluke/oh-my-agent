import { execFileSync } from "node:child_process";

/**
 * `uv` arguments that install the Serena binary the MCP transport invokes
 * (`command: "serena"`). Mirrors migration 009's `uv tool install` flow.
 */
const SERENA_INSTALL_UV_ARGS = [
  "tool",
  "install",
  "-p",
  "3.13",
  "serena-agent@latest",
  "--prerelease=allow",
] as const;

/** Human-readable form of {@link SERENA_INSTALL_UV_ARGS} for hints/doctor. */
export const SERENA_INSTALL_HINT = `uv ${SERENA_INSTALL_UV_ARGS.join(" ")}`;

const SERENA_UPGRADE_UV_ARGS = [
  "tool",
  "upgrade",
  "serena-agent",
  "--prerelease=allow",
] as const;
export const SERENA_UPGRADE_HINT = `uv ${SERENA_UPGRADE_UV_ARGS.join(" ")}`;

/** Max wall-clock for `uv tool install` (cold runs fetch Python + serena). */
const SERENA_INSTALL_TIMEOUT_MS = 300_000;
const PROBE_TIMEOUT_MS = 5_000;

function probeCommand(command: string, args: string[]): boolean {
  try {
    execFileSync(command, args, {
      stdio: "ignore",
      timeout: PROBE_TIMEOUT_MS,
    });
    return true;
  } catch {
    return false;
  }
}

/** True when the `serena` binary is invokable on PATH. */
export function isSerenaBinaryAvailable(): boolean {
  return readSerenaBinaryVersion() !== undefined;
}

export function readSerenaBinaryVersion(): string | undefined {
  try {
    return execFileSync("serena", ["--version"], {
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
      timeout: PROBE_TIMEOUT_MS,
    }).trim();
  } catch {
    return undefined;
  }
}

export function serenaReplCompatibility(
  version: string | undefined,
): boolean | null {
  const major = /^(?:serena(?:-agent)?\s+)?v?(\d+)(?:\.|$)/i.exec(
    version?.trim() ?? "",
  )?.[1];
  return major === undefined ? null : Number(major) >= 2;
}

export function supportsSerenaRepl(version: string | undefined): boolean {
  return serenaReplCompatibility(version) === true;
}

export function serenaReplUpgradeMessage(version: string): string {
  return `Serena v2 is required for the REPL (found ${version || "an unknown version"}). Run \`${SERENA_UPGRADE_HINT}\`.`;
}

export function upgradeSerenaBinary(): void {
  execFileSync("uv", [...SERENA_UPGRADE_UV_ARGS], {
    stdio: "ignore",
    timeout: SERENA_INSTALL_TIMEOUT_MS,
  });
}

/** True when the `uv` package manager is invokable on PATH. */
export function isUvAvailable(): boolean {
  return probeCommand("uv", ["--version"]);
}

export type SerenaBinaryOutcome =
  | { status: "present" }
  | { status: "installed" }
  | { status: "upgraded" }
  | { status: "incompatible"; version: string }
  | { status: "installed-not-on-path" }
  | { status: "install-failed"; error: string }
  | { status: "uv-missing" };

/**
 * Install a missing Serena binary and optionally upgrade an incompatible one.
 * A successful uv command is followed by a check of the binary on PATH.
 */
export function ensureSerenaBinary(opts?: {
  autoUpdate?: boolean;
  onInstallStart?: () => void;
}): SerenaBinaryOutcome {
  const current = readSerenaBinaryVersion();
  if (current !== undefined) {
    if (supportsSerenaRepl(current)) return { status: "present" };
    if (opts?.autoUpdate) {
      try {
        upgradeSerenaBinary();
        const upgraded = readSerenaBinaryVersion();
        if (upgraded === undefined) return { status: "installed-not-on-path" };
        return supportsSerenaRepl(upgraded)
          ? { status: "upgraded" }
          : { status: "incompatible", version: upgraded };
      } catch {
        // The caller can guide users whose installed binary is still old.
      }
    }
    return { status: "incompatible", version: current };
  }
  if (!isUvAvailable()) return { status: "uv-missing" };

  opts?.onInstallStart?.();
  try {
    execFileSync("uv", [...SERENA_INSTALL_UV_ARGS], {
      stdio: "ignore",
      timeout: SERENA_INSTALL_TIMEOUT_MS,
    });
    const installed = readSerenaBinaryVersion();
    if (installed === undefined) return { status: "installed-not-on-path" };
    return supportsSerenaRepl(installed)
      ? { status: "installed" }
      : { status: "incompatible", version: installed };
  } catch (err) {
    return {
      status: "install-failed",
      error: err instanceof Error ? err.message : String(err),
    };
  }
}
