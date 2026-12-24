import { type ChildProcess, spawn } from "node:child_process";
import { EventEmitter } from "node:events";
import {
  existsSync,
  mkdtempSync,
  readFileSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { projectDart } from "../../io/dart-sdk.js";
import {
  _setOmaStateDirForTests,
  attachClient,
  daemonKey,
  detachClient,
  ensureSerenaDaemon,
  readRegistry,
  resolveProjectRoot,
} from "../../io/serena-daemon.js";
import { prepareSerenaRuntime } from "../../io/serena-managed-runtime.js";
import { scheduleSerenaDaemonCleanup } from "../../platform/serena-daemon-gc-service.js";
import { checkDart, installDartCheckLauncher } from "./check.js";
import { checkDartPackage } from "./dart-package.js";

const { config } = vi.hoisted(() => ({
  config: { providers: {} as { code_intelligence?: string } },
}));
vi.mock("node:child_process", async (importOriginal) => ({
  ...(await importOriginal<typeof import("node:child_process")>()),
  spawn: vi.fn(),
}));
vi.mock("../../io/serena-config.js", () => ({
  validateSerenaConfigs: vi.fn(),
}));
vi.mock("../../utils/config.js", () => ({
  loadOmaConfig: () => config,
  serenaTransportMode: () => "bridge",
}));
vi.mock("../../io/dart-sdk.js", () => ({ projectDart: vi.fn() }));
vi.mock("./dart-package.js", () => ({ checkDartPackage: vi.fn() }));
vi.mock("../../io/serena-managed-runtime.js", () => ({
  prepareSerenaRuntime: vi.fn(),
}));
vi.mock("../../platform/serena-daemon-gc-service.js", () => ({
  scheduleSerenaDaemonCleanup: vi.fn(),
}));
vi.mock("../../io/serena-daemon.js", async (importOriginal) => {
  const actual =
    await importOriginal<typeof import("../../io/serena-daemon.js")>();
  return {
    ...actual,
    resolveProjectRoot: vi.fn(),
    ensureSerenaDaemon: vi.fn(actual.ensureSerenaDaemon),
  };
});

let root: string;
let sdk: string;
let child: ChildProcess;
const spawnDaemon = vi.fn();
const stopDaemon = vi.fn();

beforeEach(async () => {
  config.providers = {};
  root = realpathSync(mkdtempSync(join(tmpdir(), "oma-dart-check-")));
  sdk = join(root, "dart");
  writeFileSync(sdk, "SDK fixture");
  _setOmaStateDirForTests(join(root, "state"));
  vi.mocked(resolveProjectRoot).mockReturnValue(root);
  vi.mocked(prepareSerenaRuntime).mockReturnValue({
    sdk,
    runtimeRevision: "v2",
    adapter: { status: "ready", python: "/python" },
  });
  const actual = await vi.importActual<
    typeof import("../../io/serena-daemon.js")
  >("../../io/serena-daemon.js");
  const listening = new Set<number>();
  spawnDaemon.mockImplementation((port: number) => {
    listening.add(port);
    return process.pid;
  });
  vi.mocked(ensureSerenaDaemon).mockImplementation((opts) =>
    actual.ensureSerenaDaemon({
      ...opts,
      spawnDaemon,
      stopDaemon,
      probe: async (port) => listening.has(port),
      listDaemons: () => [],
    }),
  );
  await ensureSerenaDaemon({
    root,
    context: "oma",
    agentInterface: "repl",
    runtimeRevision: "v1",
  });
  const key = daemonKey(root, "oma", "repl");
  attachClient(key, process.ppid);
  detachClient(key);

  child = Object.assign(new EventEmitter(), {
    kill: vi.fn(),
  }) as unknown as ChildProcess;
  vi.mocked(spawn).mockReturnValue(child);
  vi.spyOn(console, "error").mockImplementation(() => {});
});

afterEach(() => {
  _setOmaStateDirForTests(null);
  rmSync(root, { recursive: true, force: true });
  vi.restoreAllMocks();
  vi.clearAllMocks();
});

it.each([
  [0, 0],
  [1, 1],
  [2, 2],
  [null, 2],
])(
  "runs diagnostics through an active stale daemon and preserves exit %s as %s",
  async (code, expected) => {
    const result = checkDart({ project: ".", timeout: "1", staged: true });
    await vi.waitFor(() => expect(spawn).toHaveBeenCalledTimes(1));
    expect(spawn).toHaveBeenCalledWith(
      "/python",
      expect.arrayContaining([
        "--root",
        root,
        "--project",
        ".",
        "--dart-sdk",
        sdk,
        "--staged",
      ]),
      { cwd: root, stdio: "inherit" },
    );
    expect(readRegistry()[daemonKey(root, "oma", "repl")]?.clients).toEqual([
      process.ppid,
      process.pid,
    ]);
    child.emit("exit", code);
    expect(await result).toBe(expected);
    const record = readRegistry()[daemonKey(root, "oma", "repl")];
    expect(record?.clients).toEqual([process.ppid]);
    expect(record?.runtimeRevision).toBe("v1");
    expect(spawnDaemon).toHaveBeenCalledTimes(1);
    expect(stopDaemon).not.toHaveBeenCalled();
  },
);

it("returns incomplete and detaches only the check client if diagnostics cannot launch", async () => {
  const result = checkDart({ project: ".", timeout: "1" });
  await vi.waitFor(() => expect(spawn).toHaveBeenCalledTimes(1));
  child.emit("error", new Error("Python unavailable"));
  expect(await result).toBe(2);
  expect(readRegistry()[daemonKey(root, "oma", "repl")]?.clients).toEqual([
    process.ppid,
  ]);
  expect(stopDaemon).not.toHaveBeenCalled();
});

it("fails closed with the recorded reason when upstream disabled the Dart adapter", async () => {
  vi.mocked(prepareSerenaRuntime).mockReturnValue({
    sdk,
    runtimeRevision: "v2",
    adapter: {
      status: "ready",
      python: "/python",
      degraded:
        "OMA dart adapter disabled: ImportError: cannot import name 'Tool'",
      disabled: [
        {
          part: "dart",
          reason: "ImportError: cannot import name 'Tool'",
        },
      ],
    },
  });

  expect(await checkDart({ project: ".", timeout: "1" })).toBe(2);
  expect(spawn).not.toHaveBeenCalled();
  expect(console.error).toHaveBeenCalledWith(
    expect.stringContaining(
      "OMA Dart adapter disabled: ImportError: cannot import name 'Tool'",
    ),
  );
});

it("schedules idle cleanup when a standalone Dart check starts the daemon", async () => {
  _setOmaStateDirForTests(join(root, "standalone-state"));
  spawnDaemon.mockClear();
  const result = checkDart({ project: ".", timeout: "1" });
  await vi.waitFor(() => expect(spawn).toHaveBeenCalledTimes(1));

  expect(spawnDaemon).toHaveBeenCalledOnce();
  expect(scheduleSerenaDaemonCleanup).toHaveBeenCalledOnce();
  child.emit("exit", 0);
  expect(await result).toBe(0);
  const record = readRegistry()[daemonKey(root, "oma", "repl")];
  expect(record?.clients).toEqual([]);
  expect(record?.idleSince).toBeDefined();
});

it("leaves the check to oma-code when that is chosen", async () => {
  config.providers = { code_intelligence: "oma-code" };
  vi.mocked(checkDartPackage).mockResolvedValue(1);
  vi.mocked(projectDart).mockReturnValue("/sdk/dart");
  const asked = { root, folder: ".", seconds: 5, staged: true };

  expect(await checkDart({ project: ".", timeout: "5", staged: true })).toBe(1);
  expect(checkDartPackage).toHaveBeenLastCalledWith({
    ...asked,
    dart: "/sdk/dart",
  });
  await checkDart({ project: ".", dartSdk: sdk, timeout: "5", staged: true });
  expect(checkDartPackage).toHaveBeenLastCalledWith({ ...asked, dart: sdk });

  expect(prepareSerenaRuntime).not.toHaveBeenCalled();
  expect(spawn).not.toHaveBeenCalled();
});

it("says why a check with oma-code is incomplete", async () => {
  config.providers = { code_intelligence: "oma-code" };
  vi.mocked(projectDart).mockReturnValue(undefined);
  expect(await checkDart({ project: ".", timeout: "5" })).toBe(2);
  expect(console.error).toHaveBeenLastCalledWith(
    expect.stringContaining("A project Dart SDK is required"),
  );

  vi.mocked(projectDart).mockReturnValue(sdk);
  vi.mocked(checkDartPackage).mockRejectedValue(new Error("run pub get"));
  expect(await checkDart({ project: ".", timeout: "5" })).toBe(2);
  expect(console.error).toHaveBeenLastCalledWith(
    "Serena Dart check incomplete: run pub get",
  );
});

it("installs a launcher for the shell, and on Windows also for cmd.exe", () => {
  const entry = join(root, "100% cli.js");
  writeFileSync(entry, "");
  const path = join(root, "bin/oma-dart-check");
  const node = `${homedir()}\\tools\\node.exe`;

  expect(installDartCheckLauncher(path, node, entry, "linux")).toBe(path);
  const script = `#!/bin/sh\nexec '${node}' '${entry}' serena check "$@"\n`;
  expect(readFileSync(path, "utf8")).toBe(script);
  expect(existsSync(`${path}.cmd`)).toBe(false);

  installDartCheckLauncher(path, node, entry, "win32");
  expect(readFileSync(path, "utf8")).toBe(script);
  const command = readFileSync(`${path}.cmd`, "utf8");
  expect(command).toMatch(/^@"%USERPROFILE%\\tools\\node\.exe" "/);
  expect(command).toContain('100%% cli.js" serena check %*\r\n');
});
