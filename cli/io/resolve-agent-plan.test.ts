/**
 * resolveAgentPlanFromConfig integration tests
 *
 * New API: resolveAgentPlanFromConfig(agentId, config: Partial<OmaConfig>, vendorOverride?)
 * config.model_preset selects a built-in preset; config.agents provides per-agent overrides.
 *
 * Test cases:
 *  1.  agents override takes precedence over preset default
 *  2.  thinking flag from agents override preserved
 *  3.  an agentId the preset does not list follows the runtime
 *  4.  Claude effort → --effort
 *  5.  api_only slug → throws ConfigError
 *  6.  Unknown slug → a Claude or Codex one is passed on, others throw UnknownModelError
 *  7.  vendorOverride matches native_dispatch_from → cli overridden
 *  8.  vendorOverride not in native_dispatch_from → WARN, cli NOT overridden
 * 10.  Qwen effort="high" → --thinking flag
 * 11.  Qwen effort="none" → --no-thinking flag
 * 12.  Gemini effort translation to thinking-budget
 * 13.  No agents override → uses preset defaults directly
 * 14.  AgentSpec with model only (no effort) → no effort in plan
 * 15.  Unknown model_preset → throws ConfigError
 * 16.  custom_presets is no longer read
 * 17.  Codex effort → a launch-only -c model_reasoning_effort
 */

import { describe, expect, it, vi } from "vitest";
import {
  ConfigError,
  UnknownModelError,
} from "./runtime-dispatch/config-error.js";
import { planModel, planThinkingArgs } from "./runtime-dispatch/plan-args.js";
import { resolveAgentPlanFromConfig } from "./runtime-dispatch/resolve-plan.js";

// ---------------------------------------------------------------------------
// Fixtures — OmaConfig objects
// ---------------------------------------------------------------------------

/** Minimal config using codex preset — backend gets gpt-5.5 + effort:high */
const CODEX_ONLY_CONFIG = {
  language: "en",
  model_preset: "codex",
} as const;

/** Minimal config using claude preset — all agents get claude-sonnet-4-6 */
const CLAUDE_ONLY_CONFIG = {
  language: "en",
  model_preset: "claude",
} as const;

/** Minimal config using qwen preset */
const QWEN_ONLY_CONFIG = {
  language: "en",
  model_preset: "qwen",
} as const;

/** Minimal config using cursor preset */
const CURSOR_ONLY_CONFIG = {
  language: "en",
  model_preset: "cursor",
} as const;

// ---------------------------------------------------------------------------
// Case 1: agents override takes precedence over preset default
// ---------------------------------------------------------------------------

describe("resolveAgentPlanFromConfig — Case 1: agents override precedence", () => {
  it("uses model from agents override, not preset default", () => {
    const config = {
      ...CODEX_ONLY_CONFIG,
      agents: {
        backend: { model: "openai/gpt-5.4", effort: "medium" as const },
      },
    };
    const plan = resolveAgentPlanFromConfig("backend", config);
    expect(plan.cliModel).toBe("gpt-5.4");
    expect(plan.cli).toBe("codex");
    expect(plan.effort).toBe("medium");
  });

  it("preserves preset defaults for agents not in override map", () => {
    const config = {
      ...CODEX_ONLY_CONFIG,
      agents: {
        backend: { model: "openai/gpt-5.4", effort: "medium" as const },
      },
    };
    // qa is not overridden — falls back to codex preset qa entry
    const plan = resolveAgentPlanFromConfig("qa", config);
    expect(plan.cli).toBe("codex");
  });
});

// ---------------------------------------------------------------------------
// Case 3: an agentId the preset does not list follows the runtime
// ---------------------------------------------------------------------------

