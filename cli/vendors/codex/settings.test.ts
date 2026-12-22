import { describe, expect, it } from "vitest";
import {
  applyCodexSettings,
  needsCodexSettingsUpdate,
  parseCodexConfig,
  RECOMMENDED_CODEX_FEATURES,
  serializeCodexConfig,
} from "./settings.js";

describe("codex settings", () => {
  it("requires update when recommended features are missing or deprecated ones remain", () => {
    const optOut = {
      analytics: { enabled: false },
      feedback: { enabled: false },
    };
    expect(needsCodexSettingsUpdate(optOut)).toBe(true);
    expect(
      needsCodexSettingsUpdate({ ...optOut, features: { goals: false } }),
    ).toBe(false);
    expect(
      needsCodexSettingsUpdate({
        ...optOut,
        features: { goals: true, child_agents_md: true },
      }),
    ).toBe(true);
  });

  it("requires update when analytics or feedback opt-outs are missing (default telemetry off)", () => {
    const base = {
      features: { ...RECOMMENDED_CODEX_FEATURES },
    };
    expect(needsCodexSettingsUpdate(base)).toBe(true);
    expect(
      needsCodexSettingsUpdate({
        ...base,
        analytics: { enabled: false },
      }),
    ).toBe(true);
  });

  it("accepts settings without analytics/feedback when telemetry is opted in", () => {
    const settings = { features: { ...RECOMMENDED_CODEX_FEATURES } };
    expect(needsCodexSettingsUpdate(settings, { telemetry: true })).toBe(false);
  });

  it("flags stale settings when telemetry is opted in but analytics opt-out still present", () => {
    const settings = {
      features: { ...RECOMMENDED_CODEX_FEATURES },
      analytics: { enabled: false },
    };
    expect(needsCodexSettingsUpdate(settings, { telemetry: true })).toBe(true);
  });

  it("applies analytics.enabled=false and feedback.enabled=false by default", () => {
    const result = applyCodexSettings({});
    expect(result.analytics).toEqual({ enabled: false });
    expect(result.feedback).toEqual({ enabled: false });
  });

  it("strips analytics/feedback opt-out tables when telemetry is opted in", () => {
    const result = applyCodexSettings(
      {
        analytics: { enabled: false },
        feedback: { enabled: false },
      },
      { telemetry: true },
    );
    expect(result.analytics).toBeUndefined();
    expect(result.feedback).toBeUndefined();
  });

  it("applies recommended features without dropping existing tables", () => {
    const settings = {
      features: { custom_flag: true },
      mcp_servers: {
        other: { command: "npx", args: ["other-mcp"] },
      },
    };

    const result = applyCodexSettings(settings);
    expect(result.mcp_servers).toEqual({
      other: { command: "npx", args: ["other-mcp"] },
    });
    expect(result.features).toEqual({
      custom_flag: true,
      ...RECOMMENDED_CODEX_FEATURES,
    });
    expect(needsCodexSettingsUpdate(result)).toBe(false);
  });

  it("strips deprecated codex_hooks key during apply", () => {
    const settings = {
      features: { codex_hooks: true, custom_flag: true },
    };

    const result = applyCodexSettings(settings);
    expect(result.features).toEqual({
      custom_flag: true,
      ...RECOMMENDED_CODEX_FEATURES,
    });
    expect(result.features?.codex_hooks).toBeUndefined();
    expect(needsCodexSettingsUpdate(result)).toBe(false);
  });

  it("requires update when deprecated codex_hooks key is present", () => {
    const settings = {
      features: { ...RECOMMENDED_CODEX_FEATURES, codex_hooks: true },
    };
    expect(needsCodexSettingsUpdate(settings)).toBe(true);
  });

  it("keeps a recommended feature the user explicitly disabled", () => {
    const settings = {
      features: { goals: false, custom_flag: true },
    };

    const result = applyCodexSettings(settings);
    expect(result.features).toEqual({
      goals: false,
      custom_flag: true,
    });
  });

  it("enables a recommended feature only when it is absent", () => {
    const result = applyCodexSettings({ features: { custom_flag: true } });
    expect(result.features).toEqual({ goals: true, custom_flag: true });
    // An explicit false is not a pending update — no perpetual rewrite.
    expect(
      needsCodexSettingsUpdate(
        applyCodexSettings({ features: { goals: false } }),
      ),
    ).toBe(false);
  });

  it("strips removed child_agents_md key during apply", () => {
    const settings = {
      features: { child_agents_md: true, custom_flag: true },
    };

    const result = applyCodexSettings(settings);
    expect(result.features).toEqual({
      custom_flag: true,
      ...RECOMMENDED_CODEX_FEATURES,
    });
    expect(result.features?.child_agents_md).toBeUndefined();
    expect(needsCodexSettingsUpdate(result)).toBe(false);
  });

  it("requires update when removed child_agents_md key is present", () => {
    const settings = {
      features: { ...RECOMMENDED_CODEX_FEATURES, child_agents_md: true },
    };
    expect(needsCodexSettingsUpdate(settings)).toBe(true);
  });

  it("round-trips TOML via parse and serialize", () => {
    const source = `
[features]
codex_hooks = true

[mcp_servers.serena]
command = "uvx"
args = ["--from", "serena", "start"]
`;
    const parsed = parseCodexConfig(source);
    expect(parsed.features).toEqual({ codex_hooks: true });
    expect(parsed).toHaveProperty("mcp_servers.serena.command", "uvx");

    const reSerialized = serializeCodexConfig(parsed);
    const reParsed = parseCodexConfig(reSerialized);
    expect(reParsed).toEqual(parsed);
  });

  it("parseCodexConfig returns empty on malformed TOML", () => {
    expect(parseCodexConfig("this is not toml =")).toEqual({});
    expect(parseCodexConfig("")).toEqual({});
  });
});
