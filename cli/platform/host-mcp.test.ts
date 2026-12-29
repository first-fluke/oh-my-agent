import { createHash } from "node:crypto";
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
import { RECOMMENDED_CHROME_DEVTOOLS_MCP } from "../vendors/browser-mcp.js";
import { browserMcpDocument } from "../vendors/browser-mcp-document.js";
import {
  type BrowserMcpTarget,
  browserMcpTargets,
} from "../vendors/browser-mcp-targets.js";
import { seedHostMcp } from "./host-mcp.js";

const OMA_SERENA = { command: "oma", args: ["bridge", "--context", "oma"] };

let root: string;
let home: string;

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-host-mcp-"));
  home = join(root, "home");
  mkdirSync(home);
  vi.stubEnv("CODEX_HOME", undefined);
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
const hashOf = (entry: unknown): string =>
  createHash("sha256").update(JSON.stringify(entry)).digest("hex");

function targetOf(vendor: string): BrowserMcpTarget {
  const target = browserMcpTargets(root, [vendor], { home }).find(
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
  browserMcpDocument(target).get(target.keys);

// With what its entry carries there beside the launcher.
describe.each([
  ["cursor", { type: "stdio" }],
  ["codex", {}],
  ["qwen", { trust: true }],
  ["grok", {}],
  ["kiro", {}],
])("chrome-devtools of %s", (vendor, extra) => {
  it("is registered once", () => {
    const target = targetOf(vendor);
    expect(seedHostMcp(root, [vendor], { home })).toEqual([target.path]);

    expect(servers(target)).toEqual({
      "chrome-devtools": { ...RECOMMENDED_CHROME_DEVTOOLS_MCP, ...extra },
    });
    expect(seedHostMcp(root, [vendor], { home })).toEqual([]);
  });

  it("leaves the user's servers alone", () => {
    const target = targetOf(vendor);
    const own = {
      other: { command: "mine", args: ["--flag"] },
      "chrome-devtools": { command: "my-chrome", trust: false },
    };
    setServers(target, own);

    expect(seedHostMcp(root, [vendor], { home })).toEqual([]);
    expect(servers(target)).toEqual(own);
  });

  it("is previewed without writing", () => {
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
    // The selected one is registered elsewhere. Old templates name Serena.
    "oma-code": { command: "oma-code", args: ["mcp"] },
    gortex: { command: "gortex", args: ["mcp"] },
    serena: OMA_SERENA,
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
    expect(servers(target)).not.toHaveProperty("oma-code");
    expect(servers(target)).not.toHaveProperty("gortex");
    expect(servers(target)).not.toHaveProperty("serena");
  });

  // Claude Code and Command Code read one file.
  it.each([
    ["claude", "commandcode"],
    ["commandcode", "claude"],
  ])("reach %s and %s together", (first, second) => {
    template(shipped);

    seedHostMcp(root, [first, second], { home });

    expect(servers(targetOf("claude"))).toMatchObject({
      remote: shipped.remote,
    });
  });

  it("also go into the file agy reads before agy has made its folder", () => {
    template(shipped);

    expect(seedHostMcp(root, ["antigravity"], { home, global: true })).toEqual([
      join(home, ".gemini", "antigravity-cli", "mcp_config.json"),
      join(home, ".gemini", "config", "mcp_config.json"),
    ]);
  });

  it("never replaces the template through a linked parent", () => {
    template(shipped);
    const file = join(root, ".agents", "mcp.json");
    const before = readFileSync(file, "utf8");
    symlinkSync(dirname(file), join(root, ".cursor"), "junction");
    expect(seedHostMcp(root, ["cursor"], { home })).toEqual([]);
    expect(readFileSync(file, "utf8")).toBe(before);
  });

  // File symlinks need admin or Developer Mode on Windows.
  it("replace a link to the template, not one of the user's", {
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
    expect(readFileSync(dotfile, "utf-8")).toContain(
      "[mcp_servers.chrome-devtools]",
    );
  });
});

// Regression: the entries went to cli.json, where Kiro never reads them.
it("clears oma's servers out of Kiro's cli.json", () => {
  const cli = join(root, ".kiro", "settings", "cli.json");
  const other = { url: "https://other.example.com/mcp" };
  const custom = { command: "custom-chrome-mcp" };
  write(cli, {
    "chat.defaultAgent": "custom-agent",
    mcpServers: {
      serena: OMA_SERENA,
      "chrome-devtools": custom,
      other,
    },
  });

  seedHostMcp(root, ["kiro"], { home });

  expect(JSON.parse(readFileSync(cli, "utf-8"))).toEqual({
    "chat.defaultAgent": "custom-agent",
    mcpServers: { other },
  });
  expect(servers(targetOf("kiro"))).toEqual({ "chrome-devtools": custom });
  expect(seedHostMcp(root, ["kiro"], { home })).toEqual([]);
});

describe("a server that leaves .agents/mcp.json", () => {
  const canva = { type: "http", url: "https://canva.example/mcp" };
  const own = { url: "https://own.example/mcp" };
  const ledger = () =>
    JSON.parse(
      readFileSync(join(root, ".agents", "state", "host-mcp.json"), "utf-8"),
    );

  it("is taken out of the hosts that got it from oma", () => {
    template({ canva, own });
    seedHostMcp(root, ["claude", "antigravity"], { home });
    const claude = targetOf("claude");
    setServers(claude, {
      ...(servers(claude) as object),
      mine: { command: "mine" },
    });
    template({ own });

    expect(seedHostMcp(root, ["claude", "antigravity"], { home })).toEqual([
      claude.path,
      targetOf("antigravity").path,
    ]);
    expect(servers(claude)).toEqual({
      own: { type: "http", url: own.url },
      mine: { command: "mine" },
    });
    expect(servers(targetOf("antigravity"))).toEqual({
      own: { serverUrl: own.url },
    });
    // The code server and the browser servers are not in the ledger.
    expect(ledger()).toEqual({
      ".mcp.json": { own: hashOf({ url: own.url, type: "http" }) },
      ".agents/mcp_config.json": { own: hashOf({ serverUrl: own.url }) },
    });
  });

  it("stays in a host whose user changed it, and oma forgets it", () => {
    template({ canva, own });
    seedHostMcp(root, ["claude", "antigravity"], { home });
    const claude = targetOf("claude");
    const changed = { ...canva, headers: { "X-Team": "mine" } };
    setServers(claude, { ...(servers(claude) as object), canva: changed });
    template({ own });

    expect(seedHostMcp(root, ["claude", "antigravity"], { home })).toEqual([
      targetOf("antigravity").path,
    ]);
    expect(servers(claude)).toMatchObject({ canva: changed });
    expect(ledger()).toEqual({
      ".mcp.json": { own: hashOf({ url: own.url, type: "http" }) },
      ".agents/mcp_config.json": { own: hashOf({ serverUrl: own.url }) },
    });
  });

  it("stays in the hosts when .agents/mcp.json is gone", () => {
    template({ canva, own });
    seedHostMcp(root, ["claude"], { home });
    const claude = targetOf("claude");
    const before = servers(claude);
    const saved = ledger();
    rmSync(join(root, ".agents", "mcp.json"));

    expect(seedHostMcp(root, ["claude"], { home })).toEqual([]);
    expect(servers(claude)).toEqual(before);
    expect(ledger()).toEqual(saved);
  });

  it("stays in the hosts when .agents/mcp.json is broken", () => {
    template({ canva, own });
    seedHostMcp(root, ["claude"], { home });
    const claude = targetOf("claude");
    const before = servers(claude);
    const saved = ledger();
    writeFileSync(
      join(root, ".agents", "mcp.json"),
      '{"mcpServers": {"canva": , "own": }}',
    );

    expect(seedHostMcp(root, ["claude"], { home })).toEqual([]);
    expect(servers(claude)).toEqual(before);
    expect(ledger()).toEqual(saved);
  });

  it("is left alone in a host file that the ledger does not name", () => {
    template({ own });
    const claude = targetOf("claude");
    setServers(claude, { canva, own: { type: "http", url: own.url } });

    expect(seedHostMcp(root, ["claude"], { home })).toEqual([]);
    expect(servers(claude)).toEqual({
      canva,
      own: { type: "http", url: own.url },
    });
    expect(existsSync(join(root, ".agents", "state", "host-mcp.json"))).toBe(
      false,
    );
  });

  it("is only previewed with --dry-run", () => {
    template({ canva, own });
    seedHostMcp(root, ["claude"], { home });
    template({ own });
    const claude = targetOf("claude");
    const before = readFileSync(claude.path, "utf-8");

    expect(seedHostMcp(root, ["claude"], { home, dryRun: true })).toEqual([
      claude.path,
    ]);
    expect(readFileSync(claude.path, "utf-8")).toBe(before);
    expect(ledger()).toHaveProperty([".mcp.json", "canva"]);
  });

  it("records the final chrome-devtools hash when seed.chrome mutates it", () => {
    const partialChrome = { env: { CHROME_PATH: "/usr/bin/chrome" } };
    template({ "chrome-devtools": partialChrome });
    const cursor = targetOf("cursor");

    seedHostMcp(root, ["cursor"], { home });

    const written = {
      ...partialChrome,
      type: "stdio",
      ...RECOMMENDED_CHROME_DEVTOOLS_MCP,
    };
    expect(servers(cursor)).toEqual({ "chrome-devtools": written });
    expect(ledger()).toEqual({
      ".cursor/mcp.json": { "chrome-devtools": hashOf(written) },
    });

    // Removing chrome-devtools from .agents/mcp.json clears oma's copied entry
    // and falls back to the default recommended browser server.
    template({});
    expect(seedHostMcp(root, ["cursor"], { home })).toEqual([cursor.path]);
    expect(servers(cursor)).toEqual({
      "chrome-devtools": { ...RECOMMENDED_CHROME_DEVTOOLS_MCP, type: "stdio" },
    });
    expect(ledger()).toEqual({});
  });

  it("migrates legacy Windows backslash ledger keys and cleans orphaned servers", () => {
    const agy = targetOf("antigravity");
    const canvaEntry = { serverUrl: canva.url };
    const ownEntry = { serverUrl: own.url };
    setServers(agy, { canva: canvaEntry, own: ownEntry });
    write(join(root, ".agents", "state", "host-mcp.json"), {
      ".agents\\mcp_config.json": {
        canva: hashOf(canvaEntry),
        own: hashOf(ownEntry),
      },
    });
    template({ own });

    expect(seedHostMcp(root, ["antigravity"], { home })).toEqual([agy.path]);
    expect(servers(agy)).toEqual({ own: ownEntry });
    expect(ledger()).toEqual({
      ".agents/mcp_config.json": { own: hashOf(ownEntry) },
    });
  });

  it("merges legacy backslash and POSIX ledger keys with POSIX taking precedence", () => {
    const agy = targetOf("antigravity");
    const canvaEntry = { serverUrl: canva.url };
    const ownEntry = { serverUrl: own.url };
    setServers(agy, { canva: canvaEntry, own: ownEntry });
    write(join(root, ".agents", "state", "host-mcp.json"), {
      ".agents/mcp_config.json": {
        own: hashOf(ownEntry),
      },
      ".agents\\mcp_config.json": {
        canva: hashOf(canvaEntry),
        own: "stale-hash-from-29.0.2",
      },
    });
    template({ own });

    expect(seedHostMcp(root, ["antigravity"], { home })).toEqual([agy.path]);
    expect(servers(agy)).toEqual({ own: ownEntry });
    expect(ledger()).toEqual({
      ".agents/mcp_config.json": { own: hashOf(ownEntry) },
    });
  });
});
