import type { TimeWindow } from "../../../utils/time-window.js";
import {
  getCommits,
  getDefaultBranch,
  getShippingStreak,
  isPartialClone,
  type RetroCommit,
} from "./git.js";

const COMMIT_TYPE =
  /^(feat|fix|docs|style|refactor|test|chore|build|ci|perf)(\(.+\))?!?:/;

export const isTestFile = (path: string) =>
  /(?:test|spec|__tests__|\.test\.|\.spec\.)/i.test(path);

const sum = (values: number[]) => values.reduce((a, b) => a + b, 0);
const percent = (part: number, total: number) =>
  total > 0 ? Math.round((part / total) * 100) : 0;

/** How often each key occurs, most frequent first. */
function tally(keys: string[]): Array<[string, number]> {
  const counts = new Map<string, number>();
  for (const key of keys) counts.set(key, (counts.get(key) ?? 0) + 1);
  return [...counts].sort(([, a], [, b]) => b - a);
}

export interface RetroSession {
  commits: number;
  durationMinutes: number;
  type: "deep" | "medium" | "micro";
}

/** Commits at most `gapMinutes` apart belong to one work session. */
export function detectSessions(
  commits: RetroCommit[],
  gapMinutes = 45,
): RetroSession[] {
  const times = commits.map((commit) => commit.timestamp).sort((a, b) => a - b);
  const groups: number[][] = [];
  for (const time of times) {
    const group = groups.at(-1);
    if (group && time - (group.at(-1) ?? 0) <= gapMinutes * 60)
      group.push(time);
    else groups.push([time]);
  }
  return groups.map((group) => {
    const seconds = (group.at(-1) ?? 0) - (group[0] ?? 0);
    const durationMinutes = Math.max(Math.round(seconds / 60), 1);
    return {
      commits: group.length,
      durationMinutes,
      type:
        durationMinutes >= 50
          ? "deep"
          : durationMinutes >= 20
            ? "medium"
            : "micro",
    };
  });
}

/** Line and test totals of some commits, and where most of their changes are. */
function measure(commits: RetroCommit[]) {
  const files = commits
    .flatMap((commit) => commit.files)
    .filter((file) => !file.binary);
  const insertions = sum(files.map((file) => file.insertions));
  const testLoc = sum(
    files.filter(({ file }) => isTestFile(file)).map((file) => file.insertions),
  );
  const [area = "-", touched = 0] =
    tally(files.map(({ file }) => file.split("/")[0] ?? file))[0] ?? [];
  return {
    commits: commits.length,
    insertions,
    deletions: sum(files.map((file) => file.deletions)),
    testLoc,
    testRatio: percent(testLoc, insertions),
    area,
    focus: percent(touched, files.length),
  };
}

/** Everything the report shows, from one pass over the window's commits. */
export function analyze(cwd: string, window: TimeWindow) {
  const branch = getDefaultBranch(cwd);
  // A partial clone would download the old contents of one commit after the other.
  const lines = !isPartialClone(cwd);
  const counted = (value: number) => (lines ? value : null);
  const commits = getCommits(cwd, window, branch, lines);
  const authors = Object.groupBy(commits, (commit) => commit.author);
  const total = measure(commits);
  const sessions = detectSessions(commits);
  const minutes = sum(sessions.map((session) => session.durationMinutes));
  const hours = commits.map(({ timestamp }) =>
    new Date(timestamp * 1000).getHours(),
  );
  const hourly = Array.from(
    { length: 24 },
    (_, hour) => hours.filter((value) => value === hour).length,
  );
  const snapshot = {
    date: new Date().toISOString(),
    window: window.label,
    metrics: {
      commits: commits.length,
      contributors: Object.keys(authors).length,
      insertions: counted(total.insertions),
      deletions: counted(total.deletions),
      netLoc: counted(total.insertions - total.deletions),
      testLoc: counted(total.testLoc),
      testRatio: counted(total.testRatio),
      activeDays: new Set(
        commits.map(({ timestamp }) =>
          new Date(timestamp * 1000).toISOString().slice(0, 10),
        ),
      ).size,
      sessions: sessions.length,
      deepSessions: sessions.filter(({ type }) => type === "deep").length,
      avgSessionMinutes: Math.round(minutes / (sessions.length || 1)),
      locPerSessionHour: counted(
        Math.round(
          (total.insertions + total.deletions) / ((minutes || 1) / 60) / 50,
        ) * 50,
      ),
      peakHour: hourly.indexOf(Math.max(...hourly)),
      focusScore: total.focus,
      focusArea: total.area,
      streakDays: getShippingStreak(cwd, branch),
      aiAssistedCommits: commits.filter((commit) => commit.aiAssisted).length,
    },
    authors: Object.fromEntries(
      Object.entries(authors).map(([name, own = []]) => {
        const { commits, insertions, deletions, testRatio, area } =
          measure(own);
        return [
          name,
          {
            commits,
            insertions: counted(insertions),
            deletions: counted(deletions),
            testRatio: counted(testRatio),
            topArea: area,
          },
        ];
      }),
    ),
    commitTypes: Object.fromEntries(
      tally(
        commits.map(({ subject }) => COMMIT_TYPE.exec(subject)?.[1] ?? "other"),
      ),
    ),
    hotspots: tally(
      commits.flatMap((commit) => commit.files.map(({ file }) => file)),
    )
      .slice(0, 10)
      .map(([file, count]) => ({ file, count })),
  };
  return { snapshot, sessions, hourly };
}
export type RetroSnapshot = ReturnType<typeof analyze>["snapshot"];
