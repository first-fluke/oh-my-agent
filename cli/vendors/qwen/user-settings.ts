import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { isRecord } from "../../utils/type-guards.js";

/**
 * Whether the user-level `~/.qwen/settings.json` defines `modelProviders`.
 *
 * Qwen Code seals provider model entries: a project-level top-level
 * `model.generationConfig.timeout` is ignored for them and triggers a startup
 * warning, so callers pass this to `applyQwenSettings` as
 * `userModelProviders`. Unreadable or unparsable files count as absent.
 */
export function hasUserQwenModelProviders(home: string = homedir()): boolean {
  const settingsPath = join(home, ".qwen", "settings.json");
  if (!existsSync(settingsPath)) return false;
  try {
    const parsed: unknown = JSON.parse(readFileSync(settingsPath, "utf-8"));
    return (
      isRecord(parsed) &&
      isRecord(parsed.modelProviders) &&
      Object.keys(parsed.modelProviders).length > 0
    );
  } catch {
    return false;
  }
}

export interface QwenFolderTrustSettingResult {
  changed: boolean;
  warned: boolean;
  reason?: string;
}

/**
 * Check and optionally fix `security.folderTrust.enabled` in the user-level
 * `~/.qwen/settings.json`.
 *
 * Qwen Code 0.29.4+ blocks startup in privileged approval modes when this
 * setting is `true` and the project folder is not in `trustedFolders.json`.
 * Setting it to `false` (or leaving it absent) makes Qwen treat all folders
 * as trusted, which is the expected behaviour when oma manages the install.
 *
 * Rules:
 * - Dir absent → skip (Qwen not initialised).
 * - File absent → skip (do not create the file).
 * - File unreadable or not valid JSON → skip without touching it.
 * - `security.folderTrust.enabled` already `false` → nothing to do.
 * - `security.folderTrust.enabled` absent → write `false`, return changed.
 * - `security.folderTrust.enabled` already `true` → warn, do not overwrite.
 *
 * IMPORTANT: Never log or include the file's contents in any message; the
 * file may contain API keys.
 */
export function checkQwenFolderTrustSetting(
  home: string = homedir(),
): QwenFolderTrustSettingResult {
  const qwenDir = join(home, ".qwen");
  const settingsPath = join(qwenDir, "settings.json");

  if (!existsSync(qwenDir)) {
    return { changed: false, warned: false, reason: "qwen not initialized" };
  }
  if (!existsSync(settingsPath)) {
    return { changed: false, warned: false, reason: "settings file absent" };
  }

  let parsed: unknown;
  try {
    parsed = JSON.parse(readFileSync(settingsPath, "utf-8"));
  } catch {
    return {
      changed: false,
      warned: false,
      reason: "could not parse settings.json",
    };
  }

  if (!isRecord(parsed)) {
    return {
      changed: false,
      warned: false,
      reason: "could not parse settings.json",
    };
  }

  const security = parsed.security;
  const folderTrust = isRecord(security) ? security.folderTrust : undefined;
  const enabled = isRecord(folderTrust) ? folderTrust.enabled : undefined;

  if (enabled === true) {
    return { changed: false, warned: true };
  }
  if (enabled === false) {
    return { changed: false, warned: false };
  }

  // Key is absent — set it to false and write back.
  const updated: Record<string, unknown> = { ...parsed };
  const updatedSecurity: Record<string, unknown> = isRecord(security)
    ? { ...security }
    : {};
  const updatedFolderTrust: Record<string, unknown> = isRecord(folderTrust)
    ? { ...folderTrust }
    : {};
  updatedFolderTrust.enabled = false;
  updatedSecurity.folderTrust = updatedFolderTrust;
  updated.security = updatedSecurity;

  writeFileSync(settingsPath, `${JSON.stringify(updated, null, 2)}\n`, "utf-8");
  return { changed: true, warned: false };
}
