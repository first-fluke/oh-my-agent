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

import type { SerenaLanguageAdvisory } from "../../io/serena.js";
import type { SerenaReaperConfig } from "../../io/serena-reaper.js";
import type { HookWrapperCheck } from "./hook-wrapper-check.js";
import type { SerenaDaemonCleanupCheck } from "./serena-daemon-cleanup.js";
import type { SerenaDaemonDoctorCheck } from "./serena-daemons.js";
import type { SerenaRootSummary } from "./serena-reap.js";

export interface SerenaReapDoctorCheck {
  /** All discovered Serena root processes with per-root diagnostics. */
  roots: SerenaRootSummary[];
  /** Total LSP RSS across all roots (MB). */
  totalLspRssMb: number;
  /** Projected RSS that would be freed under current config (MB). */
  reapableRssMb: number;
  /** Number of roots that are reap targets under current config. */
  reapTargetCount: number;
  /** The reaper config in effect (from oma-config.yaml or defaults). */
  config: SerenaReaperConfig;
  /** Track-A advisories: heavy/unmapped languages in .serena/project.yml (T2-2). */
  languageAdvisories: SerenaLanguageAdvisory[];
  /** Summarised issues for the doctor issue counter. */
  issues: string[];
}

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
  /** Whether this project has Serena's project configuration. */
  hasSerena: boolean;
  /** Files in Serena's legacy/knowledge memory directory. */
  serenaFileCount: number;
  /** Availability of the Serena binary and its REPL interface. */
  serenaBinary: CLICheck & { replCompatible: boolean | null };
  agentMemory: AgentMemoryDoctorCheck;
  serenaReap: SerenaReapDoctorCheck;
  /** Shared per-project serena daemons started by `oma bridge`. */
  serenaDaemons: SerenaDaemonDoctorCheck;
  /**
   * Idle-daemon cleanup timer and its watcher fallback. Advisory only: not
   * counted in `totalIssues`.
   */
  serenaDaemonCleanup: SerenaDaemonCleanupCheck;
  serenaTrust?: {
    status:
      | "trusted-by-oma"
      | "user-patterns"
      | "empty"
      | "missing-config"
      | "invalid-config"
      | "opted-out";
    patterns?: string[];
  };
  serenaAdapter?: import("./serena-adapter.js").SerenaAdapterDoctorCheck;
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
   * oma-generated vendor wrappers (links or generated files, in any vendor
   * folder) whose workflow or skill no longer exists in `.agents/`. Each one
   * counts in `totalIssues`; `oma link` removes them.
   */
  danglingWrappers?: import("../../platform/skills-installer/dangling-wrappers.js").DanglingWrapper[];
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
