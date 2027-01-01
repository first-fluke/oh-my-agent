// apps/cli/platform/model-registry/raw-registry.ts
// Built-in CLI-compatible models: what an owner's models share, then only what
// differs per model.

import type {
  EffortLevel,
  EffortSpec,
  ModelSpec,
  RuntimeId,
} from "./schema.js";

interface OwnerModels {
  cli: RuntimeId;
  effort: EffortSpec;
  auth_hint: string;
  /** Runtimes that can start the model themselves. Default: the owning CLI. */
  native_dispatch_from?: RuntimeId[];
  /**
   * The CLI takes a model id as the vendor writes it and refuses a wrong one
   * itself, so an id that is not listed here can go to it unchanged.
   */
  passes_unlisted?: true;
  /** `cli_model` defaults to the model part of the slug. */
  models: Record<string, ModelEntry>;
}

interface ModelEntry {
  cli_model?: string;
  effort?: EffortSpec;
  auth_hint?: string;
}

const levels = (...efforts: EffortLevel[]): EffortSpec => ({
  type: "granular",
  levels: efforts,
});

const CLAUDE_MAX = "Requires Claude Max subscription ($200/mo)";
const CHATGPT_PLUS = "Requires ChatGPT Plus subscription";
const GPT_6 = levels("low", "medium", "high", "xhigh");
const QWEN_KEY =
  "Requires Qwen Code subscription (API key re-authentication required; OAuth deprecated 2026-04-15)";

const OWNERS: Record<string, OwnerModels> = {
  anthropic: {
    cli: "claude",
    // `--effort`; a level the model lacks runs as the next lower one.
    effort: levels("low", "medium", "high", "xhigh"),
    auth_hint: "Requires Claude Pro or Max subscription",
    passes_unlisted: true,
    models: {
      "claude-opus-5-6": { auth_hint: CLAUDE_MAX },
      "claude-sonnet-5-6": {},
      "claude-opus-5-5": { auth_hint: CLAUDE_MAX },
      "claude-sonnet-5-5": {},
      "claude-haiku-5-5": {},
      "claude-opus-4-7": { auth_hint: CLAUDE_MAX },
      "claude-sonnet-4-6": {},
      "claude-haiku-4-5": {},
    },
  },
  openai: {
    cli: "codex",
    effort: levels("none", "low", "medium", "high", "xhigh"),
    auth_hint: "Requires ChatGPT Plus or Pro subscription",
    passes_unlisted: true,
    models: {
      "gpt-6.3-astra": { effort: GPT_6 },
      "gpt-6.2-sol": { effort: GPT_6 },
      "gpt-6.2-astra": { effort: GPT_6 },
      "gpt-6.1-terra": { effort: GPT_6 },
      "gpt-6.1-sol": { effort: GPT_6 },
      "gpt-6-astra": { effort: GPT_6 },
      "gpt-6-luna": { effort: GPT_6, auth_hint: CHATGPT_PLUS },
      "gpt-5.5": {},
      "gpt-5.4": {},
      "gpt-5.4-pro": {
        auth_hint: "Requires ChatGPT Pro subscription ($200/mo)",
      },
      "gpt-5.4-mini": { auth_hint: CHATGPT_PLUS },
      "gpt-5.3-codex": {},
    },
  },
  // agy subagents run over ACP (`agy acp`); the driver resolves `--model`
  // against the session's model list by display name ("Gemini 4 Argon (High)")
  // or ACP id ("gemini-4-argon-high") and exits on anything else. `cli_model`
  // stores the display name printed by `agy models`, tier included; the
  // registry key stays slug-shaped because that is the user-facing form in
  // oma-config.yaml. The parenthesised tier is agy's effort dial, so `effort`
  // lists the tiers agy publishes for that model (agy 1.5.10) and
  // `agyModelForEffort` swaps the suffix.
  antigravity: {
    cli: "antigravity",
    effort: levels("low", "medium", "high"),
    auth_hint: "Requires Antigravity CLI sign-in (Google AI Pro tier)",
    models: {
      "gemini-4-argon": { cli_model: "Gemini 4 Argon (High)" },
      "gemini-4-hydrogen": {
        cli_model: "Gemini 4 Hydrogen (High)",
        effort: levels("low", "medium", "high", "xhigh"),
      },
      "gemini-3.8-flash": { cli_model: "Gemini 3.8 Flash (Medium)" },
    },
  },
  cursor: {
    cli: "cursor",
    effort: null,
    auth_hint: "Requires Cursor Pro or Pro Student subscription",
    models: {
      "composer-2.5": {},
      "composer-2.5-fast": {},
      "composer-2": {},
      "composer-2-fast": {},
      auto: {
        auth_hint:
          "Requires Cursor Pro or Pro Student subscription (auto routing; quota-friendly)",
      },
    },
  },
  // Kiro CLI: AWS Bedrock models via CodeWhisperer/Q.
  kiro: {
    cli: "kiro",
    effort: null,
    auth_hint: "Requires AWS Builder ID or IAM Identity Center (Kiro CLI)",
    models: {
      "claude-sonnet-4-5": {
        cli_model: "anthropic.claude-sonnet-4-5-20251001-v1:0",
      },
      "claude-haiku-3-5": {
        cli_model: "anthropic.claude-haiku-3-5-20241022-v1:0",
      },
      auto: {
        auth_hint:
          "Requires AWS Builder ID or IAM Identity Center (Kiro CLI — auto model selection)",
      },
    },
  },
  qwen: {
    cli: "qwen",
    effort: { type: "binary-thinking" },
    auth_hint: "Requires Qwen Code subscription or Bailian Coding Plan API key",
    native_dispatch_from: [],
    models: {
      "qwen3.7-plus": {},
      "qwen3.6-plus": {},
      "qwen3-coder-plus": { auth_hint: QWEN_KEY },
      "qwen3-coder-next": { auth_hint: QWEN_KEY },
    },
  },
};

const toSpec = (shared: OwnerModels, name: string, own: ModelEntry = {}) =>
  ({
    cli: shared.cli,
    cli_model: own.cli_model ?? name,
    supports: {
      effort: own.effort ?? shared.effort,
      native_dispatch_from: shared.native_dispatch_from ?? [shared.cli],
    },
    auth_hint: own.auth_hint ?? shared.auth_hint,
  }) satisfies ModelSpec;

export const BUILT_IN_MODELS: ReadonlyMap<string, ModelSpec> = new Map(
  Object.entries(OWNERS).flatMap(([owner, shared]) =>
    Object.entries(shared.models).map(([name, own]): [string, ModelSpec] => [
      `${owner}/${name}`,
      toSpec(shared, name, own),
    ]),
  ),
);

/**
 * The spec of a slug that neither this list nor the config has, for owners
 * whose CLI checks the model id itself: a model released today works at once,
 * and a wrong name is that CLI's error. Undefined for every other owner.
 */
export function unlistedModelSpec(slug: string): ModelSpec | undefined {
  const [, owner = "", name = ""] = /^([^/]+)\/(.+)$/.exec(slug) ?? [];
  const shared = Object.hasOwn(OWNERS, owner) ? OWNERS[owner] : undefined;
  return shared?.passes_unlisted ? toSpec(shared, name) : undefined;
}
