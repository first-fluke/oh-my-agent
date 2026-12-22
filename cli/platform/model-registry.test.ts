import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { parse as parseYaml } from "yaml";

// ---------------------------------------------------------------------------
// model-registry.test.ts
// Tests for CORE_REGISTRY, getModelSpec, hasModelSpec, api_only guard,
// and T14: inline user model merge / override / validation.
// ---------------------------------------------------------------------------

describe("CORE_REGISTRY", () => {
  const EXPECTED_SLUGS = [
    "anthropic/claude-opus-5-5",
    "anthropic/claude-sonnet-5-5",
    "anthropic/claude-haiku-5-5",
    "anthropic/claude-opus-4-7",
    "anthropic/claude-sonnet-4-6",
    "anthropic/claude-haiku-4-5",
    "openai/gpt-6.1-terra",
    "openai/gpt-6.1-sol",
    "openai/gpt-6-astra",
    "openai/gpt-6-luna",
    "openai/gpt-5.5",
    "openai/gpt-5.4",
    "openai/gpt-5.4-pro",
    "openai/gpt-5.4-mini",
    "openai/gpt-5.3-codex",
    "antigravity/gemini-4-argon",
    "antigravity/gemini-4-hydrogen",
    "antigravity/gemini-3.8-flash",
    "cursor/composer-2.5",
    "cursor/composer-2.5-fast",
    "cursor/composer-2",
    "cursor/composer-2-fast",
    "cursor/auto",
    "qwen/qwen3.7-plus",
    "qwen/qwen3.6-plus",
    "qwen/qwen3-coder-plus",
    "qwen/qwen3-coder-next",
    "kiro/claude-sonnet-4-5",
    "kiro/claude-haiku-3-5",
    "kiro/auto",
  ] as const;

  it.each(EXPECTED_SLUGS)("includes slug: %s", async (slug) => {
    const { CORE_REGISTRY } = await import("./model-registry.js");
    expect(CORE_REGISTRY.has(slug)).toBe(true);
  });

  it("does not contain any moonshotai/* slug", async () => {
    const { CORE_REGISTRY } = await import("./model-registry.js");
    const slugs = [...CORE_REGISTRY.keys()];
    expect(slugs.length).toBeGreaterThan(0);
    expect(slugs.filter((slug) => slug.startsWith("moonshotai/"))).toEqual([]);
  });

  it("exposes antigravity (agy) entries for native dispatch", async () => {
    const { CORE_REGISTRY } = await import("./model-registry.js");
    const antigravitySlugs = [...CORE_REGISTRY.entries()].filter(
      ([, spec]) => spec.cli === "antigravity",
    );
    expect(antigravitySlugs.length).toBeGreaterThan(0);
    for (const [, spec] of antigravitySlugs) {
      expect(spec.supports.native_dispatch_from).toContain("antigravity");
    }
  });

  // Regression: agy's `--model` only accepts the display IDs from `agy models`
  // ("Gemini 4 Argon (High)"). A slug-shaped cli_model makes agy exit with
  // `Error: invalid --model` before running the prompt, killing every spawned
  // antigravity subagent. Verify the current list with `agy models`.
  it("antigravity cli_model values use agy display-ID form, not slugs", async () => {
    const { CORE_REGISTRY } = await import("./model-registry.js");
    const antigravity = [...CORE_REGISTRY].filter(
      ([, spec]) => spec.cli === "antigravity",
    );
    expect(antigravity.length).toBeGreaterThan(0);
    const slugShaped = antigravity
      .filter(
        ([, spec]) =>
          !/^\S+(?: \S+)+ \((Low|Medium|High|Thinking)\)$/.test(spec.cli_model),
      )
      .map(([slug, spec]) => `${slug}: ${spec.cli_model}`);
    expect(
      slugShaped,
      "antigravity cli_model values that are not `agy models` display IDs",
    ).toEqual([]);
  });

  // The orchestrator's cli-config.yaml is the other place an agy model id is
  // written down, and it had no antigravity entry at all — every agy spawn ran
  // on hardcoded code fallbacks with nothing configurable.
  it("orchestrator cli-config.yaml declares antigravity with a display-ID default_model", async () => {
    const { readCliConfig } = await import("./agent-config/config-io.js");
    const repoRoot = join(import.meta.dirname, "..", "..");
    const vendor = readCliConfig(repoRoot)?.vendors?.antigravity;
    expect(
      vendor,
      "cli-config.yaml must declare the antigravity vendor",
    ).toBeDefined();
    expect(vendor?.command).toBe("agy");
    expect(vendor?.prompt_flag).toBe("-p");
    expect(vendor?.auto_approve_flag).toBe("--dangerously-skip-permissions");
    expect(vendor?.default_model).toMatch(
      /^\S+(?: \S+)+ \((Low|Medium|High|Thinking)\)$/,
    );
  });

  it("all entries have api_only: false", async () => {
    const { CORE_REGISTRY } = await import("./model-registry.js");
    const entries = [...CORE_REGISTRY];
    expect(entries.length).toBeGreaterThan(0);
    expect(
      entries
        .filter(([, spec]) => spec.supports.api_only !== false)
        .map(([slug]) => slug),
      "entries that must not be api_only",
    ).toEqual([]);
  });
});

