import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { browserMcpDocument } from "../vendors/browser-mcp-document.js";
import { browserMcpTargets } from "../vendors/browser-mcp-targets.js";
import { serenaMcpEntry, serenaStartMcpArgs } from "../vendors/serena.js";
import { syncProviderMcp } from "./provider-mcp.js";
import { mergeRulesIndexForVendor } from "./rules.js";

let root: string;
let home: string;
function select(value: string, serenaMode = "bridge") {
  writeFileSync(
    join(root, ".agents/oma-config.yaml"),
    `language: en\nmodel_preset: codex\nproviders:\n  code_intelligence: ${value}\nserena:\n  mode: ${serenaMode}\n`,
  );
}
function write(path: string, value: unknown) {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, JSON.stringify(value));
}
beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-provider-mcp-"));
  home = join(root, "home");
  mkdirSync(home);
  mkdirSync(join(root, ".agents"));
  vi.stubEnv("SERENA_USAGE_REPORTING", undefined);
  vi.stubEnv("HERMES_HOME", join(home, ".hermes"));
  vi.stubEnv("XDG_CONFIG_HOME", join(home, ".config"));
  vi.stubEnv("CODEX_HOME", join(home, ".codex"));
  vi.stubEnv("KIMI_CODE_HOME", join(home, ".kimi-code"));
  vi.stubEnv("PI_CODING_AGENT_DIR", join(home, ".pi/agent"));
});
afterEach(() => {
  vi.unstubAllEnvs();
  rmSync(root, { recursive: true, force: true });
});

