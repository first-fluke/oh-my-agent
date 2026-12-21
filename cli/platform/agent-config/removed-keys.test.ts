import { describe, expect, it } from "vitest";
import {
  findRemovedConfigKeys,
  REMOVED_CONFIG_KEYS,
  stripRemovedConfigKeys,
} from "./removed-keys.js";

describe("findRemovedConfigKeys", () => {
  it("names custom_presets and agents.orchestrator when present", () => {
    const found = findRemovedConfigKeys({
      model_preset: "claude",
      agents: { orchestrator: { model: "anthropic/claude-sonnet-5-5" } },
      custom_presets: { team: { extends: "claude" } },
    });

    expect(found.map((entry) => entry.key)).toEqual([
      "custom_presets",
      "agents.orchestrator",
    ]);
    for (const entry of found)
      expect(entry.replacement).toContain("agents.<id>");
  });

  it("reports a removed key whose value is null or empty", () => {
    // `custom_presets:` with nothing under it parses to null; it is still a
    // line the user can delete.
    expect(
      findRemovedConfigKeys({ custom_presets: null }).map((e) => e.key),
    ).toEqual(["custom_presets"]);
  });

  it("finds nothing in a current config or a non-object value", () => {
    expect(
      findRemovedConfigKeys({
        model_preset: "auto",
        agents: { default: { cli: "codex" }, backend: { model: "a/b" } },
      }),
    ).toEqual([]);
    expect(findRemovedConfigKeys(null)).toEqual([]);
    expect(findRemovedConfigKeys("custom_presets")).toEqual([]);
    expect(findRemovedConfigKeys({ agents: ["orchestrator"] })).toEqual([]);
  });

  it("says what to use instead for every removed key", () => {
    expect(REMOVED_CONFIG_KEYS.length).toBeGreaterThan(0);
    expect(
      REMOVED_CONFIG_KEYS.filter((entry) => entry.replacement.length === 0),
    ).toEqual([]);
  });
});

describe("stripRemovedConfigKeys", () => {
  it("drops the removed keys and keeps everything else", () => {
    const config = {
      model_preset: "claude",
      agents: {
        orchestrator: { model: "anthropic/claude-sonnet-5-5" },
        backend: { model: "openai/gpt-6.1-terra" },
      },
      custom_presets: { team: { extends: "claude" } },
      session: { quota_cap: { spawn_count: 3 } },
    };

    expect(stripRemovedConfigKeys(config)).toEqual({
      model_preset: "claude",
      agents: { backend: { model: "openai/gpt-6.1-terra" } },
      session: { quota_cap: { spawn_count: 3 } },
    });
  });

  it("leaves the caller's object as it was read", () => {
    const config = {
      agents: { orchestrator: { model: "a/b" } },
      custom_presets: {},
    };

    stripRemovedConfigKeys(config);

    expect(config.agents.orchestrator).toEqual({ model: "a/b" });
    expect(config.custom_presets).toEqual({});
  });

  it("returns the same object when nothing was removed", () => {
    const config = { model_preset: "auto" };

    expect(stripRemovedConfigKeys(config)).toBe(config);
  });
});
