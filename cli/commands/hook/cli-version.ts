// CLI ↔ project version gate for the `oma hook` path.
//
// The hook router's tables (VARIANT_ROUTES, HANDLER_REGISTRY) are embedded in
// the CLI, so a CLI older than the project's assets silently skips events and
// handlers the project expects. This module detects that gap with one small
// file read, tells the agent once per session (or once per day without a
// session id), and, when `auto_update_cli` allows, starts a detached child that
// runs only the CLI self-update. Nothing here waits on the network or blocks
// the hook; every failure is swallowed (fail-open).
//
// Fast-path cost: this file imports only node:fs / node:path / node:child_process
// built-ins and the hooks' own project-root resolver. The self-update module,
// the config loader and the install lock are imported lazily, and only once the
// CLI is known to be older than the project.

import { spawn } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { resolveProjectRoot } from "../../../.agents/hooks/core/fs-utils.js";
import type { HookInput, Vendor } from "./types.js";

/**
 * `_version.json` schemaVersion this CLI writes and understands. Mirrors
 * `VERSION_FILE_SCHEMA_VERSION` in `cli/platform/manifest.ts`; that module is
 * not imported here because it pulls the HTTP client into the hook fast path
 * (cli-version.test.ts asserts the two stay equal).
 */
export const CLI_SUPPORTED_SCHEMA_VERSION = 2;

/** Notice throttle when the vendor supplies no session id. */
export const NOTICE_INTERVAL_MS = 24 * 60 * 60 * 1000;
/** One background CLI update attempt per project per six hours. */
export const UPDATE_ATTEMPT_INTERVAL_MS = 6 * 60 * 60 * 1000;
/** An attempt that wrote no outcome is reported to the agent after this long. */
export const STALE_ATTEMPT_MS = 10 * 60 * 1000;

const NOTICE_STAMP = join(".agents", "state", "cli-version-notice.json");
const UPDATE_STAMP = join(".agents", "state", "cli-self-update.json");
const DEFAULT_MANUAL_COMMAND = "npm install -g oh-my-agent@latest";

/**
 * Words of the hidden command the background child runs: `oma hook cli-update`.
 * The parser registers them as one colon name (see command.ts); the command
 * surface answers to the words. This is the only place that names them.
 */
export const BACKGROUND_UPDATE_COMMAND = ["hook", "cli-update"] as const;

export interface CliVersionGap {
  projectRoot: string;
  cliVersion: string;
  /** Project asset version from `_version.json`, when it records one. */
  projectVersion: string | null;
  projectSchemaVersion: number;
  /** "version": CLI older than the assets; "schema": unknown `_version.json` shape. */
  reason: "version" | "schema";
}

export interface UpdateOutcome {
  at: string;
  cliVersion: string;
  /** Undefined reason = the update ran and verified. */
  reason?: string;
  latest?: string;
  /** Command to run by hand when the background update could not finish. */
  manualCommand?: string;
  /** Plain-text notices the updater reported. */
  notices?: string[];
}

interface UpdateStamp {
  attemptedAt?: string;
  outcome?: UpdateOutcome;
}

interface NoticeStamp {
  sid?: string;
  shownAt?: string;
  cliVersion?: string;
  projectVersion?: string | null;
}

const VERSION_RE = /^(\d+)\.(\d+)\.(\d+)(?:-[\w.-]+)?(?:\+[\w.-]+)?$/;

/**
 * True when `current` is strictly older than `target` (X.Y.Z; prerelease and
 * build metadata ignored). Same semantics as `isOutdated` in
 * `cli/io/self-update.ts`, kept local so the hook fast path does not load the
 * self-update module (and its HTTP client) on every hook; the parity is pinned
 * in cli-version.test.ts.
 */
export function isVersionOlder(current: string, target: string): boolean {
  const a = current.match(VERSION_RE);
  const b = target.match(VERSION_RE);
  if (!a || !b) return false;
  for (let i = 1; i <= 3; i++) {
    const ai = Number(a[i]);
    const bi = Number(b[i]);
    if (ai < bi) return true;
    if (ai > bi) return false;
  }
  return false;
}

function readJson<T>(path: string): T | null {
  try {
    const parsed = JSON.parse(readFileSync(path, "utf-8")) as unknown;
    return parsed && typeof parsed === "object" && !Array.isArray(parsed)
      ? (parsed as T)
      : null;
  } catch {
    return null;
  }
}

function writeStateJson(projectRoot: string, rel: string, value: unknown) {
  try {
    mkdirSync(join(projectRoot, ".agents", "state"), { recursive: true });
    writeFileSync(
      join(projectRoot, rel),
      `${JSON.stringify(value, null, 2)}\n`,
      "utf-8",
    );
  } catch {
    // best-effort: a read-only checkout still runs its hooks
  }
}

