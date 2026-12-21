import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { expectOmaSerenaEntry } from "../../__tests__/helpers.js";
import {
  _resetInstallContext,
  setInstallContext,
} from "../../platform/install-context.js";
import { serenaMcpEntry } from "../serena.js";
import { applyKimiMcp, installKimiMcp, needsKimiMcpUpdate } from "./mcp.js";

describe("applyKimiMcp / needsKimiMcpUpdate", () => {
  it("repairs a pinned local bridge without dropping server customizations", () => {
    const serena = {
      command: "oma",
      args: ["bridge", "http://127.0.0.1:12389/mcp", "--context", "oma"],
      env: { OMA_BRIDGE_TEST: "preserved" },
      timeout: 120,
    };
    const other = { command: "my-other-mcp", args: ["--flag"] };
    const existing = { mcpServers: { serena, other } };

    expect(needsKimiMcpUpdate(existing)).toBe(true);
    const next = applyKimiMcp(existing);
    expect(next.mcpServers?.serena).toEqual({
      ...serena,
      args: ["bridge", "--context", "oma"],
    });
    expect(next.mcpServers?.other).toEqual(other);
    expect(needsKimiMcpUpdate(next)).toBe(false);
  });

  it("adds serena to an empty config", () => {
    const next = applyKimiMcp({});
    expect(() =>
      expectOmaSerenaEntry(next.mcpServers?.serena, "ide"),
    ).not.toThrow();
  });

  it("leaves chrome-devtools out unless the browser is opted in", () => {
    // Browser tooling costs processes in every concurrent agent session, so it
    // is opt-in via `mcp.devtools_browsers` rather than always-on.
    expect(applyKimiMcp({}).mcpServers?.["chrome-devtools"]).toBeUndefined();
    expect(
      applyKimiMcp({}, true).mcpServers?.["chrome-devtools"]?.command,
    ).toBe("npx");
  });

  it("does not consider a missing chrome-devtools stale when opted out", () => {
    const applied = applyKimiMcp({});
    expect(needsKimiMcpUpdate(applied)).toBe(false);
    expect(needsKimiMcpUpdate(applied, true)).toBe(true);
  });

  it("preserves a user's own MCP servers", () => {
    const next = applyKimiMcp({
      mcpServers: { custom: { command: "my-server" } },
    });
    expect(next.mcpServers?.custom?.command).toBe("my-server");
    expect(next.mcpServers?.serena).toBeDefined();
  });

  it("needsKimiMcpUpdate is true for empty/missing serena, false once applied", () => {
    expect(needsKimiMcpUpdate({})).toBe(true);
    expect(needsKimiMcpUpdate(applyKimiMcp({}))).toBe(false);
  });

  it("disables the serena web dashboard in stdio form", () => {
    // The bridge form has no dashboard flag to set — the shared daemon it
    // starts passes --open-web-dashboard false itself.
    const stdio = serenaMcpEntry("ide", "stdio");
    const idx = stdio.args.indexOf("--open-web-dashboard");
    expect(idx).toBeGreaterThan(-1);
    expect(stdio.args[idx + 1]).toBe("false");
  });
});

describe("installKimiMcp — global mode (HOME)", () => {
  let kimiHomeDir: string;

  beforeEach(() => {
    kimiHomeDir = mkdtempSync(join(tmpdir(), "oma-kimi-mcp-"));
    vi.stubEnv("KIMI_CODE_HOME", kimiHomeDir);
    setInstallContext({ installRoot: kimiHomeDir, mode: "global" });
  });

  afterEach(() => {
    _resetInstallContext();
    vi.unstubAllEnvs();
    rmSync(kimiHomeDir, { recursive: true, force: true });
  });

  it("skips with a reason when ~/.kimi-code does not exist", () => {
    rmSync(kimiHomeDir, { recursive: true, force: true });
    const result = installKimiMcp(kimiHomeDir);
    expect(result.installed).toBe(false);
    expect(result.reason).toContain("kimi login");
  });

  it("writes ~/.kimi-code/mcp.json with serena", () => {
    const result = installKimiMcp(kimiHomeDir);
    expect(result.installed).toBe(true);
    expect(result.path).toBe(join(kimiHomeDir, "mcp.json"));
    const parsed = JSON.parse(
      readFileSync(join(kimiHomeDir, "mcp.json"), "utf-8"),
    );
    expectOmaSerenaEntry(parsed.mcpServers.serena, "ide");
  });

  it("is idempotent and preserves user servers", () => {
    writeFileSync(
      join(kimiHomeDir, "mcp.json"),
      JSON.stringify({ mcpServers: { custom: { command: "x" } } }),
    );
    installKimiMcp(kimiHomeDir);
    installKimiMcp(kimiHomeDir);
    const parsed = JSON.parse(
      readFileSync(join(kimiHomeDir, "mcp.json"), "utf-8"),
    );
    expect(parsed.mcpServers.custom.command).toBe("x");
    expect(parsed.mcpServers.serena).toBeDefined();
  });
});

describe("installKimiMcp — project mode (in-project)", () => {
  let projectDir: string;

  beforeEach(() => {
    projectDir = mkdtempSync(join(tmpdir(), "oma-kimi-proj-"));
    setInstallContext({ installRoot: projectDir, mode: "project" });
  });

  afterEach(() => {
    _resetInstallContext();
    rmSync(projectDir, { recursive: true, force: true });
  });

  it("preserves an explicitly configured remote bridge", () => {
    const configPath = join(projectDir, ".kimi-code", "mcp.json");
    mkdirSync(join(projectDir, ".kimi-code"));
    const original = JSON.stringify({
      mcpServers: {
        serena: {
          command: "oma",
          args: [
            "bridge",
            "https://serena.example.com/mcp",
            "--context",
            "oma",
          ],
          env: { OMA_BRIDGE_TEST: "preserved" },
          timeout: 120,
        },
      },
    });
    writeFileSync(configPath, original);

    expect(installKimiMcp(projectDir)).toEqual({
      installed: true,
      path: configPath,
    });
    expect(readFileSync(configPath, "utf-8")).toBe(original);
  });

  it("writes <cwd>/.kimi-code/mcp.json without needing ~/.kimi-code", () => {
    const result = installKimiMcp(projectDir);
    expect(result.installed).toBe(true);
    const expectedPath = join(projectDir, ".kimi-code", "mcp.json");
    expect(result.path).toBe(expectedPath);
    expect(existsSync(expectedPath)).toBe(true);
    const parsed = JSON.parse(readFileSync(expectedPath, "utf-8"));
    expectOmaSerenaEntry(parsed.mcpServers.serena, "ide");
  });
});
