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
import { stripVTControlCharacters } from "node:util";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { CodeProviderName } from "../../utils/providers.js";

const memoryState = vi.hoisted(() => ({
  ensureAgentMemory: vi.fn(
    async (_options?: { onProgress?: (message: string) => void }) => ({
      state: "ready" as const,
      endpoint: "http://127.0.0.1:25150",
      installed: false,
      started: false,
      reused: true,
    }),
  ),
}));
vi.mock("../../io/agentmemory/ensure.js", () => memoryState);

const testHome = vi.hoisted(() => ({ root: "" }));
const syncSchedulesSpy = vi.hoisted(() =>
  vi.fn(async () => ({ synced: 0, resynced: 0, pruned: 0 })),
);
vi.mock("node:os", async (original) => ({
  ...(await original<typeof import("node:os")>()),
  homedir: () => join(testHome.root, "test-home"),
}));

const hyperframesState = vi.hoisted(() => ({
  describeToolchain: vi.fn(() => ({ version: null as string | null })),
  ensureLatestToolchain: vi.fn(),
  syncHyperframesSkills: vi.fn(
    (): {
      ok: boolean;
      installed: string[];
      updated: string[];
      detail: string;
    } => ({ ok: true, installed: [], updated: [], detail: "" }),
  ),
}));

// Vendor reconciliation must not inspect or update the developer's toolchain.
vi.mock(
  "../../io/video/internal/hyperframes-workspace.js",
  () => hyperframesState,
);

const handshakeState = vi.hoisted(() => ({
  storeSerenaHandshakeDetached: vi.fn(async () => {}),
}));
vi.mock("../../platform/serena-handshake.js", () => handshakeState);

const serenaState = vi.hoisted(() => ({
  ensureSerenaProject: vi.fn(() => ({
    configured: "unchanged",
    maxAnswerChars: false,
    trustedProjects: { changed: false, status: "trusted-by-oma" },
  })),
  ensureOmaSerenaContexts: vi.fn(() => ({ changed: [], failed: [] })),
  inferSerenaLanguages: vi.fn(() => ["typescript"]),
  deriveSerenaLanguages: vi.fn((_cwd: string, languages: string[]) => ({
    languages,
    prunable: true,
  })),
}));

vi.mock("../../io/serena.js", async (original) => ({
  ...(await original<typeof import("../../io/serena.js")>()),
  ...serenaState,
}));

const gortexState = vi.hoisted(() => ({
  ensureGortexProject: vi.fn(() => ({
    binaryAvailable: true,
    tracked: "already",
    excludes: { status: "unchanged", added: [] },
  })),
}));

vi.mock("../../io/gortex.js", () => gortexState);

const providerState = vi.hoisted(() => ({
  loadProviders: vi.fn(() => ({
    docs: "context7",
    web: "native",
    code_intelligence: "serena" as CodeProviderName,
    semantic_memory: "agentmemory",
  })),
}));

vi.mock("../../utils/providers.js", async (original) => ({
  ...(await original<typeof import("../../utils/providers.js")>()),
  loadProviders: providerState.loadProviders,
}));

vi.mock("../../utils/config.js", async (original) => ({
  ...(await original<typeof import("../../utils/config.js")>()),
  loadSerenaConfig: vi.fn(() => ({
    autoUpdate: false,
    trustAllProjects: true,
  })),
}));

let extractedRepoDir = "";
let cleanupMock: ReturnType<typeof vi.fn>;
let configuredVendorsForTest: string[] = [];
let mockInstallRoot = "";

vi.mock("../../platform/install-context.js", () => ({
  getInstallRoot: vi.fn(() => mockInstallRoot),
  getInstallMode: vi.fn(() => "project"),
  safeGetInstallRoot: vi.fn(() => mockInstallRoot),
  safeGetInstallMode: vi.fn(() => "project"),
  isProjectModeInHome: vi.fn(() => false),
  _resetInstallContext: vi.fn(),
}));

vi.mock("../../platform/manifest.js", () => ({
  getLocalVersion: vi.fn(async () => "9.9.8"),
  getNeedsReconcile: vi.fn(() => false),
  hasInstalledProject: vi.fn(() => true),
  saveLocalVersion: vi.fn(async () => {}),
  setNeedsReconcile: vi.fn(() => {}),
  // Read by the older-CLI guard; the install record is current-schema here.
  readVersionSchemaVersion: vi.fn(() => 2),
  VERSION_FILE_SCHEMA_VERSION: 2,
}));

