/**
 * MiniMax Code (mcode) lifecycle hooks for oh-my-agent.
 *
 * mcode reads hook registrations from two `hooks.json` files (public source:
 * `packages/local-runtime-v2/src/service/hook-config/`):
 *
 *   user scope     `<dataDir>/hooks.json`          — `~/.minimax/hooks.json`
 *   project scope  `<workspace>/.minimax/hooks.json`
 *
 * Document shape (Claude-compatible nested groups):
 *
 *   {
 *     "enabled": true,                      // user scope only; project scope ignores it
 *     "hooks": {
 *       "PreToolUse": [
 *         { "matcher": "bash", "hooks": [{ "type": "command", "command": "…", "timeout": 5 }] }
 *       ]
 *     }
 *   }
 *
 * Three host rules shape what oma may write:
 *
 *  - **A handler timeout stops at 10 s.** The runtime clamps anything above
 *    10 000 ms and mcode's own hook settings reject a timeout that is not an
 *    integer 1–10, so the per-event chain budget is clamped here instead of
 *    the generic composer's sum + margin.
 *  - **Config handlers are invoked with `MINIMAX_HOOKS_DIR`** set to the
 *    directory holding `hooks.json` (the data dir in user scope, `.minimax`
 *    in project scope). The wrapper therefore lives next to `hooks.json`,
 *    which keeps the command free of machine-specific paths.
 *  - **Project hooks need explicit user activation.** mcode keeps a per-project
 *    enablement record (`<dataDir>/hook-settings/state.json`) that defaults to
 *    disabled, and keys every handler by a digest of its event, matcher,
 *    command and timeout. oma writes the file and never touches that record:
 *    the user activates the project scope in mcode. In user scope the file's
 *    own top-level `enabled` governs execution, and oma only sets it when the
 *    file holds no non-oma hooks.
 *
 * Ownership: a group is oma's when one of its handlers is named `oma-hook-*`
 * or runs `oma-hook.sh`. Everything else in the file is preserved verbatim,
 * and removal deletes only oma groups.
 */

import { existsSync, mkdirSync, rmdirSync, rmSync, statSync } from "node:fs";
import { join } from "node:path";
import minimaxVariant from "../../../../.agents/hooks/variants/minimax.json" with {
  type: "json",
};
import {
  buildOmaHookArgs,
  mergeMatchers,
  OMA_HOOK_WRAPPER_FILENAME,
  shellQuote,
} from "../../platform/hooks-composer/hook-command.js";
import {
  ensureGlobalHookWrapper,
  generateOmaHookWrapper,
  isOmaWrapperScript,
  removeOldVendorWrapper,
} from "../../platform/hooks-composer/oma-hook-wrapper.js";
import { removeHookCopies } from "../../platform/hooks-composer/script-copy.js";
import type { HookVariant } from "../../platform/hooks-composer/variant-types.js";
import { chainTimeoutSeconds } from "../../platform/hooks-composer.js";
import { safeGetInstallMode } from "../../platform/install-context.js";
import { readJsonForMerge, warnUnmergeable } from "../../utils/merge-read.js";
import { atomicWriteFileSync } from "../../utils/safe-write.js";
import { isRecord } from "../../utils/type-guards.js";

const VARIANT = minimaxVariant as HookVariant;

/** Project directory mcode reads `hooks.json` from. */
export const MINIMAX_DIR = ".minimax";
/** File name of the hook config inside the config directory. */
export const MINIMAX_HOOKS_FILE = "hooks.json";

/** mcode caps a handler timeout at 10 s (runtime clamp + settings validation). */
export const MINIMAX_MAX_TIMEOUT_S = 10;

/** Env var mcode exports for config-file handlers: the `hooks.json` dir. */
export const MINIMAX_HOOKS_DIR_ENV = "MINIMAX_HOOKS_DIR";

/** Events mcode ignores the matcher for (and recommends omitting it). */
const MATCHERLESS_EVENTS = new Set(["UserPromptSubmit", "Stop"]);

