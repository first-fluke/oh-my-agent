import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

// Lets a test point `homedir()` at a temp dir; `null` = real homedir.
const osMock = vi.hoisted(() => ({ home: null as string | null }));
vi.mock("node:os", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:os")>();
  return {
    ...actual,
    homedir: () => osMock.home ?? actual.homedir(),
  };
});

let configuredVendorsForTest: string[] = [];

vi.mock("../../../platform/rules.js", () => ({
  applyCursorRules: vi.fn(() => []),
  mergeRulesIndexForVendor: vi.fn(() => true),
  vendorDocFile: vi.fn((vendor: string) =>
    ["claude", "codex", "cursor", "qwen", "pi"].includes(vendor)
      ? "AGENTS.md"
      : undefined,
  ),
}));

vi.mock("../../../vendors/host-settings.js", () => ({
  syncHostSettings: vi.fn(() => []),
}));
vi.mock("../../../platform/host-mcp.js", () => ({
  seedHostMcp: vi.fn(() => []),
}));
vi.mock("../../../vendors/remote-mcp.js", () => ({
  syncRemoteMcp: vi.fn(() => ({ written: [], notes: [] })),
}));
// The MCP writers throw on a name that is no host; this file is about the
// check before them.
vi.mock("../../../platform/provider-mcp.js", () => ({
  syncProviderMcp: vi.fn(() => []),
}));
vi.mock("../../../vendors/browser-mcp.js", () => ({
  syncBrowserMcp: vi.fn(() => []),
}));

vi.mock("../../../platform/pi-extension-composer.js", () => ({
  installPiExtension: vi.fn(),
}));

vi.mock("../../../platform/skills-installer.js", () => ({
  createVendorSymlinks: vi.fn(() => ({
    created: [],
    skipped: [],
    removed: [],
  })),
  createVendorWorkflowSymlinks: vi.fn(() => ({ created: [], skipped: [] })),
  createGlobalSkillDiscoveryLinks: vi.fn(() => []),
  detectExistingCliSymlinkDirs: vi.fn(() => []),
  getInstalledSkillNames: vi.fn(() => []),
  getInstalledWorkflowNames: vi.fn(() => []),
  installCopilotWorkflowPrompts: vi.fn(),
  installPiPromptTemplates: vi.fn(() => []),
  isHookVendor: vi.fn((v: string) =>
    ["claude", "codex", "cursor", "qwen"].includes(v),
  ),
  isExtensionVendor: vi.fn((v: string) => v === "pi"),
  readVendorsFromConfig: vi.fn(() => configuredVendorsForTest),
  vendorRequiresHomeConsent: vi.fn((cli: string) => cli === "hermes"),
  vendorSkillsDir: vi.fn(
    (cli: string, root: string) => `${root}/.${cli}/skills`,
  ),
}));

vi.mock("../../../platform/vendor-adapter.js", () => ({
  installVendorAdaptations: vi.fn(),
}));

vi.mock("../../../utils/config.js", () => ({
  loadOmaConfig: vi.fn(() => null),
  isTelemetryEnabled: vi.fn(() => false),
  loadDevToolsBrowsers: vi.fn(() => undefined),
  loadSerenaConfig: vi.fn(() => ({
    mode: "stdio",
    autoUpdate: true,
    trustAllProjects: true,
  })),
  serenaTransportMode: vi.fn(() => "stdio"),
}));

