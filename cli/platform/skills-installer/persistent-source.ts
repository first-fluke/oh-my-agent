import { execFileSync } from "node:child_process";
import { statSync } from "node:fs";
import { dirname, isAbsolute, relative, resolve, sep } from "node:path";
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
      { cwd, env, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] },
    )
      .trim()
      .split(/\r?\n/);
    return Boolean(
      gitDir && commonDir && canonicalPath(gitDir) !== canonicalPath(commonDir),
    );
  } catch {
    return false; // Ordinary non-Git installations are supported.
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
    (source === installRoot || !isLinkedWorktree(source))
  );
}