describe("getModelSpec", () => {
  it("returns a valid ModelSpec for anthropic/claude-opus-4-7", async () => {
    const { getModelSpec } = await import("./model-registry.js");
    const spec = getModelSpec("anthropic/claude-opus-4-7");
    expect(spec).toBeDefined();
    expect(spec?.cli).toBe("claude");
    expect(spec?.cli_model).toBe("claude-opus-4-7");
    expect(spec?.supports.effort).toMatchObject({
      type: "cli-session",
      auto_default: "high",
    });
    expect(spec?.supports.prompt_cache).toBe(true);
    expect(spec?.supports.api_only).toBe(false);
  });

  it("returns undefined for an unknown slug (does not throw)", async () => {
    const { getModelSpec } = await import("./model-registry.js");
    const result = getModelSpec("unknown/does-not-exist");
    expect(result).toBeUndefined();
  });
});

describe("hasModelSpec", () => {
  it("returns true for a registered slug", async () => {
    const { hasModelSpec } = await import("./model-registry.js");
    expect(hasModelSpec("openai/gpt-5.3-codex")).toBe(true);
  });

  it("returns false for an unknown slug", async () => {
    const { hasModelSpec } = await import("./model-registry.js");
    expect(hasModelSpec("unknown/model")).toBe(false);
  });
});

