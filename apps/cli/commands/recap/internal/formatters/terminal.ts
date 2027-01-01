import { TZDate } from "@date-fns/tz";
import { format } from "date-fns";
import pc from "picocolors";
import type { ToolName } from "../../../../io/conversation-parsers/index.js";
import type { RecapOutput } from "../index.js";

const TOOL_COLORS: Record<ToolName, (s: string) => string> = {
  grok: pc.cyan,
  claude: pc.yellow,
  codex: pc.green,
  qwen: pc.magenta,
  cursor: pc.gray,
  antigravity: pc.cyan,
};

const badge = (tool: string) => TOOL_COLORS[tool as ToolName](`[${tool}]`);

function bar(value: number, max: number, width: number): string {
  const filled = Math.round((value / max) * width);
  return "█".repeat(filled) + "░".repeat(width - filled);
}

function formatDuration(ms: number): string {
  const minutes = Math.floor(ms / 60_000);
  if (minutes < 1) return "<1min";
  return minutes < 60
    ? `${minutes}min`
    : `${Math.floor(minutes / 60)}h ${minutes % 60}m`;
}

export function formatTerminal(output: RecapOutput): string {
  const { stats, entries, window, timezone } = output;
  const at = (timestamp: number, pattern: string) =>
    format(new TZDate(timestamp, timezone), pattern);
  const days = new Set(
    // `end` is the first moment after the period.
    [window.start, window.end - 1].map((timestamp) =>
      at(timestamp, "yyyy-MM-dd"),
    ),
  );
  const title = pc.bgMagenta(pc.white(` Recap for ${[...days].join(" ~ ")} `));
  if (entries.length === 0)
    return `${title}\n\nNo prompts found in this period. Try a wider --window, or an earlier --since.`;

  const tools = Object.entries(stats.byTool).sort(([, a], [, b]) => b - a);
  const mostUsed = Math.max(...tools.map(([, count]) => count));
  const busiest = Math.max(...stats.topProjects.map(({ count }) => count));
  const hours = Map.groupBy(entries, (entry) =>
    at(entry.timestamp, "yyyy-MM-dd HH:00"),
  );
  return [
    title,
    "",
    `Total prompts: ${pc.bold(String(stats.totalPrompts))}`,
    ...tools.map(
      ([tool, count]) =>
        `  ${badge(tool)} ${bar(count, mostUsed, 20)} ${count}`,
    ),
    "",
    pc.bold("Top Projects"),
    ...stats.topProjects.map(
      ({ name, count, duration }) =>
        `  ${pc.bold(name)} ${bar(count, busiest, 15)} ${count}${duration ? pc.dim(` (${formatDuration(duration)})`) : ""}`,
    ),
    "",
    pc.bold("Timeline"),
    ...[...hours].map(
      ([hour, group]) =>
        `  ${pc.dim(hour)} ${[...new Set(group.map(({ tool }) => tool))].map(badge).join(" ")} ${pc.dim(`${group.length} prompts`)}`,
    ),
    "",
    pc.dim("Use --json for raw data or --mermaid for Mermaid gantt chart"),
  ].join("\n");
}
