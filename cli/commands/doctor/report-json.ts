import { linkTextsMessage } from "../../platform/link-texts.js";
import {
  entryLabel,
  OLD_ENTRIES_FIX_COMMAND,
  oldEntryNotes,
} from "../../platform/old-host-entries.js";
import {
  unlistedRoleFilesMessage,
  vendorsConfig,
} from "../../platform/unlisted-role-files.js";
import { installCommand } from "../../utils/install-mode-text.js";
import { AUTH_CHECKERS } from "../../vendors/index.js";
import type { DoctorReport } from "./types.js";

export function serializeReportAsJson(report: DoctorReport): string {
  const { installRoot, hostSkills = [], oldEntries = [] } = report;
  const fixCommand = installCommand(OLD_ENTRIES_FIX_COMMAND);
  const payload = {
    providers: report.providers,
    ok: report.totalIssues === 0,
    issues: report.totalIssues,
    clis: report.clis.map((c) => ({
      name: c.name,
      installed: c.installed,
      version: c.version || null,
      authenticated: c.installed ? (AUTH_CHECKERS[c.name]?.() ?? false) : false,
    })),
    mcp: report.mcpChecks.map((c) => ({
      name: c.name,
      configured: c.mcp.configured,
      path: c.mcp.path || null,
    })),
    skills:
      report.skillChecks.length > 0
        ? report.skillChecks.map((s) => ({
            name: s.name,
            installed: s.installed,
            complete: s.hasSkillMd,
          }))
        : [],
    missingSkills: report.missingSkills.map((s) => s.name),
    coordination: {
      exists: report.hasCoordinationStore,
      fileCount: report.coordinationFileCount,
    },
    agentMemory: report.agentMemory,
    state: report.state,
    timezoneAdvisory: report.timezoneAdvisory ?? null,
    removedConfigKeys: report.removedConfigKeys ?? [],
    codexReports: report.codexReports ?? null,
    configProblems: report.configProblems ?? [],
    retiredSkills: report.retiredSkills ?? [],
    hostSkills: { fixCommand, items: hostSkills },
    danglingWrappers: {
      fixCommand,
      items: oldEntries
        .filter(({ live }) => !live)
        .map(({ path, kind, target }) => ({
          path: entryLabel(installRoot, path),
          kind,
          target,
        })),
    },
    secondEntries: {
      fixCommand,
      items: oldEntryNotes(
        installRoot,
        oldEntries.filter(({ live }) => live),
      ).map(({ label, reason }) => ({ path: label, reason })),
    },
    linkTexts: {
      message: linkTextsMessage(report.linkTexts ?? []) ?? null,
      items: report.linkTexts ?? [],
    },
    vendorDocs: report.vendorDocs.map((d) => ({
      file: d.fileName,
      required: d.required,
      hasOmaBlock: d.hasOmaBlock,
      ...(d.shadowedByClaudeMd !== undefined
        ? { shadowedByClaudeMd: d.shadowedByClaudeMd }
        : {}),
    })),
    skillAudit: {
      skillCount: report.skillAudit.skillCount,
      worstPair: report.skillAudit.worstPair ?? null,
      findings: report.skillAudit.findings.map((f) => ({
        a: f.pair.a,
        b: f.pair.b,
        similarity: Number(f.pair.similarity.toFixed(4)),
        severity: f.severity,
      })),
      blackHoles: report.skillAudit.blackHoles.map((b) => ({
        id: b.id,
        breadth: Number(b.breadth.toFixed(4)),
        cutoff: Number(b.cutoff.toFixed(4)),
        severity: b.severity,
      })),
      sizeFinding: report.skillAudit.sizeFinding ?? null,
    },
    skillEval: report.skillEval,
    dualInstall: {
      project: report.dualInstall.project.installed
        ? {
            version: report.dualInstall.project.version,
            mode: report.dualInstall.project.mode,
            schemaVersion: report.dualInstall.project.schemaVersion,
          }
        : null,
      global: report.dualInstall.global.installed
        ? {
            version: report.dualInstall.global.version,
            mode: report.dualInstall.global.mode,
            schemaVersion: report.dualInstall.global.schemaVersion,
          }
        : null,
      warnings: report.dualInstall.warnings,
    },
    hookWrappers: report.hookWrappers.map((w) => ({
      vendor: w.vendor,
      wrapperPath: w.wrapperPath,
      status: w.status,
      remediation: w.remediation ?? null,
    })),
    gitRecommended: report.gitRecommended,
    pluginDuplicates: report.pluginDuplicates ?? [],
    unlistedRoleFiles: {
      config: vendorsConfig(),
      message: unlistedRoleFilesMessage(report.unlistedRoleFiles ?? []) ?? null,
      items: (report.unlistedRoleFiles ?? []).map(
        ({ host, folder, files }) => ({
          host,
          folder,
          files,
        }),
      ),
    },
  };
  return JSON.stringify(payload, null, 2);
}
