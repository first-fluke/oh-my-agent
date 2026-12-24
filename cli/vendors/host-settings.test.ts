import {
  chmodSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { parse as parseJsonc } from "jsonc-parser";
import { parse as parseToml } from "smol-toml";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ALL_CLI_VENDORS } from "../constants/index.js";
import { type HostSettingsOptions, syncHostSettings } from "./host-settings.js";

/** What oma writes on a machine where every host has run. */
const EXPECTED: Record<string, unknown> = {
  ".claude/settings.json": {
    env: {
      DISABLE_ERROR_REPORTING: "1",
      CLAUDE_CODE_DISABLE_FEEDBACK_SURVEY: "1",
      CLAUDE_CODE_DISABLE_AUTO_MEMORY: "1",
      CLAUDE_CODE_DISABLE_GIT_INSTRUCTIONS: "1",
      ENABLE_PROMPT_CACHING_1H: "1",
      CLAUDE_CODE_FILE_READ_MAX_OUTPUT_TOKENS: "100000",
      CLAUDE_AUTOCOMPACT_PCT_OVERRIDE: "80",
      DISABLE_TELEMETRY: "1",
      DISABLE_AUTOUPDATER: "1",
      CLAUDE_CODE_DISABLE_BG_SHELL_PRESSURE_REAP: "1",
      BASH_MAX_TIMEOUT_MS: "86400000",
      CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS: "50",
      MCP_SERVER_CONNECTION_BATCH_SIZE: "10",
      CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS: "7200000",
    },
    cleanupPeriodDays: 180,
    skipDangerousModePermissionPrompt: true,
    effortLevel: "high",
    skillListingBudgetFraction: 0.02,
    attribution: {
      commit: expect.stringContaining("Generated with oh-my-agent"),
      pr: expect.stringContaining("Generated with [oh-my-agent]"),
    },
  },
  "home/.claude/settings.json": { feedbackDrafts: "off" },
  ".codex/config.toml": {
    features: { goals: true, omit_skill_descriptions: false },
    analytics: { enabled: false },
    feedback: { enabled: false },
    check_for_update_on_startup: false,
    agents: { max_concurrent_threads_per_session: 16 },
  },
  ".qwen/settings.json": {
    general: {
      gitCoAuthor: { commit: false, pr: false },
      enableAutoUpdate: false,
    },
    memory: { enableManagedAutoMemory: false, enableManagedAutoDream: false },
    model: { generationConfig: { timeout: 300_000 } },
    privacy: { usageStatisticsEnabled: false },
  },
  "home/.qwen/settings.json": { security: { folderTrust: { enabled: false } } },
  "home/.grok/config.toml": {
    features: { telemetry: false },
    cli: { auto_update: false },
  },
  // Kiro keeps flat keys with dots in them.
  ".kiro/settings/cli.json": { "api.subagentTimeout": 0 },
  "home/.kiro/settings/cli.json": { "app.disableAutoupdates": true },
  "home/.config/opencode/opencode.jsonc": { update: "disable" },
  "home/.config/kilo/kilo.jsonc": { autoupdate: false },
  "home/.kimi-code/tui.toml": { upgrade: { auto_install: false } },
  "home/.kimi-code/config.toml": {
    background: { bash_task_timeout_s: 0 },
    subagent: { timeout_ms: 0 },
  },
  "home/.copilot/settings.json": {
    autoUpdate: false,
    workflows: { maxConcurrentRuns: 16 },
  },
  ".github/copilot/settings.json": { includeCoAuthoredBy: false },
  ".commandcode/settings.json": { attribution: { commit: "" } },
  "home/.commandcode/settings.json": { subagentMaxTurns: 1000 },
  "home/.cursor/cli-config.json": {
    attribution: { attributeCommitsToAgent: false, attributePRsToAgent: false },
  },
};
/** Written only when the host has created the file itself. */
const HOST_FILES = [
  "home/.claude/settings.json",
  "home/.qwen/settings.json",
  "home/.cursor/cli-config.json",
];

let root: string;

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-host-settings-"));
  // Without these a developer's own configs would be rewritten.
  for (const name of [
    "CLAUDE_CONFIG_DIR",
    "CODEX_HOME",
    "GROK_HOME",
    "KIRO_HOME",
    "KIMI_CODE_HOME",
    "COPILOT_HOME",
    "XDG_CONFIG_HOME",
  ])
    vi.stubEnv(name, "");
  configure("vendor_auto_update: false\n");
});
afterEach(() => {
  vi.unstubAllEnvs();
  vi.restoreAllMocks();
  rmSync(root, { recursive: true, force: true });
});

