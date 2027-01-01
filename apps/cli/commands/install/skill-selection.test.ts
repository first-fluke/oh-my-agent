import { describe, expect, it } from "vitest";
import { PRESETS } from "../../constants/index.js";
import { INSTALL_PRESETS } from "../../platform/install-presets.js";
import { resolvePresetSkills } from "./skill-selection.js";

describe("resolvePresetSkills", () => {
  it("leaves the existing project prompt and defaults in charge without a flag", () => {
    expect(resolvePresetSkills()).toBeUndefined();
  });

  it("selects the frontend preset's skills instead of the full registry", () => {
    const selected = resolvePresetSkills("frontend");
    expect(selected).toEqual(PRESETS.frontend);
    expect(selected).toContain("oma-frontend");
    expect(selected).not.toContain("oma-backend");
    const all = resolvePresetSkills("all");
    expect(all).toEqual(PRESETS.all);
    expect(selected?.length).toBeLessThan(all?.length ?? 0);
  });

  it.each(["engineer", "researcher", "marketing"] as const)(
    "resolves the %s role bundle from the install presets",
    (name) => {
      expect(resolvePresetSkills(name)).toEqual([
        ...INSTALL_PRESETS[name].skills,
      ]);
    },
  );

  it("keeps legacy skill presets distinct from the role bundles", () => {
    expect(resolvePresetSkills("research")).toEqual(PRESETS.research);
    expect(resolvePresetSkills("research")).not.toEqual(
      INSTALL_PRESETS.researcher.skills,
    );
  });

  it.each(["unknown-preset", "custom", "", "__proto__", "toString"])(
    "rejects unregistered preset %j",
    (preset) => {
      expect(() => resolvePresetSkills(preset)).toThrow("Unknown skill preset");
    },
  );

  it("returns an independent selection so callers cannot change the registry", () => {
    const registered = [...(PRESETS.frontend ?? [])];
    const selected = resolvePresetSkills("frontend");
    selected?.pop();
    expect(PRESETS.frontend).toEqual(registered);
    expect(resolvePresetSkills("frontend")).toEqual(registered);
  });
});