export type MiniMaxHookAction =
  "installed" | "unchanged" | "kept-invalid" | "removed" | "absent";

export interface MiniMaxHookResult {
  changed: boolean;
  action: MiniMaxHookAction;
  path: string;
  /** True when the user must activate the hooks in mcode before they run. */
  activationRequired: boolean;
  reason?: string;
  /** Events whose chain budget had to be clamped to mcode's 10 s cap. */
  clampedEvents: string[];
}

export interface MiniMaxHookInstallOptions {
  /** True for a global install (hooks.json in the mcode data directory). */
  userScope?: boolean;
}

/**
 * Directory mcode reads `hooks.json` from — and exports as
 * `MINIMAX_HOOKS_DIR` — for the given scope.
 */
export function miniMaxConfigDir(
  targetDir: string,
  userScope: boolean,
): string {
  return userScope ? targetDir : join(targetDir, MINIMAX_DIR);
}

/** Absolute path of the `hooks.json` oma writes for the given scope. */
export function miniMaxHooksPath(
  targetDir: string,
  userScope: boolean,
): string {
  return join(miniMaxConfigDir(targetDir, userScope), MINIMAX_HOOKS_FILE);
}

/**
 * Where runtime-required scripts are materialized. Project scope keeps the
 * variant's `hookDir` layout; user scope stays inside an oma-owned namespace
 * so nothing lands loose in the data directory.
 */
function scriptsDir(configDir: string, userScope: boolean): string {
  return userScope
    ? join(configDir, "oma", "hooks")
    : join(configDir, "hooks", "oma");
}

/** True for a hooks.json group oma owns (its handler runs the oma wrapper). */
export function isOmaManagedMiniMaxGroup(group: unknown): boolean {
  if (!isRecord(group) || !Array.isArray(group.hooks)) return false;
  return group.hooks.some((handler) => {
    if (!isRecord(handler)) return false;
    const name = typeof handler.name === "string" ? handler.name : "";
    const command = typeof handler.command === "string" ? handler.command : "";
    const commandWindows =
      typeof handler.commandWindows === "string" ? handler.commandWindows : "";
    return (
      name.startsWith("oma-hook-") ||
      command.includes(OMA_HOOK_WRAPPER_FILENAME) ||
      commandWindows.includes(OMA_HOOK_WRAPPER_FILENAME)
    );
  });
}

function wrapperCommands(
  eventName: string,
  matcher: string | undefined,
  globalWrapperPath?: string,
): { command: string; commandWindows: string } {
  const args = buildOmaHookArgs("minimax", eventName, matcher);
  if (globalWrapperPath) {
    const winPath = globalWrapperPath
      .replaceAll("\\", "/")
      .replaceAll('"', '\\"');
    return {
      command: `${shellQuote(globalWrapperPath)} ${args}`,
      commandWindows: `bash "${winPath}" ${args}`,
    };
  }
  return {
    // Config-file handlers run with MINIMAX_HOOKS_DIR set to the directory
    // holding hooks.json in project scope — no machine-specific path is baked
    // in. mcode runs a MINIMAX-format command through the shell, so the env
    // var expands on POSIX. Only one `$`: `$$` is the number of the process.
    command: `"$${MINIMAX_HOOKS_DIR_ENV}/${OMA_HOOK_WRAPPER_FILENAME}" ${args}`,
    // Windows runs the command through its shell too; %VAR% expands there and
    // the wrapper still needs bash (same limitation as every oma vendor).
    commandWindows: `bash "%${MINIMAX_HOOKS_DIR_ENV}%\\${OMA_HOOK_WRAPPER_FILENAME}" ${args}`,
  };
}

