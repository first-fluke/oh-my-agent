import {
  closeSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  openSync,
  readFileSync,
  rmSync,
  statSync,
  utimesSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { readLastDaemonFailure } from "./serena-daemon/failure.js";
import {
  daemonLogPath,
  SerenaRegistryReadError,
  writeRegistry,
} from "./serena-daemon/registry.js";
// No module mocks here on purpose: the state dir has a direct test seam, and
// mocking node:os routed this file's whole import graph through the mock
// pipeline — its forks worker intermittently wedged during collection.
import {
  _setOmaStateDirForTests,
  attachClient,
  DAEMON_IDLE_GRACE_MS,
  DAEMON_LOG_MAX_BYTES,
  daemonGcWatcherPidPath,
  daemonKey,
  daemonRegistryPath,
  detachClient,
  ensureSerenaDaemon,
  isDaemonGcWatcherRunning,
  isUnservableProjectRoot,
  listRunningDaemons,
  omaStateDir,
  parseRunningDaemons,
  parseWindowsDaemons,
  preferredPort,
  pruneRegistry,
  readRegistry,
  reclaimIdleDaemons,
  resolveProjectRoot,
  runSerenaDaemonGcWatch,
  UNRESPONSIVE_DAEMON_MIN_AGE_MS,
} from "./serena-daemon.js";

let home: string;
let work: string;

beforeEach(() => {
  home = mkdtempSync(join(tmpdir(), "oma-daemon-home-"));
  work = mkdtempSync(join(tmpdir(), "oma-daemon-work-"));
  _setOmaStateDirForTests(join(home, ".config", "oma"));
});

afterEach(() => {
  _setOmaStateDirForTests(null);
  rmSync(home, { recursive: true, force: true });
  rmSync(work, { recursive: true, force: true });
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
});

describe("shared daemon registry", () => {
  it("returns an empty mapping when the file is missing", () => {
    expect(existsSync(daemonRegistryPath())).toBe(false);
    expect(readRegistry()).toEqual({});
  });

  it.each(["", '{"broken":', "[]", '{"broken":null}'])(
    "reports an invalid registry and preserves its contents (%s)",
    (content) => {
      mkdirSync(omaStateDir(), { recursive: true });
      const path = daemonRegistryPath();
      writeFileSync(path, content);

      expect(() => readRegistry()).toThrow(SerenaRegistryReadError);
      expect(() => pruneRegistry()).toThrow(path);
      expect(() => detachClient("missing")).not.toThrow();
      expect(readFileSync(path, "utf8")).toBe(content);
      expect(existsSync(join(omaStateDir(), "serena-daemons.lock"))).toBe(
        false,
      );
    },
  );

  function registrySnapshots() {
    const key = daemonKey(work, "oma");
    const record = {
      root: work,
      context: "oma",
      port: 12389,
      pid: process.pid,
      startedAt: new Date().toISOString(),
      clients: [process.pid],
    };
    return {
      before: { [key]: record },
      after: { [key]: { ...record, clients: [] } },
    };
  }

  it("replaces the previous snapshot with the complete new snapshot", () => {
    const { before, after } = registrySnapshots();
    writeRegistry(before);
    expect(readRegistry()).toEqual(before);
    writeRegistry(after);
    expect(readRegistry()).toEqual(after);
  });

  // Windows can reject replacing a file that a reader still has open.
  it("publishes a new snapshot while an open reader retains the previous one", {
    skip: process.platform === "win32",
  }, () => {
    const { before, after } = registrySnapshots();
    const path = daemonRegistryPath();
    mkdirSync(omaStateDir(), { recursive: true });
    writeFileSync(path, JSON.stringify(before), { mode: 0o600 });
    const reader = openSync(path, "r");
    try {
      writeRegistry(after);
      expect(JSON.parse(readFileSync(reader, "utf8"))).toEqual(before);
      expect(readRegistry()).toEqual(after);
      expect(statSync(path).mode & 0o777).toBe(0o600);
    } finally {
      closeSync(reader);
    }
  });
});

describe("omaStateDir", () => {
  it("honors the test override and falls back to ~/.oma/state/serena", () => {
    expect(omaStateDir()).toBe(join(home, ".config", "oma"));
    vi.stubEnv("OMA_HOME", join(home, ".oma"));
    _setOmaStateDirForTests(null, join(home, ".config", "oma"));
    expect(omaStateDir().endsWith(join(".oma", "state", "serena"))).toBe(true);
  });

  it("reuses the legacy registry and lock while its clients are active", async () => {
    vi.stubEnv("HOME", home);
    vi.stubEnv("USERPROFILE", home);
    vi.stubEnv("OMA_HOME", join(home, "custom-oma"));
    _setOmaStateDirForTests(null, join(home, ".config", "oma"));
    const legacy = join(home, ".config", "oma");
    const key = daemonKey(work, "oma");
    mkdirSync(legacy, { recursive: true });
    writeFileSync(
      join(legacy, "serena-daemons.json"),
      JSON.stringify({
        [key]: {
          root: work,
          context: "oma",
          port: 12389,
          pid: process.pid,
          clients: [process.ppid],
          runtimeRevision: "old-runtime",
          startedAt: new Date().toISOString(),
        },
      }),
    );
    const fleet = fakeFleet();
    fleet.listening.add(12389);
    const stopDaemon = vi.fn();

    const handle = await ensureSerenaDaemon({
      root: work,
      context: "oma",
      runtimeRevision: "new-runtime",
      stopDaemon,
      ...fleet,
    });

    expect(handle).toEqual({
      url: "http://127.0.0.1:12389/mcp",
      port: 12389,
      started: false,
    });
    expect(omaStateDir()).toBe(legacy);
    expect(readRegistry()[key]?.clients).toContain(process.pid);
    expect(readRegistry()[key]?.clients).toContain(process.ppid);
    expect(readRegistry()[key]?.runtimeRevision).toBe("old-runtime");
    detachClient(key);
    expect(readRegistry()[key]?.clients).toEqual([process.ppid]);
    const scan = vi.fn(noDaemons);
    const kill = vi.fn();
    expect(reclaimIdleDaemons(Date.now(), kill, scan)).toEqual([]);
    expect(pruneRegistry()).toEqual([]);
    expect(fleet.spawnDaemon).not.toHaveBeenCalled();
    expect(stopDaemon).not.toHaveBeenCalled();
    expect(kill).not.toHaveBeenCalled();
    expect(existsSync(join(home, "custom-oma", "state", "serena"))).toBe(false);
  });

  it("keeps the selected directory until this process exits", () => {
    vi.stubEnv("HOME", home);
    vi.stubEnv("USERPROFILE", home);
    vi.stubEnv("OMA_HOME", join(home, "custom-oma"));
    _setOmaStateDirForTests(null, join(home, ".config", "oma"));
    const legacy = join(home, ".config", "oma");
    mkdirSync(legacy, { recursive: true });
    const registry = join(legacy, "serena-daemons.json");
    writeFileSync(registry, JSON.stringify({ old: { pid: process.pid } }));

    expect(omaStateDir()).toBe(legacy);
    writeFileSync(registry, "{}");
    expect(omaStateDir()).toBe(legacy);

    // Until migration copies the registry, later processes keep using legacy too.
    _setOmaStateDirForTests(null, legacy);
    expect(omaStateDir()).toBe(legacy);
    const canonical = join(home, "custom-oma", "state", "serena");
    mkdirSync(canonical, { recursive: true });
    writeFileSync(join(canonical, "serena-daemons.json"), "{}");
    _setOmaStateDirForTests(null, legacy);
    expect(omaStateDir()).toBe(join(home, "custom-oma", "state", "serena"));
  });

  it("does not replace an unreadable legacy registry", async () => {
    vi.stubEnv("HOME", home);
    vi.stubEnv("USERPROFILE", home);
    vi.stubEnv("OMA_HOME", join(home, "custom-oma"));
    _setOmaStateDirForTests(null, join(home, ".config", "oma"));
    const legacy = join(home, ".config", "oma");
    mkdirSync(legacy, { recursive: true });
    writeFileSync(join(legacy, "serena-daemons.json"), "invalid JSON");
    const fleet = fakeFleet();

    await expect(
      ensureSerenaDaemon({ root: work, context: "oma", ...fleet }),
    ).rejects.toThrow(/legacy Serena registry/i);
    expect(fleet.spawnDaemon).not.toHaveBeenCalled();
    expect(readFileSync(join(legacy, "serena-daemons.json"), "utf8")).toBe(
      "invalid JSON",
    );
  });

  it("uses the canonical directory after quiescent legacy state is migrated", async () => {
    vi.stubEnv("OMA_HOME", join(home, "custom-oma"));
    const legacy = join(home, ".config", "oma");
    _setOmaStateDirForTests(null, legacy);
    mkdirSync(legacy, { recursive: true });
    const legacyPath = join(legacy, "serena-daemons.json");
    const original = JSON.stringify({ old: { pid: 2 ** 30, clients: [] } });
    writeFileSync(legacyPath, original);
    const canonical = join(home, "custom-oma", "state", "serena");
    mkdirSync(canonical, { recursive: true });
    writeFileSync(join(canonical, "serena-daemons.json"), original);
    const fleet = fakeFleet();

    const handle = await ensureSerenaDaemon({
      root: work,
      context: "oma",
      ...fleet,
    });

    expect(handle?.started).toBe(true);
    expect(omaStateDir()).toBe(join(home, "custom-oma", "state", "serena"));
    expect(readFileSync(legacyPath, "utf8")).toBe(original);
    expect(readRegistry()[daemonKey(work, "oma")]?.pid).toBe(process.pid);
  });

  it("rechecks migration under the legacy lock before its first write", async () => {
    vi.stubEnv("OMA_HOME", join(home, "custom-oma"));
    const legacy = join(home, ".config", "oma");
    _setOmaStateDirForTests(null, legacy);
    mkdirSync(legacy, { recursive: true });
    const legacyPath = join(legacy, "serena-daemons.json");
    writeFileSync(legacyPath, "{}");
    expect(omaStateDir()).toBe(legacy);

    // Migration finishes after selection but before this bridge attaches.
    const canonical = join(home, "custom-oma", "state", "serena");
    mkdirSync(canonical, { recursive: true });
    writeFileSync(join(canonical, "serena-daemons.json"), "{}");
    const fleet = fakeFleet();
    const handle = await ensureSerenaDaemon({
      root: work,
      context: "oma",
      ...fleet,
    });

    expect(handle?.started).toBe(true);
    expect(omaStateDir()).toBe(canonical);
    expect(readFileSync(legacyPath, "utf8")).toBe("{}");
    expect(existsSync(join(legacy, "serena-daemons.lock"))).toBe(false);
    expect(readRegistry()[daemonKey(work, "oma")]?.pid).toBe(process.pid);
  });

  it("shares the legacy directory while its startup lock is held", () => {
    vi.stubEnv("OMA_HOME", join(home, "custom-oma"));
    const legacy = join(home, ".config", "oma");
    _setOmaStateDirForTests(null, legacy);
    mkdirSync(legacy, { recursive: true });
    writeFileSync(join(legacy, "serena-daemons.lock"), String(process.pid));

    expect(omaStateDir()).toBe(legacy);
  });

  it("removes a stale empty legacy lock before selecting the registry", () => {
    vi.stubEnv("OMA_HOME", join(home, "custom-oma"));
    const legacy = join(home, ".config", "oma");
    _setOmaStateDirForTests(null, legacy);
    mkdirSync(legacy, { recursive: true });
    const lock = join(legacy, "serena-daemons.lock");
    writeFileSync(lock, "");
    utimesSync(lock, new Date(0), new Date(0));

    expect(omaStateDir()).toBe(join(home, "custom-oma", "state", "serena"));
    expect(existsSync(lock)).toBe(false);
  });

  it("treats a fresh empty legacy lock as held while its PID is written", () => {
    vi.stubEnv("OMA_HOME", join(home, "custom-oma"));
    const legacy = join(home, ".config", "oma");
    _setOmaStateDirForTests(null, legacy);
    mkdirSync(legacy, { recursive: true });
    const lock = join(legacy, "serena-daemons.lock");
    writeFileSync(lock, "");

    expect(omaStateDir()).toBe(legacy);
    expect(readFileSync(lock, "utf8")).toBe("");
  });

  it("reacquires a stale empty lock before starting a daemon", async () => {
    const state = omaStateDir();
    mkdirSync(state, { recursive: true });
    const lock = join(state, "serena-daemons.lock");
    writeFileSync(lock, "");
    utimesSync(lock, new Date(0), new Date(0));

    const handle = await ensureSerenaDaemon({
      root: work,
      context: "oma",
      timeoutMs: 5_000,
      ...fakeFleet(),
    });

    expect(handle?.started).toBe(true);
    expect(readRegistry()[daemonKey(work, "oma")]?.pid).toBe(process.pid);
    expect(existsSync(lock)).toBe(false);
  });

  it("leaves both registries untouched when each has live clients", async () => {
    vi.stubEnv("OMA_HOME", join(home, "custom-oma"));
    const legacy = join(home, ".config", "oma");
    const canonical = join(home, "custom-oma", "state", "serena");
    _setOmaStateDirForTests(null, legacy);
    const original = JSON.stringify({ old: { pid: process.pid } });
    for (const directory of [legacy, canonical]) {
      mkdirSync(directory, { recursive: true });
      writeFileSync(join(directory, "serena-daemons.json"), original);
    }
    const fleet = fakeFleet();

    await expect(
      ensureSerenaDaemon({ root: work, context: "oma", ...fleet }),
    ).rejects.toThrow("Both legacy and canonical Serena registries are active");
    expect(fleet.spawnDaemon).not.toHaveBeenCalled();
    for (const directory of [legacy, canonical])
      expect(readFileSync(join(directory, "serena-daemons.json"), "utf8")).toBe(
        original,
      );
  });
});

describe("resolveProjectRoot", () => {
  it("prefers the nearest .serena/project.yml", () => {
    mkdirSync(join(work, "repo", ".serena"), { recursive: true });
    writeFileSync(join(work, "repo", ".serena", "project.yml"), "languages:\n");
    mkdirSync(join(work, "repo", "packages", "api"), { recursive: true });

    expect(resolveProjectRoot(join(work, "repo", "packages", "api"))).toBe(
      join(work, "repo"),
    );
  });

  it("falls back to the nearest .git", () => {
    mkdirSync(join(work, "repo", ".git"), { recursive: true });
    mkdirSync(join(work, "repo", "src"), { recursive: true });

    expect(resolveProjectRoot(join(work, "repo", "src"))).toBe(
      join(work, "repo"),
    );
  });

  it("falls back to cwd when there is no marker at all", () => {
    expect(resolveProjectRoot(work)).toBe(work);
  });

  it("maps every subdirectory of a repo to one root, so they share a daemon", () => {
    mkdirSync(join(work, "repo", ".git"), { recursive: true });
    mkdirSync(join(work, "repo", "a", "b"), { recursive: true });

    expect(resolveProjectRoot(join(work, "repo", "a"))).toBe(
      resolveProjectRoot(join(work, "repo", "a", "b")),
    );
  });
});

describe("isUnservableProjectRoot", () => {
  it("rejects the filesystem root and the home directory", () => {
    expect(isUnservableProjectRoot(resolve("/"), home)).toBe(true);
    expect(isUnservableProjectRoot(home, home)).toBe(true);
    expect(isUnservableProjectRoot(join(home, "."), home)).toBe(true);
  });

  it("accepts a project directory, including one under home", () => {
    expect(isUnservableProjectRoot(work, home)).toBe(false);
    expect(isUnservableProjectRoot(join(home, "workspace", "app"), home)).toBe(
      false,
    );
  });
});

describe("preferredPort", () => {
  it("is stable for a key", () => {
    expect(preferredPort("x::ide")).toBe(preferredPort("x::ide"));
  });

  it("separates projects and contexts", () => {
    // Same project under two contexts must not collide by construction; the
    // context decides serena's tool set, so they cannot share a daemon.
    expect(preferredPort(daemonKey("/a", "ide"))).not.toBe(
      preferredPort(daemonKey("/a", "claude-code")),
    );
  });

  it("stays inside the reserved window", () => {
    for (const key of ["/a::ide", "/b::codex", "/c/d/e::claude-code"]) {
      expect(preferredPort(key)).toBeGreaterThanOrEqual(12341);
      expect(preferredPort(key)).toBeLessThan(12441);
    }
  });
});

/**
 * A fake fleet: `spawnDaemon` marks a port as listening, `probe` reports it.
 * Mirrors the real sequence (spawn, then poll until the port answers) without
 * binding sockets or launching python.
 */
function fakeFleet() {
  const listening = new Set<number>();
  return {
    listening,
    spawnDaemon: vi.fn((port: number) => {
      listening.add(port);
      return process.pid; // a pid that is alive
    }),
    probe: async (port: number) => listening.has(port),
    // Keep the opening sweep off the real process table: on a developer
    // machine it would adopt whatever daemons happen to be running.
    listDaemons: noDaemons,
    pollIntervalMs: 5,
  };
}

const noDaemons = () => [];

describe("ensureSerenaDaemon", () => {
  it("stops the newly spawned daemon if registration fails and preserves the write error", async () => {
    const path = daemonRegistryPath();
    const pid = 12345;
    const spawnDaemon = vi.fn(() => {
      mkdirSync(path);
      return pid;
    });
    const stopDaemon = vi.fn().mockRejectedValue(new Error("Cleanup failed"));

    await expect(
      ensureSerenaDaemon({
        root: work,
        context: "oma",
        probe: async () => false,
        listDaemons: noDaemons,
        spawnDaemon,
        stopDaemon,
      }),
    ).rejects.toMatchObject({ syscall: "rename", dest: path });
    expect(spawnDaemon).toHaveBeenCalledTimes(1);
    expect(stopDaemon).toHaveBeenCalledExactlyOnceWith(pid);
    expect(existsSync(join(omaStateDir(), "serena-daemons.lock"))).toBe(false);
  });

  it("waits for a busy same-revision daemon with bounded polling", async () => {
    const fleet = fakeFleet();
    const opts = {
      root: "/proj",
      context: "oma",
      runtimeRevision: "v1",
      timeoutMs: 5_000,
      ...fleet,
    };
    const first = await ensureSerenaDaemon(opts);
    expect(first?.started).toBe(true);
    let polls = 0;
    const probe = vi.fn(async () => ++polls > 3);
    const start = Date.now();
    expect(
      (await ensureSerenaDaemon({ ...opts, probe, pollIntervalMs: 10 }))
        ?.started,
    ).toBe(false);
    expect(Date.now() - start).toBeGreaterThanOrEqual(25);
    expect(probe).toHaveBeenCalledTimes(5);
    expect(fleet.spawnDaemon).toHaveBeenCalledTimes(1);
  });
  it("reuses the loaded revision and defers replacement while clients are active", async () => {
    const fleet = fakeFleet();
    const opts = {
      root: "/proj",
      context: "oma",
      runtimeRevision: "v1",
      timeoutMs: 5_000,
      ...fleet,
    };
    const first = await ensureSerenaDaemon(opts);
    expect(first?.started).toBe(true);
    expect((await ensureSerenaDaemon(opts))?.started).toBe(false);
    const stopDaemon = vi.fn();
    expect(
      (await ensureSerenaDaemon({ ...opts, runtimeRevision: "v2", stopDaemon }))
        ?.started,
    ).toBe(false);
    expect(
      readRegistry()[daemonKey(opts.root, opts.context)]?.runtimeRevision,
    ).toBe("v1");
    expect(stopDaemon).not.toHaveBeenCalled();
    expect(fleet.spawnDaemon).toHaveBeenCalledTimes(1);
  });

  it("restarts an idle verified daemon exactly once after settings change", async () => {
    const fleet = fakeFleet();
    const opts = {
      root: "/proj",
      context: "oma",
      runtimeRevision: "v1",
      timeoutMs: 5_000,
      ...fleet,
    };
    const first = await ensureSerenaDaemon(opts);
    expect(first?.started).toBe(true);
    const key = daemonKey(opts.root, opts.context);
    const record = readRegistry()[key];
    if (!record) throw new Error("missing daemon");
    detachClient(key);
    const stopDaemon = vi.fn(async () => {
      fleet.listening.delete(record.port);
    });
    const changed = {
      ...opts,
      runtimeRevision: "v2",
      stopDaemon,
      listDaemons: () => [record],
    };
    expect((await ensureSerenaDaemon(changed))?.started).toBe(true);
    expect((await ensureSerenaDaemon(changed))?.started).toBe(false);
    expect(stopDaemon).toHaveBeenCalledExactlyOnceWith(record.pid);
    expect(readRegistry()[key]?.runtimeRevision).toBe("v2");
    expect(fleet.spawnDaemon).toHaveBeenCalledTimes(2);
  });

  it.each([
    { context: "oma", runtimeRevision: "v1" },
    { context: "oma", runtimeRevision: undefined },
    { context: "custom", runtimeRevision: "v1" },
    { context: "custom", runtimeRevision: undefined },
  ])(
    "reuses active $context revision $runtimeRevision without relabeling it",
    async ({ context, runtimeRevision }) => {
      const fleet = fakeFleet();
      const opts = {
        root: "/proj",
        context,
        runtimeRevision,
        timeoutMs: 5_000,
        ...fleet,
      };
      const first = await ensureSerenaDaemon(opts);
      expect(first?.started).toBe(true);
      const key = daemonKey(opts.root, opts.context);
      const record = readRegistry()[key];
      const stopDaemon = vi.fn();
      const changed = {
        ...opts,
        runtimeRevision: "v2",
        stopDaemon,
      };
      expect(await ensureSerenaDaemon(changed)).toEqual({
        ...first,
        started: false,
      });
      expect(readRegistry()[key]).toEqual(record);
      expect(stopDaemon).not.toHaveBeenCalled();
      expect(fleet.spawnDaemon).toHaveBeenCalledTimes(1);

      // A subsequent ordinary MCP connection shares the same loaded runtime.
      expect(await ensureSerenaDaemon(changed)).toEqual({
        ...first,
        started: false,
      });
      expect(readRegistry()[key]?.runtimeRevision).toBe(runtimeRevision);
    },
  );

  it("waits for a busy active stale runtime without spawning a second daemon", async () => {
    const fleet = fakeFleet();
    const opts = {
      root: "/proj",
      context: "oma",
      runtimeRevision: "v1",
      timeoutMs: 5_000,
      ...fleet,
    };
    const first = await ensureSerenaDaemon(opts);
    expect(first?.started).toBe(true);
    let polls = 0;
    const changed = {
      ...opts,
      runtimeRevision: "v2",
      probe: vi.fn(async () => ++polls > 3),
      stopDaemon: vi.fn(),
      busyWaitMs: 5_000,
      timeoutMs: 5_000,
    };
    expect(await ensureSerenaDaemon(changed)).toEqual({
      ...first,
      started: false,
    });
    expect(changed.probe.mock.calls.length).toBeGreaterThan(3);
    expect(changed.stopDaemon).not.toHaveBeenCalled();
    expect(fleet.spawnDaemon).toHaveBeenCalledTimes(1);
  });

  it("leaves an unresponsive active stale runtime registered and fails within budget", async () => {
    const fleet = fakeFleet();
    const opts = {
      root: "/proj",
      context: "oma",
      runtimeRevision: "v1",
      timeoutMs: 5_000,
      ...fleet,
    };
    const first = await ensureSerenaDaemon(opts);
    expect(first?.started).toBe(true);
    const key = daemonKey(opts.root, opts.context);
    const record = readRegistry()[key];
    const changed = {
      ...opts,
      runtimeRevision: "v2",
      probe: async () => false,
      stopDaemon: vi.fn(),
      busyWaitMs: 20,
    };
    expect(await ensureSerenaDaemon(changed)).toBeNull();
    expect(readRegistry()[key]).toEqual(record);
    expect(changed.stopDaemon).not.toHaveBeenCalled();
    expect(fleet.spawnDaemon).toHaveBeenCalledTimes(1);
  });

  it("replaces a deferred runtime after the last client detaches", async () => {
    const fleet = fakeFleet();
    const opts = {
      root: "/proj",
      context: "oma",
      runtimeRevision: "v1",
      timeoutMs: 5_000,
      ...fleet,
    };
    const first = await ensureSerenaDaemon(opts);
    expect(first?.started).toBe(true);
    const key = daemonKey(opts.root, opts.context);
    const record = readRegistry()[key];
    if (!record) throw new Error("missing daemon");
    const changed = {
      ...opts,
      runtimeRevision: "v2",
      listDaemons: () => [record],
      stopDaemon: vi.fn(async () => {
        fleet.listening.delete(record.port);
      }),
    };
    expect((await ensureSerenaDaemon(changed))?.started).toBe(false);
    expect(changed.stopDaemon).not.toHaveBeenCalled();
    detachClient(key);
    expect((await ensureSerenaDaemon(changed))?.started).toBe(true);
    expect(changed.stopDaemon).toHaveBeenCalledExactlyOnceWith(record.pid);
    expect(readRegistry()[key]?.runtimeRevision).toBe("v2");
    expect(fleet.spawnDaemon).toHaveBeenCalledTimes(2);
  });

  it("rechecks active clients under the lock if the last client exits while probing", async () => {
    const fleet = fakeFleet();
    const opts = {
      root: "/proj",
      context: "oma",
      runtimeRevision: "v1",
      timeoutMs: 5_000,
      ...fleet,
    };
    const first = await ensureSerenaDaemon(opts);
    expect(first?.started).toBe(true);
    const key = daemonKey(opts.root, opts.context);
    const record = readRegistry()[key];
    if (!record) throw new Error("missing daemon");
    let firstProbe = true;
    const stopDaemon = vi.fn(async () => {
      fleet.listening.delete(record.port);
    });
    expect(
      (
        await ensureSerenaDaemon({
          ...opts,
          runtimeRevision: "v2",
          listDaemons: () => [record],
          stopDaemon,
          probe: async (port) => {
            if (firstProbe) {
              firstProbe = false;
              detachClient(key);
            }
            return fleet.probe(port);
          },
        })
      )?.started,
    ).toBe(true);
    expect(stopDaemon).toHaveBeenCalledExactlyOnceWith(record.pid);
    expect(readRegistry()[key]?.runtimeRevision).toBe("v2");
    expect(fleet.spawnDaemon).toHaveBeenCalledTimes(2);
  });

  it("never signals a stale registry PID whose process identity does not match", async () => {
    const fleet = fakeFleet();
    const opts = {
      root: "/proj",
      context: "oma",
      runtimeRevision: "v1",
      timeoutMs: 5_000,
      ...fleet,
    };
    const first = await ensureSerenaDaemon(opts);
    expect(first?.started).toBe(true);
    detachClient(daemonKey(opts.root, opts.context));
    const stopDaemon = vi.fn();
    await expect(
      ensureSerenaDaemon({ ...opts, runtimeRevision: "v2", stopDaemon }),
    ).rejects.toThrow("process identity");
    expect(stopDaemon).not.toHaveBeenCalled();
    expect(fleet.spawnDaemon).toHaveBeenCalledTimes(1);
  });

  it("registers the daemon it starts", async () => {
    const fleet = fakeFleet();
    const handle = await ensureSerenaDaemon({
      root: "/proj",
      context: "ide",
      timeoutMs: 5_000,
      ...fleet,
    });

    expect(handle?.started).toBe(true);
    expect(handle?.url).toBe(`http://127.0.0.1:${handle?.port}/mcp`);
    expect(fleet.spawnDaemon).toHaveBeenCalledTimes(1);

    const record = readRegistry()[daemonKey("/proj", "ide")];
    expect(record?.port).toBe(handle?.port);
    expect(record?.root).toBe("/proj");
  });

  it("reuses a running daemon instead of starting a second one", async () => {
    const fleet = fakeFleet();
    const opts = { root: "/proj", context: "ide", timeoutMs: 5_000, ...fleet };

    const first = await ensureSerenaDaemon(opts);
    expect(first?.started).toBe(true);
    const second = await ensureSerenaDaemon(opts);

    expect(second?.port).toBe(first?.port);
    expect(second?.started).toBe(false);
    expect(fleet.spawnDaemon).toHaveBeenCalledTimes(1);
  });

  it("gives each context its own daemon", async () => {
    // The context fixes serena's tool set at startup, so two vendors asking for
    // different ones cannot share a server.
    const fleet = fakeFleet();
    const ide = await ensureSerenaDaemon({
      root: "/proj",
      context: "ide",
      timeoutMs: 5_000,
      ...fleet,
    });
    expect(ide?.started).toBe(true);
    const claude = await ensureSerenaDaemon({
      root: "/proj",
      context: "claude-code",
      timeoutMs: 5_000,
      ...fleet,
    });
    expect(claude?.started).toBe(true);

    expect(ide?.port).not.toBe(claude?.port);
    expect(fleet.spawnDaemon).toHaveBeenCalledTimes(2);
  });

  it("does not hand two projects the same port", async () => {
    const fleet = fakeFleet();
    const a = await ensureSerenaDaemon({
      root: "/proj-a",
      context: "ide",
      timeoutMs: 5_000,
      ...fleet,
    });
    expect(a?.started).toBe(true);
    const b = await ensureSerenaDaemon({
      root: "/proj-b",
      context: "ide",
      timeoutMs: 5_000,
      ...fleet,
    });
    expect(b?.started).toBe(true);

    expect(a?.port).not.toBe(b?.port);
  });

  it("steps over a port something else already occupies", async () => {
    const fleet = fakeFleet();
    const wanted = preferredPort(daemonKey("/proj", "ide"));
    fleet.listening.add(wanted); // squatted by an unrelated process

    const handle = await ensureSerenaDaemon({
      root: "/proj",
      context: "ide",
      timeoutMs: 5_000,
      ...fleet,
      // The squatted port answers but is not ours, so the first probe must not
      // be taken as "our daemon is already up".
      probe: async (port: number) => fleet.listening.has(port),
    });

    expect(handle?.started).toBe(true);
    expect(handle?.port).not.toBe(wanted);
  });

  it("returns null instead of throwing when the daemon cannot be spawned", async () => {
    // The bridge reports this failure without spawning a private server.
    const handle = await ensureSerenaDaemon({
      root: "/proj",
      context: "ide",
      timeoutMs: 2_000,
      spawnDaemon: () => null,
      probe: async () => false,
      listDaemons: noDaemons,
    });

    expect(handle).toBeNull();
  });

  it("probes once more after the startup deadline so a slow scheduler does not hide a ready daemon", async () => {
    const root = "/slow-ready";
    const context = "ide";
    const key = daemonKey(root, context);
    const listening = new Set<number>();
    let now = 1_000;
    const nowSpy = vi.spyOn(Date, "now").mockImplementation(() => now);
    const spawnDaemon = vi.fn((port: number) => {
      listening.add(port);
      // Simulate scheduler stall: by the time spawn returns, the startup budget is gone.
      now = 10_000;
      return process.pid;
    });

    const handle = await ensureSerenaDaemon({
      root,
      context,
      timeoutMs: 5_000,
      pollIntervalMs: 10,
      spawnDaemon,
      probe: async (port: number) => listening.has(port),
      listDaemons: noDaemons,
    });

    nowSpy.mockRestore();
    expect(handle).toMatchObject({
      url: `http://127.0.0.1:${handle?.port}/mcp`,
      started: true,
    });
    expect(spawnDaemon).toHaveBeenCalledTimes(1);
    expect(readRegistry()[key]).toMatchObject({
      pid: process.pid,
      clients: [process.pid],
    });
  });

  it("releases a timed-out startup lease while keeping the starting daemon", async () => {
    const root = "/slow-start";
    const context = "ide";
    const key = daemonKey(root, context);
    const spawnDaemon = vi.fn(() => process.pid);
    const handle = await ensureSerenaDaemon({
      root,
      context,
      timeoutMs: 250,
      pollIntervalMs: 10,
      spawnDaemon,
      probe: async () => false,
      listDaemons: noDaemons,
    });

    expect(handle).toBeNull();
    expect(spawnDaemon).toHaveBeenCalledTimes(1);
    expect(readRegistry()[key]).toMatchObject({
      pid: process.pid,
      clients: [],
      idleSince: expect.any(String),
    });
  });

  it("handles a missing serena executable without an unhandled spawn error", async () => {
    const originalPath = process.env.PATH;
    const emptyBin = join(work, "empty-bin");
    mkdirSync(emptyBin, { recursive: true });
    process.env.PATH = emptyBin;

    try {
      const handle = await ensureSerenaDaemon({
        root: work,
        context: "ide",
        timeoutMs: 2_000,
        probe: async () => false,
        listDaemons: noDaemons,
      });
      await new Promise<void>((resolve) => setImmediate(resolve));

      expect(handle).toBeNull();
    } finally {
      process.env.PATH = originalPath;
    }
  });

  it("drops the registration when the daemon dies during startup", async () => {
    const handle = await ensureSerenaDaemon({
      root: "/proj",
      context: "ide",
      timeoutMs: 5_000,
      spawnDaemon: () => 2 ** 30, // a pid that is not running
      probe: async () => false,
      listDaemons: noDaemons,
      pollIntervalMs: 5,
    });

    expect(handle).toBeNull();
    expect(readRegistry()[daemonKey("/proj", "ide")]).toBeUndefined();
  });

  it("releases the lock so a later call can proceed", async () => {
    const fleet = fakeFleet();
    const first = await ensureSerenaDaemon({
      root: "/proj",
      context: "ide",
      timeoutMs: 5_000,
      ...fleet,
    });
    expect(first?.started).toBe(true);
    const again = await ensureSerenaDaemon({
      root: "/other",
      context: "ide",
      timeoutMs: 5_000,
      ...fleet,
    });

    expect(again?.started).toBe(true);
  });
});

describe("pruneRegistry", () => {
  it("removes records whose process is gone and keeps live ones", async () => {
    const listening = new Set<number>();
    const live = await ensureSerenaDaemon({
      root: "/live",
      context: "ide",
      timeoutMs: 5_000,
      // Without the seam the startup sweep scans the real process table: under
      // full-suite load that spawn can eat the whole 5s budget, so /live was
      // never registered (and real daemons on the host leaked into the test).
      listDaemons: noDaemons,
      spawnDaemon: (port: number) => {
        listening.add(port);
        return process.pid;
      },
      probe: async (port: number) => listening.has(port),
    });
    expect(live?.started).toBe(true);

    const registry = readRegistry();
    registry[daemonKey("/dead", "ide")] = {
      root: "/dead",
      context: "ide",
      port: 12440,
      pid: 2 ** 30,
      startedAt: "2026-01-01T00:00:00.000Z",
    };
    writeFileSync(
      join(omaStateDir(), "serena-daemons.json"),
      JSON.stringify(registry),
    );

    const removed = pruneRegistry();

    expect(removed.map((r) => r.root)).toEqual(["/dead"]);
    expect(readRegistry()[daemonKey("/live", "ide")]).toBeDefined();
  });
});

describe("daemon lifecycle", () => {
  /**
   * These tests register the daemon under `process.pid` (it has to be a live
   * pid), so reclaiming one with the REAL `process.kill` would SIGTERM the
   * vitest process itself and take the whole run down with exit 143. Every
   * reclaim here therefore injects a kill that records instead of signalling —
   * the tests below assert nothing is reclaimed anyway.
   */
  const kills: Array<{ pid: number; signal: NodeJS.Signals }> = [];
  const recordKill = (pid: number, signal: NodeJS.Signals) => {
    kills.push({ pid, signal });
  };

  beforeEach(() => {
    kills.length = 0;
  });

  it("never mutates a registry when another live process keeps its lock", () => {
    mkdirSync(omaStateDir(), { recursive: true });
    const key = daemonKey("/proj", "ide");
    const registryPath = join(omaStateDir(), "serena-daemons.json");
    const original = JSON.stringify({
      [key]: {
        root: "/proj",
        context: "ide",
        port: 12389,
        pid: process.pid,
        clients: [process.ppid],
      },
    });
    writeFileSync(registryPath, original);
    const lock = join(omaStateDir(), "serena-daemons.lock");
    const owner = String(process.ppid);
    writeFileSync(lock, owner);
    const then = new Date(Date.now() - 120_000);
    utimesSync(lock, then, then);
    let now = Date.now();
    vi.spyOn(Date, "now").mockImplementation(() => {
      now += 5001;
      return now;
    });

    expect(() => attachClient(key)).toThrow("Serena registry lock");
    expect(() => detachClient(key, process.ppid)).not.toThrow();
    expect(() => pruneRegistry()).toThrow("Serena registry lock");
    expect(readFileSync(registryPath, "utf8")).toBe(original);
    expect(readFileSync(lock, "utf8")).toBe(owner);
  });

  async function startDaemon(root: string, killed = { pid: 0 }) {
    const listening = new Set<number>();
    const handle = await ensureSerenaDaemon({
      root,
      context: "ide",
      timeoutMs: 5_000,
      spawnDaemon: (port: number) => {
        listening.add(port);
        return process.pid;
      },
      probe: async (port: number) => listening.has(port),
      listDaemons: noDaemons,
      pollIntervalMs: 5,
    });
    if (!handle?.started) throw new Error("Fixture daemon did not start");
    killed.pid = handle?.port ?? 0;
    return handle;
  }

  it("counts the starting session as a client", async () => {
    await startDaemon("/proj");
    expect(readRegistry()[daemonKey("/proj", "ide")]?.clients).toEqual([
      process.pid,
    ]);
  });

  it("keeps the daemon while another session is still attached", async () => {
    await startDaemon("/proj");
    const key = daemonKey("/proj", "ide");
    attachClient(key, process.ppid); // a second, definitely-live session

    detachClient(key, process.ppid);
    const record = readRegistry()[key];

    expect(record?.clients).toContain(process.pid);
    expect(record?.idleSince).toBeUndefined();
  });

  it("marks the daemon idle when the last client detaches", async () => {
    await startDaemon("/proj");
    const key = daemonKey("/proj", "ide");

    detachClient(key);

    const record = readRegistry()[key];
    expect(record?.clients).toEqual([]);
    expect(record?.idleSince).toBeDefined();
  });

  it("does not reclaim inside the grace period", async () => {
    // Closing one session and opening another is routine; tearing the daemon
    // down immediately would throw away a warm LSP stack for nothing.
    await startDaemon("/proj");
    const key = daemonKey("/proj", "ide");
    // Anchor the clock BEFORE detaching: `idleSince` is stamped inside
    // detachClient, so `Date.now()` afterwards is already past it and
    // `now + GRACE - 1` can land outside the grace on a slow run.
    const beforeDetach = Date.now();
    detachClient(key);

    const reclaimed = reclaimIdleDaemons(
      beforeDetach + DAEMON_IDLE_GRACE_MS - 1,
      recordKill,
      noDaemons,
    );

    expect(reclaimed).toEqual([]);
    expect(kills).toEqual([]);
    expect(readRegistry()[key]).toBeDefined();
  });

  it("re-attaching cancels the pending reclamation", async () => {
    await startDaemon("/proj");
    const key = daemonKey("/proj", "ide");
    detachClient(key);
    attachClient(key);

    const reclaimed = reclaimIdleDaemons(
      Date.now() + DAEMON_IDLE_GRACE_MS * 10,
      recordKill,
      noDaemons,
    );

    expect(reclaimed).toEqual([]);
    expect(kills).toEqual([]);
    expect(readRegistry()[key]?.idleSince).toBeUndefined();
  });

  it("ignores a client pid that died without detaching", async () => {
    // A SIGKILLed proxy never runs its exit handler, so liveness — not a
    // counter — has to decide whether the daemon is still in use.
    await startDaemon("/proj");
    const key = daemonKey("/proj", "ide");
    const registry = readRegistry();
    const record = registry[key];
    if (record) record.clients = [2 ** 30];
    writeFileSync(
      join(omaStateDir(), "serena-daemons.json"),
      JSON.stringify(registry),
    );

    reclaimIdleDaemons(Date.now(), recordKill, noDaemons);

    expect(kills).toEqual([]);
    expect(readRegistry()[key]?.idleSince).toBeDefined();
  });
});

describe("reclaimIdleDaemons — actually stopping a daemon", () => {
  it("keeps a terminating daemon until a sweep confirms it has exited", async () => {
    // The kill is injected rather than spawning a real victim process: a live
    // child handle inside a vitest worker is exactly what wedged worker
    // teardown on slow CI runners ("Timeout terminating forks worker"). The
    // daemon must still read as alive, so it registers under this process's
    // own pid and the injected kill records instead of signalling.
    const listening = new Set<number>();
    const first = await ensureSerenaDaemon({
      root: "/abandoned",
      context: "ide",
      timeoutMs: 5_000,
      spawnDaemon: (port: number) => {
        listening.add(port);
        return process.pid;
      },
      probe: async (port: number) => listening.has(port),
      listDaemons: noDaemons,
    });
    expect(first?.started).toBe(true);

    const key = daemonKey("/abandoned", "ide");
    detachClient(key);

    const kills: Array<{ pid: number; signal: string }> = [];
    const kill = (pid: number, signal: string) => kills.push({ pid, signal });
    const record = readRegistry()[key];
    if (!record) throw new Error("Missing fixture daemon");
    const scan = () => [record];
    const now = Date.now() + DAEMON_IDLE_GRACE_MS + 1;

    expect(reclaimIdleDaemons(now, kill, scan)).toEqual([]);
    expect(reclaimIdleDaemons(now + 1, kill, scan)).toEqual([]);
    expect(kills).toEqual([{ pid: process.pid, signal: "SIGTERM" }]);
    expect(readRegistry()[key]).toEqual({
      ...record,
      stoppingAt: new Date(now).toISOString(),
    });

    expect(reclaimIdleDaemons(now + 10_000, kill, scan)).toEqual([]);
    expect(kills.at(-1)).toEqual({ pid: process.pid, signal: "SIGKILL" });
    vi.spyOn(process, "kill").mockImplementationOnce(() => {
      throw Object.assign(new Error("daemon exited"), { code: "ESRCH" });
    });
    const reclaimed = reclaimIdleDaemons(now + 10_001, kill, noDaemons);
    expect(reclaimed.map((r) => r.root)).toEqual(["/abandoned"]);
    expect(readRegistry()[key]).toBeUndefined();
  });

  it("retains the original live registry record when the signal fails", () => {
    const now = Date.now();
    mkdirSync(omaStateDir(), { recursive: true });
    const key = daemonKey("/live", "ide");
    const record = {
      root: "/live",
      context: "ide",
      port: 12440,
      pid: process.pid,
      startedAt: new Date(now).toISOString(),
      clients: [],
      idleSince: new Date(now - DAEMON_IDLE_GRACE_MS - 1).toISOString(),
      runtimeRevision: "original",
    };
    writeFileSync(
      join(omaStateDir(), "serena-daemons.json"),
      JSON.stringify({ [key]: record }),
    );

    const reclaimed = reclaimIdleDaemons(
      now,
      () => {
        throw Object.assign(new Error("permission denied"), { code: "EPERM" });
      },
      () => [record],
    );

    expect(reclaimed).toEqual([]);
    expect(readRegistry()[key]).toEqual(record);
  });

  it("does not attach if a terminating sweep wins the lease during a probe", async () => {
    const root = "/stopping";
    const key = daemonKey(root, "ide");
    const first = await ensureSerenaDaemon({
      root,
      context: "ide",
      ...fakeFleet(),
    });
    expect(first?.started).toBe(true);
    detachClient(key);
    const record = readRegistry()[key];
    if (!record) throw new Error("Missing fixture daemon");
    const scan = () => [record];
    const kill = vi.fn();
    const probe = vi.fn(async () => {
      reclaimIdleDaemons(Date.now() + DAEMON_IDLE_GRACE_MS + 1, kill, scan);
      return true;
    });
    const spawnDaemon = vi.fn(() => process.pid);

    const handle = await ensureSerenaDaemon({
      root,
      context: "ide",
      listDaemons: scan,
      probe,
      spawnDaemon,
      timeoutMs: 250,
      pollIntervalMs: 10,
    });

    expect(handle).toBeNull();
    expect(kill).toHaveBeenCalledExactlyOnceWith(process.pid, "SIGTERM");
    expect(probe).toHaveBeenCalledTimes(1);
    expect(spawnDaemon).not.toHaveBeenCalled();
    expect(readRegistry()[key]?.clients).toEqual([]);
    expect(readRegistry()[key]?.stoppingAt).toBeDefined();
  });

  it("never signals a PID whose current command is not the registered daemon", () => {
    const now = Date.now();
    mkdirSync(omaStateDir(), { recursive: true });
    const key = daemonKey("/old", "ide");
    writeFileSync(
      join(omaStateDir(), "serena-daemons.json"),
      JSON.stringify({
        [key]: {
          root: "/old",
          context: "ide",
          port: 12389,
          pid: process.pid,
          startedAt: new Date(now - DAEMON_IDLE_GRACE_MS * 2).toISOString(),
          clients: [],
          idleSince: new Date(now - DAEMON_IDLE_GRACE_MS - 1).toISOString(),
        },
      }),
    );
    const kill = vi.fn();

    const reclaimed = reclaimIdleDaemons(now, kill, () => [
      { pid: process.pid, port: 12390, root: "/other", context: "ide" },
    ]);

    expect(reclaimed).toEqual([]);
    expect(kill).not.toHaveBeenCalled();
  });
});

describe("ensureSerenaDaemon — a registered daemon that is alive but not answering", () => {
  // Regression: the fleet on one machine grew to three daemons per project.
  // A probe timed out against a busy daemon, a rival was spawned on the same
  // port (the probe said it was free), the rival died on bind, and pruning it
  // as "died during startup" deleted the live daemon's registration. From then
  // on every session saw an unregistered, occupied port and started another.

  it("waits for it instead of starting a rival", async () => {
    const fleet = fakeFleet();
    const opts = { root: "/proj", context: "ide", timeoutMs: 5_000, ...fleet };
    const first = await ensureSerenaDaemon(opts);
    expect(first?.started).toBe(true);

    // The daemon is alive (registered under this process's pid) but its port
    // stops answering for the first few probes, as a pinned main thread would.
    let misses = 3;
    const slowProbe = async (port: number) => {
      if (port === first?.port && misses > 0) {
        misses--;
        return false;
      }
      return fleet.listening.has(port);
    };

    const second = await ensureSerenaDaemon({ ...opts, probe: slowProbe });

    expect(second?.port).toBe(first?.port);
    expect(second?.started).toBe(false);
    expect(fleet.spawnDaemon).toHaveBeenCalledTimes(1);
    expect(readRegistry()[daemonKey("/proj", "ide")]?.pid).toBe(process.pid);
  });

  it("gives up on this session, not on the daemon, when it never answers", async () => {
    const fleet = fakeFleet();
    const opts = { root: "/proj", context: "ide", timeoutMs: 5_000, ...fleet };
    const first = await ensureSerenaDaemon(opts);
    expect(first?.started).toBe(true);

    const handle = await ensureSerenaDaemon({
      ...opts,
      probe: async () => false,
      busyWaitMs: 20,
    });

    // The bridge reports unavailability; the daemon remains registered.
    expect(handle).toBeNull();
    expect(fleet.spawnDaemon).toHaveBeenCalledTimes(1);
    expect(readRegistry()[daemonKey("/proj", "ide")]?.port).toBe(first?.port);
  });

  it("restarts a verified long-lived unresponsive daemon even when stuck clients remain", async () => {
    const key = daemonKey("/proj", "oma");
    const port = preferredPort(key);
    mkdirSync(omaStateDir(), { recursive: true });
    writeFileSync(
      join(omaStateDir(), "serena-daemons.json"),
      JSON.stringify({
        [key]: {
          root: "/proj",
          context: "oma",
          port,
          pid: process.pid,
          startedAt: new Date(
            Date.now() - UNRESPONSIVE_DAEMON_MIN_AGE_MS - 60_000,
          ).toISOString(),
          runtimeRevision: "v1",
          clients: [process.ppid],
        },
      }),
    );

    const stopped: number[] = [];
    let restarted = false;
    const spawnDaemon = vi.fn(() => {
      restarted = true;
      return process.pid;
    });

    const handle = await ensureSerenaDaemon({
      root: "/proj",
      context: "oma",
      runtimeRevision: "v1",
      timeoutMs: 5_000,
      busyWaitMs: 20,
      pollIntervalMs: 5,
      listDaemons: () => [
        { pid: process.pid, port, root: "/proj", context: "oma" },
      ],
      stopDaemon: async (pid) => {
        stopped.push(pid);
      },
      spawnDaemon,
      probe: async (p) => restarted && p === port,
    });

    expect(stopped).toEqual([process.pid]);
    expect(spawnDaemon).toHaveBeenCalledTimes(1);
    expect(handle).toEqual({
      url: `http://127.0.0.1:${port}/mcp`,
      port,
      started: true,
      recoveredFromPid: process.pid,
    });
  });

  it("restarts an idle unresponsive verified daemon immediately after busyWaitMs", async () => {
    const key = daemonKey("/proj", "oma");
    const port = preferredPort(key);
    mkdirSync(omaStateDir(), { recursive: true });
    writeFileSync(
      join(omaStateDir(), "serena-daemons.json"),
      JSON.stringify({
        [key]: {
          root: "/proj",
          context: "oma",
          port,
          pid: process.pid,
          startedAt: new Date().toISOString(),
          runtimeRevision: "v1",
          clients: [],
          idleSince: new Date().toISOString(),
        },
      }),
    );

    const stopped: number[] = [];
    let restarted = false;
    const handle = await ensureSerenaDaemon({
      root: "/proj",
      context: "oma",
      runtimeRevision: "v1",
      timeoutMs: 5_000,
      busyWaitMs: 20,
      pollIntervalMs: 5,
      listDaemons: () => [
        { pid: process.pid, port, root: "/proj", context: "oma" },
      ],
      stopDaemon: async (pid) => {
        stopped.push(pid);
      },
      spawnDaemon: () => {
        restarted = true;
        return process.pid;
      },
      probe: async (p) => restarted && p === port,
    });

    expect(stopped).toEqual([process.pid]);
    expect(handle?.started).toBe(true);
    expect(handle?.recoveredFromPid).toBe(process.pid);
  });

  it("never kills an unresponsive daemon whose process identity cannot be verified", async () => {
    const key = daemonKey("/proj", "oma");
    const port = preferredPort(key);
    mkdirSync(omaStateDir(), { recursive: true });
    writeFileSync(
      join(omaStateDir(), "serena-daemons.json"),
      JSON.stringify({
        [key]: {
          root: "/proj",
          context: "oma",
          port,
          pid: process.pid,
          startedAt: new Date(
            Date.now() - UNRESPONSIVE_DAEMON_MIN_AGE_MS - 60_000,
          ).toISOString(),
          clients: [],
        },
      }),
    );

    const stopDaemon = vi.fn();
    const spawnDaemon = vi.fn();
    const handle = await ensureSerenaDaemon({
      root: "/proj",
      context: "oma",
      timeoutMs: 5_000,
      busyWaitMs: 20,
      pollIntervalMs: 5,
      listDaemons: () => [
        { pid: process.pid, port, root: "/other-project", context: "oma" },
      ],
      stopDaemon,
      spawnDaemon,
      probe: async () => false,
    });

    expect(handle).toBeNull();
    expect(stopDaemon).not.toHaveBeenCalled();
    expect(spawnDaemon).not.toHaveBeenCalled();
    expect(readRegistry()[key]?.pid).toBe(process.pid);
  });

  it("does not spawn a duplicate daemon when stopping an unresponsive daemon fails", async () => {
    const key = daemonKey("/proj", "oma");
    const port = preferredPort(key);
    mkdirSync(omaStateDir(), { recursive: true });
    writeFileSync(
      join(omaStateDir(), "serena-daemons.json"),
      JSON.stringify({
        [key]: {
          root: "/proj",
          context: "oma",
          port,
          pid: process.pid,
          startedAt: new Date(
            Date.now() - UNRESPONSIVE_DAEMON_MIN_AGE_MS - 60_000,
          ).toISOString(),
          clients: [],
        },
      }),
    );

    const spawnDaemon = vi.fn();
    const handle = await ensureSerenaDaemon({
      root: "/proj",
      context: "oma",
      timeoutMs: 5_000,
      busyWaitMs: 20,
      pollIntervalMs: 5,
      listDaemons: () => [
        { pid: process.pid, port, root: "/proj", context: "oma" },
      ],
      stopDaemon: async () => {
        throw new Error("EPERM");
      },
      spawnDaemon,
      probe: async () => false,
    });

    expect(handle).toBeNull();
    expect(spawnDaemon).not.toHaveBeenCalled();
    expect(readRegistry()[key]?.pid).toBe(process.pid);
  });

  it("only forgets a startup casualty while the registration is still its own", async () => {
    // While our spawn is dying, a peer registers a live daemon under the same
    // key. The prune must leave that record alone.
    const key = daemonKey("/proj", "ide");
    let spawnedPort: number | null = null;
    const handle = await ensureSerenaDaemon({
      root: "/proj",
      context: "ide",
      timeoutMs: 5_000,
      spawnDaemon: (port: number) => {
        spawnedPort = port;
        return 2 ** 30; // our own spawn: not running
      },
      probe: async (port: number) => {
        // The first probe of our own port is the startup poll, which runs
        // after our record is written and before the death check: the peer's
        // registration lands here, exactly where the race used to bite.
        if (spawnedPort !== null && port === spawnedPort) {
          const registry = readRegistry();
          registry[key] = {
            root: "/proj",
            context: "ide",
            port: port + 1,
            pid: process.pid,
            startedAt: new Date().toISOString(),
            clients: [process.ppid],
          };
          writeFileSync(
            join(omaStateDir(), "serena-daemons.json"),
            JSON.stringify(registry),
          );
        }
        return false;
      },
      listDaemons: noDaemons,
      pollIntervalMs: 20,
    });

    expect(handle).toBeNull();
    expect(readRegistry()[key]?.pid).toBe(process.pid);
  });
});

describe("parseRunningDaemons", () => {
  it("keeps unquoted spaces in a POSIX project argument", () => {
    const root = "/Users/me/My Work/REPL project";
    expect(
      parseRunningDaemons(
        `202 serena start-mcp-server --transport streamable-http --port 12390 --project ${root} --context oma --agent-interface repl`,
      ),
    ).toEqual([
      { pid: 202, port: 12390, root, context: "oma", agentInterface: "repl" },
    ]);
  });

  it("distinguishes tools and REPL servers for the same project", () => {
    const [tools, repl] = parseRunningDaemons(
      "201 serena start-mcp-server --transport streamable-http --port 12389 --project /tmp/app --context oma --agent-interface tools\n" +
        "202 serena start-mcp-server --transport streamable-http --port 12390 --project /tmp/app --context oma --agent-interface repl",
    );
    expect(tools?.agentInterface).toBe("tools");
    expect(repl?.agentInterface).toBe("repl");
    expect(daemonKey("/tmp/app", "oma", tools?.agentInterface)).not.toBe(
      daemonKey("/tmp/app", "oma", repl?.agentInterface),
    );
  });

  const python =
    "/opt/homebrew/Cellar/python@3.13/3.13.15/Frameworks/Python.framework/Versions/3.13/Resources/Python.app/Contents/MacOS/Python";

  it("finds bridge daemons and reads their key and port off the command line", () => {
    const ps = [
      "  PID COMMAND",
      `89861 ${python} /Users/me/.local/bin/serena start-mcp-server --transport streamable-http --host 127.0.0.1 --port 12389 --project /Users/me/workspace/dahaejo --context oma --add-mode no-memories --open-web-dashboard false`,
      `21710 ${python} /Users/me/.local/bin/serena start-mcp-server --context ide --project-from-cwd --open-web-dashboard false`,
      "90027 node /Users/me/.serena/language_servers/static/TypeScriptLanguageServer/ts-lsp/node_modules/.bin/typescript-language-server --stdio",
      `99 ${python} /Users/me/.local/bin/serena start-mcp-server --transport streamable-http --host 127.0.0.1 --port 8080 --project /Users/me/own --context ide`,
    ].join("\n");

    expect(parseRunningDaemons(ps)).toEqual([
      {
        pid: 89861,
        port: 12389,
        root: "/Users/me/workspace/dahaejo",
        context: "oma",
      },
    ]);
  });
});

describe("parseWindowsDaemons", () => {
  const args = (port: number, project: string) =>
    `start-mcp-server --transport streamable-http --host 127.0.0.1 --port ${port} --project ${project} --context oma --add-mode no-memories --open-web-dashboard false`;
  const python =
    '"C:\\Users\\me\\AppData\\Roaming\\uv\\tools\\serena-agent\\Scripts\\python.exe" "C:\\Users\\me\\.local\\bin\\serena.exe"';

  it("reports only the trampoline at the head of each daemon chain", () => {
    // Shape captured from Win32_Process: serena.exe -> venv python -> python.
    const root = "C:\\Users\\me\\workspace\\dahaejo";
    const output = [
      `30148 31564 serena ${args(12360, root)}`,
      `32496 30148 ${python} ${args(12360, root)}`,
      `3668 32496 ${python} ${args(12360, root)}`,
      "25584 26636 powershell.exe -Command start-mcp-server",
      "",
    ].join("\r\n");

    expect(parseWindowsDaemons(output)).toEqual([
      { pid: 30148, port: 12360, root, context: "oma" },
    ]);
  });

  it("keeps an orphaned child as its own daemon and unquotes spaced paths", () => {
    const root = "C:\\Users\\Jane Doe\\app";
    const output = `32496 99999 ${python} ${args(12370, `"${root}"`)}`;

    expect(parseWindowsDaemons(output)).toEqual([
      { pid: 32496, port: 12370, root, context: "oma" },
    ]);
  });
});

describe("listRunningDaemons", () => {
  it("sees daemons through Win32_Process on Windows", {
    skip: process.platform !== "win32",
  }, () => {
    // Regression: the scan used `ps -axo`, which Windows lacks, so it was
    // always empty and replacing a stale-runtime daemon failed with
    // "Cannot verify stale Serena process identity".
    const parsed = parseWindowsDaemons(
      `4242 1 serena start-mcp-server --transport streamable-http --port 12345 --project C:\\p --context oma`,
    );
    expect(parsed).toHaveLength(1);
    expect(Array.isArray(listRunningDaemons("win32"))).toBe(true);
  });
});

describe("ensureSerenaDaemon — stale runtime on Windows", () => {
  it("replaces an idle stale daemon identified by the Windows scan", async () => {
    const root = resolve(work);
    const key = daemonKey(root, "oma");
    const port = preferredPort(key);
    mkdirSync(omaStateDir(), { recursive: true });
    writeFileSync(
      join(omaStateDir(), "serena-daemons.json"),
      JSON.stringify({
        [key]: {
          root,
          context: "oma",
          port,
          pid: process.pid,
          startedAt: new Date().toISOString(),
          runtimeRevision: "old",
          clients: [],
          idleSince: new Date().toISOString(),
        },
      }),
    );
    const stopped: number[] = [];
    let spawnedPort: number | undefined;
    const windowsTable = `${process.pid} 1 serena start-mcp-server --transport streamable-http --host 127.0.0.1 --port ${port} --project ${root} --context oma`;

    const handle = await ensureSerenaDaemon({
      root,
      context: "oma",
      runtimeRevision: "new",
      listDaemons: () => parseWindowsDaemons(windowsTable),
      stopDaemon: async (pid) => {
        stopped.push(pid);
      },
      spawnDaemon: (p) => {
        spawnedPort = p;
        return process.pid;
      },
      probe: async (p) => p === spawnedPort,
      pollIntervalMs: 10,
      timeoutMs: 5_000,
    });

    expect(stopped).toEqual([process.pid]);
    expect(handle).toMatchObject({ port, started: true });
    expect(readRegistry()[key]?.runtimeRevision).toBe("new");
  });
});

describe("reclaimIdleDaemons — daemons missing from the registry", () => {
  const running = (pid: number, port: number, root = "/proj") => ({
    pid,
    port,
    root,
    context: "ide",
  });

  it("adopts a live unregistered daemon so later sessions reuse it", async () => {
    const key = daemonKey("/proj", "ide");
    const kills: number[] = [];

    reclaimIdleDaemons(
      Date.now(),
      (pid) => kills.push(pid),
      () => [running(process.pid, 12389)],
    );

    const record = readRegistry()[key];
    expect(record?.pid).toBe(process.pid);
    expect(record?.port).toBe(12389);
    expect(record?.clients).toEqual([]);
    expect(record?.idleSince).toBeDefined();
    expect(kills).toEqual([]);

    // The next session finds it instead of spawning yet another daemon.
    const spawnDaemon = vi.fn(() => process.pid);
    const handle = await ensureSerenaDaemon({
      root: "/proj",
      context: "ide",
      timeoutMs: 5_000,
      spawnDaemon,
      probe: async (port: number) => port === 12389,
      listDaemons: () => [running(process.pid, 12389)],
    });
    expect(handle?.port).toBe(12389);
    expect(handle?.started).toBe(false);
    expect(spawnDaemon).not.toHaveBeenCalled();
    expect(readRegistry()[key]?.clients).toEqual([process.pid]);
  });

  it("reclaims an adopted daemon nobody comes back for", () => {
    const key = daemonKey("/proj", "ide");
    const now = Date.now();
    const kills: number[] = [];
    const scan = () => [running(process.pid, 12389)];

    reclaimIdleDaemons(now, (pid) => kills.push(pid), scan);
    const reclaimed = reclaimIdleDaemons(
      now + DAEMON_IDLE_GRACE_MS + 1,
      (pid) => kills.push(pid),
      scan,
    );

    expect(reclaimed).toEqual([]);
    expect(kills).toEqual([process.pid]);
    expect(readRegistry()[key]?.stoppingAt).toBeDefined();
  });

  it("parks a duplicate beside the registered daemon and ages it out", async () => {
    const fleet = fakeFleet();
    const first = await ensureSerenaDaemon({
      root: "/proj",
      context: "ide",
      timeoutMs: 5_000,
      ...fleet,
    });
    expect(first?.started).toBe(true);
    const key = daemonKey("/proj", "ide");
    const now = Date.now();
    const kills: number[] = [];
    // A second live daemon for the same project, on the next port. process.ppid
    // stands in for its pid: it must read as alive.
    const scan = () => [running(process.ppid, (first?.port ?? 0) + 1)];

    reclaimIdleDaemons(now, (pid) => kills.push(pid), scan);

    // The registered daemon is untouched and still what sessions resolve to.
    expect(readRegistry()[key]?.pid).toBe(process.pid);
    expect(readRegistry()[key]?.clients).toEqual([process.pid]);
    const parked = Object.values(readRegistry()).find(
      (r) => r.pid === process.ppid,
    );
    expect(parked?.idleSince).toBeDefined();

    const reclaimed = reclaimIdleDaemons(
      now + DAEMON_IDLE_GRACE_MS + 1,
      (pid) => kills.push(pid),
      scan,
    );
    expect(reclaimed).toEqual([]);
    expect(kills).toEqual([process.ppid]);
    expect(readRegistry()[key]?.pid).toBe(process.pid);
    expect(
      Object.values(readRegistry()).find(
        (record) => record.pid === process.ppid,
      )?.stoppingAt,
    ).toBeDefined();
  });

  it("does not re-adopt a daemon that is already registered", async () => {
    const fleet = fakeFleet();
    const first = await ensureSerenaDaemon({
      root: "/proj",
      context: "ide",
      timeoutMs: 5_000,
      ...fleet,
    });
    expect(first?.started).toBe(true);

    reclaimIdleDaemons(
      Date.now(),
      () => {},
      () => [running(process.pid, first?.port ?? 0)],
    );

    expect(Object.keys(readRegistry())).toEqual([daemonKey("/proj", "ide")]);
  });
});

describe("reclaimIdleDaemons — daemon logs", () => {
  const logFile = (port: number) =>
    join(omaStateDir(), `serena-daemon-${port}.log`);
  const age = (file: string, ms: number) => {
    const then = new Date(Date.now() - ms);
    utimesSync(file, then, then);
  };

  beforeEach(() => {
    mkdirSync(omaStateDir(), { recursive: true });
  });

  it("deletes logs no daemon owns once they are past the grace period", () => {
    writeFileSync(logFile(12341), "old run\n");
    age(logFile(12341), DAEMON_IDLE_GRACE_MS + 60_000);
    writeFileSync(logFile(12342), "starting\n");

    reclaimIdleDaemons(
      Date.now(),
      () => {},
      () => [],
    );

    expect(existsSync(logFile(12341))).toBe(false);
    // Fresh: may be a daemon still starting, before it is registered.
    expect(existsSync(logFile(12342))).toBe(true);
  });

  it("keeps a live daemon's log and empties it past the size cap", () => {
    const scan = () => [
      { pid: process.pid, port: 12389, root: "/proj", context: "ide" },
      { pid: process.pid, port: 12390, root: "/other", context: "ide" },
    ];
    writeFileSync(logFile(12389), Buffer.alloc(DAEMON_LOG_MAX_BYTES + 1));
    writeFileSync(logFile(12390), "small\n");
    age(logFile(12389), DAEMON_IDLE_GRACE_MS * 10);
    age(logFile(12390), DAEMON_IDLE_GRACE_MS * 10);

    reclaimIdleDaemons(Date.now(), () => {}, scan);

    expect(statSync(logFile(12389)).size).toBe(0);
    expect(readFileSync(logFile(12390), "utf8")).toBe("small\n");
  });

  it("leaves unrelated files in the state directory alone", () => {
    const other = join(omaStateDir(), "vault-index.json");
    writeFileSync(other, "{}");
    age(other, DAEMON_IDLE_GRACE_MS * 10);

    reclaimIdleDaemons(
      Date.now(),
      () => {},
      () => [],
    );

    expect(existsSync(other)).toBe(true);
  });
});

describe("runSerenaDaemonGcWatch", () => {
  it("sweeps periodically until no live daemons remain and cleans up its PID file", async () => {
    let remainingChecks = 2;
    const reclaim = vi.fn(() => []);
    const sleep = vi.fn(async () => {});

    const sweeps = await runSerenaDaemonGcWatch({
      intervalMs: 100,
      reclaim,
      hasLiveDaemons: () => {
        remainingChecks--;
        return remainingChecks > 0;
      },
      sleep,
    });

    expect(sweeps).toBe(2);
    expect(reclaim).toHaveBeenCalledTimes(2);
    expect(sleep).toHaveBeenCalledExactlyOnceWith(100);
    expect(existsSync(daemonGcWatcherPidPath())).toBe(false);
    expect(isDaemonGcWatcherRunning()).toBe(false);
  });

  it("exits immediately when another live watcher already holds the PID file", async () => {
    mkdirSync(omaStateDir(), { recursive: true });
    writeFileSync(daemonGcWatcherPidPath(), `${process.ppid}\n`);
    const reclaim = vi.fn(() => []);

    const sweeps = await runSerenaDaemonGcWatch({
      reclaim,
      hasLiveDaemons: () => true,
    });

    expect(sweeps).toBe(0);
    expect(reclaim).not.toHaveBeenCalled();
    expect(isDaemonGcWatcherRunning()).toBe(true);
  });
});

/**
 * Why a start failed has to survive the daemon log, which the sweep deletes
 * ten minutes after the daemon is gone.
 */
describe("ensureSerenaDaemon failure records", () => {
  const fleet = () => ({
    root: work,
    context: "oma",
    probe: async () => false,
    listDaemons: noDaemons,
    pollIntervalMs: 5,
  });

  it("keeps the log tail when the daemon dies during startup", async () => {
    const port = preferredPort(daemonKey(work, "oma"));
    mkdirSync(omaStateDir(), { recursive: true });
    writeFileSync(
      daemonLogPath(port),
      "ModuleNotFoundError: No module named 'serena'\n",
    );

    const handle = await ensureSerenaDaemon({
      ...fleet(),
      spawnDaemon: () => 2 ** 30, // a pid that is not running
    });

    expect(handle).toBeNull();
    const failure = readLastDaemonFailure();
    expect(failure).toMatchObject({
      root: work,
      reason: "died_during_startup",
      port,
      pid: 2 ** 30,
      logPath: daemonLogPath(port),
    });
    expect(failure?.logTail).toEqual([
      "ModuleNotFoundError: No module named 'serena'",
    ]);
  });

  it("records a spawn that produced no process", async () => {
    const handle = await ensureSerenaDaemon({
      ...fleet(),
      spawnDaemon: () => null,
    });

    expect(handle).toBeNull();
    expect(readLastDaemonFailure()).toMatchObject({
      root: work,
      reason: "spawn_failed",
    });
  });

  it("records a daemon that never answers before the deadline", async () => {
    const handle = await ensureSerenaDaemon({
      ...fleet(),
      timeoutMs: 30,
      spawnDaemon: () => process.pid, // alive, but the port never answers
    });

    expect(handle).toBeNull();
    expect(readLastDaemonFailure()).toMatchObject({
      root: work,
      reason: "startup_timeout",
      pid: process.pid,
    });
  });
});
