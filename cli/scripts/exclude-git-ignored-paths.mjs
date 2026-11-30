import { spawnSync } from "node:child_process";
import { sep } from "node:path";

/** Keep paths visible to Git, including files already tracked in the index. */
export function excludeGitIgnoredPaths(repoRoot, paths) {
  if (paths.length === 0) return paths;

  const gitPaths = paths.map((path) => path.replaceAll(sep, "/"));
  const input = `${gitPaths.join("\0")}\0`;
  const result = spawnSync("git", ["check-ignore", "-z", "--stdin"], {
    cwd: repoRoot,
    encoding: "utf8",
    input,
    maxBuffer: Math.max(1024 * 1024, Buffer.byteLength(input)),
  });

  if (result.error) throw result.error;
  if (result.status === 1) return paths;
  if (result.status !== 0) {
    throw new Error(`git check-ignore failed: ${result.stderr.trim()}`);
  }

  const ignored = new Set(result.stdout.split("\0"));
  return paths.filter((_, index) => !ignored.has(gitPaths[index]));
}
