/**
 * MiniMax Code (mcode) status line (HUD) wiring for oh-my-agent.
 *
 * mcode's status bar is configured in the profile `config.yaml`
 * (`~/.minimax/config.yaml`, or `MINIMAX_DATA_DIR` / `MAVIS_DATA_DIR`)
 * — see `packages/tui/docs/status-line-config.md` in the public repository:
 *
 *   tui:
 *     statusLine:            # array of item ids, rendered left to right
 *       - current-dir
 *       - custom-command
 *     customStatusLine:
 *       command: bun "/abs/path/hud-minimax.ts"   # required for custom-command
 *       colorMode: ansi                            # keep the HUD's colors
 *
 * `custom-command` is the only extension point: mcode pipes one line of
 * protocol-1 JSON on stdin and renders the first stdout line. `hud-minimax.ts`
 * adapts that payload to the real OMA HUD (`hud.ts`), so mcode shows the same
 * `[OMA]` line as the other vendors.
 *
 * Ownership / non-clobber contract:
 *  - A `tui.statusLine` the user already has is preserved; oma only appends
 *    `custom-command` when it is missing, and never touches a list that
 *    contains `build-mode` (that item takes over the whole bar and the command
 *    would never run).
 *  - `tui.customStatusLine.command` is written only when it is absent or still
 *    the command oma installed. A custom command of the user's own is left
 *    alone, and then oma adds nothing to the status line either.
 *  - Comments and every unrelated key survive: the file is edited as a YAML
 *    document (`yaml`'s `parseDocument`), never re-serialized from a plain
 *    object. The existing file mode is preserved — `config.yaml` can hold API
 *    keys and mcode refuses to load a loosened file.
 *  - Removal deletes only what oma wrote: the `custom-command` item (and the
 *    whole `tui.statusLine` key when it is still exactly oma's seed) plus the
 *    `command` / `colorMode` keys of an oma-owned `customStatusLine`.
 */

import {
  cpSync,
  existsSync,
  mkdirSync,
  readFileSync,
  rmdirSync,
  rmSync,
  statSync,
} from "node:fs";
import { join } from "node:path";
import { parseDocument } from "yaml";
import { removeHookCopies } from "../../platform/hooks-composer/script-copy.js";
import { hostFolder } from "../../utils/host-folder.js";
import { atomicWriteFileSync } from "../../utils/safe-write.js";
import { isRecord } from "../../utils/type-guards.js";

/** Profile config file inside the mcode data directory. */
export const MINIMAX_CONFIG_FILE = "config.yaml";
/** OMA-owned directory inside the mcode data dir holding the HUD scripts. */
export const MINIMAX_HUD_DIR = "oma";
export const MINIMAX_HUD_SCRIPT = "hud-minimax.ts";
/** Core scripts the HUD adapter needs at runtime (`hud.ts` + the adapter). */
export const MINIMAX_HUD_SCRIPTS = ["hud.ts", MINIMAX_HUD_SCRIPT] as const;

export const MINIMAX_CUSTOM_ITEM = "custom-command";
/** Aliases mcode normalizes to `custom-command` (status-line-config.md). */
export const MINIMAX_CUSTOM_ITEM_ALIASES = [MINIMAX_CUSTOM_ITEM, "custom"];
/** Items that take over the whole status bar; the command never runs then. */
export const MINIMAX_BUILD_MODE_IDS = ["build-mode", "status-protocol", "vela"];

/** mcode's own default order when `tui.statusLine` is absent. */
export const MINIMAX_DEFAULT_STATUS_LINE = [
  "current-dir",
  "session-title",
  "git-branch",
  "review-link",
  "plan-mode",
  "approval-mode",
  "model-with-reasoning",
  "context-window",
  "subagent",
  "token-quota",
  "context-remaining",
] as const;

/** The exact list oma seeds (and later recognizes for removal). */
export function omaMiniMaxStatusLine(): string[] {
  return [...MINIMAX_DEFAULT_STATUS_LINE, MINIMAX_CUSTOM_ITEM];
}

/** True for a `customStatusLine.command` oma installed. */
export function isOmaHudCommand(command: unknown): boolean {
  return typeof command === "string" && command.includes(MINIMAX_HUD_SCRIPT);
}

/**
 * The `customStatusLine.command` string for an adapter script path.
 *
 * mcode tokenizes the command like `externalEditorCommand`: no shell on POSIX,
 * so the path is double-quoted and inner quotes/backslashes are escaped.
 */
