import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  utimesSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
// No module mocks here on purpose: the state dir has a direct test seam, and
// mocking node:os routed the import graph through the mock pipeline — the
// sibling daemon test's forks worker intermittently wedged during collection.
import { recordDaemonFailure } from "../../io/serena-daemon/failure.js";
import {
  _setOmaStateDirForTests,
  DAEMON_IDLE_GRACE_MS,
  daemonKey,
} from "../../io/serena-daemon.js";
import { collectSerenaDaemonCheck } from "./serena-daemons.js";

let home: string;

function writeRegistry(
  records: Record<string, unknown>,
  dir = join(home, ".config", "oma"),
): string {
  mkdirSync(dir, { recursive: true });
  const path = join(dir, "serena-daemons.json");
  writeFileSync(path, JSON.stringify(records));
  return path;
}

function liveRegistration(root: string, port: number) {
  return {
    root,
    context: "oma",
    port,
    pid: process.pid,
    startedAt: new Date().toISOString(),
    clients: [process.pid],
  };
}

beforeEach(() => {
  home = mkdtempSync(join(tmpdir(), "oma-doctor-daemons-"));
  _setOmaStateDirForTests(join(home, ".config", "oma"));
});

afterEach(() => {
  _setOmaStateDirForTests(null);
  rmSync(home, { recursive: true, force: true });
});

