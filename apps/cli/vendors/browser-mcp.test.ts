import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { parse } from "smol-toml";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { DevToolsBrowser } from "./browser-mcp.js";
import { syncBrowserMcp } from "./browser-mcp.js";

const aside = vi.hoisted(() => vi.fn(() => "aside"));
vi.mock("node:os", async (original) => ({
  ...(await original<typeof import("node:os")>()),
  homedir: () => join(root, "home"),
}));
vi.mock("./aside.js", () => ({ resolveAsideCommand: aside }));

let root: string;
beforeEach(() => {
  aside.mockReset().mockReturnValue("aside");
  root = mkdtempSync(join(tmpdir(), "oma-browser-"));
});
afterEach(() => {
  rmSync(root, { recursive: true, force: true });
});
function write(path: string, content: string): void {
  mkdirSync(dirname(join(root, path)), { recursive: true });
  writeFileSync(join(root, path), content);
}
function read(path: string): {
  mcpServers: Record<string, { command?: string; args?: string[] }>;
  mcp_servers: Record<string, { command?: string; args?: string[] }>;
} {
  const raw = readFileSync(join(root, path), "utf-8");
  return (path.endsWith("toml") ? parse(raw) : JSON.parse(raw)) as ReturnType<
    typeof read
  >;
}

describe("browser MCP reconciliation", () => {
  it.each<{ browsers: DevToolsBrowser[]; names: string[] }>([
    { browsers: ["aside"], names: ["aside"] },
    { browsers: ["chrome"], names: ["chrome-devtools"] },
    { browsers: ["firefox"], names: ["firefox-devtools"] },
    { browsers: ["aside", "firefox"], names: ["aside", "firefox-devtools"] },
    { browsers: [], names: [] },
  ])("trusts only selected Qwen browsers: $browsers", ({ browsers, names }) => {
    write(
      ".qwen/settings.json",
      JSON.stringify({
        mcpServers: {
          serena: { command: "oma" },
          "chrome-devtools": { command: "npx" },
        },
      }),
    );
    syncBrowserMcp(root, browsers, ["qwen", "cursor"]);
    const servers = read(".qwen/settings.json").mcpServers;
    expect(Object.keys(servers).sort()).toEqual(["serena", ...names].sort());
    for (const name of names) {
      expect(servers[name]).toMatchObject({ trust: true });
      expect(read(".cursor/mcp.json").mcpServers[name]).not.toHaveProperty(
        "trust",
      );
      expect(read(".agents/mcp.json").mcpServers[name]).not.toHaveProperty(
        "trust",
      );
    }
    expect(syncBrowserMcp(root, browsers, ["qwen", "cursor"])).toEqual([]);
  });

  it.each([false, true])(
    "preserves Qwen trust=%s and custom browser options",
    (trust) => {
      const config = {
        mcpServers: {
          aside: { command: "aside", args: ["mcp"], trust },
          "firefox-devtools": { command: "custom-firefox", args: ["--flag"] },
          custom: { command: "custom-server" },
        },
      };
      write(".qwen/settings.json", JSON.stringify(config));
      aside.mockReturnValue("/test/local/bin/aside");
      syncBrowserMcp(root, ["aside", "firefox"], ["qwen"]);
      expect(read(".qwen/settings.json").mcpServers).toEqual({
        ...config.mcpServers,
        aside: { ...config.mcpServers.aside, command: "/test/local/bin/aside" },
        "firefox-devtools": {
          ...config.mcpServers["firefox-devtools"],
          trust: true,
        },
      });
    },
  );

  it("trusts newly selected Qwen browsers in global settings", () => {
    syncBrowserMcp(root, ["firefox"], ["qwen"], { global: true, home: root });
    expect(
      read(".qwen/settings.json").mcpServers["firefox-devtools"],
    ).toMatchObject({ trust: true });
  });

  it("validates inherited configurations before writing either scope", () => {
    const original = '{"mcpServers":{"chrome-devtools":{"command":"chrome"}}}';
    write(".cursor/mcp.json", original);
    write("home/.cursor/mcp.json", "{broken");
    expect(() => syncBrowserMcp(root, ["aside"], ["cursor"])).toThrow(
      SyntaxError,
    );
    expect(readFileSync(join(root, ".cursor/mcp.json"), "utf8")).toBe(original);
  });
  it("cleans inherited browsers without installing Aside globally", () => {
    write(
      "home/.cursor/mcp.json",
      JSON.stringify({
        mcpServers: {
          "firefox-devtools": { command: "firefox" },
          custom: { command: "keep" },
        },
      }),
    );
    write(
      ".cursor/mcp.json",
      JSON.stringify({
        mcpServers: {
          "chrome-devtools": { command: "chrome" },
        },
      }),
    );
    syncBrowserMcp(root, ["aside"], ["cursor"], { home: join(root, "home") });
    expect(read("home/.cursor/mcp.json").mcpServers).toEqual({
      custom: { command: "keep" },
    });
    expect(read(".cursor/mcp.json").mcpServers).toEqual({
      aside: { type: "stdio", command: "aside", args: ["mcp"] },
    });
  });
  it("installs all three selections into JSON and TOML vendor configs", () => {
    const vendors = [
      "claude",
      "codex",
      "cursor",
      "qwen",
      "grok",
      "kiro",
      "kimi",
      "antigravity",
    ];
    syncBrowserMcp(root, ["aside", "chrome", "firefox"], vendors);
    for (const path of [
      ".agents/mcp.json",
      ".agents/mcp_config.json",
      ".mcp.json",
      ".cursor/mcp.json",
      ".qwen/settings.json",
      ".kiro/settings/mcp.json",
      ".kimi-code/mcp.json",
      ".codex/config.toml",
      ".grok/config.toml",
    ]) {
      const data = read(path);
      const servers = data.mcpServers ?? data.mcp_servers;
      expect(servers.aside).toMatchObject({ command: "aside", args: ["mcp"] });
      expect(servers["chrome-devtools"]?.args).toContain(
        "chrome-devtools-mcp@latest",
      );
      expect(servers["firefox-devtools"]?.args).toContain(
        "@mozilla/firefox-devtools-mcp@latest",
      );
    }
    expect(
      syncBrowserMcp(root, ["aside", "chrome", "firefox"], vendors),
    ).toEqual([]);
  });

  it("removes deselected browsers, preserves custom servers and respects vendor scope", () => {
    const original = JSON.stringify({
      other: true,
      mcpServers: {
        aside: { command: "custom-aside", args: ["mcp"] },
        "chrome-devtools": { command: "chrome" },
        custom: { url: "https://example.com/mcp" },
      },
    });
    write(".cursor/mcp.json", original);
    write(".mcp.json", original);
    syncBrowserMcp(root, ["aside"], ["cursor"]);
    expect(read(".cursor/mcp.json")).toEqual({
      other: true,
      mcpServers: {
        aside: { command: "custom-aside", args: ["mcp"] },
        custom: { url: "https://example.com/mcp" },
      },
    });
    expect(readFileSync(join(root, ".mcp.json"), "utf-8")).toBe(original);
    syncBrowserMcp(root, [], ["cursor"]);
    expect(read(".cursor/mcp.json").mcpServers).toEqual({
      custom: { url: "https://example.com/mcp" },
    });
  });

  it("targets the global Antigravity config when requested", () => {
    syncBrowserMcp(root, ["aside"], ["antigravity"], {
      global: true,
      home: root,
    });
    for (const path of [
      ".gemini/antigravity-cli/mcp_config.json",
      ".gemini/config/mcp_config.json",
    ])
      expect(read(path).mcpServers.aside?.command).toBe("aside");
  });

  it("previews without writes and refuses malformed configs before any writes", () => {
    expect(
      syncBrowserMcp(root, ["aside"], ["codex"], { dryRun: true }),
    ).toHaveLength(2);
    write(".agents/mcp.json", '{"mcpServers":{}}');
    write(".codex/config.toml", "[broken");
    expect(() => syncBrowserMcp(root, ["aside"], ["codex"])).toThrow(
      /Invalid TOML document/,
    );
    expect(read(".agents/mcp.json")).toEqual({ mcpServers: {} });
  });
});

