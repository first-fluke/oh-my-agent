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
import { isOutdated } from "../../io/self-update.js";
import { VERSION_FILE_SCHEMA_VERSION } from "../../platform/manifest.js";
import { acquireLock } from "../../utils/install-lock.js";
import {
  backgroundUpdateArgv,
  CLI_SUPPORTED_SCHEMA_VERSION,
  type CliVersionGap,
  deliversPromptContext,
  detectCliVersionGap,
  isVersionOlder,
  maybeStartBackgroundCliUpdate,
  NOTICE_INTERVAL_MS,
  readUpdateOutcome,
  runBackgroundCliUpdate,
  STALE_ATTEMPT_MS,
  takeCliVersionNotice,
  UPDATE_ATTEMPT_INTERVAL_MS,
} from "./cli-version.js";

const mocks = vi.hoisted(() => ({
  maybeSelfUpdate: vi.fn(),
  getInstallationInfo: vi.fn(),
  resolveAutoUpdateCli: vi.fn((_root: string) => true),
  storeSerenaHandshakeDetached: vi.fn(async () => {}),
  installOmaCodeDetached: vi.fn(),
}));

vi.mock("../../platform/install-lifecycle.js", () => ({
  installOmaCodeDetached: mocks.installOmaCodeDetached,
}));

vi.mock("../../platform/serena-handshake.js", () => ({
  storeSerenaHandshakeDetached: mocks.storeSerenaHandshakeDetached,
}));

vi.mock("../../io/self-update.js", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../../io/self-update.js")>()),
  maybeSelfUpdate: mocks.maybeSelfUpdate,
  getInstallationInfo: mocks.getInstallationInfo,
}));

vi.mock("../../utils/config.js", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../../utils/config.js")>()),
  isAutoUpdateCliEnabled: mocks.resolveAutoUpdateCli,
}));

let root: string;

function writeVersionFile(content: Record<string, unknown> | null): void {
  mkdirSync(join(root, ".agents", "skills"), { recursive: true });
  if (content) {
    writeFileSync(
      join(root, ".agents", "skills", "_version.json"),
      JSON.stringify(content),
    );
  }
}

function gap(overrides: Partial<CliVersionGap> = {}): CliVersionGap {
  return {
    projectRoot: root,
    cliVersion: "1.0.0",
    projectVersion: "2.0.0",
    projectSchemaVersion: 2,
    reason: "version",
    ...overrides,
  };
}

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-cli-version-"));
  // A git root stops resolveProjectRoot from walking past the fixture.
  mkdirSync(join(root, ".git"));
  mocks.maybeSelfUpdate.mockReset();
  mocks.storeSerenaHandshakeDetached.mockClear();
  mocks.getInstallationInfo.mockReset();
  mocks.resolveAutoUpdateCli.mockReset();
  mocks.resolveAutoUpdateCli.mockReturnValue(true);
});

afterEach(() => {
  rmSync(root, { recursive: true, force: true });
});

describe("isVersionOlder", () => {
  it.each([
    ["1.0.0", "1.0.0"],
    ["1.0.0", "1.0.1"],
    ["1.2.0", "1.1.9"],
    ["2.0.0", "10.0.0"],
    ["1.0.0-beta.1", "1.0.0"],
    ["1.0.0", "not-a-version"],
    ["27.6.3", "27.10.0"],
  ])("matches isOutdated from the self-update module for %s vs %s", (a, b) => {
    expect(isVersionOlder(a, b)).toBe(isOutdated(a, b));
  });

  it("mirrors the schemaVersion the manifest writer uses", () => {
    expect(CLI_SUPPORTED_SCHEMA_VERSION).toBe(VERSION_FILE_SCHEMA_VERSION);
  });
});