vi.mock("../../../vendors/antigravity/hud.js", () => ({
  installAntigravityHud: vi.fn(() => ({ installed: true })),
  refreshProjectAgyHooks: vi.fn(() => undefined),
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
vi.mock("../../../vendors/qwen/hook-approvals.js", () => ({
  ensureQwenHookApproval: vi.fn(() => ({
    changed: false,
    alreadyApproved: true,
    path: "/tmp/hookApprovals.json",
  })),
  qwenHookApprovalsPath: vi.fn(() => "/tmp/hookApprovals.json"),
}));

import * as providerMcp from "../../../platform/provider-mcp.js";
import * as skills from "../../../platform/skills-installer.js";
import * as vendorAdapter from "../../../platform/vendor-adapter.js";
import * as remoteMcp from "../../../vendors/remote-mcp.js";
import { link } from "../run.js";

describe("link with a name that is no host", () => {
  const tempRoots: string[] = [];
  const originalCwd = process.cwd();

  beforeEach(() => {
    configuredVendorsForTest = [];
    vi.clearAllMocks();
    process.exitCode = 0;
    osMock.home = mkdtempSync(join(tmpdir(), "oma-link-unknown-home-"));
    tempRoots.push(osMock.home);
  });

  afterEach(() => {
    process.chdir(originalCwd);
    process.exitCode = 0;
    vi.restoreAllMocks();
    for (const root of tempRoots) {
      rmSync(root, {
        recursive: true,
        force: true,
        maxRetries: 5,
        retryDelay: 100,
      });
    }
    tempRoots.length = 0;
  });

  function spyError() {
    return vi.spyOn(console, "error").mockImplementation(() => {});
  }

  function makeProject(vendors: string[]): string {
    const root = mkdtempSync(join(tmpdir(), "oma-link-unknown-"));
    tempRoots.push(root);
    mkdirSync(join(root, ".agents"), { recursive: true });
    writeFileSync(
      join(root, ".agents", "oma-config.yaml"),
      `vendors:\n${vendors.map((v) => `  - ${v}`).join("\n")}\n`,
      "utf-8",
    );
    configuredVendorsForTest = vendors;
    return root;
  }

  it.each([true, false])(
    "stops before the first write, also in a preview (dryRun: %s)",
    (dryRun) => {
      const root = makeProject(["claude"]);
      process.chdir(root);
      const consoleError = spyError();

      const result = link({
        quiet: true,
        dryRun,
        vendorFilter: ["gemini"],
        rejectUnknownHosts: true,
      });

      expect(result.plan).toEqual([]);
      expect(process.exitCode).toBe(1);
      expect(consoleError).toHaveBeenCalledTimes(1);
      expect(String(consoleError.mock.calls[0]?.[0])).toContain(
        "Unknown host: gemini. OMA knows: antigravity, claude,",
      );
      expect(vendorAdapter.installVendorAdaptations).not.toHaveBeenCalled();
      expect(skills.createVendorSymlinks).not.toHaveBeenCalled();
      expect(providerMcp.syncProviderMcp).not.toHaveBeenCalled();
      expect(remoteMcp.syncRemoteMcp).not.toHaveBeenCalled();
      expect(existsSync(join(root, ".gitignore"))).toBe(false);
    },
  );

  it("names several unknown hosts in one message", () => {
    const root = makeProject(["claude"]);
    process.chdir(root);
    const consoleError = spyError();

    link({
      quiet: true,
      vendorFilter: ["claude", "gemini", "foo"],
      rejectUnknownHosts: true,
    });

    expect(process.exitCode).toBe(1);
    expect(consoleError).toHaveBeenCalledTimes(1);
    expect(String(consoleError.mock.calls[0]?.[0])).toContain(
      "Unknown hosts: gemini and foo.",
    );
  });

  it("links a known name as before", () => {
    const root = makeProject(["claude"]);
    process.chdir(root);
    const consoleError = spyError();

    const result = link({
      quiet: true,
      vendorFilter: ["claude"],
      rejectUnknownHosts: true,
    });

    expect(result.vendors).toEqual(["claude"]);
    expect(process.exitCode).toBe(0);
    expect(consoleError).not.toHaveBeenCalled();
  });

  it("does not check the names of a project's settings", () => {
    // What install and update pass: an old name there must not stop the run.
    const root = makeProject(["claude"]);
    process.chdir(root);
    const consoleError = spyError();

    const result = link({ quiet: true, vendorFilter: ["gemini"] });

    expect(process.exitCode).toBe(0);
    expect(consoleError).not.toHaveBeenCalled();
    expect(remoteMcp.syncRemoteMcp).toHaveBeenCalledWith(
      expect.any(String),
      ["gemini"],
      expect.anything(),
    );
    expect(result.plan.length).toBeGreaterThan(0);
  });
});