describe("ModelSpec shape validation", () => {
  it("Anthropic slugs use cli-session effort type", async () => {
    const { getModelSpec } = await import("./model-registry.js");
    for (const slug of [
      "anthropic/claude-opus-5-5",
      "anthropic/claude-sonnet-5-5",
      "anthropic/claude-haiku-5-5",
      "anthropic/claude-opus-4-7",
      "anthropic/claude-sonnet-4-6",
      "anthropic/claude-haiku-4-5",
    ]) {
      const spec = getModelSpec(slug);
      expect(spec?.supports.effort).toMatchObject({ type: "cli-session" });
    }
  });

  it("OpenAI Codex slugs use granular effort type with all 5 levels", async () => {
    const { getModelSpec } = await import("./model-registry.js");
    for (const slug of [
      "openai/gpt-5.5",
      "openai/gpt-5.4",
      "openai/gpt-5.4-pro",
      "openai/gpt-5.4-mini",
      "openai/gpt-5.3-codex",
    ]) {
      const spec = getModelSpec(slug);
      expect(spec?.supports.effort).toMatchObject({
        type: "granular",
        levels: ["none", "low", "medium", "high", "xhigh"],
      });
      expect(spec?.supports.apply_patch).toBe(true);
    }
  });

  it("GPT-6 Codex slugs publish low through xhigh effort", async () => {
    const { getModelSpec } = await import("./model-registry.js");
    for (const slug of [
      "openai/gpt-6.1-terra",
      "openai/gpt-6.1-sol",
      "openai/gpt-6-astra",
      "openai/gpt-6-luna",
    ]) {
      expect(getModelSpec(slug)?.supports.effort).toMatchObject({
        type: "granular",
        levels: ["low", "medium", "high", "xhigh"],
      });
      expect(getModelSpec(slug)?.supports.apply_patch).toBe(true);
    }
  });

  it("Qwen slugs use binary-thinking effort type", async () => {
    const { getModelSpec } = await import("./model-registry.js");
    for (const slug of [
      "qwen/qwen3.7-plus",
      "qwen/qwen3.6-plus",
      "qwen/qwen3-coder-plus",
      "qwen/qwen3-coder-next",
    ]) {
      const spec = getModelSpec(slug);
      expect(spec?.supports.effort).toMatchObject({ type: "binary-thinking" });
      expect(spec?.supports.native_dispatch_from).toHaveLength(0);
    }
  });

  it("gpt-5.5 and gpt-5.4 have computer_use: true", async () => {
    const { getModelSpec } = await import("./model-registry.js");
    expect(getModelSpec("openai/gpt-5.5")?.supports.computer_use).toBe(true);
    expect(getModelSpec("openai/gpt-5.4")?.supports.computer_use).toBe(true);
  });

  it("all entries have a non-empty auth_hint", async () => {
    const { CORE_REGISTRY } = await import("./model-registry.js");
    const entries = [...CORE_REGISTRY];
    expect(entries.length).toBeGreaterThan(0);
    expect(
      entries.filter(([, spec]) => !spec.auth_hint).map(([slug]) => slug),
      "entries without an auth_hint",
    ).toEqual([]);
  });

  it("keeps user-facing registry hints in English", async () => {
    const { CORE_REGISTRY } = await import("./model-registry.js");
    const entries = [...CORE_REGISTRY];
    expect(entries.length).toBeGreaterThan(0);
    const korean = /[가-힣]/;
    expect(
      entries
        .filter(
          ([, spec]) =>
            korean.test(spec.auth_hint ?? "") ||
            korean.test(spec.pricing_note ?? ""),
        )
        .map(([slug]) => slug),
      "entries whose auth_hint or pricing_note is not English",
    ).toEqual([]);
  });
});

// ---------------------------------------------------------------------------
// T14: user models — the oma-config `models:` block + reloadRegistry
// ---------------------------------------------------------------------------

import fs from "node:fs";
import os from "node:os";
import path from "node:path";

/**
 * Write a temporary `.agents/oma-config.yaml` holding a `models:` block and
 * return the dir path. That block is the only user-model source (design 024).
 */
function makeTempProjectDir(content: string): string {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "oma-model-registry-"));
  const agentsDir = path.join(dir, ".agents");
  fs.mkdirSync(agentsDir, { recursive: true });
  fs.writeFileSync(path.join(agentsDir, "oma-config.yaml"), content, "utf-8");
  return dir;
}

const VALID_SPUD_YAML = `
models:
  "openai/gpt-5.5-spud":
    cli: "codex"
    cli_model: "gpt-5.5-spud"
    supports:
      effort:
        type: "granular"
        levels: ["none", "low", "medium", "high", "xhigh"]
      apply_patch: true
      task_budget: false
      prompt_cache: false
      computer_use: true
      native_dispatch_from: ["codex"]
      api_only: false
    auth_hint: "ChatGPT Plus/Pro subscription"
`;

const OVERRIDE_OPUS_YAML = `
models:
  "anthropic/claude-opus-4-7":
    cli: "claude"
    cli_model: "claude-opus-4-7-OVERRIDDEN"
    supports:
      effort:
        type: "cli-session"
        auto_default: "xhigh"
      apply_patch: false
      task_budget: true
      prompt_cache: true
      computer_use: false
      native_dispatch_from: ["claude"]
      api_only: false
    auth_hint: "User override test"
`;