/** The oma hook groups for one event chain, in mcode's nested-group shape. */
export function buildMiniMaxHookGroups(
  variant: HookVariant = VARIANT,
  globalWrapperPath?: string,
): {
  groups: Record<string, unknown[]>;
  clampedEvents: string[];
} {
  const groups: Record<string, unknown[]> = {};
  const clampedEvents: string[] = [];
  for (const [eventName, rawConfig] of Object.entries(variant.events)) {
    const configs = Array.isArray(rawConfig) ? rawConfig : [rawConfig];
    if (configs.length === 0) continue;
    const merged = mergeMatchers(configs.map((config) => config.matcher));
    const matcher = MATCHERLESS_EVENTS.has(eventName) ? undefined : merged;
    const chain = chainTimeoutSeconds(configs);
    if (chain > MINIMAX_MAX_TIMEOUT_S) clampedEvents.push(eventName);
    const { command, commandWindows } = wrapperCommands(
      eventName,
      matcher,
      globalWrapperPath,
    );
    groups[eventName] = [
      {
        ...(matcher ? { matcher } : {}),
        hooks: [
          {
            name: `oma-hook-${eventName}`,
            type: "command",
            command,
            commandWindows,
            timeout: Math.min(MINIMAX_MAX_TIMEOUT_S, chain),
          },
        ],
      },
    ];
  }
  return { groups, clampedEvents };
}

export interface MiniMaxHookPlan {
  document: Record<string, unknown>;
  /** True when the document holds handlers oma does not own. */
  hasUserHooks: boolean;
  /** True when oma added the user-scope top-level `enabled` switch. */
  enabledWritten: boolean;
  /** True when the file will not execute until the user activates it. */
  activationRequired: boolean;
}

/**
 * Pure merge: replace oma's groups per event, keep every other group and every
 * other top-level key. In user scope the file only runs when its top-level
 * `enabled` is true, so oma adds that switch when it is absent and the file
 * holds no user hooks; a file the user already switched off, or one carrying
 * their own handlers, is left exactly as it is.
 */
export function planMiniMaxHookMerge(
  existing: Record<string, unknown>,
  groups: Record<string, unknown[]>,
  options: { userScope: boolean },
): MiniMaxHookPlan {
  const document: Record<string, unknown> = { ...existing };
  const hooks: Record<string, unknown> = isRecord(existing.hooks)
    ? { ...existing.hooks }
    : {};
  let hasUserHooks = false;
  for (const [eventName, newGroups] of Object.entries(groups)) {
    const current = Array.isArray(hooks[eventName])
      ? (hooks[eventName] as unknown[])
      : [];
    const userGroups = current.filter(
      (group) => !isOmaManagedMiniMaxGroup(group),
    );
    if (userGroups.length > 0) hasUserHooks = true;
    hooks[eventName] = [...userGroups, ...newGroups];
  }
  for (const groupsOfEvent of Object.values(hooks)) {
    if (!Array.isArray(groupsOfEvent)) continue;
    if (groupsOfEvent.some((group) => !isOmaManagedMiniMaxGroup(group))) {
      hasUserHooks = true;
    }
  }
  document.hooks = hooks;

  let enabledWritten = false;
  let activationRequired = true;
  if (options.userScope) {
    if (!("enabled" in document)) {
      if (!hasUserHooks) {
        document.enabled = true;
        enabledWritten = true;
        activationRequired = false;
      }
    } else if (document.enabled === true) {
      activationRequired = false;
    }
  }
  return { document, hasUserHooks, enabledWritten, activationRequired };
}

/**
 * Pure removal: drop oma groups, prune emptied events, keep everything else.
 *
 * mcode rejects a document without a `hooks` object, so an emptied file keeps
 * `hooks: {}` whenever another top-level key survives; `empty` marks the
 * case where nothing but oma content was there and the file can be deleted.
 */