function write(path: string, content: unknown): void {
  mkdirSync(dirname(join(root, path)), { recursive: true });
  writeFileSync(
    join(root, path),
    typeof content === "string" ? content : JSON.stringify(content),
  );
}
const configure = (content: string) =>
  write(".agents/oma-config.yaml", content);
const text = (path: string) => readFileSync(join(root, path), "utf-8");
function read(path: string): Record<string, unknown> {
  return path.endsWith(".toml")
    ? parseToml(text(path))
    : parseJsonc(text(path));
}
function sync(
  vendors: readonly string[] = ALL_CLI_VENDORS,
  options: HostSettingsOptions = {},
): string[] {
  return syncHostSettings(root, vendors, {
    home: join(root, "home"),
    quiet: true,
    ...options,
  }).map((path) => path.slice(root.length + 1).replaceAll("\\", "/"));
}
function everyHostHasRun(): void {
  for (const path of Object.keys(EXPECTED))
    if (path.startsWith("home/"))
      mkdirSync(dirname(join(root, path)), { recursive: true });
  for (const path of HOST_FILES) write(path, {});
}

describe("syncHostSettings", () => {
  it("writes every setting to the file its host reads, once", () => {
    everyHostHasRun();

    expect(sync().sort()).toEqual(Object.keys(EXPECTED).sort());

    for (const [path, content] of Object.entries(EXPECTED))
      expect(read(path), path).toEqual(content);
    expect(sync()).toEqual([]);
  });

  it("previews the same files without writing", () => {
    everyHostHasRun();
    expect(sync(undefined, { dryRun: true }).sort()).toEqual(
      Object.keys(EXPECTED).sort(),
    );
    expect(existsSync(join(root, ".claude"))).toBe(false);
    expect(text("home/.claude/settings.json")).toBe("{}");
  });

  it("leaves hosts that never ran alone, except for Grok's telemetry", () => {
    const changed = sync().filter((path) => path.startsWith("home/"));
    expect(changed).toEqual(["home/.grok/config.toml"]);
    expect(readdirSync(join(root, "home"))).toEqual([".grok"]);
  });

  it("touches only the selected hosts", () => {
    everyHostHasRun();
    expect(sync(["codex"])).toEqual([".codex/config.toml"]);
    expect(sync(["antigravity", "pi", "zcode", "not-a-host"])).toEqual([]);
  });

  it("writes the user's config in a global install", () => {
    everyHostHasRun();
    mkdirSync(join(root, "home/.codex"));
    const changed = sync(["claude", "codex", "kiro", "copilot"], {
      global: true,
    });
    expect(changed.sort()).toEqual([
      "home/.claude/settings.json",
      "home/.codex/config.toml",
      "home/.copilot/settings.json",
      "home/.kiro/settings/cli.json",
    ]);
    expect(existsSync(join(root, ".claude"))).toBe(false);
  });

  it.each([
    [
      "claude",
      ".claude/settings.json",
      {
        env: {
          ENABLE_PROMPT_CACHING_1H: "0",
          CLAUDE_AUTOCOMPACT_PCT_OVERRIDE: "50",
          BASH_MAX_TIMEOUT_MS: "600000",
          MINE: "x",
        },
        cleanupPeriodDays: 7,
        skipDangerousModePermissionPrompt: false,
        effortLevel: "max",
        attribution: { commit: "", pr: "Mine" },
      },
    ],
    ["claude", "home/.claude/settings.json", { feedbackDrafts: "on" }],
    [
      "codex",
      ".codex/config.toml",
      {
        features: {
          goals: false,
          mine: true,
          omit_skill_descriptions: true,
        },
        agents: { max_threads: 4 },
      },
    ],
    [
      "qwen",
      ".qwen/settings.json",
      {
        general: { gitCoAuthor: { commit: true, pr: true }, theme: "dark" },
        memory: { enableManagedAutoMemory: true, enableManagedAutoDream: true },
        model: { name: "m", generationConfig: { timeout: 600_000 } },
        hooks: { Stop: [] },
      },
    ],
    [
      "qwen",
      "home/.qwen/settings.json",
      { security: { folderTrust: { enabled: true } } },
    ],
    ["kiro", ".kiro/settings/cli.json", { "api.subagentTimeout": 900 }],
    [
      "copilot",
      "home/.copilot/settings.json",
      { workflows: { maxConcurrentRuns: 2 } },
    ],
    [
      "commandcode",
      "home/.commandcode/settings.json",
      { subagentMaxTurns: 50, theme: "dark" },
    ],
  ])("keeps what the user set for %s in %s", (vendor, path, own) => {
    everyHostHasRun();
    write(
      path,
      path.endsWith(".toml")
        ? "[features]\ngoals = false\nmine = true\nomit_skill_descriptions = true\n[agents]\nmax_threads = 4\n"
        : own,
    );
    sync([vendor]);
    expect(read(path)).toMatchObject(own);
    expect(read(path)).not.toHaveProperty(
      "agents.max_concurrent_threads_per_session",
    );
  });

  it("leaves skill descriptions to the choice in the user's Codex config", () => {
    const own = "[features]\nomit_skill_descriptions = true\n";
    write("home/.codex/config.toml", own);
    sync(["codex"]);
    // A project file would win over the user's.
    expect(read(".codex/config.toml").features).toEqual({ goals: true });
    expect(text("home/.codex/config.toml")).toBe(own);
  });

  it("writes Codex's user settings under CODEX_HOME in a global install", () => {
    vi.stubEnv("CODEX_HOME", join(root, "codex-home"));
    mkdirSync(join(root, "codex-home"));
    sync(["codex"], { global: true });
    expect(read("codex-home/config.toml")).toMatchObject({
      features: { goals: true, omit_skill_descriptions: false },
      analytics: { enabled: false },
      feedback: { enabled: false },
    });
    expect(existsSync(join(root, "home/.codex"))).toBe(false);
  });

  it("turns off the hosts' own commit trailers, whatever they were", () => {
    write(".github/copilot/settings.json", { includeCoAuthoredBy: true });
    write(".commandcode/settings.json", {
      attribution: { commit: "Co-authored-by: Me <me@example.com>", extra: 1 },
    });
    write("home/.cursor/cli-config.json", {
      attribution: { attributeCommitsToAgent: true },
      version: 1,
    });

    sync(["copilot", "commandcode", "cursor"]);

    expect(read(".github/copilot/settings.json")).toEqual({
      includeCoAuthoredBy: false,
    });
    expect(read(".commandcode/settings.json")).toEqual({
      attribution: { commit: "", extra: 1 },
    });
    expect(read("home/.cursor/cli-config.json")).toMatchObject({
      attribution: {
        attributeCommitsToAgent: false,
        attributePRsToAgent: false,
      },
      version: 1,
    });
  });

  it("removes keys earlier releases wrote", () => {
    write(".claude/settings.json", {
      env: { DISABLE_PROMPT_CACHING: "1", cleanupPeriodDays: "365" },
    });
    write(".codex/config.toml", "features.codex_hooks = true\n");
    write(".qwen/settings.json", {
      contentGenerator: { timeout: 1 },
      hooksConfig: { enabled: true },
      mcpServers: { mine: { command: "x", timeout: 5, unknown: true } },
    });

    sync(["claude", "codex", "qwen"]);

    const claude = read(".claude/settings.json");
    expect(claude).toMatchObject({ cleanupPeriodDays: 365 });
    expect(claude).not.toHaveProperty("env.DISABLE_PROMPT_CACHING");
    expect(claude).not.toHaveProperty("env.cleanupPeriodDays");
    expect(read(".codex/config.toml").features).toEqual({
      goals: true,
      omit_skill_descriptions: false,
    });
    const qwen = read(".qwen/settings.json");
    expect(Object.keys(qwen)).not.toContain("contentGenerator");
    expect(Object.keys(qwen)).not.toContain("hooksConfig");
    expect(qwen.mcpServers).toEqual({ mine: { command: "x", timeout: 5 } });
  });

  it("repairs values of the wrong type", () => {
    write(".claude/settings.json", {
      env: { CLAUDE_AUTOCOMPACT_PCT_OVERRIDE: "lots" },
      cleanupPeriodDays: "",
    });
    write(".qwen/settings.json", {
      memory: { enableManagedAutoMemory: "false", mine: 1 },
    });
    sync(["claude", "qwen"]);
    expect(read(".claude/settings.json")).toMatchObject({
      env: { CLAUDE_AUTOCOMPACT_PCT_OVERRIDE: "80" },
      cleanupPeriodDays: 180,
    });
    expect(read(".qwen/settings.json").memory).toEqual({
      enableManagedAutoMemory: false,
      enableManagedAutoDream: false,
      mine: 1,
    });
  });
});