describe("resolveAgentPlanFromConfig — Case 3: unlisted agentId follows the runtime", () => {
  // The preset.orchestrator fallback is gone: a role with no override and no
  // preset entry resolves like `auto`, with no model pinned.
  it("uses the detected runtime vendor and pins no model", () => {
    const plan = resolveAgentPlanFromConfig(
      "nonexistent-role",
      CLAUDE_ONLY_CONFIG,
      undefined,
      { CODEX_THREAD_ID: "thread-1" },
    );
    expect(plan.cli).toBe("codex");
    expect(plan.cliModel).toBeUndefined();
  });

  it("uses agents.default.cli when the runtime is unknown", () => {
    const plan = resolveAgentPlanFromConfig(
      "nonexistent-role",
      { ...CLAUDE_ONLY_CONFIG, agents: { default: { cli: "qwen" } } },
      undefined,
      {},
    );
    expect(plan.cli).toBe("qwen");
    expect(plan.cliModel).toBeUndefined();
  });

  it("takes only the override for a role the preset does not list", () => {
    const plan = resolveAgentPlanFromConfig(
      "eval-agent",
      {
        language: "en",
        model_preset: "codex",
        agents: { eval: { model: "openai/gpt-6.1-terra" } },
      },
      undefined,
      {},
    );
    expect(plan.cli).toBe("codex");
    expect(plan.cliModel).toBe("gpt-6.1-terra");
    // No effort leaks in from another role's preset entry.
    expect(plan.effort).toBeUndefined();
  });
});

// ---------------------------------------------------------------------------
// Case 4: Claude effort → --effort
// ---------------------------------------------------------------------------

describe("resolveAgentPlanFromConfig — Case 4: Claude effort", () => {
  it.each([
    ["xhigh", "xhigh"],
    ["medium", "medium"],
    // Claude Code has no `none`.
    ["none", "low"],
  ] as const)("passes effort %s as --effort %s", (effort, level) => {
    const warnSpy = vi.spyOn(console, "warn").mockImplementation(() => {});
    const plan = resolveAgentPlanFromConfig("qa", {
      ...CLAUDE_ONLY_CONFIG,
      agents: { qa: { model: "anthropic/claude-opus-5-6", effort } },
    });
    expect(planModel(plan)).toBe("claude-opus-5-6");
    expect(planThinkingArgs(plan)).toEqual(["--effort", level]);
    expect(warnSpy).not.toHaveBeenCalled();
    warnSpy.mockRestore();
  });

  it("keeps the effort of a models: entry that calls the model cli-session", () => {
    const slug = "anthropic/claude-custom";
    const plan = resolveAgentPlanFromConfig("qa", {
      ...CLAUDE_ONLY_CONFIG,
      agents: { qa: { model: slug, effort: "high" } },
      models: {
        [slug]: {
          cli: "claude",
          cli_model: "claude-custom",
          supports: {
            effort: { type: "cli-session", auto_default: "high" },
            native_dispatch_from: ["claude"],
          },
        },
      },
    });
    expect(planThinkingArgs(plan)).toEqual(["--effort", "high"]);
  });
});

// ---------------------------------------------------------------------------
// Case 6: Unknown slug → passed on for Claude and Codex, an error for the rest
// ---------------------------------------------------------------------------

describe("resolveAgentPlanFromConfig — Case 6: unknown slug", () => {
  it.each([
    ["anthropic/claude-opus-9-9", "claude", "claude-opus-9-9"],
    ["openai/gpt-99-future", "codex", "gpt-99-future"],
  ])("passes %s to its own CLI as written", (model, cli, cliModel) => {
    const warnSpy = vi.spyOn(console, "warn").mockImplementation(() => {});
    const plan = resolveAgentPlanFromConfig("frontend", {
      language: "en",
      model_preset: "auto",
      agents: { frontend: { model, effort: "high" } },
    });
    expect(plan).toMatchObject({ cli, cliModel, effort: "high" });
    expect(warnSpy).toHaveBeenCalledWith(
      expect.stringContaining(`"${model}" is not in OMA's model list`),
    );
    warnSpy.mockRestore();
  });

  it.each([
    ["cursor/composer-99", "cursor"],
    ["antigravity/gemini-99", "antigravity"],
    ["bogus/model", undefined],
  ])("rejects %s and names its CLI", (model, vendor) => {
    const resolve = () =>
      resolveAgentPlanFromConfig("frontend", {
        ...CODEX_ONLY_CONFIG,
        agents: { frontend: { model } },
      });
    expect(resolve).toThrow(UnknownModelError);
    expect(resolve).toThrow(
      expect.objectContaining({
        name: "ConfigError",
        vendor,
        message: expect.stringContaining(`Unknown model slug "${model}"`),
      }),
    );
  });
});

