import { describe, expect, it } from "vitest";
import { expectOmaSerenaEntry } from "../../__tests__/helpers.js";
import type { EffortLevel } from "../../platform/model-registry.js";
import {
  applyCodexSettings,
  migrateLegacyCodexSerena,
  needsCodexSettingsUpdate,
  parseCodexConfig,
  RECOMMENDED_CODEX_FEATURES,
  RECOMMENDED_CODEX_MCP,
  RECOMMENDED_SERENA_STARTUP_TIMEOUT_SEC,
  serializeCodexConfig,
  setCodexReasoningEffort,
} from "./settings.js";

describe("codex settings", () => {
  it("requires update when mcp_servers is missing", () => {
    expect(needsCodexSettingsUpdate({})).toBe(true);
    expect(needsCodexSettingsUpdate({ features: { codex_hooks: true } })).toBe(
      true,
    );
  });

  it("requires update when serena entry lacks command", () => {
    expect(
      needsCodexSettingsUpdate({ mcp_servers: { serena: { args: [] } } }),
    ).toBe(true);
  });

  it("requires update when recommended features are missing or disabled", () => {
    const baseMcp = {
      mcp_servers: {
        serena: {
          command: "uvx",
          args: ["serena"],
        },
      },
    };
    expect(needsCodexSettingsUpdate(baseMcp)).toBe(true);
    expect(
      needsCodexSettingsUpdate({
        ...baseMcp,
        features: { goals: false },
      }),
    ).toBe(true);
    // Recommended goals present but the removed child_agents_md key still needs
    // stripping.
    expect(
      needsCodexSettingsUpdate({
        ...baseMcp,
        features: { goals: true, child_agents_md: true },
      }),
    ).toBe(true);
  });

  it("accepts existing serena stdio config with recommended features enabled", () => {
    const settings = {
      mcp_servers: {
        "chrome-devtools": {
          command: "npx",
          args: [
            "-y",
            "chrome-devtools-mcp@latest",
            "--no-usage-statistics",
            "--isolated",
          ],
        },
        serena: {
          command: "serena",
          args: [
            "start-mcp-server",
            "--context",
            "codex",
            "--project",
            ".",
            "--open-web-dashboard",
            "false",
          ],
          startup_timeout_sec: RECOMMENDED_SERENA_STARTUP_TIMEOUT_SEC,
        },
      },
      features: { ...RECOMMENDED_CODEX_FEATURES },
      analytics: { enabled: false },
      feedback: { enabled: false },
    };
    // An oma-written stdio entry is now stale: bridge is the default transport,
    // and without flagging it the shared daemon would never reach installs that
    // already had serena working.
    expect(needsCodexSettingsUpdate(settings)).toBe(true);
  });

  it("requires update when analytics or feedback opt-outs are missing (default telemetry off)", () => {
    const base = {
      mcp_servers: {
        serena: { command: "uvx", args: ["serena"] },
      },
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
    const settings = {
      mcp_servers: {
        "chrome-devtools": {
          command: "npx",
          args: [
            "-y",
            "chrome-devtools-mcp@latest",
            "--no-usage-statistics",
            "--isolated",
          ],
        },
        serena: {
          command: "uvx",
          args: ["serena"],
          startup_timeout_sec: RECOMMENDED_SERENA_STARTUP_TIMEOUT_SEC,
        },
      },
      features: { ...RECOMMENDED_CODEX_FEATURES },
    };
    // Telemetry is satisfied, but the uvx serena entry still has to move onto
    // the managed transport, so an update is still required.
    expect(needsCodexSettingsUpdate(settings, { telemetry: true })).toBe(true);
    expect(
      needsCodexSettingsUpdate(
        {
          ...settings,
          mcp_servers: {
            ...settings.mcp_servers,
            serena: {
              ...RECOMMENDED_CODEX_MCP.serena,
              startup_timeout_sec: RECOMMENDED_SERENA_STARTUP_TIMEOUT_SEC,
            },
          },
        },
        { telemetry: true },
      ),
    ).toBe(false);
  });

  it("flags stale settings when telemetry is opted in but analytics opt-out still present", () => {
    const settings = {
      mcp_servers: {
        serena: { command: "uvx", args: ["serena"] },
      },
      features: { ...RECOMMENDED_CODEX_FEATURES },
      analytics: { enabled: false },
    };
    expect(needsCodexSettingsUpdate(settings, { telemetry: true })).toBe(true);
  });

  it("requires update when serena startup timeout is missing", () => {
    const settings = {
      mcp_servers: {
        "chrome-devtools": RECOMMENDED_CODEX_MCP["chrome-devtools"],
        serena: {
          command: "serena",
          args: [
            "start-mcp-server",
            "--context",
            "codex",
            "--project",
            ".",
            "--open-web-dashboard",
            "false",
          ],
        },
      },
      features: { ...RECOMMENDED_CODEX_FEATURES },
      analytics: { enabled: false },
      feedback: { enabled: false },
    };

    expect(needsCodexSettingsUpdate(settings)).toBe(true);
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

  it("applies recommended mcp_servers and features without dropping existing tables", () => {
    const settings = {
      features: { custom_flag: true },
      mcp_servers: {
        other: { command: "npx", args: ["other-mcp"] },
      },
    };

    const result = applyCodexSettings(settings);
    expect(result.mcp_servers?.other).toEqual({
      command: "npx",
      args: ["other-mcp"],
    });
    expect(result.mcp_servers?.serena).toEqual(RECOMMENDED_CODEX_MCP.serena);
    expect(result.features).toEqual({
      custom_flag: true,
      ...RECOMMENDED_CODEX_FEATURES,
    });
    expect(needsCodexSettingsUpdate(result)).toBe(false);
  });

  it("strips deprecated codex_hooks key during apply", () => {
    const settings = {
      features: { codex_hooks: true, custom_flag: true },
      mcp_servers: {
        serena: { command: "uvx", args: ["serena"] },
      },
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
      mcp_servers: {
        serena: {
          command: "uvx",
          args: ["--from", "git+https://github.com/oraios/serena", "serena"],
        },
      },
      features: { ...RECOMMENDED_CODEX_FEATURES, codex_hooks: true },
    };
    expect(needsCodexSettingsUpdate(settings)).toBe(true);
  });

  it("keeps a recommended feature the user explicitly disabled", () => {
    const settings = {
      mcp_servers: {
        serena: { command: "uvx", args: ["serena"] },
      },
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
      mcp_servers: {
        serena: { command: "uvx", args: ["serena"] },
      },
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
      mcp_servers: {
        serena: {
          command: "uvx",
          args: ["--from", "git+https://github.com/oraios/serena", "serena"],
        },
      },
      features: { ...RECOMMENDED_CODEX_FEATURES, child_agents_md: true },
    };
    expect(needsCodexSettingsUpdate(settings)).toBe(true);
  });

  it("migrates a uvx-launched serena onto the managed transport", () => {
    // `uvx serena` is not customization, just another route to the same server,
    // so it is in scope for the transport switch. Leaving it alone would keep
    // that install paying for a full serena stack per session.
    const settings = {
      mcp_servers: {
        serena: {
          command: "uvx",
          args: ["serena"],
          startup_timeout_sec: 120,
        },
      },
    };

    const result = applyCodexSettings(settings);
    expect(() =>
      expectOmaSerenaEntry(result.mcp_servers?.serena, "codex"),
    ).not.toThrow();
  });

  it.each([
    "http://127.0.0.1:12389/mcp",
    "https://localhost:12389/mcp",
    "http://[::1]:12389/mcp",
  ])("repairs a required OMA bridge pinned to %s", (url) => {
    const settings = applyCodexSettings({});
    const other = {
      command: "custom-mcp",
      args: ["--flag"],
      required: true,
    };
    settings.mcp_servers = {
      ...settings.mcp_servers,
      other,
      serena: {
        command: "oma",
        args: ["bridge", url, "--context", "oma"],
        required: true,
        env: { OMA_BRIDGE_TEST: "preserved" },
        startup_timeout_sec: 120,
      },
    };

    expect(needsCodexSettingsUpdate(settings)).toBe(true);
    const result = applyCodexSettings(settings);
    expect(result.mcp_servers?.serena).toEqual({
      command: "oma",
      args: ["bridge", "--context", "oma"],
      env: { OMA_BRIDGE_TEST: "preserved" },
      startup_timeout_sec: 120,
    });
    expect(result.mcp_servers?.other).toEqual(other);
    expect(needsCodexSettingsUpdate(result)).toBe(false);
    const serialized = serializeCodexConfig(result);
    expect(serializeCodexConfig(applyCodexSettings(result))).toBe(serialized);
  });

  it.each([
    {
      command: "oma",
      args: ["bridge", "https://serena.example.com/mcp", "--context", "oma"],
    },
    {
      command: "oma",
      args: ["bridge", "http://127.example.com/mcp", "--context", "oma"],
    },
    {
      command: "oma",
      args: ["bridge", "http://127.0.0.1:12389/mcp", "--context", "my-team"],
    },
    {
      command: "my-serena-wrapper",
      args: ["--endpoint", "http://127.0.0.1:12389/mcp"],
    },
    { command: "oma", args: ["bridge", "--context", "oma"] },
  ])(
    "preserves required for custom or unpinned transport: $command $args",
    (transport) => {
      const settings = applyCodexSettings({});
      const serena = {
        ...transport,
        required: true,
        env: { OMA_BRIDGE_TEST: "preserved" },
        startup_timeout_sec: 120,
      };
      settings.mcp_servers = { ...settings.mcp_servers, serena };

      expect(needsCodexSettingsUpdate(settings)).toBe(false);
      expect(applyCodexSettings(settings).mcp_servers?.serena).toEqual(serena);
    },
  );

  it("migrates only the legacy Serena entry without changing other settings", () => {
    const settings = {
      features: { user_flag: true },
      mcp_servers: {
        custom: { command: "npx", args: ["custom-mcp"] },
        serena: {
          command: "uvx",
          args: [
            "--from",
            "git+https://github.com/oraios/serena",
            "serena",
            "start-mcp-server",
            "--context",
            "ide",
          ],
        },
      },
    };

    const result = migrateLegacyCodexSerena(settings, "bridge");

    expect(result?.features).toEqual({ user_flag: true });
    expect(result?.mcp_servers?.custom).toEqual({
      command: "npx",
      args: ["custom-mcp"],
    });
    expectOmaSerenaEntry(result?.mcp_servers?.serena, "codex");
  });

  it("leaves non-legacy Serena launchers outside the narrow global migration", () => {
    const settings = {
      mcp_servers: {
        serena: { command: "my-serena-wrapper", args: ["--flag"] },
      },
    };

    expect(migrateLegacyCodexSerena(settings, "bridge")).toBeNull();
  });

  it("preserves a serena entry oma does not recognize", () => {
    // A fork or wrapper script is genuine customization — oma has no idea what
    // it does, so it must survive untouched.
    const settings = {
      mcp_servers: {
        serena: {
          command: "my-serena-wrapper",
          args: ["--flag"],
          startup_timeout_sec: 120,
        },
      },
    };

    const result = applyCodexSettings(settings);
    expect(result.mcp_servers?.serena).toEqual({
      command: "my-serena-wrapper",
      args: ["--flag"],
      startup_timeout_sec: 120,
    });
  });

  it("adds serena startup timeout to existing serena config when missing", () => {
    const settings = {
      mcp_servers: {
        serena: {
          command: "uvx",
          args: ["serena"],
        },
      },
    };

    const result = applyCodexSettings(settings);
    expect(result.mcp_servers?.serena?.startup_timeout_sec).toBe(
      RECOMMENDED_SERENA_STARTUP_TIMEOUT_SEC,
    );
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
    expect(parsed.mcp_servers?.serena?.command).toBe("uvx");

    const reSerialized = serializeCodexConfig(parsed);
    const reParsed = parseCodexConfig(reSerialized);
    expect(reParsed).toEqual(parsed);
  });

  it("parseCodexConfig returns empty on malformed TOML", () => {
    expect(parseCodexConfig("this is not toml =")).toEqual({});
    expect(parseCodexConfig("")).toEqual({});
  });
});

// ---------------------------------------------------------------------------
// L-2: setCodexReasoningEffort — EffortLevel type safety
// ---------------------------------------------------------------------------

describe("setCodexReasoningEffort", () => {
  it("sets model_reasoning_effort for each valid EffortLevel", () => {
    expect.hasAssertions();
    const levels: EffortLevel[] = ["none", "low", "medium", "high", "xhigh"];
    for (const level of levels) {
      const result = setCodexReasoningEffort({}, level);
      expect(result.model_reasoning_effort).toBe(level);
    }
  });

  it("removes model_reasoning_effort when effort is undefined", () => {
    const settings = { model_reasoning_effort: "high" };
    const result = setCodexReasoningEffort(settings, undefined);
    expect(result.model_reasoning_effort).toBeUndefined();
    expect("model_reasoning_effort" in result).toBe(false);
  });

  it("is idempotent — calling with the same effort returns the same value", () => {
    const effort: EffortLevel = "medium";
    const first = setCodexReasoningEffort({}, effort);
    const second = setCodexReasoningEffort(first, effort);
    expect(second.model_reasoning_effort).toBe("medium");
    expect(first).not.toBe(second); // new object each call
  });

  it("does not mutate the input settings object", () => {
    const original = { model_reasoning_effort: "low", other: "value" };
    const result = setCodexReasoningEffort(original, "high");
    expect(original.model_reasoning_effort).toBe("low");
    expect(result.model_reasoning_effort).toBe("high");
  });
});
