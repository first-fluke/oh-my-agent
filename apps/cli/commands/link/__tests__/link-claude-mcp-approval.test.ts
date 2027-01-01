import { execFileSync } from "node:child_process";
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

/**
 * Regression: Esc on Claude Code's "new MCP servers found in this project"
 * dialog writes every pending `.mcp.json` server — the code server included —
 * into `.claude/settings.local.json` `disabledMcpjsonServers`, and the
 * code-intelligence guard then denies native search with that server gone. link
 * (and so install/update) re-approves only the configured provider.
 * HOME-scoped writers are stubbed so the test never touches the real HOME.
 */

// Host trust writes HOME files (~/.codex, ~/.cursor, ~/.pi, …).
// Writes HOME files (~/.claude/settings.json).
vi.mock("../../../vendors/host-settings.js", () => ({
  syncHostSettings: () => [],
}));
vi.mock("../../../vendors/host-trust.js", () => ({
  hostTrustSteps: vi.fn(() => []),
}));
vi.mock("../../../vendors/claude/trust.js", () => ({
  claudeJsonPath: () => "/nonexistent/.claude.json",
  ensureClaudeWorkspaceTrust: vi.fn(() => ({
    changed: false,
    alreadyTrusted: true,
  })),
}));

import {
  _resetInstallContext,
  setInstallContext,
} from "../../../platform/install-context.js";
import { link } from "../run.js";

describe("link re-approves the code-intelligence server for Claude Code", () => {
  let root: string;
  const originalCwd = process.cwd();
  let localSettings: string;

  beforeEach(() => {
    _resetInstallContext();
    root = mkdtempSync(join(tmpdir(), "oma-link-claude-approval-"));
    mkdirSync(join(root, ".agents", "rules"), { recursive: true });
    writeFileSync(
      join(root, ".agents", "oma-config.yaml"),
      "vendors:\n  - claude\n",
    );
    execFileSync("git", ["init", "--quiet"], { cwd: root, stdio: "ignore" });
    setInstallContext({ installRoot: root, mode: "project" });
    process.chdir(root);
    localSettings = join(root, ".claude", "settings.local.json");
  });

  afterEach(() => {
    process.chdir(originalCwd);
    _resetInstallContext();
    vi.restoreAllMocks();
    rmSync(root, { recursive: true, force: true });
  });

  function writeLocal(value: unknown): void {
    mkdirSync(join(root, ".claude"), { recursive: true });
    writeFileSync(localSettings, JSON.stringify(value, null, 2));
  }

  it("moves only oma-code from the rejected list to the approved list", () => {
    writeLocal({
      permissions: { allow: ["Bash(ls)"] },
      disabledMcpjsonServers: ["context7", "oma-code"],
    });

    link({ quiet: true });

    expect(JSON.parse(readFileSync(localSettings, "utf-8"))).toEqual({
      permissions: { allow: ["Bash(ls)"] },
      disabledMcpjsonServers: ["context7"],
      enabledMcpjsonServers: ["oma-code"],
    });
  });

  it("approves the selected Serena server and only its discovery tools", () => {
    mkdirSync(join(root, ".agents", "hooks"));
    writeFileSync(
      join(root, ".agents", "oma-config.yaml"),
      "vendors: [claude]\nproviders: {code_intelligence: serena}\n",
    );
    writeLocal({ disabledMcpjsonServers: ["serena", "oma-code"] });
    link({ quiet: true });
    expect(JSON.parse(readFileSync(localSettings, "utf8"))).toEqual({
      disabledMcpjsonServers: ["oma-code"],
      enabledMcpjsonServers: ["serena"],
    });
    const { permissions } = JSON.parse(
      readFileSync(join(root, ".claude/settings.json"), "utf8"),
    );
    expect(permissions.allow).toContain("mcp__serena__search_for_pattern");
    expect(permissions.allow).toContain("mcp__serena__find_symbol");
    expect(permissions.allow).not.toContain("mcp__serena__*");
    expect(permissions.allow).not.toContain("mcp__oma-code__*");
  });

  it("does not create settings.local.json when Claude has not", () => {
    link({ quiet: true });

    expect(existsSync(localSettings)).toBe(false);
  });

  it("leaves an unparseable settings.local.json byte-identical", () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
    mkdirSync(join(root, ".claude"), { recursive: true });
    const broken = '{ "disabledMcpjsonServers": ["oma-code"]';
    writeFileSync(localSettings, broken);

    link({ quiet: true });

    expect(readFileSync(localSettings, "utf-8")).toBe(broken);
    expect(warn.mock.calls.map((call) => String(call[0])).join("\n")).toContain(
      localSettings,
    );
  });
});
