import { describe, expect, it } from "vitest";
import { PRESETS } from "../constants/index.js";
import {
  assertInstallPresetIntegrity,
  INSTALL_PRESET_NAMES,
  INSTALL_PRESETS,
  isInstallPresetName,
  resolveInstallPresetName,
} from "./install-presets.js";

const LEGACY_SKILL_PRESETS = Object.keys(PRESETS).filter(
  (name) => !isInstallPresetName(name),
);

describe("INSTALL_PRESETS", () => {
  it("only references skills from the live catalogue", () => {
    expect(() => assertInstallPresetIntegrity()).not.toThrow();
  });

  it("defines every bundle as a non-empty subset of the registry", () => {
    const catalogue = new Set(PRESETS.all);
    expect(INSTALL_PRESET_NAMES.length).toBeGreaterThan(0);
    for (const name of INSTALL_PRESET_NAMES) {
      const skills = INSTALL_PRESETS[name].skills;
      expect(skills.length).toBeGreaterThan(0);
      expect(new Set(skills).size).toBe(skills.length);
      expect(skills.filter((skill) => !catalogue.has(skill))).toEqual([]);
    }
  });

  it("keeps `all` identical to today's default skill selection", () => {
    expect(INSTALL_PRESETS.all.skills).toEqual(PRESETS.all);
  });

  it("keeps each role bundle narrower than `all`", () => {
    const roles = INSTALL_PRESET_NAMES.filter((n) => n !== "all");
    expect(roles.length).toBeGreaterThan(0);
    expect(
      roles.filter(
        (name) =>
          INSTALL_PRESETS[name].skills.length >=
          INSTALL_PRESETS.all.skills.length,
      ),
    ).toEqual([]);
  });

  it("only uses axes that already have a reader", () => {
    expect(INSTALL_PRESET_NAMES.length).toBeGreaterThan(0);
    for (const name of INSTALL_PRESET_NAMES) {
      const preset = INSTALL_PRESETS[name];
      expect(["serena", "gortex"]).toContain(preset.codeIntelligence);
      expect(
        preset.devToolsBrowsers === "default" ||
          Array.isArray(preset.devToolsBrowsers),
      ).toBe(true);
      expect(typeof preset.withNewSkills).toBe("boolean");
    }
  });
});

describe("isInstallPresetName", () => {
  it.each(INSTALL_PRESET_NAMES)("accepts the %s bundle", (name) => {
    expect(isInstallPresetName(name)).toBe(true);
  });

  it.each([...LEGACY_SKILL_PRESETS, "unknown", "", "__proto__", "toString"])(
    "rejects the non-bundle value %j",
    (value) => {
      expect(isInstallPresetName(value)).toBe(false);
    },
  );

  it("rejects non-string values", () => {
    expect(isInstallPresetName(undefined)).toBe(false);
    expect(isInstallPresetName(null)).toBe(false);
    expect(isInstallPresetName(42)).toBe(false);
  });
});

describe("resolveInstallPresetName", () => {
  it("prefers an explicit bundle over the persisted value", () => {
    expect(resolveInstallPresetName("marketing", "engineer")).toBe("marketing");
  });

  it("falls back to the persisted bundle when no flag is given", () => {
    expect(resolveInstallPresetName(undefined, "researcher")).toBe(
      "researcher",
    );
  });

  it("keeps legacy skill-only flags skill-only", () => {
    expect(resolveInstallPresetName("frontend", "engineer")).toBeUndefined();
  });

  it("ignores an unknown or absent persisted value", () => {
    expect(resolveInstallPresetName(undefined, "unknown")).toBeUndefined();
    expect(resolveInstallPresetName(undefined, null)).toBeUndefined();
    expect(resolveInstallPresetName(undefined, undefined)).toBeUndefined();
  });
});
