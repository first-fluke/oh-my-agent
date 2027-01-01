import {
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import * as p from "@clack/prompts";
import pc from "picocolors";
import { ROUTING_CATEGORY } from "../../../../.agents/hooks/core/skill-route.js";
import { AGENTS_STATE_DIR, agentsPathFromRoot } from "../../constants/paths.js";
import { getGitStats, getHeadCommit } from "../../io/git.js";
import {
  getCompletedTasksCount,
  getCoordinationStoreDirs,
} from "../../io/memory.js";
import { estimateUsd, listAllSessionUsage } from "../../io/session-cost.js";
import {
  eventPayloadText,
  listSessionIds,
  readEvents,
} from "../../state/events.js";
import type { Metrics } from "../../types/index.js";
import { resolveProjectRoot } from "../../utils/fs-utils.js";

interface CostSummary {
  totalTokens: number;
  actualTokens: number;
  estimatedTokens: number;
  reservedSpawns: number;
  partialSpawns: number;
  totalSpawns: number;
  estimatedUsd: number;
  byVendor: Record<string, { tokens: number; spawns: number; usd: number }>;
}

export function aggregateCost(cwd: string): CostSummary {
  const records = listAllSessionUsage(cwd);
  const byVendor: CostSummary["byVendor"] = {};
  let totalTokens = 0;
  let actualTokens = 0;
  let estimatedTokens = 0;
  let reservedSpawns = 0;
  let partialSpawns = 0;
  let estimatedUsd = 0;

  for (const r of records) {
    totalTokens += r.tokens;
    if (r.usageSource === "native-transcript") actualTokens += r.tokens;
    else estimatedTokens += r.tokens;
    if (r.state === "reserved") reservedSpawns++;
    if (r.usageCoverage === "partial") partialSpawns++;
    // Vendor-wide input rates cannot price output, cache tiers or model choice.
    const usd = estimateUsd(
      r.tokenBreakdown?.input ?? r.estimatedInputTokens ?? r.tokens,
      r.vendor,
    );
    estimatedUsd += usd;
    const entry = byVendor[r.vendor] ?? { tokens: 0, spawns: 0, usd: 0 };
    entry.tokens += r.tokens;
    entry.spawns += 1;
    entry.usd += usd;
    byVendor[r.vendor] = entry;
  }

  return {
    totalTokens,
    actualTokens,
    estimatedTokens,
    reservedSpawns,
    partialSpawns,
    totalSpawns: records.length,
    estimatedUsd,
    byVendor,
  };
}

function formatNumber(n: number): string {
  return n.toLocaleString("en-US");
}

function formatUsd(n: number): string {
  if (n === 0) return "$0.00";
  if (n < 0.01) return "<$0.01";
  return `$${n.toFixed(2)}`;
}

function getMetricsPath(cwd: string): string {
  return join(agentsPathFromRoot(cwd, AGENTS_STATE_DIR), "metrics.json");
}

function getLegacyMetricsPath(cwd: string): string {
  return join(cwd, ".serena", "metrics.json");
}

function createEmptyMetrics(): Metrics {
  return {
    sessions: 0,
    skillsUsed: {},
    tasksCompleted: 0,
    totalSessionTime: 0,
    filesChanged: 0,
    linesAdded: 0,
    linesRemoved: 0,
    lastUpdated: new Date().toISOString(),
    startDate: new Date().toISOString(),
    lastCommit: "HEAD~10",
  };
}

function loadMetrics(cwd: string): Metrics {
  const metricsPath = getMetricsPath(cwd);
  if (existsSync(metricsPath)) {
    try {
      return JSON.parse(readFileSync(metricsPath, "utf-8"));
    } catch {
      return createEmptyMetrics();
    }
  }
  const legacyPath = getLegacyMetricsPath(cwd);
  if (existsSync(legacyPath)) {
    try {
      return JSON.parse(readFileSync(legacyPath, "utf-8"));
    } catch {
      return createEmptyMetrics();
    }
  }
  return createEmptyMetrics();
}

function saveMetrics(cwd: string, metrics: Metrics): void {
  const metricsPath = getMetricsPath(cwd);
  const metricsDir = dirname(metricsPath);
  if (!existsSync(metricsDir)) {
    mkdirSync(metricsDir, { recursive: true });
  }
  metrics.lastUpdated = new Date().toISOString();
  writeFileSync(metricsPath, JSON.stringify(metrics, null, 2), "utf-8");
}

function detectSkillsFromMemories(cwd: string): Record<string, number> {
  const skillsUsed: Record<string, number> = {};
  const seen = new Set<string>();

  for (const coordinationDir of getCoordinationStoreDirs(cwd)) {
    if (!existsSync(coordinationDir)) continue;

    try {
      const files = readdirSync(coordinationDir);
      for (const file of files) {
        if (seen.has(file)) continue;
        seen.add(file);
        const match = file.match(/(?:progress|result)-(\w+)/);
        if (match?.[1]) {
          const skill = match[1];
          skillsUsed[skill] = (skillsUsed[skill] || 0) + 1;
        }
      }
    } catch {}
  }

  return skillsUsed;
}

/** Adds the workflow sessions that ended after `since`, each of them once. */
function addEndedSessions(cwd: string, metrics: Metrics, since: string): void {
  const ended = listSessionIds(cwd)
    .flatMap((sid) => {
      const events = readEvents(cwd, sid);
      const start = events.find((event) => event.kind === "session.created");
      const end = events.findLast((event) => event.kind === "session.ended");
      // The hooks open a session for skill hints, too. That is no workflow.
      return start &&
        end &&
        end.ts > since &&
        start.payload?.category !== ROUTING_CATEGORY
        ? [{ sid, start, end }]
        : [];
    })
    .sort((a, b) => a.end.ts.localeCompare(b.end.ts));

  for (const { sid, start, end } of ended) {
    const seconds = Math.max(
      0,
      Math.floor((Date.parse(end.ts) - Date.parse(start.ts)) / 1000),
    );
    metrics.sessions += 1;
    metrics.totalSessionTime += seconds;
    metrics.lastSessionId = sid;
    metrics.lastSessionStatus = eventPayloadText(end, "status", "completed");
    metrics.lastSessionStarted = start.ts;
    metrics.lastSessionDuration = seconds;
  }
}

export async function stats(
  jsonMode = false,
  resetMode = false,
): Promise<void> {
  const cwd = resolveProjectRoot(process.cwd());
  const metricsPath = getMetricsPath(cwd);

  if (resetMode) {
    if (existsSync(metricsPath)) {
      writeFileSync(
        metricsPath,
        JSON.stringify(createEmptyMetrics(), null, 2),
        "utf-8",
      );
    }
    if (jsonMode) {
      console.log(JSON.stringify({ reset: true }));
    } else {
      console.log(pc.green("✅ Metrics reset successfully."));
    }
    return;
  }

  const firstRun =
    !existsSync(metricsPath) && !existsSync(getLegacyMetricsPath(cwd));
  const metrics = loadMetrics(cwd);
  const gitStats = getGitStats(cwd);
  const detectedSkills = detectSkillsFromMemories(cwd);
  const completedTasks = getCompletedTasksCount(cwd);

  for (const [skill, count] of Object.entries(detectedSkills)) {
    metrics.skillsUsed[skill] = Math.max(metrics.skillsUsed[skill] || 0, count);
  }

  if (completedTasks > metrics.tasksCompleted) {
    metrics.tasksCompleted = completedTasks;
  }

  addEndedSessions(cwd, metrics, firstRun ? "" : metrics.lastUpdated);

  // Metrics saved before lastCommit existed already hold the recent commits.
  if (metrics.lastCommit) {
    const added = getGitStats(cwd, metrics.lastCommit);
    metrics.filesChanged += added.filesChanged;
    metrics.linesAdded += added.linesAdded;
    metrics.linesRemoved += added.linesRemoved;
  }
  metrics.lastCommit = getHeadCommit(cwd) ?? metrics.lastCommit;

  saveMetrics(cwd, metrics);

  const daysSinceStart = Math.max(
    1,
    Math.ceil(
      (Date.now() - new Date(metrics.startDate).getTime()) /
        (1000 * 60 * 60 * 24),
    ),
  );
  const avgSessionTime =
    metrics.sessions > 0
      ? Math.round(metrics.totalSessionTime / metrics.sessions)
      : 0;

  const cost = aggregateCost(cwd);

  if (jsonMode) {
    console.log(
      JSON.stringify(
        {
          ...metrics,
          gitStats,
          daysSinceStart,
          avgSessionTime,
          cost,
        },
        null,
        2,
      ),
    );
    return;
  }

  console.clear();
  p.intro(pc.bgMagenta(pc.white(" 📊 oh-my-agent stats ")));

  const statsTable = [
    pc.bold(`📈 Productivity Metrics (${daysSinceStart} days)`),
    "┌─────────────────────┬──────────────┐",
    `│ ${pc.bold("Metric")}              │ ${pc.bold("Value")}        │`,
    "├─────────────────────┼──────────────┤",
    `│ Sessions            │ ${String(metrics.sessions).padEnd(12)} │`,
    `│ Tasks Completed     │ ${String(metrics.tasksCompleted).padEnd(12)} │`,
    `│ Files Changed       │ ${String(metrics.filesChanged).padEnd(12)} │`,
    `│ Lines Added         │ ${pc.green(`+${metrics.linesAdded}`.padEnd(12))} │`,
    `│ Lines Removed       │ ${pc.red(`-${metrics.linesRemoved}`.padEnd(12))} │`,
    "└─────────────────────┴──────────────┘",
  ].join("\n");

  p.note(statsTable, "Overview");

  if (cost.totalSpawns > 0) {
    const vendorLines = Object.entries(cost.byVendor)
      .sort(([, a], [, b]) => b.tokens - a.tokens)
      .map(
        ([vendor, v]) =>
          `  ${vendor.padEnd(12)} ${formatNumber(v.tokens).padStart(12)} tokens · ${String(v.spawns).padStart(3)} spawns · ${formatUsd(v.usd).padStart(7)}`,
      );

    const costTable = [
      pc.bold("💰 Cost Telemetry (all sessions)"),
      "┌─────────────────────┬──────────────┐",
      `│ ${pc.bold("Metric")}              │ ${pc.bold("Value")}        │`,
      "├─────────────────────┼──────────────┤",
      `│ Accounted tokens    │ ${formatNumber(cost.totalTokens).padEnd(12)} │`,
      `│ Native tokens       │ ${formatNumber(cost.actualTokens).padEnd(12)} │`,
      `│ Estimated tokens    │ ${formatNumber(cost.estimatedTokens).padEnd(12)} │`,
      `│ Total spawns        │ ${String(cost.totalSpawns).padEnd(12)} │`,
      `│ Reserved spawns     │ ${String(cost.reservedSpawns).padEnd(12)} │`,
      `│ Partial native runs │ ${String(cost.partialSpawns).padEnd(12)} │`,
      `│ Input USD estimate  │ ${formatUsd(cost.estimatedUsd).padEnd(12)} │`,
      "└─────────────────────┴──────────────┘",
      pc.dim("By vendor (sorted by tokens):"),
      ...vendorLines,
      pc.dim(
        "Native counts include input, cached input and output. Missing usage retains prompt estimates.",
      ),
      pc.dim(
        "Partial native runs can omit subagent or interrupted request usage.",
      ),
      pc.dim(
        "USD uses rough vendor input rates; output and cache pricing are excluded. It is not a bill.",
      ),
      pc.dim(
        "session.quota_cap gates the next spawn; running agents can exceed the token threshold.",
      ),
    ].join("\n");

    p.note(costTable, "Cost");
  }

  const sortedSkills = Object.entries(metrics.skillsUsed)
    .sort(([, a], [, b]) => b - a)
    .slice(0, 5);

  if (sortedSkills.length > 0) {
    const skillsTable = [
      pc.bold("🏆 Top Skills Used"),
      ...sortedSkills.map(
        ([skill, count], i) => `  ${i + 1}. ${skill} (${count})`,
      ),
    ].join("\n");

    p.note(skillsTable, "Skills");
  }

  p.outro(pc.dim(`Data stored in: ${metricsPath}`));
}
