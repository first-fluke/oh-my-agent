import { join } from "node:path";
import { emitAgentPlugin } from "../../platform/emit/agent-plugin.js";
import {
  emitAgentSkills,
  skillReport,
} from "../../platform/emit/agent-skills.js";
import { emitAgentsMd } from "../../platform/emit/agents-md.js";
import { emitAntigravityPlugin } from "../../platform/emit/antigravity.js";
import {
  emitClaudePlugin,
  emitCodexMarketplace,
} from "../../platform/emit/claude-plugin.js";
import { emitCliDocs } from "../../platform/emit/cli-docs.js";
import { emitCommandcodeMod } from "../../platform/emit/commandcode-mod.js";
import type { mcpReport } from "../../platform/emit/native-manifest.js";
import {
  emitGrokPlugin,
  emitKimiPlugin,
  emitZcodePlugin,
} from "../../platform/emit/native-plugins.js";
import { emitOpencodePackage } from "../../platform/emit/opencode-package.js";
import { emitPiPackage } from "../../platform/emit/pi-package.js";

/** One emit target: what it writes under the output base, and its text report. */
function target<R>(
  emit: (repoRoot: string, outDir: string) => R,
  render: (report: R) => string[],
) {
  return { emit, render };
}

function skillCounts(report: ReturnType<typeof skillReport>): string {
  return `${report.passCount} passed, ${report.failCount} failed (${report.skills.length} total)`;
}

function mcpLines(mcp: ReturnType<typeof mcpReport>): string[] {
  if (!mcp.emitted) return ["  mcp servers: no .agents/mcp.json"];
  return [
    `  mcp servers: ${mcp.servers.join(", ") || "(none)"}`,
    ...mcp.skipped.map(
      (skip) => `    skipped: ${skip.server} (${skip.reason})`,
    ),
  ];
}

function nativeLines(
  host: string,
  report: ReturnType<typeof emitKimiPlugin> & { marketplacePath?: string },
): string[] {
  return [
    `${host}-plugin -> ${report.manifestPath}`,
    ...(report.marketplacePath
      ? [`${host}-marketplace -> ${report.marketplacePath}`]
      : []),
    `  agents: ${report.agents.length}`,
    ...mcpLines(report.mcp),
  ];
}

/**
 * Every target, keyed by its report name; the CLI spells the key in kebab
 * case. Artifacts land at their canonical repo-relative path under the output
 * base: the Agent Plugins package at the base itself, the dot-directory
 * manifests beside it, and the standalone trees in their own directory.
 */
