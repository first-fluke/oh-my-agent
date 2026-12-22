import { homedir } from "node:os";
import { relative, sep } from "node:path";

/**
 * Format an absolute path for display. Paths under the install root render as
 * `<root>/…`; paths elsewhere in the user's HOME render as `~/…`. Vendors like
 * antigravity, kimi, and Claude workspace trust write outside the root, so a
 * root-relative-only formatter would emit unreadable `../../` chains.
 */
export function displayPath(entryPath: string, installRoot: string): string {
  const fromRoot = relative(installRoot, entryPath);
  if (fromRoot === "") return "<root>";
  if (!fromRoot.startsWith("..")) {
    return `<root>${sep}${fromRoot}`;
  }

  const fromHome = relative(homedir(), entryPath);
  if (fromHome !== "" && !fromHome.startsWith("..")) {
    return `~${sep}${fromHome}`;
  }

  return entryPath;
}