export function planMiniMaxHookRemoval(existing: Record<string, unknown>): {
  document: Record<string, unknown>;
  removed: boolean;
  /** True when nothing but oma content was in the file. */
  empty: boolean;
} {
  if (!isRecord(existing.hooks)) {
    return { document: { ...existing }, removed: false, empty: false };
  }
  const document: Record<string, unknown> = { ...existing };
  const hooks: Record<string, unknown> = { ...existing.hooks };
  let removed = false;
  for (const [eventName, value] of Object.entries(hooks)) {
    if (!Array.isArray(value)) continue;
    const kept = value.filter((group) => !isOmaManagedMiniMaxGroup(group));
    if (kept.length !== value.length) removed = true;
    if (kept.length === 0) delete hooks[eventName];
    else hooks[eventName] = kept;
  }
  const otherKeys = Object.keys(document).filter((key) => key !== "hooks");
  const empty = otherKeys.length === 0 && Object.keys(hooks).length === 0;
  if (Object.keys(hooks).length > 0) document.hooks = hooks;
  else if (empty) delete document.hooks;
  else document.hooks = {};
  return { document, removed, empty };
}

/**
 * Why mcode would reject `document` as a whole, or `null` when it parses.
 * oma never rewrites a file the host would refuse to load.
 */
function documentShapeError(document: Record<string, unknown>): string | null {
  if (document.enabled !== undefined && typeof document.enabled !== "boolean") {
    return 'the top-level "enabled" field is not a boolean';
  }
  if (document.hooks === undefined) return null;
  if (!isRecord(document.hooks)) {
    return 'the top-level "hooks" field is not an object';
  }
  for (const [eventName, groups] of Object.entries(document.hooks)) {
    if (!Array.isArray(groups)) {
      return `hooks for "${eventName}" is not an array`;
    }
    for (const group of groups) {
      if (!isRecord(group) || !Array.isArray(group.hooks)) {
        return `a "${eventName}" entry is not an object with a "hooks" array`;
      }
    }
  }
  return null;
}

function fileMode(path: string, fallback: number): number {
  try {
    return statSync(path).mode & 0o777;
  } catch {
    return fallback;
  }
}

function writeHooksJson(
  path: string,
  document: Record<string, unknown>,
  fallbackMode: number,
): void {
  // mcode keeps a user-scope hooks.json private (0600) and refuses to load a
  // loosened one, so the existing mode is preserved and a new user file is
  // created private. No backup copies: the file may sit next to credentials.
  atomicWriteFileSync(path, `${JSON.stringify(document, null, 2)}\n`, {
    mode: fileMode(path, fallbackMode),
  });
}

function keptInvalid(hooksPath: string, reason: string): MiniMaxHookResult {
  warnUnmergeable(hooksPath, reason);
  return {
    changed: false,
    action: "kept-invalid",
    path: hooksPath,
    activationRequired: true,
    reason,
    clampedEvents: [],
  };
}

/**
 * Install the oma hook chain into the `hooks.json` of one scope.
 *
 * `targetDir` is the project root (project scope) or the mcode data directory
 * (user scope). Idempotent: re-running replaces oma's groups and leaves user
 * content untouched. A file mcode would reject is never rewritten.
 */
