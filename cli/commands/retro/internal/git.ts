import { formatISO, subDays } from "date-fns";
import { tryGit } from "../../../io/git.js";
import type { TimeWindow } from "../../../utils/time-window.js";

const git = (cwd: string, args: string[]) => tryGit(cwd, args) ?? "";

export const fetchOrigin = (cwd: string) =>
  git(cwd, ["fetch", "origin", "--quiet"]);

export const getGitUserName = (cwd: string) =>
  git(cwd, ["config", "user.name"]) || "Unknown";

/** `origin/<default branch>`, or `origin/main` for a missing or unusual name. */
export function getDefaultBranch(cwd: string): string {
  const ref = git(cwd, ["symbolic-ref", "refs/remotes/origin/HEAD"]);
  const branch = ref.replace("refs/remotes/", "");
  return /^origin\/[\w./-]+$/.test(branch) ? branch : "origin/main";
}

export interface RetroCommit {
  author: string;
  timestamp: number;
  subject: string;
  aiAssisted: boolean;
  files: Array<{
    file: string;
    binary: boolean;
    insertions: number;
    deletions: number;
  }>;
}

/** The new name in numstat's rename notation: `src/{a => b}/x`, `a => b`. */
const renamedTo = (file: string) =>
  file
    .replace(/\{.* => (.*)\}/, "$1")
    .replace(/^.* => /, "")
    .replace("//", "/");

/** A clone made with `--filter`: Git downloads old file contents when it needs them. */
export const isPartialClone = (cwd: string) =>
  git(cwd, ["config", "--get-regexp", "^remote\\..*\\.partialclonefilter$"]) !==
  "";

/**
 * The commits of a window with their files, from one `git log`. It compares old
 * contents to count lines. Without `lines` it reads none, and the counts are 0.
 */
export function getCommits(
  cwd: string,
  window: TimeWindow,
  branch: string,
  lines = true,
): RetroCommit[] {
  const log = git(cwd, [
    "log",
    branch,
    `--since=${window.since}`,
    ...(window.until ? [`--until=${window.until}`] : []),
    ...(lines ? ["--numstat"] : ["--name-only", "--no-renames"]),
    "--format=%x1e%aN%x1f%at%x1f%s%x1f%b%x1f",
  ]);
  return log
    .split("\x1e")
    .slice(1)
    .map((record) => {
      const [author = "", time, subject = "", body = "", stats = ""] =
        record.split("\x1f");
      return {
        author,
        timestamp: Number(time),
        subject,
        aiAssisted:
          /co-authored-by.*(?:noreply@anthropic\.com|copilot|openai)/i.test(
            body,
          ),
        files: Array.from(
          stats.matchAll(/^(?:(\d+|-)\t(\d+|-)\t)?(.+)$/gm),
          ([, added = "", removed = "", file = ""]) => ({
            file: renamedTo(file),
            binary: added === "-",
            insertions: Number(added) || 0,
            deletions: Number(removed) || 0,
          }),
        ),
      };
    });
}

/** Consecutive days with commits up to today; today itself may still be empty. */
export function getShippingStreak(cwd: string, branch: string): number {
  const days = new Set(
    git(cwd, [
      "log",
      branch,
      "--format=%ad",
      "--date=format-local:%Y-%m-%d",
    ]).split("\n"),
  );
  const committed = (ago: number) =>
    days.has(formatISO(subDays(new Date(), ago), { representation: "date" }));
  const first = committed(0) ? 0 : 1;
  let streak = 0;
  while (committed(first + streak)) streak++;
  return streak;
}