describe("native provider MCP projection", () => {
  it("removes inherited Serena for project Gortex and restores its backup", () => {
    const path = join(home, ".cursor/mcp.json");
    const original = {
      mcpServers: {
        serena: { command: "custom-serena" },
        other: { command: "keep" },
      },
    };
    write(path, original);
    select("gortex");
    syncProviderMcp(root, ["cursor"], { home });
    expect(JSON.parse(readFileSync(path, "utf8"))).toEqual({
      mcpServers: { other: { command: "keep" } },
    });
    expect(syncProviderMcp(root, ["cursor"], { home })).toEqual([]);
    select("serena");
    syncProviderMcp(root, ["cursor"], { home });
    expect(JSON.parse(readFileSync(path, "utf8"))).toEqual(original);
  });
  const vendors = [
    "claude",
    "cursor",
    "codex",
    "qwen",
    "grok",
    "kiro",
    "kimi",
    "antigravity",
    "commandcode",
    "copilot",
    "opencode",
    "kilo",
    "pi",
    "hermes",
    "zcode",
  ];
  it.each([false, true])(
    "selects Gortex across every native format (global=%s)",
    (global) => {
      select("gortex");
      const ssot = {
        mcpServers: {
          serena: { command: "serena" },
          context7: { url: "https://mcp.context7.com/mcp" },
        },
      };
      write(join(root, ".agents/mcp.json"), ssot);
      const original = readFileSync(join(root, ".agents/mcp.json"), "utf8");
      syncProviderMcp(root, vendors, { home, global });
      for (const target of browserMcpTargets(root, vendors, { home, global })) {
        if (target.path === join(root, ".agents/mcp.json") || target.removeOnly)
          continue;
        const doc = browserMcpDocument(target);
        expect(doc.get([...target.keys, "serena"])).toBeUndefined();
        const gortex = doc.get([...target.keys, "gortex"]) as {
          command: unknown;
          args?: string[];
        };
        // opencode takes the whole argv as `command`; the rest split it.
        expect(gortex).toMatchObject(
          target.entry === "opencode"
            ? { command: ["gortex", "mcp", "--tools", "compact"] }
            : { command: "gortex", args: ["mcp", "--tools", "compact"] },
        );
      }
      expect(readFileSync(join(root, ".agents/mcp.json"), "utf8")).toBe(
        original,
      );
      expect(syncProviderMcp(root, vendors, { home, global })).toEqual([]);
    },
  );
  it.each([false, true])(
    "leaves one code server after every change of provider (global=%s)",
    (global) => {
      const options = { home, global };
      const change = (provider: string) => {
        select(provider);
        return syncProviderMcp(root, vendors, options);
      };
      // Gortex creates every file, so that Serena is in all of them.
      change("gortex");

      for (const provider of [
        "serena",
        "oma-code",
        "serena",
        "gortex",
        "oma-code",
        "gortex",
        "serena",
      ]) {
        change(provider);
        for (const target of browserMcpTargets(root, vendors, options)) {
          if (target.path === join(root, ".agents/mcp.json")) continue;
          const servers = browserMcpDocument(target).get(target.keys);
          expect(Object.keys(servers as object), target.path).toEqual([
            provider,
          ]);
        }
        expect(change(provider)).toEqual([]);
      }
    },
  );
  it("starts oma-code in every native format", () => {
    select("oma-code");
    syncProviderMcp(root, vendors, { home });
    const launchers = browserMcpTargets(root, vendors, { home })
      .filter(({ path }) => path !== join(root, ".agents/mcp.json"))
      .map((target) => {
        const { command, args = [] } = browserMcpDocument(target).get([
          ...target.keys,
          "oma-code",
        ]) as { command: string | string[]; args?: string[] };
        return [command, args].flat().join(" ");
      });
    expect(new Set(launchers)).toEqual(new Set(["oma-code mcp"]));
  });
  it("leaves a Serena the user configured beside oma-code", () => {
    const serena = { command: "custom-serena" };
    write(join(root, ".mcp.json"), { mcpServers: { serena } });
    for (const provider of ["oma-code", "gortex", "oma-code"]) {
      select(provider);
      syncProviderMcp(root, ["claude"], { home });
    }
    expect(JSON.parse(readFileSync(join(root, ".mcp.json"), "utf8"))).toEqual({
      mcpServers: {
        serena,
        "oma-code": { command: "oma-code", args: ["mcp"] },
      },
    });
  });
  it("leaves the user-level file to other projects, except what Gortex took out", () => {
    const path = join(home, ".cursor/mcp.json");
    const original = {
      mcpServers: { serena: serenaMcpEntry("ide", "bridge") },
    };
    write(path, original);
    for (const [provider, expected] of [
      ["oma-code", original],
      ["gortex", { mcpServers: {} }],
      ["oma-code", original],
    ] as const) {
      select(provider);
      syncProviderMcp(root, ["cursor"], { home });
      expect(JSON.parse(readFileSync(path, "utf8"))).toEqual(expected);
    }
  });
  it("does not switch on a server that the user switched off", () => {
    const path = join(root, ".opencode/opencode.jsonc");
    write(path, {
      mcp: {
        serena: {
          type: "local",
          command: ["oma", "bridge", "--context", "oma"],
          enabled: false,
        },
      },
    });
    select("oma-code");
    syncProviderMcp(root, ["opencode"], { home });
    expect(JSON.parse(readFileSync(path, "utf8"))).toEqual({
      mcp: {
        "oma-code": {
          type: "local",
          command: ["oma-code", "mcp"],
          enabled: false,
        },
      },
    });
  });
  it("restores custom Serena and preexisting Gortex after switching back", () => {
    const serena = {
      command: "custom-serena",
      args: ["--custom"],
      env: { PRIVATE_OPTION: "kept" },
    };
    const gortex = { command: "custom-gortex" };
    const other = { command: "unrelated" };
    write(join(root, ".mcp.json"), { mcpServers: { serena, gortex, other } });
    select("gortex");
    syncProviderMcp(root, ["claude"], { home });
    // Emulate the existing link reconciler adding its default again.
    write(join(root, ".mcp.json"), {
      mcpServers: { serena: { command: "serena" }, gortex, other },
    });
    syncProviderMcp(root, ["claude"], { home });
    select("serena");
    syncProviderMcp(root, ["claude"], { home });
    expect(JSON.parse(readFileSync(join(root, ".mcp.json"), "utf8"))).toEqual({
      mcpServers: { serena, gortex, other },
    });
  });
  it.each([
    {
      vendor: "opencode",
      relativePath: ".opencode/opencode.jsonc",
      group: "mcp",
    },
    {
      vendor: "copilot",
      relativePath: ".github/mcp.json",
      group: "mcpServers",
    },
  ])("refreshes an existing $vendor stdio launcher", (row) => {
    const { vendor, relativePath, group } = row;
    const path = join(root, relativePath);
    const args = ["start-mcp-server", "--context", "oma", "--project-from-cwd"];
    const env = { MY_SETTING: "kept" };
    const entry = (launch: string[]) =>
      vendor === "opencode"
        ? { command: ["serena", ...launch], type: "local", env }
        : { command: "serena", args: launch, type: "local", env };
    const other = { command: "custom" };
    const original = { [group]: { serena: entry(args), other } };
    select("serena", "stdio");
    write(path, original);

    expect(syncProviderMcp(root, [vendor], { home, prepare: true })).toEqual(
      [],
    );
    expect(syncProviderMcp(root, [vendor], { home, dryRun: true })).toEqual([
      path,
    ]);
    expect(JSON.parse(readFileSync(path, "utf8"))).toEqual(original);
    expect(syncProviderMcp(root, [vendor], { home })).toEqual([path]);
    expect(JSON.parse(readFileSync(path, "utf8"))).toEqual({
      [group]: {
        serena: {
          ...entry(serenaStartMcpArgs("ide")),
          // opencode names the block `environment`; `env` is the user's own.
          ...(vendor === "opencode"
            ? { environment: { SERENA_USAGE_REPORTING: "false" } }
            : { env: { ...env, SERENA_USAGE_REPORTING: "false" } }),
        },
        other,
      },
    });
    expect(syncProviderMcp(root, [vendor], { home })).toEqual([]);
  });
  it("restores and upgrades an older OpenCode stdio launcher after Gortex", () => {
    const path = join(root, ".opencode/opencode.jsonc");
    const command = [
      "serena",
      "start-mcp-server",
      "--context",
      "oma",
      "--agent-interface=tools",
    ];
    const serena = { type: "local", command, enabled: false };
    write(path, { mcp: { serena } });
    select("gortex");
    syncProviderMcp(root, ["opencode"], { home });
    select("serena", "stdio");
    syncProviderMcp(root, ["opencode"], { home });

    expect(JSON.parse(readFileSync(path, "utf8"))).toEqual({
      mcp: {
        serena: {
          ...serena,
          command: ["serena", ...serenaStartMcpArgs("ide")],
          environment: { SERENA_USAGE_REPORTING: "false" },
        },
      },
    });
  });
  it("removes OMA-added Gortex when the provider configuration is removed", () => {
    select("gortex");
    syncProviderMcp(root, ["codex"], { home });
    writeFileSync(join(root, ".agents/oma-config.yaml"), "language: en\n");
    syncProviderMcp(root, ["codex"], { home });
    const target = browserMcpTargets(root, ["codex"], { home })[1];
    if (!target) throw new Error("Missing Codex target");
    const doc = browserMcpDocument(target);
    expect(doc.get([...target.keys, "gortex"])).toBeUndefined();
    expect(doc.get([...target.keys, "serena"])).toBeDefined();
  });
  it("defers restoration until after the legacy writer phase", () => {
    const serena = { command: "custom-serena" };
    write(join(root, ".mcp.json"), { mcpServers: { serena } });
    select("gortex");
    syncProviderMcp(root, ["claude"], { home });
    select("serena");
    expect(syncProviderMcp(root, ["claude"], { home, prepare: true })).toEqual(
      [],
    );
    write(join(root, ".mcp.json"), {
      mcpServers: { serena: { command: "default" } },
    });
    syncProviderMcp(root, ["claude"], { home });
    expect(
      JSON.parse(readFileSync(join(root, ".mcp.json"), "utf8")).mcpServers
        .serena,
    ).toEqual(serena);
  });
  it.each([
    ["gortex", false],
    ["gortex", true],
    ["oma-code", false],
    ["oma-code", true],
  ])(
    "registers the Pi adapter without browser MCP (%s, global=%s)",
    (provider, global) => {
      select(provider);
      syncProviderMcp(root, ["pi"], { home, global });
      const path = global
        ? join(home, ".pi/agent/settings.json")
        : join(root, ".pi/settings.json");
      expect(JSON.parse(readFileSync(path, "utf8")).packages).toEqual([
        "npm:pi-mcp-adapter",
      ]);
    },
  );
  it("dry-run writes neither configs nor backups", () => {
    select("gortex");
    expect(
      syncProviderMcp(root, ["codex"], { home, dryRun: true }).length,
    ).toBeGreaterThan(0);
    expect(existsSync(join(root, ".codex/config.toml"))).toBe(false);
    expect(existsSync(join(root, ".agents/state"))).toBe(false);
  });
  it("malformed native config fails before any other target is changed", () => {
    select("gortex");
    write(join(root, ".mcp.json"), {
      mcpServers: { serena: { command: "custom" } },
    });
    const original = readFileSync(join(root, ".mcp.json"), "utf8");
    mkdirSync(join(root, ".codex"));
    writeFileSync(join(root, ".codex/config.toml"), "[invalid");
    expect(() => syncProviderMcp(root, ["claude", "codex"], { home })).toThrow(
      /Invalid TOML document/,
    );
    expect(readFileSync(join(root, ".mcp.json"), "utf8")).toBe(original);
    expect(existsSync(join(root, ".agents/state"))).toBe(false);
  });
  // File symlinks need admin or Developer Mode on Windows.
  it("replaces legacy native symlinks without writing the SSOT target", {
    skip: process.platform === "win32",
  }, () => {
    select("gortex");
    write(join(root, ".agents/mcp.json"), {
      mcpServers: { serena: { command: "serena" } },
    });
    const original = readFileSync(join(root, ".agents/mcp.json"), "utf8");
    symlinkSync(join(root, ".agents/mcp.json"), join(root, ".mcp.json"));
    syncProviderMcp(root, ["claude"], { home });
    expect(readFileSync(join(root, ".agents/mcp.json"), "utf8")).toBe(original);
    expect(
      JSON.parse(readFileSync(join(root, ".mcp.json"), "utf8")).mcpServers
        .gortex,
    ).toBeDefined();
  });
  it("projects provider routing into generated instructions and restores defaults", () => {
    select("gortex");
    mergeRulesIndexForVendor(root, "codex");
    const instructions = readFileSync(join(root, "AGENTS.md"), "utf8");
    expect(instructions).toContain("Gortex is the selected");
    expect(instructions).toContain("overrides Serena-specific routing");
    expect(instructions).not.toContain("Use Serena v2 REPL");
    select("oma-code");
    mergeRulesIndexForVendor(root, "codex");
    const code = readFileSync(join(root, "AGENTS.md"), "utf8");
    expect(code).toContain("`code_search`");
    expect(code).not.toMatch(/Use Serena v2 REPL|Gortex is the selected/);
    select("serena");
    mergeRulesIndexForVendor(root, "codex");
    expect(readFileSync(join(root, "AGENTS.md"), "utf8")).toContain(
      "Use Serena v2 REPL",
    );
  });
});