/**
 * Compare the running CLI with the project's `<root>/.agents/skills/_version.json`.
 * Returns null (do nothing) when the check is skipped, the project has no
 * install marker, or the CLI is equal or newer. One file read, no network.
 */
export function detectCliVersionGap(opts: {
  cwd: string;
  cliVersion: string;
  env?: NodeJS.ProcessEnv;
}): CliVersionGap | null {
  const env = opts.env ?? process.env;
  if (env.OMA_SKIP_VERSION_CHECK === "1") return null;
  try {
    const projectRoot = resolveProjectRoot(opts.cwd);
    const json = readJson<{ version?: unknown; schemaVersion?: unknown }>(
      join(projectRoot, ".agents", "skills", "_version.json"),
    );
    if (!json) return null;
    const projectVersion =
      typeof json.version === "string" ? json.version : null;
    // Same defaulting as readVersionSchemaVersion(): a legacy file is 1.
    const projectSchemaVersion =
      typeof json.schemaVersion === "number" ? json.schemaVersion : 1;
    const base = {
      projectRoot,
      cliVersion: opts.cliVersion,
      projectVersion,
      projectSchemaVersion,
    };
    if (projectVersion && isVersionOlder(opts.cliVersion, projectVersion)) {
      return { ...base, reason: "version" };
    }
    if (projectSchemaVersion > CLI_SUPPORTED_SCHEMA_VERSION) {
      return { ...base, reason: "schema" };
    }
    return null;
  } catch {
    return null;
  }
}

/**
 * Whether this vendor event shows prompt-kind context to the agent. Copilot
 * renders context only on SessionStart (see HOST_OUTPUT); every
 * other prompt-kind event renders context.
 */
export function deliversPromptContext(
  vendor: Vendor,
  kind: HookInput["kind"] | null,
  nativeEvent: string,
): boolean {
  if (kind !== "prompt") return false;
  if (vendor === "copilot") {
    return nativeEvent === "SessionStart" || nativeEvent === "sessionStart";
  }
  return true;
}

export function readUpdateOutcome(projectRoot: string): UpdateOutcome | null {
  return (
    readJson<UpdateStamp>(join(projectRoot, UPDATE_STAMP))?.outcome ?? null
  );
}

/**
 * True when an attempt was started long ago and never wrote its outcome: the
 * child died, or it never ran the command it was given.
 */
function hasStaleAttempt(projectRoot: string, now: number): boolean {
  const stamp = readJson<UpdateStamp>(join(projectRoot, UPDATE_STAMP));
  if (!stamp || stamp.outcome) return false;
  const last = stamp.attemptedAt ? Date.parse(stamp.attemptedAt) : Number.NaN;
  return Number.isFinite(last) && now - last > STALE_ATTEMPT_MS;
}

function describeOutcome(outcome: UpdateOutcome | null): string {
  if (!outcome?.reason) return "";
  const why: Record<string, string> = {
    "fetch-failed": "the npm registry could not be reached",
    "non-upgradable": "oma cannot update this kind of installation itself",
    "path-conflict": "another oma earlier on PATH still reports an old version",
    "spawn-failed": "the package manager could not be started",
    "update-failed": "the package manager exited with an error",
    "verification-failed": "the installed version could not be verified",
    "unsupported-platform":
      "background updates are not supported on Windows (a running oma.exe may be locked)",
    "up-to-date": "the npm registry has no oma release newer than this CLI",
    locked: "another oma install or update was running",
    disabled: "auto_update_cli is false",
    error: "the updater failed unexpectedly",
  };
  return ` The last background update did not finish: ${why[outcome.reason] ?? outcome.reason}.`;
}

/** The one-line notice for the agent. */
export function formatCliVersionNotice(
  gap: CliVersionGap,
  outcome: UpdateOutcome | null,
  autoUpdate: "started" | "pending" | "off",
  staleAttempt = false,
): string {
  const project =
    gap.reason === "version"
      ? `this project's assets are ${gap.projectVersion}`
      : `this project's _version.json uses schema ${gap.projectSchemaVersion} (this CLI reads up to ${CLI_SUPPORTED_SCHEMA_VERSION})`;
  const command = outcome?.manualCommand ?? DEFAULT_MANUAL_COMMAND;
  const update =
    autoUpdate === "started"
      ? " A background CLI update has started; it applies to the next session."
      : "";
  return (
    `[OMA] The oma CLI is ${gap.cliVersion}, but ${project}. ` +
    `OMA hooks may be skipped until the CLI is updated.${update}` +
    `${describeOutcome(outcome)}` +
    `${staleAttempt ? " The last background update left no result." : ""} ` +
    `Ask the user to run \`${command}\` (or the package manager they installed oma with).`
  );
}

