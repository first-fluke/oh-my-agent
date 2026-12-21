// ---------------------------------------------------------------------------
// built-in-presets.test.ts
//
// T11 — integrity tests for BUILT_IN_PRESETS and BUILT_IN_PRESET_ALIASES.
// Asserts:
//   • Every built-in preset exists and defines every canonical agent role.
//   • Every model slug resolves via getModelSpec (boot-time integrity check).
//   • BUILT_IN_PRESET_ALIASES shape is Record<string, BuiltInPresetKey> and
//     any defined alias resolves to a real preset key.
// ---------------------------------------------------------------------------

import { describe, expect, it } from "vitest";

const EXPECTED_PRESET_KEYS = [
  "antigravity",
  "claude",
  "codex",
  "qwen",
  "cursor",
  "kiro",
  "mixed",
] as const;

const EXPECTED_AGENT_IDS = [
  "architecture",
  "design",
  "qa",
  "pm",
  "backend",
  "frontend",
  "mobile",
  "db",
  "debug",
  "refactor",
  "docs",
  "tf-infra",
  "explore",
] as const;

describe("BUILT_IN_PRESETS", () => {
  it("exports every expected preset and nothing extra", async () => {
    const { BUILT_IN_PRESETS } = await import("./built-in-presets.js");
    expect(Object.keys(BUILT_IN_PRESETS).sort()).toEqual(
      [...EXPECTED_PRESET_KEYS].sort(),
    );
  });

  it.each(EXPECTED_PRESET_KEYS)("preset '%s' exists", async (key) => {
    const { BUILT_IN_PRESETS } = await import("./built-in-presets.js");
    expect(BUILT_IN_PRESETS[key]).toBeDefined();
  });

  it.each(EXPECTED_PRESET_KEYS)(
    "preset '%s' has a non-empty description",
    async (key) => {
      const { BUILT_IN_PRESETS } = await import("./built-in-presets.js");
      expect(typeof BUILT_IN_PRESETS[key].description).toBe("string");
      expect(BUILT_IN_PRESETS[key].description.length).toBeGreaterThan(0);
    },
  );

  it.each(EXPECTED_PRESET_KEYS)(
    "preset '%s' defines every canonical agent role",
    async (key) => {
      const { BUILT_IN_PRESETS } = await import("./built-in-presets.js");
      const preset = BUILT_IN_PRESETS[key];
      expect(Object.keys(preset.agent_defaults)).toHaveLength(
        EXPECTED_AGENT_IDS.length,
      );
      for (const agentId of EXPECTED_AGENT_IDS) {
        expect(
          preset.agent_defaults[agentId],
          `Preset '${key}' is missing agent_defaults for '${agentId}'`,
        ).toBeDefined();
      }
    },
  );

  it.each(EXPECTED_PRESET_KEYS)(
    "every agent_defaults entry in '%s' has a non-empty model slug",
    async (key) => {
      const { BUILT_IN_PRESETS } = await import("./built-in-presets.js");
      const preset = BUILT_IN_PRESETS[key];
      const withoutSlug = EXPECTED_AGENT_IDS.filter((agentId) => {
        const model = preset.agent_defaults[agentId]?.model;
        return typeof model !== "string" || model.length === 0;
      });
      expect(
        withoutSlug,
        `Preset '${key}' agents without a non-empty string model slug`,
      ).toEqual([]);
    },
  );

  it.each(EXPECTED_PRESET_KEYS)(
    "every model slug in '%s' resolves via getModelSpec",
    async (key) => {
      const { BUILT_IN_PRESETS } = await import("./built-in-presets.js");
      const { getModelSpec } = await import("./model-registry.js");
      const preset = BUILT_IN_PRESETS[key];
      const unresolved = EXPECTED_AGENT_IDS.map((agentId) => ({
        agentId,
        slug: preset.agent_defaults[agentId]?.model,
      }))
        .filter(
          ({ slug }) => slug === undefined || getModelSpec(slug) === undefined,
        )
        .map(({ agentId, slug }) => `${agentId}: ${slug}`);
      expect(
        unresolved,
        `Preset '${key}' agent slugs missing from the registry`,
      ).toEqual([]);
    },
  );

  it("assertPresetIntegrity() does not throw", async () => {
    const { assertPresetIntegrity } = await import("./built-in-presets.js");
    expect(() => assertPresetIntegrity()).not.toThrow();
  });
});

describe("BUILT_IN_PRESET_ALIASES", () => {
  it("exports BUILT_IN_PRESET_ALIASES as an object", async () => {
    const { BUILT_IN_PRESET_ALIASES } = await import("./built-in-presets.js");
    expect(typeof BUILT_IN_PRESET_ALIASES).toBe("object");
    expect(BUILT_IN_PRESET_ALIASES).not.toBeNull();
    expect(Array.isArray(BUILT_IN_PRESET_ALIASES)).toBe(false);
  });

  // Consumers look an alias up by the raw `model_preset` value, after the
  // `auto` short-circuit and the `free` provider check, so an alias only works
  // when it is a lowercase kebab-case slug that neither name shadows.
  it("every alias key is a reachable lowercase kebab-case model_preset value", async () => {
    const { BUILT_IN_PRESET_ALIASES } = await import("./built-in-presets.js");
    const { FREE_PROVIDER_NAME } = await import("../utils/free-provider.js");
    const keys = Object.keys(BUILT_IN_PRESET_ALIASES);
    expect(keys.length).toBeGreaterThan(0);
    expect(
      keys.filter((key) => !/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(key)),
      "alias keys that are not lowercase kebab-case slugs",
    ).toEqual([]);
    expect(
      keys.filter((key) => key === "auto" || key === FREE_PROVIDER_NAME),
      "alias keys shadowed by the auto preset or the free provider",
    ).toEqual([]);
  });

  it("every alias value resolves to a real BuiltInPresetKey", async () => {
    const { BUILT_IN_PRESETS, BUILT_IN_PRESET_ALIASES } = await import(
      "./built-in-presets.js"
    );
    const validKeys = Object.keys(BUILT_IN_PRESETS);
    const aliases = Object.entries(BUILT_IN_PRESET_ALIASES);
    expect(aliases.length).toBeGreaterThan(0);
    const dangling = aliases
      .filter(([, canonicalKey]) => !validKeys.includes(canonicalKey))
      .map(([alias, canonicalKey]) => `${alias} -> ${canonicalKey}`);
    expect(dangling, "aliases that map to no BuiltInPresetKey").toEqual([]);
  });

  it("no alias key collides with an existing preset key", async () => {
    const { BUILT_IN_PRESETS, BUILT_IN_PRESET_ALIASES } = await import(
      "./built-in-presets.js"
    );
    const presetKeys = Object.keys(BUILT_IN_PRESETS);
    const aliases = Object.keys(BUILT_IN_PRESET_ALIASES);
    expect(aliases.length).toBeGreaterThan(0);
    expect(
      aliases.filter((alias) => presetKeys.includes(alias)),
      "aliases that shadow an existing preset key",
    ).toEqual([]);
  });
});
