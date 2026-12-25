import {
  cpSync,
  existsSync,
  mkdirSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import { basename, dirname } from "node:path";

/** Names never copied into an emitted package, at any directory depth. */
export const EXCLUDED_RESOURCE_NAMES = new Set([
  "node_modules",
  // Python writes it when a script of a skill runs in the source tree.
  "__pycache__",
  ".DS_Store",
  ".git",
  "package-lock.json",
  "bun.lock",
  "yarn.lock",
]);

/** Write a package file, creating its directory. Returns the path. */
export function writePackageFile(path: string, content: string): string {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, content);
  return path;
}

/** Write JSON in the repo's two-space style with a trailing newline. */
export function writeJson(path: string, value: unknown): string {
  return writePackageFile(path, `${JSON.stringify(value, null, 2)}\n`);
}

/**
 * Copy a file or directory tree, pruning excluded names and the `skip` path.
 * Returns false when the source does not exist.
 */
export function copyIfPresent(
  source: string,
  dest: string,
  skip?: string,
): boolean {
  if (!existsSync(source)) return false;
  mkdirSync(dirname(dest), { recursive: true });
  cpSync(source, dest, {
    recursive: true,
    force: true,
    filter: (path) =>
      path !== skip && !EXCLUDED_RESOURCE_NAMES.has(basename(path)),
  });
  return true;
}

/** Sorted `.md` file names directly under a directory. */
export function listMarkdownFiles(dir: string): string[] {
  if (!existsSync(dir)) return [];
  return readdirSync(dir, { withFileTypes: true })
    .filter((entry) => entry.isFile() && entry.name.endsWith(".md"))
    .map((entry) => entry.name)
    .sort();
}
