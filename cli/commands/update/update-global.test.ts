import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { SelfUpdateResult } from "../../io/self-update.js";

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

// Version/reconciliation tests must not refresh the developer's real toolchain.
const syncSchedulesSpy = vi.hoisted(() =>
  vi.fn(async () => ({ synced: 0, resynced: 0, pruned: 0 })),
);
vi.mock("../../io/video/internal/hyperframes-workspace.js", () => ({
  describeToolchain: vi.fn(() => ({ version: null })),
  ensureLatestToolchain: vi.fn(),
  syncHyperframesSkills: vi.fn(() => ({
    ok: true,
    installed: [],
    updated: [],
    detail: "",
  })),
}));

// ---------------------------------------------------------------------------
// Hoisted mock state
// ---------------------------------------------------------------------------

// Note: `saveLocalVersion` (and other fs-touching manifest helpers) are
// intentionally NOT mocked — the assertions read `_version.json` back from
// disk after update() runs.

const manifestState = vi.hoisted(() => ({
  getLocalVersion: vi.fn(async () => "8.0.0"),
  hasInstalledProject: vi.fn(() => true),
  getNeedsReconcile: vi.fn(() => false),
  setNeedsReconcile: vi.fn(),
}));

const tarballState = vi.hoisted(() => ({
  downloadAndExtract: vi.fn(async () => ({
    dir: "/tmp/mock-update-repo",
    cleanup: vi.fn(),
  })),
  // The running CLI's own version: the release update installs.
  resolveReleaseVersion: vi.fn(() => "8.1.0"),
}));

const linkState = vi.hoisted(() => ({
  link: vi.fn(() => ({
    mergedDocs: [],
    agyInstalled: false,
    agySkipReason: undefined,
  })),
}));

const selfUpdateState = vi.hoisted(() => ({
  maybeSelfUpdate: vi.fn<() => Promise<SelfUpdateResult>>(async () => ({
    triggered: false,
    reason: "disabled",
  })),
  getInstallationInfo: vi.fn<
    () => { updateCommand?: string; updateMessage?: string }
  >(() => ({})),
}));

const githubState = vi.hoisted(() => ({
  isGhInstalled: vi.fn(() => false),
  isGhAuthenticated: vi.fn(() => false),
  isAlreadyStarred: vi.fn(() => false),
}));

const competitorsState = vi.hoisted(() => ({
  promptUninstallCompetitors: vi.fn(async () => {}),
}));

const lockState = vi.hoisted(() => ({
  acquireLock: vi.fn(() => ({ ok: true, release: vi.fn() })),
  bindInstallLockRelease: vi.fn((release: () => void) => release),
}));

const handshakeState = vi.hoisted(() => ({
  storeSerenaHandshakeDetached: vi.fn(async () => {}),
}));
vi.mock("../../platform/serena-handshake.js", () => handshakeState);

const omaCodeState = vi.hoisted(() => ({
  setUpOmaCode: vi.fn(async () => ({ ready: true, notes: [] as string[] })),
  installOmaCodeDetached: vi.fn(),
}));
vi.mock("../../platform/install-lifecycle.js", async (importOriginal) => ({
  ...(await importOriginal<
    typeof import("../../platform/install-lifecycle.js")
  >()),
  ...omaCodeState,
}));

const serenaState = vi.hoisted(() => ({
  ensureSerenaProject: vi.fn(() => ({
    configured: "unchanged",
    maxAnswerChars: false,
    trustedProjects: { changed: false, status: "trusted-by-oma" },
  })),
  ensureOmaSerenaContexts: vi.fn(() => ({ changed: [], failed: [] })),
  inferSerenaLanguages: vi.fn(() => ["typescript"]),
  // Detection is exercised in io/serena.test.ts; here it passes the
  // skill-derived set straight through.
  deriveSerenaLanguages: vi.fn((_cwd: string, languages: string[]) => ({
    languages,
  })),
}));

const serenaBinaryState = vi.hoisted(() => ({
  probeSerenaBinary: vi.fn<
    typeof import("../../io/serena/binary.js").probeSerenaBinary
  >(() => ({ status: "read", version: "Serena 2.1.0" })),
  upgradeSerenaBinary: vi.fn(),
}));

const configState = vi.hoisted(() => ({
  isTelemetryEnabled: vi.fn(() => false),
  loadDevToolsBrowsers: vi.fn(() => undefined),
  loadOmaConfig: vi.fn(
    (
      _root?: string,
    ): ReturnType<typeof import("../../utils/config.js").loadOmaConfig> => ({
      language: "en",
      model_preset: "claude",
    }),
  ),
  loadSerenaConfig: vi.fn(() => ({
    autoUpdate: false,
    trustAllProjects: true,
  })),
}));

const migrationsState = vi.hoisted(() => ({
  runMigrations: vi.fn((): string[] => []),
  runMigrationsWithStatus: vi.fn(() => ({
    actions: [] as string[],
    requiresReconcile: false,
    deferred: [] as { name: string; error: string }[],
  })),
}));

const runtimeMigrationState = vi.hoisted(() => ({
  migrateRuntimeState: vi.fn(async (options: { projectDir: string }) => ({
    ok: true,
    dryRun: false,
    profile: "0",
    projectDir: options.projectDir,
    entries: [] as { status: string; source: string; area: string }[],
  })),
}));

const skillsState = vi.hoisted(() => ({
  REPO: "first-fluke/oh-my-agent",
  INSTALLED_SKILLS_DIR: ".agents/skills",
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
  getInstalledSkillNames: vi.fn((_root: string): string[] => []),
  createGlobalSkillDiscoveryLinks: vi.fn(() => []),
  vendorRequiresHomeConsent: vi.fn(
    (cli: string) => cli === "antigravity" || cli === "hermes",
  ),
}));

// ---------------------------------------------------------------------------
// Module mocks
// ---------------------------------------------------------------------------

/** The file descriptors that are a terminal. */
const terminals = vi.hoisted(() => new Set<number>());
vi.mock("node:tty", async (importOriginal) => ({
  ...(await importOriginal<typeof import("node:tty")>()),
  isatty: (fd: number) => terminals.has(fd),
}));

vi.mock("@clack/prompts", () => ({
  intro: vi.fn(),
  outro: vi.fn(),
  note: vi.fn(),
  cancel: vi.fn(),
  confirm: vi.fn(),
  isCancel: vi.fn(() => false),
  spinner: vi.fn(() => ({
    start: vi.fn(),
    stop: vi.fn(),
    message: vi.fn(),
  })),
  log: {
    success: vi.fn(),
    warn: vi.fn(),
    error: vi.fn(),
    info: vi.fn(),
  },
}));

vi.mock("picocolors", () => ({
  default: new Proxy(
    {},
    {
      get: () => (value: string) => value,
    },
  ),
}));

