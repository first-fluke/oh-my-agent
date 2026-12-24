import {
  existsSync,
  lstatSync,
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
import { expectOmaSerenaEntry } from "../__tests__/helpers.js";
import { RECOMMENDED_CHROME_DEVTOOLS_MCP } from "../vendors/browser-mcp.js";
import { browserMcpDocument } from "../vendors/browser-mcp-document.js";
import {
  type BrowserMcpTarget,
  browserMcpTargets,
  nativeEntry,
} from "../vendors/browser-mcp-targets.js";
import { omaCodeMcpEntry } from "../vendors/oma-code.js";
import { seedHostMcp } from "./host-mcp.js";

/** Host, whether it gets chrome-devtools, and what its entries always carry. */
const HOSTS: [string, boolean, Record<string, unknown>][] = [
  ["claude", false, {}],
  ["cursor", true, {}],
  ["codex", true, { startup_timeout_sec: 90 }],
  ["qwen", true, { trust: true }],
  ["grok", true, {}],
  ["kiro", true, {}],
  ["kimi", false, {}],
  ["antigravity", false, {}],
];
const PINNED = {
  command: "oma",
  args: ["bridge", "http://127.0.0.1:12389/mcp", "--context", "oma"],
  env: { MINE: "1" },
};

let root: string;
let home: string;

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-host-mcp-"));
  home = join(root, "home");
  mkdirSync(home);
  for (const name of ["CODEX_HOME", "KIMI_CODE_HOME"])
    vi.stubEnv(name, undefined);
});
afterEach(() => {
  vi.unstubAllEnvs();
  rmSync(root, { recursive: true, force: true });
});

function write(path: string, value: unknown): void {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, JSON.stringify(value));
}
const template = (mcpServers: Record<string, unknown>) =>
  write(join(root, ".agents", "mcp.json"), { mcpServers });

function targetOf(vendor: string, global = false): BrowserMcpTarget {
  const target = browserMcpTargets(root, [vendor], { home, global }).find(
    ({ seed }) => seed,
  );
  if (!target) throw new Error(`${vendor} is not seeded`);
  return target;
}
function setServers(target: BrowserMcpTarget, servers: object): void {
  const doc = browserMcpDocument(target);
  for (const [name, server] of Object.entries(servers))
    doc.set([...target.keys, name], server);
  mkdirSync(dirname(target.path), { recursive: true });
  writeFileSync(target.path, doc.result()?.content ?? "");
}
const servers = (target: BrowserMcpTarget) =>
  browserMcpDocument(target).get(target.keys) as Record<
    string,
    { command?: string; args?: string[]; [key: string]: unknown }
  >;

describe.each(HOSTS)("MCP servers of %s", (vendor, chrome, extra) => {
  it("registers oma's servers once", () => {
    const target = targetOf(vendor);
    expect(seedHostMcp(root, [vendor], { home })).toEqual([target.path]);

    const { serena, "chrome-devtools": devtools } = servers(target);
    expectOmaSerenaEntry(serena, "ide");
    expect(serena).toMatchObject(extra);
    expect(devtools !== undefined).toBe(chrome);
    expect(devtools ?? RECOMMENDED_CHROME_DEVTOOLS_MCP).toMatchObject(
      RECOMMENDED_CHROME_DEVTOOLS_MCP,
    );
    expect(seedHostMcp(root, [vendor], { home })).toEqual([]);
  });

  it("registers oma-code in Serena's place when it is selected", () => {
    mkdirSync(join(root, ".agents"));
    writeFileSync(
      join(root, ".agents", "oma-config.yaml"),
      "providers:\n  code_intelligence: oma-code\n",
    );
    const target = targetOf(vendor);

    seedHostMcp(root, [vendor], { home });

    expect(servers(target).serena).toBeUndefined();
    expect(servers(target)["oma-code"]).toEqual({
      ...nativeEntry(target, omaCodeMcpEntry()),
      ...(vendor === "qwen" ? { trust: true } : {}),
    });
    expect(seedHostMcp(root, [vendor], { home })).toEqual([]);
  });

  it("repairs oma's own launcher and leaves the user's servers alone", () => {
    const target = targetOf(vendor);
    const own = {
      other: { command: "mine", args: ["--flag"] },
      "chrome-devtools": { command: "my-chrome", trust: false },
    };
    setServers(target, { ...own, serena: PINNED });

    seedHostMcp(root, [vendor], { home });

    const after = servers(target);
    expect(after).toMatchObject(own);
    expect(after.serena).toMatchObject({
      command: "oma",
      args: ["bridge", "--context", "oma"],
      env: PINNED.env,
    });
  });

  it("keeps a Serena entry the user configured", () => {
    const target = targetOf(vendor);
    const serena = { command: "my-serena", args: ["--x"], trust: false };
    setServers(target, { serena });

    seedHostMcp(root, [vendor], { home });

    expect(servers(target).serena).toMatchObject(serena);
  });

  it("previews without writing", () => {
    const { path } = targetOf(vendor);
    expect(seedHostMcp(root, [vendor], { home, dryRun: true })).toEqual([path]);
    expect(existsSync(path)).toBe(false);
  });
});