const API_ONLY_YAML = `
models:
  "openai/user-api-only-model":
    cli: "codex"
    cli_model: "user-api-only-model"
    supports:
      effort: null
      apply_patch: false
      task_budget: false
      prompt_cache: false
      computer_use: false
      native_dispatch_from: []
      api_only: true
    auth_hint: "API only model"
`;

const INVALID_SCHEMA_YAML = `
models:
  "openai/bad-entry":
    cli: "INVALID_CLI"
    cli_model: ""
    supports:
      effort: null
      apply_patch: "not-a-boolean"
      task_budget: false
      prompt_cache: false
      computer_use: false
      native_dispatch_from: []
      api_only: false
    auth_hint: ""
  "openai/gpt-5.5-spud":
    cli: "codex"
    cli_model: "gpt-5.5-spud"
    supports:
      effort:
        type: "granular"
        levels: ["none", "low", "medium", "high", "xhigh"]
      apply_patch: true
      task_budget: false
      prompt_cache: false
      computer_use: true
      native_dispatch_from: ["codex"]
      api_only: false
    auth_hint: "ChatGPT Plus/Pro subscription"
`;

const MALFORMED_YAML = `
models: {unclosed bracket
`;

describe("T14: reloadRegistry — merged registry behavior", () => {
  beforeEach(() => {
    vi.spyOn(console, "warn").mockImplementation(() => {});
    vi.spyOn(console, "error").mockImplementation(() => {});
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("user-only slug add: getModelSpec returns spec after reloadRegistry", async () => {
    const { reloadRegistry, getModelSpec } = await import(
      "./model-registry.js"
    );
    const dir = makeTempProjectDir(VALID_SPUD_YAML);
    try {
      reloadRegistry(dir);
      const spec = getModelSpec("openai/gpt-5.5-spud");
      expect(spec).toBeDefined();
      expect(spec?.cli_model).toBe("gpt-5.5-spud");
      expect(spec?.auth_hint).toBe("ChatGPT Plus/Pro subscription");
    } finally {
      fs.rmSync(dir, { recursive: true, force: true });
      reloadRegistry(os.tmpdir());
    }
  });

  it("core override: user entry wins for the same slug", async () => {
    const { reloadRegistry, getModelSpec } = await import(
      "./model-registry.js"
    );
    const dir = makeTempProjectDir(OVERRIDE_OPUS_YAML);
    try {
      reloadRegistry(dir);
      const spec = getModelSpec("anthropic/claude-opus-4-7");
      expect(spec?.cli_model).toBe("claude-opus-4-7-OVERRIDDEN");
      expect(console.warn).toHaveBeenCalledWith(
        expect.stringContaining(
          'User override for slug "anthropic/claude-opus-4-7"',
        ),
      );
    } finally {
      fs.rmSync(dir, { recursive: true, force: true });
      reloadRegistry(os.tmpdir());
    }
  });

  it("api_only user entry: rejected — does not appear in merged registry", async () => {
    const { reloadRegistry, hasModelSpec } = await import(
      "./model-registry.js"
    );
    const dir = makeTempProjectDir(API_ONLY_YAML);
    try {
      reloadRegistry(dir);
      expect(hasModelSpec("openai/user-api-only-model")).toBe(false);
    } finally {
      fs.rmSync(dir, { recursive: true, force: true });
      reloadRegistry(os.tmpdir());
    }
  });

  it("missing oma-config: core registry still fully accessible after reload", async () => {
    const emptyDir = fs.mkdtempSync(path.join(os.tmpdir(), "oma-no-models-"));
    const { reloadRegistry, getModelSpec, CORE_REGISTRY } = await import(
      "./model-registry.js"
    );
    try {
      const merged = reloadRegistry(emptyDir);
      // No user models: the merged registry is exactly the core registry.
      expect([...merged.keys()]).toEqual([...CORE_REGISTRY.keys()]);
      expect(getModelSpec("anthropic/claude-opus-4-7")).toBeDefined();
      expect(CORE_REGISTRY.has("openai/gpt-5.4")).toBe(true);
    } finally {
      fs.rmSync(emptyDir, { recursive: true, force: true });
      reloadRegistry(os.tmpdir());
    }
  });

  it("malformed YAML: core registry unaffected after reload", async () => {
    const { reloadRegistry, getModelSpec, CORE_REGISTRY } = await import(
      "./model-registry.js"
    );
    const dir = makeTempProjectDir(MALFORMED_YAML);
    try {
      const merged = reloadRegistry(dir);
      // A malformed user file adds nothing and drops no core entry.
      expect([...merged.keys()]).toEqual([...CORE_REGISTRY.keys()]);
      expect(getModelSpec("openai/gpt-5.4")).toBeDefined();
    } finally {
      fs.rmSync(dir, { recursive: true, force: true });
      reloadRegistry(os.tmpdir());
    }
  });

  it("invalid Zod entry skipped; valid sibling still in merged registry", async () => {
    const { reloadRegistry, getModelSpec, hasModelSpec } = await import(
      "./model-registry.js"
    );
    const dir = makeTempProjectDir(INVALID_SCHEMA_YAML);
    try {
      reloadRegistry(dir);
      expect(hasModelSpec("openai/bad-entry")).toBe(false);
      expect(getModelSpec("openai/gpt-5.5-spud")).toBeDefined();
    } finally {
      fs.rmSync(dir, { recursive: true, force: true });
      reloadRegistry(os.tmpdir());
    }
  });
});

describe("buildUnknownSlugError", () => {
  it("scaffolds a models: block for a known-vendor OpenRouter slug", async () => {
    const { buildUnknownSlugError } = await import("./model-registry.js");
    const msg = buildUnknownSlugError("anthropic/claude-3-7-sonnet", "backend");
    expect(msg).toContain('Unknown model slug "anthropic/claude-3-7-sonnet"');
    expect(msg).toContain('for agent "backend"');
    expect(msg).toContain("anthropic (CLI: claude)");
    expect(msg).toMatch(/models:\n\s+anthropic\/claude-3-7-sonnet:/);
    expect(msg).toContain("cli: claude");
    expect(msg).toContain("cli_model: claude-3-7-sonnet");
    expect(msg).toContain("native_dispatch_from: [claude]");
    expect(msg).toContain("Built-in anthropic slugs");
    expect(msg).toContain("https://openrouter.ai/models");
  });

  it("scaffolds for openai/codex pairing", async () => {
    const { buildUnknownSlugError } = await import("./model-registry.js");
    const msg = buildUnknownSlugError("openai/gpt-99-future");
    expect(msg).toContain("openai (CLI: codex)");
    expect(msg).toContain("cli_model: gpt-99-future");
  });

  it.each(["openai/gpt-99-future", "mistral/large-99"])(
    "suggests a block for %s that oma accepts as pasted",
    async (slug) => {
      const { buildUnknownSlugError, getModelSpec } = await import(
        "./model-registry.js"
      );
      const block = buildUnknownSlugError(slug)
        .match(/^models:\n(?: .*\n?)+/m)?.[0]
        .replaceAll("<cli>", "codex");
      const { models } = parseYaml(block ?? "") as {
        models: Record<string, unknown>;
      };

      expect(getModelSpec(slug, models)).toMatchObject({
        cli: "codex",
        cli_model: slug.split("/")[1],
        supports: { effort: null, native_dispatch_from: ["codex"] },
      });
    },
  );

  it("scaffolds for qwen pairing", async () => {
    const { buildUnknownSlugError } = await import("./model-registry.js");
    const msg = buildUnknownSlugError("qwen/qwen99-plus");
    expect(msg).toContain("qwen (CLI: qwen)");
  });

  it("falls back to manual-cli guidance for unknown owner", async () => {
    const { buildUnknownSlugError } = await import("./model-registry.js");
    const msg = buildUnknownSlugError("mistral/large-99");
    expect(msg).toContain('Owner "mistral" is not bundled');
    expect(msg).toContain("anthropic (claude)");
    expect(msg).toContain("openai (codex)");
    expect(msg).toContain("cli: <cli>");
    expect(msg).toContain("cli_model: large-99");
    expect(msg).not.toContain("openrouter.ai/models"); // no scaffold for unsupported owner
  });

  it("omits the agent context when agentId is not provided", async () => {
    const { buildUnknownSlugError } = await import("./model-registry.js");
    const msg = buildUnknownSlugError("anthropic/claude-3-7-sonnet");
    expect(msg).not.toContain("for agent");
  });

  it("handles malformed slug (no slash) gracefully", async () => {
    const { buildUnknownSlugError } = await import("./model-registry.js");
    const msg = buildUnknownSlugError("just-a-name");
    expect(msg).toContain('Unknown model slug "just-a-name"');
    // No vendor → falls into the "manual" branch
    expect(msg).toContain("not bundled with a forkable CLI");
  });
});

describe("listBuiltInSlugsByOwner", () => {
  it("returns sorted slugs for anthropic", async () => {
    const { listBuiltInSlugsByOwner } = await import("./model-registry.js");
    const slugs = listBuiltInSlugsByOwner("anthropic");
    expect(slugs.length).toBeGreaterThan(0);
    expect(slugs.every((s) => s.startsWith("anthropic/"))).toBe(true);
    const sorted = [...slugs].sort();
    expect(slugs).toEqual(sorted);
  });

  it("returns empty array for unknown owner", async () => {
    const { listBuiltInSlugsByOwner } = await import("./model-registry.js");
    expect(listBuiltInSlugsByOwner("nonexistent")).toEqual([]);
  });
});

// ---------------------------------------------------------------------------
// loadInlineUserModels — oma-config.yaml `models:` block
// ---------------------------------------------------------------------------

function makeTempOmaConfigDir(content: string): string {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "oma-inline-models-"));
  fs.mkdirSync(path.join(dir, ".agents"), { recursive: true });
  fs.writeFileSync(
    path.join(dir, ".agents", "oma-config.yaml"),
    content,
    "utf-8",
  );
  return dir;
}

