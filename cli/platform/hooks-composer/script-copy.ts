import {
  existsSync,
  lstatSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  rmdirSync,
  rmSync,
  unlinkSync,
} from "node:fs";
import { basename, dirname, join } from "node:path";
import { contentMatchesHash } from "../../utils/hash.js";
import { atomicWriteFileSync } from "../../utils/safe-write.js";

/** Ownership record earlier versions wrote next to the scripts they copied. */
const HOOK_FILES_MANIFEST = ".oma-hook-files.json";

/** Name and hash of each script an earlier version copied into `dir`. */
function readRecord(dir: string): Map<string, string> | undefined {
  try {
    const { files } = JSON.parse(
      readFileSync(join(dir, HOOK_FILES_MANIFEST), "utf8"),
    );
    return new Map(
      Object.entries<string>(files).filter(
        ([name, hash]) => name === basename(name) && typeof hash === "string",
      ),
    );
  } catch {
    return undefined;
  }
}

function isUnchanged(path: string, hash: string | undefined): boolean {
  try {
    return (
      hash !== undefined &&
      lstatSync(path).isFile() &&
      contentMatchesHash(readFileSync(path), hash)
    );
  } catch {
    return false;
  }
}

/**
 * True when `dir` holds nothing but unchanged recorded copies and `own`, the
 * file names oma itself writes there.
 */
export function isOwnedScriptDir(
  dir: string,
  own: readonly string[] = [],
): boolean {
  const names = [...own, HOOK_FILES_MANIFEST];
  const record = readRecord(dir);
  try {
    return readdirSync(dir, { withFileTypes: true }).every(
      (entry) =>
        entry.isFile() &&
        (names.includes(entry.name) ||
          isUnchanged(join(dir, entry.name), record?.get(entry.name))),
    );
  } catch {
    return false;
  }
}

/**
 * Remove the hook scripts earlier versions copied into `dir`: every host now
 * runs them from `.agents/hooks/core` or inside the CLI. A copy the user
 * changed, and any file that is not in the record, stays.
 *
 * @returns whether `dir` held a record.
 */
export function removeHookCopies(dir: string): boolean {
  const record = readRecord(dir);
  if (!record) return false;
  for (const [name, hash] of record) {
    const path = join(dir, name);
    if (isUnchanged(path, hash)) unlinkSync(path);
  }
  rmSync(join(dir, HOOK_FILES_MANIFEST), { force: true });
  try {
    rmdirSync(dir);
  } catch {
    // Other files remain.
  }
  return true;
}

/**
 * Install an in-process bridge as `dest`. A global install binds it to its OMA
 * home, which the host process does not know.
 */
export function installBridge(
  source: string,
  dest: string,
  omaHome?: string,
): void {
  if (!existsSync(source)) return;
  mkdirSync(dirname(dest), { recursive: true });
  const text = readFileSync(source, "utf8");
  atomicWriteFileSync(
    dest,
    omaHome
      ? text.replace(
          'const OMA_HOME = "" as string;',
          () => `const OMA_HOME = ${JSON.stringify(omaHome)};`,
        )
      : text,
  );
}
