import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { checkMCPConfig } from "./environment-checks.js";

const testHome = vi.hoisted(() => ({ path: "" }));
vi.mock("node:os", async (importOriginal) => ({
  ...(await importOriginal<typeof import("node:os")>()),
  homedir: () => testHome.path,
}));

let root: string;
beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-doctor-mcp-"));
  testHome.path = join(root, "home");
  vi.stubEnv("CODEX_HOME", "");
});
afterEach(() => {
  vi.unstubAllEnvs();
  rmSync(root, { recursive: true, force: true });
});

function write(path: string, text: string): string {
  const file = join(root, path);
  mkdirSync(join(file, ".."), { recursive: true });
  writeFileSync(file, text);
  return file;
}

describe("checkMCPConfig", () => {
  it("prefers the project file over the user file", () => {
    const user = write("home/.claude.json", '{"mcpServers":{"a":{}}}');
    expect(checkMCPConfig(root, "claude")).toEqual({
      configured: true,
      path: user,
    });
    const project = write(".mcp.json", '{"mcpServers":{"b":{}}}');
    expect(checkMCPConfig(root, "claude")).toEqual({
      configured: true,
      path: project,
    });
  });

  it("knows every host, not only Claude and Codex", () => {
    const file = write(".qwen/settings.json", '{"mcpServers":{"a":{}}}');
    expect(checkMCPConfig(root, "qwen").path).toBe(file);
  });

  it("does not count a config file without a server, or OMA's own template", () => {
    write(".codex/config.toml", 'model = "x"\n');
    write(".agents/mcp.json", '{"mcpServers":{"a":{}}}');
    write(".mcp.json", "{not json");
    for (const vendor of ["codex", "claude", "minimax"])
      expect(checkMCPConfig(root, vendor)).toEqual({ configured: false });
  });
});
