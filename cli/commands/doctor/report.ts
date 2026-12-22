import { existsSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { inspectRecommendedGitConfig } from "../../io/git-recommended.js";
import { getCoordinationStorePath } from "../../io/memory.js";
import { readSerenaTrustedProjectPatterns } from "../../io/serena.js";
import { resolveProjectRoot } from "../../io/serena-daemon.js";
import { downloadAndExtract } from "../../io/tarball.js";
import { collectConfigProblems } from "../../platform/agent-config/config-problems.js";
import { safeGetInstallRoot } from "../../platform/install-context.js";
import { findDanglingVendorWrappers } from "../../platform/skills-installer/dangling-wrappers.js";
import {
  getAllSkills,
  installShared,
  installSkill,
} from "../../platform/skills-installer.js";
import { evaluateSelfHealingGate } from "../../state/self-healing.js";
import type { SkillCheck } from "../../types/index.js";
import { loadOmaConfig, loadSerenaConfig } from "../../utils/config.js";
import { collectFeedbackBacklog } from "../harness/feedback.js";
import { auditSkills } from "../skills/audit.js";
import { MIN_TASKS } from "../skills/eval.js";
import { collectEvolutionSummary } from "../skills/opt/evolution-summary.js";
import { collectAgentMemoryCheck } from "./agent-memory.js";
import {
  checkCliOlderThanInstalls,
  checkDualInstall,
  checkOmaPathInstalls,
} from "./dual-install.js";
import {
  CLI_DEFINITIONS,
  checkCLI,
  checkMCPConfig,
  checkSkills,
  collectVendorDocChecks,
} from "./environment-checks.js";
import { collectHookWrapperChecks } from "./hook-wrapper-check.js";
import { collectProviderCheck } from "./providers.js";
import { collectRemovedConfigKeys } from "./removed-config-keys.js";
import { collectRetiredSkills } from "./retired-skills.js";
import { collectSerenaAdapterCheck } from "./serena-adapter.js";
import { checkSerenaBinary } from "./serena-binary.js";
import { collectSerenaDaemonCleanupCheck } from "./serena-daemon-cleanup.js";
import { collectSerenaDaemonCheck } from "./serena-daemons.js";
import { collectSerenaReapCheck } from "./serena-reap.js";
import { collectStateDoctorCheck } from "./state-health.js";
import { collectTimezoneAdvisory } from "./timezone-advisory.js";
import type {
  DoctorOptions,
  DoctorReport,
  GitRecommendedDoctorCheck,
  McpCheck,
  SkillEvalCoverage,
} from "./types.js";

export { serializeReportAsJson } from "./report-json.js";

/**
 * Compute eval fixture coverage cheaply via filesystem scan.
 *
 * Scans `.agents/eval/<skill>/` for each installed skill and counts
 * how many directories contain >= MIN_TASKS non-underscore YAML files.
 * Pure readdir — no YAML parsing, no LLM, no network.
 *
 * @param cwd - workspace root (project dir)
 * @param totalSkills - number of installed skills (from skillAudit or getAllSkills)
 */
export function computeEvalCoverage(
  cwd: string,
  totalSkills: number,
): SkillEvalCoverage {
  const evalRoot = join(cwd, ".agents", "eval");
  if (!existsSync(evalRoot)) {
    return { skillsWithEval: 0, totalSkills };
  }

  let skillDirs: string[];
  try {
    skillDirs = readdirSync(evalRoot);
  } catch {
    return { skillsWithEval: 0, totalSkills };
  }

  let skillsWithEval = 0;

  for (const entry of skillDirs) {
    // Skip hidden / underscore directories (e.g. _rollouts at root level)
    if (entry.startsWith("_") || entry.startsWith(".")) continue;

    const skillDir = join(evalRoot, entry);
    let files: string[];
    try {
      files = readdirSync(skillDir);
    } catch {
      continue;
    }

    // Count YAML task fixture files (skip _-prefixed dirs and non-yaml files)
    const yamlCount = files.filter(
      (f) => !f.startsWith("_") && (f.endsWith(".yaml") || f.endsWith(".yml")),
    ).length;

    if (yamlCount >= MIN_TASKS) {
      skillsWithEval++;
    }
  }

  return { skillsWithEval, totalSkills };
}

export async function collectDoctorReport(
  options: DoctorOptions = {},
): Promise<DoctorReport> {
  // Install-scoped checks (.agents/, vendor dirs, hook wrappers) follow the
  // resolved install root so `oma doctor --global` inspects ~/.agents/ from any
  // directory. Project mode resolves to process.cwd(), so nothing changes there.
  const root = safeGetInstallRoot();
  // The dual-install comparison and the serena project registration are about
  // the directory the user is standing in, not the install root: probing the
  // same path as `home` would make every --global run report the global install
  // as a phantom project install with mode=global.
  const cwd = process.cwd();
  const dualInstall = await checkDualInstall(cwd);
  dualInstall.warnings.push(
    ...checkCliOlderThanInstalls(dualInstall),
    ...checkOmaPathInstalls(),
  );

  // Probe the serena binary in the same batch as the vendor CLIs so every
  // `spawn` is created up front (migration 009's MCP transport runs
  // `command: "serena"`, so a missing binary is a real failure mode).
  const [clis, serenaBinary] = await Promise.all([
    Promise.all(
      CLI_DEFINITIONS.map(([name, cmd, installCmd]) =>
        checkCLI(name, cmd, installCmd),
      ),
    ),
    checkSerenaBinary(),
  ]);

  const mcpChecks: McpCheck[] = clis
    .filter((c) => c.installed)
    .map((cli) => ({ ...cli, mcp: checkMCPConfig(root, cli.name) }));

  const skillChecks = checkSkills(root);

  const vendorDocs = collectVendorDocChecks(root, clis);

  // OMA coordination state and Serena activation are independent concerns.
  const coordinationDir = getCoordinationStorePath(root);
  const hasCoordinationStore = existsSync(coordinationDir);
  let coordinationFileCount = 0;
  if (hasCoordinationStore) {
    try {
      coordinationFileCount = readdirSync(coordinationDir).length;
    } catch {}
  }

  const serenaProjectFile = join(root, ".serena", "project.yml");
  const serenaMemoryDir = join(root, ".serena", "memories");
  const hasSerena = existsSync(serenaProjectFile);
  let serenaFileCount = 0;
  if (existsSync(serenaMemoryDir)) {
    try {
      serenaFileCount = readdirSync(serenaMemoryDir).length;
    } catch {}
  }

  // Only a CLI this install selected is a problem when it is missing.
  const selectedVendors: unknown = loadOmaConfig(root)?.vendors;
  const missingCLIs = clis.filter(
    (c) =>
      !c.installed &&
      Array.isArray(selectedVendors) &&
      selectedVendors.includes(c.name),
  );
  const missingSkills: SkillCheck[] =
    skillChecks.length > 0
      ? skillChecks.filter((s) => !s.installed || !s.hasSkillMd)
      : getAllSkills().map((s) => ({
          name: s.name,
          installed: false,
          hasSkillMd: false,
        }));

  const skillAudit = auditSkills(root);
  const skillEval = computeEvalCoverage(root, skillAudit.skillCount);
  const agentMemory = await collectAgentMemoryCheck(root);
  const providers = await collectProviderCheck(root, agentMemory.status);
  const serenaDaemons = collectSerenaDaemonCheck();
  const serenaDaemonCleanup = collectSerenaDaemonCleanupCheck();
  const registryBlocked = serenaDaemons.registries !== undefined;
  const serenaReap = collectSerenaReapCheck(cwd, registryBlocked);
  const serenaAdapter = collectSerenaAdapterCheck(
    resolveProjectRoot(cwd),
    registryBlocked,
  );
  const serenaTrust = loadSerenaConfig(root).trustAllProjects
    ? readSerenaTrustedProjectPatterns()
    : { status: "opted-out" as const };
  const state = collectStateDoctorCheck(root);
  // The full lineage stays in `oma skill promotions --all`; doctor keeps the
  // figures and the latest line per skill.
  const {
    records: _records,
    procedureRecords: _procedureRecords,
    ...evolution
  } = collectEvolutionSummary(root, collectFeedbackBacklog(root));
  const hookWrappers = collectHookWrapperChecks(root);
  const timezoneAdvisory = collectTimezoneAdvisory(root);
  const removedConfigKeys = collectRemovedConfigKeys(root);
  const configProblems = collectConfigProblems(root);
  // Vendor commands that read a missing file; `oma link` removes them.
  const danglingWrappers = findDanglingVendorWrappers(root);
  const retiredSkills = collectRetiredSkills(root);
  const selfHealing = options.healCheckAgent
    ? evaluateSelfHealingGate({
        workspace: root,
        agentType: options.healCheckAgent,
      })
    : undefined;

  const vendorDocIssues = vendorDocs.filter(
    (d) => d.required && (!d.hasOmaBlock || d.shadowedByClaudeMd === true),
  ).length;
  const selfHealingIssues = selfHealing && !selfHealing.ok ? 1 : 0;
  // Only an issue when Serena's project config exists; OMA coordination state
  // alone must not create a Serena dependency.
  const serenaBinaryIssues =
    providers.codeIntelligence.provider === "serena" &&
    hasSerena &&
    serenaBinary.replCompatible === false
      ? 1
      : 0;

  const gitStatus = inspectRecommendedGitConfig();
  const gitRecommended: GitRecommendedDoctorCheck = {
    available: gitStatus.available,
    allOk: gitStatus.allOk,
    issueCount: gitStatus.issueCount,
    items: gitStatus.items.map((item) => ({
      key: item.key,
      desired: item.desired,
      current: item.current,
      ok: item.ok,
      fixHint: item.fixHint,
    })),
  };

  const totalIssues =
    missingCLIs.length +
    missingSkills.length +
    vendorDocIssues +
    (providers.semanticMemory.provider === "agentmemory"
      ? agentMemory.issues.length
      : 0) +
    providers.issues.length +
    serenaReap.issues.length +
    serenaDaemons.issues.length +
    serenaAdapter.issues.length +
    state.issues.length +
    selfHealingIssues +
    serenaBinaryIssues +
    gitRecommended.issueCount +
    danglingWrappers.length;

  return {
    installRoot: root,
    providers,
    clis,
    mcpChecks,
    skillChecks,
    missingCLIs,
    missingSkills,
    vendorDocs,
    hasCoordinationStore,
    coordinationFileCount,
    hasSerena,
    serenaFileCount,
    serenaBinary,
    agentMemory,
    serenaReap,
    serenaDaemons,
    serenaDaemonCleanup,
    serenaTrust,
    serenaAdapter,
    gitRecommended,
    totalIssues,
    skillAudit,
    skillEval,
    dualInstall,
    state,
    evolution,
    selfHealing,
    hookWrappers,
    timezoneAdvisory,
    removedConfigKeys,
    configProblems,
    danglingWrappers,
    retiredSkills,
  };
}

/**
 * Download a fresh source tarball and install the named skills into
 * `targetDir`. Doctor uses this to repair missing/incomplete skills
 * detected during diagnosis. Network is required only on this path —
 * the diagnosis-only flow stays offline.
 *
 * Replaces the prior `installShared(cwd, cwd)` anti-pattern that always
 * threw `src and dest cannot be the same`.
 *
 * Returns the download notices (opted-in main channel) for
 * the caller to surface.
 */
export async function installSkillsFromRemote(
  targetDir: string,
  skillNames: string[],
  onProgress?: (name: string) => void,
): Promise<string[]> {
  const download = await downloadAndExtract();
  const { dir: repoDir, cleanup } = download;
  try {
    installShared(repoDir, targetDir);
    for (const name of skillNames) {
      onProgress?.(name);
      installSkill(repoDir, name, targetDir);
    }
  } finally {
    cleanup();
  }
  return download.warnings ?? [];
}
