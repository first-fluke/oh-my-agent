/**
 * Migration 043: Remove files oma no longer ships.
 *
 * `oma update` overwrites shipped files but never prunes one that stopped
 * shipping. The rows in `retired-files-rows.ts` name a file by hand. The
 * list beside this file, `043-retired-files.json`, covers every path an older
 * release had; a row is no longer needed for those. The vendor commands and
 * skill links that point at a removed file are pruned by the link step and by
 * `removeOldEntries`.
 *
 * Only released contents are removed: a project file that reuses the path does
 * not match `shipped` and stays.
 */

import {
  lstatSync,
  readdirSync,
  readFileSync,
  rmdirSync,
  rmSync,
  unlinkSync,
} from "node:fs";
import { homedir } from "node:os";
import { basename, dirname, join, relative } from "node:path";
import { isDefinition } from "../../utils/definition-link.js";
import { normalizeLineEndings, sha256Hex } from "../../utils/hash.js";
import olderReleases from "./043-retired-files.json";
import type { Migration } from "./index.js";
import { RETIRED_FILES, type RetiredFile } from "./retired-files-rows.js";
import { allowsVendor, type MigrationContext } from "./vendor-scope.js";

function isShipped({ shipped }: RetiredFile, path: string): boolean {
  if (!lstatSync(path).isFile()) return false;
  const content = normalizeLineEndings(readFileSync(path, "utf-8"));
  return shipped instanceof RegExp
    ? shipped.test(content)
    : shipped.has(sha256Hex(content));
}

/**
 * Files of older releases that oma no longer ships, by path and by the first
 * 16 characters of the hash of every content they ever had.
 * `apps/cli/scripts/generate-retired-files.ts` writes the list from the history of
 * this repository.
 */
const OLDER_RELEASES: Record<string, readonly string[]> = olderReleases;

/** Never a skill folder itself, and never a folder above it (except empty `.agents/workflows`). */
function mayRemoveFolder(root: string, folder: string): boolean {
  const parts = relative(root, folder).split(/[\\/]/);
  if (parts[0] !== ".agents") return false;
  if (parts.length === 2) return parts[1] === "workflows";
  if (parts.length < 3) return false;
  return !(parts[1] === "skills" && parts.length === 3);
}

/** Remove the folders that a removed file leaves empty. */
function removeEmptyFolders(root: string, from: string): void {
  let folder = from;
  while (mayRemoveFolder(root, folder)) {
    try {
      rmdirSync(folder);
    } catch {
      // The folder still holds files of the project.
      return;
    }
    folder = dirname(folder);
  }
}

/** Whether the folder of a `.gitignore` holds nothing but the file itself. */
function isLastInFolder(file: string): boolean {
  return readdirSync(dirname(file)).every((name) => name === basename(file));
}

/**
 * Remove the files of older releases that a project still holds, and return
 * one line about all of them. A file the user changed stays, and so does a
 * path that no release ever had.
 *
 * A `.gitignore` is looked at after every other file and goes only when it is
 * the last thing in its folder: `oma video doctor --install` of older releases
 * installed a package inside `.agents/skills/oma-video/resources/remotion`,
 * and only the `.gitignore` of that folder keeps `node_modules` out of Git.
 */
export function removeOlderReleaseFiles(
  cwd: string,
  list: Record<string, readonly string[]> = OLDER_RELEASES,
): string | undefined {
  let removed = 0;
  const files = Object.entries(list).map(([path, hashes]) => {
    const file = join(cwd, path);
    return { file, hashes, ignore: basename(file) === ".gitignore" };
  });
  for (const { file, hashes, ignore } of [
    ...files.filter((entry) => !entry.ignore),
    ...files.filter((entry) => entry.ignore),
  ]) {
    try {
      // A link or a folder is not a file of a release.
      if (!lstatSync(file).isFile()) continue;
      const content = normalizeLineEndings(readFileSync(file, "utf-8"));
      if (!hashes.includes(sha256Hex(content).slice(0, 16))) continue;
      if (ignore && !isLastInFolder(file)) continue;
      unlinkSync(file);
    } catch {
      // Missing, unreadable or protected: leave it as it is.
      continue;
    }
    removed++;
    removeEmptyFolders(cwd, dirname(file));
  }
  return removed === 0
    ? undefined
    : `removed ${removed} files of older releases that OMA no longer ships`;
}

export const migrateRemoveRetiredFiles: Migration = {
  name: "043-remove-retired-files",
  up(cwd: string, ctx?: MigrationContext): string[] {
    const actions: string[] = [];
    for (const file of RETIRED_FILES) {
      if (file.vendor && !allowsVendor(ctx, file.vendor)) continue;
      const path = join(file.home ? homedir() : cwd, file.path);
      try {
        if (file.vendor && isDefinition(cwd, path)) continue;
        if (!isShipped(file, path)) continue;
        rmSync(file.folder ? dirname(path) : path, { recursive: true });
      } catch {
        // Missing, unreadable or protected: leave it as it is.
        continue;
      }
      actions.push(
        `${file.home ? "~/" : ""}${file.path} (removed ${file.note})`,
      );
      try {
        let parent = dirname(path);
        for (let left = file.emptyParents ?? 0; left > 0; left--) {
          rmdirSync(parent);
          parent = dirname(parent);
        }
      } catch {
        // The folder still holds project files.
      }
    }
    const older = removeOlderReleaseFiles(cwd);
    if (older) actions.push(older);
    return actions;
  },
};