// ---------------------------------------------------------------------------
// Case 8c: pi vendorOverride — universal proxy transport
// pi can run any real-provider model regardless of which native CLI owns it.
// plan.cli becomes "pi"; cliModel becomes the provider/id slug; effort is
// preserved (translated to --thinking by plan-args). CLI-proprietary owners
// (cursor/kiro/qwen/antigravity) are rejected.
// ---------------------------------------------------------------------------

describe("resolveAgentPlanFromConfig — Case 8c: pi vendorOverride", () => {
  it("codex backend → cli=pi, cliModel=openai/gpt-6.1-terra, effort preserved", () => {
    const plan = resolveAgentPlanFromConfig("backend", CODEX_ONLY_CONFIG, "pi");
    expect(plan.cli).toBe("pi");
    expect(plan.cliModel).toBe("openai/gpt-6.1-terra");
    expect(plan.effort).toBe("high");
    // plan-args translates effort → pi --thinking and keeps the provider slug.
    expect(planThinkingArgs(plan)).toEqual(["--thinking", "high"]);
  });

  it("claude model via pi turns the thinking override into a level", () => {
    const plan = resolveAgentPlanFromConfig(
      "qa",
      {
        ...CLAUDE_ONLY_CONFIG,
        agents: {
          qa: { model: "anthropic/claude-sonnet-4-6", thinking: true },
        },
      },
      "pi",
    );
    expect(plan.cli).toBe("pi");
    expect(plan.cliModel).toBe("anthropic/claude-sonnet-4-6");
    expect(planThinkingArgs(plan)).toEqual(["--thinking", "high"]);
  });

  it("rejects CLI-proprietary owners (cursor) with ConfigError", () => {
    expect(() =>
      resolveAgentPlanFromConfig("pm", CURSOR_ONLY_CONFIG, "pi"),
    ).toThrow(ConfigError);
  });
});

// ---------------------------------------------------------------------------
// Case 8b: cursor preset routes to cursor cli + cursor cliModel
// Regression for issue #336 follow-up — preset must produce cursor-owned
// model slugs, not bleed gemini/codex slugs into
// `cursor agent --model <slug>`.
// ---------------------------------------------------------------------------

describe("resolveAgentPlanFromConfig — Case 8b: cursor preset", () => {
  it("pm role → cli=cursor, cliModel=composer-2.5-fast", () => {
    const plan = resolveAgentPlanFromConfig("pm", CURSOR_ONLY_CONFIG);
    expect(plan.cli).toBe("cursor");
    expect(plan.cliModel).toBe("composer-2.5-fast");
  });

  it("architecture role → cli=cursor, cliModel=composer-2.5", () => {
    const plan = resolveAgentPlanFromConfig("architecture", CURSOR_ONLY_CONFIG);
    expect(plan.cli).toBe("cursor");
    expect(plan.cliModel).toBe("composer-2.5");
  });

  it("vendorOverride='cursor' on cursor-owned model is honored", () => {
    const plan = resolveAgentPlanFromConfig(
      "backend",
      CURSOR_ONLY_CONFIG,
      "cursor",
    );
    expect(plan.cli).toBe("cursor");
  });

  it("inline agents override with cursor/composer-2-fast slug works", () => {
    const config = {
      ...CODEX_ONLY_CONFIG,
      agents: {
        pm: { model: "cursor/composer-2-fast" },
      },
    };
    const plan = resolveAgentPlanFromConfig("pm", config);
    expect(plan.cli).toBe("cursor");
    expect(plan.cliModel).toBe("composer-2-fast");
  });
});

// ---------------------------------------------------------------------------
// Cases 10 & 11: Qwen effort translation
// ---------------------------------------------------------------------------