vi.mock("../../io/tarball.js", () => ({
  downloadAndExtract: vi.fn(async () => ({
    dir: extractedRepoDir,
    cleanup: cleanupMock,
  })),
  resolveReleaseVersion: () => "9.9.9",
}));

vi.mock("../../io/schedule/sync.js", () => ({
  syncSchedules: syncSchedulesSpy,
}));
vi.mock("../../io/git-recommended.js", () => ({
  maybeApplyRecommendedGitConfig: vi.fn(async () => ({
    available: true,
    applied: [],
    skipped: [],
    alreadyOk: ["rerere.enabled", "init.defaultBranch"],
  })),
}));

vi.mock("../commands/migrations/index.js", () => ({
  runMigrations: vi.fn(() => []),
}));

vi.mock("../../platform/rules.js", () => ({
  applyCursorRules: vi.fn(() => []),
  mergeRulesIndexForVendor: vi.fn(() => true),
  vendorDocFile: vi.fn((vendor: string) =>
    ["claude", "codex", "cursor", "qwen", "pi"].includes(vendor)
      ? "AGENTS.md"
      : undefined,
  ),
}));

vi.mock("../../platform/skills-installer.js", () => ({
  ALL_CLI_VENDORS: [
    "antigravity",
    "claude",
    "codex",
    "copilot",
    "cursor",
    "grok",
    "hermes",
    "qwen",
  ],
  EXTENSION_VENDORS: ["pi"],
  CLI_SKILLS_DIR: {
    antigravity: {
      projectPath: ".gemini/antigravity-cli/skills",
      homePath: ".gemini/antigravity-cli/skills",
      requiresHomeConsent: true,
    },
    claude: { projectPath: ".claude/skills", homePath: ".claude/skills" },
    codex: { projectPath: ".codex/skills", homePath: ".codex/skills" },
    copilot: { projectPath: ".github/skills", homePath: ".copilot/skills" },
    cursor: { projectPath: ".cursor/skills", homePath: ".cursor/skills" },
    grok: { projectPath: ".grok/skills", homePath: ".grok/skills" },
    hermes: {
      projectPath: ".hermes/skills/oma",
      homePath: ".hermes/skills/oma",
      requiresHomeConsent: true,
    },
    qwen: { projectPath: ".qwen/skills", homePath: ".qwen/skills" },
  },
  REPO: "first-fluke/oh-my-agent",
  installCopilotWorkflowPrompts: vi.fn(),
  detectExistingCliSymlinkDirs: vi.fn(() => []),
  getInstalledSkillNames: vi.fn(() => []),
  getInstalledWorkflowNames: vi.fn(() => []),
  createVendorWorkflowSymlinks: vi.fn(() => ({ created: [], skipped: [] })),
  createVendorSymlinks: vi.fn(() => ({
    created: [],
    skipped: [],
    removed: [],
  })),
  readVendorsFromConfig: vi.fn(() => configuredVendorsForTest),
  isHookVendor: vi.fn((v: string) =>
    ["claude", "codex", "cursor", "qwen"].includes(v),
  ),
  isExtensionVendor: vi.fn((v: string) => v === "pi"),
  vendorRequiresHomeConsent: vi.fn((cli: string) => cli === "hermes"),
}));

vi.mock("../../platform/vendor-adapter.js", () => ({
  installVendorAdaptations: vi.fn(),
}));

import * as manifest from "../../platform/manifest.js";
import * as rules from "../../platform/rules.js";
import * as skills from "../../platform/skills-installer.js";
import * as vendorAdapter from "../../platform/vendor-adapter.js";
import { update } from "../update/run.js";

