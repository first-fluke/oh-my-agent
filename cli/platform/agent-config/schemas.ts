import { z } from "zod";
import {
  BraveConfigSchema,
  ExaConfigSchema,
  HonchoConfigSchema,
  ProvidersSchema,
} from "../../utils/providers.js";

// ---------------------------------------------------------------------------
// AgentSpec — object only (no string shorthand)
// ---------------------------------------------------------------------------

// The owner is a registry owner (openai, anthropic, ...) or a `providers.<name>`
// key; the model part also admits `_` and `:` for provider-native ids such as
// `exaone/k-exaone_v2.5` or a gateway chain like `free/auto:coding`.
const ModelSlugSchema = z
  .string()
  .regex(
    /^[a-z][a-z0-9-]*\/[a-z0-9][a-z0-9._:-]+$/,
    "Model slug must be in owner/model format (e.g. openai/gpt-5.4)",
  );

const EffortLevelSchema = z.enum(["none", "low", "medium", "high", "xhigh"]);

const MemoryTierSchema = z.enum(["user", "project", "local"]);

const AgentSpecSchema = z.object({
  model: ModelSlugSchema,
  effort: EffortLevelSchema.optional(),
  thinking: z.boolean().optional(),
  memory: MemoryTierSchema.optional(),
});

export type AgentSpec = z.infer<typeof AgentSpecSchema>;

/**
 * `agents.default`: tuning applied to every role that sets none of its own.
 * It carries no model — the preset or the per-role entry decides that.
 */
const AgentDefaultsSchema = z
  .object({
    /** Vendor used when nothing else selects one (was top-level `default_cli`). */
    cli: z.string().min(1).optional(),
    effort: EffortLevelSchema.optional(),
    thinking: z.boolean().optional(),
    memory: MemoryTierSchema.optional(),
  })
  .strict();

export type AgentDefaults = z.infer<typeof AgentDefaultsSchema>;

// ---------------------------------------------------------------------------
// Zod schemas for runtime validation
// ---------------------------------------------------------------------------

const AgentIdValues = [
  "architecture",
  "design",
  "qa",
  "pm",
  "backend",
  "frontend",
  "mobile",
  "db",
  "debug",
  "tf-infra",
  "retrieval",
] as const;

const _AgentIdSchema = z.enum(AgentIdValues);

// Partial record — zod v4 makes z.record exhaustive over enum keys. Use a
// plain object with every entry optional so users can override subsets.
const AgentsMapSchema = z
  .object({
    default: AgentDefaultsSchema.optional(),
    // Removed role. Still accepted, with any shape, so a file that kept the
    // key parses; the loader drops it (see removed-keys.ts).
    orchestrator: z.unknown().optional(),
    architecture: AgentSpecSchema.optional(),
    design: AgentSpecSchema.optional(),
    qa: AgentSpecSchema.optional(),
    pm: AgentSpecSchema.optional(),
    backend: AgentSpecSchema.optional(),
    frontend: AgentSpecSchema.optional(),
    mobile: AgentSpecSchema.optional(),
    db: AgentSpecSchema.optional(),
    debug: AgentSpecSchema.optional(),
    refactor: AgentSpecSchema.optional(),
    docs: AgentSpecSchema.optional(),
    "tf-infra": AgentSpecSchema.optional(),
    explore: AgentSpecSchema.optional(),
    eval: AgentSpecSchema.optional(),
  })
  .strict();

const OmaDocsConfigSchema = z
  .object({
    auto_verify: z.boolean().optional(),
    check_urls: z.boolean().optional(),
    exclude: z.array(z.string()).optional(),
  })
  .strict();

/** One sparse skill override section — see design 024 §4. */
const SkillSectionSchema = z.record(z.string(), z.unknown()).optional();

export const OmaConfigSchema = z
  .object({
    language: z.string().default("en"),
    model_preset: z.string().min(1),
    /** Named install bundle; validated by `isInstallPresetName` at the reader. */
    preset: z.string().min(1).optional(),
    free: z
      .object({
        base_url: z.string().min(1).optional(),
        api_key_env: z
          .string()
          .regex(/^[A-Za-z_][A-Za-z0-9_]*$/)
          .optional(),
        model: z.string().min(1).optional(),
      })
      .strict()
      .optional(),
    date_format: z.enum(["ISO", "US", "EU"]).optional(),
    timezone: z.string().optional(),
    auto_update_cli: z.boolean().optional(),
    diagnostic_feedback: z
      .object({
        enabled: z.boolean().optional(),
        host_diagnostics: z.boolean().optional(),
        timeout_ms: z.number().int().min(100).max(10_000).optional(),
      })
      .strict()
      .optional(),
    telemetry: z.boolean().optional(),
    vendor_auto_update: z.boolean().optional(),
    providers: ProvidersSchema.optional(),
    brave: BraveConfigSchema.optional(),
    exa: ExaConfigSchema.optional(),
    honcho: HonchoConfigSchema.optional(),
    agents: AgentsMapSchema.optional(),
    models: z.record(z.string(), z.unknown()).optional(),
    // Removed key. Still accepted, with any shape, so a file that kept it
    // parses; the loader drops it (see removed-keys.ts).
    custom_presets: z.unknown().optional(),
    // Installer vendor selection (a list). Older templates documented an
    // unread `vendors.pi` map; accept it so those files still parse.
    vendors: z
      .union([z.array(z.string()), z.record(z.string(), z.unknown())])
      .optional(),
    session: z.unknown().optional(),
    docs: OmaDocsConfigSchema.optional(),
    // Sparse per-skill overrides (design 024). Deliberately unvalidated shapes:
    // each skill owns its own key set, and a strict mirror here would reject a
    // key the day a skill adds one, taking the whole config down with it.
    video: SkillSectionSchema,
    image: SkillSectionSchema,
    voice: SkillSectionSchema,
    hwp: SkillSectionSchema,
    pdf: SkillSectionSchema,
    scholar: SkillSectionSchema,
    // Legacy spelling of `agents.default.cli`; still read, migrated by 033.
    default_cli: z.string().optional(),
  })
  .passthrough();

// ---------------------------------------------------------------------------
// Zod schemas for VendorConfig and CliConfig
// ---------------------------------------------------------------------------

const VendorConfigSchema = z
  .object({
    command: z.string().optional(),
    subcommand: z.string().optional(),
    prompt_flag: z
      .string()
      .optional()
      .transform((value) => {
        if (value === undefined) return undefined;
        const normalized = value.trim().toLowerCase();
        if (
          normalized === "" ||
          normalized === "none" ||
          normalized === "null"
        ) {
          return null;
        }
        return value;
      }),
    auto_approve_flag: z.string().optional(),
    read_only_flag: z.string().optional(),
    edit_only_flag: z.string().optional(),
    output_format_flag: z.string().optional(),
    output_format: z.string().optional(),
    model_flag: z.string().optional(),
    default_model: z.string().optional(),
    isolation_env: z.string().optional(),
    isolation_flags: z.string().optional(),
  })
  .passthrough()
  .transform((value) => ({
    ...value,
    prompt_flag: value.prompt_flag ?? undefined,
  }));

// `active_vendor` is deliberately absent: design 024 §4.6 removed it as a
// resolution tier. `.passthrough()` still tolerates it in a user's file.
export const CliConfigSchema = z
  .object({
    vendors: z.record(z.string(), VendorConfigSchema).optional(),
  })
  .passthrough()
  .transform((value) => ({
    vendors: value.vendors ?? {},
  }));