describe("planThinkingArgs — Cases 10 & 11: Qwen effort translation", () => {
  it("returns --thinking for effort=high (Case 10)", () => {
    const config = {
      ...QWEN_ONLY_CONFIG,
      agents: {
        backend: { model: "qwen/qwen3-coder-plus", effort: "high" as const },
      },
    };
    const plan = resolveAgentPlanFromConfig("backend", config);
    expect(plan.cli).toBe("qwen");
    expect(plan.effort).toBe("high");
    expect(planThinkingArgs(plan)).toEqual(["--thinking"]);
    expect(planModel(plan)).toBe("qwen3-coder-plus");
  });

  it("returns --no-thinking for effort=none (Case 11)", () => {
    const config = {
      ...QWEN_ONLY_CONFIG,
      agents: {
        backend: {
          model: "qwen/qwen3-coder-plus",
          effort: "none" as const,
          thinking: false as const,
        },
      },
    };
    const plan = resolveAgentPlanFromConfig("backend", config);
    expect(planThinkingArgs(plan)).toEqual(["--no-thinking"]);
  });

  it("returns --no-thinking for effort=medium", () => {
    const config = {
      ...QWEN_ONLY_CONFIG,
      agents: {
        backend: {
          model: "qwen/qwen3-coder-plus",
          effort: "medium" as const,
          thinking: false as const,
        },
      },
    };
    const plan = resolveAgentPlanFromConfig("backend", config);
    expect(planThinkingArgs(plan)).toEqual(["--no-thinking"]);
  });

  it("thinking:true override takes priority over effort level", () => {
    const config = {
      ...QWEN_ONLY_CONFIG,
      agents: {
        backend: {
          model: "qwen/qwen3-coder-plus",
          effort: "none" as const,
          thinking: true as const,
        },
      },
    };
    const plan = resolveAgentPlanFromConfig("backend", config);
    expect(planThinkingArgs(plan)).toEqual(["--thinking"]);
  });

  it("thinking:false override takes priority over effort level", () => {
    const config = {
      ...QWEN_ONLY_CONFIG,
      agents: {
        backend: {
          model: "qwen/qwen3-coder-plus",
          effort: "xhigh" as const,
          thinking: false as const,
        },
      },
    };
    const plan = resolveAgentPlanFromConfig("backend", config);
    expect(planThinkingArgs(plan)).toEqual(["--no-thinking"]);
  });
});

// ---------------------------------------------------------------------------
// Case 13: no agents override — uses preset defaults directly
// ---------------------------------------------------------------------------

describe("resolveAgentPlanFromConfig — Case 13: preset defaults (no override)", () => {
  it("codex backend uses gpt-6.1-terra + effort:high from preset", () => {
    const plan = resolveAgentPlanFromConfig("backend", CODEX_ONLY_CONFIG);
    expect(plan.cliModel).toBe("gpt-6.1-terra");
    expect(plan.effort).toBe("high");
    expect(plan.cli).toBe("codex");
  });

  it("claude qa uses claude-sonnet-5-6 from preset", () => {
    const plan = resolveAgentPlanFromConfig("qa", CLAUDE_ONLY_CONFIG);
    expect(plan.cli).toBe("claude");
    expect(plan.cliModel).toBe("claude-sonnet-5-6");
  });
});

// ---------------------------------------------------------------------------
// Case 14: AgentSpec with model only (no effort)
// ---------------------------------------------------------------------------

describe("resolveAgentPlanFromConfig — Case 14: AgentSpec model-only override", () => {
  it("produces plan without effort when base preset entry has no effort", () => {
    // claude explore has no effort in preset; override just changes model
    const config = {
      ...CLAUDE_ONLY_CONFIG,
      agents: {
        explore: { model: "anthropic/claude-sonnet-4-6" },
      },
    };
    const plan = resolveAgentPlanFromConfig("explore", config);
    expect(plan.effort).toBeUndefined();
    expect(plan.thinking).toBeUndefined();
    expect(plan.memory).toBeUndefined();
    expect(plan.cliModel).toBe("claude-sonnet-4-6");
  });
});

// ---------------------------------------------------------------------------
// Case 15: Unknown model_preset → throws ConfigError
// ---------------------------------------------------------------------------

