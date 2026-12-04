import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { canonicalPath, isTransientPath } from "../../utils/persistent-path.js";

function inside(root: string, target: string): boolean {
  const rel = relative(root, target);
  return (
    rel === "" ||
    (rel !== ".." && !rel.startsWith(`..${sep}`) && !isAbsolute(rel))
  );
}

export function isLinkedWorktree(root: string): boolean {
  try {
    const env = { ...process.env };
    delete env.GIT_DIR;
    delete env.GIT_COMMON_DIR;
    delete env.GIT_WORK_TREE;
    const canonicalRoot = canonicalPath(root);
    const cwd = statSync(canonicalRoot).isFile()
      ? dirname(canonicalRoot)
      : canonicalRoot;
    const [gitDir, commonDir] = execFileSync(
      "git",
      ["rev-parse", "--path-format=absolute", "--git-dir", "--git-common-dir"],
      {
        cwd,
        env,
        encoding: "utf8",
        stdio: ["ignore", "pipe", "ignore"],
        timeout: 5000,
      },
    )
      .trim()
      .split(/\r?\n/);
    return Boolean(
      gitDir && commonDir && canonicalPath(gitDir) !== canonicalPath(commonDir),
    );
  } catch {
    // Git may be absent from PATH during a package-runner invocation. A
    // gitfile alone is not evidence of a worktree (submodules and separate
    // Git directories use it too); compare its metadata's commondir instead.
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
        try {
          const common = readFileSync(join(gitDir, "commondir"), "utf8").trim();
          return (
            canonicalPath(gitDir) !== canonicalPath(resolve(gitDir, common))
          );
        } catch (error) {
          return (error as NodeJS.ErrnoException).code !== "ENOENT";
        }
      } catch {
        const parent = dirname(directory);
        if (parent === directory) return false;
        directory = parent;
      }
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
