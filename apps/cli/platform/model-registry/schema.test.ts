// apps/cli/platform/model-registry/schema.test.ts
// Tests for ModelSpecSchema — T2: opencode cli acceptance + regression for
// all existing BUILT_IN_MODELS entries.

import { describe, expect, it } from "vitest";
import { BUILT_IN_MODELS } from "./raw-registry.js";
import { ModelSpecSchema } from "./schema.js";

const BASE_SUPPORTS = {
  effort: null,
  native_dispatch_from: [],
  api_only: false,
} as const;

describe("ModelSpecSchema — cli field", () => {
  it('accepts cli:"opencode" (T2 acceptance)', () => {
    const result = ModelSpecSchema.safeParse({
      cli: "opencode",
      cli_model: "deepseek-v4-flash",
      supports: BASE_SUPPORTS,
      auth_hint: "opencode subscription",
    });
    expect(result.success).toBe(true);
  });

  it('rejects cli:"unknown-vendor"', () => {
    const result = ModelSpecSchema.safeParse({
      cli: "unknown-vendor",
      cli_model: "some-model",
      supports: BASE_SUPPORTS,
      auth_hint: "some hint",
    });
    expect(result.success).toBe(false);
  });

  it('rejects cli:"" (empty string)', () => {
    const result = ModelSpecSchema.safeParse({
      cli: "",
      cli_model: "some-model",
      supports: BASE_SUPPORTS,
      auth_hint: "some hint",
    });
    expect(result.success).toBe(false);
  });

  it('rejects cli:"pi" (pi is a plan-target only, not a registry cli)', () => {
    const result = ModelSpecSchema.safeParse({
      cli: "pi",
      cli_model: "some-model",
      supports: BASE_SUPPORTS,
      auth_hint: "some hint",
    });
    expect(result.success).toBe(false);
  });

  it("accepts all canonical vendor values", () => {
    for (const vendor of [
      "claude",
      "codex",
      "cursor",
      "antigravity",
      "qwen",
      "kiro",
      "opencode",
      "kilo",
    ] as const) {
      const result = ModelSpecSchema.safeParse({
        cli: vendor,
        cli_model: "test-model",
        supports: BASE_SUPPORTS,
        auth_hint: "test hint",
      });
      expect(result.success, `cli:"${vendor}" should be accepted`).toBe(true);
    }
  });
});

describe("ModelSpecSchema — BUILT_IN_MODELS regression", () => {
  it("all BUILT_IN_MODELS entries parse without error", () => {
    const entries = [...BUILT_IN_MODELS];
    expect(entries.length).toBeGreaterThan(0);
    const invalid = entries.flatMap(([slug, spec]) => {
      const result = ModelSpecSchema.safeParse(spec);
      return result.success
        ? []
        : [`${slug}: ${JSON.stringify((result as { error: unknown }).error)}`];
    });
    expect(invalid, "BUILT_IN_MODELS entries that do not parse").toEqual([]);
  });

  it("no BUILT_IN_MODELS entry uses cli:'opencode' (guardrail: no hardcoded opencode specs)", () => {
    const entries = [...BUILT_IN_MODELS];
    expect(entries.length).toBeGreaterThan(0);
    expect(
      entries
        .filter(([, spec]) => spec.cli === "opencode")
        .map(([slug]) => slug),
      'BUILT_IN_MODELS entries that hardcode cli:"opencode"',
    ).toEqual([]);
  });

  it("no BUILT_IN_MODELS entry uses cli:'kilo' (kilo slugs come from `kilo models`)", () => {
    const entries = [...BUILT_IN_MODELS];
    expect(entries.length).toBeGreaterThan(0);
    expect(
      entries.filter(([, spec]) => spec.cli === "kilo").map(([slug]) => slug),
      'BUILT_IN_MODELS entries that hardcode cli:"kilo"',
    ).toEqual([]);
  });
});
