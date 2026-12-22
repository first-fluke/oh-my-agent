import { describe, expect, it } from "vitest";
import {
  applyQwenSettings,
  needsQwenSettingsUpdate,
  QWEN_REQUEST_TIMEOUT_MS,
  sanitizeQwenSettings,
} from "./settings.js";

/**
 * Fixtures that must read as "already up to date" include the recommended
 * model timeout and memory default, so update detection isolates the setting
 * under test.
 */
const RECOMMENDED_DEFAULTS = {
  model: { generationConfig: { timeout: QWEN_REQUEST_TIMEOUT_MS } },
  memory: {
    enableManagedAutoMemory: false,
    enableManagedAutoDream: false,
  },
  general: { gitCoAuthor: { commit: false, pr: false } },
} as const;

describe("qwen settings", () => {
  it("disables automatic memory saving and dream consolidation on a fresh install", () => {
    const result = applyQwenSettings({});
    expect(result.memory).toEqual({
      enableManagedAutoMemory: false,
      enableManagedAutoDream: false,
    });
    expect(needsQwenSettingsUpdate(result)).toBe(false);
  });

  it.each([undefined, "false", null])(
    "repairs automatic memory saving in existing settings: %j",
    (enableManagedAutoMemory) => {
      const current = applyQwenSettings({});
      const settings = {
        ...current,
        memory: {
          enableManagedAutoMemory,
          enableManagedAutoDream: true,
          enableAutoSkill: false,
          customSetting: "keep",
        },
      };
      const before = structuredClone(settings);

      expect(needsQwenSettingsUpdate(settings)).toBe(true);
      const result = applyQwenSettings(settings);
      expect(result.memory).toEqual({
        ...before.memory,
        enableManagedAutoMemory: false,
      });
      expect(settings).toEqual(before);
      expect(needsQwenSettingsUpdate(result)).toBe(false);
      expect(applyQwenSettings(result)).toEqual(result);
    },
  );

  it.each([true, false])(
    "preserves an explicit automatic memory preference: %s",
    (enableManagedAutoMemory) => {
      const settings = applyQwenSettings({
        memory: { enableManagedAutoMemory, enableManagedAutoDream: false },
      });
      expect(settings.memory).toEqual({
        enableManagedAutoMemory,
        enableManagedAutoDream: false,
      });
      expect(needsQwenSettingsUpdate(settings)).toBe(false);
      expect(applyQwenSettings(settings)).toEqual(settings);
    },
  );

  it("detects the missing memory block in an otherwise current install", () => {
    const settings = applyQwenSettings({});
    delete settings.memory;

    expect(needsQwenSettingsUpdate(settings)).toBe(true);
    const result = applyQwenSettings(settings);
    expect(result.memory).toEqual({
      enableManagedAutoMemory: false,
      enableManagedAutoDream: false,
    });
    expect(needsQwenSettingsUpdate(result)).toBe(false);
  });

  it("repairs a missing dream flag without dropping other memory keys", () => {
    const settings = applyQwenSettings({});
    settings.memory = {
      enableManagedAutoMemory: false,
      enableAutoSkill: false,
      customSetting: "keep",
    };

    expect(needsQwenSettingsUpdate(settings)).toBe(true);
    const result = applyQwenSettings(settings);
    expect(result.memory).toEqual({
      enableManagedAutoMemory: false,
      enableManagedAutoDream: false,
      enableAutoSkill: false,
      customSetting: "keep",
    });
    expect(needsQwenSettingsUpdate(result)).toBe(false);
  });

  it("disables Qwen's fixed commit and PR co-author on a fresh install", () => {
    const result = applyQwenSettings({});
    expect(result.general).toEqual({
      gitCoAuthor: { commit: false, pr: false },
    });
    expect(needsQwenSettingsUpdate(result)).toBe(false);
  });

  it.each([true, false])(
    "preserves an explicit git co-author preference: %s",
    (commit) => {
      const settings = applyQwenSettings({
        general: { gitCoAuthor: { commit, pr: false }, theme: "dark" },
      });
      expect(settings.general).toEqual({
        gitCoAuthor: { commit, pr: false },
        theme: "dark",
      });
      expect(needsQwenSettingsUpdate(settings)).toBe(false);
      expect(applyQwenSettings(settings)).toEqual(settings);
    },
  );

  it("repairs a missing commit boolean without dropping other keys", () => {
    const settings = applyQwenSettings({});
    settings.general = { theme: "dark", gitCoAuthor: { pr: false } };
    const before = structuredClone(settings);

    expect(needsQwenSettingsUpdate(settings)).toBe(true);
    const result = applyQwenSettings(settings);
    expect(result.general).toEqual({
      theme: "dark",
      gitCoAuthor: { pr: false, commit: false },
    });
    expect(settings).toEqual(before);
    expect(needsQwenSettingsUpdate(result)).toBe(false);
  });

  it("repairs a missing PR boolean without changing an explicit commit flag", () => {
    const settings = applyQwenSettings({});
    settings.general = { gitCoAuthor: { commit: true } };

    expect(needsQwenSettingsUpdate(settings)).toBe(true);
    const result = applyQwenSettings(settings);
    expect(result.general).toEqual({
      gitCoAuthor: { commit: true, pr: false },
    });
    expect(needsQwenSettingsUpdate(result)).toBe(false);
  });

  it("requires update when privacy.usageStatisticsEnabled is not set to false (default telemetry off)", () => {
    expect(needsQwenSettingsUpdate({ ...RECOMMENDED_DEFAULTS })).toBe(true);
  });

  it("accepts missing privacy.usageStatisticsEnabled when telemetry is opted in", () => {
    const settings = { ...RECOMMENDED_DEFAULTS };
    expect(needsQwenSettingsUpdate(settings, { telemetry: true })).toBe(false);
  });

  it("applies privacy.usageStatisticsEnabled=false by default", () => {
    const result = applyQwenSettings({});
    expect(result.privacy).toEqual({ usageStatisticsEnabled: false });
  });

  it("strips privacy.usageStatisticsEnabled when telemetry is opted in", () => {
    const result = applyQwenSettings(
      { privacy: { usageStatisticsEnabled: false } },
      { telemetry: true },
    );
    expect(result.privacy).toBeUndefined();
  });

  it("applies recommended settings without dropping existing keys", () => {
    const settings = {
      hooks: { UserPromptSubmit: [] },
      mcpServers: {
        other: { url: "http://localhost:3000/mcp" },
      },
    };

    const result = applyQwenSettings(settings);
    expect(result.mcpServers).toEqual({
      other: { url: "http://localhost:3000/mcp" },
    });
    expect(result.hooks).toEqual({ UserPromptSubmit: [] });
    expect(needsQwenSettingsUpdate(result)).toBe(false);
  });

  it("strips unknown MCP server keys", () => {
    const settings = {
      mcpServers: {
        serena: {
          command: "uvx",
          args: ["serena"],
          unknown_key: true,
        },
      },
    };

    const result = sanitizeQwenSettings(settings);
    expect(result.mcpServers?.serena).toEqual({
      command: "uvx",
      args: ["serena"],
    });
  });
});