describe("loadInlineUserModels", () => {
  it("returns the raw models: block from oma-config.yaml", async () => {
    const { loadInlineUserModels } = await import("./model-registry.js");
    const dir = makeTempOmaConfigDir(`
language: en
model_preset: mixed
models:
  moonshotai/kimi-k3:
    cli: opencode
    cli_model: moonshotai/kimi-k3
`);
    try {
      const result = loadInlineUserModels(dir);
      expect(result).toBeDefined();
      expect(Object.keys(result ?? {})).toEqual(["moonshotai/kimi-k3"]);
    } finally {
      fs.rmSync(dir, { recursive: true, force: true });
    }
  });

  it("returns undefined when the config has no models: key", async () => {
    const { loadInlineUserModels } = await import("./model-registry.js");
    const dir = makeTempOmaConfigDir("language: en\nmodel_preset: mixed\n");
    try {
      expect(loadInlineUserModels(dir)).toBeUndefined();
    } finally {
      fs.rmSync(dir, { recursive: true, force: true });
    }
  });

  it("returns undefined when oma-config.yaml does not exist", async () => {
    const { loadInlineUserModels } = await import("./model-registry.js");
    const dir = fs.mkdtempSync(path.join(os.tmpdir(), "oma-no-oma-config-"));
    try {
      expect(loadInlineUserModels(dir)).toBeUndefined();
    } finally {
      fs.rmSync(dir, { recursive: true, force: true });
    }
  });

  it("returns undefined on malformed YAML without throwing", async () => {
    const { loadInlineUserModels } = await import("./model-registry.js");
    const dir = makeTempOmaConfigDir("models: {unclosed bracket\n");
    try {
      expect(loadInlineUserModels(dir)).toBeUndefined();
    } finally {
      fs.rmSync(dir, { recursive: true, force: true });
    }
  });
});

