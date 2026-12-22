import { execFileSync } from "node:child_process";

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
