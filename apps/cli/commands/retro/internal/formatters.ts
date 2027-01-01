import {
  isTestFile,
  type RetroSession,
  type RetroSnapshot,
} from "./analysis.js";

export const bar = (count: number, max: number, width = 30) =>
  "█".repeat(max === 0 ? 0 : Math.round((count / max) * width));

export function fmtHourlyHistogram(hours: number[]): string {
  const max = Math.max(...hours, 1);
  return (
    hours
      .map((count, hour) =>
        count
          ? `  ${String(hour).padStart(2)}:00  ${String(count).padStart(3)}  ${bar(count, max, 20)}`
          : "",
      )
      .filter(Boolean)
      .join("\n") || "  (no commits)"
  );
}

export function fmtMetricsTable(metrics: RetroSnapshot["metrics"]): string {
  const counted = metrics.netLoc !== null;
  return [
    ["Commits", metrics.commits],
    ["Contributors", metrics.contributors],
    ...(counted
      ? [
          ["Insertions", `+${metrics.insertions}`],
          ["Deletions", `-${metrics.deletions}`],
          ["Net LOC", metrics.netLoc],
          ["Test LOC (ins)", metrics.testLoc],
          ["Test ratio", `${metrics.testRatio}%`],
        ]
      : [["Lines", "not counted in a partial clone"]]),
    ["Active days", metrics.activeDays],
    ["Sessions", metrics.sessions],
    ["Deep sessions", metrics.deepSessions],
    ["Avg session", `${metrics.avgSessionMinutes} min`],
    ...(counted ? [["LOC/session-hour", metrics.locPerSessionHour]] : []),
    ["Peak hour", `${metrics.peakHour}:00`],
    ["Focus score", `${metrics.focusScore}% (${metrics.focusArea})`],
    ["Streak", `${metrics.streakDays} days`],
    ["AI-assisted", metrics.aiAssistedCommits],
  ]
    .map(([key, value]) => `  ${String(key).padEnd(20)} ${value}`)
    .join("\n");
}

export function fmtLeaderboard(
  authors: RetroSnapshot["authors"],
  currentUser: string,
): string {
  const row = (name: string, commits: string, loc: string, area: string) =>
    `  ${name.padEnd(24)} ${commits.padStart(7)}   ${loc.padStart(14)}   ${area}`;
  return [
    row("Contributor", "Commits", "+/-", "Top area"),
    row("-".repeat(24), "-".repeat(7), "-".repeat(14), "-".repeat(15)),
    ...Object.entries(authors)
      .sort(
        ([a, x], [b, y]) =>
          Number(b === currentUser) - Number(a === currentUser) ||
          y.commits - x.commits,
      )
      .map(([name, stats]) =>
        row(
          name === currentUser ? `You (${name})` : name,
          String(stats.commits),
          stats.insertions === null
            ? "-"
            : `+${stats.insertions}/-${stats.deletions}`,
          stats.topArea,
        ),
      ),
  ].join("\n");
}

const DELTAS = [
  ["Commits", "commits", ""],
  ["Test ratio", "testRatio", "%"],
  ["Sessions", "sessions", ""],
  ["Deep sessions", "deepSessions", ""],
  ["LOC/session-hour", "locPerSessionHour", ""],
  ["Focus score", "focusScore", "%"],
  ["Streak", "streakDays", "d"],
] as const;

export function fmtDelta(
  current: RetroSnapshot,
  previous: RetroSnapshot,
): string {
  const rows = DELTAS.flatMap(([label, key, unit]) => {
    const [from, to] = [previous.metrics[key], current.metrics[key]];
    if (from === null || to === null) return [];
    const diff = to - from;
    const change = diff > 0 ? `↑+${diff}` : `${diff < 0 ? "↓" : "→"}${diff}`;
    return `  ${label.padEnd(20)} ${from}${unit}  →  ${to}${unit}  ${change}${unit}`;
  });
  return [
    `  ${"Metric".padEnd(20)} Change`,
    `  ${"-".repeat(20)} ${"-".repeat(35)}`,
    ...rows,
  ].join("\n");
}

export function fmtSessions(
  sessions: RetroSession[],
  avgMinutes: number,
): string {
  const count = (type: RetroSession["type"]) =>
    sessions.filter((session) => session.type === type).length;
  const total = sessions.reduce((sum, { durationMinutes: m }) => sum + m, 0);
  return [
    `  Total sessions:    ${sessions.length}`,
    `  Deep (50+ min):    ${count("deep")}`,
    `  Medium (20-50):    ${count("medium")}`,
    `  Micro (<20 min):   ${count("micro")}`,
    `  Total active time: ${Math.floor(total / 60)}h ${total % 60}m`,
    `  Avg session:       ${avgMinutes} min`,
  ].join("\n");
}

export function fmtHotspots(hotspots: RetroSnapshot["hotspots"]): string {
  return hotspots
    .map(
      ({ file, count }, index) =>
        `  ${String(index + 1).padStart(2)}. ${file} (${count}x)${isTestFile(file) ? " [test]" : ""}${count >= 5 ? " [churn]" : ""}`,
    )
    .join("\n");
}

export function fmtCommitTypes({
  commitTypes,
  metrics: { commits },
}: RetroSnapshot): string {
  return Object.entries(commitTypes)
    .map(([type, count]) => {
      const share = String(Math.round((count / commits) * 100)).padStart(2);
      return `  ${type.padEnd(12)} ${String(count).padStart(4)}  (${share}%)  ${bar(count, commits, 25)}`;
    })
    .join("\n");
}

export function fmtTweetable({ date, window, metrics }: RetroSnapshot): string {
  const { netLoc, testRatio } = metrics;
  const lines =
    netLoc === null
      ? ""
      : `${netLoc > 0 ? "+" : ""}${netLoc} LOC, ${testRatio}% tests, `;
  return `${date.slice(0, 10)} (${window}): ${metrics.commits} commits (${metrics.contributors} contrib), ${lines}peak: ${metrics.peakHour}:00 | Streak: ${metrics.streakDays}d`;
}
