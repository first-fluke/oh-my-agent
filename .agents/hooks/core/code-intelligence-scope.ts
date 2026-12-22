// Which search paths the code-intelligence guard leaves to native tools: paths
// outside the project, the provider's own exclusions, and what git ignores.
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { isAbsolute, join, relative, sep } from "node:path";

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

/**
 * Plain paths in `ignored_paths` of `.serena/project.yml`. Entries with a
 * wildcard are skipped, and a negated entry makes the whole list unusable.
 */
function serenaIgnoredPaths(projectDir: string): string[] {
  let yaml: string;
  try {
    yaml = readFileSync(join(projectDir, ".serena", "project.yml"), "utf8");
  } catch {
    return [];
  }
  const block =
    /^ignored_paths:(.*(?:\r?\n[ \t]*(?:[-#].*)?)*)/m.exec(yaml)?.[1] ?? "";
  const entries = [
    ...block.matchAll(
      /(?:^|[[,]|\n[ \t]*-)[ \t]*(?:"([^"\n]*)"|'([^'\n]*)'|([^\s"'[\],#-][^\],#\r\n]*))/g,
    ),
  ].map((m) => (m[1] ?? m[2] ?? m[3] ?? "").trim());
  if (entries.some((entry) => entry.startsWith("!"))) return [];
  return entries
    .map((entry) => entry.replace(/^\//, "").replace(/\/(?:\*\*)?$/, ""))
    .filter((entry) => entry && !/[*?[]/.test(entry));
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
): boolean {
  let ignored: string[] | undefined;
  return (
    roots.length > 0 &&
    roots.every((root) => {
      const path = relative(projectDir, root).split(sep).join("/");
      if (!path) return false;
      if (path === ".." || path.startsWith("../") || isAbsolute(path)) {
        return true;
      }
      ignored ??= serenaIgnoredPaths(projectDir);
      return (
        ignored.some((dir) => path === dir || path.startsWith(`${dir}/`)) ||
        isGitIgnored(projectDir, path)
      );
    })
  );
}
