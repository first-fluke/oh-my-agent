import { execFileSync } from "node:child_process";
import { findExecutable } from "../../utils/find-executable.js";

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
] as const;

/** Human-readable form of {@link SERENA_INSTALL_UV_ARGS} for hints/doctor. */
export const SERENA_INSTALL_HINT = `uv ${SERENA_INSTALL_UV_ARGS.join(" ")}`;

const SERENA_UPGRADE_UV_ARGS = ["tool", "upgrade", "serena-agent"] as const;
export const SERENA_UPGRADE_HINT = `uv ${SERENA_UPGRADE_UV_ARGS.join(" ")}`;

/** Max wall-clock for `uv tool install` (cold runs fetch Python + serena). */
const SERENA_INSTALL_TIMEOUT_MS = 300_000;
const PROBE_TIMEOUT_MS = 5_000;

/**
 * `serena --version` starts a Python interpreter and imports the package. A
 * cold start (first run after a reboot or an upgrade) took 8.8 s on a machine
 * where a warm one takes 1.4 s, and a busy machine needs longer still. Every
 * command that asks for the version waits this long.
 */
export const SERENA_PROBE_TIMEOUT_MS = 20_000;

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

/** Absolute path of the `serena` that the MCP transport starts, if any. */
export function findSerenaBinary(): string | undefined {
  return findExecutable("serena");
}

export type SerenaBinaryProbe =
  | { status: "read"; version: string }
  /** On PATH, but `serena --version` failed or ran out of time. */
  | { status: "unchecked"; timedOut: boolean; message: string }
  | { status: "missing" };

/**
 * Presence comes from PATH, not from the version check finishing: a check that
 * fails or runs out of time says nothing about whether the MCP transport can
 * start `serena`. `oma doctor` judges by the same rule, so the commands agree.
 */
export function probeSerenaBinary(): SerenaBinaryProbe {
  try {
    const version = execFileSync("serena", ["--version"], {
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
      timeout: SERENA_PROBE_TIMEOUT_MS,
    }).trim();
    return { status: "read", version };
  } catch (error) {
    const path = findSerenaBinary();
    if (path === undefined) return { status: "missing" };
    const timedOut = (error as NodeJS.ErrnoException).code === "ETIMEDOUT";
    const outcome = timedOut
      ? `did not finish within ${SERENA_PROBE_TIMEOUT_MS / 1000} seconds`
      : "failed";
    return {
      status: "unchecked",
      timedOut,
      message: `Serena is installed (${path}), but \`serena --version\` ${outcome}, so its version was not checked.`,
    };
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
  | Extract<SerenaBinaryProbe, { status: "unchecked" }>
  | { status: "incompatible"; version: string }
  | { status: "installed-not-on-path" }
  | { status: "install-failed"; error: string }
  | { status: "uv-missing" };

/** Check the binary on PATH after a uv command that succeeded. */
function outcomeAfter(done: "installed" | "upgraded"): SerenaBinaryOutcome {
  const serena = probeSerenaBinary();
  if (serena.status === "missing") return { status: "installed-not-on-path" };
  if (serena.status === "unchecked") return serena;
  return serenaReplCompatibility(serena.version) === false
    ? { status: "incompatible", version: serena.version }
    : { status: done };
}

/**
 * Install a missing Serena binary and optionally upgrade an incompatible one.
 * A successful uv command is followed by a check of the binary on PATH.
 */
export function ensureSerenaBinary(opts?: {
  autoUpdate?: boolean;
  onInstallStart?: () => void;
}): SerenaBinaryOutcome {
  const current = probeSerenaBinary();
  // A check that ran out of time is no reason to install Serena again. One
  // that failed may be a broken installation, which uv can repair.
  if (current.status === "unchecked" && current.timedOut) return current;
  if (current.status === "read") {
    if (serenaReplCompatibility(current.version) !== false)
      return { status: "present" };
    if (opts?.autoUpdate) {
      try {
        upgradeSerenaBinary();
        return outcomeAfter("upgraded");
      } catch {
        // The caller can guide users whose installed binary is still old.
      }
    }
    return { status: "incompatible", version: current.version };
  }
  if (!isUvAvailable())
    return current.status === "missing" ? { status: "uv-missing" } : current;

  opts?.onInstallStart?.();
  try {
    execFileSync("uv", [...SERENA_INSTALL_UV_ARGS], {
      stdio: "ignore",
      timeout: SERENA_INSTALL_TIMEOUT_MS,
    });
    return outcomeAfter("installed");
  } catch (err) {
    return {
      status: "install-failed",
      error: err instanceof Error ? err.message : String(err),
    };
  }
}
