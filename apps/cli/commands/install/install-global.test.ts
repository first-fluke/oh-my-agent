import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { Command } from "commander";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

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

const migrationState = vi.hoisted(() => ({
  migrateGlobalHome: vi.fn(async () => ({
    copied: [] as string[],
    conflicts: [] as string[],
    deferred: [] as string[],
  })),
}));
vi.mock("../../io/global-home-migration.js", async (importOriginal) => ({
  ...(await importOriginal<
    typeof import("../../io/global-home-migration.js")
  >()),
  ...migrationState,
}));

const promptState = vi.hoisted(() => ({
  select: vi.fn(),
  multiselect: vi.fn(),
  confirm: vi.fn(),
  isCancel: vi.fn(() => false),
  spinner: vi.fn(() => ({
    start: vi.fn(),
    stop: vi.fn(),
    message: vi.fn(),
  })),
  intro: vi.fn(),
  outro: vi.fn(),
  note: vi.fn(),
  cancel: vi.fn(),
  log: {
    success: vi.fn(),
    warn: vi.fn(),
    error: vi.fn(),
    info: vi.fn(),
  },
}));

const fsState = vi.hoisted(() => {
  const realFs = require("node:fs") as typeof import("node:fs");
  return {
    existsSync: vi.fn(),
    readdirSync: vi.fn(),
    readFileSync: vi.fn(),
    writeFileSync: vi.fn(),
    mkdirSync: vi.fn(),
    rmdirSync: vi.fn(),
    unlinkSync: vi.fn(),
    renameSync: vi.fn(),
    statSync: vi.fn(),
    lstatSync: vi.fn(),
    copyFileSync: vi.fn(),
    readlinkSync: vi.fn(),
    mkdtempSync: realFs.mkdtempSync,
    rmSync: realFs.rmSync,
  };
});

const githubState = vi.hoisted(() => ({
  isGhInstalled: vi.fn(() => false),
  isGhAuthenticated: vi.fn(() => false),
  isAlreadyStarred: vi.fn(() => false),
}));

const skillsState = vi.hoisted(() => ({
  PRESETS: { custom: [], all: [] } as Record<string, string[]>,
  INSTALLED_SKILLS_DIR: ".agents/skills",
  REPO: "first-fluke/oh-my-agent",
  CLI_SKILLS_DIR: {
    claude: { projectPath: ".claude/skills", homePath: ".claude/skills" },
    codex: { projectPath: ".codex/skills", homePath: ".codex/skills" },
    copilot: { projectPath: ".github/skills", homePath: ".copilot/skills" },
    cursor: { projectPath: ".cursor/skills", homePath: ".cursor/skills" },
    gemini: { projectPath: ".gemini/skills", homePath: ".gemini/skills" },
    hermes: {
      projectPath: ".hermes/skills/oma",
      homePath: ".hermes/skills/oma",
      requiresHomeConsent: true,
    },
    qwen: { projectPath: ".qwen/skills", homePath: ".qwen/skills" },
  },
  getAllSkills: vi.fn(() => [
    { name: "oma-frontend", desc: "Frontend skill" },
    { name: "oma-pm", desc: "PM skill" },
  ]),
  installShared: vi.fn(),
  installHooks: vi.fn(),
  installAgents: vi.fn(),
  installWorkflows: vi.fn(),
  installRules: vi.fn(),
  installConfigs: vi.fn(),
  installSkill: vi.fn(),
  installVendorAdaptations: vi.fn(),
  getInstalledWorkflowNames: vi.fn(() => []),
  createVendorWorkflowSymlinks: vi.fn(() => ({ created: [], skipped: [] })),
  createGlobalSkillDiscoveryLinks: vi.fn(() => []),
  createVendorSymlinks: vi.fn<
    (
      targetDir: string,
      cliTools: string[],
      skillNames: string[],
    ) => { created: string[]; skipped: string[]; removed: string[] }
  >(() => ({ created: [], skipped: [], removed: [] })),
  createCliSymlinks: vi.fn<
    (
      targetDir: string,
      cliTools: string[],
      skillNames: string[],
    ) => { created: string[]; skipped: string[]; removed: string[] }
  >(() => ({ created: [], skipped: [], removed: [] })),
  readVendorsFromConfig: vi.fn(() => []),
  vendorRequiresHomeConsent: vi.fn((cli: string) => cli === "hermes"),
  getVendorDisplayPath: vi.fn((cli: string) =>
    cli === "hermes" ? "~/.hermes/skills/oma" : `.${cli}/skills`,
  ),
  isHookVendor: vi.fn((v: string) =>
    ["claude", "codex", "cursor", "gemini", "qwen"].includes(v),
  ),
  isExtensionVendor: vi.fn((v: string) => v === "pi"),
  writeVendorsToConfig: vi.fn(),
}));