describe("detectCliVersionGap", () => {
  const env = {} as NodeJS.ProcessEnv;

  it("does nothing without an install marker", () => {
    writeVersionFile(null);
    expect(
      detectCliVersionGap({ cwd: root, cliVersion: "1.0.0", env }),
    ).toBeNull();
  });

  it("does nothing when the CLI equals the project", () => {
    writeVersionFile({ version: "1.0.0", schemaVersion: 2 });
    expect(
      detectCliVersionGap({ cwd: root, cliVersion: "1.0.0", env }),
    ).toBeNull();
  });

  it("does nothing when the CLI is newer than the project", () => {
    writeVersionFile({ version: "1.0.0", schemaVersion: 2 });
    expect(
      detectCliVersionGap({ cwd: root, cliVersion: "1.4.0", env }),
    ).toBeNull();
  });

  it("reports a CLI older than the project", () => {
    writeVersionFile({ version: "2.1.0", schemaVersion: 2 });
    expect(
      detectCliVersionGap({ cwd: join(root), cliVersion: "2.0.9", env }),
    ).toEqual({
      projectRoot: root,
      cliVersion: "2.0.9",
      projectVersion: "2.1.0",
      projectSchemaVersion: 2,
      reason: "version",
    });
  });

  it("resolves the project root from a subdirectory", () => {
    writeVersionFile({ version: "2.1.0", schemaVersion: 2 });
    const sub = join(root, "packages", "app");
    mkdirSync(sub, { recursive: true });
    expect(
      detectCliVersionGap({ cwd: sub, cliVersion: "2.0.0", env })?.projectRoot,
    ).toBe(root);
  });

  it("reports a project schemaVersion the CLI does not know", () => {
    writeVersionFile({
      version: "1.0.0",
      schemaVersion: CLI_SUPPORTED_SCHEMA_VERSION + 1,
    });
    expect(
      detectCliVersionGap({ cwd: root, cliVersion: "1.0.0", env })?.reason,
    ).toBe("schema");
  });

  it("treats a legacy file without schemaVersion as schema 1", () => {
    writeVersionFile({ version: "3.0.0" });
    expect(
      detectCliVersionGap({ cwd: root, cliVersion: "2.0.0", env }),
    ).toMatchObject({ projectSchemaVersion: 1, reason: "version" });
  });

  it("honours OMA_SKIP_VERSION_CHECK=1", () => {
    writeVersionFile({ version: "9.0.0", schemaVersion: 9 });
    expect(
      detectCliVersionGap({
        cwd: root,
        cliVersion: "1.0.0",
        env: { OMA_SKIP_VERSION_CHECK: "1" } as NodeJS.ProcessEnv,
      }),
    ).toBeNull();
  });

  it("fails open on a damaged _version.json", () => {
    mkdirSync(join(root, ".agents", "skills"), { recursive: true });
    writeFileSync(join(root, ".agents", "skills", "_version.json"), "{oops");
    expect(
      detectCliVersionGap({ cwd: root, cliVersion: "1.0.0", env }),
    ).toBeNull();
  });
});

describe("deliversPromptContext", () => {
  it("delivers on prompt-kind events only", () => {
    expect(deliversPromptContext("claude", "prompt", "SessionStart")).toBe(
      true,
    );
    expect(deliversPromptContext("codex", "prompt", "UserPromptSubmit")).toBe(
      true,
    );
    expect(deliversPromptContext("claude", "pre_tool", "PreToolUse")).toBe(
      false,
    );
    expect(deliversPromptContext("claude", null, "Notification")).toBe(false);
  });

  it("skips Copilot prompt events that render no context", () => {
    expect(deliversPromptContext("copilot", "prompt", "UserPromptSubmit")).toBe(
      false,
    );
    expect(deliversPromptContext("copilot", "prompt", "SessionStart")).toBe(
      true,
    );
  });
});

describe("takeCliVersionNotice", () => {
  const now = Date.parse("2026-12-19T00:00:00Z");

  it("names both versions, the skipped hooks, and the command", () => {
    const notice = takeCliVersionNotice(gap(), { sid: "s1", now });
    expect(notice).toContain("1.0.0");
    expect(notice).toContain("2.0.0");
    expect(notice).toContain("hooks may be skipped");
    expect(notice).toContain("npm install -g oh-my-agent@latest");
    expect(
      existsSync(join(root, ".agents", "state", "cli-version-notice.json")),
    ).toBe(true);
  });

  it("shows once per session", () => {
    expect(takeCliVersionNotice(gap(), { sid: "s1", now })).not.toBeNull();
    expect(takeCliVersionNotice(gap(), { sid: "s1", now: now + 1 })).toBeNull();
    expect(
      takeCliVersionNotice(gap(), { sid: "s2", now: now + 2 }),
    ).not.toBeNull();
  });

  it("shows once per day without a session id", () => {
    expect(takeCliVersionNotice(gap(), { now })).not.toBeNull();
    expect(takeCliVersionNotice(gap(), { now: now + 60_000 })).toBeNull();
    expect(
      takeCliVersionNotice(gap(), { now: now + NOTICE_INTERVAL_MS }),
    ).not.toBeNull();
  });

  it("shows again when the version gap changes", () => {
    expect(takeCliVersionNotice(gap(), { sid: "s1", now })).not.toBeNull();
    expect(
      takeCliVersionNotice(gap({ projectVersion: "2.1.0" }), {
        sid: "s1",
        now,
      }),
    ).not.toBeNull();
  });

  it("says why the last background update failed and what to run", () => {
    mkdirSync(join(root, ".agents", "state"), { recursive: true });
    writeFileSync(
      join(root, ".agents", "state", "cli-self-update.json"),
      JSON.stringify({
        attemptedAt: new Date(now).toISOString(),
        outcome: {
          at: new Date(now).toISOString(),
          cliVersion: "1.0.0",
          reason: "fetch-failed",
          manualCommand: "bun add -g oh-my-agent@2.0.0",
        },
      }),
    );
    const notice = takeCliVersionNotice(gap(), { sid: "s1", now });
    expect(notice).toContain("npm registry could not be reached");
    expect(notice).toContain("bun add -g oh-my-agent@2.0.0");
  });

  function writeUpdateStamp(stamp: Record<string, unknown>): void {
    mkdirSync(join(root, ".agents", "state"), { recursive: true });
    writeFileSync(
      join(root, ".agents", "state", "cli-self-update.json"),
      JSON.stringify(stamp),
    );
  }

  it("says when the last background update left no result", () => {
    writeUpdateStamp({
      attemptedAt: new Date(now - STALE_ATTEMPT_MS - 1).toISOString(),
    });
    expect(takeCliVersionNotice(gap(), { sid: "s1", now })).toContain(
      "The last background update left no result.",
    );
  });

  it("stays quiet while a recent attempt may still run", () => {
    writeUpdateStamp({ attemptedAt: new Date(now - 60_000).toISOString() });
    expect(takeCliVersionNotice(gap(), { sid: "s1", now })).not.toContain(
      "left no result",
    );
  });

  it("keeps the reason of an attempt that wrote its outcome", () => {
    writeUpdateStamp({
      attemptedAt: new Date(now - STALE_ATTEMPT_MS - 1).toISOString(),
      outcome: {
        at: new Date(now).toISOString(),
        cliVersion: "1.0.0",
        reason: "fetch-failed",
      },
    });
    const notice = takeCliVersionNotice(gap(), { sid: "s1", now });
    expect(notice).toContain("npm registry could not be reached");
    expect(notice).not.toContain("left no result");
  });

  it("describes a schema gap", () => {
    expect(
      takeCliVersionNotice(
        gap({
          reason: "schema",
          projectVersion: "1.0.0",
          projectSchemaVersion: 3,
        }),
        { sid: "s1", now },
      ),
    ).toContain("schema 3");
  });
});

