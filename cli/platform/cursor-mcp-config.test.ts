import {
  lstatSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { expectOmaSerenaEntry } from "../__tests__/helpers.js";
import { applyCursorMcpConfig } from "./skills-installer.js";

describe("applyCursorMcpConfig", () => {
  const roots: string[] = [];

  afterEach(() => {
    for (const root of roots) {
      rmSync(root, { recursive: true, force: true });
    }
    roots.length = 0;
  });

  function projectRoot(): string {
    const root = mkdtempSync(join(tmpdir(), "oma-cursor-mcp-"));
    roots.push(root);
    return root;
  }

  it("creates .cursor/mcp.json with serena --context=ide and preserves other servers", () => {
    const root = projectRoot();
    mkdirSync(join(root, ".agents"), { recursive: true });
    writeFileSync(
      join(root, ".agents", "mcp.json"),
      `${JSON.stringify(
        {
          mcpServers: {
            "chrome-devtools": { command: "npx", args: ["-y", "x"] },
            serena: {
              command: "serena",
              args: [
                "start-mcp-server",
                "--context",
                "claude-code",
                "--project",
                ".",
              ],
            },
          },
          memoryConfig: { provider: "serena" },
          toolGroups: { memory: ["read_memory"] },
        },
        null,
        2,
      )}\n`,
      "utf-8",
    );

    applyCursorMcpConfig(root);

    const cursorMcp = join(root, ".cursor", "mcp.json");
    expect(lstatSync(cursorMcp).isSymbolicLink()).toBe(false);

    const parsed = JSON.parse(readFileSync(cursorMcp, "utf-8"));
    expect(parsed.mcpServers["chrome-devtools"]).toEqual({
      command: "npx",
      args: ["-y", "x"],
    });
    // Cursor's entry is re-stamped with --context ide regardless of the
    // claude-code value in the SSOT, and of which transport is configured.
    expectOmaSerenaEntry(parsed.mcpServers.serena, "ide");
    expect(parsed.memoryConfig).toBeUndefined();
    expect(parsed.toolGroups).toBeUndefined();
  });

  it("no-ops when .agents/mcp.json is missing", () => {
    const root = projectRoot();
    mkdirSync(join(root, ".cursor"), { recursive: true });

    applyCursorMcpConfig(root);

    expect(() => lstatSync(join(root, ".cursor", "mcp.json"))).toThrow(
      expect.objectContaining({ code: "ENOENT" }),
    );
  });

  // File symlinks need admin or Developer Mode on Windows.
  it("replaces a legacy symlink with a regular file", {
    skip: process.platform === "win32",
  }, () => {
    const root = projectRoot();
    mkdirSync(join(root, ".agents"), { recursive: true });
    writeFileSync(
      join(root, ".agents", "mcp.json"),
      `${JSON.stringify({ mcpServers: { serena: { command: "x" } } })}\n`,
      "utf-8",
    );
    mkdirSync(join(root, ".cursor"), { recursive: true });
    symlinkSync(
      join("..", ".agents", "mcp.json"),
      join(root, ".cursor", "mcp.json"),
      "file",
    );
    expect(lstatSync(join(root, ".cursor", "mcp.json")).isSymbolicLink()).toBe(
      true,
    );

    applyCursorMcpConfig(root);

    expect(lstatSync(join(root, ".cursor", "mcp.json")).isSymbolicLink()).toBe(
      false,
    );
    const parsed = JSON.parse(
      readFileSync(join(root, ".cursor", "mcp.json"), "utf-8"),
    );
    expect(parsed.mcpServers.serena.args).toContain("oma");
  });

  it("preserves user-added servers, Context7 settings, and top-level keys", () => {
    const root = projectRoot();
    const context7 = {
      url: "https://docs.example/mcp",
      headers: { Authorization: "Bearer user-configured" },
    };
    mkdirSync(join(root, ".agents"), { recursive: true });
    writeFileSync(
      join(root, ".agents", "mcp.json"),
      `${JSON.stringify({
        mcpServers: {
          "chrome-devtools": { command: "npx", args: ["-y", "x"] },
          context7: { type: "http", url: "https://mcp.context7.com/mcp" },
          serena: { command: "serena", args: ["start-mcp-server"] },
        },
        memoryConfig: { provider: "serena" },
      })}\n`,
      "utf-8",
    );
    mkdirSync(join(root, ".cursor"), { recursive: true });
    writeFileSync(
      join(root, ".cursor", "mcp.json"),
      `${JSON.stringify({
        mcpServers: {
          context7,
          "firefox-devtools": {
            command: "npx",
            args: ["-y", "firefox-devtools-mcp@latest"],
          },
        },
        inputs: [{ id: "token", type: "promptString" }],
      })}\n`,
      "utf-8",
    );

    applyCursorMcpConfig(root);

    const parsed = JSON.parse(
      readFileSync(join(root, ".cursor", "mcp.json"), "utf-8"),
    );
    expect(parsed.mcpServers.context7).toEqual(context7);
    expect(parsed.mcpServers["firefox-devtools"]).toEqual({
      command: "npx",
      args: ["-y", "firefox-devtools-mcp@latest"],
    });
    expect(parsed.inputs).toEqual([{ id: "token", type: "promptString" }]);
    // oma-managed entries still land, and oma-only SSOT keys stay out.
    expect(parsed.mcpServers["chrome-devtools"]).toEqual({
      command: "npx",
      args: ["-y", "x"],
    });
    expectOmaSerenaEntry(parsed.mcpServers.serena, "ide");
    expect(parsed.memoryConfig).toBeUndefined();
  });
});