describe("update cursor vendor adaptations", () => {
  const tempRoots: string[] = [];
  const originalCwd = process.cwd();

  beforeEach(() => {
    testHome.root = makeTempRoot("oma-update-home-");
    cleanupMock = vi.fn();
    configuredVendorsForTest = [];
    vi.clearAllMocks();
    memoryState.ensureAgentMemory.mockReset().mockResolvedValue({
      state: "ready",
      endpoint: "http://127.0.0.1:25150",
      installed: false,
      started: false,
      reused: true,
    });
    (
      vendorAdapter.installVendorAdaptations as unknown as ReturnType<
        typeof vi.fn
      >
    ).mockImplementation(() => undefined);
    providerState.loadProviders.mockReturnValue({
      docs: "context7",
      web: "native",
      code_intelligence: "serena",
      semantic_memory: "agentmemory",
    });
    hyperframesState.describeToolchain.mockReturnValue({ version: null });
  });

  afterEach(() => {
    process.chdir(originalCwd);
    mockInstallRoot = "";
    for (const root of tempRoots) {
      // Windows holds locks on a just-released cwd briefly — retry to avoid EBUSY flake.
      rmSync(root, {
        recursive: true,
        force: true,
        maxRetries: 5,
        retryDelay: 100,
      });
    }
    tempRoots.length = 0;
  });

  function makeTempRoot(prefix: string): string {
    const root = mkdtempSync(join(tmpdir(), prefix));
    tempRoots.push(root);
    return root;
  }

  function writeRepoConfig(repoRoot: string, vendors: string[]): void {
    mkdirSync(join(repoRoot, ".agents"), { recursive: true });
    writeFileSync(
      join(repoRoot, ".agents", "oma-config.yaml"),
      `vendors:\n${vendors.map((v) => `  - ${v}`).join("\n")}\n`,
      "utf-8",
    );
    configuredVendorsForTest = vendors;
  }

  function createExistingVendorRoots(projectRoot: string, vendors: string[]) {
    for (const vendor of vendors) {
      mkdirSync(join(projectRoot, `.${vendor}`), { recursive: true });
    }
  }

  it("re-syncs OS scheduler registrations after a successful update", async () => {
    // Regression: a CLI upgrade that renamed `schedule:run` → `schedule run`
    // left every launchd/crontab registration invoking the old spelling.
    const projectDir = makeTempRoot("oma-update-sched-project-");
    const repoDir = makeTempRoot("oma-update-sched-repo-");
    extractedRepoDir = repoDir;
    mockInstallRoot = projectDir;
    writeRepoConfig(repoDir, ["cursor"]);
    createExistingVendorRoots(projectDir, ["cursor"]);

    process.chdir(projectDir);
    await update({ ci: true });

    expect(syncSchedulesSpy).toHaveBeenCalledTimes(1);
  });

  describe("shared oma-config source", () => {
    // The release ships one shared config: `oma-config.yaml`. The update
    // never touches the file a user already has unless --force resets it,
    // and seeds a missing one from the template.
    const TEMPLATE_YAML = "language: en\nmodel_preset: auto\n";

    function setupRelease(): { projectDir: string; agentsDir: string } {
      const projectDir = makeTempRoot("oma-update-config-project-");
      const repoDir = makeTempRoot("oma-update-config-repo-");
      extractedRepoDir = repoDir;
      mockInstallRoot = projectDir;
      writeRepoConfig(repoDir, ["cursor"]);
      writeFileSync(join(repoDir, ".agents", "oma-config.yaml"), TEMPLATE_YAML);
      createExistingVendorRoots(projectDir, ["cursor"]);
      const agentsDir = join(projectDir, ".agents");
      mkdirSync(agentsDir, { recursive: true });
      return { projectDir, agentsDir };
    }

    it("keeps a YAML-only user's file untouched", async () => {
      const { projectDir, agentsDir } = setupRelease();
      const userYaml = "language: ko\nmodel_preset: auto\n";
      writeFileSync(join(agentsDir, "oma-config.yaml"), userYaml);

      process.chdir(projectDir);
      await update({ ci: true });

      expect(
        readFileSync(join(agentsDir, "oma-config.yaml"), "utf-8"),
      ).toContain("language: ko");
    });

    it("resets the user's YAML to the template with --force", async () => {
      const { projectDir, agentsDir } = setupRelease();
      writeFileSync(join(agentsDir, "oma-config.yaml"), "language: ko\n");

      process.chdir(projectDir);
      await update({ ci: true, force: true });

      // Reset to the template (post-copy migrations may still annotate it).
      const reset = readFileSync(join(agentsDir, "oma-config.yaml"), "utf-8");
      expect(reset).toContain("language: en");
      expect(reset).not.toContain("language: ko");
    });

    it("bootstraps the shared config when the user has none", async () => {
      const { projectDir, agentsDir } = setupRelease();

      process.chdir(projectDir);
      await update({ ci: true });

      expect(readFileSync(join(agentsDir, "oma-config.yaml"), "utf-8")).toBe(
        TEMPLATE_YAML,
      );
    });
  });

  it("prepares project shared memory before vendor linking and version stamping", async () => {
    const projectDir = makeTempRoot("oma-update-memory-project-");
    extractedRepoDir = makeTempRoot("oma-update-memory-repo-");
    mockInstallRoot = projectDir;
    writeRepoConfig(extractedRepoDir, ["cursor"]);
    createExistingVendorRoots(projectDir, ["cursor"]);

    process.chdir(projectDir);
    await update({ ci: true });

    expect(memoryState.ensureAgentMemory).toHaveBeenCalledExactlyOnceWith({
      onProgress: expect.any(Function),
    });
    const prepareOrder =
      memoryState.ensureAgentMemory.mock.invocationCallOrder[0];
    expect(prepareOrder).toBeLessThan(
      vi.mocked(vendorAdapter.installVendorAdaptations).mock
        .invocationCallOrder[0] ?? 0,
    );
    expect(prepareOrder).toBeLessThan(
      vi.mocked(manifest.saveLocalVersion).mock.invocationCallOrder[0] ?? 0,
    );
  });

  it.each(["none", "honcho"] as const)(
    "does not prepare AgentMemory for project provider %s at the current version",
    async (semantic_memory) => {
      const projectDir = makeTempRoot("oma-update-memory-optout-project-");
      extractedRepoDir = makeTempRoot("oma-update-memory-optout-repo-");
      mockInstallRoot = projectDir;
      writeRepoConfig(extractedRepoDir, ["cursor"]);
      createExistingVendorRoots(projectDir, ["cursor"]);
      providerState.loadProviders.mockReturnValue({
        docs: "context7",
        web: "native",
        code_intelligence: "serena",
        semantic_memory,
      });
      vi.mocked(manifest.getLocalVersion).mockResolvedValueOnce("9.9.9");

      process.chdir(projectDir);
      await update({ ci: true });

      expect(memoryState.ensureAgentMemory).not.toHaveBeenCalled();
    },
  );

  it("installs cursor hooks and merges cursor guide on update", async () => {
    const projectDir = makeTempRoot("oma-update-cursor-project-");
    const repoDir = makeTempRoot("oma-update-cursor-repo-");
    extractedRepoDir = repoDir;
    mockInstallRoot = projectDir;
    writeRepoConfig(repoDir, ["cursor"]);
    createExistingVendorRoots(projectDir, ["cursor"]);

    process.chdir(projectDir);
    await update({ ci: true });

    const firstInstallCall = (
      vendorAdapter.installVendorAdaptations as unknown as ReturnType<
        typeof vi.fn
      >
    ).mock.calls[0];
    // link kernel always passes (cwd, cwd) — sourceDir == targetDir == project.
    expect(firstInstallCall?.[0]).toContain(projectDir);
    expect(firstInstallCall?.[1]).toContain(projectDir);
    // Cursor's new terminal program reads hooks and roles from `.grok/`.
    expect(firstInstallCall?.[2]).toEqual(["cursor", "grok"]);
    const cursorRulesCall = (
      rules.applyCursorRules as unknown as ReturnType<typeof vi.fn>
    ).mock.calls[0];
    expect(cursorRulesCall?.[0]).toContain(projectDir);

    expect(existsSync(join(projectDir, ".cursor", "mcp.json"))).toBe(true);

    const firstMergeCall = (
      rules.mergeRulesIndexForVendor as unknown as ReturnType<typeof vi.fn>
    ).mock.calls.find((call: unknown[]) => call[1] === "cursor");
    expect(firstMergeCall?.[0]).toContain(projectDir);
    expect(firstMergeCall?.[1]).toBe("cursor");
  });

  it("deduplicates AGENTS merge when codex and cursor are both enabled", async () => {
    const projectDir = makeTempRoot("oma-update-cursor-codex-project-");
    const repoDir = makeTempRoot("oma-update-cursor-codex-repo-");
    extractedRepoDir = repoDir;
    mockInstallRoot = projectDir;
    writeRepoConfig(repoDir, ["codex", "cursor"]);
    createExistingVendorRoots(projectDir, ["codex", "cursor"]);

    process.chdir(projectDir);
    await update({ ci: true });

    const secondInstallCall = (
      vendorAdapter.installVendorAdaptations as unknown as ReturnType<
        typeof vi.fn
      >
    ).mock.calls[0];
    // link kernel always passes (cwd, cwd) — sourceDir == targetDir == project.
    expect(secondInstallCall?.[0]).toContain(projectDir);
    expect(secondInstallCall?.[1]).toContain(projectDir);
    expect(secondInstallCall?.[2]).toEqual(["codex", "cursor", "grok"]);
    const secondCursorRulesCall = (
      rules.applyCursorRules as unknown as ReturnType<typeof vi.fn>
    ).mock.calls[0];
    expect(secondCursorRulesCall?.[0]).toContain(projectDir);

    expect(existsSync(join(projectDir, ".cursor", "mcp.json"))).toBe(true);

    const codexMergeCall = (
      rules.mergeRulesIndexForVendor as unknown as ReturnType<typeof vi.fn>
    ).mock.calls.find((call: unknown[]) => call[1] === "codex");
    expect(codexMergeCall?.[0]).toContain(projectDir);
    expect(codexMergeCall?.[1]).toBe("codex");

    const cursorMergeCall = (
      rules.mergeRulesIndexForVendor as unknown as ReturnType<typeof vi.fn>
    ).mock.calls.find((call: unknown[]) => call[1] === "cursor");
    expect(cursorMergeCall).toBeUndefined();
  });

  it("does not save version when vendor adaptations fail", async () => {
    const projectDir = makeTempRoot("oma-update-fail-project-");
    const repoDir = makeTempRoot("oma-update-fail-repo-");
    extractedRepoDir = repoDir;
    mockInstallRoot = projectDir;
    writeRepoConfig(repoDir, ["codex"]);
    createExistingVendorRoots(projectDir, ["codex"]);

    (
      vendorAdapter.installVendorAdaptations as unknown as ReturnType<
        typeof vi.fn
      >
    ).mockImplementation(() => {
      throw new Error(
        "ENOENT: no such file or directory, open '/tmp/project/.codex/hooks.json'",
      );
    });

    process.chdir(projectDir);

    await expect(update({ ci: true })).rejects.toThrow("ENOENT");
    expect(manifest.saveLocalVersion).not.toHaveBeenCalled();
  });

  it("skips Serena maintenance when Gortex is selected", async () => {
    const projectDir = makeTempRoot("oma-update-gortex-project-");
    const repoDir = makeTempRoot("oma-update-gortex-repo-");
    extractedRepoDir = repoDir;
    mockInstallRoot = projectDir;
    writeRepoConfig(repoDir, ["codex"]);
    createExistingVendorRoots(projectDir, ["codex"]);
    providerState.loadProviders.mockReturnValue({
      docs: "context7",
      web: "native",
      code_intelligence: "gortex",
      semantic_memory: "agentmemory",
    });

    process.chdir(projectDir);
    await update({ ci: true });

    expect(serenaState.ensureSerenaProject).not.toHaveBeenCalled();
    expect(serenaState.ensureOmaSerenaContexts).not.toHaveBeenCalled();
    // Gortex gets the same per-update project maintenance Serena gets:
    // excludes reconciled and the root (re-)registered with the daemon.
    expect(gortexState.ensureGortexProject).toHaveBeenCalledWith(
      expect.stringContaining("oma-update-gortex-project-"),
    );
  });

  it("maintains neither Serena nor Gortex when oma-code is selected", async () => {
    const projectDir = makeTempRoot("oma-update-code-project-");
    const repoDir = makeTempRoot("oma-update-code-repo-");
    extractedRepoDir = repoDir;
    mockInstallRoot = projectDir;
    writeRepoConfig(repoDir, ["codex"]);
    createExistingVendorRoots(projectDir, ["codex"]);
    providerState.loadProviders.mockReturnValue({
      docs: "context7",
      web: "native",
      code_intelligence: "oma-code",
      semantic_memory: "agentmemory",
    });

    process.chdir(projectDir);
    await update({ ci: true });

    expect(serenaState.ensureSerenaProject).not.toHaveBeenCalled();
    expect(gortexState.ensureGortexProject).not.toHaveBeenCalled();
    expect(
      readFileSync(join(projectDir, ".codex", "config.toml"), "utf8"),
    ).toContain("[mcp_servers.oma-code]");
  });

  it("retries Gortex setup on a current project without downloading assets", async () => {
    const projectDir = makeTempRoot("oma-update-current-gortex-");
    mockInstallRoot = projectDir;
    writeRepoConfig(projectDir, ["codex"]);
    createExistingVendorRoots(projectDir, ["codex"]);
    providerState.loadProviders.mockReturnValue({
      docs: "context7",
      web: "native",
      code_intelligence: "gortex",
      semantic_memory: "agentmemory",
    });
    const { syncProviderMcp } = await import("../../platform/provider-mcp.js");
    syncProviderMcp(projectDir, ["codex"]);
    vi.mocked(manifest.getLocalVersion).mockResolvedValueOnce("9.9.9");
    process.chdir(projectDir);
    await update({ ci: true });
    expect(gortexState.ensureGortexProject).toHaveBeenCalledOnce();
    expect(manifest.saveLocalVersion).not.toHaveBeenCalled();
  });

  it("does not run Gortex project setup when Serena is selected", async () => {
    const projectDir = makeTempRoot("oma-update-serena-project-");
    const repoDir = makeTempRoot("oma-update-serena-repo-");
    extractedRepoDir = repoDir;
    mockInstallRoot = projectDir;
    writeRepoConfig(repoDir, ["codex"]);
    createExistingVendorRoots(projectDir, ["codex"]);

    process.chdir(projectDir);
    await update({ ci: true });

    expect(serenaState.ensureSerenaProject).toHaveBeenCalled();
    expect(gortexState.ensureGortexProject).not.toHaveBeenCalled();
  });

  it("reconciles Gortex MCP drift when the installed version is current", async () => {
    const projectDir = makeTempRoot("oma-update-gortex-drift-project-");
    const repoDir = makeTempRoot("oma-update-gortex-drift-repo-");
    extractedRepoDir = repoDir;
    mockInstallRoot = projectDir;
    writeRepoConfig(repoDir, ["codex"]);
    createExistingVendorRoots(projectDir, ["codex"]);
    providerState.loadProviders.mockReturnValue({
      docs: "context7",
      web: "native",
      code_intelligence: "gortex",
      semantic_memory: "agentmemory",
    });
    vi.mocked(manifest.getLocalVersion).mockResolvedValueOnce("9.9.9");

    process.chdir(projectDir);
    await update({ ci: true });

    expect(manifest.saveLocalVersion).toHaveBeenCalledWith(
      expect.stringContaining("oma-update-gortex-drift-project-"),
      "9.9.9",
      "project",
    );
    expect(
      readFileSync(join(projectDir, ".codex", "config.toml"), "utf8"),
    ).toContain("[mcp_servers.gortex]");
  });

  it("reconciles browser drift in both scopes when the installed version is current", async () => {
    const projectDir = makeTempRoot("oma-update-browser-drift-");
    testHome.root = projectDir;
    const repoDir = makeTempRoot("oma-update-browser-repo-");
    extractedRepoDir = repoDir;
    mockInstallRoot = projectDir;
    writeRepoConfig(repoDir, ["cursor"]);
    createExistingVendorRoots(projectDir, ["cursor"]);
    mkdirSync(join(projectDir, ".agents"), { recursive: true });
    writeFileSync(
      join(projectDir, ".agents/oma-config.yaml"),
      "mcp:\n  devtools_browsers: [aside]\n",
    );
    for (const [directory, browser] of [
      [".cursor", "chrome"],
      ["test-home/.cursor", "firefox"],
    ] as const) {
      mkdirSync(join(projectDir, directory), { recursive: true });
      writeFileSync(
        join(projectDir, directory, "mcp.json"),
        JSON.stringify({
          mcpServers: {
            [`${browser}-devtools`]: { command: browser },
            custom: { command: "keep" },
          },
        }),
      );
    }
    vi.mocked(manifest.getLocalVersion).mockResolvedValueOnce("9.9.9");
    process.chdir(projectDir);
    await update({ ci: true });
    const local = JSON.parse(
      readFileSync(join(projectDir, ".cursor/mcp.json"), "utf8"),
    ).mcpServers;
    expect(local.aside).toBeDefined();
    expect(local["chrome-devtools"]).toBeUndefined();
    expect(
      JSON.parse(
        readFileSync(join(projectDir, "test-home/.cursor/mcp.json"), "utf8"),
      ).mcpServers,
    ).toEqual({ custom: { command: "keep" } });
  });

  it("throttles Hyperframes refresh for projects with oma-video", async () => {
    const projectDir = makeTempRoot("oma-update-hyperframes-project-");
    const repoDir = makeTempRoot("oma-update-hyperframes-repo-");
    extractedRepoDir = repoDir;
    mockInstallRoot = projectDir;
    writeRepoConfig(repoDir, ["codex"]);
    createExistingVendorRoots(projectDir, ["codex"]);
    (
      skills.getInstalledSkillNames as unknown as ReturnType<typeof vi.fn>
    ).mockReturnValue(["oma-video"]);
    hyperframesState.describeToolchain.mockReturnValue({ version: "4.0.522" });
    hyperframesState.ensureLatestToolchain.mockResolvedValue({
      version: "4.0.522",
      status: "current",
    });
    hyperframesState.syncHyperframesSkills.mockReturnValue({
      ok: true,
      installed: [],
      updated: ["hyperframes"],
      detail: "",
    });
    const logSpy = vi.spyOn(console, "log").mockImplementation(() => {});

    process.chdir(projectDir);
    await update({ ci: true });

    expect(hyperframesState.ensureLatestToolchain).toHaveBeenCalledWith({
      checkIntervalMin: 60,
      force: false,
    });
    expect(hyperframesState.syncHyperframesSkills).toHaveBeenCalledWith({
      install: false,
      update: true,
      cwd: projectDir,
    });
    expect(logSpy.mock.calls.flat().join("\n")).not.toContain(
      "hyperframes 4.0.522",
    );
  });

  it.each([
    {
      ok: false,
      detail: "update: skills CLI exit 1: offline",
      report: expect.stringContaining(
        "skills: update: skills CLI exit 1: offline",
      ),
    },
    { ok: true, detail: "", report: expect.not.stringContaining("skills:") },
  ])(
    "reports only failed Hyperframes skill updates (ok=$ok)",
    async ({ ok, detail, report }) => {
      const projectDir = makeTempRoot("oma-update-output-project-");
      extractedRepoDir = makeTempRoot("oma-update-output-repo-");
      mockInstallRoot = projectDir;
      writeRepoConfig(extractedRepoDir, ["codex"]);
      createExistingVendorRoots(projectDir, ["codex"]);
      vi.mocked(skills.getInstalledSkillNames).mockReturnValue(["oma-video"]);
      hyperframesState.describeToolchain.mockReturnValue({ version: "0.8.74" });
      hyperframesState.ensureLatestToolchain.mockResolvedValue({
        version: "0.8.74",
        status: "current",
      });
      hyperframesState.syncHyperframesSkills.mockReturnValue({
        ok,
        installed: [],
        updated: ok ? ["hyperframes"] : [],
        detail,
      });
      const logSpy = vi.spyOn(console, "log").mockImplementation(() => {});

      process.chdir(projectDir);
      await update({ ci: true });

      const output = logSpy.mock.calls.flat().join("\n");
      expect(output).toEqual(report);
      expect(output).not.toContain("hyperframes 0.8.74");
      logSpy.mockRestore();
    },
  );

  it("reports completion once and a repaired symlink once", async () => {
    const projectDir = makeTempRoot("oma-update-summary-project-");
    extractedRepoDir = makeTempRoot("oma-update-summary-repo-");
    mockInstallRoot = projectDir;
    writeRepoConfig(extractedRepoDir, ["codex"]);
    createExistingVendorRoots(projectDir, ["codex"]);
    const repaired = "~/.kimi-code/skills/oma-frontend";
    const removed = "~/.kimi-code/skills/legacy";
    vi.mocked(skills.createVendorSymlinks).mockReturnValueOnce({
      created: [repaired],
      removed: [repaired, removed],
      skipped: [],
    });
    const logSpy = vi.spyOn(console, "log").mockImplementation(() => {});

    process.chdir(projectDir);
    await update({ ci: true });

    const output = stripVTControlCharacters(
      logSpy.mock.calls.flat().join("\n"),
    );
    expect(output.split(repaired)).toHaveLength(2);
    expect(output).toContain(removed);
    expect(output.match(/Updated OMA assets to version 9\.9\.9/g)).toHaveLength(
      1,
    );
    expect(output).not.toContain("files updated successfully");
    expect(output).not.toContain("Skipped global HOME-level");
    logSpy.mockRestore();
  });
});