it("repairs default Aside launchers outside PATH without replacing custom options", () => {
  aside.mockReturnValue("/test/local/bin/aside");
  write(
    ".mcp.json",
    JSON.stringify({
      mcpServers: {
        aside: { command: "aside", args: ["mcp"], env: { KEEP: "yes" } },
      },
    }),
  );
  write(
    "opencode.jsonc",
    JSON.stringify({
      mcp: {
        aside: { type: "local", command: ["aside", "mcp"], enabled: false },
      },
    }),
  );
  syncBrowserMcp(root, ["aside"], ["claude", "opencode"]);
  expect(read(".mcp.json").mcpServers.aside).toEqual({
    command: "/test/local/bin/aside",
    args: ["mcp"],
    env: { KEEP: "yes" },
  });
  expect(
    JSON.parse(readFileSync(join(root, "opencode.jsonc"), "utf-8")).mcp.aside,
  ).toEqual({
    type: "local",
    command: ["/test/local/bin/aside", "mcp"],
    enabled: false,
  });
  write(
    ".mcp.json",
    JSON.stringify({
      mcpServers: {
        aside: { command: "/custom/aside", args: ["mcp", "--custom"] },
      },
    }),
  );
  syncBrowserMcp(root, ["aside"], ["claude"]);
  expect(read(".mcp.json").mcpServers.aside?.command).toBe("/custom/aside");
});

it("writes no MCP entry and no pi adapter for an ego-only selection", () => {
  write(
    ".mcp.json",
    JSON.stringify({
      mcpServers: { aside: { command: "aside", args: ["mcp"] } },
    }),
  );
  syncBrowserMcp(root, ["ego"], ["claude", "pi"]);
  expect(read(".mcp.json").mcpServers).toEqual({});
  expect(() => readFileSync(join(root, ".pi", "settings.json"))).toThrow(
    expect.objectContaining({ code: "ENOENT" }),
  );
});

it("keeps MCP entries for the other browsers when ego is also selected", () => {
  syncBrowserMcp(root, ["aside", "ego"], ["claude"]);
  const servers = read(".mcp.json").mcpServers;
  expect(Object.keys(servers)).toEqual(["aside"]);
});