describe("T2.9 rename regression — applyQwenSettings", () => {
  it("produces byte-identical output for a minimal empty fixture (applyQwenSettings)", () => {
    // Locks output for the targetDir → installRoot rename (plan T2.9).
    const result = applyQwenSettings({});

    const expected = {
      ...RECOMMENDED_DEFAULTS,
      privacy: { usageStatisticsEnabled: false },
    } as const;

    expect(result).toEqual(expected);
  });

  it("needsQwenSettingsUpdate returns false for the recommended-state fixture (needsQwenSettingsUpdate)", () => {
    // Locks output for the targetDir → installRoot rename (plan T2.9).
    const upToDate = {
      privacy: { usageStatisticsEnabled: false },
      ...RECOMMENDED_DEFAULTS,
    } as const;

    expect(needsQwenSettingsUpdate(upToDate)).toBe(false);
  });
});

describe("qwen model request timeout", () => {
  /** Recommended-state fixture minus the model/timeout slot under test. */
  const baseline = () => ({
    privacy: { usageStatisticsEnabled: false },
    memory: {
      enableManagedAutoMemory: false,
      enableManagedAutoDream: false,
    },
    general: { gitCoAuthor: { commit: false, pr: false } },
  });

  it("pins the timeout on model.generationConfig when modelProviders is absent", () => {
    const result = applyQwenSettings({});
    expect(result.model?.generationConfig?.timeout).toBe(
      QWEN_REQUEST_TIMEOUT_MS,
    );
  });

  it("preserves sibling model and generationConfig keys while pinning", () => {
    const result = applyQwenSettings({
      model: {
        name: "qwen3-coder-plus",
        generationConfig: { temperature: 0.2 },
      },
    });
    expect(result.model).toEqual({
      name: "qwen3-coder-plus",
      generationConfig: {
        temperature: 0.2,
        timeout: QWEN_REQUEST_TIMEOUT_MS,
      },
    });
  });

  it("requires update when the timeout is missing or stale", () => {
    expect(needsQwenSettingsUpdate(baseline())).toBe(true);
    expect(
      needsQwenSettingsUpdate({
        ...baseline(),
        model: { generationConfig: { timeout: 60_000 } },
      }),
    ).toBe(true);
  });

  it("keeps a user's higher timeout (the pin is a floor, never lowered)", () => {
    const higher = QWEN_REQUEST_TIMEOUT_MS * 2;
    const settings = {
      ...baseline(),
      model: { generationConfig: { timeout: higher } },
    };
    expect(needsQwenSettingsUpdate(settings)).toBe(false);
    expect(applyQwenSettings(settings).model?.generationConfig?.timeout).toBe(
      higher,
    );

    const providers = applyQwenSettings({
      modelProviders: {
        openai: [{ model: "a", generationConfig: { timeout: higher } }],
      },
    });
    expect(providers.modelProviders).toEqual({
      openai: [{ model: "a", generationConfig: { timeout: higher } }],
    });
  });

  it("pins the timeout on every modelProviders entry instead", () => {
    const result = applyQwenSettings({
      modelProviders: {
        openai: [
          { model: "a" },
          { model: "b", generationConfig: { top_p: 1 } },
        ],
      },
    });
    expect(result.modelProviders).toEqual({
      openai: [
        { model: "a", generationConfig: { timeout: QWEN_REQUEST_TIMEOUT_MS } },
        {
          model: "b",
          generationConfig: { top_p: 1, timeout: QWEN_REQUEST_TIMEOUT_MS },
        },
      ],
    });
  });

  it("clears the top-level timeout once modelProviders owns it", () => {
    // Both slots set at once is the migration case: modelProviders wins, so
    // the stale top-level copy must go or the two can silently disagree.
    const result = applyQwenSettings({
      model: { generationConfig: { timeout: 60_000, temperature: 0.2 } },
      modelProviders: { openai: [{ model: "a" }] },
    });
    expect(result.model?.generationConfig).toEqual({ temperature: 0.2 });
    expect(needsQwenSettingsUpdate(result)).toBe(false);
  });

  it("requires update when a modelProviders entry has a stale timeout", () => {
    expect(
      needsQwenSettingsUpdate({
        ...baseline(),
        modelProviders: {
          openai: [{ model: "a", generationConfig: { timeout: 60_000 } }],
        },
      }),
    ).toBe(true);
  });

  it("drops a stale contentGenerator and reports it as needing update", () => {
    // Regression: the removal used to be unreachable because
    // needsQwenSettingsUpdate never reported the leftover key, so an
    // otherwise-current config kept contentGenerator forever.
    const stale = {
      ...baseline(),
      ...RECOMMENDED_DEFAULTS,
      contentGenerator: { apiKey: "legacy" },
    };
    expect(needsQwenSettingsUpdate(stale)).toBe(true);
    expect(applyQwenSettings(stale).contentGenerator).toBeUndefined();
  });

  it("drops the retired hooksConfig block and reports it as needing update", () => {
    // Qwen Code 0.25.x replaced hooksConfig with the top-level
    // disableAllHooks switch, so OMA no longer writes the old block.
    const stale = { ...baseline(), hooksConfig: { enabled: true } };
    expect(needsQwenSettingsUpdate(stale)).toBe(true);
    expect(applyQwenSettings(stale).hooksConfig).toBeUndefined();
  });

  it("leaves the top-level timeout unpinned when user-level modelProviders own it", () => {
    // Qwen Code seals user-level provider entries, so a project top-level
    // timeout is ignored for them and only prints a startup warning.
    const options = { userModelProviders: true };
    expect(needsQwenSettingsUpdate(baseline(), options)).toBe(false);

    const result = applyQwenSettings(baseline(), options);
    expect(result.model).toBeUndefined();
    expect(needsQwenSettingsUpdate(result, options)).toBe(false);
  });

  it("removes a stale top-level timeout when user-level modelProviders own it", () => {
    const options = { userModelProviders: true };
    const stale = {
      ...baseline(),
      model: {
        name: "qwen3-coder-plus",
        generationConfig: { timeout: QWEN_REQUEST_TIMEOUT_MS },
      },
    };
    expect(needsQwenSettingsUpdate(stale, options)).toBe(true);

    const result = applyQwenSettings(stale, options);
    expect(result.model).toEqual({ name: "qwen3-coder-plus" });
    expect(needsQwenSettingsUpdate(result, options)).toBe(false);
  });

  it("still pins project modelProviders entries when user-level ones exist", () => {
    const result = applyQwenSettings(
      { modelProviders: { openai: [{ model: "a" }] } },
      { userModelProviders: true },
    );
    expect(result.modelProviders).toEqual({
      openai: [
        { model: "a", generationConfig: { timeout: QWEN_REQUEST_TIMEOUT_MS } },
      ],
    });
  });

  it("is idempotent — a freshly applied config needs no further update", () => {
    expect(needsQwenSettingsUpdate(applyQwenSettings({}))).toBe(false);
    expect(
      needsQwenSettingsUpdate(
        applyQwenSettings({ modelProviders: { openai: [{ model: "a" }] } }),
      ),
    ).toBe(false);
  });
});
