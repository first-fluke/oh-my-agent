import {
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../utils/safe-write.js", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../../../utils/safe-write.js")>()),
  safeWriteJson: vi.fn(),
}));

// #788 — lets a test point `homedir()` at a temp dir so the HOME guard can be
// exercised without touching the developer's real HOME. `null` = real homedir.
const osMock = vi.hoisted(() => ({ home: null as string | null }));
vi.mock("node:os", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:os")>();
  return {
    ...actual,
    homedir: () => osMock.home ?? actual.homedir(),
  };
});

let configuredVendorsForTest: string[] = [];
let agyInstalledResult: { installed: boolean; reason?: string } = {
  installed: true,
};

vi.mock("../../../platform/rules.js", () => ({
  applyCursorRules: vi.fn(() => []),
  mergeRulesIndexForVendor: vi.fn(() => true),
  vendorDocFile: vi.fn((vendor: string) =>
    ["claude", "codex", "cursor", "qwen", "pi"].includes(vendor)
      ? "AGENTS.md"
      : undefined,
  ),
}));

vi.mock("../../../platform/pi-extension-composer.js", () => ({
  installPiExtension: vi.fn(),
}));

vi.mock("../../../platform/pi-prompts.js", () => ({
  installPiPromptTemplates: vi.fn(() => []),
}));

vi.mock("../../../platform/skills-installer.js", () => ({
  createVendorSymlinks: vi.fn(() => ({
    created: [],
    skipped: [],
    removed: [],
  })),
  createVendorWorkflowSymlinks: vi.fn(() => ({ created: [], skipped: [] })),
  createGlobalSkillDiscoveryLinks: vi.fn(() => []),
  createCliSymlinks: vi.fn(() => ({ created: [], skipped: [], removed: [] })),
  detectExistingCliSymlinkDirs: vi.fn(() => []),
  applyCursorMcpConfig: vi.fn(),
  getInstalledSkillNames: vi.fn(() => []),
  getInstalledWorkflowNames: vi.fn(() => []),
  installCopilotWorkflowPrompts: vi.fn(),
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
  vendorAutoUpdatePreference: vi.fn(() => undefined),
}));

vi.mock("../../../vendors/antigravity/hud.js", () => ({
  installAntigravityHud: vi.fn(() => agyInstalledResult),
  refreshProjectAgyHooks: vi.fn(() => undefined),
}));

vi.mock("../../../vendors/claude/mcp.js", () => ({
  applyClaudeMcp: vi.fn((mcp: unknown) => mcp),
  needsClaudeMcpUpdate: vi.fn(() => false),
}));

vi.mock("../../../vendors/claude/settings.js", () => ({
  applyClaudeSettings: vi.fn(),
  claudeAttributionEnabled: vi.fn(() => true),
  needsClaudeSettingsUpdate: vi.fn(() => false),
}));

