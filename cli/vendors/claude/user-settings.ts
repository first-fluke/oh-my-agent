import { existsSync, readFileSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { applyEdits, modify } from "jsonc-parser";
import { atomicWriteFileSync } from "../../utils/safe-write.js";
import { isRecord } from "../../utils/type-guards.js";

const FEEDBACK_DRAFTS_KEY = "feedbackDrafts";
const FEEDBACK_DRAFTS_OFF = "off";

/**
 * The user-level Claude Code settings file, `~/.claude/settings.json`. Always
 * the HOME file: a `CLAUDE_CONFIG_DIR` profile is not followed.
 */
export function claudeUserSettingsPath(home: string = homedir()): string {
  return join(home, ".claude", "settings.json");
}

export interface ClaudeFeedbackDraftsSettingResult {
  /** `feedbackDrafts` was written — or would be, under `dryRun`. */
  changed: boolean;
  /** `feedbackDrafts` holds another value, which was left as it is. */
  warned: boolean;
  reason?: string;
}

/**
 * Check and optionally fix `feedbackDrafts` in the user-level
 * `~/.claude/settings.json`; `"off"` turns Claude Code's feedback drafts off.
 *
 * Rules (the same as `checkQwenFolderTrustSetting`):
 * - Dir absent → skip (Claude Code not initialised).
 * - File absent → skip (do not create the file).
 * - File unreadable or not valid JSON → skip without touching it.
 * - `feedbackDrafts` already `"off"` → nothing to do.
 * - `feedbackDrafts` absent → write `"off"`, return changed.
 * - `feedbackDrafts` set to anything else → warn, do not overwrite.
 *
 * The key is inserted into the existing text, so every other key keeps its
 * value, position and formatting; the file mode is kept too. `dryRun` reports
 * the same result without writing.
 *
 * IMPORTANT: Never log or include the file's contents in any message; the
 * file may contain API keys.
 */
export function checkClaudeFeedbackDraftsSetting(
  home: string = homedir(),
  options: { dryRun?: boolean } = {},
): ClaudeFeedbackDraftsSettingResult {
  const settingsPath = claudeUserSettingsPath(home);

  if (!existsSync(join(home, ".claude"))) {
    return { changed: false, warned: false, reason: "claude not initialized" };
  }
  if (!existsSync(settingsPath)) {
    return { changed: false, warned: false, reason: "settings file absent" };
  }

  let text: string;
  let parsed: unknown;
  try {
    text = readFileSync(settingsPath, "utf-8");
    parsed = JSON.parse(text);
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

  if (Object.hasOwn(parsed, FEEDBACK_DRAFTS_KEY)) {
    return {
      changed: false,
      warned: parsed[FEEDBACK_DRAFTS_KEY] !== FEEDBACK_DRAFTS_OFF,
    };
  }

  if (options.dryRun) return { changed: true, warned: false };

  // Key is absent — append it and write back.
  try {
    const next = applyEdits(
      text,
      modify(text, [FEEDBACK_DRAFTS_KEY], FEEDBACK_DRAFTS_OFF, {
        formattingOptions: { insertSpaces: !/^\t/m.test(text), tabSize: 2 },
      }),
    );
    // Atomic swap, no backup copy: the edit is one appended key, and a
    // backup would leave another copy of the user's keys on disk. The swap
    // creates a new file, so the mode is carried over — a settings file the
    // user locked down (0600) must not come back group- or world-readable.
    atomicWriteFileSync(settingsPath, next, {
      mode: statSync(settingsPath).mode & 0o777,
    });
  } catch {
    return {
      changed: false,
      warned: false,
      reason: "could not write settings.json",
    };
  }
  return { changed: true, warned: false };
}
