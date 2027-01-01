// apps/cli/platform/model-registry.ts
// Built-in models plus the `models:` block of oma-config.yaml.

import { BUILT_IN_MODELS } from "./model-registry/raw-registry.js";
import {
  type ModelSpec,
  ModelSpecSchema,
  type RuntimeId,
} from "./model-registry/schema.js";

export {
  BUILT_IN_MODELS,
  unlistedModelSpec,
} from "./model-registry/raw-registry.js";
export type {
  EffortLevel,
  EffortSpec,
  ModelSpec,
  RuntimeId,
} from "./model-registry/schema.js";
export { loadInlineUserModels } from "./model-registry/user-models.js";

/**
 * Returns the ModelSpec for a slug, or undefined if unknown. A valid entry in
 * `userModels` (the `models:` block of the caller's config) wins over a
 * built-in one; an entry that is invalid or `api_only` is reported and skipped.
 */
export function getModelSpec(
  slug: string,
  userModels?: Record<string, unknown>,
): ModelSpec | undefined {
  const builtIn = BUILT_IN_MODELS.get(slug);
  if (!userModels || !Object.hasOwn(userModels, slug)) return builtIn;

  const parsed = ModelSpecSchema.safeParse(userModels[slug]);
  if (!parsed.success) {
    console.warn(
      `[model-registry] User inline model "${slug}" failed validation — falling back to core registry. Errors: ${parsed.error.issues.map((i) => i.message).join("; ")}`,
    );
    return builtIn;
  }
  if (parsed.data.supports.api_only) {
    console.warn(
      `[model-registry] User inline model "${slug}": api_only=true is not supported in CLI-only mode — falling back to core registry.`,
    );
    return builtIn;
  }
  if (builtIn)
    console.warn(
      `[model-registry] User inline model "${slug}" overrides a core registry entry.`,
    );
  return parsed.data as ModelSpec;
}

/**
 * Canonical model-slug owner-prefix → CLI vendor map. Single source of truth
 * for the owner-prefix fallback heuristic used when a slug is not a registered
 * ModelSpec. Consumed by vendor-resolution, doctor/profile, and model probe so
 * the mapping is defined exactly once (registered slugs always resolve via
 * getModelSpec(...).cli first; this is only the unregistered-slug fallback).
 */
export const OWNER_TO_CLI: Record<string, RuntimeId> = {
  anthropic: "claude",
  openai: "codex",
  antigravity: "antigravity",
  cursor: "cursor",
  qoder: "qoder",
  qwen: "qwen",
  kiro: "kiro",
  opencode: "opencode",
  kilo: "kilo",
};

/**
 * Resolve a model-slug owner-prefix to its CLI vendor (unregistered-slug
 * fallback). Beyond the literal OWNER_TO_CLI lookup, opencode provider tiers
 * (`opencode-go`, `opencode-zen`, …) all dispatch through the single `opencode`
 * CLI, handled by one prefix rule rather than a key per tier. Returns undefined
 * when the owner maps to no known vendor.
 */
export function ownerToVendor(owner: string): RuntimeId | undefined {
  if (owner in OWNER_TO_CLI) return OWNER_TO_CLI[owner];
  if (owner.startsWith("opencode-")) return "opencode";
  return undefined;
}

/**
 * List built-in slugs grouped by owner. Used by buildUnknownSlugError to show
 * the user the catalog they can pick from without adding a `models:` block.
 */
export function listBuiltInSlugsByOwner(owner: string): string[] {
  const prefix = `${owner}/`;
  return Array.from(BUILT_IN_MODELS.keys())
    .filter((slug) => slug.startsWith(prefix))
    .sort();
}

/**
 * Build an actionable error message for an unknown model slug. Detects whether
 * the slug looks like an OpenRouter entry for a vendor whose CLI we support,
 * and scaffolds the `models:` block the user can paste into oma-config.yaml.
 */
export function buildUnknownSlugError(slug: string, agentId?: string): string {
  const subject = agentId ? `for agent "${agentId}"` : "";
  const parts = slug.split("/");
  const owner = parts[0] ?? "";
  const cliModel = parts.slice(1).join("/");
  const cli = owner ? OWNER_TO_CLI[owner] : undefined;

  const lines: string[] = [
    `Unknown model slug "${slug}"${subject ? ` ${subject}` : ""}.`,
    "",
  ];

  if (cli && cliModel) {
    const builtIn = listBuiltInSlugsByOwner(owner);
    lines.push(
      `This looks like an OpenRouter slug for ${owner} (CLI: ${cli}).`,
      `If your ${cli} CLI accepts this model, register it in .agents/oma-config.yaml:`,
      "",
      "models:",
      `  ${slug}:`,
      `    cli: ${cli}`,
      `    cli_model: ${cliModel}            # confirm via \`${cli} --help\``,
      "    supports:",
      `      native_dispatch_from: [${cli}]`,
      "",
    );
    if (builtIn.length > 0) {
      lines.push(
        `Built-in ${owner} slugs you can use without a models: block:`,
        ...builtIn.map((s) => `  - ${s}`),
        "",
      );
    }
    lines.push("Browse all OpenRouter models: https://openrouter.ai/models");
  } else {
    const supportedOwners = Object.entries(OWNER_TO_CLI)
      .map(([o, c]) => `${o} (${c})`)
      .join(", ");
    lines.push(
      `Owner "${owner ?? "<missing>"}" is not bundled with a forkable CLI.`,
      `Supported owners: ${supportedOwners}.`,
      "",
      `If one of the CLIs above accepts this model, register it in .agents/oma-config.yaml (replace <cli> with its name, for example codex):`,
      "models:",
      `  ${slug}:`,
      "    cli: <cli>",
      `    cli_model: ${cliModel || "<model-name>"}`,
      "    supports:",
      "      native_dispatch_from: [<cli>]",
    );
  }

  return lines.join("\n");
}
