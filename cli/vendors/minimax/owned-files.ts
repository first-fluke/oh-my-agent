/**
 * Ownership checks shared by the MiniMax Code (mcode) installers.
 *
 * Both the hooks wiring (`hooks.ts`) and the status-line wiring
 * (`statusline.ts`) drop generated files into the mcode data directory or the
 * project's `.minimax/`, so `oma uninstall` has to tell oma-written bytes
 * from anything the user put there.
 */

import {
  type Dirent,
  existsSync,
  readdirSync,
  readFileSync,
  rmSync,
} from "node:fs";
import { join } from "node:path";
import { HOOK_FILES_MANIFEST } from "../../platform/hooks-composer/script-copy.js";
import { contentMatchesHash } from "../../utils/hash.js";

/** Markers every wrapper `generateOmaHookWrapper` emits. */
const WRAPPER_MARKERS = ["OMA_HOOK_WRAPPER", "hook run"];

/** True when `path` holds a wrapper oma generated. */
export function isOmaWrapperScript(path: string): boolean {
  try {
    const text = readFileSync(path, "utf-8");
    return WRAPPER_MARKERS.every((marker) => text.includes(marker));
  } catch {
    return false;
  }
}

/**
 * True when every file in `dir` is one `copyHookScripts` recorded and still
 * matches its recorded hash. An untracked file, a user-modified copy, a
 * subdirectory or a missing ownership record makes it false.
 *
 * @param unrecorded - Names oma rewrites on every link without recording them.
 */
export function isOwnedScriptDir(
  dir: string,
  unrecorded: readonly string[] = [],
): boolean {
  if (!existsSync(dir)) return false;
  let entries: Dirent[];
  try {
    entries = readdirSync(dir, { withFileTypes: true });
  } catch {
    return false;
  }

  const recorded: Record<string, string> = {};
  try {
    const value: unknown = JSON.parse(
      readFileSync(join(dir, HOOK_FILES_MANIFEST), "utf-8"),
    );
    const files =
      typeof value === "object" && value !== null
        ? (value as { files?: unknown }).files
        : undefined;
    if (typeof files !== "object" || files === null) return false;
    for (const [name, hash] of Object.entries(files)) {
      if (typeof hash === "string") recorded[name] = hash;
    }
  } catch {
    // No trustworthy ownership record: nothing here is provably oma's.
    return false;
  }

  for (const entry of entries) {
    if (!entry.isFile()) return false;
    if (entry.name === HOOK_FILES_MANIFEST || unrecorded.includes(entry.name))
      continue;
    const hash = recorded[entry.name];
    if (!hash) return false;
    try {
      if (!contentMatchesHash(readFileSync(join(dir, entry.name)), hash)) {
        return false;
      }
    } catch {
      return false;
    }
  }

  return true;
}

/** Delete `dir` when {@link isOwnedScriptDir}; returns whether it did. */
export function removeOwnedScriptDir(dir: string): boolean {
  if (!isOwnedScriptDir(dir)) return false;
  rmSync(dir, { recursive: true, force: true });
  return true;
}
