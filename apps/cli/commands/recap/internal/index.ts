import {
  filterParsers,
  type NormalizedEntry,
  type ToolName,
  toolNames,
} from "../../../io/conversation-parsers/index.js";
import {
  resolveRangeBounds,
  resolveWindowBounds,
} from "../../../utils/time-window.js";

export interface RecapOptions {
  window?: string;
  date?: string;
  since?: string;
  until?: string;
  tool?: string;
  top?: number;
  sort?: "count" | "duration";
}

export type RecapOutput = Awaited<ReturnType<typeof collectRecap>>;

function resolvePeriod({ window, date, since, until }: RecapOptions) {
  if (!since && !until) return resolveWindowBounds(window, date);
  if (window || date)
    throw new Error(
      "--since and --until cannot be combined with --window or --date.",
    );
  if (!since) throw new Error("--until needs --since.");
  return resolveRangeBounds(since, until);
}

export async function collectRecap(options: RecapOptions) {
  const { start, end, timezone } = resolvePeriod(options);
  const tools = options.tool?.split(",").map((tool) => tool.trim());
  for (const tool of tools ?? [])
    if (!(toolNames as readonly string[]).includes(tool))
      throw new Error(
        `invalid recap tool: ${tool} (use ${toolNames.join(", ")})`,
      );
  const results = await Promise.all(
    filterParsers(tools).map(async (parser) =>
      (await parser.detect()) ? parser.parse(start, end) : [],
    ),
  );
  const entries = results.flat().sort((a, b) => a.timestamp - b.timestamp);

  const summarize = (key: (entry: NormalizedEntry) => string) =>
    [...Map.groupBy(entries, key)].map(([name, group]) => ({
      name,
      count: group.length,
      duration: (group.at(-1)?.timestamp ?? 0) - (group[0]?.timestamp ?? 0),
    }));
  const metric = options.sort === "duration" ? "duration" : "count";
  const topProjects = summarize((entry) => entry.project || "(unknown)").sort(
    (a, b) => b[metric] - a[metric],
  );
  const top = options.top && options.top > 0 ? options.top : undefined;
  return {
    window: { start, end },
    timezone,
    entries,
    stats: {
      totalPrompts: entries.length,
      byTool: Object.fromEntries(
        summarize((entry) => entry.tool).map(({ name, count }) => [
          name,
          count,
        ]),
      ) as Record<ToolName, number>,
      topProjects: topProjects.slice(0, top),
    },
  };
}
