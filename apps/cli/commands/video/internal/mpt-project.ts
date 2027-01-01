// Resolve the cloned MoneyPrinterTurbo (MPT) checkout + report its install
// status, and drive its install. Mirrors the toolchain cache for the
// alternative shorts compositor (design 013 §5).
//
// Boundary: the compositor invokes MPT as a SUBPROCESS — the MPT venv's python
// running `resources/mpt/driver.py` — and NEVER imports it. Locating the clone
// on disk + its venv is the whole boundary.
//
// The MPT checkout is ~1GB (repo + venv) and MUST NOT be vendored into git. It
// is fetched into a cache dir OUTSIDE the repo. Resolution order:
//   1. OMA_VIDEO_MPT_DIR  — explicit override wins; its version is the user's
//   2. $HOME/.cache/oma-video/MoneyPrinterTurbo — the default, at MPT_COMMIT
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { runCapture } from "./exec.js";

/** Upstream repo that `oma video doctor --install-mpt` fetches from. */
export const MPT_REPO_URL =
  "https://github.com/harry0703/MoneyPrinterTurbo.git";

/**
 * The only version OMA installs (2026-12-23, after v1.3.13). The driver calls
 * internal functions of MPT: read them again before moving this.
 */
export const MPT_COMMIT = "22fff65cd23c05393e3a54438e20b2499518ff4d";

/** Default cache location for the MPT clone — OUTSIDE the oma git repo. */
export function defaultMptCacheDir(): string {
  return join(homedir(), ".cache", "oma-video", "MoneyPrinterTurbo");
}

// A file that only exists in a real MPT checkout — the sentinel we verify so we
// never match an empty/partial directory.
const SENTINEL = join("app", "services", "task.py");

// Names the commit whose dependencies the venv holds. Written last, so an
// interrupted install or an older version does not count as installed.
const INSTALLED_COMMIT = join(".venv", "oma-installed-commit");

/** Run-relative path of the in-repo MPT driver shipped with the oma-video skill. */
export const MPT_DRIVER_RELATIVE =
  ".agents/skills/oma-video/resources/mpt/driver.py";

export interface MptProjectStatus {
  /** Absolute path of the resolved MPT checkout, or null when not found. */
  dir: string | null;
  /** Whether its venv is ready and, in the cache, holds MPT_COMMIT. */
  installed: boolean;
  /** Absolute path of the venv python interpreter, or null when absent. */
  venvPython: string | null;
}

/** Absolute path of the venv python inside an MPT checkout (may not exist). */
export function mptVenvPython(dir: string): string {
  return process.platform === "win32"
    ? join(dir, ".venv", "Scripts", "python.exe")
    : join(dir, ".venv", "bin", "python");
}

/** A checkout of the user. OMA leaves its version alone. */
function ownMptDir(): string | undefined {
  return process.env.OMA_VIDEO_MPT_DIR?.trim() || undefined;
}

/**
 * Resolve the MPT checkout directory, or null when it cannot be found on disk.
 * Only directories that contain the MPT sentinel are accepted.
 */
export function resolveMptProjectDir(): string | null {
  const dir = ownMptDir() ?? defaultMptCacheDir();
  return existsSync(join(dir, SENTINEL)) ? dir : null;
}

/** Resolve the checkout dir + whether it is installed + venv python, in one call. */
export function getMptProjectStatus(): MptProjectStatus {
  const dir = resolveMptProjectDir();
  if (!dir) return { dir, installed: false, venvPython: null };
  const python = mptVenvPython(dir);
  const mark = join(dir, INSTALLED_COMMIT);
  const installed =
    existsSync(python) &&
    (ownMptDir() !== undefined ||
      (existsSync(mark) && readFileSync(mark, "utf8") === MPT_COMMIT));
  return { dir, installed, venvPython: installed ? python : null };
}

/**
 * Resolve the in-repo MPT driver script (`resources/mpt/driver.py`). The driver
 * ships with the oma-video skill, not the MPT clone, so it stays in-repo and
 * boundary-safe. Layout-agnostic upward walk mirrors the Hyperframes resolver:
 * works from the repo root, `apps/cli/`, a bundled `apps/cli/bin/`, or any nested cwd.
 */
export function resolveMptDriverPath(): string | null {
  const override = process.env.OMA_VIDEO_MPT_DRIVER;
  if (override && override.trim().length > 0) {
    const p = override.trim();
    return existsSync(p) ? p : null;
  }
  const startDirs: string[] = [process.cwd()];
  try {
    startDirs.push(dirname(fileURLToPath(import.meta.url)));
  } catch {
    // import.meta.url unavailable in some test runners — skip
  }
  startDirs.push(homedir());
  for (const startDir of startDirs) {
    let dir = startDir;
    while (true) {
      const candidate = join(dir, MPT_DRIVER_RELATIVE);
      if (existsSync(candidate)) return candidate;
      const parent = dirname(dir);
      if (parent === dir) break; // filesystem root
      dir = parent;
    }
  }
  return null;
}

export interface MptInstallResult {
  ok: boolean;
  dir: string | null;
  detail: string;
}

/**
 * Opt-in install of MPT_COMMIT into the cache dir OUTSIDE the repo, with the
 * exact dependencies of MPT's own lock file (~1GB) in a python 3.13 venv; an
 * older version there is moved to it. Boundary-safe: runs git/uv as
 * subprocesses, never imports MPT.
 *
 * Requires `git` and `uv` on PATH; the timeouts are generous.
 */
export async function installMptProject(): Promise<MptInstallResult> {
  const own = ownMptDir();
  const dir = own ?? defaultMptCacheDir();
  const steps: Array<[bin: string, args: string[], timeoutMs: number]> = [];
  if (!own || !existsSync(join(dir, SENTINEL))) {
    steps.push(
      ["git", ["init", "--quiet"], 10_000],
      ["git", ["fetch", "--depth", "1", MPT_REPO_URL, MPT_COMMIT], 300_000],
      ["git", ["checkout", "--quiet", "--detach", "FETCH_HEAD"], 60_000],
    );
  }
  if (!own || !existsSync(mptVenvPython(dir))) {
    const sync = ["sync", "--frozen", "--no-dev", "--python", "3.13"];
    steps.push(["uv", sync, 600_000]);
  }

  mkdirSync(dir, { recursive: true });
  for (const [bin, args, timeoutMs] of steps) {
    const run = await runCapture(bin, args, {
      cwd: dir,
      timeoutMs,
      env: {
        ...process.env,
        GIT_TERMINAL_PROMPT: "0",
        UV_PROJECT_ENVIRONMENT: ".venv",
      },
    });
    if (run.code !== 0) {
      const tail = (run.stderr || run.stdout).trim().split("\n").slice(-3);
      const reason = run.timedOut
        ? `timed out (${timeoutMs / 1000}s)`
        : `exit ${run.code}: ${tail.join(" | ") || "no output"}`;
      return { ok: false, dir, detail: `${bin} ${args[0]} ${reason}` };
    }
  }
  if (!own) writeFileSync(join(dir, INSTALLED_COMMIT), MPT_COMMIT);
  return {
    ok: true,
    dir,
    detail: own ? "ready (your own checkout)" : `installed ${MPT_COMMIT}`,
  };
}
