/**
 * Doctor's read-only view of the idle-daemon cleanup schedule.
 *
 * Every input is injected: the check must never install a timer, touch a real
 * scheduler, or depend on the machine it runs on.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { daemonGcServicePath } from "../../platform/serena-daemon-gc-service.js";
import { collectSerenaDaemonCleanupCheck } from "./serena-daemon-cleanup.js";

let homeDir: string;

beforeEach(() => {
  homeDir = mkdtempSync(join(tmpdir(), "oma-cleanup-check-"));
});

afterEach(() => {
  rmSync(homeDir, { recursive: true, force: true });
});

function installTimerFile(platform: NodeJS.Platform): string {
  const path = daemonGcServicePath(homeDir, platform);
  if (!path) throw new Error("platform has no timer path");
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, "timer");
  return path;
}

describe("collectSerenaDaemonCleanupCheck", () => {
  it("reports nothing to fix while the timer is active", () => {
    const platform = "linux" as NodeJS.Platform;
    const servicePath = installTimerFile(platform);

    const check = collectSerenaDaemonCleanupCheck({
      homeDir,
      platform,
      serviceActive: () => true,
      watcherRunning: () => false,
    });

    expect(check).toMatchObject({
      scheduler: "systemd",
      servicePath,
      installed: true,
      active: true,
      watcherRunning: false,
      advisories: [],
    });
  });

  it("flags a missing timer with no watcher covering for it", () => {
    const check = collectSerenaDaemonCleanupCheck({
      homeDir,
      platform: "darwin" as NodeJS.Platform,
      serviceActive: () => false,
      watcherRunning: () => false,
    });

    expect(check.scheduler).toBe("launchd");
    expect(check.installed).toBe(false);
    expect(check.advisories).toHaveLength(1);
    expect(check.advisories[0]).toContain("No launchd timer definition");
    expect(check.advisories[0]).toContain("No cleanup watcher is running");
  });

  it("flags an installed timer the scheduler does not report as active", () => {
    const platform = "win32" as NodeJS.Platform;
    const servicePath = installTimerFile(platform);

    const check = collectSerenaDaemonCleanupCheck({
      homeDir,
      platform,
      serviceActive: () => false,
      watcherRunning: () => false,
    });

    expect(check.installed).toBe(true);
    expect(check.active).toBe(false);
    expect(check.advisories[0]).toContain("schtasks timer definition");
    expect(check.advisories[0]).toContain(servicePath);
  });

  it("names the watcher fallback when it is covering for an inactive timer", () => {
    const check = collectSerenaDaemonCleanupCheck({
      homeDir,
      platform: "linux" as NodeJS.Platform,
      serviceActive: () => false,
      watcherRunning: () => true,
    });

    expect(check.watcherRunning).toBe(true);
    expect(check.advisories[0]).toContain("cleanup watcher is covering");
    expect(check.advisories[0]).not.toContain("No cleanup watcher");
  });

  it("reports an unsupported platform without inventing a timer path", () => {
    const check = collectSerenaDaemonCleanupCheck({
      homeDir,
      platform: "aix" as NodeJS.Platform,
      serviceActive: () => false,
      watcherRunning: () => false,
    });

    expect(check.scheduler).toBe("unsupported");
    expect(check.servicePath).toBeUndefined();
    expect(check.advisories[0]).toContain("no supported scheduler");
  });

  it("treats a scheduler probe that throws as inactive", () => {
    const check = collectSerenaDaemonCleanupCheck({
      homeDir,
      platform: "linux" as NodeJS.Platform,
      serviceActive: () => {
        throw new Error("systemctl missing");
      },
      watcherRunning: () => false,
    });

    expect(check.active).toBe(false);
    expect(check.advisories).toHaveLength(1);
  });
});
