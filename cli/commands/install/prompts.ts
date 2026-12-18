import { dirname } from "node:path";
import * as p from "@clack/prompts";
import pc from "picocolors";
import { getVendorCapabilities } from "../../constants/vendor-capabilities.js";
import { getExistingInstallPreset } from "../../platform/install-preset-store.js";
import {
  INSTALL_PRESET_NAMES,
  INSTALL_PRESETS,
  type InstallPreset,
  type InstallPresetName,
} from "../../platform/install-presets.js";
import {
  CLI_SKILLS_DIR,
  type ExtensionVendor,
  getAllSkills,
  getVendorDisplayPath,
  isExtensionVendor,
  PRESETS,
  type SkillTargetSpec,
  vendorRequiresHomeConsent,
} from "../../platform/skills-installer.js";
import type { CliTool, CliVendor } from "../../types/index.js";
import { getExistingPreset } from "./preferences.js";

/**
 * Built-in single-vendor model presets, keyed by the CLI vendor they target.
 * `mixed` is intentionally excluded — it is a cross-vendor meta-preset, not a
 * single vendor. A vendor in this set has a matching preset; a vendor outside
 * it (OpenCode, grok, kiro, copilot, pi, …) relies on native subagent dispatch
 * and only needs `model_preset` for the cross-vendor `oma agent spawn` fallback.
 */
export const PRESET_BACKED_VENDORS = [
  "claude",
  "codex",
  "cursor",
  "qwen",
  "antigravity",
] as const satisfies readonly CliVendor[];

/** Selected vendors that have a matching single-vendor preset. */
export function selectedPresetVendors(vendors: CliVendor[]): CliVendor[] {
  return vendors.filter((v) =>
    (PRESET_BACKED_VENDORS as readonly CliVendor[]).includes(v),
  );
}

/**
 * Resolve the model_preset default given the user's already-chosen vendors and
 * any preset already in config. Used to seed the interactive prompt and as the
 * value written when the preset step is skipped.
 *
 *   1. an existing preset (re-install) is preserved verbatim — built-in *or*
 *      custom (e.g. a generated OpenCode preset) — so install never clobbers it;
 *   2. otherwise auto follows the invoking vendor's own agent configuration.
 */
export function resolveDefaultPreset(
  existingPreset: string | null,
  _vendors: CliVendor[],
): string {
  return existingPreset ?? "auto";
}

export async function promptModelPreset(
  installRoot: string,
  vendors: CliVendor[],
  nonInteractive: boolean,
  cleanup: () => void,
): Promise<string> {
  const BUILT_IN_PRESET_OPTIONS: {
    value: string;
    label: string;
    hint: string;
  }[] = [
    {
      value: "auto",
      label: "Auto (recommended)",
      hint: "Use the current CLI's native agent configuration",
    },
    {
      value: "free",
      label: "FreeLLMAPI",
      hint: "Local API gateway (requires FREELLM_API_KEY and a running server)",
    },
    {
      value: "claude",
      label: "Claude Code",
      hint: "Claude Max subscription holders",
    },
    {
      value: "codex",
      label: "Codex",
      hint: "ChatGPT Plus/Pro subscription holders",
    },
    {
      value: "cursor",
      label: "Cursor Agent",
      hint: "Cursor editor with built-in agent",
    },
    {
      value: "qwen",
      label: "Qwen Code",
      hint: "Qwen Code subscription holders",
    },
    {
      value: "antigravity",
      label: "Antigravity CLI (agy)",
      hint: "Gemini 4 Argon impl + Gemini 3.8 Flash orchestration",
    },
    {
      value: "mixed",
      label: "Mixed (cross-vendor)",
      hint: "Claude orchestrator + cross-vendor subagents",
    },
  ];

  const existingPreset = getExistingPreset(installRoot);
  const defaultPreset = resolveDefaultPreset(existingPreset, vendors);

  if (nonInteractive) {
    return defaultPreset;
  }

  // When the user selected only native-dispatch vendors (e.g. OpenCode) that
  // have no matching single-vendor preset, model_preset only affects the
  // cross-vendor `oma agent spawn` fallback. Make the step optional so these
  // users aren't forced into a misleading single-vendor preset (#580).
  if (selectedPresetVendors(vendors).length === 0) {
    p.log.info(
      pc.dim(
        "Auto follows the current CLI's agent configuration. Choose a fixed " +
          "preset only to pin models or route agents across vendors.",
      ),
    );
    const configure = await p.confirm({
      message: `Pick a cross-vendor model preset? (otherwise defaults to '${defaultPreset}')`,
      initialValue: false,
    });
    if (p.isCancel(configure)) {
      cleanup();
      p.cancel("Cancelled.");
      process.exit(0);
    }
    if (!configure) {
      return defaultPreset;
    }
  }

  // Keep custom presets selectable so a re-install preserves the user's choice.
  if (!BUILT_IN_PRESET_OPTIONS.some((o) => o.value === defaultPreset)) {
    BUILT_IN_PRESET_OPTIONS.unshift({
      value: defaultPreset,
      label: defaultPreset,
      hint: "Current custom preset",
    });
  }

  const modelPreset = await p.select({
    message: "Model preset?",
    options: BUILT_IN_PRESET_OPTIONS,
    initialValue: defaultPreset,
  });

  if (p.isCancel(modelPreset)) {
    cleanup();
    p.cancel("Cancelled.");
    process.exit(0);
  }

  return modelPreset as string;
}

