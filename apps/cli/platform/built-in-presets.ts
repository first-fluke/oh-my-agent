/**
 * apps/cli/platform/built-in-presets.ts
 *
 * Single source of truth for built-in model presets.
 *
 * SSOT upgrade path: bump npm version → built-in presets update automatically.
 * No user-side file update needed.
 */
import { AGENT_ROLES, type AgentRole } from "./agent-config/agent-ids.js";
import type {
  AgentSpec,
  BuiltInPresetKey,
  ModelPreset,
} from "./agent-config.js";

type RoleSpecs = Record<AgentRole, AgentSpec>;

/** One spec for every role, then the roles that differ. */
function everyRole(
  base: AgentSpec,
  exceptions: Partial<RoleSpecs> = {},
): RoleSpecs {
  const specs = Object.fromEntries(
    AGENT_ROLES.map((role) => [role, { ...base }]),
  ) as RoleSpecs;
  return { ...specs, ...exceptions };
}

const argon = { model: "antigravity/gemini-4-argon" };
const flash = { model: "antigravity/gemini-3.8-flash" };
const opus = { model: "anthropic/claude-opus-5-6" };
const sonnet = { model: "anthropic/claude-sonnet-5-6" };
const terra: AgentSpec = { model: "openai/gpt-6.1-terra", effort: "high" };
const terraMedium: AgentSpec = { ...terra, effort: "medium" };
const luna: AgentSpec = { model: "openai/gpt-6-luna", effort: "low" };
const qwenPlus = { model: "qwen/qwen3.7-plus", thinking: true };
const qwenNext = { model: "qwen/qwen3-coder-next", thinking: false };
const kiroSonnet = { model: "kiro/claude-sonnet-4-5" };
const kiroHaiku = { model: "kiro/claude-haiku-3-5" };
const composer = { model: "cursor/composer-2.5" };
const composerFast = { model: "cursor/composer-2.5-fast" };

export const BUILT_IN_PRESETS: Record<BuiltInPresetKey, ModelPreset> = {
  antigravity: {
    description:
      "Antigravity CLI (agy) — Gemini 4 Argon for impl/architecture, Gemini 3.8 Flash for PM, docs & explore (run over `agy acp`)",
    agent_defaults: everyRole(argon, {
      pm: flash,
      docs: flash,
      explore: flash,
    }),
  },
  claude: {
    description: "Claude — Max subscription holders",
    agent_defaults: everyRole(sonnet, {
      architecture: opus,
      explore: { model: "anthropic/claude-haiku-5-5" },
    }),
  },
  codex: {
    description: "Codex — ChatGPT Plus/Pro",
    agent_defaults: everyRole(terra, {
      pm: terraMedium,
      docs: terraMedium,
      explore: luna,
    }),
  },
  qwen: {
    description:
      "Qwen Code — native subagents support per-agent model selection; Qwen has no --effort, only binary --thinking",
    agent_defaults: everyRole(qwenPlus, {
      pm: qwenNext,
      docs: qwenNext,
      explore: qwenNext,
    }),
  },
  kiro: {
    description:
      "Kiro CLI — AWS Bedrock via CodeWhisperer/Q; sonnet for impl/architecture, haiku for explore",
    agent_defaults: everyRole(kiroSonnet, {
      pm: kiroHaiku,
      docs: kiroHaiku,
      explore: kiroHaiku,
    }),
  },
  cursor: {
    description: "Cursor — Cursor Pro / Pro Student",
    agent_defaults: everyRole(composer, {
      design: composerFast,
      qa: composerFast,
      judge: composerFast,
      pm: composerFast,
      docs: composerFast,
      explore: composerFast,
    }),
  },
  mixed: {
    description:
      "Mixed — role-optimal vendors per agent (Claude for architecture/QA/PM, Codex for impl/explore)",
    agent_defaults: everyRole(terra, {
      architecture: opus,
      design: sonnet,
      qa: sonnet,
      judge: sonnet,
      pm: sonnet,
      docs: sonnet,
      explore: luna,
    }),
  },
};

// ---------------------------------------------------------------------------
// Aliases — redirect legacy "-only" preset keys to canonical names.
//
// The standalone `gemini` preset was removed with the Gemini CLI vendor.
// Existing `model_preset: gemini` configs soft-redirect
// to `antigravity` — Google's designated successor CLI — so they keep resolving.
// ---------------------------------------------------------------------------

export const BUILT_IN_PRESET_ALIASES: Record<string, BuiltInPresetKey> = {
  "claude-only": "claude",
  "codex-only": "codex",
  gemini: "antigravity",
  "qwen-only": "qwen",
  "cursor-only": "cursor",
};
