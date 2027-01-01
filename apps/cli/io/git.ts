import { execFileSync, spawnSync } from "node:child_process";

export interface GitResult {
  ok: boolean;
  stdout: string;
  /** All that git and the repository's hooks said, for a person to read. */
  message: string;
}

/** Run a git command that may fail for a reason the user has to know. */
export function runGit(cwd: string, args: string[], input = ""): GitResult {
  const { status, stdout, stderr, error } = spawnSync("git", args, {
    cwd,
    encoding: "utf-8",
    input,
    maxBuffer: 64 * 1024 * 1024,
  });
  return {
    ok: status === 0,
    stdout: stdout ?? "",
    message: [stderr, stdout, error?.message]
      .map((text) => text?.trim())
      .filter(Boolean)
      .join("\n"),
  };
}

/** Output of a git command that has to work; what git says is the error. */
export function git(cwd: string, args: string[], input?: string): string {
  const { ok, stdout, message } = runGit(cwd, args, input);
  if (!ok) throw new Error(message || `git ${args.join(" ")} failed`);
  return stdout.trimEnd();
}

/**
 * Output of a git command, or null when it fails or git is missing. Arguments
 * never pass through a shell, so paths and branch names are safe on any host.
 */
export function tryGit(cwd: string, args: string[]): string | null {
  try {
    return execFileSync("git", args, {
      cwd,
      encoding: "utf-8",
      stdio: ["ignore", "pipe", "ignore"],
      maxBuffer: 64 * 1024 * 1024,
    }).trimEnd();
  } catch {
    return null;
  }
}

export function getHeadCommit(cwd: string): string | null {
  return tryGit(cwd, ["rev-parse", "HEAD"]);
}

/** Names that the default branch may have here, the surest first. */
const DEFAULT_BRANCHES = [
  "origin/HEAD",
  "origin/main",
  "origin/master",
  "main",
  "master",
];

/**
 * The Git command that shows the commits which the default branch does not
 * have, or else the last commit, without anything uncommitted. Null without a
 * commit.
 */
export function committedChangesCommand(cwd: string): string | null {
  const head = getHeadCommit(cwd);
  if (!head) return null;
  let base: string | null = null;
  for (const branch of DEFAULT_BRANCHES)
    base ??= tryGit(cwd, ["merge-base", branch, head]);
  if (!base || base === head)
    base = tryGit(cwd, ["rev-parse", "--verify", "--quiet", `${head}~1`]);
  // The first commit of a repository has nothing to be compared with.
  return base ? `git diff ${base} ${head}` : `git show ${head}`;
}

/** Changes committed after `since`, or the last ten commits and the worktree. */
export function getGitStats(
  cwd: string,
  since?: string,
): {
  filesChanged: number;
  linesAdded: number;
  linesRemoved: number;
} {
  // Old shell: `git diff --stat HEAD~10 2>/dev/null || git diff --stat`.
  // The fallback covers shallow history (<10 commits) and detached states.
  const diffStat = since
    ? tryGit(cwd, ["diff", "--stat", "--end-of-options", since, "HEAD"])
    : (tryGit(cwd, ["diff", "--stat", "HEAD~10"]) ??
      tryGit(cwd, ["diff", "--stat"]));

  if (diffStat) {
    const lines = diffStat.split("\n");
    const summaryLine = lines[lines.length - 1] || "";

    const filesMatch = summaryLine.match(/(\d+) files? changed/);
    const addMatch = summaryLine.match(/(\d+) insertions?\(\+\)/);
    const removeMatch = summaryLine.match(/(\d+) deletions?\(-\)/);

    return {
      filesChanged: filesMatch?.[1] ? parseInt(filesMatch[1], 10) : 0,
      linesAdded: addMatch?.[1] ? parseInt(addMatch[1], 10) : 0,
      linesRemoved: removeMatch?.[1] ? parseInt(removeMatch[1], 10) : 0,
    };
  }
  return { filesChanged: 0, linesAdded: 0, linesRemoved: 0 };
}
