/**
 * Contract between the two ends of the "Serena is unavailable" marker.
 *
 * The bridge (oma bridge) records the marker when the shared daemon cannot be
 * used; the PreToolUse guard reads it to stop blocking native search. The
 * bridge used to write its own JSON shape, which the guard could not read, so
 * a session without Serena stayed blocked from Grep/Glob/rg. These tests run
 * the real bridge against the real hook reader.
 */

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
import { run as runGuard } from "../../.agents/hooks/core/code-intelligence-guard.ts";
import {
  isCodeIntelligenceUnavailable,
  recordCodeIntelligenceUnavailable,
} from "../../.agents/hooks/core/code-intelligence-primer.ts";
import { resolveHookConfig } from "../commands/hook/hook-config.js";
import { recordDaemonFailure } from "../io/serena-daemon/failure.js";
import {
  _setOmaStateDirForTests,
  daemonLogPath,
} from "../io/serena-daemon/registry.js";

const mocks = vi.hoisted(() => ({
  ensureSerenaDaemon: vi.fn(),
  detachClient: vi.fn(),
  prepareSerenaRuntime: vi.fn(() => ({ runtimeRevision: undefined })),
  runMcpHttpStdioBridge: vi.fn(async (_options: unknown) => {}),
  validateSerenaConfigs: vi.fn(),
  scheduleSerenaDaemonCleanup: vi.fn(),
}));

vi.mock("../io/serena-daemon.js", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../io/serena-daemon.js")>()),
  ensureSerenaDaemon: mocks.ensureSerenaDaemon,
  detachClient: mocks.detachClient,
}));

vi.mock("../io/serena-managed-runtime.js", () => ({
  prepareSerenaRuntime: mocks.prepareSerenaRuntime,
}));

vi.mock("../io/mcp-bridge.js", () => ({
  clearBridgeRuntimeListeners: vi.fn(),
  runMcpHttpStdioBridge: mocks.runMcpHttpStdioBridge,
}));

// Never touch the developer's ~/.serena or the machine's cleanup timer.
vi.mock("../io/serena-config.js", () => ({
  validateSerenaConfigs: mocks.validateSerenaConfigs,
}));

vi.mock("../platform/serena-daemon-gc-service.js", () => ({
  scheduleSerenaDaemonCleanup: mocks.scheduleSerenaDaemonCleanup,
}));

const { bridge } = await import("../commands/bridge/run.js");

const DAEMON = {
  url: "http://127.0.0.1:12341/mcp",
  port: 12341,
  started: false,
};

const SERENA_CONFIG = "providers:\n  code_intelligence: serena\n";

let root: string;
let projectDir: string;
let omaHomeDir: string;

function useOmaProject(): void {
  mkdirSync(join(projectDir, ".agents"), { recursive: true });
  writeFileSync(join(projectDir, ".agents", "oma-config.yaml"), SERENA_CONFIG);
}

function runGrep() {
  return runGuard(
    {
      kind: "pre_tool",
      toolName: "Grep",
      toolInput: { pattern: "foo" },
      cwd: projectDir,
    },
    {
      vendor: "claude",
      cwd: projectDir,
      config: resolveHookConfig(projectDir).config,
    },
  );
}

function markerPath(): string {
  return join(
    projectDir,
    ".agents",
    "state",
    "code-intelligence-unavailable.json",
  );
}

function readProjectMarker(): unknown {
  return JSON.parse(readFileSync(markerPath(), "utf-8"));
}

interface TransportOptions {
  recoverTarget?: (error: Error) => Promise<string | null>;
  onRecoveryFailed?: (error: Error) => void;
  onTargetRecovered?: (url: string) => void;
}

function bridgeOptions(): TransportOptions {
  const call = mocks.runMcpHttpStdioBridge.mock.calls.at(-1);
  if (!call) throw new Error("bridge never started its transport");
  return call[0] as TransportOptions;
}

