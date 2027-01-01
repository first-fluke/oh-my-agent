import {
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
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

// Covered by vendors/host-settings.test.ts and by platform/{host,provider}-mcp.test.ts.
vi.mock("../../../vendors/host-settings.js", () => ({
  syncHostSettings: vi.fn(() => []),
}));
vi.mock("../../../platform/host-mcp.js", () => ({
  seedHostMcp: vi.fn(() => []),
}));
vi.mock("../../../vendors/remote-mcp.js", () => ({
  syncRemoteMcp: vi.fn(() => ({ written: [], notes: [] })),
}));
vi.mock("../../../platform/provider-mcp.js", () => ({
  syncProviderMcp: vi.fn(() => []),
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
  detectExistingCliSymlinkDirs: vi.fn(() => []),
  getInstalledSkillNames: vi.fn(() => []),
  getInstalledWorkflowNames: vi.fn(() => []),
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

// Covered by link-old-entries.test.ts.
vi.mock("../../../platform/old-host-entries.js", async (importOriginal) => ({
  ...(await importOriginal<
    typeof import("../../../platform/old-host-entries.js")
  >()),
  findOldEntries: vi.fn(() => []),
  moveToSharedFolder: vi.fn(() => ({ removed: [], skipped: [] })),
}));

vi.mock("../../../platform/vendor-adapter.js", () => ({
  installVendorAdaptations: vi.fn(),
}));

vi.mock("../../../utils/config.js", () => ({
  loadOmaConfig: vi.fn(() => null),
  isTelemetryEnabled: vi.fn(() => false),
  loadDevToolsBrowsers: vi.fn(() => undefined),
}));

vi.mock("../../../vendors/antigravity/hud.js", () => ({
  installAntigravityHud: vi.fn(() => agyInstalledResult),
  refreshProjectAgyHooks: vi.fn(() => undefined),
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
vi.mock("../../../vendors/qwen/hook-approvals.js", () => ({
  ensureQwenHookApproval: vi.fn(() => ({
    changed: false,
    alreadyApproved: true,
    path: "/tmp/hookApprovals.json",
  })),
  qwenHookApprovalsPath: vi.fn(() => "/tmp/hookApprovals.json"),
}));

import {
  _resetInstallContext,
  setInstallContext,
} from "../../../platform/install-context.js";
import * as oldEntries from "../../../platform/old-host-entries.js";
import * as piExtension from "../../../platform/pi-extension-composer.js";
import * as rules from "../../../platform/rules.js";
import * as skills from "../../../platform/skills-installer.js";
import * as vendorAdapter from "../../../platform/vendor-adapter.js";
import * as safeWrite from "../../../utils/safe-write.js";
import * as antigravity from "../../../vendors/antigravity/hud.js";
import * as hostSettings from "../../../vendors/host-settings.js";
import * as hostTrust from "../../../vendors/host-trust.js";
import * as remoteMcp from "../../../vendors/remote-mcp.js";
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

  // Codex on Linux opens a folder only when it is there before a command starts.
  describe("folders for reports and notes", () => {
    const planned = (): string[] =>
      link({ quiet: true })
        .plan.filter((entry) => entry.reason === "ensureDirectory")
        .map((entry) => basename(entry.path));

    it("makes the ones that are missing", () => {
      const projectDir = makeProject(["claude"]);
      process.chdir(projectDir);

      expect(planned()).toEqual(["results", "state"]);
      expect(readdirSync(join(projectDir, ".agents"))).toEqual(
        expect.arrayContaining(["results", "state"]),
      );
      expect(planned()).toEqual([]);
    });

    it("leaves a file with that name alone", () => {
      const projectDir = makeProject(["claude"]);
      const file = join(projectDir, ".agents", "results");
      writeFileSync(file, "mine");
      process.chdir(projectDir);

      expect(planned()).toEqual(["state"]);
      expect(readFileSync(file, "utf-8")).toBe("mine");
    });

    it("makes none in a global install, which is no project", () => {
      const homeRoot = makeProject(["claude"]);
      setInstallContext({ installRoot: homeRoot, mode: "global" });

      const reasons = planned();
      _resetInstallContext();

      expect(reasons).toEqual([]);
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

  describe("host settings", () => {
    beforeEach(() => {
      _resetInstallContext();
    });

    it.each([true, false])(
      "passes telemetry: %s and the vendors on",
      (telemetry) => {
        const projectDir = makeProject(["qwen"]);
        process.chdir(projectDir);

        link({ quiet: true, telemetry });

        expect(hostSettings.syncHostSettings).toHaveBeenCalledWith(
          expect.stringContaining(projectDir),
          ["qwen"],
          { telemetry, global: false, dryRun: false, quiet: true },
        );
      },
    );

    it("records each written file, also in a global preview", () => {
      const projectDir = makeProject(["claude"]);
      setInstallContext({ installRoot: projectDir, mode: "global" });
      vi.mocked(hostSettings.syncHostSettings).mockReturnValueOnce(["/x.json"]);

      const { plan } = link({ quiet: true, dryRun: true });

      expect(hostSettings.syncHostSettings).toHaveBeenCalledWith(
        projectDir,
        ["claude"],
        expect.objectContaining({ global: true, dryRun: true }),
      );
      expect(plan).toContainEqual({
        path: "/x.json",
        kind: "write",
        reason: "host settings",
      });
    });

    it("writes the MCP servers with an address for every vendor", () => {
      const projectDir = makeProject(["claude", "pi"]);
      setInstallContext({ installRoot: projectDir, mode: "project" });
      vi.mocked(remoteMcp.syncRemoteMcp).mockReturnValueOnce({
        written: ["/pi.json"],
        notes: [],
      });

      const { plan } = link({ quiet: true, dryRun: true });

      expect(remoteMcp.syncRemoteMcp).toHaveBeenCalledWith(
        projectDir,
        ["claude", "pi"],
        { global: false, dryRun: true },
      );
      expect(plan).toContainEqual({
        path: "/pi.json",
        kind: "write",
        reason: "MCP servers with an address",
      });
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

    it("links the skills of each host that does not read .agents/skills", () => {
      vi.mocked(skills.getInstalledSkillNames).mockReturnValueOnce([
        "oma-frontend",
      ]);
      const projectDir = makeProject(["claude", "codex", "kiro"]);
      process.chdir(projectDir);

      link({ quiet: true });

      expect(skills.createVendorSymlinks).toHaveBeenCalledWith(
        expect.any(String),
        ["claude", "kiro"],
        ["oma-frontend"],
      );
    });
  });

  describe("links that Git wrote as text", () => {
    it.each([false, true])("are named at the end (preview: %s)", (dryRun) => {
      const projectDir = makeProject(["claude"]);
      process.chdir(projectDir);
      writeFileSync(join(projectDir, ".claude"), "../shared/claude");
      const consoleLog = vi.spyOn(console, "log").mockImplementation(() => {});

      link({ dryRun });

      expect(consoleLog.mock.calls.at(-1)?.[0]).toContain(
        "Git wrote .claude as a text file instead of a link, so claude does not see what it leads to.",
      );
      consoleLog.mockRestore();
    });

    it("stop the command when OMA needs them", () => {
      const projectDir = makeProject(["claude"]);
      process.chdir(projectDir);
      writeFileSync(join(projectDir, ".agents", "skills"), "../shared/skills");
      const consoleError = vi
        .spyOn(console, "error")
        .mockImplementation(() => {});

      expect(link().vendors).toEqual([]);

      expect(process.exitCode).toBe(1);
      expect(consoleError.mock.calls[0]?.[0]).toContain(
        "Git wrote .agents/skills as a text file instead of a link",
      );
      expect(vendorAdapter.installVendorAdaptations).not.toHaveBeenCalled();
      consoleError.mockRestore();
      process.exitCode = 0;
    });
  });

  describe("skipped skills", () => {
    it("says one line for each reason, and nothing for harmless ones", () => {
      vi.mocked(skills.createVendorSymlinks).mockReturnValueOnce({
        created: [],
        removed: [],
        skipped: [
          ".claude/skills/oma-backend (real dir exists)",
          ".claude/skills/oma-db (already linked)",
          ".claude/skills/oma-qa (real dir exists)",
        ],
      });
      const projectDir = makeProject(["claude"]);
      process.chdir(projectDir);
      const consoleLog = vi.spyOn(console, "log").mockImplementation(() => {});

      link();

      const output = consoleLog.mock.calls.flat().join("\n");
      expect(output).toContain(
        "Skipped (real dir exists): .claude/skills/oma-backend, .claude/skills/oma-qa",
      );
      expect(output).not.toContain("oma-db");
      consoleLog.mockRestore();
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
    it("fills the shared folder for a global extension-only installation", () => {
      const root = makeProject(["pi"]);
      _resetInstallContext();
      setInstallContext({ installRoot: root, mode: "global" });
      link({ quiet: true });
      expect(oldEntries.moveToSharedFolder).toHaveBeenCalledWith(root);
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

  // Regression: Grok Build 2 replaces the terminal program of Cursor and reads
  // hooks and roles only from `.grok/`, so a Cursor project ran without both.
  describe("new terminal program of Cursor", () => {
    afterEach(() => {
      vi.unstubAllEnvs();
    });

    it("gets the hooks and roles of Grok", () => {
      process.chdir(makeProject(["cursor"]));

      const { vendors } = link({ quiet: true });

      expect(vendors).toEqual(["cursor"]);
      expect(
        vi.mocked(vendorAdapter.installVendorAdaptations).mock.calls[0]?.[2],
      ).toEqual(["cursor", "grok"]);
    });

    it.each([
      { state: "is there", installed: true, calls: 1 },
      { state: "was never started", installed: false, calls: 0 },
    ])(
      "asks its trust store $calls times when it $state",
      ({ installed, calls }) => {
        const store = join(osMock.home ?? "", ".grok");
        vi.stubEnv("GROK_HOME", store);
        if (installed) mkdirSync(store);
        const apply = vi.fn(() => ({ changed: true }));
        vi.mocked(hostTrust.hostTrustSteps).mockReturnValueOnce([
          {
            vendor: "grok",
            label: "grok: trusted folder",
            target: join(store, "trusted_folders.toml"),
            apply,
          },
        ]);
        process.chdir(makeProject(["cursor"]));

        link({ quiet: true });

        expect(apply).toHaveBeenCalledTimes(calls);
      },
    );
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
      expect(rules.applyCursorRules).not.toHaveBeenCalled();
      expect(rules.mergeRulesIndexForVendor).not.toHaveBeenCalled();
      expect(piExtension.installPiExtension).not.toHaveBeenCalled();
      expect(oldEntries.moveToSharedFolder).not.toHaveBeenCalled();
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
