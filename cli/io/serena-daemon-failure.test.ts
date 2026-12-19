/**
 * The last-failure record the bridge and `oma doctor` read.
 *
 * The daemon log is deleted by the cleanup sweep ten minutes after the daemon
 * is gone, so the tail has to survive in state. These tests use the real state
 * directory through the registry's test seam — no module mocks.
 */

import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  DAEMON_LOG_TAIL_LINES,
  daemonFailurePath,
  formatDaemonFailure,
  readLastDaemonFailure,
  readLogTail,
  recordDaemonFailure,
} from "./serena-daemon/failure.js";
import {
  _setOmaStateDirForTests,
  daemonLogPath,
  omaStateDir,
} from "./serena-daemon/registry.js";

let home: string;

beforeEach(() => {
  home = mkdtempSync(join(tmpdir(), "oma-daemon-failure-"));
  _setOmaStateDirForTests(join(home, ".config", "oma"));
});

afterEach(() => {
  _setOmaStateDirForTests(null);
  rmSync(home, { recursive: true, force: true });
});

function writeDaemonLog(port: number, lines: string[]): string {
  const path = daemonLogPath(port);
  mkdirSync(omaStateDir(), { recursive: true });
  writeFileSync(path, `${lines.join("\n")}\n`);
  return path;
}

describe("readLogTail", () => {
  it("keeps the last non-empty lines", () => {
    const path = writeDaemonLog(12341, ["one", "", "two", "   ", "three"]);
    expect(readLogTail(path, 2)).toEqual(["two", "three"]);
  });

  it("returns nothing for a log that cannot be read", () => {
    expect(readLogTail(join(home, "missing.log"))).toEqual([]);
  });
});

describe("recordDaemonFailure", () => {
  it("keeps the log tail so the reason outlives the log file", () => {
    const logPath = writeDaemonLog(12341, [
      "Traceback (most recent call last):",
      "ModuleNotFoundError: No module named 'serena'",
    ]);

    const failure = recordDaemonFailure({
      root: "/proj",
      reason: "died_during_startup",
      port: 12341,
      pid: 4242,
    });

    expect(failure).toMatchObject({
      root: "/proj",
      reason: "died_during_startup",
      port: 12341,
      pid: 4242,
      logPath,
      logTail: [
        "Traceback (most recent call last):",
        "ModuleNotFoundError: No module named 'serena'",
      ],
    });

    // The sweep deletes the log; the recorded tail is what remains.
    rmSync(logPath, { force: true });
    expect(readLastDaemonFailure()?.logTail).toEqual([
      "Traceback (most recent call last):",
      "ModuleNotFoundError: No module named 'serena'",
    ]);
  });

  it("caps the tail at the kept line count", () => {
    const lines = Array.from(
      { length: DAEMON_LOG_TAIL_LINES + 10 },
      (_, index) => `line ${index}`,
    );
    writeDaemonLog(12342, lines);

    const failure = recordDaemonFailure({
      root: "/proj",
      reason: "startup_timeout",
      port: 12342,
    });

    expect(failure.logTail).toHaveLength(DAEMON_LOG_TAIL_LINES);
    expect(failure.logTail.at(-1)).toBe(`line ${lines.length - 1}`);
  });

  it("records a failure with no log to read", () => {
    const failure = recordDaemonFailure({
      root: "/proj",
      reason: "no_free_port",
    });

    expect(failure.logPath).toBeUndefined();
    expect(failure.logTail).toEqual([]);
    expect(readLastDaemonFailure()).toMatchObject({
      reason: "no_free_port",
      logTail: [],
    });
  });

  it("writes the record where doctor reads it", () => {
    recordDaemonFailure({ root: "/proj", reason: "spawn_failed", port: 12343 });
    const written = JSON.parse(readFileSync(daemonFailurePath(), "utf-8"));
    expect(written.reason).toBe("spawn_failed");
  });
});

describe("readLastDaemonFailure", () => {
  it("returns null when nothing was ever recorded", () => {
    expect(readLastDaemonFailure()).toBeNull();
  });

  it("returns null for an unreadable record", () => {
    mkdirSync(omaStateDir(), { recursive: true });
    writeFileSync(daemonFailurePath(), "not json");
    expect(readLastDaemonFailure()).toBeNull();
  });

  it("returns null for a record missing its identity", () => {
    mkdirSync(omaStateDir(), { recursive: true });
    writeFileSync(daemonFailurePath(), JSON.stringify({ reason: "x" }));
    expect(readLastDaemonFailure()).toBeNull();
  });
});

describe("formatDaemonFailure", () => {
  it("names the log and shows its last lines", () => {
    const logPath = writeDaemonLog(12344, ["boot failed"]);
    const lines = formatDaemonFailure(
      recordDaemonFailure({
        root: "/proj",
        reason: "died_during_startup",
        port: 12344,
      }),
    );

    expect(lines[0]).toContain("died_during_startup");
    expect(lines[0]).toContain("/proj");
    expect(lines).toContain(`Daemon log: ${logPath}`);
    expect(lines.at(-1)).toBe("  boot failed");
  });

  it("says so when there is no log", () => {
    const lines = formatDaemonFailure(
      recordDaemonFailure({ root: "/proj", reason: "no_free_port" }),
    );
    expect(lines.join("\n")).toContain("No daemon log was written");
  });

  it("says so when the log was empty", () => {
    writeDaemonLog(12345, []);
    const lines = formatDaemonFailure(
      recordDaemonFailure({
        root: "/proj",
        reason: "spawn_failed",
        port: 12345,
      }),
    );
    expect(lines.join("\n")).toContain("empty or could not be read");
  });
});