export function installMiniMaxHooks(
  sourceDir: string,
  targetDir: string,
  options: MiniMaxHookInstallOptions = {},
): MiniMaxHookResult {
  const userScope = options.userScope === true;
  const configDir = miniMaxConfigDir(targetDir, userScope);
  const hooksPath = join(configDir, MINIMAX_HOOKS_FILE);

  const read = readJsonForMerge(hooksPath);
  if (read.status === "invalid") return keptInvalid(hooksPath, read.reason);
  const existing = read.status === "ok" ? read.value : {};
  const shapeError = documentShapeError(existing);
  if (shapeError) return keptInvalid(hooksPath, shapeError);

  mkdirSync(configDir, { recursive: true });
  const globalWrapperPath = userScope
    ? ensureGlobalHookWrapper(sourceDir)
    : undefined;
  if (!userScope) {
    // Project installs keep the wrapper next to hooks.json so the repository
    // stays self-contained and machine-independent via MINIMAX_HOOKS_DIR.
    atomicWriteFileSync(
      join(configDir, OMA_HOOK_WRAPPER_FILENAME),
      generateOmaHookWrapper(
        safeGetInstallMode() === "global" ? sourceDir : undefined,
      ),
      { mode: 0o755 },
    );
  }
  removeHookCopies(scriptsDir(configDir, userScope));

  const { groups, clampedEvents } = buildMiniMaxHookGroups(
    VARIANT,
    globalWrapperPath,
  );
  const plan = planMiniMaxHookMerge(existing, groups, { userScope });
  const unchanged = JSON.stringify(existing) === JSON.stringify(plan.document);
  if (!unchanged) {
    writeHooksJson(hooksPath, plan.document, userScope ? 0o600 : 0o644);
  }
  if (userScope) {
    // Clean up any old unmodified OMA wrapper copy left inside mcode's data dir.
    removeOldVendorWrapper(configDir, { pruneEmptyDir: false });
  }

  return {
    changed: !unchanged,
    action: unchanged ? "unchanged" : "installed",
    path: hooksPath,
    activationRequired: plan.activationRequired,
    ...(plan.activationRequired
      ? {
          reason: userScope
            ? "hooks.json keeps your own enabled switch or handlers — enable the oma hooks in mcode's hook settings"
            : "project hooks stay disabled until you activate them in mcode's hook settings",
        }
      : {}),
    clampedEvents,
  };
}

/** True when `targetDir` has OMA-managed hooks or wrapper in the given scope. */
export function hasMiniMaxHooks(targetDir: string, userScope = false): boolean {
  const configDir = miniMaxConfigDir(targetDir, userScope);
  if (isOmaWrapperScript(join(configDir, OMA_HOOK_WRAPPER_FILENAME))) {
    return true;
  }
  const read = readJsonForMerge(join(configDir, MINIMAX_HOOKS_FILE));
  if (read.status !== "ok" || !isRecord(read.value.hooks)) return false;
  return Object.values(read.value.hooks).some(
    (groups) =>
      Array.isArray(groups) &&
      groups.some((group) => isOmaManagedMiniMaxGroup(group)),
  );
}

/**
 * Remove oma's hook groups, wrapper and scripts from one scope.
 *
 * Only oma-owned content is deleted: user groups and every other key stay, a
 * user-written `oma-hook.sh` look-alike stays, and a script directory holding
 * anything untracked stays. A missing or unparseable file is a no-op.
 */
export function removeMiniMaxHooks(
  targetDir: string,
  options: MiniMaxHookInstallOptions = {},
): MiniMaxHookResult {
  const userScope = options.userScope === true;
  const configDir = miniMaxConfigDir(targetDir, userScope);
  const hooksPath = join(configDir, MINIMAX_HOOKS_FILE);
  const wrapperPath = join(configDir, OMA_HOOK_WRAPPER_FILENAME);

  let changed = false;
  if (existsSync(hooksPath)) {
    const read = readJsonForMerge(hooksPath);
    if (read.status === "invalid") return keptInvalid(hooksPath, read.reason);
    if (read.status === "ok") {
      const plan = planMiniMaxHookRemoval(read.value);
      if (plan.removed) {
        changed = true;
        if (plan.empty) {
          rmSync(hooksPath, { force: true });
        } else {
          writeHooksJson(hooksPath, plan.document, 0o644);
        }
      }
    }
  }

  if (isOmaWrapperScript(wrapperPath)) {
    rmSync(wrapperPath, { force: true });
    changed = true;
  }
  if (removeHookCopies(scriptsDir(configDir, userScope))) changed = true;

  // A project `.minimax/` that only held oma wiring is pruned; the data
  // directory in user scope is mcode's own and never touched.
  if (!userScope && existsSync(configDir)) {
    try {
      rmdirSync(configDir);
    } catch {
      // Not empty (or not ours to remove) — leave it.
    }
  }

  return {
    changed,
    action: changed ? "removed" : "absent",
    path: hooksPath,
    activationRequired: false,
    clampedEvents: [],
  };
}
