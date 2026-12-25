import { homedir } from "node:os";
import { isAbsolute, relative, sep } from "node:path";

/** `path` seen from `root`, or undefined when it is not below it. */
function below(root: string, path: string): string | undefined {
  const rel = relative(root, path);
  // On Windows a path on another drive stays absolute.
  return rel.startsWith("..") || isAbsolute(rel) ? undefined : rel;
}

/** `~/…` for a path below the user's HOME, any other path as it is. */
export function tildePath(path: string): string {
  const fromHome = below(homedir(), path);
  return fromHome ? `~${sep}${fromHome}` : path;
}

/**
 * Format an absolute path for display. Paths under the install root render as
 * `<root>/…`; paths elsewhere in the user's HOME render as `~/…`. Vendors like
 * antigravity, kimi, and Claude workspace trust write outside the root, so a
 * root-relative-only formatter would emit unreadable `../../` chains.
 */
export function displayPath(entryPath: string, installRoot: string): string {
  const fromRoot = below(installRoot, entryPath);
  if (fromRoot === "") return "<root>";
  return fromRoot ? `<root>${sep}${fromRoot}` : tildePath(entryPath);
}