describe("resolveAgentPlanFromConfig — Case 15: unknown model_preset", () => {
  it("throws ConfigError for unrecognised preset key", () => {
    const config = { language: "en", model_preset: "nonexistent-preset" };
    expect(() => resolveAgentPlanFromConfig("backend", config)).toThrow(
      ConfigError,
    );
    expect(() => resolveAgentPlanFromConfig("backend", config)).toThrow(
      /Unknown model_preset/,
    );
  });

  it("throws ConfigError when model_preset is absent", () => {
    expect(() =>
      resolveAgentPlanFromConfig("backend", { language: "en" }),
    ).toThrow(ConfigError);
    expect(() =>
      resolveAgentPlanFromConfig("backend", { language: "en" }),
    ).toThrow(/model_preset.*missing/i);
  });
});

// ---------------------------------------------------------------------------
// Case 16: custom_presets is no longer read
// ---------------------------------------------------------------------------

describe("resolveAgentPlanFromConfig — Case 16: custom_presets is no longer read", () => {
  it("rejects a model_preset that names a custom preset and says what to use", () => {
    const config = {
      language: "en",
      model_preset: "my-team",
      custom_presets: {
        "my-team": {
          description: "Team preset",
          extends: "claude",
          agent_defaults: {
            backend: { model: "openai/gpt-6.1-terra" },
          },
        },
      },
    };
    expect(() => resolveAgentPlanFromConfig("backend", config)).toThrow(
      ConfigError,
    );
    expect(() => resolveAgentPlanFromConfig("backend", config)).toThrow(
      /Unknown model_preset "my-team".*custom_presets.*no longer read.*agents\.<id>/s,
    );
  });

  it("ignores a leftover custom_presets block under a built-in preset", () => {
    const config = {
      language: "en",
      model_preset: "claude",
      custom_presets: {
        claude: {
          description: "shadow",
          agent_defaults: { backend: { model: "openai/gpt-6.1-terra" } },
        },
      },
    };
    const plan = resolveAgentPlanFromConfig("backend", config);
    expect(plan.cli).toBe("claude");
    expect(plan.cliModel).toBe("claude-sonnet-5-6");
  });
});

// ---------------------------------------------------------------------------
// Codex effort and preset thinking flags
// ---------------------------------------------------------------------------

describe("planThinkingArgs — presets", () => {
  it("passes the Codex effort for this launch only", () => {
    const plan = resolveAgentPlanFromConfig("backend", CODEX_ONLY_CONFIG);
    expect(plan.cli).toBe("codex");
    expect(planModel(plan)).toBe("gpt-6.1-terra");
    expect(planThinkingArgs(plan)).toEqual([
      "-c",
      'model_reasoning_effort="high"',
    ]);
  });

  it("adds nothing for the claude preset, which sets no effort", () => {
    const plan = resolveAgentPlanFromConfig("qa", CLAUDE_ONLY_CONFIG);
    expect(planModel(plan)).toBe("claude-sonnet-5-6");
    expect(planThinkingArgs(plan)).toEqual([]);
  });

  it.each([
    ["backend", "--thinking"],
    ["pm", "--no-thinking"],
  ])("follows the qwen preset for %s", (role, flag) => {
    const plan = resolveAgentPlanFromConfig(role, QWEN_ONLY_CONFIG);
    expect(planThinkingArgs(plan)).toEqual([flag]);
  });
});

// ---------------------------------------------------------------------------
// AgentPlan.spec — downstream reference
// ---------------------------------------------------------------------------

describe("AgentPlan.spec — downstream reference", () => {
  it("includes the full ModelSpec for downstream consumers", () => {
    const plan = resolveAgentPlanFromConfig("backend", CODEX_ONLY_CONFIG);
    expect(plan.spec).toBeDefined();
    expect(plan.spec?.cli).toBe("codex");
    expect(plan.spec?.cli_model).toBe("gpt-6.1-terra");
    expect(plan.spec?.supports.effort?.type).toBe("granular");
  });
});

// ---------------------------------------------------------------------------
// ConfigError type
// ---------------------------------------------------------------------------

describe("ConfigError", () => {
  it("has name ConfigError and is an Error instance", () => {
    const err = new ConfigError("test message");
    expect(err).toBeInstanceOf(Error);
    expect(err).toBeInstanceOf(ConfigError);
    expect(err.name).toBe("ConfigError");
    expect(err.message).toBe("test message");
  });
});
