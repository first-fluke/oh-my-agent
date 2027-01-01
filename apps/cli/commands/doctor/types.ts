import type { CLICheck, SkillCheck } from "../../types/index.js";
import type {
  MemoryDaemonResult,
  MemoryProviderStatus,
  MemoryServicePresence,
} from "../../types/memory.js";
import type { SkillAuditReport } from "../skills/audit.js";
import type { DualInstallReport } from "./dual-install.js";

/** Eval fixture coverage summary — computed cheaply from filesystem scan. */
export interface SkillEvalCoverage {
  /** Number of skills that have >= MIN_TASKS task fixture YAML files under .agents/eval/<skill>/. */
  skillsWithEval: number;
  /** Total number of installed skills. */
  totalSkills: number;
}

export interface McpCheck extends CLICheck {
  mcp: { configured: boolean; path?: string };
}

export interface VendorDocCheck {
  fileName: string;
  required: boolean;
  hasOmaBlock: boolean;
  /**
   * AGENTS.md only: a `./CLAUDE.md` exists without an `@AGENTS.md` import, so
   * Claude Code would read CLAUDE.md alone and skip the OMA block.
   */
  shadowedByClaudeMd?: boolean;
}

export interface AgentMemoryRetryQueueCheck {
  path: string;
  total: number;
  invalid: number;
}

export interface AgentMemoryDaemonCheck
  extends Pick<
    MemoryDaemonResult,
    "pidPath" | "ownedPid" | "ownedProcessRunning" | "endpoint"
  > {}

export interface AgentMemoryBinaryCheck {
  command: string;
  available: boolean;
  path?: string;
}

export interface AgentMemoryDoctorCheck {
  status: MemoryProviderStatus;
  binary: AgentMemoryBinaryCheck;
  retryQueue: AgentMemoryRetryQueueCheck;
  service: MemoryServicePresence;
  daemon: AgentMemoryDaemonCheck;
  issues: string[];
}

export interface StateIndexDoctorCheck {
  path: string;
  exists: boolean;
  parseOk: boolean;
  active: Record<string, string>;
  missingActive: Array<{ category: string; sid: string }>;
  error?: string;
}

export interface StateSessionDoctorCheck {
  sid: string;
  metaOk: boolean;
  invalidEventLines: number;
}

export interface HookOrderDoctorCheck {
  vendor: string;
  settingsPath: string;
  configured: boolean;
  parseOk: boolean;
  promptEvent?: string;
  order: string[];
  ok: boolean;
  agentMemory: "absent" | "after-skill-injector" | "before-skill-injector";
  error?: string;
}

export interface StateDoctorCheck {
  rootPath: string;
  rootExists: boolean;
  gitignored: boolean;
  gitignoreSkipped: boolean;
  index: StateIndexDoctorCheck;
  sessions: StateSessionDoctorCheck[];
  archiveSessions: number;
  issues: string[];
  hookOrder: HookOrderDoctorCheck[];
}

import type { HookWrapperCheck } from "./hook-wrapper-check.js";

/** Recommended global git settings checked by doctor (rerere, defaultBranch). */
export interface GitRecommendedDoctorCheck {
  available: boolean;
  allOk: boolean;
  issueCount: number;
  items: Array<{
    key: string;
    desired: string;
    current: string | null;
    ok: boolean;
    fixHint: string;
  }>;
}

export interface DoctorReport {
  providers?: import("./providers.js").ProviderDoctorCheck;
  /**
   * Root the install-scoped checks ran against — `~/.agents/`'s parent under
   * `--global`, otherwise the project dir. Also the root `oma doctor`'s repair
   * prompt installs missing skills into.
   */
  installRoot: string;
  clis: CLICheck[];
  mcpChecks: McpCheck[];
  skillChecks: SkillCheck[];
  missingCLIs: CLICheck[];
  missingSkills: SkillCheck[];
  vendorDocs: VendorDocCheck[];
  hasCoordinationStore: boolean;
  coordinationFileCount: number;
  agentMemory: AgentMemoryDoctorCheck;
  /** Recommended global git config (rerere.enabled, init.defaultBranch). */
  gitRecommended: GitRecommendedDoctorCheck;
  totalIssues: number;
  skillAudit: SkillAuditReport;
  skillEval: SkillEvalCoverage;
  dualInstall: DualInstallReport;
  state: StateDoctorCheck;
  hookWrappers: HookWrapperCheck[];
  /**
   * Shared config still pins the old template timezone while the host runs
   * elsewhere. Advisory only: not counted in `totalIssues`.
   */
  timezoneAdvisory?: import("./timezone-advisory.js").TimezoneAdvisory | null;
  /**
   * Removed config keys still present in a config file. The loader ignores
   * them. Advisory only: not counted in `totalIssues`.
   */
  removedConfigKeys?: import("./removed-config-keys.js").RemovedConfigKeyNotice[];
  /**
   * Codex keeps the folders for reports and notes read-only in the user's own
   * sessions. Advisory only: not counted in `totalIssues`.
   */
  codexReports?: import("./codex-reports.js").CodexReportsHint | null;
  /**
   * Unknown keys and wrong values in the config files. Advisory only: not
   * counted in `totalIssues`.
   */
  configProblems?: string[];
  /**
   * Folders in which the hosts miss a skill or a workflow. Each one counts in
   * `totalIssues`; `oma link` fills them.
   */
  hostSkills?: import("./host-skills.js").HostSkillsGap[];
  /**
   * oma's old entries in the folders of the hosts; `oma link` removes them. One
   * whose target is gone counts in `totalIssues`, a second one of a skill does
   * not.
   */
  oldEntries?: import("../../platform/skills-installer/host-entries.js").HostEntry[];
  /**
   * Links that Git wrote as text where a host reads. All of them together count
   * as one in `totalIssues`.
   */
  linkTexts?: import("../../platform/link-texts.js").LinkText[];
  /**
   * Skills oma installed that this release no longer ships. They are kept
   * (nothing proves they are unmodified). Advisory only: not counted in
   * `totalIssues`.
   */
  retiredSkills?: import("./retired-skills.js").RetiredSkillNotice[];
  /**
   * Skills a host lists twice, from the OMA plugin and from `oma install`.
   * Advisory only: not counted in `totalIssues`.
   */
  pluginDuplicates?: import("./plugin-duplicates.js").PluginDuplicate[];
  /**
   * Role files an older oma wrote for a host that `vendors` does not list, so
   * no update touches them. Advisory only: not counted in `totalIssues`.
   */
  unlistedRoleFiles?: import("../../platform/unlisted-role-files.js").UnlistedRoleFiles[];
}
