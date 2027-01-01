import * as p from "@clack/prompts";
import pc from "picocolors";
import { linkTextsMessage } from "../../platform/link-texts.js";
import { unlistedRoleFilesMessage } from "../../platform/unlisted-role-files.js";
import { formatHostSkills } from "./host-skills.js";
import { formatPluginDuplicates } from "./plugin-duplicates.js";
import type { DoctorReport } from "./types.js";
import { renderFooter } from "./ui/footer.js";
import {
  renderAgentMemory,
  renderHookWrappers,
  renderStateHealth,
} from "./ui/health-sections.js";
import { promptRepair } from "./ui/repair-prompt.js";
import { renderSkillBoundaries } from "./ui/skill-boundaries.js";
import {
  renderCliTable,
  renderDualInstall,
  renderMcpTable,
  renderSkillsTable,
} from "./ui/tables.js";

export { renderProfileReport } from "./ui/profile-report.js";

export async function renderDoctorReport(report: DoctorReport): Promise<void> {
  console.clear();
  p.intro(pc.bgMagenta(pc.white(" 🩺 oh-my-agent doctor ")));

  try {
    renderDualInstall(report);
    if (report.timezoneAdvisory) {
      p.note(`${pc.cyan("ℹ")}  ${report.timezoneAdvisory.message}`, "Config");
    }
    for (const notice of report.removedConfigKeys ?? []) {
      p.note(`${pc.yellow("⚠️")}  ${notice.message}`, "Config");
    }
    if (report.codexReports) {
      p.note(`${pc.cyan("ℹ")}  ${report.codexReports.message}`, "Codex");
    }
    if (report.configProblems?.length) {
      p.note(report.configProblems.join("\n"), "Config");
    }
    for (const notice of report.retiredSkills ?? []) {
      p.note(`${pc.cyan("ℹ")}  ${notice.message}`, "Skills");
    }
    const hostSkills = formatHostSkills(report);
    if (hostSkills) p.note(hostSkills, "Skills of the hosts");
    const linkTexts = linkTextsMessage(report.linkTexts ?? []);
    if (linkTexts) p.log.warn(linkTexts);
    const roleFiles = unlistedRoleFilesMessage(report.unlistedRoleFiles ?? []);
    if (roleFiles) p.note(`${pc.cyan("ℹ")}  ${roleFiles}`, "Role files");
    const twice = formatPluginDuplicates(report.pluginDuplicates ?? []);
    if (twice) p.note(twice, "Skills listed twice");
    renderCliTable(report);
    renderMcpTable(report);
    renderSkillsTable(report);
    renderSkillBoundaries(report);
    if (
      !report.providers ||
      report.providers.semanticMemory.provider === "agentmemory"
    )
      renderAgentMemory(report);
    if (report.providers) {
      const providers = report.providers;
      p.note(
        [
          `Documentation: ${providers.docs.provider} (${providers.docs.launcher}; ${providers.docs.authentication}; reachability ${providers.docs.reachability})`,
          ...(providers.web
            ? [
                `Web search: ${providers.web.provider} (${providers.web.status}; reachability ${providers.web.reachability}${providers.web.credentialConfigured === undefined ? "" : `; credential ${providers.web.credentialConfigured ? "configured" : "missing"}`})`,
              ]
            : []),
          `Code intelligence: ${providers.codeIntelligence.provider}${providers.codeIntelligence.experimental ? " (experimental)" : ""}${providers.codeIntelligence.tracked === undefined ? "" : `; project ${providers.codeIntelligence.tracked ? "tracked" : "not tracked"}`}`,
          ...(providers.codeIntelligence.mcpConfigured === undefined
            ? []
            : [
                `  Binary ${providers.codeIntelligence.binaryAvailable ? "on PATH" : "missing from PATH"}, MCP ${providers.codeIntelligence.mcpConfigured ? "configured" : "missing or disabled"}`,
              ]),
          ...(providers.codeIntelligence.languages ?? []).map(
            ({ language, engine, version, ready, message }) =>
              `  ${language}: ${engine} ${ready ? (version ?? "ready") : `is not ready: ${message}`}`,
          ),
          `Semantic memory: ${providers.semanticMemory.provider} (${providers.semanticMemory.reachable ? "reachable" : (providers.semanticMemory.reason ?? "offline")})`,
          ...providers.issues,
        ].join("\n"),
        "Capability providers",
      );
    }
    renderStateHealth(report);
    renderHookWrappers(report);
    await promptRepair(report);
    await renderFooter(report);
  } catch (error) {
    p.log.error(error instanceof Error ? error.message : String(error));
    process.exit(1);
  }
}
