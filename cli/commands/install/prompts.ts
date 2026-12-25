import { dirname } from "node:path";
import * as p from "@clack/prompts";
import pc from "picocolors";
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
  type SkillTargetSpec,
  vendorRequiresHomeConsent,
} from "../../platform/skills-installer.js";
import type { CliTool, CliVendor } from "../../types/index.js";
import { tildePath } from "../../utils/display-path.js";
import { hostFolder } from "../../utils/host-folder.js";
import { answered } from "../../utils/prompt-answer.js";
import { getExistingPreset, getExistingVendors } from "./preferences.js";

/**
 * Hosts with a model preset of their own. The others (OpenCode, grok, kiro,
 * copilot, pi, …) dispatch subagents natively and need `model_preset` only for
 * the cross-vendor `oma agent spawn` fallback.
 */
const PRESET_VENDORS: readonly string[] = [
  "claude",
  "codex",
  "cursor",
  "qwen",
  "antigravity",
];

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

  // A saved preset is kept as it is, also a custom one. Otherwise auto follows
  // the invoking host's own agent configuration.
  const defaultPreset = getExistingPreset(installRoot) ?? "auto";
  if (nonInteractive) return defaultPreset;

  // With only hosts that have no preset of their own, the step is optional, so
  // nobody is forced into a misleading single-vendor preset (#580).
  if (!vendors.some((vendor) => PRESET_VENDORS.includes(vendor))) {
    p.log.info(
      pc.dim(
        "Auto follows the current CLI's agent configuration. Choose a fixed " +
          "preset only to pin models or route agents across vendors.",
      ),
    );
    const configure = answered(
      await p.confirm({
        message: `Pick a cross-vendor model preset? (otherwise defaults to '${defaultPreset}')`,
        initialValue: false,
      }),
      cleanup,
    );
    if (!configure) return defaultPreset;
  }

  // Keep custom presets selectable so a re-install preserves the user's choice.
  if (!BUILT_IN_PRESET_OPTIONS.some((o) => o.value === defaultPreset)) {
    BUILT_IN_PRESET_OPTIONS.unshift({
      value: defaultPreset,
      label: defaultPreset,
      hint: "Current custom preset",
    });
  }

  return answered(
    await p.select({
      message: "Model preset?",
      options: BUILT_IN_PRESET_OPTIONS,
      initialValue: defaultPreset,
    }),
    cleanup,
  );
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
      hint: "hooks + .cursor/agents/ + .cursor/rules/ + .grok/ for Grok Build 2",
    },
    {
      value: "grok",
      label: "Grok",
      hint: "hooks + project MCP + .grok/agents/",
    },
    {
      value: "kiro",
      label: "Kiro CLI",
      hint: "hooks + MCP servers + .kiro/agents/",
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
      hint: "extension bridge + MCP servers via pi-mcp-adapter",
    },
    ...(allowHomeWriteVendors
      ? [
          {
            value: "antigravity" as const,
            label: "Antigravity CLI (agy)",
            hint: "hooks + HUD + MCP servers — HOME-shared (~/.gemini/antigravity-cli/)",
          },
          {
            value: "hermes" as const,
            label: "Hermes Agent",
            hint: "skills + MCP servers — HOME-shared (no per-project isolation)",
          },
          {
            value: "kimi" as const,
            label: "Kimi Code CLI",
            hint: `hooks — HOME (${tildePath(hostFolder("kimi").install)}/) + native .agents/skills + project MCP servers`,
          },
        ]
      : []),
    {
      value: "minimax",
      label: "MiniMax Code (mcode)",
      hint: `hooks in .minimax/hooks.json (activate them in mcode) + native .agents/skills + AGENTS.md + HUD via ${tildePath(hostFolder("minimax").install)}/config.yaml`,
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

  // The saved list is the selection (re-install). Without one, seed it from
  // any preset in config: a single-vendor preset selects only that vendor. A
  // fresh install (no preset yet) or a cross-vendor preset falls back to the
  // full default list (all non-opt-in, non-home-consent, non-extension vendors).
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
  const presetVendor = vendorOptions.find(
    ({ value }) => value === existingPreset && PRESET_VENDORS.includes(value),
  );
  const defaultVendors =
    getExistingVendors(installRoot) ??
    (presetVendor ? [presetVendor.value] : fullDefaultVendors);
  if (nonInteractive) return defaultVendors as CliVendor[];

  return answered(
    await p.multiselect({
      message: "CLI tools to configure (deselect all to skip):",
      options: vendorOptions,
      initialValues: vendorOptions
        .map(({ value }) => value)
        .filter((value) => defaultVendors.includes(value)),
      required: false,
    }),
  ) as CliVendor[];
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
  return answered(
    await p.select({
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
    }),
    cleanup,
  );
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

  const customize = answered(
    await p.confirm({
      message: `Customize these ${preset.skills.length} skills?`,
      initialValue: false,
    }),
  );
  if (!customize) return [...preset.skills];

  return answered(
    await p.multiselect({
      message: "Select skills:",
      options: getAllSkills().map((s) => ({
        value: s.name,
        label: s.name,
        hint: s.desc,
      })),
      initialValues: [...preset.skills],
      required: false,
    }),
  );
}

/**
 * Ask for language variant when backend skill is selected.
 */
export async function promptBackendVariant(
  selectedSkills: string[],
  nonInteractive: boolean,
): Promise<Record<string, string>> {
  if (!selectedSkills.includes("oma-backend")) return {};
  const language = nonInteractive
    ? "python"
    : answered(
        await p.select({
          message: "Backend language?",
          options: [
            {
              value: "python",
              label: "🐍 Python",
              hint: "Litestar/SQLAlchemy (default)",
            },
            { value: "node", label: "🟢 Node.js", hint: "NestJS + Prisma" },
            { value: "rust", label: "🦀 Rust", hint: "Axum/Actix-web" },
            {
              value: "other",
              label: "🔧 Other / Auto-detect",
              hint: "Configure later with /stack-set",
            },
          ],
          initialValue: "python",
        }),
      );
  return language === "other" ? {} : { "oma-backend": language };
}

/**
 * Build selectedClis from CLI_SKILLS_DIR (data-driven). Vendors with
 * requiresHomeConsent require explicit consent; other vendors are added directly.
 */
export async function selectClisWithConsent(
  installRoot: string,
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
      // Hermes is only ever saved after the user agreed, so keep that answer.
      if (nonInteractive) {
        if (
          cli === "hermes" &&
          getExistingVendors(installRoot)?.includes(cli)
        ) {
          selectedClis.push(cli);
          continue;
        }
        p.log.info(
          pc.dim(`Skipped ${cli} export (HOME write requires -y opt-in).`),
        );
        continue;
      }
      const nativeSkills = CLI_SKILLS_DIR[cli].native === true;
      const skillsDir = getVendorDisplayPath(cli);
      const homeTarget = nativeSkills ? dirname(skillsDir) : skillsDir;
      const consent = answered(
        await p.confirm({
          message: `${cli} ${nativeSkills ? "hooks write" : "export writes"} to HOME (${pc.cyan(homeTarget)}). Proceed?`,
          initialValue: false,
        }),
        cleanup,
      );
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
