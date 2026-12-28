/**
 * Skill override sections in the shared oma-config (`.agents/oma-config.yaml`),
 * read through the shared config loader.
 *
 * Seven skills used to ship a user-editable config inside their own skill
 * directory. `.agents/skills/` is replaced wholesale on every `oma update`, so
 * those edits did not survive; `.agents/oma-config.yaml` is the one file
 * install/update/uninstall treat as user-owned. Design: docs/decisions/
 * 024-unify-skill-configs.md.
 *
 * Sections are sparse: a user writes only the keys they changed, and an absent
 * key means "use the code default". Shipped defaults deliberately stay in code
 * (or in the shipped skill YAML for agent-read skills) so upstream tuning keeps
 * reaching existing installs.
 *
 * Precedence (§5 of the design):
 *
 *   built-in defaults < oma-config section < env < flags
 *
 * The legacy skill configs are not a tier: the CLI does not read them at all.
 */
import path from "node:path";
import { loadConfigLayers } from "../../utils/config-layers.js";

/** Top-level oma-config keys that hold a skill's user overrides. */
export type SkillSectionName =
  "video" | "image" | "voice" | "hwp" | "pdf" | "scholar" | "market";

export const OMA_CONFIG_RELATIVE_PATH = path.join(".agents", "oma-config.yaml");

function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/**
 * Load global defaults and the nearest project's shared and local YAML.
 * Return undefined when no configuration can be loaded.
 */
export function readRootOmaConfig(
  cwd: string,
): Record<string, unknown> | undefined {
  try {
    const { config, sources } = loadConfigLayers(cwd);
    if (!Object.keys(sources).length) return undefined;
    return isPlainObject(config) ? config : undefined;
  } catch {
    return undefined;
  }
}

/**
 * Read one skill's override section out of an already-parsed root config.
 * Split from {@link loadSkillSection} so a caller that also needs a sibling key
 * (`language:`, say) pays for a single file read.
 */
export function skillSectionFrom(
  root: Record<string, unknown> | undefined,
  section: SkillSectionName,
): Record<string, unknown> | undefined {
  const value = root?.[section];
  return isPlainObject(value) ? value : undefined;
}

/** Read one skill's override section from the effective oma-config. */
export function loadSkillSection(
  cwd: string,
  section: SkillSectionName,
): Record<string, unknown> | undefined {
  return skillSectionFrom(readRootOmaConfig(cwd), section);
}

/** Recursively merge `patch` onto `base`, returning a new object. */
export function deepMerge(
  base: Record<string, unknown>,
  patch: Record<string, unknown>,
): Record<string, unknown> {
  const out: Record<string, unknown> = { ...base };
  for (const [key, value] of Object.entries(patch)) {
    const current = out[key];
    out[key] =
      isPlainObject(value) && isPlainObject(current)
        ? deepMerge(current, value)
        : value;
  }
  return out;
}

/**
 * Rename the snake_case keys of a section to the camelCase keys of its type.
 * An empty value (`key:`) is dropped, so the default stays. Below a key named
 * in `verbatim` the keys are names, such as model IDs, and stay as they are.
 */
export function camelizeKeys(
  section: Record<string, unknown>,
  verbatim: readonly string[] = [],
): Record<string, unknown> {
  const out: Record<string, unknown> = {};
  for (const [key, value] of Object.entries(section)) {
    if (value === null || value === undefined) continue;
    const name = key.replace(/_([a-z])/g, (_, c: string) => c.toUpperCase());
    out[name] =
      isPlainObject(value) && !verbatim.includes(name)
        ? camelizeKeys(value, verbatim)
        : value;
  }
  return out;
}