/**
 * CLI tools selection — asked before the model preset so the chosen vendors
 * can drive whether the preset step is required (#580). On re-install the
 * existing preset still seeds the initial vendor selection.
 * Auto-exclude HOME-write vendors on Windows / CI where symlink and
 * HOME semantics are unreliable.
 */
export async function promptVendors(
  installRoot: string,
  nonInteractive: boolean,
): Promise<CliVendor[]> {
  const allowHomeWriteVendors = process.platform !== "win32" && !process.env.CI;

  const vendorOptions: {
    value: CliVendor | ExtensionVendor;
    label: string;
    hint: string;
  }[] = [
    {
      value: "claude",
      label: "Claude Code",
      hint: "hooks + settings",
    },
    { value: "codex", label: "Codex", hint: "hooks + plugin" },
    {
      value: "commandcode",
      label: "Command Code",
      hint: "hooks + skills + .commandcode/agents/",
    },
    {
      value: "copilot",
      label: "GitHub Copilot",
      hint: "skill symlinks + .github/prompts/ wrappers",
    },
    {
      value: "cursor",
      label: "Cursor",
      hint: ".cursor/rules/ export + prompt hooks",
    },
    {
      value: "grok",
      label: "Grok",
      hint: "hooks + project MCP + .grok/agents/",
    },
    {
      value: "kiro",
      label: "Kiro CLI",
      hint: "hooks + Serena MCP + .kiro/agents/",
    },
    {
      value: "opencode",
      label: "OpenCode",
      hint: "in-process plugin bridge — .opencode/plugins/oma/, .opencode/agents/",
    },
    {
      value: "kilo",
      label: "Kilo Code",
      hint: "in-process plugin bridge — .kilo/plugins/oma/, .kilo/agents/ (native .agents/skills)",
    },
    {
      value: "pi",
      label: "pi (Earendil)",
      hint: "extension bridge + browser MCP via pi-mcp-adapter",
    },
    ...(allowHomeWriteVendors
      ? [
          {
            value: "antigravity" as const,
            label: "Antigravity CLI (agy)",
            hint: "hooks + HUD + Serena MCP — HOME-shared (~/.gemini/antigravity-cli/)",
          },
          {
            value: "hermes" as const,
            label: "Hermes Agent",
            hint: "skills + browser MCP — HOME-shared (no per-project isolation)",
          },
          {
            value: "kimi" as const,
            label: "Kimi Code CLI",
            hint: "hooks — HOME (~/.kimi-code/) + native .agents/skills + project Serena MCP",
          },
        ]
      : []),
    {
      value: "minimax",
      label: "MiniMax Code (mcode)",
      hint: "hooks in .minimax/hooks.json (activate them in mcode) + native .agents/skills + AGENTS.md + HUD via ~/.minimax/config.yaml",
    },
    {
      value: "qoder",
      label: "Qoder CLI",
      hint: "hooks + HUD + native .agents/skills; fills missing global approval/trust defaults",
    },
    { value: "qwen", label: "Qwen Code", hint: "hooks + settings" },
    {
      value: "zcode",
      label: "ZCode",
      hint: "workflow slash-commands + native .agents/skills + browser MCP",
    },
  ];

  // Seed the default vendor selection from any preset already in config
  // (re-install UX): a single-vendor preset pre-selects only that vendor. A
  // fresh install (no preset yet) or a cross-vendor preset falls back to the
  // full default list (all non-opt-in, non-home-consent, non-extension vendors).
  const PRESET_TO_VENDOR: Partial<Record<string, CliVendor>> = {
    claude: "claude",
    codex: "codex",
    cursor: "cursor",
    qwen: "qwen",
    antigravity: "antigravity",
  };
  const fullDefaultVendors = vendorOptions
    .filter((opt) => {
      if (isExtensionVendor(opt.value)) return false;
      const spec = (CLI_SKILLS_DIR as Record<string, SkillTargetSpec>)[
        opt.value
      ];
      if (spec?.optIn) return false;
      if (spec?.requiresHomeConsent && !allowHomeWriteVendors) return false;
      return true;
    })
    .map((v) => v.value);
  const existingPreset = getExistingPreset(installRoot);
  const presetVendor = existingPreset
    ? PRESET_TO_VENDOR[existingPreset]
    : undefined;
  const defaultVendorValues =
    presetVendor && vendorOptions.some((o) => o.value === presetVendor)
      ? [presetVendor]
      : fullDefaultVendors;

  const selectedVendors = nonInteractive
    ? defaultVendorValues
    : await p.multiselect({
        message: "CLI tools to configure (deselect all to skip):",
        options: vendorOptions,
        initialValues: defaultVendorValues,
        required: false,
      });

  if (p.isCancel(selectedVendors)) {
    p.cancel("Cancelled.");
    process.exit(0);
  }

  return selectedVendors as CliVendor[];
}

