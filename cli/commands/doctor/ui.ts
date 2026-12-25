import * as p from "@clack/prompts";
import pc from "picocolors";
import { unlistedRoleFilesMessage } from "../../platform/unlisted-role-files.js";
import { formatDanglingWrappers } from "./dangling-wrappers.js";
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
    const danglingWrappers = formatDanglingWrappers(
      report.danglingWrappers ?? [],
    );
    if (danglingWrappers) p.note(danglingWrappers, "Vendor wrappers");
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