/**
 * Return the notice once per session id (once per day when the vendor gives
 * no session id) and stamp `.agents/state/cli-version-notice.json`. Call only
 * for an event whose output reaches the agent (deliversPromptContext).
 */
export function takeCliVersionNotice(
  gap: CliVersionGap,
  opts: {
    sid?: string;
    now?: number;
    autoUpdate?: "started" | "pending" | "off";
  } = {},
): string | null {
  try {
    const now = opts.now ?? Date.now();
    const stampPath = join(gap.projectRoot, NOTICE_STAMP);
    const stamp = readJson<NoticeStamp>(stampPath);
    if (stamp) {
      const sameGap =
        stamp.cliVersion === gap.cliVersion &&
        stamp.projectVersion === gap.projectVersion;
      const shownAt = stamp.shownAt ? Date.parse(stamp.shownAt) : Number.NaN;
      const recent =
        Number.isFinite(shownAt) && now - shownAt < NOTICE_INTERVAL_MS;
      if (sameGap) {
        if (opts.sid ? stamp.sid === opts.sid : recent) return null;
      }
    }
    writeStateJson(gap.projectRoot, NOTICE_STAMP, {
      ...(opts.sid ? { sid: opts.sid } : {}),
      shownAt: new Date(now).toISOString(),
      cliVersion: gap.cliVersion,
      projectVersion: gap.projectVersion,
    } satisfies NoticeStamp);
    return formatCliVersionNotice(
      gap,
      readUpdateOutcome(gap.projectRoot),
      opts.autoUpdate ?? "pending",
      hasStaleAttempt(gap.projectRoot, now),
    );
  } catch {
    return null;
  }
}

function recordOutcome(projectRoot: string, outcome: UpdateOutcome): void {
  const stamp = readJson<UpdateStamp>(join(projectRoot, UPDATE_STAMP)) ?? {};
  writeStateJson(projectRoot, UPDATE_STAMP, { ...stamp, outcome });
}

export interface BackgroundUpdateDeps {
  now?: number;
  platform?: NodeJS.Platform;
  env?: NodeJS.ProcessEnv;
  /** Effective `auto_update_cli` for the project; loaded lazily by default. */
  resolveAutoUpdate?: (projectRoot: string) => boolean | Promise<boolean>;
  /** Start the detached child; returns false when it could not be started. */
  spawnChild?: (projectRoot: string) => boolean;
}

/**
 * Start the background CLI self-update when the CLI is older, `auto_update_cli`
 * is on, and no attempt ran in the last six hours. Never waits for the child.
 * Returns what happened, for the notice and the tests.
 */
export async function maybeStartBackgroundCliUpdate(
  gap: CliVersionGap,
  deps: BackgroundUpdateDeps = {},
): Promise<"started" | "throttled" | "disabled" | "unsupported" | "failed"> {
  try {
    const env = deps.env ?? process.env;
    const resolveAutoUpdate =
      deps.resolveAutoUpdate ??
      (async (root: string) => {
        const { isAutoUpdateCliEnabled } = await import(
          "../../utils/config.js"
        );
        return isAutoUpdateCliEnabled(root);
      });
    if (!(await resolveAutoUpdate(gap.projectRoot))) return "disabled";

    const now = deps.now ?? Date.now();
    const stampPath = join(gap.projectRoot, UPDATE_STAMP);
    const stamp = readJson<UpdateStamp>(stampPath) ?? {};
    const last = stamp.attemptedAt ? Date.parse(stamp.attemptedAt) : Number.NaN;
    if (Number.isFinite(last) && now - last < UPDATE_ATTEMPT_INTERVAL_MS) {
      return "throttled";
    }
    // Stamp before spawning so concurrent hooks do not start a second child.
    // A new attempt starts without the outcome of the one before: the old
    // outcome would make a child that died look like it had already reported.
    const attemptedAt = new Date(now).toISOString();
    writeStateJson(gap.projectRoot, UPDATE_STAMP, { attemptedAt });

    const platform = deps.platform ?? process.platform;
    if (platform === "win32") {
      // The installer may not be able to replace a running oma.exe; until that
      // is verified on Windows, record why and leave the update to the user.
      recordOutcome(gap.projectRoot, {
        at: attemptedAt,
        cliVersion: gap.cliVersion,
        reason: "unsupported-platform",
      });
      return "unsupported";
    }
    if (env.IS_BINARY === "true") {
      recordOutcome(gap.projectRoot, {
        at: attemptedAt,
        cliVersion: gap.cliVersion,
        reason: "non-upgradable",
        manualCommand:
          "download the latest oh-my-agent release binary from GitHub",
      });
      return "unsupported";
    }

    const started = (deps.spawnChild ?? spawnBackgroundUpdate)(gap.projectRoot);
    if (!started) {
      recordOutcome(gap.projectRoot, {
        at: attemptedAt,
        cliVersion: gap.cliVersion,
        reason: "spawn-failed",
      });
      return "failed";
    }
    return "started";
  } catch {
    return "failed";
  }
}