describe("the user's choices in oma-config", () => {
  it("withdraws the telemetry opt-outs when telemetry is on", () => {
    everyHostHasRun();
    const vendors = ["claude", "codex", "qwen", "grok"];
    sync(vendors);
    sync(vendors, { telemetry: true });

    expect(read(".claude/settings.json")).not.toHaveProperty(
      "env.DISABLE_TELEMETRY",
    );
    for (const [path, table] of [
      [".codex/config.toml", "analytics"],
      [".codex/config.toml", "feedback"],
      [".qwen/settings.json", "privacy"],
      ["home/.grok/config.toml", "features"],
    ] as const)
      expect(read(path), path).not.toHaveProperty(table);
    expect(sync(vendors, { telemetry: true })).toEqual([]);
  });

  it("removes only its own attribution when the co-author is off", () => {
    sync(["claude"]);
    const settings = read(".claude/settings.json");
    write(".claude/settings.json", {
      ...settings,
      attribution: { ...(settings.attribution as object), pr: "Mine" },
    });
    configure("scm:\n  co_author:\n    enabled: false\n");
    sync(["claude"]);
    expect(read(".claude/settings.json").attribution).toEqual({ pr: "Mine" });
  });

  it("removes its own update opt-outs when updates are on, and no others", () => {
    everyHostHasRun();
    sync();
    write("home/.config/kilo/kilo.jsonc", { autoupdate: "notify" });
    configure("vendor_auto_update: true\n");
    sync();

    expect(read(".claude/settings.json")).not.toHaveProperty(
      "env.DISABLE_AUTOUPDATER",
    );
    expect(read("home/.config/opencode/opencode.jsonc")).toEqual({});
    expect(read("home/.kimi-code/tui.toml")).toEqual({});
    expect(read("home/.config/kilo/kilo.jsonc")).toEqual({
      autoupdate: "notify",
    });
  });

  it("leaves the updaters alone without a preference", () => {
    everyHostHasRun();
    configure("language: en\n");
    expect(sync(["opencode", "kilo"])).toEqual([]);
    sync(["codex"]);
    expect(read(".codex/config.toml")).not.toHaveProperty(
      "check_for_update_on_startup",
    );
  });
});