describe("collectSerenaDaemonCheck", () => {
  it("reports an empty fleet without issues", () => {
    const check = collectSerenaDaemonCheck();
    expect(check.daemons).toEqual([]);
    expect(check.issues).toEqual([]);
  });

  it("summarizes a live daemon with an attached client", () => {
    writeRegistry({
      [daemonKey("/proj", "ide")]: {
        root: "/proj",
        context: "ide",
        port: 12350,
        pid: process.pid, // alive
        startedAt: "2026-01-01T00:00:00.000Z",
        clients: [process.pid],
      },
    });

    const check = collectSerenaDaemonCheck();
    expect(check.daemons).toHaveLength(1);
    expect(check.daemons[0]).toMatchObject({
      root: "/proj",
      port: 12350,
      liveClients: 1,
      pendingReclaim: false,
    });
    expect(check.issues).toEqual([]);
  });

  it("prunes a registration whose daemon process is dead", () => {
    writeRegistry({
      [daemonKey("/gone", "ide")]: {
        root: "/gone",
        context: "ide",
        port: 12351,
        pid: 2 ** 30, // not running
        startedAt: "2026-01-01T00:00:00.000Z",
      },
    });

    const check = collectSerenaDaemonCheck();
    expect(check.daemons).toEqual([]);
    expect(check.prunedCount).toBe(1);
  });

  it("flags a daemon idle past the grace as pending reclaim", () => {
    const now = Date.now();
    writeRegistry({
      [daemonKey("/idle", "ide")]: {
        root: "/idle",
        context: "ide",
        port: 12352,
        pid: process.pid,
        startedAt: "2026-01-01T00:00:00.000Z",
        clients: [],
        idleSince: new Date(now - DAEMON_IDLE_GRACE_MS - 60_000).toISOString(),
      },
    });

    const check = collectSerenaDaemonCheck(now);
    expect(check.daemons[0]?.pendingReclaim).toBe(true);
    expect(check.issues).toHaveLength(1);
  });

  it("does not flag a daemon still inside the grace", () => {
    const now = Date.now();
    writeRegistry({
      [daemonKey("/fresh", "ide")]: {
        root: "/fresh",
        context: "ide",
        port: 12353,
        pid: process.pid,
        startedAt: "2026-01-01T00:00:00.000Z",
        clients: [],
        idleSince: new Date(now - 60_000).toISOString(),
      },
    });

    const check = collectSerenaDaemonCheck(now);
    expect(check.daemons[0]?.pendingReclaim).toBe(false);
    expect(check.issues).toEqual([]);
  });

  it("reports both active registries without changing their records or locks", () => {
    const legacy = join(home, ".config", "oma");
    const canonical = join(home, ".oma", "state", "serena");
    _setOmaStateDirForTests(canonical, legacy);
    const active = liveRegistration("/active", 12356);
    const legacyRecords = { legacy: active };
    const canonicalRecords = {
      canonical: liveRegistration("/new", 12357),
      dead: { ...active, pid: 2 ** 30, clients: [] },
    };
    const legacyPath = writeRegistry(legacyRecords, legacy);
    const canonicalPath = writeRegistry(canonicalRecords, canonical);
    const staleLock = join(canonical, "serena-daemons.lock");
    writeFileSync(staleLock, "");
    utimesSync(staleLock, new Date(0), new Date(0));

    const check = collectSerenaDaemonCheck();

    expect(check.prunedCount).toBe(0);
    expect(check.daemons).toMatchObject([
      { root: "/new", registry: "canonical", pidAlive: true, liveClients: 1 },
      { root: "/active", registry: "legacy", pidAlive: true, liveClients: 1 },
    ]);
    expect(check.registries).toMatchObject([
      {
        path: canonicalPath,
        status: "active",
        registeredDaemons: 2,
        liveDaemons: 1,
        lockHeld: false,
      },
      {
        path: legacyPath,
        status: "active",
        registeredDaemons: 1,
        liveDaemons: 1,
        lockHeld: false,
      },
    ]);
    expect(check.issues).toEqual([
      expect.stringContaining("oma home migrate --dry-run"),
    ]);
    expect(readFileSync(legacyPath, "utf8")).toBe(
      JSON.stringify(legacyRecords),
    );
    expect(readFileSync(canonicalPath, "utf8")).toBe(
      JSON.stringify(canonicalRecords),
    );
    expect(readFileSync(staleLock, "utf8")).toBe("");
  });

  it.each(["legacy", "canonical"] as const)(
    "reports the readable registry when the %s registry is unreadable",
    (location) => {
      const legacy = join(home, ".config", "oma");
      const canonical = join(home, ".oma", "state", "serena");
      _setOmaStateDirForTests(canonical, legacy);
      const readable = location === "legacy" ? canonical : legacy;
      const unreadable = location === "legacy" ? legacy : canonical;
      const good = { daemon: liveRegistration("/readable", 12358) };
      const goodPath = writeRegistry(good, readable);
      const badPath = writeRegistry({}, unreadable);
      writeFileSync(badPath, "invalid JSON");

      const check = collectSerenaDaemonCheck();

      expect(check.prunedCount).toBe(0);
      expect(check.daemons).toMatchObject([{ root: "/readable" }]);
      expect(check.registries).toEqual(
        expect.arrayContaining([
          expect.objectContaining({ path: goodPath, status: "active" }),
          expect.objectContaining({
            path: badPath,
            status: "unreadable",
            registeredDaemons: null,
          }),
        ]),
      );
      expect(check.issues).toEqual([expect.stringContaining(badPath)]);
      expect(readFileSync(goodPath, "utf8")).toBe(JSON.stringify(good));
      expect(readFileSync(badPath, "utf8")).toBe("invalid JSON");
    },
  );
});

describe("collectSerenaDaemonCheck last failure", () => {
  it("surfaces the last recorded start failure without counting it as an issue", () => {
    recordDaemonFailure({
      root: "/proj",
      reason: "died_during_startup",
      port: 12350,
    });

    const check = collectSerenaDaemonCheck();

    // Advisory: a failure that already happened must not make doctor red.
    expect(check.issues).toEqual([]);
    expect(check.lastFailure).toMatchObject({
      root: "/proj",
      reason: "died_during_startup",
      port: 12350,
      logTail: [],
    });
  });

  it("reports no failure when nothing was ever recorded", () => {
    expect(collectSerenaDaemonCheck().lastFailure).toBeNull();
  });
});