const TARGETS = {
  agentSkills: target(
    (repoRoot, out) => {
      const outDir = join(out, "generated", "agent-skills");
      return { outDir, ...skillReport(emitAgentSkills(repoRoot, outDir)) };
    },
    (r) => [
      `agent-skills -> ${r.outDir}`,
      `  ${skillCounts(r)}`,
      ...r.skills.flatMap(({ skill, validation }) => [
        `  [${validation.valid ? "PASS" : "FAIL"}] ${skill}`,
        ...validation.errors.map(
          (e) => `      error: ${e.field}: ${e.message}`,
        ),
        ...validation.warnings.map(
          (w) => `      warn:  ${w.field}: ${w.message}`,
        ),
      ]),
    ],
  ),
  agentPlugin: target(emitAgentPlugin, (r) => [
    `agent-plugin -> ${r.outDir}`,
    `codex-plugin -> ${r.codexPluginPath}`,
    `  skills: ${skillCounts(r)}`,
    ...mcpLines(r.mcp),
    `  extensions: ${r.extensionEntries.join(", ") || "(none)"}`,
    `  com.github.copilot: ${r.copilot.agents.length} agents, ${r.copilot.commands.length} commands, ${r.copilot.rules.length} rules, hooks ${r.copilot.hooks ? "emitted" : "not emitted"}`,
  ]),
  claudePlugin: target(
    (repoRoot, out) => ({
      ...emitClaudePlugin(repoRoot, join(out, ".claude-plugin")),
      codexMarketplacePath: emitCodexMarketplace(
        repoRoot,
        join(out, ".agents", "plugins"),
      ),
    }),
    (r) => [
      `claude-plugin -> ${r.outPath}`,
      `codex-marketplace -> ${r.codexMarketplacePath}`,
    ],
  ),
  piPackage: target(
    (repoRoot, out) => emitPiPackage(repoRoot, join(out, "pi-package")),
    (r) => [`pi-package -> ${r.outDir}`, `  skills: ${skillCounts(r)}`],
  ),
  // Antigravity gets a self-contained tree: its validator rejects the repo root.
  antigravityPlugin: target(
    (repoRoot, out) =>
      emitAntigravityPlugin(repoRoot, join(out, "antigravity-plugin")),
    (r) => [
      `antigravity-plugin -> ${r.outDir}`,
      `  skills: ${skillCounts(r)}`,
      `  agents: ${r.agents.length}, rules: ${r.rules.length}`,
      ...mcpLines(r.mcp),
    ],
  ),
  grokPlugin: target(
    (repoRoot, out) => emitGrokPlugin(repoRoot, join(out, ".grok-plugin")),
    (r) => nativeLines("grok", r),
  ),
  zcodePlugin: target(
    (repoRoot, out) => emitZcodePlugin(repoRoot, join(out, ".zcode-plugin")),
    (r) => nativeLines("zcode", r),
  ),
  kimiPlugin: target(
    (repoRoot, out) => emitKimiPlugin(repoRoot, join(out, ".kimi-plugin")),
    (r) => nativeLines("kimi", r),
  ),
  opencodePackage: target(
    (repoRoot, out) =>
      emitOpencodePackage(repoRoot, join(out, "opencode-package")),
    (r) => [
      `opencode-package -> ${r.outDir}`,
      `  files: ${r.files.join(", ")}`,
    ],
  ),
  commandcodeMod: target(
    (repoRoot, out) =>
      emitCommandcodeMod(repoRoot, join(out, "commandcode-mod")),
    (r) => [
      `commandcode-mod -> ${r.outDir}`,
      `  mod: ${r.modPath}`,
      `  skills: ${skillCounts(r)}`,
    ],
  ),
  agentsMd: target(
    (repoRoot, out) =>
      emitAgentsMd(repoRoot, join(out, "generated", "agents-md")),
    (r) => [
      `agents-md -> ${r.outPath}`,
      `  existing: ${r.existingPath} (${r.existingExists ? "found" : "not found"})`,
      `  differs from existing: ${r.existingDiffers ? "yes" : "no"}`,
    ],
  ),
  cliDocs: target(emitCliDocs, (r) => [
    `cli-docs -> ${r.outDir}`,
    ...r.files.map(
      (file) =>
        `  [${file.changed ? "UPDATED" : "unchanged"}] ${file.outPath} (${file.vendor})`,
    ),
  ]),
};

type TargetKey = keyof typeof TARGETS;

export type EmitRunReport = {
  [K in TargetKey]?: { target: string } & ReturnType<
    (typeof TARGETS)[K]["emit"]
  >;
};

const targetName = (key: string) =>
  key.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`);

/** Accepted `--target` values. */
export const EMIT_TARGETS = [...Object.keys(TARGETS).map(targetName), "all"];

/** Run the requested emit target(s) and return a structured report. */
export function runEmit(options: {
  target: string;
  repoRoot: string;
  outDir: string;
}): EmitRunReport {
  return Object.fromEntries(
    Object.entries(TARGETS)
      .filter(([key]) => ["all", targetName(key)].includes(options.target))
      .map(([key, { emit }]) => [
        key,
        { target: targetName(key), ...emit(options.repoRoot, options.outDir) },
      ]),
  );
}

export function renderText(report: EmitRunReport): string {
  return Object.entries(report)
    .flatMap(([key, value]) => [
      ...TARGETS[key as TargetKey].render(value as never),
      "",
    ])
    .join("\n")
    .trimEnd();
}