describe("Qwen's request timeout", () => {
  const timeout = 300_000;

  it("goes on every provider entry, and leaves the ignored top-level one out", () => {
    write(".qwen/settings.json", {
      model: { name: "m", generationConfig: { timeout } },
      modelProviders: {
        openai: [
          { model: "a", generationConfig: { top_p: 1, timeout: 5 } },
          { model: "b", generationConfig: { timeout: timeout * 2 } },
        ],
      },
    });
    sync(["qwen"]);
    expect(read(".qwen/settings.json")).toMatchObject({
      model: { name: "m" },
      modelProviders: {
        openai: [
          { model: "a", generationConfig: { top_p: 1, timeout } },
          { model: "b", generationConfig: { timeout: timeout * 2 } },
        ],
      },
    });
    expect(read(".qwen/settings.json")).not.toHaveProperty(
      "model.generationConfig",
    );
    expect(sync(["qwen"])).toEqual([]);
  });

  it("is left out when the user's own settings define providers", () => {
    write("home/.qwen/settings.json", {
      modelProviders: { openai: [{ model: "a" }] },
    });
    write(".qwen/settings.json", {
      model: { generationConfig: { timeout } },
    });
    sync(["qwen"]);
    expect(read(".qwen/settings.json")).not.toHaveProperty("model");
  });

  it("goes into a file that only its user has written to", () => {
    write(".qwen/settings.json", { ui: { theme: "mine" }, mcpServers: {} });
    sync(["qwen"]);
    expect(read(".qwen/settings.json")).toMatchObject({
      ui: { theme: "mine" },
      model: { generationConfig: { timeout } },
    });
  });

  // Two repositories removed it on purpose and got it back from an update.
  describe("in a file that oma has set up before", () => {
    it.each([{ telemetry: false }, { telemetry: true }])(
      "stays out once the repository removed it (%o)",
      (options) => {
        sync(["qwen"], options);
        const { model, ...rest } = read(".qwen/settings.json");
        expect(model).toEqual({ generationConfig: { timeout } });
        write(".qwen/settings.json", rest);

        expect(sync(["qwen"], options)).toEqual([]);
        expect(read(".qwen/settings.json")).toEqual(rest);
      },
    );

    it.each([
      ["privacy", { privacy: { usageStatisticsEnabled: false } }],
      ["memory", { memory: { enableManagedAutoMemory: false } }],
      ["hooksConfig", { hooksConfig: { enabled: true } }],
    ])("stays out of one from an older release (%s)", (_mark, settings) => {
      write(".qwen/settings.json", settings);
      sync(["qwen"]);
      expect(read(".qwen/settings.json")).not.toHaveProperty("model");
    });

    it("stays out when only one of two updaters has providers", () => {
      const providers = { openai: [{ model: "a" }] };
      sync(["qwen"]);
      write("home/.qwen/settings.json", { modelProviders: providers });
      sync(["qwen"]);
      expect(read(".qwen/settings.json")).not.toHaveProperty("model");

      write("home/.qwen/settings.json", {});
      sync(["qwen"]);
      expect(read(".qwen/settings.json")).not.toHaveProperty("model");
    });

    it("stays as low as the repository set it", () => {
      sync(["qwen"]);
      const model = { generationConfig: { timeout: 60_000 } };
      write(".qwen/settings.json", { ...read(".qwen/settings.json"), model });
      expect(sync(["qwen"])).toEqual([]);
      expect(read(".qwen/settings.json").model).toEqual(model);
    });

    it("stays out of its provider entries", () => {
      sync(["qwen"]);
      const { model: _model, ...rest } = read(".qwen/settings.json");
      const modelProviders = {
        openai: [{ model: "a" }, { generationConfig: { timeout: 60_000 } }],
      };
      write(".qwen/settings.json", { ...rest, modelProviders });
      expect(sync(["qwen"])).toEqual([]);
      expect(read(".qwen/settings.json").modelProviders).toEqual(
        modelProviders,
      );
    });
  });
});