beforeEach(() => {
  vi.clearAllMocks();
  mocks.prepareSerenaRuntime.mockImplementation(() => ({
    runtimeRevision: undefined,
  }));
  root = mkdtempSync(join(tmpdir(), "oma-bridge-contract-"));
  projectDir = join(root, "project");
  omaHomeDir = join(root, "oma-home");
  mkdirSync(projectDir, { recursive: true });
  mkdirSync(join(projectDir, ".git"), { recursive: true });
  mkdirSync(omaHomeDir, { recursive: true });
  vi.stubEnv("OMA_HOME", omaHomeDir);
});

afterEach(() => {
  vi.unstubAllEnvs();
  _setOmaStateDirForTests(null);
  rmSync(root, { recursive: true, force: true });
});

describe("bridge to hook unavailability marker", () => {
  it("records a marker the guard actually reads when the shared daemon cannot start", async () => {
    useOmaProject();

    // Serena configured and nothing recorded: the guard blocks native search.
    expect((await runGrep())?.type).toBe("block");

    mocks.ensureSerenaDaemon.mockResolvedValue(null);
    await expect(
      bridge(undefined, { cwd: projectDir, context: "oma" }),
    ).rejects.toThrow("Shared Serena is unavailable");

    // Exactly the schema the hook reads: providers.<name>.{at,reason}.
    expect(readProjectMarker()).toEqual({
      providers: {
        serena: { at: expect.any(Number), reason: expect.any(String) },
      },
    });
    expect(isCodeIntelligenceUnavailable(projectDir, "serena")).toBe(true);
    expect(await runGrep()).toBeNull();
  });

  it("records the marker when the Serena runtime cannot be prepared", async () => {
    useOmaProject();
    mocks.prepareSerenaRuntime.mockImplementation(() => {
      throw new Error("Serena older than v2 is not supported");
    });

    await expect(
      bridge(undefined, { cwd: projectDir, context: "oma" }),
    ).rejects.toThrow("Serena older than v2");
    expect(mocks.ensureSerenaDaemon).not.toHaveBeenCalled();
    expect(isCodeIntelligenceUnavailable(projectDir, "serena")).toBe(true);
    expect(await runGrep()).toBeNull();
  });

  it("clears only Serena's entry once the daemon is up", async () => {
    useOmaProject();
    recordCodeIntelligenceUnavailable(projectDir, "gortex", "gortex down");
    recordCodeIntelligenceUnavailable(projectDir, "serena", "daemon down");

    mocks.ensureSerenaDaemon.mockResolvedValue(DAEMON);
    await bridge(undefined, { cwd: projectDir, context: "oma" });

    expect(isCodeIntelligenceUnavailable(projectDir, "serena")).toBe(false);
    expect(isCodeIntelligenceUnavailable(projectDir, "gortex")).toBe(true);
  });

  it("never creates .agents/state inside a repository that is not an OMA project", async () => {
    // No .agents install: a global install driving a repo oma does not own.
    mkdirSync(join(projectDir, ".serena"), { recursive: true });
    writeFileSync(
      join(projectDir, ".serena", "project.yml"),
      "project:\n  name: test\n",
    );
    expect((await runGrep())?.type).toBe("block");

    mocks.ensureSerenaDaemon.mockResolvedValue(null);
    await expect(
      bridge(undefined, { cwd: projectDir, context: "oma" }),
    ).rejects.toThrow("Shared Serena is unavailable");

    expect(existsSync(join(projectDir, ".agents"))).toBe(false);
    expect(isCodeIntelligenceUnavailable(projectDir, "serena")).toBe(true);
    expect(await runGrep()).toBeNull();

    const global = JSON.parse(
      readFileSync(
        join(omaHomeDir, "state", "code-intelligence-unavailable.json"),
        "utf-8",
      ),
    ) as { projects: Record<string, { providers: Record<string, unknown> }> };
    const keys = Object.keys(global.projects);
    expect(keys).toHaveLength(1);
    expect(global.projects[keys[0] as string]?.providers.serena).toEqual({
      at: expect.any(Number),
      reason: expect.any(String),
    });
  });
});