export function miniMaxHudCommand(scriptPath: string): string {
  const quoted = scriptPath.replace(/([\\"])/g, "\\$1");
  return `bun "${quoted}"`;
}

export type MiniMaxCommandPlan =
  | { action: "write"; command: string }
  | { action: "update"; command: string }
  | { action: "kept-user" };

/** Decide what to do with `tui.customStatusLine` (pure). */
export function planMiniMaxCustomCommand(
  existing: unknown,
  command: string,
): MiniMaxCommandPlan {
  if (!isRecord(existing)) return { action: "write", command };
  const current =
    typeof existing.command === "string" ? existing.command.trim() : "";
  if (!current) return { action: "write", command };
  if (isOmaHudCommand(current)) return { action: "update", command };
  return { action: "kept-user" };
}

export type MiniMaxStatusLinePlan =
  | { action: "seed"; items: string[] }
  | { action: "append"; items: unknown[] }
  | {
      action: "kept";
      reason:
        | "build-mode"
        | "already-listed"
        | "unsupported-shape"
        | "user-command";
    };

/** Decide what to do with `tui.statusLine` (pure). */
export function planMiniMaxStatusLine(
  existing: unknown,
  commandPlan: MiniMaxCommandPlan,
): MiniMaxStatusLinePlan {
  if (commandPlan.action === "kept-user") {
    return { action: "kept", reason: "user-command" };
  }
  if (existing === undefined || existing === null) {
    return { action: "seed", items: omaMiniMaxStatusLine() };
  }
  if (!Array.isArray(existing)) {
    return { action: "kept", reason: "unsupported-shape" };
  }
  const ids = existing.filter(
    (item): item is string => typeof item === "string",
  );
  if (ids.some((id) => MINIMAX_BUILD_MODE_IDS.includes(id))) {
    return { action: "kept", reason: "build-mode" };
  }
  if (ids.some((id) => MINIMAX_CUSTOM_ITEM_ALIASES.includes(id))) {
    return { action: "kept", reason: "already-listed" };
  }
  return { action: "append", items: [...existing, MINIMAX_CUSTOM_ITEM] };
}

export type MiniMaxStatuslineAction =
  | "seeded"
  | "appended"
  | "updated"
  | "kept-existing"
  | "kept-user"
  | "kept-invalid"
  | "skipped-no-host"
  | "skipped-no-scripts"
  | "removed"
  | "absent";

export interface MiniMaxStatuslineResult {
  changed: boolean;
  action: MiniMaxStatuslineAction;
  path: string;
  reason?: string;
}

function statuslineAction(
  statusPlan: MiniMaxStatusLinePlan,
  commandPlan: MiniMaxCommandPlan,
): MiniMaxStatuslineAction {
  if (statusPlan.action === "seed") return "seeded";
  if (statusPlan.action === "append") return "appended";
  if (commandPlan.action === "write" || commandPlan.action === "update") {
    return "updated";
  }
  return commandPlan.action === "kept-user" ? "kept-user" : "kept-existing";
}

function fileMode(path: string, fallback: number): number {
  try {
    return statSync(path).mode & 0o777;
  } catch {
    return fallback;
  }
}

interface LoadedConfig {
  text: string;
  snapshot: Record<string, unknown>;
}

/** Read + parse `config.yaml`; `null` when it exists but does not parse. */
function loadConfig(path: string): LoadedConfig | null {
  const text = existsSync(path) ? readFileSync(path, "utf-8") : "";
  const doc = parseDocument(text);
  if (doc.errors.length > 0) return null;
  const snapshot = doc.toJS();
  return { text, snapshot: isRecord(snapshot) ? snapshot : {} };
}

/**
 * Seed the OMA HUD into the profile `config.yaml` under `home`.
 *
 * Skipped while the mcode data directory does not exist (mcode was never run).
 * `sourceDir` is the oma source root whose `.agents/hooks/core` holds the HUD
 * scripts. `dataDir` defaults to the mcode data directory
 * (`MINIMAX_DATA_DIR` / `MAVIS_DATA_DIR` / `~/.minimax`) and is injectable so
 * tests never touch the real profile.
 */
export function installMiniMaxStatusline(
  sourceDir: string,
  dataDir: string = hostFolder("minimax").install,
): MiniMaxStatuslineResult {
  const configPath = join(dataDir, MINIMAX_CONFIG_FILE);
  if (!existsSync(dataDir)) {
    return {
      changed: false,
      action: "skipped-no-host",
      path: configPath,
      reason: `${dataDir} not found (MiniMax Code not initialized) — skipped`,
    };
  }

  const scripts = join(sourceDir, ".agents", "hooks", "core");
  if (!existsSync(scripts)) {
    return {
      changed: false,
      action: "skipped-no-scripts",
      path: configPath,
      reason: `${scripts} not found — skipped`,
    };
  }

  const hudDir = join(dataDir, MINIMAX_HUD_DIR);

  const loaded = loadConfig(configPath);
  if (!loaded) {
    return {
      changed: false,
      action: "kept-invalid",
      path: configPath,
      reason: "config.yaml does not parse — left unchanged",
    };
  }

  const doc = parseDocument(loaded.text);
  const tui = isRecord(loaded.snapshot.tui) ? loaded.snapshot.tui : {};
  const command = miniMaxHudCommand(join(hudDir, MINIMAX_HUD_SCRIPT));
  const commandPlan = planMiniMaxCustomCommand(tui.customStatusLine, command);
  const statusPlan = planMiniMaxStatusLine(tui.statusLine, commandPlan);

  // Nothing is written when the item would never run (a build-mode list, a
  // shape mcode does not render) or when the user owns the custom command.
  if (statusPlan.action === "kept" && statusPlan.reason !== "already-listed") {
    return {
      changed: false,
      action:
        statusPlan.reason === "user-command" ? "kept-user" : "kept-existing",
      path: configPath,
      reason: statusPlan.reason,
    };
  }

  const current = isRecord(tui.customStatusLine) ? tui.customStatusLine : {};
  let changed = false;
  if (commandPlan.action === "write") {
    doc.setIn(["tui", "customStatusLine"], {
      ...current,
      command,
      colorMode:
        typeof current.colorMode === "string" ? current.colorMode : "ansi",
    });
    changed = true;
  } else if (commandPlan.action === "update" && current.command !== command) {
    doc.setIn(["tui", "customStatusLine", "command"], command);
    changed = true;
  }
  if (statusPlan.action === "seed" || statusPlan.action === "append") {
    doc.setIn(["tui", "statusLine"], statusPlan.items);
    changed = true;
  }
  if (!changed) {
    return { changed: false, action: "kept-existing", path: configPath };
  }

  removeHookCopies(hudDir);
  mkdirSync(hudDir, { recursive: true });
  for (const script of MINIMAX_HUD_SCRIPTS) {
    cpSync(join(scripts, script), join(hudDir, script), { dereference: true });
  }
  atomicWriteFileSync(configPath, doc.toString(), {
    mode: fileMode(configPath, 0o600),
  });
  return {
    changed: true,
    action: statuslineAction(statusPlan, commandPlan),
    path: configPath,
  };
}

/**
 * Revert an oma-installed HUD during `oma uninstall`.
 *
 * Only oma-owned content is removed: a `custom-command` item and an
 * oma-installed `customStatusLine.command` (plus the `colorMode` oma wrote
 * with it). A custom HUD of the user's own, and every other key and comment,
 * stay. `home` is injectable for tests.
 */
export function removeInstalledMiniMaxStatusline(
  dataDir: string = hostFolder("minimax").install,
): MiniMaxStatuslineResult {
  const configPath = join(dataDir, MINIMAX_CONFIG_FILE);
  // The HUD scripts are oma's whatever the config says now.
  const hudDir = join(dataDir, MINIMAX_HUD_DIR);
  removeHookCopies(hudDir);
  for (const script of MINIMAX_HUD_SCRIPTS) {
    rmSync(join(hudDir, script), { force: true });
  }
  try {
    rmdirSync(hudDir);
  } catch {
    // Absent, or holds files that are not oma's.
  }
  if (!existsSync(configPath)) {
    return { changed: false, action: "absent", path: configPath };
  }
  const loaded = loadConfig(configPath);
  if (!loaded) {
    return {
      changed: false,
      action: "kept-invalid",
      path: configPath,
      reason: "config.yaml does not parse — left unchanged",
    };
  }

  const tui = isRecord(loaded.snapshot.tui) ? loaded.snapshot.tui : {};
  const custom = isRecord(tui.customStatusLine) ? tui.customStatusLine : {};
  if (!isOmaHudCommand(custom.command)) {
    return {
      changed: false,
      action: "kept-user",
      path: configPath,
      reason: "tui.customStatusLine.command is not the oma HUD — left as it is",
    };
  }

  const doc = parseDocument(loaded.text);

  doc.deleteIn(["tui", "customStatusLine", "command"]);
  if (custom.colorMode === "ansi") {
    doc.deleteIn(["tui", "customStatusLine", "colorMode"]);
  }
  const remainingCustom = { ...custom };
  delete remainingCustom.command;
  if (custom.colorMode === "ansi") delete remainingCustom.colorMode;
  const removedCustom = Object.keys(remainingCustom).length === 0;
  if (removedCustom) doc.deleteIn(["tui", "customStatusLine"]);

  let removedStatusLine = false;
  const statusLine = tui.statusLine;
  if (Array.isArray(statusLine)) {
    const seed = omaMiniMaxStatusLine();
    const isOmaSeed =
      statusLine.length === seed.length &&
      statusLine.every((item, index) => item === seed[index]);
    if (isOmaSeed) {
      doc.deleteIn(["tui", "statusLine"]);
      removedStatusLine = true;
    } else {
      const filtered = statusLine.filter(
        (item) =>
          typeof item !== "string" ||
          !MINIMAX_CUSTOM_ITEM_ALIASES.includes(item),
      );
      if (filtered.length !== statusLine.length) {
        if (filtered.length === 0) {
          doc.deleteIn(["tui", "statusLine"]);
          removedStatusLine = true;
        } else {
          doc.setIn(["tui", "statusLine"], filtered);
        }
      }
    }
  }

  const remainingTui = Object.keys(tui).filter(
    (key) =>
      !(key === "customStatusLine" && removedCustom) &&
      !(key === "statusLine" && removedStatusLine),
  );
  if (remainingTui.length === 0) doc.deleteIn(["tui"]);

  atomicWriteFileSync(configPath, doc.toString(), {
    mode: fileMode(configPath, 0o600),
  });
  return { changed: true, action: "removed", path: configPath };
}
