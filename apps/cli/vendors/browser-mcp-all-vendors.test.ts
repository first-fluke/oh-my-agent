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
import { parse as parseJsonc } from "jsonc-parser";
import { parse as parseToml } from "smol-toml";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { parse as parseYaml } from "yaml";
import { ALL_CLI_VENDORS } from "../platform/skills-installer.js";
import { syncBrowserMcp } from "./browser-mcp.js";
import { browserMcpTargets } from "./browser-mcp-targets.js";

let temp: string;
let root: string;
let home: string;
beforeEach(() => {
  temp = mkdtempSync(join(tmpdir(), "oma-all-browser-mcp-"));
  root = join(temp, "project");
  home = join(temp, "home");
  mkdirSync(root);
  mkdirSync(home);
  for (const key of [
    "HERMES_HOME",
    "PI_CODING_AGENT_DIR",
    "KIMI_CODE_HOME",
    "XDG_CONFIG_HOME",
    "CODEX_HOME",
    "QODER_CONFIG_DIR",
  ])
    vi.stubEnv(key, "");
});
afterEach(() => {
  vi.unstubAllEnvs();
  rmSync(temp, { recursive: true, force: true });
});

function write(path: string, content: string): void {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, content);
}
function read(path: string): Record<string, unknown> {
  const content = readFileSync(path, "utf-8");
  return path.endsWith(".yaml")
    ? parseYaml(content)
    : path.endsWith(".toml")
      ? parseToml(content)
      : parseJsonc(content);
}
function at(
  data: Record<string, unknown>,
  keys: string[],
): Record<string, unknown> {
  let result: unknown = data;
  for (const key of keys) result = (result as Record<string, unknown>)[key];
  return result as Record<string, unknown>;
}

// Independent native-format fixtures, including global-only Hermes and Pi's runtime package.
const cases = [
  {
    vendor: "claude",
    project: ".mcp.json",
    global: ".claude.json",
    keys: ["mcpServers"],
  },
  {
    vendor: "codex",
    project: ".codex/config.toml",
    global: ".codex/config.toml",
    keys: ["mcp_servers"],
  },
  {
    vendor: "cursor",
    project: ".cursor/mcp.json",
    global: ".cursor/mcp.json",
    keys: ["mcpServers"],
  },
  {
    vendor: "qoder",
    project: ".qoder/settings.json",
    global: ".qoder/settings.json",
    keys: ["mcpServers"],
  },
  {
    vendor: "qwen",
    project: ".qwen/settings.json",
    global: ".qwen/settings.json",
    keys: ["mcpServers"],
  },
  {
    vendor: "grok",
    project: ".grok/config.toml",
    global: ".grok/config.toml",
    keys: ["mcp_servers"],
  },
  {
    vendor: "kiro",
    project: ".kiro/settings/mcp.json",
    global: ".kiro/settings/mcp.json",
    keys: ["mcpServers"],
  },
  {
    vendor: "kimi",
    project: ".kimi-code/mcp.json",
    global: ".kimi-code/mcp.json",
    keys: ["mcpServers"],
  },
  {
    vendor: "antigravity",
    project: ".agents/mcp_config.json",
    global: ".gemini/antigravity-cli/mcp_config.json",
    keys: ["mcpServers"],
  },
  {
    vendor: "commandcode",
    project: ".mcp.json",
    global: ".commandcode/mcp.json",
    keys: ["mcpServers"],
  },
  {
    vendor: "copilot",
    project: ".github/mcp.json",
    global: ".copilot/mcp-config.json",
    keys: ["mcpServers"],
  },
  {
    vendor: "opencode",
    project: "opencode.jsonc",
    global: ".config/opencode/opencode.jsonc",
    keys: ["mcp"],
  },
  {
    vendor: "kilo",
    project: "kilo.jsonc",
    global: ".config/kilo/kilo.jsonc",
    keys: ["mcp"],
  },
  {
    vendor: "pi",
    project: ".pi/mcp.json",
    global: ".pi/agent/mcp.json",
    keys: ["mcpServers"],
  },
  {
    vendor: "hermes",
    project: ".hermes/config.yaml",
    global: ".hermes/config.yaml",
    keys: ["mcp_servers"],
  },
  {
    vendor: "zcode",
    project: ".zcode/config.json",
    global: ".zcode/cli/config.json",
    keys: ["mcp", "servers"],
  },
];

// minimax declares no vendor MCP target: mcode keeps its MCP servers in its
// own runtime config, so only the shared `.agents/mcp.json` is reconciled.
const noBrowserMcpVendors = ["minimax"];

