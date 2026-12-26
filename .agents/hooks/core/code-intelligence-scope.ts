// Which search paths the code-intelligence guard leaves to native tools: paths
// outside the project, and what git ignores.
import { execFileSync } from "node:child_process";
import { isAbsolute, relative, sep } from "node:path";

/** Literal directory prefix of a search glob; leading wildcards give no scope. */
export function searchPathRoot(path: string): string | null {
  path = path.split(sep).join("/");
  if (!path || /[$`\n\r\\{}()!]/.test(path)) return null;
  const parts = path.split("/");
  const wildcard = parts.findIndex((part) => /[*?[]/.test(part));
  if (wildcard < 0) return path;
  if (parts.slice(wildcard).includes("..")) return null;
  return parts.slice(0, wildcard).join("/") || null;
}

/** True when `path` holds nothing but what git ignores, if anything. */
function isGitIgnored(projectDir: string, path: string): boolean {
  try {
    const args = ["ls-files", "-co", "--exclude-standard", "--", path];
    // More output than the buffer holds is an error, and so not ignored.
    return !execFileSync("git", ["--literal-pathspecs", ...args], {
      cwd: projectDir,
      timeout: 1_000,
      maxBuffer: 4096,
      stdio: ["ignore", "pipe", "ignore"],
      windowsHide: true,
    }).length;
  } catch {
    return false;
  }
}

/** True when no search root (absolute path) reaches project source. */
export function isExcludedSearchScope(
  projectDir: string,
  roots: string[],
  /** What git has said about a path. Every other one costs a start of git. */
  known = new Map<string, boolean>(),
): boolean {
  return (
    roots.length > 0 &&
    roots.every((root) => {
      const path = relative(projectDir, root).split(sep).join("/");
      if (!path) return false;
      if (path === ".." || path.startsWith("../") || isAbsolute(path))
        return true;
      const ignored = known.get(path) ?? isGitIgnored(projectDir, path);
      known.set(path, ignored);
      return ignored;
    })
  );
}