describe("backgroundUpdateArgv", () => {
  it("runs the child as `hook cli-update`", () => {
    expect(backgroundUpdateArgv("/opt/oma/bin/cli.js", "/repo")).toEqual([
      "/opt/oma/bin/cli.js",
      "hook",
      "cli-update",
      "--project",
      "/repo",
    ]);
  });
});

describe("maybeStartBackgroundCliUpdate", () => {
  const now = Date.parse("2026-12-19T00:00:00Z");
  const env = {} as NodeJS.ProcessEnv;

  it("does not start when auto_update_cli is false", async () => {
    const spawnChild = vi.fn(() => true);
    await expect(
      maybeStartBackgroundCliUpdate(gap(), {
        now,
        env,
        platform: "darwin",
        resolveAutoUpdate: () => false,
        spawnChild,
      }),
    ).resolves.toBe("disabled");
    expect(spawnChild).not.toHaveBeenCalled();
    expect(readUpdateOutcome(root)).toBeNull();
  });

  it("starts once, then waits six hours before the next attempt", async () => {
    const spawnChild = vi.fn(() => true);
    const deps = {
      env,
      platform: "darwin" as const,
      resolveAutoUpdate: () => true,
      spawnChild,
    };
    await expect(
      maybeStartBackgroundCliUpdate(gap(), { ...deps, now }),
    ).resolves.toBe("started");
    await expect(
      maybeStartBackgroundCliUpdate(gap(), { ...deps, now: now + 60_000 }),
    ).resolves.toBe("throttled");
    expect(spawnChild).toHaveBeenCalledTimes(1);
    expect(spawnChild).toHaveBeenCalledWith(root);
    await expect(
      maybeStartBackgroundCliUpdate(gap(), {
        ...deps,
        now: now + UPDATE_ATTEMPT_INTERVAL_MS,
      }),
    ).resolves.toBe("started");
    expect(spawnChild).toHaveBeenCalledTimes(2);
  });

  it("reads auto_update_cli for the project by default", async () => {
    mocks.resolveAutoUpdateCli.mockReturnValue(false);
    const spawnChild = vi.fn(() => true);
    await expect(
      maybeStartBackgroundCliUpdate(gap(), {
        now,
        env,
        platform: "darwin",
        spawnChild,
      }),
    ).resolves.toBe("disabled");
    expect(mocks.resolveAutoUpdateCli).toHaveBeenCalledWith(root);
    expect(spawnChild).not.toHaveBeenCalled();
  });

  it("records why on Windows instead of replacing a running oma.exe", async () => {
    const spawnChild = vi.fn(() => true);
    await expect(
      maybeStartBackgroundCliUpdate(gap(), {
        now,
        env,
        platform: "win32",
        resolveAutoUpdate: () => true,
        spawnChild,
      }),
    ).resolves.toBe("unsupported");
    expect(spawnChild).not.toHaveBeenCalled();
    expect(readUpdateOutcome(root)?.reason).toBe("unsupported-platform");
  });

  it("starts a new attempt without the outcome of the one before", async () => {
    mkdirSync(join(root, ".agents", "state"), { recursive: true });
    writeFileSync(
      join(root, ".agents", "state", "cli-self-update.json"),
      JSON.stringify({
        attemptedAt: new Date(
          now - UPDATE_ATTEMPT_INTERVAL_MS - 1,
        ).toISOString(),
        outcome: {
          at: new Date(now).toISOString(),
          cliVersion: "1.0.0",
          reason: "fetch-failed",
        },
      }),
    );
    await expect(
      maybeStartBackgroundCliUpdate(gap(), {
        now,
        env,
        platform: "darwin",
        resolveAutoUpdate: () => true,
        spawnChild: () => true,
      }),
    ).resolves.toBe("started");
    expect(readUpdateOutcome(root)).toBeNull();
    const notice = takeCliVersionNotice(gap(), {
      sid: "s1",
      now: now + 11 * 60_000,
    });
    expect(notice).toContain("The last background update left no result.");
    expect(notice).not.toContain("npm registry could not be reached");
  });

  it("records a child that could not be started", async () => {
    await expect(
      maybeStartBackgroundCliUpdate(gap(), {
        now,
        env,
        platform: "linux",
        resolveAutoUpdate: () => true,
        spawnChild: () => false,
      }),
    ).resolves.toBe("failed");
    expect(readUpdateOutcome(root)?.reason).toBe("spawn-failed");
  });
});