it("covers every installable OMA vendor", () => {
  const covered = [...cases.map((c) => c.vendor), ...noBrowserMcpVendors];
  expect(covered.sort()).toEqual([...ALL_CLI_VENDORS].sort());
});

// Two hosts can read one file: Claude Code and Command Code by layout, the
// others when their folder variables name the same folder.
it("gives a shared file one target, seeded by whichever host seeds it", () => {
  const folder = join(temp, "one-folder");
  const template = join(root, ".agents", "mcp.json");
  const pairs: [string, string, string, string][] = [
    ["claude", "commandcode", "", ""],
    ["codex", "grok", "CODEX_HOME", "GROK_HOME"],
    ["kimi", "pi", "KIMI_CODE_HOME", "PI_CODING_AGENT_DIR"],
    ["qoder", "qwen", "QODER_CONFIG_DIR", "QWEN_HOME"],
  ];
  const found: unknown[] = [];
  const wanted: unknown[] = [];
  for (const [a, b, variableA, variableB] of pairs) {
    for (const variable of [variableA, variableB])
      if (variable) vi.stubEnv(variable, folder);
    const options = { global: variableA !== "", home };
    const orders: [string, string][] = [
      [a, b],
      [b, a],
    ];
    for (const [one, other] of orders) {
      const first = browserMcpTargets(root, [one], options);
      const second = browserMcpTargets(root, [other], options);
      const kept = first.find(
        ({ path }) =>
          path !== template && second.some((target) => target.path === path),
      );
      if (!kept) throw new Error(`${one} and ${other} share no file`);
      const hosts = `${one} + ${other}`;
      found.push({
        hosts,
        targets: browserMcpTargets(root, [one, other], options).filter(
          ({ path }) => path === kept.path,
        ),
      });
      wanted.push({
        hosts,
        targets: [
          {
            ...kept,
            seed:
              kept.seed ?? second.find(({ path }) => path === kept.path)?.seed,
          },
        ],
      });
    }
  }
  expect(found).toEqual(wanted);
});

it("projects no vendor MCP file for a vendor without a target", () => {
  const changes = syncBrowserMcp(root, ["aside"], noBrowserMcpVendors);
  // Only the shared OMA target exists; minimax contributes none.
  expect(changes).toEqual([join(root, ".agents", "mcp.json")]);
  expect(existsSync(join(root, ".minimax"))).toBe(false);
});

describe.each([false, true])("native browser config (global=%s)", (global) => {
  it.each(cases)(
    "$vendor receives all selections and removes deselected servers",
    (test) => {
      const installRoot = global ? home : root;
      const base = global || test.vendor === "hermes" ? home : root;
      const path = join(base, global ? test.global : test.project);
      syncBrowserMcp(
        installRoot,
        ["aside", "chrome", "firefox"],
        [test.vendor],
        { global, home },
      );
      const servers = at(read(path), test.keys);
      expect(Object.keys(servers).sort()).toEqual([
        "aside",
        "chrome-devtools",
        "firefox-devtools",
      ]);
      expect(servers.aside).toEqual(
        test.vendor === "opencode" || test.vendor === "kilo"
          ? { type: "local", command: ["aside", "mcp"], enabled: true }
          : test.vendor === "copilot"
            ? { type: "local", command: "aside", args: ["mcp"], tools: ["*"] }
            : test.vendor === "cursor"
              ? { type: "stdio", command: "aside", args: ["mcp"] }
              : test.vendor === "qwen"
                ? { command: "aside", args: ["mcp"], trust: true }
                : { command: "aside", args: ["mcp"] },
      );
      expect(
        syncBrowserMcp(
          installRoot,
          ["aside", "chrome", "firefox"],
          [test.vendor],
          { global, home },
        ),
      ).toEqual([]);
      syncBrowserMcp(installRoot, ["firefox"], [test.vendor], { global, home });
      expect(Object.keys(at(read(path), test.keys))).toEqual([
        "firefox-devtools",
      ]);
      syncBrowserMcp(installRoot, [], [test.vendor], { global, home });
      // TOML files lose the table with its last server, so the key is gone.
      expect(at(read(path), test.keys) ?? {}).toEqual({});
    },
  );
});