// Stub workspace trust so link() never touches the real ~/.claude.json. The
// merge logic itself is covered by vendors/claude/trust.test.ts.
// Host trust writes HOME files (~/.codex, ~/.cursor, ~/.pi, …).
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
vi.mock("../../../vendors/claude/user-settings.js", () => ({
  claudeUserSettingsPath: () => "/nonexistent/.claude/settings.json",
  checkClaudeFeedbackDraftsSetting: vi.fn(() => ({
    changed: false,
    warned: false,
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

vi.mock("../../../vendors/codex/settings.js", () => ({
  applyCodexSettings: vi.fn((s: unknown) => s),
  needsCodexSettingsUpdate: vi.fn(() => false),
  parseCodexConfig: vi.fn(() => ({})),
  serializeCodexConfig: vi.fn(() => ""),
}));

vi.mock("../../../vendors/grok/settings.js", () => ({
  applyGrokTelemetryConfig: vi.fn(),
  needsGrokTelemetryUpdate: vi.fn(() => false),
}));

vi.mock("../../../vendors/limits.js", () => ({
  syncVendorLimits: vi.fn(() => []),
}));

vi.mock("../../../vendors/qwen/settings.js", () => ({
  applyQwenSettings: vi.fn((s: unknown) => s),
  needsQwenSettingsUpdate: vi.fn(() => false),
}));

// Keep link() independent of the developer's real ~/.qwen/settings.json.
vi.mock("../../../vendors/qwen/user-settings.js", () => ({
  hasUserQwenModelProviders: vi.fn(() => false),
  checkQwenFolderTrustSetting: vi.fn(() => ({
    changed: false,
    warned: false,
  })),
}));

import {
  _resetInstallContext,
  setInstallContext,
} from "../../../platform/install-context.js";
import * as piExtension from "../../../platform/pi-extension-composer.js";
import * as piPrompts from "../../../platform/pi-prompts.js";
import * as rules from "../../../platform/rules.js";
import * as skills from "../../../platform/skills-installer.js";
import * as vendorAdapter from "../../../platform/vendor-adapter.js";
import * as safeWrite from "../../../utils/safe-write.js";
import * as antigravity from "../../../vendors/antigravity/hud.js";
import * as claudeMcp from "../../../vendors/claude/mcp.js";
import * as claudeUserSettings from "../../../vendors/claude/user-settings.js";
import * as grok from "../../../vendors/grok/settings.js";
import * as hostTrust from "../../../vendors/host-trust.js";
import * as qwen from "../../../vendors/qwen/settings.js";
import { link } from "../run.js";

describe("link kernel", () => {
  const tempRoots: string[] = [];
  const originalCwd = process.cwd();

  beforeEach(() => {
    configuredVendorsForTest = [];
    agyInstalledResult = { installed: true };
    vi.clearAllMocks();
    osMock.home = mkdtempSync(join(tmpdir(), "oma-link-native-home-"));
    tempRoots.push(osMock.home);
  });

  afterEach(() => {
    process.chdir(originalCwd);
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

  function makeProject(vendors: string[]): string {
    const root = mkdtempSync(join(tmpdir(), "oma-link-test-"));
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

  describe("contract", () => {
    it("returns a LinkResult struct", () => {
      const projectDir = makeProject(["claude"]);
      process.chdir(projectDir);

      const result = link({ quiet: true });

      expect(result).toMatchObject({
        vendors: expect.any(Array),
        agyInstalled: expect.any(Boolean),
        mergedDocs: expect.any(Array),
        symlinksCreated: expect.any(Array),
      });
    });

    it("returns empty result when no vendors are configured", () => {
      const projectDir = makeProject([]);
      process.chdir(projectDir);

      const result = link({ quiet: true });

      expect(result.vendors).toEqual([]);
      expect(result.agyInstalled).toBe(false);
    });

    it("exits with error when .agents/ is missing", () => {
      const root = mkdtempSync(join(tmpdir(), "oma-link-no-agents-"));
      tempRoots.push(root);
      process.chdir(root);

      const consoleError = vi
        .spyOn(console, "error")
        .mockImplementation(() => {});
      const result = link({ quiet: true });

      expect(result.vendors).toEqual([]);
      expect(process.exitCode).toBe(1);
      expect(consoleError).toHaveBeenCalled();

      consoleError.mockRestore();
      process.exitCode = 0;
    });
  });

  describe("vendor filter", () => {
    it("vendorFilter overrides config", () => {
      const projectDir = makeProject(["claude", "codex"]);
      process.chdir(projectDir);

      const result = link({ quiet: true, vendorFilter: ["claude"] });

      expect(result.vendors).toEqual(["claude"]);
      expect(vendorAdapter.installVendorAdaptations).toHaveBeenCalledWith(
        expect.stringContaining(projectDir),
        expect.stringContaining(projectDir),
        ["claude"],
      );
    });

    it("falls back to config when vendorFilter is omitted", () => {
      const projectDir = makeProject(["codex", "cursor"]);
      process.chdir(projectDir);

      const result = link({ quiet: true });

      expect(result.vendors).toEqual(["codex", "cursor"]);
    });

    it("treats an empty vendorFilter as an explicit empty selection", () => {
      const projectDir = makeProject(["claude", "codex"]);
      process.chdir(projectDir);

      const result = link({ quiet: true, vendorFilter: [] });

      expect(result.vendors).toEqual([]);
      expect(vendorAdapter.installVendorAdaptations).not.toHaveBeenCalled();
    });

    it("links pi-only projects through the extension path", () => {
      const projectDir = makeProject(["pi"]);
      process.chdir(projectDir);

      const result = link({ quiet: true });

      expect(piExtension.installPiExtension).toHaveBeenCalledWith(
        expect.stringContaining("oma-link-test-"),
        expect.stringContaining("oma-link-test-"),
      );
      expect(piPrompts.installPiPromptTemplates).toHaveBeenCalledWith(
        expect.stringContaining("oma-link-test-"),
        expect.stringContaining("oma-link-test-"),
      );
      expect(rules.mergeRulesIndexForVendor).toHaveBeenCalledWith(
        expect.stringContaining("oma-link-test-"),
        "pi",
        ["pi"],
        expect.stringContaining("oma-link-test-"),
      );
      expect(vendorAdapter.installVendorAdaptations).not.toHaveBeenCalled();
      expect(result.vendors).toEqual([]);
      expect(result.mergedDocs).toEqual(["AGENTS.md"]);
    });
  });

  describe("antigravity HOME wiring", () => {
    it("invokes installAntigravityHud when antigravity is in the vendor list", () => {
      const projectDir = makeProject(["claude", "antigravity"]);
      process.chdir(projectDir);

      const result = link({ quiet: true });

      expect(antigravity.installAntigravityHud).toHaveBeenCalledWith(
        expect.stringContaining(projectDir),
        expect.objectContaining({ telemetry: expect.any(Boolean) }),
      );
      expect(vendorAdapter.installVendorAdaptations).toHaveBeenCalledWith(
        expect.stringContaining(projectDir),
        expect.stringContaining(projectDir),
        ["claude"],
      );
      expect(result.agyInstalled).toBe(true);
    });

    it("does not invoke installAntigravityHud when antigravity is absent", () => {
      const projectDir = makeProject(["claude"]);
      process.chdir(projectDir);

      link({ quiet: true });

      expect(antigravity.installAntigravityHud).not.toHaveBeenCalled();
    });

    it("surfaces agySkipReason when HUD install skips", () => {
      agyInstalledResult = {
        installed: false,
        reason: "agy config dir not found",
      };
      const projectDir = makeProject(["claude", "antigravity"]);
      process.chdir(projectDir);

      const result = link({ quiet: true });

      expect(result.agyInstalled).toBe(false);
      expect(result.agySkipReason).toBe("agy config dir not found");
    });
  });

  describe("telemetry propagation", () => {
    it("threads explicit telemetry: true to vendor settings checkers", () => {
      const projectDir = makeProject(["qwen"]);
      process.chdir(projectDir);

      link({ quiet: true, telemetry: true });

      expect(qwen.needsQwenSettingsUpdate).toHaveBeenCalledWith(
        expect.anything(),
        { telemetry: true, userModelProviders: false },
      );
    });

    it("threads explicit telemetry: false to vendor settings checkers", () => {
      const projectDir = makeProject(["qwen"]);
      process.chdir(projectDir);

      link({ quiet: true, telemetry: false });

      expect(qwen.needsQwenSettingsUpdate).toHaveBeenCalledWith(
        expect.anything(),
        { telemetry: false, userModelProviders: false },
      );
    });

    it("skips Grok telemetry writes unless grok is selected", () => {
      const projectDir = makeProject(["claude"]);
      process.chdir(projectDir);

      link({ quiet: true, telemetry: false });

      expect(grok.needsGrokTelemetryUpdate).not.toHaveBeenCalled();
      expect(grok.applyGrokTelemetryConfig).not.toHaveBeenCalled();
    });
  });

  describe("quiet mode", () => {
    it("suppresses the standalone CLI summary in quiet mode", () => {
      const projectDir = makeProject(["claude"]);
      process.chdir(projectDir);

      const consoleLog = vi.spyOn(console, "log").mockImplementation(() => {});
      link({ quiet: true });
      expect(consoleLog).not.toHaveBeenCalled();

      consoleLog.mockRestore();
    });

    it("prints the standalone CLI summary when quiet is false", () => {
      const projectDir = makeProject(["claude"]);
      process.chdir(projectDir);

      const consoleLog = vi.spyOn(console, "log").mockImplementation(() => {});
      link({ quiet: false });
      expect(consoleLog).toHaveBeenCalled();

      consoleLog.mockRestore();
    });
  });

  describe("refreshSymlinks toggle", () => {
    it("does not call createVendorSymlinks when refreshSymlinks is false", () => {
      const projectDir = makeProject(["claude"]);
      process.chdir(projectDir);

      link({ quiet: true, refreshSymlinks: false });

      expect(skills.createVendorSymlinks).not.toHaveBeenCalled();
    });

    it("calls createVendorSymlinks by default when symlink dirs and skills exist", () => {
      (
        skills.detectExistingCliSymlinkDirs as unknown as ReturnType<
          typeof vi.fn
        >
      ).mockReturnValueOnce(["claude"]);
      (
        skills.getInstalledSkillNames as unknown as ReturnType<typeof vi.fn>
      ).mockReturnValueOnce(["oma-frontend"]);
      const projectDir = makeProject(["claude"]);
      process.chdir(projectDir);

      link({ quiet: true });

      expect(skills.createVendorSymlinks).toHaveBeenCalled();
    });
  });

  describe("doc merging", () => {
    it("returns mergedDocs for vendors that merged successfully", () => {
      const projectDir = makeProject(["claude", "codex"]);
      process.chdir(projectDir);

      const result = link({ quiet: true });

      // mergeRulesIndexForVendor is mocked to return true for all vendors,
      // and link dedupes by target file (AGENTS.md).
      expect(result.mergedDocs).toContain("AGENTS.md");
    });

    it("routes claude into the shared AGENTS.md and never touches CLAUDE.md", () => {
      const projectDir = makeProject(["claude"]);
      process.chdir(projectDir);

      const result = link({ quiet: true });

      expect(result.mergedDocs).toEqual(["AGENTS.md"]);
      const mergeCalls = (
        rules.mergeRulesIndexForVendor as unknown as ReturnType<typeof vi.fn>
      ).mock.calls;
      expect(mergeCalls.map((c: unknown[]) => c[1])).toEqual(["claude"]);
      expect(result.plan.some((e) => e.path.endsWith("CLAUDE.md"))).toBe(false);
    });

    it("appends @AGENTS.md to a user-owned CLAUDE.md that would shadow AGENTS.md", () => {
      const projectDir = makeProject(["claude"]);
      writeFileSync(join(projectDir, "CLAUDE.md"), "# Mine\n", "utf-8");
      process.chdir(projectDir);

      const result = link({ quiet: true });

      expect(readFileSync(join(projectDir, "CLAUDE.md"), "utf-8")).toBe(
        "# Mine\n\n@AGENTS.md\n",
      );
      expect(
        result.plan.find((e) => e.path.endsWith("CLAUDE.md"))?.reason,
      ).toBe("ensureAgentsMdImport");
    });

    it("leaves CLAUDE.md alone when it already imports AGENTS.md", () => {
      const projectDir = makeProject(["claude"]);
      writeFileSync(
        join(projectDir, "CLAUDE.md"),
        "# Mine\n\n@AGENTS.md\n",
        "utf-8",
      );
      process.chdir(projectDir);

      const result = link({ quiet: true });

      expect(readFileSync(join(projectDir, "CLAUDE.md"), "utf-8")).toBe(
        "# Mine\n\n@AGENTS.md\n",
      );
      expect(result.plan.some((e) => e.path.endsWith("CLAUDE.md"))).toBe(false);
    });

    it("does not touch CLAUDE.md when claude is not a configured vendor", () => {
      const projectDir = makeProject(["codex"]);
      writeFileSync(join(projectDir, "CLAUDE.md"), "# Mine\n", "utf-8");
      process.chdir(projectDir);

      link({ quiet: true });

      expect(readFileSync(join(projectDir, "CLAUDE.md"), "utf-8")).toBe(
        "# Mine\n",
      );
    });
  });

  describe("safeWriteJson routing", () => {
    it("calls safeWriteJson for Claude .mcp.json (NOT .claude.json) when update is needed", () => {
      (
        claudeMcp.needsClaudeMcpUpdate as ReturnType<typeof vi.fn>
      ).mockReturnValueOnce(true);

      const projectDir = makeProject(["claude"]);
      process.chdir(projectDir);

      link({ quiet: true });

      const calls = (
        safeWrite.safeWriteJson as ReturnType<typeof vi.fn>
      ).mock.calls.map((args: unknown[]) => args[0] as string);
      const mcpCall = calls.find((p: string) => p.endsWith(".mcp.json"));
      expect(mcpCall).toBeDefined();
      const forbidden = calls.find((p: string) => p.endsWith(".claude.json"));
      expect(forbidden).toBeUndefined();
    });

    it("writes Qwen settings with automatic memory disabled when missing", async () => {
      const actual = await vi.importActual<
        typeof import("../../../vendors/qwen/settings.js")
      >("../../../vendors/qwen/settings.js");
      vi.mocked(qwen.needsQwenSettingsUpdate).mockImplementationOnce(
        actual.needsQwenSettingsUpdate,
      );
      vi.mocked(qwen.applyQwenSettings).mockImplementationOnce(
        actual.applyQwenSettings,
      );

      const projectDir = makeProject(["qwen"]);
      process.chdir(projectDir);

      link({ quiet: true });

      expect(safeWrite.safeWriteJson).toHaveBeenCalledWith(
        join(realpathSync(projectDir), ".qwen", "settings.json"),
        expect.objectContaining({
          memory: {
            enableManagedAutoMemory: false,
            enableManagedAutoDream: false,
          },
        }),
      );
    });

    it("never calls safeWriteJson with .claude.json for any vendor", () => {
      const projectDir = makeProject(["claude", "qwen", "codex"]);
      process.chdir(projectDir);

      link({ quiet: true });

      const calls = (
        safeWrite.safeWriteJson as ReturnType<typeof vi.fn>
      ).mock.calls.map((args: unknown[]) => args[0] as string);
      const forbidden = calls.find((p: string) => p.endsWith(".claude.json"));
      expect(forbidden).toBeUndefined();
    });
  });

  // Regression — #788: `cd $HOME && oma link claude` on a global install treated
  // HOME as a project root and rewrote ~/.claude/settings.json (the GLOBAL
  // Claude settings) with $CLAUDE_PROJECT_DIR hook paths, breaking every hook
  // and the statusline in every project without its own .claude/hooks/.
  describe("HOME guard (#788)", () => {
    afterEach(() => {
      osMock.home = null;
      process.exitCode = undefined;
    });

    it("refuses a project-mode link whose root is HOME and points at --global", () => {
      const homeRoot = makeProject(["claude"]);
      osMock.home = homeRoot;
      process.chdir(homeRoot);
      _resetInstallContext();
      setInstallContext({ installRoot: homeRoot, mode: "project" });
      const consoleError = vi
        .spyOn(console, "error")
        .mockImplementation(() => {});

      const result = link({ quiet: true });

      expect(result.vendors).toEqual([]);
      expect(result.plan).toEqual([]);
      expect(process.exitCode).toBe(1);
      expect(consoleError).toHaveBeenCalledTimes(1);
      expect(String(consoleError.mock.calls[0]?.[0])).toContain("--global");
      expect(vendorAdapter.installVendorAdaptations).not.toHaveBeenCalled();
      consoleError.mockRestore();
    });

    it("still reconciles HOME in global mode", () => {
      const homeRoot = makeProject(["claude"]);
      osMock.home = homeRoot;
      process.chdir(homeRoot);
      _resetInstallContext();
      setInstallContext({ installRoot: homeRoot, mode: "global" });

      const result = link({ quiet: true });

      expect(result.vendors).toEqual(["claude"]);
      expect(process.exitCode).not.toBe(1);
    });

    it("does not gate callers that pass an explicit root (install/update own their consent)", () => {
      const homeRoot = makeProject(["claude"]);
      osMock.home = homeRoot;
      _resetInstallContext();
      setInstallContext({ installRoot: homeRoot, mode: "project" });

      const result = link({ root: homeRoot, quiet: true });

      expect(result.vendors).toEqual(["claude"]);
      expect(process.exitCode).not.toBe(1);
    });
  });

  // Regression — #658: link() hardcoded process.cwd() as both source and target,
  // so `oma link --global` from any directory other than $HOME silently
  // reconciled the wrong root (or no-op'd when that root had no .agents/).
  describe("install-root resolution (#658)", () => {
    it("refreshes common discovery links for a global extension-only installation", () => {
      const root = makeProject(["pi"]);
      _resetInstallContext();
      setInstallContext({ installRoot: root, mode: "global" });
      link({ quiet: true });
      expect(skills.createGlobalSkillDiscoveryLinks).toHaveBeenCalledWith(root);
      expect(piExtension.installPiExtension).toHaveBeenCalledWith(
        root,
        osMock.home,
      );
    });
    it("reconciles the global install root, not the cwd, in global mode", () => {
      const homeRoot = makeProject(["claude"]);
      const unrelatedProject = mkdtempSync(join(tmpdir(), "oma-link-cwd-"));
      tempRoots.push(unrelatedProject);
      process.chdir(unrelatedProject);
      _resetInstallContext();
      setInstallContext({ installRoot: homeRoot, mode: "global" });

      const result = link({ quiet: true });

      expect(result.vendors).toEqual(["claude"]);
      expect(vendorAdapter.installVendorAdaptations).toHaveBeenCalledWith(
        homeRoot,
        osMock.home,
        ["claude"],
      );
    });

    it("does not fail when cwd has no .agents/ but the global root does", () => {
      const homeRoot = makeProject(["claude"]);
      const unrelatedProject = mkdtempSync(join(tmpdir(), "oma-link-cwd-"));
      tempRoots.push(unrelatedProject);
      process.chdir(unrelatedProject);
      _resetInstallContext();
      setInstallContext({ installRoot: homeRoot, mode: "global" });

      const consoleError = vi
        .spyOn(console, "error")
        .mockImplementation(() => {});
      link({ quiet: true });

      expect(consoleError).not.toHaveBeenCalled();
      expect(process.exitCode).not.toBe(1);
      consoleError.mockRestore();
    });

    it("uses the project install root in project mode", () => {
      const projectRoot = makeProject(["claude"]);
      _resetInstallContext();
      setInstallContext({ installRoot: projectRoot, mode: "project" });
      // cwd deliberately left elsewhere — the resolved root must still win.
      const elsewhere = mkdtempSync(join(tmpdir(), "oma-link-elsewhere-"));
      tempRoots.push(elsewhere);
      process.chdir(elsewhere);

      link({ quiet: true });

      expect(vendorAdapter.installVendorAdaptations).toHaveBeenCalledWith(
        projectRoot,
        projectRoot,
        ["claude"],
      );
    });

    it("an explicit root option overrides the install context", () => {
      const explicitRoot = makeProject(["claude"]);
      const contextRoot = mkdtempSync(join(tmpdir(), "oma-link-ctx-"));
      tempRoots.push(contextRoot);
      _resetInstallContext();
      setInstallContext({ installRoot: contextRoot, mode: "global" });

      link({ quiet: true, root: explicitRoot });

      expect(vendorAdapter.installVendorAdaptations).toHaveBeenCalledWith(
        explicitRoot,
        osMock.home,
        ["claude"],
      );
    });

    it("names the searched root when .agents/ is missing", () => {
      const empty = mkdtempSync(join(tmpdir(), "oma-link-missing-"));
      tempRoots.push(empty);
      _resetInstallContext();
      setInstallContext({ installRoot: empty, mode: "global" });

      const consoleError = vi
        .spyOn(console, "error")
        .mockImplementation(() => {});
      link({ quiet: true });

      expect(String(consoleError.mock.calls[0]?.[0])).toContain(empty);
      consoleError.mockRestore();
      process.exitCode = 0;
    });
  });

  describe("codex hook-trust notice", () => {
    // installVendorAdaptations is mocked to write .codex/hooks.json, so the
    // link kernel can detect the create/change and emit the trust reminder.
    function writeCodexHooksOnInstall(contents: string): void {
      (
        vendorAdapter.installVendorAdaptations as ReturnType<typeof vi.fn>
      ).mockImplementation(() => {
        const hooksPath = join(process.cwd(), ".codex", "hooks.json");
        mkdirSync(join(process.cwd(), ".codex"), { recursive: true });
        writeFileSync(hooksPath, contents, "utf-8");
      });
    }

    it("prints the trust reminder when .codex/hooks.json is created", () => {
      const projectDir = makeProject(["codex"]);
      process.chdir(projectDir);
      writeCodexHooksOnInstall('{"hooks":{}}');
      const logSpy = vi.spyOn(console, "log").mockImplementation(() => {});

      link({ quiet: true });

      const logged = logSpy.mock.calls.map((c) => String(c[0])).join("\n");
      expect(logged).toContain("Codex hooks installed/updated");
      expect(logged).toContain("/hooks");
      logSpy.mockRestore();
    });

    it("stays quiet when link recorded Codex trust for the hooks", () => {
      const projectDir = makeProject(["codex"]);
      process.chdir(projectDir);
      writeCodexHooksOnInstall('{"hooks":{}}');
      vi.mocked(hostTrust.hostTrustSteps).mockReturnValueOnce([
        {
          vendor: "codex",
          label: "codex: trusted oma hooks",
          target: "/nonexistent/config.toml",
          apply: () => ({ changed: true }),
        },
      ]);
      const logSpy = vi.spyOn(console, "log").mockImplementation(() => {});

      link({ quiet: true });

      const logged = logSpy.mock.calls.map((c) => String(c[0])).join("\n");
      expect(logged).not.toContain("Codex hooks installed/updated");
      logSpy.mockRestore();
    });

    it("names the reason when Codex trust could not be recorded", () => {
      const projectDir = makeProject(["codex"]);
      process.chdir(projectDir);
      writeCodexHooksOnInstall('{"hooks":{}}');
      vi.mocked(hostTrust.hostTrustSteps).mockReturnValueOnce([
        {
          vendor: "codex",
          label: "codex: trusted oma hooks",
          target: "/nonexistent/config.toml",
          apply: () => ({
            changed: false,
            reason: "config.toml: not valid TOML",
          }),
        },
      ]);
      const logSpy = vi.spyOn(console, "log").mockImplementation(() => {});

      link({ quiet: true });

      const logged = logSpy.mock.calls.map((c) => String(c[0])).join("\n");
      expect(logged).toContain("not trusted (config.toml: not valid TOML)");
      logSpy.mockRestore();
    });

    it("does not print the notice when hooks.json is unchanged", () => {
      const projectDir = makeProject(["codex"]);
      process.chdir(projectDir);
      const stable = '{"hooks":{"Stop":[]}}';
      mkdirSync(join(projectDir, ".codex"), { recursive: true });
      writeFileSync(join(projectDir, ".codex", "hooks.json"), stable, "utf-8");
      writeCodexHooksOnInstall(stable);
      const logSpy = vi.spyOn(console, "log").mockImplementation(() => {});

      link({ quiet: true });

      const logged = logSpy.mock.calls.map((c) => String(c[0])).join("\n");
      expect(logged).not.toContain("Codex hooks installed/updated");
      logSpy.mockRestore();
    });
  });

  describe("claude user settings (feedbackDrafts)", () => {
    const check = vi.mocked(
      claudeUserSettings.checkClaudeFeedbackDraftsSetting,
    );
    const planEntry = {
      path: "/nonexistent/.claude/settings.json",
      kind: "write",
      reason: "claude user settings (feedbackDrafts off)",
    };

    // Earlier blocks pin a global-mode context; start each test from none.
    beforeEach(() => {
      _resetInstallContext();
    });

    function logsOf(run: () => void): string {
      const logSpy = vi.spyOn(console, "log").mockImplementation(() => {});
      try {
        run();
        return logSpy.mock.calls.map((c) => String(c[0])).join("\n");
      } finally {
        logSpy.mockRestore();
      }
    }

    it("checks the HOME settings when claude is configured", () => {
      const projectDir = makeProject(["claude"]);
      process.chdir(projectDir);

      link({ quiet: true });

      expect(check).toHaveBeenCalledTimes(1);
      expect(check).toHaveBeenCalledWith(osMock.home, { dryRun: false });
    });

    it("applies to a global install too", () => {
      const projectDir = makeProject(["claude"]);
      setInstallContext({ installRoot: projectDir, mode: "global" });

      link({ quiet: true });

      expect(check).toHaveBeenCalledWith(osMock.home, { dryRun: false });
    });

    it("leaves the HOME settings alone when claude is not configured", () => {
      const projectDir = makeProject(["codex", "qwen"]);
      process.chdir(projectDir);

      link({ quiet: true });

      expect(check).not.toHaveBeenCalled();
    });

    it("records the write in the plan when the key was added", () => {
      const projectDir = makeProject(["claude"]);
      process.chdir(projectDir);
      check.mockReturnValueOnce({ changed: true, warned: false });

      const { plan } = link({ quiet: true });

      expect(plan).toContainEqual(planEntry);
    });

    it("previews the write under dryRun, in the read-only mode", () => {
      const projectDir = makeProject(["claude"]);
      process.chdir(projectDir);
      check.mockReturnValueOnce({ changed: true, warned: false });

      const logged = logsOf(() => {
        const { plan } = link({ quiet: false, dryRun: true });
        expect(plan).toContainEqual(planEntry);
      });

      expect(check).toHaveBeenCalledTimes(1);
      expect(check).toHaveBeenCalledWith(osMock.home, { dryRun: true });
      // Nothing was set, so nothing claims it was.
      expect(logged).not.toContain("set feedbackDrafts");
    });

    it("records nothing when there is nothing to change", () => {
      const projectDir = makeProject(["claude"]);
      process.chdir(projectDir);
      for (const result of [
        { changed: false, warned: false },
        { changed: false, warned: true },
        { changed: false, warned: false, reason: "settings file absent" },
      ]) {
        check.mockReturnValueOnce(result);
        const { plan } = link({ quiet: true });
        expect(plan.map((e) => e.reason)).not.toContain(planEntry.reason);
      }
    });

    it("reports the change it made", () => {
      const projectDir = makeProject(["claude"]);
      process.chdir(projectDir);
      check.mockReturnValueOnce({ changed: true, warned: false });

      const logged = logsOf(() => link({ quiet: false }));

      expect(logged).toContain('claude: set feedbackDrafts to "off"');
    });

    it("warns, and does not overwrite, when the user chose another value", () => {
      const projectDir = makeProject(["claude"]);
      process.chdir(projectDir);
      check.mockReturnValueOnce({ changed: false, warned: true });

      let plan: { reason: string }[] = [];
      const logged = logsOf(() => {
        plan = link({ quiet: false }).plan;
      });

      expect(logged).toContain(
        'claude: feedbackDrafts in /nonexistent/.claude/settings.json is not "off" — left as it is',
      );
      expect(plan.map((e) => e.reason)).not.toContain(planEntry.reason);
    });

    it("says nothing about a skipped file", () => {
      const projectDir = makeProject(["claude"]);
      process.chdir(projectDir);
      check.mockReturnValueOnce({
        changed: false,
        warned: false,
        reason: "could not parse settings.json",
      });

      const logged = logsOf(() => link({ quiet: false }));

      expect(logged).not.toContain("feedbackDrafts");
    });

    it("keeps the warning out of quiet runs (install, update)", () => {
      const projectDir = makeProject(["claude"]);
      process.chdir(projectDir);
      check.mockReturnValueOnce({ changed: false, warned: true });

      const logged = logsOf(() => link({ quiet: true }));

      expect(logged).not.toContain("feedbackDrafts");
    });
  });

  describe("dry-run", () => {
    // Earlier blocks pin a global-mode context; reset so the kernel resolves
    // project mode from cwd and the .gitignore step is in scope.
    beforeEach(() => {
      _resetInstallContext();
    });

    /** Recursively list paths under `dir`, relative and sorted, for diffing. */
    function snapshot(dir: string, prefix = ""): string[] {
      const out: string[] = [];
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const rel = prefix ? `${prefix}/${entry.name}` : entry.name;
        out.push(rel);
        if (entry.isDirectory()) {
          out.push(...snapshot(join(dir, entry.name), rel));
        }
      }
      return out.sort();
    }

    /**
     * Make the mocked adaptation step write a sentinel, so "nothing changed"
     * is a real signal: the temp project is not a git repo, so every unmocked
     * writer the kernel reaches would no-op anyway.
     */
    function writeSentinelOnInstall(): void {
      (
        vendorAdapter.installVendorAdaptations as ReturnType<typeof vi.fn>
      ).mockImplementation(() => {
        writeFileSync(join(process.cwd(), "sentinel.txt"), "written", "utf-8");
      });
    }

    it("writes nothing to disk", () => {
      const projectDir = makeProject(["claude", "codex", "cursor"]);
      process.chdir(projectDir);
      writeSentinelOnInstall();
      const before = snapshot(projectDir);

      link({ quiet: true, dryRun: true });

      expect(snapshot(projectDir)).toEqual(before);
      expect(snapshot(projectDir)).not.toContain("sentinel.txt");
    });

    it("invokes no vendor writer", () => {
      const projectDir = makeProject(["claude", "codex", "cursor", "pi"]);
      process.chdir(projectDir);

      link({ quiet: true, dryRun: true });

      expect(vendorAdapter.installVendorAdaptations).not.toHaveBeenCalled();
      expect(skills.createVendorSymlinks).not.toHaveBeenCalled();
      expect(skills.createVendorWorkflowSymlinks).not.toHaveBeenCalled();
      expect(skills.applyCursorMcpConfig).not.toHaveBeenCalled();
      expect(rules.applyCursorRules).not.toHaveBeenCalled();
      expect(rules.mergeRulesIndexForVendor).not.toHaveBeenCalled();
      expect(piExtension.installPiExtension).not.toHaveBeenCalled();
      expect(piPrompts.installPiPromptTemplates).not.toHaveBeenCalled();
      expect(antigravity.installAntigravityHud).not.toHaveBeenCalled();
      expect(safeWrite.safeWriteJson).not.toHaveBeenCalled();
    });

    it("reports the targets a real pass would touch", () => {
      const projectDir = makeProject(["claude", "cursor"]);
      process.chdir(projectDir);

      const { plan } = link({ quiet: true, dryRun: true });
      const reasons = plan.map((e) => e.reason).join("\n");
      // Compare by suffix: macOS resolves the temp root through /private,
      // so plan paths and `projectDir` differ by prefix.
      const endsWith = (name: string) =>
        plan.some((e) => e.path.endsWith(name));

      expect(plan.length).toBeGreaterThan(0);
      expect(reasons).toContain("installVendorAdaptations");
      expect(reasons).toContain("applyCursorRules");
      expect(endsWith("CLAUDE.md")).toBe(false);
      expect(endsWith("AGENTS.md")).toBe(true);
      expect(endsWith(".gitignore")).toBe(true);
    });

    it("records AGENTS.md at most once and never CLAUDE.md", () => {
      const projectDir = makeProject(["claude", "codex", "qwen", "pi"]);
      process.chdir(projectDir);

      const { plan } = link({ quiet: true, dryRun: true });
      const paths = plan.map((e) => e.path);
      const agents = paths.filter((p) => p.endsWith("AGENTS.md"));

      expect(agents).toHaveLength(1);
      expect(paths.some((p) => p.endsWith("CLAUDE.md"))).toBe(false);
    });

    it("leaves derived counters empty and defers to the plan", () => {
      const projectDir = makeProject(["claude"]);
      process.chdir(projectDir);

      const result = link({ quiet: true, dryRun: true });

      expect(result.mergedDocs).toEqual([]);
      expect(result.symlinksCreated).toEqual([]);
      expect(result.agyInstalled).toBe(false);
      expect(result.plan.length).toBeGreaterThan(0);
    });

    it("suppresses the codex hook-trust notice", () => {
      const projectDir = makeProject(["codex"]);
      process.chdir(projectDir);
      const logSpy = vi.spyOn(console, "log").mockImplementation(() => {});

      link({ quiet: true, dryRun: true });

      const logged = logSpy.mock.calls.map((c) => String(c[0])).join("\n");
      expect(logged).not.toContain("Codex hooks installed/updated");
      logSpy.mockRestore();
    });

    it("previews extension-only projects without writing", () => {
      const projectDir = makeProject(["pi"]);
      process.chdir(projectDir);
      const before = snapshot(projectDir);

      const { plan } = link({ quiet: true, dryRun: true });

      expect(snapshot(projectDir)).toEqual(before);
      expect(plan.map((e) => e.reason).join("\n")).toContain(
        "installPiExtension",
      );
    });

    it("still writes and populates the plan on a normal pass", () => {
      const projectDir = makeProject(["claude"]);
      process.chdir(projectDir);
      writeSentinelOnInstall();

      const result = link({ quiet: true });

      expect(vendorAdapter.installVendorAdaptations).toHaveBeenCalled();
      expect(result.plan.length).toBeGreaterThan(0);
      expect(snapshot(projectDir)).toContain("sentinel.txt");
    });
  });
});
