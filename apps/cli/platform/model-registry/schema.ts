// apps/cli/platform/model-registry/schema.ts
// The model spec: what a `models:` entry of oma-config.yaml may hold, and the
// types derived from it.

import { z } from "zod";
import { VENDORS } from "../../constants/vendors.js";

/** CLIs that can own a registry model or start it themselves. */
const MODEL_OWNER_CLIS = [
  "claude",
  "codex",
  "cursor",
  "antigravity",
  "qoder",
  "qwen",
  "kiro",
  "kimi",
  "opencode",
  "kilo",
] as const;

/**
 * `pi` never owns a model. It is a RuntimeId only as a resolved plan target:
 * pi is a proxy that can run any real-provider model, so resolve-plan may set
 * `plan.cli = "pi"` when the pi vendor override is active.
 */
export type RuntimeId = (typeof MODEL_OWNER_CLIS)[number] | "pi";

/**
 * Valid `cli` values. "opencode" and "kilo" (an opencode fork) are extension
 * vendors and so not in VENDORS, but they host user-defined models; their
 * `provider/model` slugs come from `opencode models` / `kilo models`, so none
 * is shipped in raw-registry.ts.
 */
const CliSchema = z.enum([...VENDORS, "opencode", "kilo"] as const);

const EffortLevelSchema = z.enum(["none", "low", "medium", "high", "xhigh"]);
export type EffortLevel = z.infer<typeof EffortLevelSchema>;

const EffortSpecSchema = z.union([
  z.object({ type: z.literal("granular"), levels: z.array(EffortLevelSchema) }),
  // Older `models:` entries for Claude Code say this. Effort works for them too.
  z.object({ type: z.literal("cli-session"), auto_default: EffortLevelSchema }),
  z.object({
    type: z.literal("thinking-budget"),
    modes: z.array(z.enum(["none", "dynamic", "fixed"])),
  }),
  z.object({ type: z.literal("binary-thinking") }),
  z.null(),
]);
export type EffortSpec = z.infer<typeof EffortSpecSchema>;

export const ModelSpecSchema = z.object({
  cli: CliSchema,
  cli_model: z.string().min(1),
  supports: z.object({
    effort: EffortSpecSchema.default(null),
    native_dispatch_from: z.array(z.enum(MODEL_OWNER_CLIS)),
    api_only: z.boolean().optional(),
  }),
  auth_hint: z.string().min(1).optional(),
});

/** A validated spec. `cli` is narrowed to the runtimes that dispatch models. */
export type ModelSpec = Omit<
  z.infer<typeof ModelSpecSchema>,
  "cli" | "supports"
> & {
  cli: RuntimeId;
  supports: {
    effort: EffortSpec;
    native_dispatch_from: RuntimeId[];
    api_only?: boolean;
  };
};