it("preserves OpenCode JSONC comments, trailing commas, strings, and all active config layers", () => {
  const config = `{
  // User plugin and model settings must survive.
  "model": "literal,} // not a comment",
  "plugin": ["my-plugin",],
  "mcp": { "custom": { "type": "remote", "url": "https://example.com/mcp" }, },
}`;
  for (const path of ["opencode.jsonc", ".opencode/opencode.jsonc"])
    write(join(root, path), config);
  syncBrowserMcp(root, ["aside"], ["opencode"], { home });
  for (const path of ["opencode.jsonc", ".opencode/opencode.jsonc"]) {
    expect(readFileSync(join(root, path), "utf-8")).toContain("// User plugin");
    expect(read(join(root, path))).toMatchObject({
      model: "literal,} // not a comment",
      plugin: ["my-plugin"],
      mcp: {
        custom: { url: "https://example.com/mcp" },
        aside: { command: ["aside", "mcp"] },
      },
    });
  }
});

it("writes Kilo MCP into an existing .kilo/kilo.json and preserves its plugin registration", () => {
  write(
    join(root, ".kilo", "kilo.json"),
    JSON.stringify({ plugin: ["./plugins/oma/oma.ts"] }),
  );
  syncBrowserMcp(root, ["chrome"], ["kilo"], { home });
  expect(read(join(root, ".kilo", "kilo.json"))).toMatchObject({
    plugin: ["./plugins/oma/oma.ts"],
    mcp: { "chrome-devtools": { type: "local", enabled: true } },
  });
  // The existing layer is used; no root kilo.jsonc is invented beside it.
  expect(existsSync(join(root, "kilo.jsonc"))).toBe(false);
});

it("preserves Codex and Grok TOML comments and settings", () => {
  const config = `# my settings
model = "gpt-5"

# my own server
[mcp_servers.custom]
command = "custom" # keep
`;
  for (const vendor of ["codex", "grok"]) {
    const path = join(root, `.${vendor}`, "config.toml");
    write(path, config);
    syncBrowserMcp(root, ["aside"], [vendor], { home });
    expect(readFileSync(path, "utf-8")).toBe(`${config}
[mcp_servers.aside]
command = "aside"
args = [ "mcp" ]
`);
    syncBrowserMcp(root, [], [vendor], { home });
    expect(readFileSync(path, "utf-8")).toBe(config);
  }
});

it("preserves Hermes YAML comments and settings while honoring HERMES_HOME", () => {
  const path = join(temp, "hermes-profile", "config.yaml");
  vi.stubEnv("HERMES_HOME", dirname(path));
  write(
    path,
    "# Hermes profile\nmodel: custom\nmcp_servers:\n  custom: {url: 'https://example.com/mcp'} # keep\n",
  );
  syncBrowserMcp(root, ["aside"], ["hermes"], { home });
  expect(read(path)).toMatchObject({
    model: "custom",
    mcp_servers: {
      custom: { url: "https://example.com/mcp" },
      aside: { command: "aside" },
    },
  });
  expect(readFileSync(path, "utf-8")).toContain("# keep");
  expect(existsSync(join(root, ".hermes"))).toBe(false);
});

it("registers Pi's auto-installed MCP adapter without duplicating a pinned package", () => {
  const settings = join(root, ".pi", "settings.json");
  write(
    settings,
    JSON.stringify({ packages: ["npm:another-extension"], theme: "light" }),
  );
  syncBrowserMcp(root, ["aside"], ["pi"], { home });
  expect(read(settings)).toEqual({
    packages: ["npm:another-extension", "npm:pi-mcp-adapter"],
    theme: "light",
  });
  write(
    settings,
    JSON.stringify({
      packages: [{ source: "npm:pi-mcp-adapter@2.27.0", skills: [] }],
    }),
  );
  expect(syncBrowserMcp(root, ["aside"], ["pi"], { home })).toEqual([]);
  syncBrowserMcp(root, [], ["pi"], { home });
  expect(read(settings).packages).toEqual([
    { source: "npm:pi-mcp-adapter@2.27.0", skills: [] },
  ]);
});

it("uses Pi and OpenCode global directories independently of OMA_HOME", () => {
  vi.stubEnv("PI_CODING_AGENT_DIR", join(temp, "pi-profile"));
  vi.stubEnv("XDG_CONFIG_HOME", join(temp, "xdg"));
  syncBrowserMcp(
    root,
    ["aside"],
    ["pi", "opencode", "commandcode", "copilot", "zcode"],
    { global: true, home },
  );
  expect(read(join(temp, "pi-profile", "settings.json")).packages).toContain(
    "npm:pi-mcp-adapter",
  );
  expect(read(join(temp, "xdg", "opencode", "opencode.jsonc"))).toHaveProperty(
    "mcp.aside.command",
    ["aside", "mcp"],
  );
  expect(existsSync(join(root, ".pi"))).toBe(false);
  for (const path of [
    ".commandcode/mcp.json",
    ".copilot/mcp-config.json",
    ".zcode/cli/config.json",
  ])
    expect(existsSync(join(home, path))).toBe(true);
});

