import * as p from "@clack/prompts";
import pc from "picocolors";
import { getCompareWindows, parseTimeWindow } from "../../utils/time-window.js";
import { analyze, type RetroSnapshot } from "./internal/analysis.js";
import {
  fmtCommitTypes,
  fmtDelta,
  fmtHotspots,
  fmtHourlyHistogram,
  fmtLeaderboard,
  fmtMetricsTable,
  fmtSessions,
  fmtTweetable,
} from "./internal/formatters.js";
import { fetchOrigin, getGitUserName } from "./internal/git.js";
import {
  collectHarnessSignals,
  fmtHarnessSignals,
  type HarnessSignal,
} from "./internal/harness-signals.js";
import { loadPreviousSnapshot, saveSnapshot } from "./internal/persistence.js";

function render(
  { snapshot, sessions, hourly }: ReturnType<typeof analyze>,
  currentUser: string,
  previous: RetroSnapshot | null,
  signals: HarnessSignal[] = [],
): void {
  const { metrics, hotspots, commitTypes } = snapshot;
  const share = (part = 0) => Math.round((part / metrics.commits) * 100);
  const focusColor =
    metrics.focusScore >= 60
      ? pc.green
      : metrics.focusScore >= 40
        ? pc.yellow
        : pc.red;
  const fixes = share(commitTypes.fix);
  console.log(`${pc.bold(pc.cyan(fmtTweetable(snapshot)))}\n`);
  const sections: Array<[string, string | false | null]> = [
    ["Summary", fmtMetricsTable(metrics)],
    ["Trends vs Last Retro", previous && fmtDelta(snapshot, previous)],
    [
      "Contributors",
      metrics.contributors > 0 && fmtLeaderboard(snapshot.authors, currentUser),
    ],
    ["Commit Time Distribution", fmtHourlyHistogram(hourly)],
    [
      "Work Sessions",
      sessions.length > 0 && fmtSessions(sessions, metrics.avgSessionMinutes),
    ],
    [
      "Harness Refine Signals",
      signals.length > 0 && fmtHarnessSignals(signals),
    ],
    ["Commit Types", fmtCommitTypes(snapshot)],
    [
      "File Hotspots (Top 10)",
      hotspots.length > 0 &&
        fmtHotspots(hotspots) +
          (fixes > 50
            ? `\n\n  ${pc.yellow(`Fix ratio ${fixes}% — ship-fast-fix-fast pattern detected`)}`
            : ""),
    ],
    [
      "Focus Score",
      `  ${focusColor(`${metrics.focusScore}%`)} — primary area: ${pc.bold(metrics.focusArea)}`,
    ],
    [
      "Shipping Streak",
      `  ${pc.bold(String(metrics.streakDays))} consecutive days with commits`,
    ],
    [
      "AI Collaboration",
      metrics.aiAssistedCommits > 0 &&
        `  ${metrics.aiAssistedCommits} commits (${share(metrics.aiAssistedCommits)}%) AI-assisted`,
    ],
  ];
  for (const [title, text] of sections) if (text) p.note(text, title);
}

export async function retro(
  windowArg?: string,
  options: { json?: boolean; compare?: boolean; interactive?: boolean } = {},
): Promise<void> {
  if (options.interactive) {
    const { retro: legacyRetro } = await import("./interactive.js");
    await legacyRetro();
    return;
  }
  const cwd = process.cwd();
  // JSON mode writes exactly one JSON document to stdout.
  const { json, compare } = options;
  const windows = compare
    ? getCompareWindows(windowArg)
    : { current: parseTimeWindow(windowArg), previous: undefined };
  const spinner = json ? undefined : p.spinner();
  if (!json) {
    console.clear();
    p.intro(pc.bgMagenta(pc.white(" retro ")));
  }
  spinner?.start("Fetching origin...");
  fetchOrigin(cwd);
  spinner?.message(`Analyzing ${windows.current.label} window...`);
  const current = analyze(cwd, windows.current);
  const previous = windows.previous && analyze(cwd, windows.previous).snapshot;
  const signals = compare
    ? []
    : collectHarnessSignals(cwd, windows.current.days);
  const { snapshot } = current;
  spinner?.stop(`Analysis complete (${snapshot.metrics.commits} commits)`);

  if (json) {
    const result = previous
      ? { current: snapshot, previous }
      : { ...snapshot, harnessSignals: signals };
    console.log(JSON.stringify(result, null, 2));
    return;
  }
  if (snapshot.metrics.commits + (previous?.metrics.commits ?? 0) === 0) {
    p.note(pc.yellow("No commits found in this window."), "Empty");
    p.outro(pc.dim("Try a wider window: oma retro 30d"));
    return;
  }
  if (previous) p.note(fmtDelta(snapshot, previous), "Period Comparison");
  render(
    current,
    getGitUserName(cwd),
    previous ? null : loadPreviousSnapshot(cwd),
    signals,
  );
  p.outro(pc.dim(`Snapshot saved: ${saveSnapshot(cwd, snapshot)}`));
}