// ---------------------------------------------------------------------------
// Design 024: the inline oma-config `models:` block is the only user source
// ---------------------------------------------------------------------------

const INLINE_SPUD_YAML = `language: en
model_preset: claude
models:
  "openai/gpt-5.5-spud":
    cli: "codex"
    cli_model: "inline-spud"
    supports:
      effort:
        type: "granular"
        levels: ["none", "low", "medium", "high", "xhigh"]
      apply_patch: true
      task_budget: false
      prompt_cache: false
      computer_use: true
      native_dispatch_from: ["codex"]
      api_only: false
    auth_hint: "ChatGPT Plus/Pro subscription"
`;

/** Temp project with an inline `models:` block, and optionally models.yaml. */
function makeInlineProjectDir(omaConfig: string, modelsYaml?: string): string {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "oma-inline-models-"));
  const agentsDir = path.join(dir, ".agents");
  fs.mkdirSync(agentsDir, { recursive: true });
  fs.writeFileSync(path.join(agentsDir, "oma-config.yaml"), omaConfig, "utf-8");
  if (modelsYaml !== undefined) {
    const configDir = path.join(agentsDir, "config");
    fs.mkdirSync(configDir, { recursive: true });
    fs.writeFileSync(path.join(configDir, "models.yaml"), modelsYaml, "utf-8");
  }
  return dir;
}

