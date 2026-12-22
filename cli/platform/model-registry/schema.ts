// cli/platform/model-registry/schema.ts
// Zod schema for user-provided ModelSpec validation.

import { z } from "zod";
import { VENDORS } from "../../constants/vendors.js";
import { MODEL_OWNER_CLIS } from "./types.js";

const RuntimeIdSchema = z.enum(MODEL_OWNER_CLIS);

/**
 * Valid CLI values for model specs. Extends the canonical VENDORS set with
 * "opencode", which is an extension-class vendor (not a hook vendor) and
 * therefore excluded from VENDORS, but is a valid host CLI for user-defined
 * model entries. OpenCode models are environment/subscription-dependent and
 * validated dynamically via `opencode models` — no hardcoded specs are
 * shipped in raw-registry.ts. "kilo" (Kilo Code, an opencode fork) is accepted
 * on the same terms: its `provider/model` slugs come from `kilo models`.
 */
const CliSchema = z.enum([...VENDORS, "opencode", "kilo"] as const);

const EffortLevelSchema = z.enum(["none", "low", "medium", "high", "xhigh"]);

const ThinkingModeSchema = z.enum(["none", "dynamic", "fixed"]);

const EffortSpecSchema = z.union([
  z.object({ type: z.literal("granular"), levels: z.array(EffortLevelSchema) }),
  z.object({ type: z.literal("cli-session"), auto_default: EffortLevelSchema }),
  z.object({
    type: z.literal("thinking-budget"),
    modes: z.array(ThinkingModeSchema),
  }),
  z.object({ type: z.literal("binary-thinking") }),
  z.null(),
]);

export const ModelSpecSchema = z.object({
  cli: CliSchema,
  cli_model: z.string().min(1),
  supports: z.object({
    effort: EffortSpecSchema.default(null),
    apply_patch: z.boolean().default(false),
    task_budget: z.boolean().default(false),
    prompt_cache: z.boolean().default(false),
    computer_use: z.boolean().default(false),
    native_dispatch_from: z.array(RuntimeIdSchema),
    api_only: z.boolean().default(false),
  }),
  pricing_note: z.string().optional(),
  auth_hint: z.string().min(1).optional(),
  subscription_tier: z.string().optional(),
});
