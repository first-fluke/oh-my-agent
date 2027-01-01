import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { seedHostMcp } from "../platform/host-mcp.js";
import { registerOpencodePlugin } from "../platform/opencode-plugin-composer.js";
import { syncProviderMcp } from "../platform/provider-mcp.js";
import { applyKiroOmaHooksAgent } from "./kiro/settings.js";

/**
 * Every writer that merges into a user/vendor-owned config must leave a file
 * it cannot parse byte-identical — never rewrite it from `{}`.
 */
describe("config writers leave unparseable files untouched", () => {
  let root: string;

  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "oma-unparseable-"));
    vi.spyOn(console, "warn").mockImplementation(() => {});
  });

  afterEach(() => {
    vi.restoreAllMocks();
    rmSync(root, { recursive: true, force: true });
  });

  function seed(rel: string, content: string): () => string {
    const path = join(root, rel);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, content);
    return () => readFileSync(path, "utf-8");
  }

  it("kiro .kiro/settings/cli.json", () => {
    const broken = '{ "mcpServers": { "mine": ';
    const read = seed(".kiro/settings/cli.json", broken);
    applyKiroOmaHooksAgent(root);
    expect(read()).toBe(broken);
  });

  it.each([
    ["kiro", ".kiro/settings/mcp.json", '{ "mcpServers": { "mine": '],
    ["kiro", ".kiro/settings/cli.json", '{ "mcpServers": { "mine": '],
    ["grok", ".grok/config.toml", "[mcp_servers.mine\ncommand = 'x'\n"],
    ["cursor", ".cursor/mcp.json", '{ "mcpServers": { "mine": '],
    ["kimi", ".kimi-code/mcp.json", '{ "mcpServers": { "mine": '],
    ["claude", ".mcp.json", '{ "mcpServers": [] }'],
  ])("%s MCP servers in %s", (vendor, path, broken) => {
    const read = seed(path, broken);
    const written = [seedHostMcp, syncProviderMcp].flatMap((write) =>
      write(root, [vendor], { home: root }),
    );
    expect(written).not.toContain(join(root, path));
    expect(read()).toBe(broken);
  });

  it("opencode .opencode/opencode.json (and JSONC still merges)", () => {
    const broken = '{ "plugin": [';
    const read = seed(".opencode/opencode.json", broken);
    registerOpencodePlugin(root);
    expect(read()).toBe(broken);

    rmSync(join(root, ".opencode", "opencode.json"));
    const readJsonc = seed(
      ".opencode/opencode.jsonc",
      '{\n  // mine\n  "$schema": "https://opencode.ai/config.json",\n  "theme": "x",\n}\n',
    );
    registerOpencodePlugin(root);
    const after = JSON.parse(readJsonc());
    expect(after.theme).toBe("x");
    expect(after.plugin).toContain("./plugins/oma/oma.ts");
  });
});
