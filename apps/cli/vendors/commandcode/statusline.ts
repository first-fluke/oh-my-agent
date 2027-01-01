/**
 * Command Code status line (HUD) seeding and removal for oh-my-agent.
 *
 * Command Code (verified on 1.98.1; `/statusline` since 1.84.0) has NO free-form
 * `statusLine` command like Claude Code's `statusLine: { type:"command" }`. The
 * row under the input is a structured config stored under the top-level
 * `statusline` key of the user settings file `~/.commandcode/settings.json`
 * (the statusline store reads/writes the user config via `getConfigFile()`;
 * Command Code also layers project `.commandcode/settings.json` and
 * `.commandcode/settings.local.json` for other settings). Custom content only
 * reaches the row through a mod's `cmd.ui.setStatus` segment, which renders in
 * the `legacy-mods` group.
 *
 * Confirmed persisted schema (from `dist/cli.mjs`, `resolveStatuslineConfig` /
 * `parseItems` / the built-in default `v_`):
 *
 *   {
 *     "version": 1,                 // integer; missing defaults to 1; >1 = read-only
 *     "enabled": true,              // optional boolean, defaults to true
 *     "items": [                    // optional; defaults to the full catalog
 *       { "id": "model", "enabled": false },
 *       ...
 *       { "id": "legacy-mods", "enabled": true }
 *     ]
 *   }
 *
 * Item ids (catalog `m_`, 17 built-ins, plus the `legacy-mods` group `g_`), in
 * default order: model, model-reasoning, reasoning, context-used,
 * context-remaining, auto-compact, phase-model, cwd, git-branch, session-name,
 * version, permission-mode, ide, pull-request, taste, background-tasks, hints,
 * then legacy-mods. The host's own default ships the movable text segments
 * (model/context/cwd/...) OFF and the right-pinned phase chip, the placed badge
 * toggles (permission-mode, ide, pull-request, taste, background-tasks, hints)
 * and the mod-status group ON. `parseItem` preserves unknown item fields and
 * `resolveStatuslineConfig` spreads unknown top-level fields, but OMA writes
 * only the documented shape and never relies on an extension marker.
 *
 * Ownership / non-clobber contract:
 *  - OMA seeds its recommended layout ONLY when the `statusline` key is absent.
 *    An existing key — the user's own `/statusline` setup, an invalid value the
 *    host has flagged for hand-fix, or an earlier OMA seed — is never
 *    overwritten. Unrelated settings keys are preserved.
 *  - Removal (`oma uninstall`) deletes the key ONLY when it is deep-equal to the
 *    exact OMA seed. Anything the user configured or changed is left in place;
 *    Command Code falls back to its built-in default when the key is absent.
 */

import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { readJsonForMerge, warnUnmergeable } from "../../utils/merge-read.js";
import { safeWriteJson } from "../../utils/safe-write.js";

export const COMMANDCODE_DIR = ".commandcode";
export const COMMANDCODE_SETTINGS_REL = join(COMMANDCODE_DIR, "settings.json");
export const COMMANDCODE_STATUSELINE_KEY = "statusline";
export const COMMANDCODE_STATUSELINE_VERSION = 1;

/** Mod-provided status segments render under this group id (`g_`). */
export const COMMANDCODE_MODS_GROUP_ID = "legacy-mods";

/**
 * Built-in statusline item ids in Command Code's canonical catalog order
 * (`m_`). The `legacy-mods` group is appended separately.
 */
export const COMMANDCODE_STATUSELINE_ITEM_IDS = [
  "model",
  "model-reasoning",
  "reasoning",
  "context-used",
  "context-remaining",
  "auto-compact",
  "phase-model",
  "cwd",
  "git-branch",
  "session-name",
  "version",
  "permission-mode",
  "ide",
  "pull-request",
  "taste",
  "background-tasks",
  "hints",
] as const;

export type CommandcodeStatuslineItemId =
  (typeof COMMANDCODE_STATUSELINE_ITEM_IDS)[number];

/**
 * Direct OMA HUD (`hud.ts`) field → Command Code built-in item. Fields with no
 * built-in (session cost, rate limits, lines changed, subagent/queue state, the
 * active workflow, tokens, the `[OMA]` label) would need a `cmd.ui.setStatus`
 * mod segment and are not seeded as items.
 */
export const OMA_HUD_TO_BUILTIN: Readonly<
  Record<string, CommandcodeStatuslineItemId>
> = {
  model: "model",
  contextUsedPercent: "context-used",
  gitBranch: "git-branch",
  backgroundTasks: "background-tasks",
  permissionMode: "permission-mode",
};

/**
 * Items Command Code enables in its own built-in default: the right-pinned
 * phase chip, the placed badge toggles, and the mod-status group.
 */
const HOST_DEFAULT_ENABLED: ReadonlySet<string> = new Set([
  "phase-model",
  "permission-mode",
  "ide",
  "pull-request",
  "taste",
  "background-tasks",
  "hints",
  COMMANDCODE_MODS_GROUP_ID,
]);

/**
 * Built-ins OMA additionally turns on to mirror the fields its HUD always
 * showed (model, used-context %, git branch). Background tasks already map to a
 * host-default-on badge; the other OMA HUD fields have no built-in item.
 */
const OMA_HUD_ENABLED: ReadonlySet<string> = new Set([
  "model",
  "context-used",
  "git-branch",
]);

export interface CommandcodeStatuslineItem {
  id: string;
  enabled: boolean;
}

export interface CommandcodeStatuslineConfig {
  version: number;
  enabled: boolean;
  items: CommandcodeStatuslineItem[];
}