/**
 * Ask which named bundle to install. This runs before the individual axis
 * prompts so the preset answers them first and the user only fine-tunes what
 * they want to change. A saved `preset:` key seeds a re-install; a fresh
 * install pre-selects `all`, matching the unattended default.
 */
export async function promptInstallPreset(
  installRoot: string,
  cleanup: () => void,
): Promise<InstallPresetName> {
  const saved = getExistingInstallPreset(installRoot);
  const selected = await p.select({
    message: "Install preset?",
    options: INSTALL_PRESET_NAMES.map((name) => ({
      value: name,
      label:
        name === "all"
          ? "All (recommended)"
          : name.charAt(0).toUpperCase() + name.slice(1),
      hint: INSTALL_PRESETS[name].description,
    })),
    initialValue: saved ?? "all",
  });

  if (p.isCancel(selected)) {
    cleanup();
    p.cancel("Cancelled.");
    process.exit(0);
  }

  return selected as InstallPresetName;
}

/**
 * Keep the preset's skill bundle as the default and let the user opt into a
 * fine-tuned multiselect. Skipping the prompt is the common path; the
 * override stays available.
 */
export async function promptPresetSkills(
  preset: InstallPreset,
  nonInteractive: boolean,
): Promise<string[]> {
  if (nonInteractive) return [...preset.skills];

  const customize = await p.confirm({
    message: `Customize these ${preset.skills.length} skills?`,
    initialValue: false,
  });
  if (p.isCancel(customize)) {
    p.cancel("Cancelled.");
    process.exit(0);
  }
  if (!customize) return [...preset.skills];

  const allSkills = getAllSkills();
  const selected = await p.multiselect({
    message: "Select skills:",
    options: allSkills.map((s) => ({
      value: s.name,
      label: s.name,
      hint: s.desc,
    })),
    initialValues: [...preset.skills],
    required: false,
  });

  if (p.isCancel(selected)) {
    p.cancel("Cancelled.");
    process.exit(0);
  }
  return (selected as string[]) ?? [...preset.skills];
}