vi.mock("../../io/github.js", () => githubState);
vi.mock("../../io/self-update.js", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../../io/self-update.js")>()),
  ...selfUpdateState,
}));
vi.mock("../../io/serena.js", () => serenaState);
vi.mock("../../io/serena/binary.js", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../../io/serena/binary.js")>()),
  ...serenaBinaryState,
}));
vi.mock("../../io/tarball.js", () => tarballState);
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
vi.mock("../../platform/manifest.js", async (importOriginal) => {
  // Keep real fs-touching helpers (saveLocalVersion, readVersionInstallMode,
  // readVersionSchemaVersion) so the assertions can read back what update wrote.
  const actual =
    (await importOriginal()) as typeof import("../../platform/manifest.js");
  return {
    ...actual,
    ...manifestState,
  };
});
vi.mock("../../platform/skills-installer.js", () => skillsState);
vi.mock("../../utils/competitors.js", () => competitorsState);
vi.mock("../../utils/install-lock.js", () => lockState);
vi.mock("../../utils/config.js", () => configState);
vi.mock("../../utils/i18n.js", () => ({
  t: vi.fn((key: string) => key),
}));
// Reads the configs in HOME; covered by provider-mcp.test.ts.
vi.mock("../../platform/provider-mcp.js", () => ({
  syncProviderMcp: vi.fn(() => []),
}));
vi.mock("../link/run.js", () => linkState);
vi.mock("../migrations/index.js", () => migrationsState);
vi.mock("../../state/runtime-migration.js", () => runtimeMigrationState);

// ---------------------------------------------------------------------------
// Imports (after mocks)
// ---------------------------------------------------------------------------

import * as clack from "@clack/prompts";
import { maybeApplyRecommendedGitConfig } from "../../io/git-recommended.js";
import {
  _resetInstallContext,
  setInstallContext,
} from "../../platform/install-context.js";
import { update } from "../update/run.js";

const clackConfirm = vi.mocked(clack.confirm);

// ---------------------------------------------------------------------------
// Test helpers
// ---------------------------------------------------------------------------

function seedInstallDir(
  tmpDir: string,
  opts: {
    withMode?: boolean;
    priorVersion?: string;
  } = {},
): void {
  const { withMode = true, priorVersion = "8.0.0" } = opts;

  fs.mkdirSync(path.join(tmpDir, ".agents", "skills"), { recursive: true });

  // _version.json carries install state (version + optional mode/schemaVersion)
  const versionPayload: Record<string, unknown> = { version: priorVersion };
  if (withMode) {
    versionPayload.mode = "global";
    versionPayload.schemaVersion = 2;
    versionPayload.installedAt = "2026-01-01T00:00:00.000Z";
  }
  fs.writeFileSync(
    path.join(tmpDir, ".agents", "skills", "_version.json"),
    `${JSON.stringify(versionPayload, null, 2)}\n`,
  );

  // oma-config.yaml (presence required by update logic paths)
  fs.writeFileSync(
    path.join(tmpDir, ".agents", "oma-config.yaml"),
    "language: en\nmodel_preset: claude\n",
  );
}