describe("servers copied from .agents/mcp.json", () => {
  const mine = { url: "https://mine.example/mcp" };
  const shipped = {
    context7: { url: "https://context7.example/mcp" },
    remote: { url: "https://remote.example/mcp" },
    serena: { command: "serena", args: ["start-mcp-server"] },
  };

  it.each([
    // Claude keeps what it has; Cursor and agy follow the template.
    ["claude", mine, mine, shipped.context7],
    ["cursor", mine, shipped.remote, mine],
    ["antigravity", mine, { serverUrl: shipped.remote.url }, mine],
  ])("%s", (vendor, own, remote, context7) => {
    template(shipped);
    const target = targetOf(vendor);
    setServers(target, {
      remote: own,
      ...(vendor === "claude" ? {} : { context7: own }),
    });

    seedHostMcp(root, [vendor], { home });

    expect(servers(target)).toMatchObject({ remote, context7 });
    expectOmaSerenaEntry(servers(target).serena, "ide");
  });

  // File symlinks need admin or Developer Mode on Windows.
  it("replaces a link to the template, not one of the user's", {
    skip: process.platform === "win32",
  }, () => {
    template(shipped);
    const before = readFileSync(join(root, ".agents", "mcp.json"), "utf-8");
    const [cursor, codex] = [targetOf("cursor").path, targetOf("codex").path];
    const dotfile = join(home, "codex.toml");
    writeFileSync(dotfile, 'model = "mine"\n');
    for (const path of [cursor, codex])
      mkdirSync(dirname(path), { recursive: true });
    symlinkSync(join("..", ".agents", "mcp.json"), cursor);
    symlinkSync(dotfile, codex);

    seedHostMcp(root, ["cursor", "codex"], { home });

    expect(lstatSync(cursor).isSymbolicLink()).toBe(false);
    expect(readFileSync(join(root, ".agents", "mcp.json"), "utf-8")).toBe(
      before,
    );
    expect(lstatSync(codex).isSymbolicLink()).toBe(true);
    expect(readFileSync(dotfile, "utf-8")).toContain("[mcp_servers.serena]");
  });
});

// Regression: the entries went to cli.json, where Kiro never reads them.
it("moves oma's servers out of Kiro's cli.json", () => {
  const cli = join(root, ".kiro", "settings", "cli.json");
  const other = { url: "https://other.example.com/mcp" };
  const custom = { command: "custom-chrome-mcp" };
  write(cli, {
    "chat.defaultAgent": "custom-agent",
    mcpServers: { serena: PINNED, "chrome-devtools": custom, other },
  });

  seedHostMcp(root, ["kiro"], { home });

  expect(JSON.parse(readFileSync(cli, "utf-8"))).toEqual({
    "chat.defaultAgent": "custom-agent",
    mcpServers: { other },
  });
  const moved = servers(targetOf("kiro"));
  expect(moved["chrome-devtools"]).toEqual(custom);
  expect(moved.serena?.env).toEqual(PINNED.env);
  expect(seedHostMcp(root, ["kiro"], { home })).toEqual([]);
});

describe("global installs", () => {
  const seed = (vendor: string) =>
    seedHostMcp(root, [vendor], { home, global: true });

  it("leaves ~/.claude.json to Claude Code", () => {
    expect(seed("claude")).toEqual([]);
  });

  it("waits for Kimi to create its folder", () => {
    expect(seed("kimi")).toEqual([]);
    mkdirSync(join(home, ".kimi-code"));
    expect(seed("kimi")).toEqual([join(home, ".kimi-code", "mcp.json")]);
  });

  it("also writes the file agy shares, once its folder exists", () => {
    const own = join(home, ".gemini", "antigravity-cli", "mcp_config.json");
    expect(seed("antigravity")).toEqual([own]);
    mkdirSync(join(home, ".gemini", "config"));
    expect(seed("antigravity")).toEqual([
      join(home, ".gemini", "config", "mcp_config.json"),
    ]);
  });
});
