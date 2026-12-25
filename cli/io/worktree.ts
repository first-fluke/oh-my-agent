/**
 * worktree.ts
 *
 * Git worktree isolation for `oma agent spawn --isolation=worktree`.
 *
 * Creates a fresh worktree + branch per spawn so parallel agents do not
 * step on each other's working tree. A spawn never merges: after the agent
 * exits we surface the path + branch, and the user commits and merges, or
 * discards. For the tasks of a plan, `oma run merge` does both and asks first.
 *
 * Requires the host repo to be a git checkout. Non-git directories
 * error out instead of silently falling back to in-place execution.
 */

import { existsSync, mkdirSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { git } from "./git.js";
import { isGitRepo } from "./gitignore.js";

export interface WorktreeHandle {
  path: string;
  branch: string;
  base: string;
}

/** Sanitize an arbitrary identifier for safe inclusion in a branch name. */
export function sanitize(input: string): string {
  return input.replace(/[^A-Za-z0-9._-]/g, "-").slice(0, 64);
}

/**
 * Create an isolated git worktree for a spawn.
 *
 * Path:   ${tmpdir}/oma-worktrees/{sessionId}/{agentId}
 * Branch: oma/{sessionId}/{agentId} (created off the current HEAD)
 *
 * Throws when:
 *   - the source repo is not a git checkout
 *   - the target worktree path already exists
 *   - git worktree add fails (e.g., branch name already taken)
 */
export function createWorktree(
  sessionId: string,
  agentId: string,
  sourceRepo: string = process.cwd(),
): WorktreeHandle {
  if (!isGitRepo(sourceRepo)) {
    throw new Error(
      `--isolation=worktree requires a git repository; ${sourceRepo} is not one.`,
    );
  }

  const safeSession = sanitize(sessionId);
  const safeAgent = sanitize(agentId);
  const wtRoot = path.join(tmpdir(), "oma-worktrees", safeSession);
  const wtPath = path.join(wtRoot, safeAgent);
  const branch = `oma/${safeSession}/${safeAgent}`;
  const base = git(sourceRepo, ["rev-parse", "--abbrev-ref", "HEAD"]);

  if (existsSync(wtPath)) {
    throw new Error(
      `Worktree path already exists: ${wtPath}. Remove it or pick a unique sessionId.`,
    );
  }

  mkdirSync(wtRoot, { recursive: true });
  git(sourceRepo, ["worktree", "add", "-b", branch, wtPath]);

  return { path: wtPath, branch, base };
}

/**
 * What the spawner prints after the child exits. Agents leave their work
 * uncommitted, so a merge of the branch alone brings nothing.
 * Intentionally does NOT remove the worktree; the user merges or discards.
 */
export function formatWorktreeSummary(handle: WorktreeHandle): string {
  const worktree = JSON.stringify(handle.path);
  return [
    `worktree: ${handle.path}`,
    `branch: ${handle.branch} (from ${handle.base})`,
    `review: git -C ${worktree} status --short`,
    `commit: git -C ${worktree} add <the task's files> && git -C ${worktree} commit`,
    `merge (after the commit): git merge ${handle.branch}`,
    `discard (loses uncommitted work): git worktree remove ${worktree} --force && git branch -D ${handle.branch}`,
  ].join("\n");
}

export interface Worktree {
  /** Real path, so that two spellings of one folder compare equal. */
  path: string;
  head: string;
  /** Null when no branch is checked out there. */
  branch: string | null;
}

/** The worktrees of the repository around `cwd` whose folder still exists. */
export function listWorktrees(cwd: string): Worktree[] {
  return git(cwd, ["worktree", "list", "--porcelain"])
    .split(/\r?\n\r?\n/)
    .flatMap((block) => {
      const field = (name: string) =>
        block.match(new RegExp(`^${name} (.+)$`, "m"))?.[1]?.trimEnd();
      const folder = field("worktree");
      const head = field("HEAD");
      if (!folder || !head || !existsSync(folder)) return [];
      const branch = field("branch")?.replace(/^refs\/heads\//, "") ?? null;
      return [{ path: realpathSync.native(folder), head, branch }];
    });
}

export interface WorktreeStatus {
  /** Changed, new and deleted files that no commit has. */
  uncommitted: string[];
  /** Those among them that `git add` still has to see. */
  unstaged: string[];
  /** Those among them that Git does not track. */
  untracked: string[];
  /** Ignored files and folders. */
  ignored: string[];
}

/** Paths from the root of the worktree; a folder ends with "/". */
export function worktreeStatus(cwd: string): WorktreeStatus {
  const options =
    "--porcelain -z --no-renames --untracked-files=all --ignored=matching";
  const status: WorktreeStatus = {
    uncommitted: [],
    unstaged: [],
    untracked: [],
    ignored: [],
  };
  for (const entry of git(cwd, ["status", ...options.split(" ")]).split("\0")) {
    const file = entry.slice(3);
    if (!file) continue;
    if (entry.startsWith("!!")) {
      status.ignored.push(file);
      continue;
    }
    status.uncommitted.push(file);
    if (entry[1] !== " ") status.unstaged.push(file);
    if (entry.startsWith("??")) status.untracked.push(file);
  }
  return status;
}