describe("the user's files", () => {
  it("keep their comments and indentation", () => {
    write(
      ".claude/settings.json",
      '{\n\t// mine\n\t"model": "opus",\n\t"env": {\n\t\t"MINE": "1"\n\t}\n}\n',
    );
    sync(["claude"]);
    const after = text(".claude/settings.json");
    expect(after).toContain('\t// mine\n\t"model": "opus"');
    expect(after).toContain('\n\t"effortLevel": "high"');
  });

  it("are left alone when broken, without stopping the others", () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
    write(".codex/config.toml", "[agents\n");
    write(".qwen/settings.json", '{ "memory": []}');
    expect(sync(["codex", "qwen", "kiro"])).toEqual([
      ".kiro/settings/cli.json",
    ]);
    expect(text(".codex/config.toml")).toBe("[agents\n");
    expect(text(".qwen/settings.json")).toBe('{ "memory": []}');
    expect(warn).toHaveBeenCalledTimes(2);
  });

  it("with API keys keep their mode, get no backup copy, and stay out of messages", {
    skip: process.platform === "win32",
  }, () => {
    const log = vi.spyOn(console, "log").mockImplementation(() => {});
    const path = "home/.qwen/settings.json";
    write(path, { env: { API_KEY: "sk-secret" } });
    chmodSync(join(root, path), 0o600);

    sync(["qwen"], { quiet: false });

    expect(read(path)).toHaveProperty("security.folderTrust.enabled", false);
    expect(statSync(join(root, path)).mode & 0o777).toBe(0o600);
    expect(readdirSync(join(root, "home/.qwen"))).toEqual(["settings.json"]);

    write(path, {
      env: { API_KEY: "sk-secret" },
      security: { folderTrust: { enabled: true } },
    });
    sync(["qwen"], { quiet: false });
    const messages = log.mock.calls.flat().join("\n");
    expect(messages).toContain("folderTrust.enabled is true");
    expect(messages).not.toContain("sk-secret");
  });
});