export async function promptProjectSkills(
  nonInteractive: boolean,
): Promise<string[]> {
  const projectType = nonInteractive
    ? "all"
    : await p.select({
        message: "What type of project?",
        options: [
          { value: "all", label: "All", hint: "Install everything" },
          {
            value: "fullstack",
            label: "Fullstack",
            hint: "Web + Mobile + Infra (kitchen sink)",
          },
          {
            value: "fullstack-web",
            label: "Fullstack Web",
            hint: "Frontend + Backend + DB (no mobile/infra)",
          },
          {
            value: "fullstack-mobile",
            label: "Fullstack Mobile",
            hint: "Mobile + Backend + DB",
          },
          { value: "frontend", label: "Frontend", hint: "React/Next.js" },
          {
            value: "backend",
            label: "Backend",
            hint: "Python, Node.js, Rust, ...",
          },
          { value: "mobile", label: "Mobile", hint: "Flutter/Dart" },
          {
            value: "devops",
            label: "DevOps",
            hint: "Terraform + CI/CD + Observability",
          },
          {
            value: "research",
            label: "Research",
            hint: "Scholar + Market + PDF/HWP + Writer",
          },
          {
            value: "content",
            label: "Content",
            hint: "Image + Voice + Design + Writer",
          },
          { value: "custom", label: "Custom", hint: "Choose skills" },
        ],
      });

  if (p.isCancel(projectType)) {
    p.cancel("Cancelled.");
    process.exit(0);
  }

  let selectedSkills: string[];

  if (projectType === "custom") {
    const allSkills = getAllSkills();
    const selected = await p.multiselect({
      message: "Select skills:",
      options: allSkills.map((s) => ({
        value: s.name,
        label: s.name,
        hint: s.desc,
      })),
      required: true,
    });

    if (p.isCancel(selected)) {
      p.cancel("Cancelled.");
      process.exit(0);
    }
    selectedSkills = selected as string[];
  } else {
    selectedSkills = PRESETS[projectType as string] ?? [];
  }

  return selectedSkills;
}

/**
 * Ask for language variant when backend skill is selected.
 */
export async function promptBackendVariant(
  selectedSkills: string[],
  nonInteractive: boolean,
): Promise<Record<string, string>> {
  const variantSelections: Record<string, string> = {};
  if (selectedSkills?.includes("oma-backend")) {
    const backendLang = nonInteractive
      ? "python"
      : await p.select({
          message: "Backend language?",
          options: [
            {
              value: "python",
              label: "🐍 Python",
              hint: "Litestar/SQLAlchemy (default)",
            },
            {
              value: "node",
              label: "🟢 Node.js",
              hint: "NestJS + Prisma",
            },
            { value: "rust", label: "🦀 Rust", hint: "Axum/Actix-web" },
            {
              value: "other",
              label: "🔧 Other / Auto-detect",
              hint: "Configure later with /stack-set",
            },
          ],
          initialValue: "python",
        });

    if (p.isCancel(backendLang)) {
      p.cancel("Cancelled.");
      process.exit(0);
    }
    const chosenLang = (backendLang as string) || "python";
    if (chosenLang !== "other") {
      variantSelections["oma-backend"] = chosenLang;
    }
  }
  return variantSelections;
}

/**
 * Build selectedClis from CLI_SKILLS_DIR (data-driven). Vendors with
 * requiresHomeConsent require explicit consent; other vendors are added directly.
 */
export async function selectClisWithConsent(
  vendors: CliVendor[],
  nonInteractive: boolean,
  cleanup: () => void,
): Promise<CliTool[]> {
  const cliToolKeys = Object.keys(CLI_SKILLS_DIR) as CliTool[];
  const requestedClis = vendors.filter((v): v is CliTool =>
    (cliToolKeys as string[]).includes(v),
  );

  const selectedClis: CliTool[] = [];
  for (const cli of requestedClis) {
    if (vendorRequiresHomeConsent(cli)) {
      // HOME-base vendors require explicit consent. In non-interactive mode
      // we never auto-approve writes to the user's HOME directory.
      if (nonInteractive) {
        p.log.info(
          pc.dim(`Skipped ${cli} export (HOME write requires -y opt-in).`),
        );
        continue;
      }
      const nativeSkills = getVendorCapabilities(cli)?.skills.native === true;
      const homeTarget = nativeSkills
        ? `~/${dirname(CLI_SKILLS_DIR[cli].homePath)}`
        : getVendorDisplayPath(cli);
      const consent = await p.confirm({
        message: `${cli} ${nativeSkills ? "hooks write" : "export writes"} to HOME (${pc.cyan(homeTarget)}). Proceed?`,
        initialValue: false,
      });
      if (p.isCancel(consent)) {
        cleanup();
        p.cancel("Cancelled.");
        process.exit(0);
      }
      if (!consent) {
        p.log.info(pc.dim(`Skipped ${cli} export.`));
        continue;
      }
    }
    selectedClis.push(cli);
  }

  return selectedClis;
}

export { promptDevToolsBrowsers } from "../../platform/browser-prompts.js";
