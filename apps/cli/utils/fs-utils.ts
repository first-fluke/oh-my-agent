import * as fs from "node:fs";
import { dirname, join, parse, resolve, sep } from "node:path";
import { resolveProjectRoot as resolveSharedProjectRoot } from "../../../.agents/hooks/core/fs-utils.js";

/**
 * Normalize a filesystem path to POSIX (forward-slash) form so reason strings,
 * cache keys, and report output stay platform-independent on Windows.
 */
export function toPosixPath(p: string): string {
  return sep === "/" ? p : p.split(sep).join("/");
}

/** Whether the path itself is a link. False when it does not exist. */
export function isLink(path: string): boolean {
  try {
    return fs.lstatSync(path).isSymbolicLink();
  } catch {
    return false;
  }
}

/** Whether there is a folder at the path, or a link to one. */
export function isFolder(path: string): boolean {
  try {
    return fs.statSync(path).isDirectory();
  } catch {
    return false;
  }
}

/**
 * Remove path if it exists as a symlink or file (not a real directory).
 * Handles re-installation where symlinks from a previous install
 * conflict with directory copies.
 */
export function clearNonDirectory(path: string): void {
  try {
    if (!fs.lstatSync(path).isDirectory()) {
      fs.unlinkSync(path);
    }
  } catch {
    // Path doesn't exist
  }
}

/**
 * Resolve the OMA project root for ambient (cwd-based) filesystem I/O.
 *
 * CLI commands that write `.agents/` state historically anchored on a bare
 * `process.cwd()`, so invoking `oma` with a working directory inside a
 * monorepo sub-package (e.g. `apps/api` during a per-app build/lint/test, or
 * a subagent scoped to that package) materialized a *stray* `apps/api/.agents/`
 * runtime tree instead of writing to the repo-level `.agents/`.
 *
 * Delegates to the resolver the hooks use (`.agents/hooks/core/fs-utils.ts`),
 * so `oma goal:set` and the Stop hook agree on one root: the nearest
 * directory whose `.agents/` holds an install marker, bounded by the enclosing
 * git root; else that git root; else `startDir`. A marker-less `.agents/`
 * (stray runtime output) never counts.
 */
export function resolveProjectRoot(startDir: string = process.cwd()): string {
  return resolveSharedProjectRoot(startDir);
}

/**
 * Walk up from `startDir` to the filesystem root looking for
 * `<dir>/<relativePath>`; return the first existing match or null. The root
 * directory itself is not checked (matches the historical behavior of the
 * per-module copies this consolidates).
 */
export function findFileUpwards(
  startDir: string,
  relativePath: string,
): string | null {
  let current = resolve(startDir);
  const root = parse(current).root;
  while (current !== root) {
    const candidate = join(current, relativePath);
    if (fs.existsSync(candidate)) return candidate;
    current = dirname(current);
  }
  return null;
}