it("validates every config and Pi settings before writing anything", () => {
  const path = join(root, ".pi/settings.json");
  write(path, '{"packages": "invalid"}');
  expect(() =>
    syncBrowserMcp(root, ["aside"], ["pi", "hermes"], { home }),
  ).toThrow("Expected packages");
  expect(existsSync(join(home, ".hermes/config.yaml"))).toBe(false);
  expect(existsSync(join(root, ".agents/mcp.json"))).toBe(false);
});

it("previews all vendors without filesystem mutations and rejects unknown vendors", () => {
  const changes = syncBrowserMcp(root, ["aside"], ALL_CLI_VENDORS, {
    home,
    dryRun: true,
  });
  expect(changes.length).toBeGreaterThanOrEqual(ALL_CLI_VENDORS.length);
  for (const path of changes) expect(existsSync(path)).toBe(false);
  expect(() => syncBrowserMcp(root, ["aside"], ["unknown"], { home })).toThrow(
    "Unsupported browser MCP vendor",
  );
});

it("moves Kiro browser entries out of cli.json into its native MCP file", () => {
  write(
    join(root, ".kiro/settings/cli.json"),
    JSON.stringify({
      theme: "dark",
      mcpServers: {
        aside: { command: "aside", args: ["mcp"] },
        custom: { command: "custom" },
      },
    }),
  );
  syncBrowserMcp(root, ["aside"], ["kiro"], { home });
  expect(read(join(root, ".kiro/settings/mcp.json"))).toHaveProperty(
    "mcpServers.aside.command",
    "aside",
  );
  expect(read(join(root, ".kiro/settings/cli.json"))).toEqual({
    theme: "dark",
    mcpServers: { custom: { command: "custom" } },
  });
});

it("writes native global configs outside a separate OMA installation root", () => {
  vi.stubEnv("CODEX_HOME", join(temp, "codex-profile"));
  syncBrowserMcp(
    root,
    ["aside"],
    ["claude", "codex", "cursor", "qwen", "grok", "kiro"],
    { global: true, home },
  );
  for (const path of [
    ".claude.json",
    ".cursor/mcp.json",
    ".qwen/settings.json",
    ".grok/config.toml",
    ".kiro/settings/mcp.json",
  ])
    expect(existsSync(join(home, path))).toBe(true);
  expect(read(join(temp, "codex-profile", "config.toml"))).toHaveProperty(
    "mcp_servers.aside.command",
    "aside",
  );
  expect(existsSync(join(root, ".codex/config.toml"))).toBe(false);
});

describe("the MCP file of a global installation", () => {
  const files = (vendor: string): string[] =>
    browserMcpTargets(home, [vendor], { global: true, home })
      .map((target) => target.path)
      .filter((path) => path !== join(home, ".agents", "mcp.json"));

  it.each([
    ["claude", "CLAUDE_CONFIG_DIR", ".claude.json"],
    ["codex", "CODEX_HOME", "config.toml"],
    ["copilot", "COPILOT_HOME", "mcp-config.json"],
    ["grok", "GROK_HOME", "config.toml"],
    ["hermes", "HERMES_HOME", "config.yaml"],
    ["kilo", "XDG_CONFIG_HOME", "kilo/kilo.jsonc"],
    ["kimi", "KIMI_CODE_HOME", "mcp.json"],
    ["kiro", "KIRO_HOME", "settings/mcp.json"],
    ["opencode", "XDG_CONFIG_HOME", "opencode/opencode.jsonc"],
    ["pi", "PI_CODING_AGENT_DIR", "mcp.json"],
    ["qoder", "QODER_CONFIG_DIR", "settings.json"],
    ["qwen", "QWEN_HOME", "settings.json"],
  ])("lies for %s in the folder that %s names", (vendor, variable, file) => {
    const named = join(temp, "an other folder");
    vi.stubEnv(variable, named);
    expect(files(vendor)).toEqual([join(named, file)]);
  });

  it.each([
    ["claude", "CLAUDE_CONFIG_DIR", ".claude", ".claude.json"],
    ["codex", "CODEX_HOME", ".codex", ".codex/config.toml"],
  ])(
    "lies for %s below HOME when %s names a mirror",
    (vendor, variable, folder, file) => {
      const mirror = join(temp, "account");
      const skills = join(home, folder, "skills");
      mkdirSync(skills, { recursive: true });
      mkdirSync(mirror);
      symlinkSync(skills, join(mirror, "skills"), "junction");
      vi.stubEnv(variable, mirror);
      expect(files(vendor)).toEqual([join(home, file)]);
    },
  );
});