const miscState = vi.hoisted(() => ({
  runMigrations: vi.fn(() => []),
  runMigrationsWithStatus: vi.fn(() => ({
    actions: [],
    deferred: [],
    failures: [],
    requiresReconcile: false,
  })),
  promptUninstallCompetitors: vi.fn(async () => {}),
  downloadAndExtract: vi.fn(async () => ({
    dir: "/tmp/mock-repo",
    cleanup: vi.fn(),
  })),
  getLocalVersion: vi.fn(async () => "8.5.2"),
  saveLocalVersion: vi.fn(async () => {}),
  readVersionInstallMode: vi.fn(() => null),
  hasInstalledProject: vi.fn(() => false),
  applyCursorRules: vi.fn(() => []),
  mergeRulesIndexForVendor: vi.fn(() => false),
  acquireLock: vi.fn(() => ({ ok: true, release: vi.fn() })),
  bindInstallLockRelease: vi.fn((release: () => void) => release),
}));

vi.mock("@clack/prompts", () => promptState);

vi.mock("picocolors", () => ({
  default: new Proxy(
    {},
    {
      get: () => (value: string) => value,
    },
  ),
}));

vi.mock("node:fs", () => fsState);
vi.mock("node:child_process", () => ({ execSync: vi.fn() }));

vi.mock("../../io/github.js", () => githubState);
vi.mock("../../platform/skills-installer.js", () => skillsState);
vi.mock("../../platform/vendor-adapter.js", () => ({
  installVendorAdaptations: skillsState.installVendorAdaptations,
}));
// Path is relative to this test file: install/run.ts imports ../migrations/.
// (It read "./migrations/index.js" before, which resolves to nothing and let
// the real runMigrations run against the mocked fs.)
vi.mock("../migrations/index.js", () => ({
  runMigrations: miscState.runMigrations,
  runMigrationsWithStatus: miscState.runMigrationsWithStatus,
}));
vi.mock("../../utils/competitors.js", () => ({
  promptUninstallCompetitors: miscState.promptUninstallCompetitors,
}));
vi.mock("../../io/tarball.js", () => ({
  downloadAndExtract: miscState.downloadAndExtract,
}));
vi.mock("../../platform/manifest.js", () => ({
  getLocalVersion: miscState.getLocalVersion,
  saveLocalVersion: miscState.saveLocalVersion,
  readVersionInstallMode: miscState.readVersionInstallMode,
  hasInstalledProject: miscState.hasInstalledProject,
}));
vi.mock("../../platform/rules.js", () => ({
  applyCursorRules: miscState.applyCursorRules,
  mergeRulesIndexForVendor: miscState.mergeRulesIndexForVendor,
}));
const linkTextState = vi.hoisted(() => ({
  findLinkTexts: vi.fn(),
  linkTextsMessage: vi.fn(),
  neededLinkProblem: vi.fn(),
}));
vi.mock("../../platform/link-texts.js", () => linkTextState);
vi.mock("../../io/git-recommended.js", () => ({
  maybeApplyRecommendedGitConfig: vi.fn(async () => ({
    available: true,
    applied: [],
    skipped: [],
    alreadyOk: ["rerere.enabled", "init.defaultBranch"],
  })),
}));