/** Run as a person or an agent does: no CI, and these terminals. */
function leaveCi(terminalFds: number[]): void {
  vi.stubEnv("CI", "");
  vi.stubEnv("OMA_YES", "");
  for (const fd of terminalFds) terminals.add(fd);
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

describe("update --global: _install.json lifecycle", () => {
  let tmpDir: string;
  const originalOmaHome = process.env.OMA_HOME;
  const originalCi = process.env.CI;

  beforeEach(() => {
    tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "oma-update-global-"));
    process.env.OMA_HOME = tmpDir;
    // Use CI=true so update() skips TTY-specific paths (console.clear etc.)
    process.env.CI = "true";
    terminals.clear();

    vi.clearAllMocks();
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

    // Reset manifest mocks to sensible defaults
    tarballState.resolveReleaseVersion.mockReturnValue("8.1.0");
    manifestState.getLocalVersion.mockResolvedValue("8.0.0");
    manifestState.hasInstalledProject.mockReturnValue(true);
    manifestState.getNeedsReconcile.mockReturnValue(false);
    manifestState.setNeedsReconcile.mockReset();
    skillsState.getInstalledSkillNames.mockReset().mockReturnValue([]);

    lockState.acquireLock.mockReturnValue({ ok: true, release: vi.fn() });
    migrationsState.runMigrations.mockReturnValue([]);
    migrationsState.runMigrationsWithStatus.mockReturnValue({
      actions: [],
      requiresReconcile: false,
      deferred: [],
    });
    runtimeMigrationState.migrateRuntimeState.mockImplementation(
      async (options) => ({
        ok: true,
        dryRun: false,
        profile: "0",
        projectDir: options.projectDir,
        entries: [],
      }),
    );
    selfUpdateState.maybeSelfUpdate.mockResolvedValue({
      triggered: false,
      reason: "disabled",
    });
    selfUpdateState.getInstallationInfo.mockReturnValue({});
    configState.loadSerenaConfig.mockReturnValue({
      autoUpdate: false,
      trustAllProjects: true,
    });
    serenaBinaryState.probeSerenaBinary
      .mockReset()
      .mockReturnValue({ status: "read", version: "Serena 2.1.0" });
    serenaBinaryState.upgradeSerenaBinary.mockReset();
    configState.loadOmaConfig.mockReturnValue({
      language: "en",
      model_preset: "claude",
    });

    // tarball mock — returns a distinct fake repo dir (sibling of tmpDir) with
    // a minimal seeded .agents tree so update.ts's cpSync(repoDir/.agents, cwd/.agents)
    // copies between two distinct directories.
    const repoDir = fs.mkdtempSync(path.join(os.tmpdir(), "oma-update-repo-"));
    fs.mkdirSync(path.join(repoDir, ".agents", "skills"), { recursive: true });
    fs.writeFileSync(
      path.join(repoDir, ".agents", "skills", "_version.json"),
      `${JSON.stringify({ version: "8.1.0" })}\n`,
    );
    tarballState.downloadAndExtract.mockResolvedValue({
      dir: repoDir,
      cleanup: vi.fn(() =>
        fs.rmSync(repoDir, { recursive: true, force: true }),
      ),
    });

    seedInstallDir(tmpDir);
  });

  afterEach(() => {
    fs.rmSync(tmpDir, { recursive: true, force: true });

    vi.unstubAllEnvs();
    if (originalOmaHome === undefined) delete process.env.OMA_HOME;
    else process.env.OMA_HOME = originalOmaHome;

    if (originalCi === undefined) delete process.env.CI;
    else process.env.CI = originalCi;

    _resetInstallContext();
    vi.restoreAllMocks();
  });

  it("stamps refreshed installedAt + new version into _version.json after update", async () => {
    await update({ global: true, force: true, ci: true });
    expect(runtimeMigrationState.migrateRuntimeState).not.toHaveBeenCalled();

    const versionPath = path.join(tmpDir, ".agents", "skills", "_version.json");
    const raw = fs.readFileSync(versionPath, "utf-8");
    const meta = JSON.parse(raw) as {
      version: string;
      mode: string;
      installedAt: string;
      schemaVersion: number;
    };

    expect(meta.version).toBe("8.1.0");
    expect(meta.mode).toBe("global");
    expect(meta.schemaVersion).toBe(2);
    // installedAt must have been refreshed
    expect(meta.installedAt).not.toBe("2026-01-01T00:00:00.000Z");
    expect(new Date(meta.installedAt).toISOString()).toBe(meta.installedAt);
  });

  it.each([false, true])(
    "does not offer to uninstall other tools during update (ci=%s)",
    async (ci) => {
      const previousOmaYes = process.env.OMA_YES;
      delete process.env.CI;
      delete process.env.OMA_YES;
      vi.spyOn(console, "clear").mockImplementation(() => {});

      try {
        await update({ global: true, force: true, ci });

        expect(
          competitorsState.promptUninstallCompetitors,
        ).not.toHaveBeenCalled();
        expect(linkState.link).toHaveBeenCalled();
      } finally {
        if (previousOmaYes === undefined) delete process.env.OMA_YES;
        else process.env.OMA_YES = previousOmaYes;
      }
    },
  );

  it.each([
    ["asks a person at a terminal", [0, 1], false],
    ["asks nothing without a terminal", [], true],
  ])("%s at the end of an update", async (_name, fds, nonInteractive) => {
    leaveCi(fds);
    vi.spyOn(console, "clear").mockImplementation(() => {});
    githubState.isGhInstalled.mockReturnValue(true);
    githubState.isGhAuthenticated.mockReturnValue(true);
    githubState.isAlreadyStarred.mockReturnValue(false);

    try {
      await update({ global: true, force: true });

      expect(maybeApplyRecommendedGitConfig).toHaveBeenCalledExactlyOnceWith({
        nonInteractive,
      });
      // The offer to star the repository.
      expect(clackConfirm).toHaveBeenCalledTimes(nonInteractive ? 0 : 1);
      expect(linkState.link).toHaveBeenCalled();
    } finally {
      githubState.isGhInstalled.mockReset();
      githubState.isGhAuthenticated.mockReset();
      githubState.isAlreadyStarred.mockReset();
    }
  });

  it("migrates before acquiring the update lock and projects common skills before copying", async () => {
    await update({ global: true, force: true, ci: true });
    expect(migrationState.migrateGlobalHome).toHaveBeenCalledExactlyOnceWith({
      env: expect.objectContaining({ OMA_HOME: tmpDir }),
    });
    expect(
      migrationState.migrateGlobalHome.mock.invocationCallOrder[0],
    ).toBeLessThan(lockState.acquireLock.mock.invocationCallOrder[0] ?? 0);
    expect(
      skillsState.createGlobalSkillDiscoveryLinks.mock.invocationCallOrder[0],
    ).toBeLessThan(
      tarballState.downloadAndExtract.mock.invocationCallOrder[0] ?? 0,
    );
  });

  it("continues updating and reports active legacy Serena as pending", async () => {
    const pending = "Legacy Serena daemon or bridge is active: /legacy/oma";
    migrationState.migrateGlobalHome.mockResolvedValueOnce({
      copied: [],
      conflicts: [],
      deferred: [pending],
    });
    const log = vi.spyOn(console, "log").mockImplementation(() => {});

    await update({ global: true, force: true, ci: true });

    expect(lockState.acquireLock).toHaveBeenCalled();
    expect(tarballState.downloadAndExtract).toHaveBeenCalled();
    expect(linkState.link).toHaveBeenCalled();
    expect(log).toHaveBeenCalledWith(pending);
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
      await expect(
        update({ global: true, force: true, ci: true }),
      ).rejects.toThrow("legacy path needs attention");
      expect(lockState.acquireLock).not.toHaveBeenCalled();
      expect(tarballState.downloadAndExtract).not.toHaveBeenCalled();
      expect(linkState.link).not.toHaveBeenCalled();
    },
  );

  it("does not migrate a global home during a project update", async () => {
    _resetInstallContext();
    setInstallContext({ installRoot: tmpDir, mode: "project" });
    await update({ force: true, ci: true });
    expect(migrationState.migrateGlobalHome).not.toHaveBeenCalled();
    expect(skillsState.createGlobalSkillDiscoveryLinks).not.toHaveBeenCalled();
  });

  it("prepares shared memory before linking and reporting an updated version", async () => {
    const output = vi.spyOn(console, "log").mockImplementation(() => {});

    await update({ global: true, force: true, ci: true });

    expect(memoryState.ensureAgentMemory).toHaveBeenCalledExactlyOnceWith({
      onProgress: expect.any(Function),
    });
    expect(
      memoryState.ensureAgentMemory.mock.invocationCallOrder[0],
    ).toBeLessThan(linkState.link.mock.invocationCallOrder[0] ?? 0);
    expect(manifestState.setNeedsReconcile).toHaveBeenCalledWith(tmpDir, false);
    const clearIndex = manifestState.setNeedsReconcile.mock.calls.findIndex(
      ([, pending]) => pending === false,
    );
    expect(
      manifestState.setNeedsReconcile.mock.invocationCallOrder[clearIndex],
    ).toBeGreaterThan(linkState.link.mock.invocationCallOrder[0] ?? 0);
    const completed = output.mock.calls.findIndex(([message]) =>
      String(message).includes("Updated OMA assets to version 8.1.0"),
    );
    expect(completed).toBeGreaterThanOrEqual(0);
    expect(
      memoryState.ensureAgentMemory.mock.invocationCallOrder[0],
    ).toBeLessThan(output.mock.invocationCallOrder[completed] ?? 0);
  });

  it("makes missing folders for reports in a project that is current", async () => {
    _resetInstallContext();
    setInstallContext({ installRoot: tmpDir, mode: "project" });
    manifestState.getLocalVersion.mockResolvedValue("8.1.0");

    await update({ ci: true });

    expect(linkState.link).not.toHaveBeenCalled();
    expect(fs.readdirSync(path.join(tmpDir, ".agents"))).toEqual(
      expect.arrayContaining(["results", "state"]),
    );
  });

  it("prepares shared memory when an already-current global update skips the download", async () => {
    manifestState.getLocalVersion.mockResolvedValue("8.1.0");
    migrationState.migrateGlobalHome.mockResolvedValueOnce({
      copied: [path.join(tmpDir, ".agents")],
      conflicts: [],
      deferred: [],
    });
    const output = vi.spyOn(console, "log").mockImplementation(() => {});

    await update({ global: true, ci: true });

    expect(memoryState.ensureAgentMemory).toHaveBeenCalledOnce();
    expect(tarballState.downloadAndExtract).not.toHaveBeenCalled();
    expect(linkState.link).toHaveBeenCalledWith({
      root: tmpDir,
      quiet: true,
    });
    const completed = output.mock.calls.findIndex(([message]) =>
      String(message).includes("OMA assets are already up to date!"),
    );
    expect(completed).toBeGreaterThanOrEqual(0);
    expect(
      memoryState.ensureAgentMemory.mock.invocationCallOrder[0],
    ).toBeLessThan(output.mock.invocationCallOrder[completed] ?? 0);
  });

  it("retries a Serena v1 upgrade when OMA assets are current", async () => {
    manifestState.getLocalVersion.mockResolvedValue("8.1.0");
    configState.loadSerenaConfig.mockReturnValue({
      autoUpdate: true,
      trustAllProjects: true,
    });
    serenaBinaryState.probeSerenaBinary.mockReturnValueOnce({
      status: "read",
      version: "Serena 1.8.0",
    });

    await update({ global: true, ci: true });

    expect(serenaBinaryState.upgradeSerenaBinary).toHaveBeenCalledOnce();
    expect(tarballState.downloadAndExtract).not.toHaveBeenCalled();
  });

  describe("when the Serena check does not finish", () => {
    const unchecked = {
      status: "unchecked",
      timedOut: true,
      message:
        "Serena is installed (/bin/serena), but `serena --version` did not finish within 20 seconds, so its version was not checked.",
    } as const;

    it("says so on an install that is current, and leaves nothing to set up", async () => {
      manifestState.getLocalVersion.mockResolvedValue("8.1.0");
      serenaBinaryState.probeSerenaBinary.mockReturnValue(unchecked);
      const output = vi.spyOn(console, "log").mockImplementation(() => {});

      await update({ global: true, ci: true });

      const messages = output.mock.calls.flat().join("\n");
      expect(messages).toContain(unchecked.message);
      expect(messages).not.toContain("Serena is missing");
      expect(messages).toContain("OMA assets are already up to date!");
    });

    it("says so after the upgrade that made the next start a cold one", async () => {
      configState.loadSerenaConfig.mockReturnValue({
        autoUpdate: true,
        trustAllProjects: true,
      });
      serenaBinaryState.probeSerenaBinary
        .mockReturnValueOnce({ status: "read", version: "Serena 2.1.0" })
        .mockReturnValueOnce(unchecked);
      const output = vi.spyOn(console, "log").mockImplementation(() => {});

      await update({ global: true, force: true, ci: true });

      expect(serenaBinaryState.upgradeSerenaBinary).toHaveBeenCalledOnce();
      const messages = output.mock.calls.flat().join("\n");
      expect(messages).toContain("Serena upgrade check completed.");
      expect(messages).toContain(unchecked.message);
      expect(messages).not.toContain("Serena is missing");
    });
  });

  it("tells how to install a Serena that is missing", async () => {
    manifestState.getLocalVersion.mockResolvedValue("8.1.0");
    serenaBinaryState.probeSerenaBinary.mockReturnValue({ status: "missing" });
    const output = vi.spyOn(console, "log").mockImplementation(() => {});

    await update({ global: true, ci: true });

    const messages = output.mock.calls.flat().join("\n");
    expect(messages).toContain(
      "Serena is missing. Run `uv tool install -p 3.13 serena-agent@latest`.",
    );
    expect(messages).toContain("OMA assets are current.");
  });

  it("does not call a Serena version that it cannot parse outdated", async () => {
    manifestState.getLocalVersion.mockResolvedValue("8.1.0");
    serenaBinaryState.probeSerenaBinary.mockReturnValue({
      status: "read",
      version: "unrecognized",
    });
    const output = vi.spyOn(console, "log").mockImplementation(() => {});

    await update({ global: true, ci: true });

    const messages = output.mock.calls.flat().join("\n");
    expect(messages).not.toContain("Serena v2 is required");
    expect(messages).toContain("OMA assets are already up to date!");
  });

  it("shows both deferred CUE migration and outdated Serena without redownloading assets", async () => {
    manifestState.getLocalVersion.mockResolvedValue("8.1.0");
    serenaBinaryState.probeSerenaBinary.mockReturnValue({
      status: "read",
      version: "Serena 1.8.0",
    });
    migrationsState.runMigrationsWithStatus.mockReturnValue({
      actions: [],
      requiresReconcile: false,
      deferred: [
        {
          name: "039-remove-cue-config",
          error: "Kept .agents/oma-config.cue. cue is unavailable.",
        },
      ],
    });
    const output = vi.spyOn(console, "log").mockImplementation(() => {});

    await update({ global: true, ci: true });

    expect(serenaBinaryState.upgradeSerenaBinary).not.toHaveBeenCalled();
    expect(tarballState.downloadAndExtract).not.toHaveBeenCalled();
    const messages = output.mock.calls.flat().join("\n");
    expect(messages).toContain("Kept .agents/oma-config.cue");
    expect(messages).toContain("uv tool upgrade serena-agent");
    expect(messages).toContain("OMA assets are current.");
  });

  it.each(["none", "honcho"] as const)(
    "respects the preserved local provider %s during a forced update",
    async (provider) => {
      const actualConfig = await vi.importActual<
        typeof import("../../utils/config.js")
      >("../../utils/config.js");
      configState.loadOmaConfig.mockImplementation(actualConfig.loadOmaConfig);
      fs.writeFileSync(
        path.join(tmpDir, ".agents", "oma-config.local.yaml"),
        `providers:\n  semantic_memory: ${provider}\n`,
      );
      const { dir: repoDir } = await tarballState.downloadAndExtract();
      fs.writeFileSync(
        path.join(repoDir, ".agents", "oma-config.yaml"),
        "providers:\n  semantic_memory: agentmemory\n",
      );

      await update({ global: true, force: true, ci: true });

      expect(memoryState.ensureAgentMemory).not.toHaveBeenCalled();
      expect(linkState.link).toHaveBeenCalled();
      expect(actualConfig.loadOmaConfig(tmpDir)?.providers).toMatchObject({
        semantic_memory: provider,
      });
    },
  );

  it("uses the final force-reset provider instead of the previous base preference", async () => {
    const actualConfig = await vi.importActual<
      typeof import("../../utils/config.js")
    >("../../utils/config.js");
    configState.loadOmaConfig.mockImplementation(actualConfig.loadOmaConfig);
    fs.writeFileSync(
      path.join(tmpDir, ".agents", "oma-config.yaml"),
      "providers:\n  semantic_memory: none\n",
    );
    const { dir: repoDir } = await tarballState.downloadAndExtract();
    fs.writeFileSync(
      path.join(repoDir, ".agents", "oma-config.yaml"),
      "providers:\n  semantic_memory: agentmemory\n",
    );

    await update({ global: true, force: true, ci: true });

    expect(memoryState.ensureAgentMemory).toHaveBeenCalledOnce();
    expect(actualConfig.loadOmaConfig(tmpDir)?.providers).toMatchObject({
      semantic_memory: "agentmemory",
    });
  });

  it.each([false, true])(
    "warns but completes when shared memory setup fails (already-current=%s)",
    async (alreadyCurrent) => {
      if (alreadyCurrent)
        manifestState.getLocalVersion.mockResolvedValue("8.1.0");
      const release = vi.fn();
      lockState.acquireLock.mockReturnValue({ ok: true, release });
      memoryState.ensureAgentMemory.mockRejectedValueOnce(
        new Error("memory health check failed"),
      );
      const output = vi.spyOn(console, "log").mockImplementation(() => {});
      const err = vi.spyOn(console, "error").mockImplementation(() => {});

      await update({ global: true, ci: true });

      expect(release).toHaveBeenCalledOnce();
      expect(linkState.link).toHaveBeenCalled();
      expect(selfUpdateState.maybeSelfUpdate).toHaveBeenCalled();
      expect(err).not.toHaveBeenCalled();
      const messages = output.mock.calls.flat().join("\n");
      expect(messages).toContain(
        "Shared memory setup failed: memory health check failed",
      );
      expect(messages).toContain("oma memory setup --start");
      const version = JSON.parse(
        fs.readFileSync(
          path.join(tmpDir, ".agents", "skills", "_version.json"),
          "utf8",
        ),
      );
      expect(version.version).toBe(alreadyCurrent ? "8.0.0" : "8.1.0");
    },
  );

  it("completes and clears reconcile when shared memory setup fails", async () => {
    lockState.acquireLock.mockReturnValue({ ok: true, release: vi.fn() });
    memoryState.ensureAgentMemory.mockRejectedValueOnce(
      new Error("memory health check failed"),
    );
    const output = vi.spyOn(console, "log").mockImplementation(() => {});
    vi.spyOn(console, "error").mockImplementation(() => {});

    await update({ global: true, ci: true });

    expect(linkState.link).toHaveBeenCalled();
    expect(manifestState.setNeedsReconcile).toHaveBeenCalledWith(tmpDir, false);
    expect(output.mock.calls.flat().join("\n")).toContain(
      "Shared memory setup failed: memory health check failed",
    );
  });

  it("preserves selected skills and MCP across interrupted copy finalization and retries", async () => {
    const actualManifest = await vi.importActual<
      typeof import("../../platform/manifest.js")
    >("../../platform/manifest.js");
    const actualSkills = await vi.importActual<
      typeof import("../../platform/skills-installer/skill-symlinks.js")
    >("../../platform/skills-installer/skill-symlinks.js");
    manifestState.getLocalVersion.mockResolvedValue("8.1.0");
    manifestState.getNeedsReconcile.mockImplementation(() =>
      actualManifest.getNeedsReconcile(tmpDir),
    );
    manifestState.setNeedsReconcile.mockImplementation(
      actualManifest.setNeedsReconcile,
    );
    skillsState.getInstalledSkillNames.mockImplementation(
      actualSkills.getInstalledSkillNames,
    );
    await actualManifest.saveLocalVersion(tmpDir, "8.1.0", "global");
    actualManifest.setNeedsReconcile(tmpDir, true);
    const selectedSkill = path.join(
      tmpDir,
      ".agents",
      "skills",
      "oma-backend",
      "SKILL.md",
    );
    fs.mkdirSync(path.dirname(selectedSkill), { recursive: true });
    fs.writeFileSync(selectedSkill, "original backend skill");
    const { dir: repoDir, cleanup } = await tarballState.downloadAndExtract();
    tarballState.downloadAndExtract.mockClear();
    tarballState.downloadAndExtract.mockResolvedValue({
      dir: repoDir,
      cleanup: vi.fn(),
    });
    for (const name of ["oma-backend", "oma-video"]) {
      const skillPath = path.join(
        repoDir,
        ".agents",
        "skills",
        name,
        "SKILL.md",
      );
      fs.mkdirSync(path.dirname(skillPath), { recursive: true });
      fs.writeFileSync(skillPath, `updated ${name} skill`);
    }
    const mcp = path.join(tmpDir, ".agents", "mcp.json");
    fs.writeFileSync(mcp, '{"user":true}');
    fs.writeFileSync(
      path.join(repoDir, ".agents", "mcp.json"),
      '{"release":true}',
    );
    const oldTime = new Date("2001-01-01T00:00:00Z");
    fs.utimesSync(mcp, oldTime, oldTime);
    migrationsState.runMigrations
      .mockReturnValueOnce([])
      .mockImplementationOnce(() => {
        throw new Error("post-copy interrupted");
      });
    memoryState.ensureAgentMemory.mockRejectedValueOnce(
      new Error("memory health check failed"),
    );
    const output = vi.spyOn(console, "log").mockImplementation(() => {});
    vi.spyOn(console, "error").mockImplementation(() => {});

    try {
      await expect(update({ global: true, ci: true })).rejects.toThrow(
        "post-copy interrupted",
      );
      expect(actualSkills.getInstalledSkillNames(tmpDir)).toEqual([
        "oma-backend",
      ]);
      expect(fs.readFileSync(mcp, "utf8")).toBe('{"user":true}');
      expect(fs.statSync(mcp).mtimeMs).toBe(oldTime.getTime());

      await update({ global: true, ci: true });

      expect(fs.readFileSync(selectedSkill, "utf8")).toBe(
        "updated oma-backend skill",
      );
      expect(actualManifest.getNeedsReconcile(tmpDir)).toBe(false);
      expect(linkState.link).toHaveBeenCalledOnce();
      expect(output.mock.calls.flat().join("\n")).toContain(
        "Shared memory setup failed: memory health check failed",
      );

      await update({ global: true, ci: true });

      expect(actualSkills.getInstalledSkillNames(tmpDir)).toEqual([
        "oma-backend",
      ]);
      expect(
        fs.existsSync(path.join(tmpDir, ".agents", "skills", "oma-video")),
      ).toBe(false);
      expect(memoryState.ensureAgentMemory).toHaveBeenCalledTimes(2);
      expect(tarballState.downloadAndExtract).toHaveBeenCalledTimes(2);
      expect(linkState.link).toHaveBeenCalledTimes(2);
      expect(actualManifest.getNeedsReconcile(tmpDir)).toBe(false);
    } finally {
      cleanup();
    }
  });

  it.each(["project", "global"] as const)(
    "scopes post-update scheduler reconciliation in %s mode",
    async (mode) => {
      _resetInstallContext();
      setInstallContext({ installRoot: tmpDir, mode });
      vi.spyOn(process, "cwd").mockReturnValue(tmpDir);
      await update({
        global: mode === "global",
        ci: true,
        withNewSkills: true,
      });
      expect(syncSchedulesSpy).toHaveBeenCalledExactlyOnceWith(
        mode === "global" ? {} : { workspace: tmpDir, repairLaunchers: true },
      );
    },
  );

  it("migrates project runtime before an already-current update returns", async () => {
    _resetInstallContext();
    setInstallContext({ installRoot: tmpDir, mode: "project" });
    vi.spyOn(process, "cwd").mockReturnValue(tmpDir);
    manifestState.getLocalVersion.mockResolvedValue("8.1.0");
    await update({ ci: true });
    expect(
      runtimeMigrationState.migrateRuntimeState,
    ).toHaveBeenCalledExactlyOnceWith({ projectDir: tmpDir });
    expect(tarballState.downloadAndExtract).not.toHaveBeenCalled();
    expect(memoryState.ensureAgentMemory).toHaveBeenCalledOnce();
  });

  it.each([false, true])(
    "preserves the local config byte-for-byte during update (force=%s)",
    async (force) => {
      const { dir: repoDir } = await tarballState.downloadAndExtract();
      fs.writeFileSync(
        path.join(tmpDir, ".agents", "oma-config.local.yaml"),
        '// personal settings\nmodel_preset: "free"\n',
      );
      fs.writeFileSync(
        path.join(repoDir, ".agents", "oma-config.local.yaml"),
        "accidentally included upstream local settings",
      );
      await update({ global: true, force, ci: true });
      expect(
        fs.readFileSync(
          path.join(tmpDir, ".agents", "oma-config.local.yaml"),
          "utf8",
        ),
      ).toBe('// personal settings\nmodel_preset: "free"\n');
    },
  );

  // Note: through the full update flow, `cpSync` overwrites
  // `_version.json` with the bundled (fresh) copy before `saveLocalVersion`
  // runs, so unrelated fields like `needsReconcile` are not preserved
  // end-to-end. Direct field-preservation behaviour of `saveLocalVersion`
  // is covered by manifest-level unit tests.

  it("backfills mode when _version.json is legacy (schemaVersion=1, no mode)", async () => {
    // Reseed _version.json without mode (legacy shape)
    const versionPath = path.join(tmpDir, ".agents", "skills", "_version.json");
    fs.writeFileSync(
      versionPath,
      `${JSON.stringify({ version: "8.0.0" }, null, 2)}\n`,
    );

    await update({ global: true, force: true, ci: true });

    const after = JSON.parse(fs.readFileSync(versionPath, "utf-8")) as {
      mode: string;
      schemaVersion: number;
    };
    expect(after.mode).toBe("global");
    expect(after.schemaVersion).toBe(2);
  });

  it("writes the running CLI's version after update", async () => {
    await update({ global: true, force: true, ci: true });

    const versionPath = path.join(tmpDir, ".agents", "skills", "_version.json");
    const meta = JSON.parse(fs.readFileSync(versionPath, "utf-8")) as {
      version: string;
    };
    expect(meta.version).toBe("8.1.0");
  });

  // `bunx oh-my-agent@X update` installs release X, whatever main points at.
  it("pins the download to the running CLI's own release", async () => {
    tarballState.resolveReleaseVersion.mockReturnValue("8.0.5");

    await update({ global: true, force: true, ci: true });

    expect(tarballState.downloadAndExtract).toHaveBeenCalledWith({
      version: "8.0.5",
    });
    const versionPath = path.join(tmpDir, ".agents", "skills", "_version.json");
    expect(JSON.parse(fs.readFileSync(versionPath, "utf-8")).version).toBe(
      "8.0.5",
    );
  });

  it.each<{ cli: SelfUpdateResult; detached: number }>([
    { cli: { triggered: false, reason: "up-to-date" }, detached: 0 },
    { cli: { triggered: true, latest: "8.2.0" }, detached: 1 },
  ])(
    "gets oma-code, and lets only a CLI that it updated get another one ($cli)",
    async ({ cli, detached }) => {
      configState.loadOmaConfig.mockReturnValue({
        language: "en",
        model_preset: "claude",
        providers: { code_intelligence: "oma-code" },
      });
      selfUpdateState.maybeSelfUpdate.mockResolvedValue(cli);

      await update({ global: true, ci: true });

      expect(omaCodeState.setUpOmaCode).toHaveBeenCalledOnce();
      expect(omaCodeState.installOmaCodeDetached).toHaveBeenCalledTimes(
        detached,
      );
    },
  );

  it("skips the download when the installed assets match the running CLI", async () => {
    tarballState.resolveReleaseVersion.mockReturnValue("8.0.0");

    await update({ global: true, ci: true });

    expect(tarballState.downloadAndExtract).not.toHaveBeenCalled();
  });

  it.each([
    [{}, "npx oh-my-agent@latest update"],
    [
      { updateCommand: "npm install -g oh-my-agent@latest" },
      "npm install -g oh-my-agent@latest",
    ],
  ])(
    "names both versions and the newer CLI command when --allow-downgrade replaces newer assets (%j)",
    async (installation, command) => {
      manifestState.getLocalVersion.mockResolvedValue("8.2.0");
      selfUpdateState.getInstallationInfo.mockReturnValue(installation);
      const output = vi.spyOn(console, "log").mockImplementation(() => {});

      await update({ global: true, ci: true, allowDowngrade: true });

      expect(output.mock.calls.flat().join("\n")).toContain(
        `Installed assets are 8.2.0, newer than this CLI (8.1.0). This run replaces them with 8.1.0. To keep the newer assets, stop and use a newer CLI: \`${command}\``,
      );
      expect(tarballState.downloadAndExtract).toHaveBeenCalledWith({
        version: "8.1.0",
      });
      // The override replaces the guard, not the post-update self-update.
      expect(selfUpdateState.maybeSelfUpdate).toHaveBeenCalledTimes(1);
      // The new CLI stores Serena's answers, so it has to be installed first.
      expect(handshakeState.storeSerenaHandshakeDetached).toHaveBeenCalledWith(
        expect.any(String),
        { wait: false },
      );
      expect(
        handshakeState.storeSerenaHandshakeDetached.mock.invocationCallOrder[0],
      ).toBeGreaterThan(
        selfUpdateState.maybeSelfUpdate.mock.invocationCallOrder[0] ?? 0,
      );
    },
  );

  describe("an older CLI than the installed assets", () => {
    /** Call counts of every step that writes assets or state; all zero when nothing was written. */
    function writeCallCounts(): Record<string, number> {
      return {
        downloadAndExtract: tarballState.downloadAndExtract.mock.calls.length,
        migrateGlobalHome: migrationState.migrateGlobalHome.mock.calls.length,
        acquireLock: lockState.acquireLock.mock.calls.length,
        runMigrationsWithStatus:
          migrationsState.runMigrationsWithStatus.mock.calls.length,
        runMigrations: migrationsState.runMigrations.mock.calls.length,
        migrateRuntimeState:
          runtimeMigrationState.migrateRuntimeState.mock.calls.length,
        link: linkState.link.mock.calls.length,
        setNeedsReconcile: manifestState.setNeedsReconcile.mock.calls.length,
      };
    }
    const NOTHING_WRITTEN = {
      downloadAndExtract: 0,
      migrateGlobalHome: 0,
      acquireLock: 0,
      runMigrationsWithStatus: 0,
      runMigrations: 0,
      migrateRuntimeState: 0,
      link: 0,
      setNeedsReconcile: 0,
    };

    beforeEach(() => {
      manifestState.getLocalVersion.mockResolvedValue("8.2.0");
    });

    it("updates the CLI first, writes no assets and asks for a second run", async () => {
      selfUpdateState.maybeSelfUpdate.mockResolvedValue({
        triggered: true,
        latest: "8.2.0",
      });
      const output = vi.spyOn(console, "log").mockImplementation(() => {});

      await update({ global: true, ci: true });

      expect(selfUpdateState.maybeSelfUpdate).toHaveBeenCalledTimes(1);
      expect(selfUpdateState.maybeSelfUpdate).toHaveBeenCalledWith(
        expect.objectContaining({ enabled: true }),
      );
      expect(writeCallCounts()).toEqual(NOTHING_WRITTEN);
      const text = output.mock.calls.flat().join("\n");
      expect(text).toContain(
        "Installed assets are 8.2.0, newer than this CLI (8.1.0).",
      );
      expect(text).toContain(
        "Run `oma update --global` again with the new CLI.",
      );
    });

    it("stops without writing and names the command when auto_update_cli is off", async () => {
      configState.loadOmaConfig.mockReturnValue({
        language: "en",
        model_preset: "claude",
        auto_update_cli: false,
      });
      selfUpdateState.maybeSelfUpdate.mockResolvedValue({
        triggered: false,
        reason: "disabled",
      });
      selfUpdateState.getInstallationInfo.mockReturnValue({
        updateCommand: "bun add -g oh-my-agent@latest",
      });
      vi.spyOn(console, "error").mockImplementation(() => {});

      await expect(update({ global: true, ci: true })).rejects.toThrow(
        /auto_update_cli: false.*bun add -g oh-my-agent@latest.*--allow-downgrade/,
      );

      expect(selfUpdateState.maybeSelfUpdate).toHaveBeenCalledWith(
        expect.objectContaining({ enabled: false }),
      );
      expect(writeCallCounts()).toEqual(NOTHING_WRITTEN);
    });

    it.each([
      ["update-failed"],
      ["spawn-failed"],
      ["fetch-failed"],
      ["path-conflict"],
    ] as const)(
      "stops without writing when the CLI update ends as %s",
      async (reason) => {
        selfUpdateState.maybeSelfUpdate.mockResolvedValue({
          triggered: reason !== "fetch-failed",
          reason,
        });
        vi.spyOn(console, "error").mockImplementation(() => {});

        await expect(update({ global: true, ci: true })).rejects.toThrow(
          new RegExp(`${reason}.*--allow-downgrade`),
        );

        expect(writeCallCounts()).toEqual(NOTHING_WRITTEN);
      },
    );

    it("tells a version-manager install to update by hand", async () => {
      selfUpdateState.maybeSelfUpdate.mockResolvedValue({
        triggered: false,
        reason: "non-upgradable",
      });
      selfUpdateState.getInstallationInfo.mockReturnValue({
        updateMessage: "Cannot tell how this copy was installed.",
      });
      vi.spyOn(console, "error").mockImplementation(() => {});

      await expect(update({ global: true, ci: true })).rejects.toThrow(
        /Cannot tell how this copy was installed\..*npx oh-my-agent@latest update/,
      );

      expect(writeCallCounts()).toEqual(NOTHING_WRITTEN);
    });

    it("does not treat a registry release older than the assets as a fix", async () => {
      selfUpdateState.maybeSelfUpdate.mockResolvedValue({
        triggered: true,
        latest: "8.1.5",
      });
      vi.spyOn(console, "error").mockImplementation(() => {});

      await expect(update({ global: true, ci: true })).rejects.toThrow(
        /--allow-downgrade/,
      );

      expect(writeCallCounts()).toEqual(NOTHING_WRITTEN);
    });

    it("never downgrades in a non-interactive run without the flag", async () => {
      selfUpdateState.maybeSelfUpdate.mockResolvedValue({
        triggered: false,
        reason: "disabled",
      });
      vi.spyOn(console, "error").mockImplementation(() => {});

      await expect(
        update({ global: true, ci: true, yes: true }),
      ).rejects.toThrow(
        /Automatic CLI update is off \(auto_update_cli: false\)\..*--allow-downgrade/,
      );

      expect(clackConfirm).not.toHaveBeenCalled();
      expect(writeCallCounts()).toEqual(NOTHING_WRITTEN);
    });

    it.each([
      ["asks a person at a terminal before replacing the assets", [0, 1], 1],
      ["asks nothing without a terminal", [], 0],
    ])("%s and stops without a yes", async (_name, fds, questions) => {
      leaveCi(fds);
      selfUpdateState.maybeSelfUpdate.mockResolvedValue({
        triggered: false,
        reason: "disabled",
      });
      clackConfirm.mockResolvedValueOnce(false);
      const exitCode = process.exitCode;

      try {
        await update({ global: true });

        expect(clackConfirm).toHaveBeenCalledTimes(questions);
        expect(vi.mocked(clack.log.error)).toHaveBeenCalledWith(
          expect.stringContaining("oma update --allow-downgrade"),
        );
        expect(process.exitCode).toBe(1);
        expect(writeCallCounts()).toEqual(NOTHING_WRITTEN);
      } finally {
        clackConfirm.mockReset();
        process.exitCode = exitCode;
      }
    });

    it("applies to a newer install-record schema at the same version", async () => {
      manifestState.getLocalVersion.mockResolvedValue("8.1.0");
      fs.writeFileSync(
        path.join(tmpDir, ".agents", "skills", "_version.json"),
        `${JSON.stringify({ version: "8.1.0", mode: "global", schemaVersion: 3 })}\n`,
      );
      selfUpdateState.maybeSelfUpdate.mockResolvedValue({
        triggered: false,
        reason: "up-to-date",
        latest: "8.1.0",
      });
      vi.spyOn(console, "error").mockImplementation(() => {});

      await expect(update({ global: true, ci: true })).rejects.toThrow(
        /schemaVersion 3.*--allow-downgrade/,
      );

      expect(writeCallCounts()).toEqual(NOTHING_WRITTEN);
    });
  });

  it.each([
    ["equal", "8.1.0"],
    ["older than the CLI", "8.0.0"],
  ])(
    "behaves as before when the installed assets are %s",
    async (_label, installed) => {
      manifestState.getLocalVersion.mockResolvedValue(installed);
      const output = vi.spyOn(console, "log").mockImplementation(() => {});

      await update({ global: true, ci: true, force: true });

      // Only the existing post-update self-update runs, after reconciliation.
      expect(selfUpdateState.maybeSelfUpdate).toHaveBeenCalledTimes(1);
      expect(linkState.link.mock.invocationCallOrder[0]).toBeLessThan(
        selfUpdateState.maybeSelfUpdate.mock.invocationCallOrder[0] ?? Infinity,
      );
      expect(output.mock.calls.flat().join("\n")).not.toContain(
        "newer than this CLI",
      );
    },
  );

  it("prints no older-CLI notice on an upgrade", async () => {
    const output = vi.spyOn(console, "log").mockImplementation(() => {});

    await update({ global: true, ci: true });

    expect(output.mock.calls.flat().join("\n")).not.toContain(
      "newer than this CLI",
    );
  });

  it("asks for a second run after the CLI upgraded itself", async () => {
    selfUpdateState.maybeSelfUpdate.mockResolvedValue({
      triggered: true,
      latest: "8.2.0",
    });
    const output = vi.spyOn(console, "log").mockImplementation(() => {});

    await update({ global: true, force: true, ci: true });

    expect(output.mock.calls.flat().join("\n")).toContain(
      "Run `oma update --global` again to install the 8.2.0 assets.",
    );
  });

  it("starts CLI self-update only after project reconciliation completes", async () => {
    await update({ global: true, force: true, ci: true });

    expect(linkState.link).toHaveBeenCalled();
    expect(selfUpdateState.maybeSelfUpdate).toHaveBeenCalled();
    expect(linkState.link.mock.invocationCallOrder[0]).toBeLessThan(
      selfUpdateState.maybeSelfUpdate.mock.invocationCallOrder[0] ?? Infinity,
    );
  });

  it.each([false, true])(
    "reports a CLI conflict after reconciling assets (already-current=%s)",
    async (alreadyCurrent) => {
      if (alreadyCurrent) {
        manifestState.getLocalVersion.mockResolvedValue("8.1.0");
      }
      selfUpdateState.maybeSelfUpdate.mockResolvedValueOnce({
        triggered: false,
        reason: "path-conflict",
        latest: "8.1.0",
      });
      const output = vi.spyOn(console, "log").mockImplementation(() => {});

      await update({ global: true, ci: true });

      const summary = output.mock.calls.findIndex(([message]) =>
        String(message).includes("CLI update needs attention."),
      );
      expect(summary).toBeGreaterThanOrEqual(0);
      expect(output.mock.calls[summary]?.[0]).toContain("OMA assets");
      expect(output.mock.invocationCallOrder[summary]).toBeGreaterThan(
        selfUpdateState.maybeSelfUpdate.mock.invocationCallOrder[0] ?? Infinity,
      );
    },
  );

  it("installs missing skills at the current version when explicitly requested", async () => {
    manifestState.getLocalVersion.mockResolvedValue("8.1.0");
    const { dir: repoDir } = await tarballState.downloadAndExtract();
    tarballState.downloadAndExtract.mockClear();
    const skillPath = path.join(
      ".agents",
      "skills",
      "oma-explanation",
      "SKILL.md",
    );
    fs.mkdirSync(path.dirname(path.join(repoDir, skillPath)), {
      recursive: true,
    });
    fs.writeFileSync(path.join(repoDir, skillPath), "# Explanation\n");

    await update({ global: true, ci: true, withNewSkills: true });

    expect(tarballState.downloadAndExtract).toHaveBeenCalledOnce();
    expect(fs.readFileSync(path.join(tmpDir, skillPath), "utf8")).toBe(
      "# Explanation\n",
    );
    expect(linkState.link).toHaveBeenCalled();
  });

  it("keeps the user's own .agents/eval/ files", async () => {
    const fixture = path.join(tmpDir, ".agents/eval/my-skill/task.yaml");
    fs.mkdirSync(path.dirname(fixture), { recursive: true });
    fs.writeFileSync(fixture, "id: task\n");

    await update({ global: true, ci: true });

    expect(tarballState.downloadAndExtract).toHaveBeenCalledOnce();
    expect(fs.readFileSync(fixture, "utf8")).toBe("id: task\n");
  });

  it("skips the download at the current version without an explicit skill request", async () => {
    manifestState.getLocalVersion.mockResolvedValue("8.1.0");

    await update({ global: true, ci: true });

    expect(tarballState.downloadAndExtract).not.toHaveBeenCalled();
    expect(linkState.link).toHaveBeenCalledWith({
      root: tmpDir,
      quiet: true,
    });
  });

  it("skips the download at the current version when the saved bundle is all", async () => {
    manifestState.getLocalVersion.mockResolvedValue("8.1.0");
    fs.appendFileSync(
      path.join(tmpDir, ".agents", "oma-config.yaml"),
      "preset: all\n",
    );

    await update({ global: true, ci: true });

    expect(tarballState.downloadAndExtract).not.toHaveBeenCalled();
  });

  it.each([{ force: true }, { preset: "all" }])(
    "re-applies the current version for %o",
    async (options) => {
      manifestState.getLocalVersion.mockResolvedValue("8.1.0");

      await update({ global: true, ci: true, ...options });

      expect(tarballState.downloadAndExtract).toHaveBeenCalledOnce();
    },
  );

  // core.hooksPath belongs to the clone, and only a first install may set it.
  it("does not link as a first install", async () => {
    await update({ global: true, ci: true });

    expect(linkState.link).toHaveBeenCalled();
    expect(linkState.link).not.toHaveBeenCalledWith(
      expect.objectContaining({ firstInstall: true }),
    );
  });

  it("does not redownload for a state-only migration warning", async () => {
    manifestState.getLocalVersion.mockResolvedValue("8.1.0");
    migrationsState.runMigrations.mockReturnValue([
      "session migration failed for oma-conflict: destination differs",
    ]);
    migrationsState.runMigrationsWithStatus.mockReturnValue({
      actions: [
        "session migration failed for oma-conflict: destination differs",
      ],
      requiresReconcile: false,
      deferred: [],
    });

    await update({ global: true, ci: true });

    expect(tarballState.downloadAndExtract).not.toHaveBeenCalled();
    expect(linkState.link).toHaveBeenCalledWith({
      root: tmpDir,
      quiet: true,
    });
  });
});