/** Argv of the detached child: this oma's entry, the command, the project. */
export function backgroundUpdateArgv(
  entry: string,
  projectRoot: string,
): string[] {
  return [entry, ...BACKGROUND_UPDATE_COMMAND, "--project", projectRoot];
}

/** Re-run this oma's own entry point, detached, as `oma hook cli-update`. */
function spawnBackgroundUpdate(projectRoot: string): boolean {
  const entry = process.argv[1];
  // Only re-run a recognisable oma entry point: a bare `oma` from PATH could
  // be a different installation than the one this hook is running.
  if (
    !entry ||
    !/(?:^|[\\/])(?:cli\.ts|cli\.js|oma|oh-my-agent)(?:\.[cm]?[jt]s)?$/.test(
      entry,
    )
  ) {
    return false;
  }
  try {
    const child = spawn(
      process.execPath,
      backgroundUpdateArgv(entry, projectRoot),
      {
        cwd: projectRoot,
        detached: true,
        stdio: "ignore",
        windowsHide: true,
      },
    );
    child.once("error", () => {});
    child.unref();
    return child.pid !== undefined;
  } catch {
    return false;
  }
}

/** ANSI colour codes (ESC [ … m) the updater's notices carry. */
const ANSI_RE = new RegExp(`${String.fromCharCode(27)}\\[[0-9;]*m`, "g");

/**
 * Body of the detached `oma hook cli-update` child: CLI self-update only
 * (never the asset update), under the project's install lock, with the
 * outcome recorded for the next notice.
 */
export async function runBackgroundCliUpdate(
  projectRoot: string,
  cliVersion: string,
): Promise<UpdateOutcome> {
  const at = new Date().toISOString();
  const outcome = await (async (): Promise<UpdateOutcome> => {
    const { acquireLock, bindInstallLockRelease } = await import(
      "../../utils/install-lock.js"
    );
    const lock = acquireLock(projectRoot);
    if (!lock.ok) return { at, cliVersion, reason: "locked" };
    const release = bindInstallLockRelease(lock.release);
    try {
      const { isAutoUpdateCliEnabled } = await import("../../utils/config.js");
      const { getInstallationInfo, maybeSelfUpdate } = await import(
        "../../io/self-update.js"
      );
      const notices: string[] = [];
      const result = await maybeSelfUpdate({
        currentVersion: cliVersion,
        enabled: isAutoUpdateCliEnabled(projectRoot),
        onNotice: (msg) => notices.push(msg.replace(ANSI_RE, "")),
      });
      if (result.reason === "up-to-date") {
        // The registry has nothing newer than this CLI; the project's assets
        // came from an unpublished build.
        return { at, cliVersion, reason: "up-to-date", latest: result.latest };
      }
      const { loadProviders } = await import("../../utils/providers.js");
      const provider = result.reason
        ? undefined
        : loadProviders(projectRoot).code_intelligence;
      if (provider === "serena") {
        const { storeSerenaHandshakeDetached } = await import(
          "../../platform/serena-handshake.js"
        );
        await storeSerenaHandshakeDetached(projectRoot, { wait: false });
      } else if (provider === "oma-code") {
        const { installOmaCodeDetached } = await import(
          "../../platform/install-lifecycle.js"
        );
        installOmaCodeDetached(projectRoot);
      }
      const info = result.reason
        ? getInstallationInfo(process.argv[1], result.latest ?? "latest")
        : undefined;
      return {
        at,
        cliVersion,
        ...(result.reason ? { reason: result.reason } : {}),
        ...(result.latest ? { latest: result.latest } : {}),
        ...(info?.updateCommand ? { manualCommand: info.updateCommand } : {}),
        ...(notices.length ? { notices } : {}),
      };
    } finally {
      release();
    }
  })().catch((): UpdateOutcome => ({ at, cliVersion, reason: "error" }));
  recordOutcome(projectRoot, outcome);
  return outcome;
}
