import { existsSync, readdirSync, rmSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { basename, dirname, join, relative, resolve, sep } from "node:path";
import { omaHome, omaPaths } from "../utils/oma-home.js";

export { AGENTS_BACKUP_DIR } from "../constants/paths.js";

const isHome = (dir: string) =>
  [omaHome(), homedir()].some((root) => resolve(root) === resolve(dir));

/** Project-local backup root, or the common OMA backup root for global files. */
export function backupRoot(cwd: string): string {
  return isHome(cwd) ? omaPaths().backup : join(cwd, ".agents", "backup");
}

/** Example: `backupPathFromRoot(cwd, "010-rename-preset", "oma-config.yaml")`. */
export function backupPathFromRoot(cwd: string, ...segments: string[]): string {
  return join(backupRoot(cwd), ...segments);
}

/** Nearest folder above the file that has an `.agents/`, or is a home folder. */
export function findProjectRoot(targetPath: string): string | null {
  const dir = dirname(targetPath);
  if (dir === targetPath) return null;
  return isHome(dir) || existsSync(join(dir, ".agents"))
    ? dir
    : findProjectRoot(dir);
}

/** Subdirectory of the backup root that holds safe-write copies. */
const SAFE_WRITE_BACKUP_DIR = "safe-write";

/**
 * Where the backups of `targetPath` live: the project's safe-write folder,
 * under the project-relative path with separators flattened to `__`, or dotfiles
 * beside a file outside any project. `original` is written once and never
 * rotated out, so the pre-oma version stays recoverable.
 */
export function resolveSafeWriteBackup(targetPath: string) {
  const root = findProjectRoot(targetPath);
  const dir = root
    ? join(backupRoot(root), SAFE_WRITE_BACKUP_DIR)
    : dirname(targetPath);
  const name = root
    ? relative(root, targetPath).split(sep).join("__")
    : `.${basename(targetPath)}`;
  return {
    dir,
    prefix: `${name}.backup-`,
    original: join(dir, `${name}.original`),
  };
}

/** Age after which migration snapshots and stack copies are removed. */
const BACKUP_MAX_AGE_MS = 30 * 24 * 60 * 60 * 1000;

/** Age out old snapshots; the safe-write trail has its own retention. */
export function pruneBackupRoot(cwd: string): void {
  const root = backupRoot(cwd);
  for (const name of existsSync(root) ? readdirSync(root) : []) {
    if (name === SAFE_WRITE_BACKUP_DIR) continue;
    const path = join(root, name);
    try {
      if (Date.now() - statSync(path).mtimeMs >= BACKUP_MAX_AGE_MS)
        rmSync(path, { recursive: true, force: true });
    } catch {
      // best-effort: leave anything we cannot inspect or delete
    }
  }
}