const omaCodeState = vi.hoisted(() => ({ installOmaCode: vi.fn() }));
vi.mock("../../io/oma-code-install.js", () => omaCodeState);
const gortexState = vi.hoisted(() => ({
  ensureGortexProject: vi.fn(),
}));
vi.mock("../../io/gortex.js", () => gortexState);
vi.mock("../../utils/install-lock.js", () => ({
  acquireLock: miscState.acquireLock,
  bindInstallLockRelease: miscState.bindInstallLockRelease,
  lockPath: (root: string) => path.join(root, ".agents", "_install.lock"),
}));
const sharedState = vi.hoisted(() => ({
  moveToSharedFolder: vi.fn(
    (_root: string): { removed: HostEntry[]; skipped: string[] } => ({
      removed: [],
      skipped: [],
    }),
  ),
}));
vi.mock("../../platform/old-host-entries.js", async (importOriginal) => ({
  ...(await importOriginal<
    typeof import("../../platform/old-host-entries.js")
  >()),
  ...sharedState,
}));
vi.mock("../link/run.js", () => ({
  link: vi.fn(() => ({
    mergedDocs: [],
    agyInstalled: false,
    agySkipReason: undefined,
  })),
}));

import { PRESETS } from "../../constants/index.js";
import {
  _resetInstallContext,
  setInstallContext,
} from "../../platform/install-context.js";
import { INSTALL_PRESETS } from "../../platform/install-presets.js";
import type { HostEntry } from "../../platform/skills-installer/host-entries.js";
import { install } from "../install/run.js";
import { link } from "../link/run.js";
import { registerDefaultInstallAction, registerInstall } from "./command.js";

