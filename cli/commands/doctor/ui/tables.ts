import * as p from "@clack/prompts";
import pc from "picocolors";
import {
  isSupportedAgyVersion,
  MIN_AGY_ACP_VERSION,
} from "../../../io/runtime-dispatch/agy-acp.js";
import { AUTH_CHECKERS } from "../../../vendors/index.js";
import type { DoctorReport } from "../types.js";
import { renderTable, visualPadEnd } from "./visual-width.js";

export function renderCliTable(report: DoctorReport): void {
  const rows = report.clis.map((cli) => {
    const status = cli.installed ? pc.green("✅") : pc.red("❌");
    const version = cli.version || "-";
    const auth = cli.installed
      ? AUTH_CHECKERS[cli.name]?.()
        ? pc.green("✅")
        : pc.red("❌")
      : pc.dim("-");
    return `${visualPadEnd(status, 2)} ${cli.name.padEnd(8)} ${version.padEnd(12)} ${visualPadEnd(auth, 2)}`;
  });

  p.note(
    [`${"CLI".padEnd(11)} ${"Version".padEnd(12)} Auth`, ...rows].join("\n"),
    "CLI Status",
  );

  if (report.missingCLIs.length > 0) {
    p.note(
      report.missingCLIs
        .map(
          (cli) => `${pc.yellow("→")} ${cli.name}: ${pc.dim(cli.installCmd)}`,
        )
        .join("\n"),
      "Install missing CLIs",
    );
  }

  // agy subagents and `oma image` run over `agy acp`, which needs 1.5.10+.
  const agy = report.clis.find((cli) => cli.name === "antigravity");
  if (agy?.installed && !isSupportedAgyVersion(agy.version)) {
    p.note(
      `${pc.yellow("⚠️")} agy ${agy.version} is older than ${MIN_AGY_ACP_VERSION}; oma runs agy subagents over \`agy acp\`, which needs ${MIN_AGY_ACP_VERSION}+\n${pc.dim("Fix: agy update")}`,
      "Antigravity CLI",
    );
  }
}

export function renderMcpTable(report: DoctorReport): void {
  if (report.mcpChecks.length === 0) return;

  const table = renderTable(
    ["CLI", "MCP Config", "Path"],
    report.mcpChecks.map((cli) => [
      cli.name,
      cli.mcp.configured
        ? pc.green("✅ Configured")
        : pc.yellow("⚠️  Not configured"),
      cli.mcp.path ?? "-",
    ]),
  );
  p.note(`${pc.bold("🔗 MCP Connection Status")}\n${table}`, "MCP Status");
}

export function renderSkillsTable(report: DoctorReport): void {
  if (report.skillChecks.length === 0) {
    p.note(pc.yellow("No skills installed."), "Skills Status");
    return;
  }
  const installedCount = report.skillChecks.filter((s) => s.installed).length;
  const completeCount = report.skillChecks.filter((s) => s.hasSkillMd).length;

  const mark = (ok: boolean) => (ok ? pc.green("✅") : pc.red("❌"));
  const table = renderTable(
    ["Skill", "Installed", "SKILL.md"],
    report.skillChecks.map((skill) => [
      skill.name,
      mark(skill.installed),
      mark(skill.hasSkillMd),
    ]),
  );
  p.note(
    `${pc.bold(`📦 Skills (${installedCount}/${report.skillChecks.length} installed, ${completeCount} complete)`)}\n${table}`,
    "Skills Status",
  );
}

export function renderDualInstall(report: DoctorReport): void {
  const { project, global, warnings } = report.dualInstall;

  function formatLine(label: string, probe: typeof project): string {
    if (!probe.installed) return `${pc.dim("—")} ${label}: not installed`;
    const mode = probe.mode ?? pc.dim("legacy");
    const version = probe.version ?? "unknown";
    return `${pc.green("✅")} ${label}: ${version} (${mode})`;
  }

  const projectLine = formatLine("Project", project);
  const globalLine = formatLine("Global ", global);

  const lines: string[] = [projectLine, globalLine];

  if (warnings.length > 0) {
    lines.push("");
    lines.push(pc.bold("Warnings:"));
    for (const w of warnings) {
      lines.push(`  ${pc.yellow("⚠️")}  ${w}`);
    }
  }

  p.note(lines.join("\n"), "Install Presence");
}
