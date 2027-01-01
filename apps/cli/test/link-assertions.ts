import {
  lstatSync,
  mkdtempSync,
  readlinkSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { isSameFile } from "../../../.agents/hooks/core/fs-utils.js";

/**
 * The file `linkPath` refers to, whatever mechanism `createLink` used, so a test
 * can assert `expect(linkedFile(link, source)).toBe(resolve(source))`:
 * - a symlink (POSIX, or Windows with symlink privilege) yields its resolved
 *   target path;
 * - the Windows hardlink fallback yields `resolve(source)` when both paths have
 *   the same file identity;
 * - anything else (an independent copy or a different file) yields `linkPath`
 *   itself, so the mismatch names the unlinked path.
 */
export function linkedFile(linkPath: string, source: string): string {
  if (lstatSync(linkPath).isSymbolicLink())
    return resolve(dirname(linkPath), readlinkSync(linkPath));
  return isSameFile(linkPath, source) ? resolve(source) : resolve(linkPath);
}

let fileSymlinks: boolean | undefined;

/**
 * Whether this process can create file symlinks (always on POSIX; on Windows
 * only with admin or Developer Mode). Gate symlink-seeding fixtures on this
 * instead of `process.platform` so privileged Windows hosts keep coverage.
 */
export function canCreateFileSymlink(): boolean {
  if (fileSymlinks !== undefined) return fileSymlinks;
  const dir = mkdtempSync(join(tmpdir(), "oma-symlink-probe-"));
  try {
    writeFileSync(join(dir, "target"), "");
    symlinkSync("target", join(dir, "link"), "file");
    fileSymlinks = true;
  } catch {
    fileSymlinks = false;
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
  return fileSymlinks;
}

/** Seed a link as Git checks it out, also on Windows with core.symlinks=false. */
export function seedFileLink(target: string, path: string): void {
  if (canCreateFileSymlink()) {
    symlinkSync(target, path, "file");
    return;
  }
  const text = isAbsolute(target) ? relative(dirname(path), target) : target;
  writeFileSync(path, text.replaceAll("\\", "/"));
}
