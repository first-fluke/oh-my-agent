import { appendFileSync, existsSync, readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { OMA_PROJECT_GITIGNORE_PATTERNS } from "../constants/paths.js";
import { isDefinition } from "../utils/definition-link.js";
import { isLinkText } from "../utils/link-text.js";
import { tryGit } from "./git.js";

/** True when `repoRoot` is inside a git work tree (or is one). */
export const isGitRepo = (repoRoot: string): boolean =>
  tryGit(repoRoot, ["rev-parse", "--is-inside-work-tree"]) !== null;

/** Per-path gitignore check. Returns false outside a git repo. */
export const isPathGitIgnored = (absPath: string, repoRoot: string): boolean =>
  tryGit(repoRoot, ["check-ignore", "-q", "--", absPath]) !== null;

/** Every gitignored path under `repoRoot`, absolute; empty outside a repo. */
export function listGitIgnoredPaths(repoRoot: string): Set<string> {
  const flags = "--others --ignored --exclude-standard --directory -z";
  const output = tryGit(repoRoot, ["ls-files", ...flags.split(" ")]) ?? "";
  const paths = output.split("\0").filter(Boolean);
  return new Set(paths.map((path) => resolve(repoRoot, path)));
}

/** True when the path or one of its parents is in `ignored`. */
export function isInIgnoredSet(absPath: string, ignored: Set<string>): boolean {
  if (ignored.has(absPath)) return true;
  const parent = dirname(absPath);
  return parent !== absPath && isInIgnoredSet(parent, ignored);
}

/**
 * Append `patterns` to `<repoRoot>/.gitignore` unless the exact line is there.
 * Does nothing outside a git repo. The header line is written once.
 */
export function ensureGitignored(
  repoRoot: string,
  patterns: string[],
  options: { header?: string } = {},
): void {
  if (!isGitRepo(repoRoot)) return;
  const file = resolve(repoRoot, ".gitignore");
  if (isLinkText(file) || isDefinition(repoRoot, file)) return;
  const existing = existsSync(file) ? readFileSync(file, "utf-8") : "";
  const lines = new Set(existing.split(/\r?\n/).map((line) => line.trim()));
  const missing = (line: string) => line && !lines.has(line);
  const added = [...new Set(patterns.map((line) => line.trim()))].filter(
    missing,
  );
  if (added.length === 0) return;
  const block = [options.header?.trim() ?? "", ...added].filter(missing);
  const gap = existing === "" ? "" : existing.endsWith("\n") ? "\n" : "\n\n";
  appendFileSync(file, `${gap}${block.join("\n")}\n`);
}

export { OMA_PROJECT_GITIGNORE_PATTERNS } from "../constants/paths.js";

/** Keep OMA's runtime files out of commits (install, update, `oma link`). */
export function ensureOmaProjectGitignore(repoRoot: string): void {
  ensureGitignored(repoRoot, [...OMA_PROJECT_GITIGNORE_PATTERNS], {
    header: "# oh-my-agent runtime (local artifacts — do not commit)",
  });
}
