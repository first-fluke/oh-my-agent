import { existsSync, statSync } from "node:fs";
import { dirname, join } from "node:path";

/**
 * The paths without which a project is gone: its root, and the nearest `.git`.
 *
 * The root alone is not enough. Windows keeps a folder that is some process's
 * working directory, and a server that writes its cache can create the folder
 * again. The `.git` of a deleted worktree goes away in both cases.
 */
export function projectPaths(root: string): string[] {
  for (let dir = root; ; dir = dirname(dir)) {
    const git = join(dir, ".git");
    if (existsSync(git)) return [root, git];
    if (dirname(dir) === dir) return [root];
  }
}

/** The first path that does not exist; one that cannot be read still counts. */
export function missingProjectPath(paths: string[]): string | undefined {
  return paths.find((path) => {
    try {
      return !statSync(path, { throwIfNoEntry: false });
    } catch {
      return false;
    }
  });
}