describe("runBackgroundCliUpdate", () => {
  it("runs only the CLI self-update and records an offline failure", async () => {
    mocks.maybeSelfUpdate.mockResolvedValue({
      triggered: false,
      reason: "fetch-failed",
    });
    mocks.getInstallationInfo.mockReturnValue({
      packageManager: "npm",
      updateCommand: "npm install -g oh-my-agent@latest",
    });
    const outcome = await runBackgroundCliUpdate(root, "1.0.0");
    expect(mocks.maybeSelfUpdate).toHaveBeenCalledWith(
      expect.objectContaining({ currentVersion: "1.0.0", enabled: true }),
    );
    expect(outcome).toMatchObject({
      reason: "fetch-failed",
      manualCommand: "npm install -g oh-my-agent@latest",
    });
    expect(readUpdateOutcome(root)?.reason).toBe("fetch-failed");
    expect(mocks.storeSerenaHandshakeDetached).not.toHaveBeenCalled();
    // The install lock is released afterwards.
    expect(existsSync(join(root, ".agents", "_install.lock"))).toBe(false);
  });

  it("does not run while another install or update holds the lock", async () => {
    const lock = acquireLock(root);
    expect(lock.ok).toBe(true);
    try {
      const outcome = await runBackgroundCliUpdate(root, "1.0.0");
      expect(outcome.reason).toBe("locked");
      expect(mocks.maybeSelfUpdate).not.toHaveBeenCalled();
    } finally {
      if (lock.ok) lock.release();
    }
  });

  it("keeps the attempt stamp when it records the outcome", async () => {
    mkdirSync(join(root, ".agents", "state"), { recursive: true });
    const stampPath = join(root, ".agents", "state", "cli-self-update.json");
    writeFileSync(
      stampPath,
      JSON.stringify({ attemptedAt: "2026-12-19T00:00:00.000Z" }),
    );
    mocks.maybeSelfUpdate.mockResolvedValue({
      triggered: true,
      latest: "2.0.0",
    });
    const outcome = await runBackgroundCliUpdate(root, "1.0.0");
    expect(outcome.reason).toBeUndefined();
    expect(mocks.storeSerenaHandshakeDetached).toHaveBeenCalledWith(root, {
      wait: false,
    });
    const stamp = JSON.parse(readFileSync(stampPath, "utf-8"));
    expect(stamp.attemptedAt).toBe("2026-12-19T00:00:00.000Z");
    expect(stamp.outcome.latest).toBe("2.0.0");
  });

  it("lets a new CLI get its oma-code when that is the provider", async () => {
    mkdirSync(join(root, ".agents"), { recursive: true });
    writeFileSync(
      join(root, ".agents", "oma-config.yaml"),
      "providers:\n  code_intelligence: oma-code\n",
    );
    mocks.maybeSelfUpdate.mockResolvedValue({
      triggered: true,
      latest: "2.0.0",
    });
    await runBackgroundCliUpdate(root, "1.0.0");
    expect(mocks.installOmaCodeDetached).toHaveBeenCalledWith(root);
    expect(mocks.storeSerenaHandshakeDetached).not.toHaveBeenCalled();
  });
});
