/**
 * Named install bundles ("presets") that answer several installer prompts at
 * once. They are deliberately a bundle over selection axes that already exist
 * and already have readers:
 *
 *   - skills installed by `oma install` (`PRESETS`, currently also the
 *     `--preset` skill-only values),
 *   - DevTools browser MCPs (`mcp.devtools_browsers`, read by `oma link` /
 *     `oma update` and written by install / `oma update mcp`),
 *   - code-intelligence provider (`providers.code_intelligence`, read by
 *     `syncProviderMcp`),
 *   - `--with-new-skills` for `oma update` (the existing pruning opt-in).
 *
 * Serena's MCP transport (`serena.mode`, bridge by default) is *not* an
 * install-time prompt, so it is intentionally absent: a preset must not add an
 * axis no prompt or flag can override. The same applies to vendor targets and
 * `model_preset`, which are prompt-first choices outside the skill bundle.
 *
 * Membership is derived from each SKILL.md description; see the README table.
 * `all` is exactly the default install (`PRESETS.all`).
 */
import { PRESETS } from "../constants/index.js";
import type { DevToolsBrowser } from "../vendors/serena.js";

export const INSTALL_PRESET_NAMES = [
  "all",
  "engineer",
  "researcher",
  "marketing",
] as const;

export type InstallPresetName = (typeof INSTALL_PRESET_NAMES)[number];

/** The live registry; `PRESETS.all` is optional in the generated index type. */
const ALL_SKILLS: readonly string[] = PRESETS.all ?? [];

/**
 * Concrete browsers for the bundle, or `"default"` to keep the existing
 * browser prompt contract (saved choice, then Aside for a person, then none
 * under `--yes` / CI).
 */
export type InstallPresetBrowsers = DevToolsBrowser[] | "default";

export interface InstallPreset {
  description: string;
  /** Skills installed/enabled by this bundle. */
  skills: readonly string[];
  devToolsBrowsers: InstallPresetBrowsers;
  codeIntelligence: "serena" | "gortex";
  /** `oma update`: keep skills new in the release instead of pruning them. */
  withNewSkills: boolean;
}

export const INSTALL_PRESETS: Record<InstallPresetName, InstallPreset> = {
  all: {
    description:
      "Everything — all skills, Serena, and today's default browser prompt",
    skills: ALL_SKILLS,
    devToolsBrowsers: "default",
    codeIntelligence: "serena",
    withNewSkills: true,
  },
  engineer: {
    description:
      "Software engineering — implementation, review, debugging, infra, and repo workflow",
    skills: [
      "oma-architecture",
      "oma-backend",
      "oma-brainstorm",
      "oma-db",
      "oma-debug",
      "oma-design",
      "oma-dev-workflow",
      "oma-docs",
      "oma-explanation",
      "oma-frontend",
      "oma-mobile",
      "oma-observability",
      "oma-orchestration",
      "oma-pm",
      "oma-qa",
      "oma-refactor",
      "oma-scm",
      "oma-search",
      "oma-security",
      "oma-tf-infra",
      "oma-unslop",
    ],
    devToolsBrowsers: "default",
    codeIntelligence: "serena",
    withNewSkills: false,
  },
  researcher: {
    description:
      "Research — literature, market evidence, document extraction, and academic writing",
    skills: [
      "oma-academic-writing",
      "oma-explanation",
      "oma-hwp",
      "oma-market",
      "oma-pdf",
      "oma-scholar",
      "oma-scm",
      "oma-search",
      "oma-translation",
    ],
    // Research skills fetch evidence through APIs and document tools; they do
    // not drive a browser, so the bundle does not trigger the Aside install.
    devToolsBrowsers: [],
    codeIntelligence: "serena",
    withNewSkills: false,
  },
  marketing: {
    description:
      "Marketing — market research, visual design, content production, and decks",
    skills: [
      "oma-design",
      "oma-image",
      "oma-market",
      "oma-pm",
      "oma-scm",
      "oma-slide",
      "oma-translation",
      "oma-unslop",
      "oma-video",
      "oma-voice",
    ],
    // Marketing reviews live landing and competitor pages; Chrome DevTools MCP
    // is the browser entry that inspects a page without the Aside installer.
    devToolsBrowsers: ["chrome"],
    codeIntelligence: "serena",
    withNewSkills: false,
  },
};

export function isInstallPresetName(
  value: unknown,
): value is InstallPresetName {
  return (
    typeof value === "string" &&
    (INSTALL_PRESET_NAMES as readonly string[]).includes(value)
  );
}

/**
 * Resolve a bundle name from the explicit flag and the persisted `preset:` key.
 * An explicit non-bundle value (a legacy skill-only preset) stays skill-only;
 * an absent flag falls back to the persisted bundle, then to `undefined`
 * (today's per-axis behavior).
 */
export function resolveInstallPresetName(
  explicit: string | undefined,
  persisted: string | null | undefined,
): InstallPresetName | undefined {
  if (explicit !== undefined) {
    return isInstallPresetName(explicit) ? explicit : undefined;
  }
  return isInstallPresetName(persisted) ? persisted : undefined;
}

/**
 * Assert that every bundle is drawn from the live skill catalogue and has no
 * duplicate entries. A typo or a skill removed from the release fails loud
 * rather than installing a half-empty role.
 */
export function assertInstallPresetIntegrity(): void {
  const catalogue = new Set(ALL_SKILLS);
  for (const [name, preset] of Object.entries(INSTALL_PRESETS)) {
    const seen = new Set<string>();
    for (const skill of preset.skills) {
      if (!catalogue.has(skill)) {
        throw new Error(
          `[install-presets] Preset "${name}" references unknown skill "${skill}".`,
        );
      }
      if (seen.has(skill)) {
        throw new Error(
          `[install-presets] Preset "${name}" lists "${skill}" twice.`,
        );
      }
      seen.add(skill);
    }
  }
}

assertInstallPresetIntegrity();
