/**
 * sync-propose.ts
 *
 * Reads git diff and builds a reverse lookup from DocRefsIndex to identify
 * documentation files that reference changed code. Returns a list of
 * candidate docs with their matched refs.
 *
 * **No LLM calls.** Per the OMA skill pattern (mirrored from oma-scholar):
 * the CLI only emits structured candidates; the host LLM (agent runtime
 * that invoked the skill) reads those candidates plus the diff and drafts
 * patches following the SKILL.md instructions.
 *
 * Returned files exclude obvious-secret paths (`.env*`, `*.pem`, `*.key`,
 * `id_rsa*`) and gitignored entries so downstream consumers (host LLM
 * included) never see those files. Content sanitizers are not applied
 * here because no content leaves this function — only file paths and the
 * doc-side ref metadata.
 *
 * Design: docs/plans/designs/008-oma-docs.md § Sync pipeline
 */

import { execFileSync } from "node:child_process";
import { minimatch } from "minimatch";
import { isPathGitIgnored } from "../../io/gitignore.js";
import type { DocRef, DocRefsIndex } from "../../types/docs.js";

// ---------------------------------------------------------------------------
// Public types
// ---------------------------------------------------------------------------

export interface SyncProposal {
  /** Relative path of the doc that references one or more changed files. */
  doc: string;
  /** Changed files that this doc references. */
  changedFiles: string[];
  /** Matched DocRef entries from the index. */
  matchedRefs: DocRef[];
}

// ---------------------------------------------------------------------------
// Secret-pattern redaction
// ---------------------------------------------------------------------------

/** Files whose names never reach the host LLM. */
const EXCLUDED_FILE_PATTERNS = [".env", ".env.*", "*.pem", "*.key", "id_rsa*"];

const isExcludedByPattern = (file: string): boolean =>
  EXCLUDED_FILE_PATTERNS.some((pattern) =>
    minimatch(file, pattern, { nocase: true, matchBase: true }),
  );

// ---------------------------------------------------------------------------
// Git diff helpers
// ---------------------------------------------------------------------------

/**
 * Get changed file paths for the given diff range.
 * Default: --cached (staged files). If cached is empty, fallback to HEAD~1..HEAD.
 */
function getChangedFiles(repoRoot: string, diffRange?: string): string[] {
  const readDiff = (args: string[]): string[] =>
    execFileSync("git", ["diff", "--name-only", "-z", ...args, "--"], {
      cwd: repoRoot,
      encoding: "utf-8",
      stdio: ["ignore", "pipe", "pipe"],
    })
      .split("\0")
      .filter(Boolean);

  if (diffRange) {
    if (
      diffRange !== "--cached" &&
      diffRange !== "--staged" &&
      (diffRange.startsWith("-") || diffRange.includes("\0"))
    ) {
      throw new Error(
        "Invalid diff range: provide a revision range, --cached, or --staged.",
      );
    }
    try {
      return readDiff([diffRange]);
    } catch (error) {
      throw new Error(`git diff failed for ${JSON.stringify(diffRange)}`, {
        cause: error,
      });
    }
  }

  // Default: try --cached first
  try {
    const files = readDiff(["--cached"]);
    if (files.length > 0) return files;
  } catch {
    // fall through
  }

  // Fallback: HEAD~1..HEAD
  try {
    return readDiff(["HEAD~1..HEAD"]);
  } catch {
    return [];
  }
}

/** True when a doc ref names the changed file, in full or by its last segments. */
function refersTo(ref: DocRef, changedFile: string): boolean {
  if (ref.kind !== "file") return false;
  const target = ref.target.replace(/^\.\//, "");
  return (
    target === changedFile ||
    changedFile.endsWith(`/${target}`) ||
    target.endsWith(`/${changedFile}`)
  );
}

// ---------------------------------------------------------------------------
// Main export
// ---------------------------------------------------------------------------

/**
 * Propose sync patches for docs that reference files changed in the given diff.
 *
 * @param opts.repoRoot - Absolute path to the repository root.
 * @param opts.diffRange - Git diff range (e.g. "HEAD~1..HEAD", "--cached"). Default: auto-detect.
 * @param opts.index - DocRefsIndex from extract.ts (passed in; caller decides freshness).
 * @returns Array of SyncProposal, one per candidate doc. Empty if no docs reference changed files.
 */
export async function proposeSyncPatches(opts: {
  repoRoot: string;
  diffRange?: string;
  index: DocRefsIndex;
}): Promise<SyncProposal[]> {
  const changed = getChangedFiles(opts.repoRoot, opts.diffRange);
  return opts.index.docs
    .flatMap((doc) => {
      const matchedRefs = doc.refs.filter((ref) =>
        changed.some((file) => refersTo(ref, file)),
      );
      if (matchedRefs.length === 0) return [];
      const changedFiles = changed.filter(
        (file) =>
          matchedRefs.some((ref) => refersTo(ref, file)) &&
          !isExcludedByPattern(file) &&
          !isPathGitIgnored(file, opts.repoRoot),
      );
      return [{ doc: doc.path, changedFiles, matchedRefs }];
    })
    .sort((a, b) => a.doc.localeCompare(b.doc));
}