describe("bridge failure diagnostics", () => {
  it("names the daemon log and shows its last lines", async () => {
    useOmaProject();
    const stateDir = join(root, "serena-state");
    mkdirSync(stateDir, { recursive: true });
    _setOmaStateDirForTests(stateDir);
    const logPath = daemonLogPath(12341);
    writeFileSync(
      logPath,
      "Traceback (most recent call last):\nNo module named serena\n",
    );
    recordDaemonFailure({
      root: projectDir,
      reason: "died_during_startup",
      port: 12341,
    });

    mocks.ensureSerenaDaemon.mockResolvedValue(null);
    const failure = await bridge(undefined, {
      cwd: projectDir,
      context: "oma",
    }).then(
      () => {
        throw new Error("the bridge unexpectedly started");
      },
      (error: unknown) => error as Error,
    );

    expect(failure.message).toContain("died_during_startup");
    expect(failure.message).toContain(`Daemon log: ${logPath}`);
    expect(failure.message).toContain("No module named serena");
  });

  it("stays quiet about another project's failure", async () => {
    useOmaProject();
    const stateDir = join(root, "serena-state");
    mkdirSync(stateDir, { recursive: true });
    _setOmaStateDirForTests(stateDir);
    recordDaemonFailure({
      root: join(root, "elsewhere"),
      reason: "spawn_failed",
      port: 12342,
    });

    mocks.ensureSerenaDaemon.mockResolvedValue(null);
    const failure = await bridge(undefined, {
      cwd: projectDir,
      context: "oma",
    }).then(
      () => {
        throw new Error("the bridge unexpectedly started");
      },
      (error: unknown) => error as Error,
    );

    expect(failure.message).toContain("Shared Serena is unavailable");
    expect(failure.message).not.toContain("Daemon log:");
  });
});

describe("bridge recovery wiring", () => {
  it("re-runs the ensure step for the same key and clears the marker", async () => {
    useOmaProject();
    mocks.ensureSerenaDaemon
      .mockResolvedValueOnce(DAEMON)
      .mockResolvedValueOnce({
        url: "http://127.0.0.1:12342/mcp",
        port: 12342,
        started: true,
      });
    recordCodeIntelligenceUnavailable(projectDir, "serena", "daemon down");

    await bridge(undefined, { cwd: projectDir, context: "oma" });

    const options = bridgeOptions();
    expect(typeof options.recoverTarget).toBe("function");

    const recovered = await options.recoverTarget?.(new Error("ECONNREFUSED"));
    expect(recovered).toBe("http://127.0.0.1:12342/mcp");
    expect(mocks.ensureSerenaDaemon).toHaveBeenCalledTimes(2);
    expect(mocks.ensureSerenaDaemon.mock.calls[1]?.[0]).toEqual(
      mocks.ensureSerenaDaemon.mock.calls[0]?.[0],
    );

    options.onTargetRecovered?.("http://127.0.0.1:12342/mcp");
    expect(isCodeIntelligenceUnavailable(projectDir, "serena")).toBe(false);
  });

  it("records the marker only when the daemon cannot be brought back", async () => {
    useOmaProject();
    mocks.ensureSerenaDaemon
      .mockResolvedValueOnce(DAEMON)
      .mockResolvedValueOnce(null);

    await bridge(undefined, { cwd: projectDir, context: "oma" });

    const options = bridgeOptions();
    expect(await options.recoverTarget?.(new Error("ECONNREFUSED"))).toBeNull();
    expect(mocks.detachClient).toHaveBeenCalled();

    options.onRecoveryFailed?.(new Error("ECONNREFUSED"));
    expect(isCodeIntelligenceUnavailable(projectDir, "serena")).toBe(true);
    expect(await runGrep()).toBeNull();
  });
});
