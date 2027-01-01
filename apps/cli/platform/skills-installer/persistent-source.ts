import { readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { canonicalPath, isTransientPath } from "../../utils/persistent-path.js";

export function inside(root: string, target: string): boolean {
  const rel = relative(root, target);
  return (
    rel === "" ||
    (rel !== ".." && !rel.startsWith(`..${sep}`) && !isAbsolute(rel))
  );
}

/**
 * True when `root` lies in a linked Git worktree. Reads `.git` instead of
 * starting git: a global link asks this for every skill of every vendor.
 * A gitfile alone is no evidence (submodules and separate Git directories use
 * it too); only a worktree's metadata names another common directory.
 */
export function isLinkedWorktree(root: string): boolean {
  let directory = canonicalPath(root);
  while (true) {
    let gitDir = join(directory, ".git");
    try {
      if (statSync(gitDir).isFile()) {
        const target = /^gitdir:\s*(.+)\s*$/m.exec(
          readFileSync(gitDir, "utf8"),
        )?.[1];
        if (!target) return true;
        gitDir = resolve(directory, target.trim());
      }
    } catch {
      const parent = dirname(directory);
      if (parent === directory) return false;
      directory = parent;
      continue;
    }
    try {
      const common = readFileSync(join(gitDir, "commondir"), "utf8").trim();
      return canonicalPath(gitDir) !== canonicalPath(resolve(gitDir, common));
    } catch (error) {
      return (error as NodeJS.ErrnoException).code !== "ENOENT";
    }
  }
}

function hasTransientSourceLinks(directory: string): boolean {
  try {
    return readdirSync(directory, { withFileTypes: true }).some((entry) => {
      if (!entry.isSymbolicLink?.()) return false;
      const source = join(directory, entry.name);
      return isTransientPath(source) || isLinkedWorktree(source);
    });
  } catch {
    return false;
  }
}

/** Check before pruning or unlinking anything in a user-global projection. */
export function canProjectSource(
  installRoot: string,
  destination: string,
  source = installRoot,
  global = false,
): boolean {
  if (
    !global &&
    inside(resolve(installRoot), resolve(destination)) &&
    inside(canonicalPath(installRoot), canonicalPath(destination))
  )
    return true;
  return (
    !isTransientPath(installRoot) &&
    !isTransientPath(source) &&
    !isLinkedWorktree(installRoot) &&
    (source === installRoot || !isLinkedWorktree(source)) &&
    !hasTransientSourceLinks(source)
  );
}
