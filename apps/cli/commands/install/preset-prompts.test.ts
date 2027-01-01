import { beforeEach, describe, expect, it, vi } from "vitest";
import {
  INSTALL_PRESET_NAMES,
  INSTALL_PRESETS,
} from "../../platform/install-presets.js";
import { promptPresetSkills } from "./prompts.js";

const prompts = vi.hoisted(() => ({
  confirm: vi.fn(),
  multiselect: vi.fn(),
  isCancel: vi.fn((value: unknown) => typeof value === "symbol"),
  cancel: vi.fn(),
}));
vi.mock("@clack/prompts", () => prompts);

describe("promptPresetSkills", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it.each(INSTALL_PRESET_NAMES)(
    "uses the %s bundle without prompting in non-interactive mode",
    async (name) => {
      expect(await promptPresetSkills(INSTALL_PRESETS[name], true)).toEqual(
        INSTALL_PRESETS[name].skills,
      );
      expect(prompts.confirm).not.toHaveBeenCalled();
      expect(prompts.multiselect).not.toHaveBeenCalled();
    },
  );

  it("keeps the preset skills when the user declines customization", async () => {
    prompts.confirm.mockResolvedValue(false);

    expect(await promptPresetSkills(INSTALL_PRESETS.engineer, false)).toEqual(
      INSTALL_PRESETS.engineer.skills,
    );
    expect(prompts.multiselect).not.toHaveBeenCalled();
  });

  it("lets the user override the bundle after choosing a preset", async () => {
    prompts.confirm.mockResolvedValue(true);
    prompts.multiselect.mockResolvedValue(["oma-frontend", "oma-docs"]);

    expect(await promptPresetSkills(INSTALL_PRESETS.engineer, false)).toEqual([
      "oma-frontend",
      "oma-docs",
    ]);
    expect(prompts.multiselect).toHaveBeenCalledWith(
      expect.objectContaining({
        initialValues: [...INSTALL_PRESETS.engineer.skills],
        required: false,
      }),
    );
  });

  it("returns an independent copy so callers cannot mutate the bundle", async () => {
    const selected = await promptPresetSkills(INSTALL_PRESETS.researcher, true);
    selected.pop();
    expect(INSTALL_PRESETS.researcher.skills).toContain(selected[0] ?? "");
    expect(INSTALL_PRESETS.researcher.skills.length).toBeGreaterThan(
      selected.length,
    );
  });
});
