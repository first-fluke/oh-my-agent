import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { parse as parseYaml } from "yaml";

// ---------------------------------------------------------------------------
// model-registry.test.ts
// Tests for BUILT_IN_MODELS, getModelSpec and inline user models.
// ---------------------------------------------------------------------------

describe("BUILT_IN_MODELS", () => {
  const EXPECTED_SLUGS = [
    "anthropic/claude-opus-5-6",
    "anthropic/claude-sonnet-5-6",
    "anthropic/claude-opus-5-5",
    "anthropic/claude-sonnet-5-5",
    "anthropic/claude-haiku-5-5",
    "anthropic/claude-opus-4-7",
    "anthropic/claude-sonnet-4-6",
    "anthropic/claude-haiku-4-5",
    "openai/gpt-6.3-astra",
    "openai/gpt-6.2-sol",
    "openai/gpt-6.2-astra",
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
    const { BUILT_IN_MODELS } = await import("./model-registry.js");
    expect(BUILT_IN_MODELS.has(slug)).toBe(true);
  });

  it("does not contain any moonshotai/* slug", async () => {
    const { BUILT_IN_MODELS } = await import("./model-registry.js");
    const slugs = [...BUILT_IN_MODELS.keys()];
    expect(slugs.length).toBeGreaterThan(0);
    expect(slugs.filter((slug) => slug.startsWith("moonshotai/"))).toEqual([]);
  });

  it("exposes antigravity (agy) entries for native dispatch", async () => {
    const { BUILT_IN_MODELS } = await import("./model-registry.js");
    const antigravitySlugs = [...BUILT_IN_MODELS.entries()].filter(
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
    const { BUILT_IN_MODELS } = await import("./model-registry.js");
    const antigravity = [...BUILT_IN_MODELS].filter(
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
    const repoRoot = join(import.meta.dirname, "..", "..", "..");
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
});

describe("getModelSpec", () => {
  it("returns a valid ModelSpec for anthropic/claude-opus-4-7", async () => {
    const { getModelSpec } = await import("./model-registry.js");
    const spec = getModelSpec("anthropic/claude-opus-4-7");
    expect(spec).toBeDefined();
    expect(spec?.cli).toBe("claude");
    expect(spec?.cli_model).toBe("claude-opus-4-7");
    expect(spec?.supports.effort).toMatchObject({
      type: "granular",
      levels: ["low", "medium", "high", "xhigh"],
    });
  });

  it("returns undefined for an unknown slug (does not throw)", async () => {
    const { getModelSpec } = await import("./model-registry.js");
    const result = getModelSpec("unknown/does-not-exist");
    expect(result).toBeUndefined();
  });
});

describe("unlistedModelSpec", () => {
  it.each([
    ["anthropic/claude-opus-9-9", "claude", "claude-opus-9-9"],
    ["openai/gpt-99-future", "codex", "gpt-99-future"],
  ])("hands %s to its own CLI as written", async (slug, cli, cliModel) => {
    const { getModelSpec, unlistedModelSpec } = await import(
      "./model-registry.js"
    );
    expect(getModelSpec(slug)).toBeUndefined();
    expect(unlistedModelSpec(slug)).toMatchObject({
      cli,
      cli_model: cliModel,
      supports: { native_dispatch_from: [cli] },
    });
  });

  // Their CLIs take other names than the slug, or start a default model.
  it.each([
    "cursor/composer-99",
    "antigravity/gemini-99",
    "qwen/qwen99-plus",
    "kiro/claude-99",
    "bogus/model",
    "constructor/model",
    "claude-opus-9-9",
    "anthropic/",
  ])("knows nothing about %s", async (slug) => {
    const { unlistedModelSpec } = await import("./model-registry.js");
    expect(unlistedModelSpec(slug)).toBeUndefined();
  });
});

describe("ModelSpec shape validation", () => {
  it("Anthropic slugs publish the levels of Claude Code's --effort", async () => {
    const { getModelSpec } = await import("./model-registry.js");
    for (const slug of [
      "anthropic/claude-opus-5-6",
      "anthropic/claude-sonnet-5-6",
      "anthropic/claude-opus-5-5",
      "anthropic/claude-sonnet-5-5",
      "anthropic/claude-haiku-5-5",
      "anthropic/claude-opus-4-7",
      "anthropic/claude-sonnet-4-6",
      "anthropic/claude-haiku-4-5",
    ]) {
      const spec = getModelSpec(slug);
      expect(spec?.supports.effort).toEqual({
        type: "granular",
        levels: ["low", "medium", "high", "xhigh"],
      });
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
    }
  });

  it("GPT-6 Codex slugs publish low through xhigh effort", async () => {
    const { getModelSpec } = await import("./model-registry.js");
    for (const slug of [
      "openai/gpt-6.3-astra",
      "openai/gpt-6.2-sol",
      "openai/gpt-6.2-astra",
      "openai/gpt-6.1-terra",
      "openai/gpt-6.1-sol",
      "openai/gpt-6-astra",
      "openai/gpt-6-luna",
    ]) {
      expect(getModelSpec(slug)?.supports.effort).toMatchObject({
        type: "granular",
        levels: ["low", "medium", "high", "xhigh"],
      });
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

  it("all entries have a non-empty auth_hint", async () => {
    const { BUILT_IN_MODELS } = await import("./model-registry.js");
    const entries = [...BUILT_IN_MODELS];
    expect(entries.length).toBeGreaterThan(0);
    expect(
      entries.filter(([, spec]) => !spec.auth_hint).map(([slug]) => slug),
      "entries without an auth_hint",
    ).toEqual([]);
  });

  it("keeps user-facing registry hints in English", async () => {
    const { BUILT_IN_MODELS } = await import("./model-registry.js");
    const entries = [...BUILT_IN_MODELS];
    expect(entries.length).toBeGreaterThan(0);
    const korean = /[가-힣]/;
    expect(
      entries
        .filter(([, spec]) => korean.test(spec.auth_hint ?? ""))
        .map(([slug]) => slug),
      "entries whose auth_hint is not English",
    ).toEqual([]);
  });
});

// ---------------------------------------------------------------------------
// User models — the oma-config `models:` block
// ---------------------------------------------------------------------------

import fs from "node:fs";
import os from "node:os";
import path from "node:path";

const SPUD = {
  cli: "codex",
  cli_model: "gpt-5.5-spud",
  supports: {
    effort: { type: "granular", levels: ["low", "high"] },
    native_dispatch_from: ["codex"],
  },
  auth_hint: "ChatGPT Plus/Pro subscription",
};

describe("getModelSpec with a models: block", () => {
  beforeEach(() => {
    vi.spyOn(console, "warn").mockImplementation(() => {});
  });
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("resolves a slug that only the user declares", async () => {
    const { getModelSpec } = await import("./model-registry.js");
    expect(
      getModelSpec("openai/gpt-5.5-spud", { "openai/gpt-5.5-spud": SPUD }),
    ).toEqual(SPUD);
    expect(console.warn).not.toHaveBeenCalled();
  });

  it("lets the user's entry win over a built-in one and says so", async () => {
    const { getModelSpec } = await import("./model-registry.js");
    const slug = "anthropic/claude-opus-4-7";
    expect(getModelSpec(slug, { [slug]: SPUD })?.cli_model).toBe(
      "gpt-5.5-spud",
    );
    expect(console.warn).toHaveBeenCalledWith(
      expect.stringContaining("overrides a core registry entry"),
    );
  });

  it.each([
    ["is api_only", { supports: { ...SPUD.supports, api_only: true } }],
    ["names an unknown CLI", { cli: "INVALID_CLI" }],
    ["has an empty cli_model", { cli_model: "" }],
  ])("reports and skips an entry that %s", async (_reason, change) => {
    const { getModelSpec } = await import("./model-registry.js");
    const models = {
      "openai/bad-entry": { ...SPUD, ...change },
      "openai/gpt-5.4": { ...SPUD, ...change },
    };
    expect(getModelSpec("openai/bad-entry", models)).toBeUndefined();
    expect(getModelSpec("openai/gpt-5.4", models)?.cli_model).toBe("gpt-5.4");
    expect(console.warn).toHaveBeenCalledTimes(2);
  });

  it("ignores the capability flags of older entries", async () => {
    const { getModelSpec } = await import("./model-registry.js");
    const supports = {
      ...SPUD.supports,
      apply_patch: true,
      task_budget: false,
    };
    expect(
      getModelSpec("openai/spud", {
        "openai/spud": { ...SPUD, supports, pricing_note: "$5 per Mtok" },
      }),
    ).toEqual(SPUD);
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