describe("install --global: _install.json schema and meta", () => {
  let tmpDir: string;
  const originalOmaYes = process.env.OMA_YES;
  const originalOmaHome = process.env.OMA_HOME;
  const originalCi = process.env.CI;

  beforeEach(() => {
    tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "oma-install-global-"));
    process.env.OMA_HOME = tmpDir;
    process.env.OMA_YES = "1";
    // Prevent CI env from interfering (would also trigger non-interactive but
    // would suppress OMA_YES explicit-yes logic)
    delete process.env.CI;

    vi.clearAllMocks();
    skillsState.PRESETS.all = [];
    migrationState.migrateGlobalHome
      .mockReset()
      .mockResolvedValue({ copied: [], conflicts: [], deferred: [] });
    memoryState.ensureAgentMemory.mockReset().mockResolvedValue({
      state: "ready",
      endpoint: "http://127.0.0.1:25150",
      installed: false,
      started: false,
      reused: true,
    });
    _resetInstallContext();
    setInstallContext({ installRoot: tmpDir, mode: "global" });

    // Default mock returns for all fs calls
    fsState.existsSync.mockImplementation((p: string) =>
      p.replace(/\\/g, "/").endsWith("/.agents/oma-config.yaml"),
    );
    fsState.readdirSync.mockReturnValue([]);
    let configYaml = "language: en\n";
    fsState.readFileSync.mockImplementation(() => configYaml);
    fsState.mkdirSync.mockReturnValue(undefined);
    fsState.writeFileSync.mockImplementation((file, content) => {
      if (file === path.join(tmpDir, ".agents", "oma-config.yaml")) {
        configYaml = String(content);
      }
    });

    miscState.acquireLock.mockReturnValue({ ok: true, release: vi.fn() });
    miscState.readVersionInstallMode.mockReturnValue(null);
    miscState.getLocalVersion.mockResolvedValue("8.5.2");
    miscState.runMigrations.mockReturnValue([]);
    miscState.downloadAndExtract.mockResolvedValue({
      dir: "/tmp/mock-repo",
      cleanup: vi.fn(),
    });
  });

  afterEach(() => {
    // Real cleanup of temp dir — we only use real fs for mkdtempSync in beforeEach
    // (the test mocks node:fs, so actual disk files are not written during install)
    // rmSync with force does not throw for a directory that is already gone.
    const realFs = require("node:fs") as typeof import("node:fs");
    realFs.rmSync(tmpDir, { recursive: true, force: true });

    if (originalOmaHome === undefined) delete process.env.OMA_HOME;
    else process.env.OMA_HOME = originalOmaHome;

    if (originalOmaYes === undefined) delete process.env.OMA_YES;
    else process.env.OMA_YES = originalOmaYes;

    if (originalCi === undefined) delete process.env.CI;
    else process.env.CI = originalCi;

    _resetInstallContext();
    vi.restoreAllMocks();
    vi.unstubAllEnvs();
  });

  it("stamps mode='global' into _version.json via saveLocalVersion", async () => {
    await install({ yes: true });

    expect(miscState.saveLocalVersion.mock.calls).toEqual([
      [tmpDir, expect.any(String), "global"],
    ]);
  });

  it.each([undefined, "frontend"])(
    "installs the selected skills through the CLI with preset=%s",
    async (preset) => {
      skillsState.PRESETS.all = PRESETS.all ?? [];
      const program = new Command();
      registerDefaultInstallAction(program);
      registerInstall(program);

      await program.parseAsync([
        "node",
        "oma",
        "install",
        "--yes",
        ...(preset ? ["--preset", preset] : []),
      ]);

      const installed = skillsState.installSkill.mock.calls.map(
        (args) => args[1],
      );
      expect(installed).toEqual(PRESETS[preset ?? "all"]);
      expect(installed).toContain("oma-unslop");
      expect(skillsState.installWorkflows).toHaveBeenCalledOnce();
      expect(skillsState.installAgents).toHaveBeenCalledOnce();
    },
  );

  it.each(["engineer", "researcher", "marketing"] as const)(
    "installs the %s bundle under --yes and persists it for update",
    async (preset) => {
      await install({ yes: true, preset });

      expect(
        skillsState.installSkill.mock.calls.map((args) => args[1]),
      ).toEqual(INSTALL_PRESETS[preset].skills);
      const configWrites = fsState.writeFileSync.mock.calls
        .filter(
          ([file]) => file === path.join(tmpDir, ".agents", "oma-config.yaml"),
        )
        .map(([, content]) => String(content));
      expect(
        configWrites.some((content) => content.includes(`preset: ${preset}`)),
      ).toBe(true);
    },
  );

  it("keeps an explicit frontend preset when CI supplies non-interactive mode", async () => {
    delete process.env.OMA_YES;
    process.env.CI = "true";

    await install({ preset: "frontend" });

    expect(skillsState.installSkill.mock.calls.map((args) => args[1])).toEqual(
      PRESETS.frontend,
    );
    expect(promptState.select).not.toHaveBeenCalled();
  });

  it("reports the selected skill count separately from installed manifest coverage", async () => {
    await install({ yes: true, preset: "frontend" });

    const installedNote = promptState.note.mock.calls.find(
      (args) => args[1] === "Installed",
    )?.[0];
    expect(installedNote).toContain(
      `Selected skills: ${skillsState.installSkill.mock.calls.length}`,
    );
    expect(installedNote).toContain("Installed skill manifests:");
    expect(installedNote).toContain("Workflow referenced skill manifests:");
  });

  it("uses the system language without prompting and keeps the other interactive prompts", async () => {
    delete process.env.OMA_YES;
    delete process.env.CI;
    vi.stubEnv("LC_ALL", "ko_KR.UTF-8");
    let initialized = false;
    fsState.existsSync.mockImplementation(
      (file: string) =>
        initialized &&
        file.replace(/\\/g, "/").endsWith("/.agents/oma-config.yaml"),
    );
    skillsState.installConfigs.mockImplementationOnce(() => {
      initialized = true;
    });
    promptState.select.mockImplementation(
      async (options) => options.initialValue,
    );
    promptState.multiselect.mockImplementation(
      async (options) => options.initialValues ?? [],
    );
    promptState.confirm.mockResolvedValue(true);

    try {
      await install({
        preset: "frontend",
        codeIntelligence: "oma-code",
        semanticMemory: "none",
        webSearch: "native",
      });

      expect(
        skillsState.installSkill.mock.calls.map((args) => args[1]),
      ).toEqual(PRESETS.frontend);
      expect(promptState.select).not.toHaveBeenCalledWith(
        expect.objectContaining({ message: "Response language?" }),
      );
      expect(promptState.select).toHaveBeenCalledWith(
        expect.objectContaining({ message: "Model preset?" }),
      );
      expect(fsState.writeFileSync).toHaveBeenCalledWith(
        path.join(tmpDir, ".agents", "oma-config.yaml"),
        expect.stringContaining("language: ko"),
      );
      expect(promptState.select).not.toHaveBeenCalledWith(
        expect.objectContaining({ message: "What type of project?" }),
      );
    } finally {
      promptState.select.mockReset();
      promptState.multiselect.mockReset();
      promptState.confirm.mockReset();
    }
  });

  it("uses the system language without prompting in non-interactive mode", async () => {
    vi.stubEnv("LC_ALL", "ja_JP.UTF-8");
    let initialized = false;
    fsState.existsSync.mockImplementation(
      (file: string) =>
        initialized &&
        file.replace(/\\/g, "/").endsWith("/.agents/oma-config.yaml"),
    );
    skillsState.installConfigs.mockImplementationOnce(() => {
      initialized = true;
    });

    await install({ yes: true });

    expect(promptState.select).not.toHaveBeenCalled();
    expect(fsState.writeFileSync).toHaveBeenCalledWith(
      path.join(tmpDir, ".agents", "oma-config.yaml"),
      expect.stringContaining("language: ja"),
    );
  });

  it("rejects an invalid API preset before migration, locks, downloads, or writes", async () => {
    await expect(
      install({ yes: true, preset: "unknown-preset" }),
    ).rejects.toThrow("Unknown skill preset");

    expect(migrationState.migrateGlobalHome).not.toHaveBeenCalled();
    expect(miscState.acquireLock).not.toHaveBeenCalled();
    expect(miscState.downloadAndExtract).not.toHaveBeenCalled();
    expect(skillsState.installSkill).not.toHaveBeenCalled();
    expect(fsState.writeFileSync).not.toHaveBeenCalled();
  });

  it("migrates before acquiring the installation lock and projects common skills before copying", async () => {
    await install({ yes: true });
    expect(migrationState.migrateGlobalHome).toHaveBeenCalledExactlyOnceWith({
      env: expect.objectContaining({ OMA_HOME: tmpDir }),
    });
    expect(
      migrationState.migrateGlobalHome.mock.invocationCallOrder[0],
    ).toBeLessThan(miscState.acquireLock.mock.invocationCallOrder[0] ?? 0);
    expect(
      skillsState.createGlobalSkillDiscoveryLinks.mock.invocationCallOrder[0],
    ).toBeLessThan(skillsState.installShared.mock.invocationCallOrder[0] ?? 0);
  });

  it("takes old entries from the hosts before copying, and names them", async () => {
    const dir = path.join(tmpDir, ".codex", "skills");
    sharedState.moveToSharedFolder.mockReturnValueOnce({
      removed: ["oma-pm", "work"].map((name) => ({
        path: path.join(dir, name),
        name,
        folder: { dir, retired: true },
        kind: "link",
        target: `.agents/skills/${name}`,
        live: true,
      })),
      skipped: [],
    });

    await install({ yes: true });

    expect(sharedState.moveToSharedFolder).toHaveBeenCalledWith(tmpDir);
    expect(
      sharedState.moveToSharedFolder.mock.invocationCallOrder[0],
    ).toBeLessThan(skillsState.installShared.mock.invocationCallOrder[0] ?? 0);
    expect(promptState.note).toHaveBeenCalledWith(
      expect.stringContaining("2 entries, the host reads"),
      "Installed",
    );
  });

  it.each(["conflicts", "deferred"] as const)(
    "stops before locking when migration reports %s",
    async (field) => {
      migrationState.migrateGlobalHome.mockResolvedValueOnce({
        copied: [],
        conflicts: [],
        deferred: [],
        [field]: ["legacy path needs attention"],
      });
      await expect(install({ yes: true })).rejects.toThrow(
        "legacy path needs attention",
      );
      expect(miscState.acquireLock).not.toHaveBeenCalled();
      expect(skillsState.installShared).not.toHaveBeenCalled();
      expect(link).not.toHaveBeenCalled();
    },
  );

  it("does not migrate a global home during project installation", async () => {
    _resetInstallContext();
    setInstallContext({ installRoot: tmpDir, mode: "project" });
    await install({ yes: true });
    expect(migrationState.migrateGlobalHome).not.toHaveBeenCalled();
    expect(skillsState.createGlobalSkillDiscoveryLinks).not.toHaveBeenCalled();
  });

  it("prepares default shared memory after saving providers and before linking", async () => {
    await install({ yes: true });

    expect(memoryState.ensureAgentMemory).toHaveBeenCalledExactlyOnceWith({
      onProgress: expect.any(Function),
    });
    const providerWriteIndex = fsState.writeFileSync.mock.calls.findIndex(
      ([file, content]) =>
        file === path.join(tmpDir, ".agents", "oma-config.yaml") &&
        String(content).includes("semantic_memory: agentmemory"),
    );
    expect(providerWriteIndex).toBeGreaterThanOrEqual(0);
    const prepareOrder =
      memoryState.ensureAgentMemory.mock.invocationCallOrder[0];
    expect(
      fsState.writeFileSync.mock.invocationCallOrder[providerWriteIndex],
    ).toBeLessThan(prepareOrder ?? 0);
    expect(prepareOrder).toBeLessThan(
      vi.mocked(link).mock.invocationCallOrder[0] ?? 0,
    );
    expect(prepareOrder).toBeLessThan(
      promptState.outro.mock.invocationCallOrder[0] ?? 0,
    );
  });

  it.each(["none", "honcho"] as const)(
    "does not prepare AgentMemory when semantic memory is %s",
    async (semanticMemory) => {
      await install({ yes: true, semanticMemory });

      expect(memoryState.ensureAgentMemory).not.toHaveBeenCalled();
      expect(link).toHaveBeenCalled();
      expect(promptState.outro).toHaveBeenCalledWith("Done!");
    },
  );

  it("warns but completes install when shared memory setup fails", async () => {
    const release = vi.fn();
    miscState.acquireLock.mockReturnValue({ ok: true, release });
    memoryState.ensureAgentMemory.mockRejectedValueOnce(
      new Error("memory health check failed"),
    );

    await install({ yes: true });

    expect(promptState.log.warn).toHaveBeenCalledWith(
      expect.stringContaining(
        "Shared memory setup failed: memory health check failed",
      ),
    );
    expect(promptState.log.warn).toHaveBeenCalledWith(
      expect.stringContaining("oma memory setup --start"),
    );
    expect(promptState.outro).toHaveBeenCalledWith("Done!");
    expect(link).toHaveBeenCalled();
    expect(release).toHaveBeenCalledOnce();
    const modeStampCalls = (
      miscState.saveLocalVersion.mock.calls as unknown[][]
    ).filter((args) => args.length === 3);
    expect(modeStampCalls).toHaveLength(1);
  });

  it("says why oma-code could not be fetched, and finishes", async () => {
    const reason = "Could not fetch oma-code from github.com (offline).";
    omaCodeState.installOmaCode.mockRejectedValueOnce(new Error(reason));

    await install({ yes: true });

    expect(promptState.log.warn).toHaveBeenCalledWith(reason);
    expect(promptState.outro).toHaveBeenCalledWith("Done!");
  });

  it("names the links that Git wrote as text, and finishes", async () => {
    const message = "Git wrote .claude/skills as a text file instead of a link";
    linkTextState.linkTextsMessage.mockReturnValueOnce(message);

    await install({ yes: true });

    expect(promptState.log.warn).toHaveBeenCalledWith(message);
    expect(promptState.outro).toHaveBeenCalledWith("Done!");
  });

  it("writes nothing when Git wrote a link that OMA needs as text", async () => {
    const problem = "Git wrote .agents/skills as a text file instead of a link";
    linkTextState.neededLinkProblem.mockReturnValueOnce(problem);

    await expect(install({ yes: true })).rejects.toThrow(problem);

    expect(fsState.writeFileSync).not.toHaveBeenCalled();
    expect(miscState.acquireLock).not.toHaveBeenCalled();
  });

  it("saves alternative providers before linking and sets up neither default", async () => {
    await install({
      yes: true,
      codeIntelligence: "gortex",
      semanticMemory: "honcho",
    });
    const writeIndex = fsState.writeFileSync.mock.calls.findIndex(
      ([file, content]) =>
        file === path.join(tmpDir, ".agents", "oma-config.yaml") &&
        String(content).includes("code_intelligence: gortex"),
    );
    expect(writeIndex).toBeGreaterThanOrEqual(0);
    expect(String(fsState.writeFileSync.mock.calls[writeIndex]?.[1])).toContain(
      "semantic_memory: honcho",
    );
    expect(
      fsState.writeFileSync.mock.invocationCallOrder[writeIndex],
    ).toBeLessThan(vi.mocked(link).mock.invocationCallOrder[0] ?? 0);
    expect(omaCodeState.installOmaCode).not.toHaveBeenCalled();
    expect(memoryState.ensureAgentMemory).not.toHaveBeenCalled();
    // Global root is $HOME, not a codebase: never tracked in Gortex either.
    expect(gortexState.ensureGortexProject).not.toHaveBeenCalled();
  });

  it("stamps mode='project', never 'global', when the install context is project mode", async () => {
    // The stamped mode follows the install context, not this suite's global
    // default: a project install must never be recorded as a global one.
    _resetInstallContext();
    setInstallContext({ installRoot: tmpDir, mode: "project" });

    await install({ yes: true });

    const modeStampCalls = (
      miscState.saveLocalVersion.mock.calls as unknown[][]
    ).filter((args) => args.length === 3);
    expect(modeStampCalls).toEqual([[tmpDir, expect.any(String), "project"]]);
  });

  // link() may set core.hooksPath only then. The files that make a project an
  // installed one are written during the install, so the check has to run first.
  it.each([
    { installed: false, firstInstall: true },
    { installed: true, firstInstall: false },
  ])(
    "links with firstInstall $firstInstall when installed is $installed",
    async ({ installed, firstInstall }) => {
      miscState.hasInstalledProject.mockImplementationOnce(
        () => installed || fsState.writeFileSync.mock.calls.length > 0,
      );

      await install({ yes: true });

      expect(link).toHaveBeenCalledWith(
        expect.objectContaining({ firstInstall }),
      );
    },
  );

  it.todo(
    "never writes .claude.json (FORBIDDEN_VENDOR_FILES) — link() is fully mocked so no real file writes occur",
  );

  // Regression: issue #655 — the pre-prompt migration pass registered Serena
  // MCP into .codex/config.toml purely because the file existed, before the
  // vendor multiselect was shown. Migrations only learn the vendor set the
  // install actually chose; before that, they are allowed no vendor writes.
  it("runs pre-prompt migrations with an empty vendor set", async () => {
    await install({ yes: true });

    expect(miscState.runMigrationsWithStatus).toHaveBeenCalledWith(
      expect.any(String),
      { vendors: [] },
    );
  });

  it("runs post-install migrations with the selected vendor set", async () => {
    await install({ yes: true });

    const calls = miscState.runMigrations.mock.calls as unknown[][];
    const postInstall = calls[calls.length - 1]?.[1] as
      | { vendors: string[] }
      | undefined;
    expect(postInstall?.vendors).toBeInstanceOf(Array);
    // Non-interactive install selects the default vendor set, which is
    // non-empty — the point is that it is a concrete selection, not a guess.
    expect(postInstall?.vendors.length).toBeGreaterThan(0);
  });

  it("keeps the user's own .agents/eval/ files", async () => {
    const realFs = await vi.importActual<typeof import("node:fs")>("node:fs");
    const fixture = path.join(tmpDir, ".agents/eval/my-skill/task.yaml");
    realFs.mkdirSync(path.dirname(fixture), { recursive: true });
    realFs.writeFileSync(fixture, "id: task\n");
    fsState.existsSync.mockImplementation((p: string) =>
      /\/\.agents\/(oma-config\.yaml|eval)$/.test(p.replace(/\\/g, "/")),
    );

    await install({ yes: true });

    expect(realFs.readFileSync(fixture, "utf8")).toBe("id: task\n");
  });

  it("deep-merges existing oma-config.yaml preserving custom_user_field", async () => {
    const customYaml =
      "language: ko\ncustom_user_field: my_value\nmodel_preset: codex\n";
    const configPath = path.join(tmpDir, ".agents", "oma-config.yaml");

    // Seed existsSync to claim oma-config.yaml exists for this tmpDir
    fsState.existsSync.mockImplementation((p: string) => p === configPath);
    // Seed readFileSync to return config with custom field
    fsState.readFileSync.mockImplementation((p: unknown) => {
      if (p === configPath) return customYaml;
      return "language: en\n";
    });

    await install({ yes: true });

    // Find any writeFileSync call targeting the oma-config.yaml path
    const writes = (
      fsState.writeFileSync as ReturnType<typeof vi.fn>
    ).mock.calls.filter((call: unknown[]) => call[0] === configPath);

    // At least one write to oma-config.yaml should have occurred
    const lastWrite = writes[writes.length - 1];
    if (!lastWrite) {
      throw new Error("Expected at least one write");
    }
    const writtenContent = String(lastWrite[1]);
    expect(writtenContent).toContain("custom_user_field: my_value");
  });
});

vi.mock("../../vendors/aside.js", () => ({
  ensureAsideInstalled: vi.fn(),
  resolveAsideCommand: () => "aside",
}));
