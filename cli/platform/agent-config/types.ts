import type { AgentDefaults, AgentSpec } from "./schemas.js";

// ---------------------------------------------------------------------------
// AgentId — canonical set of agent role identifiers
// ---------------------------------------------------------------------------

export type AgentId =
  | "orchestrator"
  | "design"
  | "architecture"
  | "qa"
  | "pm"
  | "backend"
  | "frontend"
  | "mobile"
  | "db"
  | "debug"
  | "refactor"
  | "docs"
  | "tf-infra"
  | "explore"
  | "eval";

// ---------------------------------------------------------------------------
// BuiltInPresetKey — the shipped presets
// ---------------------------------------------------------------------------

export type BuiltInPresetKey =
  | "antigravity"
  | "claude"
  | "codex"
  | "cursor"
  | "kiro"
  | "qwen"
  | "mixed";

// ---------------------------------------------------------------------------
// ModelPreset — built-in or user-defined preset definition
// ---------------------------------------------------------------------------

export interface ModelPreset {
  description: string;
  /** Only valid on custom_presets entries. Built-in presets do not extend. */
  extends?: string;
  /** Every canonical agent role required when no extends. Partial when extends is set. */
  agent_defaults: Partial<Record<AgentId, AgentSpec>>;
}

// ---------------------------------------------------------------------------
// UserModelSpec — inline user-defined model (formerly models.yaml)
// ---------------------------------------------------------------------------

export type UserModelSpec = {
  cli: string;
  cli_model: string;
  supports?: {
    native_dispatch_from?: string[];
    thinking?: boolean;
    effort?: unknown;
    apply_patch?: boolean;
    task_budget?: boolean;
    prompt_cache?: boolean;
    computer_use?: boolean;
    api_only?: boolean;
  };
  pricing_note?: string;
  auth_hint?: string;
  subscription_tier?: string;
};

// ---------------------------------------------------------------------------
// VendorConfig
// ---------------------------------------------------------------------------

export type VendorConfig = {
  command?: string;
  subcommand?: string;
  prompt_flag?: string;
  auto_approve_flag?: string;
  /** Declares a read-only restriction supported by this CLI or custom wrapper.
   * Omit to use a built-in default; an explicitly empty value is rejected. */
  read_only_flag?: string;
  /** Declares a restriction that approves file edits and nothing else.
   * Omit to use a built-in default; an explicitly empty value is rejected. */
  edit_only_flag?: string;
  output_format_flag?: string;
  output_format?: string;
  model_flag?: string;
  default_model?: string;
  isolation_env?: string;
  isolation_flags?: string;
};

// ---------------------------------------------------------------------------
// OmaConfig — single-file unified configuration schema
// ---------------------------------------------------------------------------

export interface OmaDocsConfig {
  /**
   * When true, runs `oma docs verify --json` at the end of /scm, /work, and
   * /ultrawork workflows. Warn-only — never blocks workflow completion.
   * Default: false when absent.
   */
  auto_verify?: boolean;
  /**
   * When true (default), `oma docs verify` runs URL link checks in the
   * background — delegating to `lychee` if installed, else falling back to
   * the built-in HEAD checker. When false, URL refs are not checked at all
   * (user is expected to run `lychee` or similar tool separately).
   * Default: true when absent.
   */
  check_urls?: boolean;
  /**
   * Glob patterns (repo-root-relative, POSIX) for markdown trees that
   * `oma docs verify` must NOT scan. Use for committed-but-non-prose trees
   * that legitimately contain unresolvable refs: benchmark run artifacts,
   * translation mirrors (validated separately by `oma docs i18n`), vendored
   * docs, etc. Matched with minimatch (`{ dot: true }`) against each doc's
   * relative path. Gitignored paths are already skipped automatically and do
   * not need an entry here.
   * Default: [] when absent.
   */
  exclude?: string[];
}

/**
 * Sparse per-skill override sections. Absent key = code default, so every
 * level is a partial record rather than a typed mirror of the skill's config —
 * copying a shipped default into the user's file would pin it and freeze
 * upstream tuning. See `skill-sections.ts` and design 024.
 */
export type SkillOverrideSection = Record<string, unknown>;

export interface OmaConfig {
  providers?: import("../../utils/providers.js").ProvidersConfig;
  honcho?: import("../../utils/providers.js").HonchoConfig;
  brave?: import("../../utils/providers.js").BraveConfig;
  exa?: import("../../utils/providers.js").ExaConfig;
  language: string;
  /** "auto" inherits vendor agent settings; otherwise a built-in or custom preset key. */
  model_preset: string;
  /**
   * Named install bundle chosen by `oma install --preset` (all | engineer |
   * researcher | marketing). Absent keeps the per-axis prompt behavior.
   */
  preset?: string;
  /** Legacy spelling of `providers.free` (still read; migration 033 moves it). */
  free?: { base_url?: string; api_key_env?: string; model?: string };
  date_format?: "ISO" | "US" | "EU";
  timezone?: string;
  auto_update_cli?: boolean;
  /**
   * Opt into Claude Code telemetry. When false (default), oh-my-agent sets
   * `DISABLE_TELEMETRY=1` in `.claude/settings.json`. When true, the flag is
   * omitted so features that gate on telemetry (e.g. Remote Control) work.
   */
  telemetry?: boolean;
  /**
   * One switch for every selected vendor CLI's own self-updater. `false`
   * writes each vendor's update opt-out, `true` removes the opt-outs oma
   * wrote, and an absent key leaves vendor settings untouched. See
   * `vendors/auto-update.ts`.
   */
  vendor_auto_update?: boolean;
  /**
   * Per-agent overrides applied as shallow merge on top of preset. The
   * reserved `default` entry holds effort / thinking / memory for roles that
   * set none (never a model).
   */
  agents?: Partial<Record<AgentId, AgentSpec>> & { default?: AgentDefaults };
  /** Inline user-defined model slugs (formerly models.yaml) */
  models?: Record<string, UserModelSpec>;
  /** User-defined presets; may extend a built-in */
  custom_presets?: Record<string, ModelPreset>;
  /** Installer vendor selection; legacy templates may still hold a map. */
  vendors?: string[] | Record<string, unknown>;
  session?: {
    quota_cap?: Record<string, unknown>;
    execution?: { timeout_seconds?: number; deadline?: string };
  };
  /** Native edit diagnostic deltas from an already running Serena daemon. */
  diagnostic_feedback?: {
    enabled?: boolean;
    host_diagnostics?: boolean;
    timeout_ms?: number;
  };
  /** oma-docs skill configuration */
  docs?: OmaDocsConfig;
  /** Sparse skill overrides — see {@link SkillOverrideSection} */
  video?: SkillOverrideSection;
  image?: SkillOverrideSection;
  voice?: SkillOverrideSection;
  hwp?: SkillOverrideSection;
  pdf?: SkillOverrideSection;
  /** `base_url` only; the rest of scholar-config.yaml is protocol shape. */
  scholar?: SkillOverrideSection;
  /** Legacy spelling of `agents.default.cli` (still read; migration 033 moves it). */
  default_cli?: string;
}

/** The `vendors:` capability registry of cli-config.yaml. See config-io.ts. */
export type CliConfig = {
  vendors: Record<string, VendorConfig>;
};
