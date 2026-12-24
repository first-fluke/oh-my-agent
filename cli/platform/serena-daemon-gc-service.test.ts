import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  utimesSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  daemonGcServicePath,
  ensureSerenaDaemonGcService,
  ensureSerenaDaemonGcWatcher,
  removeSerenaDaemonGcService,
  renderDaemonGcLaunchdPlist,
  renderDaemonGcSystemdService,
  renderDaemonGcSystemdTimer,
  renderDaemonGcWindowsTaskXml,
} from "./serena-daemon-gc-service.js";

describe("Serena daemon cleanup schedule", () => {
  let homeDir: string;

  beforeEach(() => {
    homeDir = mkdtempSync(join(tmpdir(), "oma-serena-gc-"));
    vi.stubEnv("OMA_HOME", "/storage/oma");
    vi.stubEnv("OMA_STATE_HOME", undefined);
  });

  afterEach(() => {
    rmSync(homeDir, { recursive: true, force: true });
    vi.unstubAllEnvs();
  });

  const invocation = ["/opt/node/bin/node", "/opt/oma/bin/cli.js"];
  // omaHome() resolves OMA_HOME, so on Windows "/storage/oma" gains a drive.
  const home = resolve("/storage/oma");

  it("runs independently of the optional LSP reaper on macOS", () => {
    const plist = renderDaemonGcLaunchdPlist(homeDir, invocation);
    expect(plist).toContain("dev.oma.serena-daemon-gc");
    expect(plist).toContain("<string>daemon</string><string>gc</string>");
    expect(plist).toContain("<key>StartInterval</key><integer>300</integer>");
    expect(plist).not.toContain("<key>KeepAlive</key>");
    expect(plist).not.toContain("serena reap");
  });

  // A service PATH has no version-manager shims, so `/usr/bin/env oma` could
  // run a stale global oma instead of the one that installed the timer.
  it("pins the oma that installed it instead of resolving oma on PATH", () => {
    const plist = renderDaemonGcLaunchdPlist(homeDir, invocation);
    expect(plist).toContain(
      `<array><string>/opt/node/bin/node</string><string>/opt/oma/bin/cli.js</string><string>--oma-home</string><string>${home}</string><string>serena</string><string>daemon</string><string>gc</string><string>--quiet</string></array>`,
    );
    expect(plist).not.toContain("/usr/bin/env");
    expect(plist).toContain("<string>/opt/node/bin:");
    expect(renderDaemonGcLaunchdPlist(homeDir, ["/a&b/node", "/x"])).toContain(
      "<string>/a&amp;b/node</string>",
    );
  });

  it("uses the same pinned cleanup command on Linux and Windows", () => {
    expect(renderDaemonGcSystemdTimer()).toContain("OnUnitActiveSec=300s");
    expect(renderDaemonGcSystemdService(homeDir, invocation)).toContain(
      `ExecStart="/opt/node/bin/node" "/opt/oma/bin/cli.js" "--oma-home" ${JSON.stringify(home)} "serena" "daemon" "gc" "--quiet"`,
    );
    const xml = renderDaemonGcWindowsTaskXml([
      "C:\\node.exe",
      "C:\\oma\\cli.js",
    ]);
    // conhost.exe --headless: no terminal window on the desktop every 5 minutes.
    expect(xml).toContain("<Command>conhost.exe</Command>");
    expect(xml).toContain(
      `<Arguments>--headless &quot;C:\\node.exe&quot; &quot;C:\\oma\\cli.js&quot; --oma-home ${home} serena daemon gc --quiet</Arguments>`,
    );
  });

  it("runs the Windows task through the stable oma shim, with no node path", () => {
    const xml = renderDaemonGcWindowsTaskXml([
      "C:\\Users\\u\\AppData\\Roaming\\npm\\oma.cmd",
    ]);
    expect(xml).toContain(
      "<Arguments>--headless &quot;C:\\Users\\u\\AppData\\Roaming\\npm\\oma.cmd&quot; ",
    );
    expect(xml).toContain("serena daemon gc --quiet</Arguments>");
    expect(xml).not.toContain("node.exe");
  });

  it("falls back to a PATH lookup when the entry script is unknown", () => {
    expect(renderDaemonGcSystemdService(homeDir, ["oma"])).toContain(
      `ExecStart=/usr/bin/env "oma" "--oma-home" ${JSON.stringify(home)} "serena" "daemon" "gc" "--quiet"`,
    );
  });

  it("pins an explicit profile override before the cleanup command", () => {
    vi.stubEnv("OMA_STATE_HOME", "/storage/profiles");
    expect(renderDaemonGcSystemdService(homeDir, invocation)).toContain(
      '"--oma-state-home" "/storage/profiles" "serena"',
    );
  });

  it("replaces an active timer that runs a different oma", () => {
    const path = daemonGcServicePath(homeDir, "darwin") ?? "";
    mkdirSync(join(homeDir, "Library", "LaunchAgents"), { recursive: true });
    writeFileSync(
      path,
      renderDaemonGcLaunchdPlist(homeDir, ["/old/node", "/old/cli.js"]),
    );
    const runner = vi.fn(() => true);

    expect(
      ensureSerenaDaemonGcService({
        homeDir,
        platform: "darwin",
        runner,
        invocation,
      }),
    ).toBe(true);
    const calls = runner.mock.calls.map((call) => (call as string[][])[1]?.[0]);
    expect(calls.indexOf("bootout")).toBeGreaterThan(-1);
    expect(calls.indexOf("bootout")).toBeLessThan(calls.indexOf("bootstrap"));
    expect(readFileSync(path, "utf8")).toBe(
      renderDaemonGcLaunchdPlist(homeDir, invocation),
    );
  });

  it("leaves a current, active timer alone", () => {
    const runner = vi.fn(() => true);
    const options = {
      homeDir,
      platform: "darwin" as const,
      runner,
      invocation,
    };
    expect(ensureSerenaDaemonGcService(options)).toBe(true);
    runner.mockClear();
    expect(ensureSerenaDaemonGcService(options)).toBe(true);
    expect(runner).toHaveBeenCalledTimes(1);
    expect(runner).toHaveBeenCalledWith(
      "launchctl",
      expect.arrayContaining(["print"]),
    );
  });

  it("installs once and leaves the timer for future idle periods", () => {
    const runner = vi.fn(() => true);
    const options = { homeDir, platform: "darwin" as const, runner };
    expect(ensureSerenaDaemonGcService(options)).toBe(true);
    expect(ensureSerenaDaemonGcService(options)).toBe(true);
    expect(runner).toHaveBeenCalledTimes(3);
    expect(runner).toHaveBeenCalledWith(
      "launchctl",
      expect.arrayContaining(["bootstrap"]),
    );
    expect(existsSync(daemonGcServicePath(homeDir, "darwin") ?? "")).toBe(true);
  });

  it("removes a failed install so the next bridge can retry", () => {
    const path = daemonGcServicePath(homeDir, "darwin") ?? "";
    const options = {
      homeDir,
      platform: "darwin" as const,
      runner: () => false,
    };
    expect(ensureSerenaDaemonGcService(options)).toBe(false);
    expect(existsSync(path)).toBe(false);
    expect(existsSync(`${path}.lock`)).toBe(false);
  });

  it("recovers a lock left by a bridge that died during installation", () => {
    const path = daemonGcServicePath(homeDir, "darwin") ?? "";
    mkdirSync(join(homeDir, "Library", "LaunchAgents"), { recursive: true });
    writeFileSync(`${path}.lock`, "");
    const old = new Date(Date.now() - 61_000);
    utimesSync(`${path}.lock`, old, old);

    expect(
      ensureSerenaDaemonGcService({
        homeDir,
        platform: "darwin",
        runner: () => true,
      }),
    ).toBe(true);
    expect(existsSync(`${path}.lock`)).toBe(false);
  });

  it("reinstalls a service file left before activation", () => {
    const path = daemonGcServicePath(homeDir, "darwin") ?? "";
    mkdirSync(join(homeDir, "Library", "LaunchAgents"), { recursive: true });
    writeFileSync(path, "incomplete plist");
    const runner = vi.fn(
      (_bin: string, args: string[]) => !args.includes("print"),
    );

    expect(
      ensureSerenaDaemonGcService({ homeDir, platform: "darwin", runner }),
    ).toBe(true);
    expect(runner).toHaveBeenCalledWith(
      "launchctl",
      expect.arrayContaining(["bootstrap"]),
    );
    expect(existsSync(path)).toBe(true);
  });

  it("rolls back launchd when bootstrap succeeds but enable fails", () => {
    const runner = vi.fn(
      (_bin: string, args: string[]) => !args.includes("enable"),
    );
    const path = daemonGcServicePath(homeDir, "darwin") ?? "";

    expect(
      ensureSerenaDaemonGcService({ homeDir, platform: "darwin", runner }),
    ).toBe(false);
    expect(runner).toHaveBeenCalledWith(
      "launchctl",
      expect.arrayContaining(["bootout"]),
    );
    expect(existsSync(path)).toBe(false);
  });

  it("does not leave a service file when the activation runner throws", () => {
    const path = daemonGcServicePath(homeDir, "darwin") ?? "";
    expect(
      ensureSerenaDaemonGcService({
        homeDir,
        platform: "darwin",
        runner: () => {
          throw new Error("launchctl unavailable");
        },
      }),
    ).toBe(false);
    expect(existsSync(path)).toBe(false);
    expect(existsSync(`${path}.lock`)).toBe(false);
  });

  it("installs a Linux user timer and companion service", () => {
    const runner = vi.fn(() => true);
    expect(
      ensureSerenaDaemonGcService({ homeDir, platform: "linux", runner }),
    ).toBe(true);
    const timer = daemonGcServicePath(homeDir, "linux") ?? "";
    expect(existsSync(timer)).toBe(true);
    expect(existsSync(timer.replace(/\.timer$/, ".service"))).toBe(true);
    expect(runner).toHaveBeenCalledWith("systemctl", [
      "--user",
      "enable",
      "--now",
      "oma-serena-daemon-gc.timer",
    ]);
  });

  it("writes Windows Task Scheduler XML as UTF-16LE with BOM and falls back to /sc minute when XML import fails", () => {
    const runner = vi.fn(
      (_bin: string, args: string[]) =>
        args.includes("/sc") && args.includes("minute"),
    );

    expect(
      ensureSerenaDaemonGcService({
        homeDir,
        platform: "win32",
        runner,
        invocation: ["C:\\node.exe", "C:\\oma\\cli.js"],
      }),
    ).toBe(true);

    const xmlPath = daemonGcServicePath(homeDir, "win32") ?? "";
    const raw = readFileSync(xmlPath);
    expect(raw[0]).toBe(0xff);
    expect(raw[1]).toBe(0xfe);
    const decoded = raw.subarray(2).toString("utf16le");
    expect(decoded).toContain('<?xml version="1.0" encoding="UTF-16"?>');
    expect(decoded).toContain(
      "<DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>",
    );
    expect(runner).toHaveBeenCalledWith(
      "schtasks",
      expect.arrayContaining(["/create", "/xml", xmlPath, "/f"]),
    );
    expect(runner).toHaveBeenCalledWith(
      "schtasks",
      expect.arrayContaining(["/create", "/sc", "minute", "/mo", "5", "/f"]),
    );
    const simple = runner.mock.calls.find(([, args]) => args.includes("/tr"));
    expect(simple?.[1][simple[1].indexOf("/tr") + 1]).toMatch(
      /^conhost\.exe --headless C:\\node\.exe C:\\oma\\cli\.js /,
    );
  });

  it("spawns a detached fallback GC watcher only when none is already running", () => {
    const spawnWatcher = vi.fn(() => true);

    expect(
      ensureSerenaDaemonGcWatcher({
        homeDir,
        invocation,
        isRunning: () => false,
        spawnWatcher,
      }),
    ).toBe(true);
    expect(spawnWatcher).toHaveBeenCalledWith("/opt/node/bin/node", [
      "/opt/oma/bin/cli.js",
      "--oma-home",
      home,
      "serena",
      "daemon",
      "gc",
      "--quiet",
      "--watch",
    ]);

    spawnWatcher.mockClear();
    expect(
      ensureSerenaDaemonGcWatcher({
        homeDir,
        invocation,
        isRunning: () => true,
        spawnWatcher,
      }),
    ).toBe(true);
    expect(spawnWatcher).not.toHaveBeenCalled();
  });

  it.each([
    ["darwin", "launchctl", "bootout"],
    ["linux", "systemctl", "disable"],
    ["win32", "schtasks", "/delete"],
  ] as const)("removes the timer on %s", (platform, bin, action) => {
    const path = daemonGcServicePath(homeDir, platform) ?? "";
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, "timer");
    const runner = vi.fn(() => true);

    expect(removeSerenaDaemonGcService({ homeDir, platform, runner })).toBe(
      true,
    );
    expect(runner).toHaveBeenCalledWith(bin, expect.arrayContaining([action]));
    expect(existsSync(path)).toBe(false);
    expect(removeSerenaDaemonGcService({ homeDir, platform, runner })).toBe(
      false,
    );
  });

  it("deletes the file before launchctl ends the job, which can be the caller", () => {
    const path = daemonGcServicePath(homeDir, "darwin") ?? "";
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, "timer");
    const isGone = vi.fn(() => !existsSync(path));

    removeSerenaDaemonGcService({
      homeDir,
      platform: "darwin",
      runner: isGone,
    });

    expect(isGone).toHaveReturnedWith(true);
  });
});