describe("design 024: models.yaml folded into oma-config models:", () => {
  afterEach(async () => {
    const { reloadRegistry } = await import("./model-registry.js");
    reloadRegistry(os.tmpdir());
  });

  it("registers a slug declared inline in oma-config", async () => {
    const { reloadRegistry, getModelSpec } = await import(
      "./model-registry.js"
    );
    const dir = makeInlineProjectDir(INLINE_SPUD_YAML);
    try {
      reloadRegistry(dir);
      expect(getModelSpec("openai/gpt-5.5-spud")?.cli_model).toBe(
        "inline-spud",
      );
    } finally {
      fs.rmSync(dir, { recursive: true, force: true });
    }
  });

  it("ignores .agents/config/models.yaml entirely", async () => {
    const { reloadRegistry, getModelSpec } = await import(
      "./model-registry.js"
    );
    const dir = makeInlineProjectDir(INLINE_SPUD_YAML, VALID_SPUD_YAML);
    try {
      reloadRegistry(dir);
      // The file declares the same slug with cli_model "gpt-5.5-spud"; the
      // inline block is the only source, so the inline value stands.
      expect(getModelSpec("openai/gpt-5.5-spud")?.cli_model).toBe(
        "inline-spud",
      );
    } finally {
      fs.rmSync(dir, { recursive: true, force: true });
    }
  });

  it("does not register a slug that lives only in models.yaml", async () => {
    const { reloadRegistry, hasModelSpec } = await import(
      "./model-registry.js"
    );
    const dir = makeInlineProjectDir(
      "language: en\nmodel_preset: claude\n",
      VALID_SPUD_YAML,
    );
    try {
      reloadRegistry(dir);
      expect(hasModelSpec("openai/gpt-5.5-spud")).toBe(false);
    } finally {
      fs.rmSync(dir, { recursive: true, force: true });
    }
  });

  it("says nothing on stderr about the ignored models.yaml", async () => {
    const { reloadRegistry } = await import("./model-registry.js");
    const dir = makeInlineProjectDir(INLINE_SPUD_YAML, VALID_SPUD_YAML);
    const written: string[] = [];
    const spy = vi
      .spyOn(process.stderr, "write")
      .mockImplementation((chunk: unknown) => {
        written.push(String(chunk));
        return true;
      });
    try {
      reloadRegistry(dir);
    } finally {
      spy.mockRestore();
      fs.rmSync(dir, { recursive: true, force: true });
    }
    expect(written.join("")).not.toContain("models.yaml");
  });
});