/** The exact `statusline` object OMA seeds (and later recognizes for removal). */
export function omaCommandcodeStatusline(): CommandcodeStatuslineConfig {
  const enabled = new Set<string>([
    ...HOST_DEFAULT_ENABLED,
    ...OMA_HUD_ENABLED,
  ]);
  return {
    version: COMMANDCODE_STATUSELINE_VERSION,
    enabled: true,
    items: [
      ...COMMANDCODE_STATUSELINE_ITEM_IDS.map((id) => ({
        id,
        enabled: enabled.has(id),
      })),
      {
        id: COMMANDCODE_MODS_GROUP_ID,
        enabled: enabled.has(COMMANDCODE_MODS_GROUP_ID),
      },
    ],
  };
}

export type SeedAction = "seeded" | "kept-existing";
export type RemoveAction = "removed" | "absent" | "kept-user";

export interface PlanResult<A extends string> {
  settings: Record<string, unknown>;
  action: A;
}

/**
 * Pure seed merge. Returns a NEW settings object with the OMA statusline added
 * only when the `statusline` key is absent. An existing key — including `null`
 * or an invalid value the host has flagged — is left untouched and reported as
 * `kept-existing`; OMA never overwrites a statusline the user (or the host)
 * already owns. Input is not mutated.
 */
export function planCommandcodeStatuslineSeed(
  existing: Record<string, unknown>,
): PlanResult<SeedAction> {
  if (existing[COMMANDCODE_STATUSELINE_KEY] !== undefined) {
    return { settings: existing, action: "kept-existing" };
  }
  return {
    settings: {
      ...existing,
      [COMMANDCODE_STATUSELINE_KEY]: omaCommandcodeStatusline(),
    },
    action: "seeded",
  };
}

/**
 * Pure removal. Deletes the `statusline` key ONLY when it is deep-equal to the
 * exact OMA seed (OMA wrote it and the user never changed it). A missing key is
 * `absent`; anything else — the user's own layout, or an OMA seed the user
 * customized through `/statusline` — is `kept-user` and left in place. Input is
 * not mutated.
 */
export function planCommandcodeStatuslineRemoval(
  existing: Record<string, unknown>,
): PlanResult<RemoveAction> {
  const current = existing[COMMANDCODE_STATUSELINE_KEY];
  if (current === undefined) {
    return { settings: existing, action: "absent" };
  }
  if (isDeepStrictEqual(current, omaCommandcodeStatusline())) {
    const next = { ...existing };
    delete next[COMMANDCODE_STATUSELINE_KEY];
    return { settings: next, action: "removed" };
  }
  return { settings: existing, action: "kept-user" };
}

export type CommandcodeStatuslineAction =
  SeedAction | RemoveAction | "kept-invalid" | "skipped-no-host";

export interface CommandcodeStatuslineResult {
  changed: boolean;
  action: CommandcodeStatuslineAction;
  path: string;
  reason?: string;
}

function userSettingsPath(home: string): string {
  return join(home, COMMANDCODE_SETTINGS_REL);
}

/**
 * Seed the OMA statusline into `~/.commandcode/settings.json` for an install or
 * update. HOME-scoped like the agy/kimi wiring; skipped when Command Code has
 * never been initialized (`~/.commandcode` missing). A settings file that does
 * not parse is left alone (never rewritten from `{}`). `home` is injectable so
 * tests use a temp directory and never touch the real user file.
 */
export function installCommandCodeStatusline(
  home: string = homedir(),
): CommandcodeStatuslineResult {
  const baseDir = join(home, COMMANDCODE_DIR);
  const settingsPath = userSettingsPath(home);

  if (!existsSync(baseDir)) {
    return {
      changed: false,
      action: "skipped-no-host",
      path: settingsPath,
      reason: `${baseDir} not found (Command Code not initialized) — skipped`,
    };
  }

  const read = readJsonForMerge(settingsPath);
  if (read.status === "invalid") {
    warnUnmergeable(settingsPath, read.reason);
    return {
      changed: false,
      action: "kept-invalid",
      path: settingsPath,
      reason: read.reason,
    };
  }

  const base = read.status === "missing" ? {} : read.value;
  const { settings, action } = planCommandcodeStatuslineSeed(base);
  if (action === "kept-existing") {
    return { changed: false, action, path: settingsPath };
  }

  safeWriteJson(settingsPath, settings);
  return { changed: true, action: "seeded", path: settingsPath };
}

/**
 * Revert an OMA-seeded statusline during `oma uninstall`. Removes the key only
 * when it is still exactly the OMA seed; a user-owned or customized statusline
 * is preserved. Missing file / unparseable file are no-ops. `home` is
 * injectable for tests.
 */
export function removeInstalledCommandCodeStatusline(
  home: string = homedir(),
): CommandcodeStatuslineResult {
  const settingsPath = userSettingsPath(home);

  if (!existsSync(settingsPath)) {
    return { changed: false, action: "absent", path: settingsPath };
  }

  const read = readJsonForMerge(settingsPath);
  if (read.status === "invalid") {
    warnUnmergeable(settingsPath, read.reason);
    return {
      changed: false,
      action: "kept-invalid",
      path: settingsPath,
      reason: read.reason,
    };
  }
  if (read.status === "missing") {
    return { changed: false, action: "absent", path: settingsPath };
  }

  const { settings, action } = planCommandcodeStatuslineRemoval(read.value);
  if (action !== "removed") {
    return { changed: false, action, path: settingsPath };
  }

  safeWriteJson(settingsPath, settings);
  return { changed: true, action: "removed", path: settingsPath };
}
