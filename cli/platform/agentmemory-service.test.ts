import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  renderWindowsTaskXml,
  windowsTaskUserId,
} from "./agentmemory/service-files.js";
import {
  DEFAULT_AGENTMEMORY_PORT,
  getAgentMemoryServicePresence,
  hideAgentMemoryTaskWindow,
  installAgentMemoryService,
  parsePositivePort,
  uninstallAgentMemoryService,
} from "./agentmemory-service.js";

describe("windows task user scope", () => {
  it("derives DOMAIN\\user from the environment", () => {
    expect(windowsTaskUserId({ USERDOMAIN: "HOME", USERNAME: "remote" })).toBe(
      "HOME\\remote",
    );
    expect(windowsTaskUserId({ USERNAME: "remote" })).toBe("remote");
    expect(windowsTaskUserId({})).toBeUndefined();
  });

  it("scopes the logon trigger and principal to the user so a non-elevated shell can register it", () => {
    const xml = renderWindowsTaskXml({
      homeDir: "C:\\Users\\a&b",
      port: 3111,
      userId: "HOME\\a&b",
    });
    expect(xml).toMatch(
      /<LogonTrigger>\s*<Enabled>true<\/Enabled>\s*<UserId>HOME\\a&amp;b<\/UserId>\s*<\/LogonTrigger>/,
    );
    expect(xml).toMatch(
      /<Principal id="Author">\s*<UserId>HOME\\a&amp;b<\/UserId>/,
    );
  });
});

describe("agentmemory-service", () => {
  let homeDir: string;

  beforeEach(() => {
    homeDir = mkdtempSync(join(tmpdir(), "oma-am-service-"));
  });

  afterEach(() => {
    rmSync(homeDir, { recursive: true, force: true });
  });

  describe("parsePositivePort", () => {
    it("returns null for undefined and the number otherwise", () => {
      expect(parsePositivePort(undefined)).toBeNull();
      expect(parsePositivePort(3200)).toBe(3200);
      expect(parsePositivePort("3201")).toBe(3201);
    });

    it("rejects out-of-range or non-integer ports", () => {
      expect(() => parsePositivePort(0)).toThrow(/invalid AgentMemory port/);
      expect(() => parsePositivePort(70000)).toThrow(
        /invalid AgentMemory port/,
      );
      expect(() => parsePositivePort("nope")).toThrow(/invalid AgentMemory/);
    });
  });

  describe("getAgentMemoryServicePresence", () => {
    it("reports the launchd path on darwin and tracks installation", () => {
      const before = getAgentMemoryServicePresence({
        homeDir,
        platform: "darwin",
      });
      expect(before).toMatchObject({
        platform: "darwin",
        supported: true,
        installed: false,
      });
      expect(before.servicePath).toMatch(/dev\.oma\.agentmemory\.plist$/);

      installAgentMemoryService({
        homeDir,
        platform: "darwin",
        runner: () => ({ status: 0 }),
      });
      const after = getAgentMemoryServicePresence({
        homeDir,
        platform: "darwin",
      });
      expect(after.installed).toBe(true);
    });

    it("marks unsupported platforms", () => {
      expect(
        getAgentMemoryServicePresence({ homeDir, platform: "aix" }),
      ).toMatchObject({ supported: false, installed: false });
    });

    it("supports win32 via a scheduled-task xml path", () => {
      const presence = getAgentMemoryServicePresence({
        homeDir,
        platform: "win32",
      });
      expect(presence.supported).toBe(true);
      expect(presence.servicePath).toMatch(/oma-agentmemory\.task\.xml$/);
    });
  });

  describe("installAgentMemoryService", () => {
    function installWithManagerRuntime(platform: "darwin" | "linux") {
      const runtime = "/custom Node & tools/$manager/versions/26%1/bin";
      // Exercise backslash escaping even when the host uses POSIX paths.
      const executable = join(homeDir, ".bun\\bin", "agentmemory");
      const result = installAgentMemoryService({
        homeDir,
        platform,
        dryRun: true,
        executable,
        runtimePath: `${runtime}:/usr/bin:${runtime}`,
      });
      return { runtime, executable, content: result.content };
    }

    it("keeps the Node manager runtime directory in the darwin service environment", () => {
      const { runtime, executable, content } =
        installWithManagerRuntime("darwin");
      expect(content).toContain(`<string>${runtime.replaceAll("&", "&amp;")}:`);
      expect(content).toContain(`<string>${executable}</string>`);
      expect(content?.match(/versions\/26/g)).toHaveLength(1);
    });

    it("keeps the Node manager runtime directory in the linux service environment", () => {
      const { runtime, executable, content } =
        installWithManagerRuntime("linux");
      expect(content).toContain(
        `Environment="PATH=${runtime.replaceAll("%", "%%")}:`,
      );
      expect(content).toContain(
        `ExecStart="${executable.replaceAll("\\", "\\\\")}"`,
      );
      expect(content?.match(/versions\/26/g)).toHaveLength(1);
    });

    it("preserves Windows runtime PATH and executable as literal encoded PowerShell values", () => {
      const runtime = "C:\\Node tools\\$manager%NAME%&O'Brien\\bin";
      const executable =
        "C:\\Memory tools\\$agent%NAME%&O'Brien\\agentmemory.exe";
      const result = installAgentMemoryService({
        homeDir,
        platform: "win32",
        dryRun: true,
        port: 3520,
        executable,
        runtimePath: `${runtime};${runtime}`,
      });
      expect(result.content).toContain("<Command>conhost.exe</Command>");
      const encoded = result.content?.match(
        /<Arguments>--headless powershell\.exe -NoProfile -NonInteractive -EncodedCommand ([A-Za-z0-9+/=]+)/,
      )?.[1];
      expect(encoded).toBeDefined();
      const script = Buffer.from(encoded ?? "", "base64").toString("utf16le");
      const fallback = [
        join(homeDir, ".bun", "bin"),
        join(homeDir, ".local", "bin"),
      ].join(";");
      expect(script).toBe(
        `$env:PATH = 'C:\\Node tools\\$manager%NAME%&O''Brien\\bin;${fallback}'; $env:III_REST_PORT = '3520'; & 'C:\\Memory tools\\$agent%NAME%&O''Brien\\agentmemory.exe'; exit $LASTEXITCODE`,
      );
    });

    it("escapes executable dollar expansion separately from literal systemd PATH values", () => {
      const result = installAgentMemoryService({
        homeDir,
        platform: "linux",
        dryRun: true,
        executable: "/memory/$tool%1/agentmemory",
        runtimePath: "/node/$manager%1/bin",
      });
      expect(result.content).toContain(
        'ExecStart="/memory/$$tool%%1/agentmemory"',
      );
      expect(result.content).toContain(
        'Environment="PATH=/node/$manager%%1/bin:',
      );
    });

    it.each<{
      platform: "darwin" | "linux" | "win32";
      pinned: string;
      excluded: string[];
    }>([
      {
        platform: "darwin",
        pinned: "<string>/custom path/agent&amp;memory%1</string>",
        excluded: ["<string>/usr/bin/env</string>"],
      },
      {
        platform: "linux",
        pinned: 'ExecStart="/custom path/agent&memory%%1"',
        excluded: [],
      },
      {
        platform: "win32",
        pinned: "&amp;&amp; &quot;/custom path/agent&amp;memory%1&quot;",
        excluded: [],
      },
    ])(
      "pins the discovered executable in the $platform service",
      ({ platform, pinned, excluded }) => {
        const result = installAgentMemoryService({
          homeDir,
          platform,
          dryRun: true,
          executable: "/custom path/agent&memory%1",
        });
        expect(result.content).toContain(pinned);
        expect(
          excluded.filter((text) => result.content?.includes(text)),
        ).toEqual([]);
      },
    );

    it("renders a launchd plist with the requested port on dry run", () => {
      const result = installAgentMemoryService({
        homeDir,
        platform: "darwin",
        dryRun: true,
        port: 3456,
      });
      expect(result).toMatchObject({
        action: "install",
        platform: "darwin",
        supported: true,
        wroteFile: false,
        activated: false,
      });
      expect(result.content).toContain("<key>III_REST_PORT</key>");
      expect(result.content).toContain("3456");
      expect(result.content).toContain("dev.oma.agentmemory");
      // `agentmemory` ends once its engine runs: that is no reason to restart.
      expect(result.content).toMatch(
        /<key>KeepAlive<\/key>\s*<dict>\s*<key>SuccessfulExit<\/key>\s*<false\/>\s*<\/dict>/,
      );
      expect(result.content).toMatch(
        /<key>AbandonProcessGroup<\/key>\s*<true\/>/,
      );
      expect(result.content).toMatch(
        /<key>ThrottleInterval<\/key>\s*<integer>60<\/integer>/,
      );
      // Pins the cwd-relative ./data store to the config home (D: data home).
      expect(result.content).toContain("<key>WorkingDirectory</key>");
      expect(result.content).toMatch(
        /WorkingDirectory<\/key>\s*<string>.*\.agentmemory<\/string>/,
      );
      expect(result.commands).toEqual(
        expect.arrayContaining([
          expect.stringContaining("launchctl bootstrap"),
        ]),
      );
      // It would block for the whole `ThrottleInterval`.
      expect(result.commands.join("\n")).not.toContain("kickstart");
    });

    it("renders a systemd unit on linux with the default port", () => {
      const result = installAgentMemoryService({
        homeDir,
        platform: "linux",
        dryRun: true,
      });
      expect(result.content).toContain("[Service]");
      expect(result.content).toContain(
        `III_REST_PORT=${DEFAULT_AGENTMEMORY_PORT}`,
      );
      expect(result.content).toContain("Type=simple");
      expect(result.content).toContain("RemainAfterExit=yes");
      expect(result.content).toContain("RestartSec=60");
      expect(result.commands).toEqual([
        "systemctl --user daemon-reload",
        "systemctl --user enable oma-agentmemory.service",
        "systemctl --user restart oma-agentmemory.service",
      ]);
    });

    it("writes the file and runs activation commands when not a dry run", () => {
      const ran: string[] = [];
      const result = installAgentMemoryService({
        homeDir,
        platform: "darwin",
        runner(command) {
          ran.push([command.bin, ...command.args].join(" "));
          return { status: 0 };
        },
      });
      expect(result.wroteFile).toBe(true);
      expect(result.activated).toBe(true);
      expect(existsSync(result.servicePath ?? "")).toBe(true);
      expect(ran.some((line) => line.includes("launchctl bootstrap"))).toBe(
        true,
      );
    });

    it("reports activation failure when a required command fails", () => {
      const result = installAgentMemoryService({
        homeDir,
        platform: "linux",
        runner(command) {
          // daemon-reload succeeds, enable fails.
          if (command.args.includes("enable")) {
            return { status: 1, error: "boom" };
          }
          return { status: 0 };
        },
      });
      expect(result.wroteFile).toBe(true);
      expect(result.activated).toBe(false);
      expect(result.commandError).toBe("boom");
      expect(result.message).toContain("activation failed");
    });

    it("falls back to legacy launchctl load -w when bootstrap fails (EIO)", () => {
      const ran: string[] = [];
      const result = installAgentMemoryService({
        homeDir,
        platform: "darwin",
        runner(command) {
          ran.push([command.bin, ...command.args].join(" "));
          // Modern bootstrap fails with EIO; legacy `load -w` succeeds.
          if (command.args.includes("bootstrap")) {
            return { status: 5, error: "Input/output error" };
          }
          if (command.args.includes("load")) return { status: 0 };
          return { status: 0 };
        },
      });
      expect(result.activated).toBe(true);
      expect(result.message).toContain("activated");
      expect(ran.some((line) => line.includes("launchctl load -w"))).toBe(true);
      expect(result.commands.some((c) => c.includes("load -w"))).toBe(true);
    });

    it("stays failed when both bootstrap and legacy load fail", () => {
      const result = installAgentMemoryService({
        homeDir,
        platform: "darwin",
        runner(command) {
          if (command.args.includes("bootout")) return { status: 0 };
          return { status: 5, error: "Input/output error" };
        },
      });
      expect(result.activated).toBe(false);
      expect(result.message).toContain("activation failed");
    });

    it.each(["darwin", "linux", "win32"] as const)(
      "registers nothing for a home that is not the account's (%s)",
      (platform) => {
        // No runner: these calls would reach the real scheduler.
        const result = installAgentMemoryService({ homeDir, platform });

        expect(result).toMatchObject({
          wroteFile: false,
          activated: false,
          commands: [],
        });
        expect(result.message).toContain("not the home folder");
        expect(existsSync(result.servicePath ?? "")).toBe(false);
        expect(
          uninstallAgentMemoryService({ homeDir, platform }).message,
        ).toContain("nothing disabled");
      },
    );

    it("is a no-op on unsupported platforms", () => {
      const result = installAgentMemoryService({ homeDir, platform: "aix" });
      expect(result).toMatchObject({
        supported: false,
        wroteFile: false,
        activated: false,
      });
      expect(result.message).toContain("not supported");
    });

    it("renders a Windows Task Scheduler XML with cwd pin and port on dry run", () => {
      const result = installAgentMemoryService({
        homeDir,
        platform: "win32",
        dryRun: true,
        port: 3460,
      });
      expect(result).toMatchObject({ supported: true, wroteFile: false });
      expect(result.content).toContain("<WorkingDirectory>");
      expect(result.content).toContain(".agentmemory");
      expect(result.content).toContain("III_REST_PORT=3460");
      // IgnoreNew prevents the overlapping-engine race on Windows.
      expect(result.content).toContain("IgnoreNew");
      // schtasks only accepts a RestartOnFailure Interval of PT1M..P31D.
      const interval = result.content?.match(
        /<RestartOnFailure>\s*<Interval>(PT\d+[SM])<\/Interval>/,
      )?.[1];
      expect(interval).toBeDefined();
      const seconds =
        Number(interval?.slice(2, -1)) * (interval?.endsWith("M") ? 60 : 1);
      expect(seconds).toBeGreaterThanOrEqual(60);
      expect(result.content).not.toContain("PT10S");
      expect(result.commands).toEqual(
        expect.arrayContaining([
          expect.stringContaining(`schtasks /create /tn ${"OMA AgentMemory"}`),
          expect.stringContaining("schtasks /run /tn"),
        ]),
      );
    });

    it("writes the task xml and registers it via schtasks on win32", () => {
      const ran: string[] = [];
      const result = installAgentMemoryService({
        homeDir,
        platform: "win32",
        runner(command) {
          ran.push([command.bin, ...command.args].join(" "));
          return { status: 0 };
        },
      });
      expect(result.wroteFile).toBe(true);
      expect(result.activated).toBe(true);
      expect(existsSync(result.servicePath ?? "")).toBe(true);
      expect(ran.some((line) => line.includes("schtasks /create"))).toBe(true);
      expect(ran.some((line) => line.includes("schtasks /run"))).toBe(true);
    });
  });

  describe("uninstallAgentMemoryService", () => {
    it("removes the file and runs disable commands", () => {
      const installed = installAgentMemoryService({
        homeDir,
        platform: "darwin",
        runner: () => ({ status: 0 }),
      });
      expect(existsSync(installed.servicePath ?? "")).toBe(true);

      const ran: string[] = [];
      const result = uninstallAgentMemoryService({
        homeDir,
        platform: "darwin",
        runner(command) {
          ran.push([command.bin, ...command.args].join(" "));
          return { status: 0 };
        },
      });
      expect(result).toMatchObject({
        action: "uninstall",
        supported: true,
        removedFile: true,
      });
      expect(ran.some((line) => line.includes("launchctl disable"))).toBe(true);
      expect(existsSync(installed.servicePath ?? "")).toBe(false);
    });

    it("keeps optional command failures from blocking removal", () => {
      const servicePath = getAgentMemoryServicePresence({
        homeDir,
        platform: "linux",
      }).servicePath;
      const target = servicePath ?? join(homeDir, "svc");
      mkdirSync(dirname(target), { recursive: true });
      writeFileSync(target, "stub", "utf-8");

      const result = uninstallAgentMemoryService({
        homeDir,
        platform: "linux",
        runner(command) {
          // The disable command is optional; daemon-reload is required.
          if (command.args.includes("disable")) {
            return { status: 1, error: "already gone" };
          }
          return { status: 0 };
        },
      });
      expect(result.removedFile).toBe(true);
      expect(existsSync(servicePath ?? "")).toBe(false);
    });

    it("deletes the scheduled task and removes the xml on win32", () => {
      const installed = installAgentMemoryService({
        homeDir,
        platform: "win32",
        runner: () => ({ status: 0 }),
      });
      expect(existsSync(installed.servicePath ?? "")).toBe(true);

      const ran: string[] = [];
      const result = uninstallAgentMemoryService({
        homeDir,
        platform: "win32",
        runner(command) {
          ran.push([command.bin, ...command.args].join(" "));
          return { status: 0 };
        },
      });
      expect(result).toMatchObject({ supported: true, removedFile: true });
      expect(ran.some((line) => line.includes("schtasks /delete"))).toBe(true);
      expect(existsSync(installed.servicePath ?? "")).toBe(false);
    });
  });
});

describe("hideAgentMemoryTaskWindow", () => {
  let homeDir: string;
  let file: string;
  let calls: string[][];

  /** The definition as versions before the change wrote it. */
  const withWindow = (xml: string) =>
    xml.replace(
      /<Command>conhost\.exe<\/Command>(\s*)<Arguments>--headless (\S+) /,
      "<Command>$2</Command>$1<Arguments>",
    );
  const runner =
    ({ registered = "<Enabled>true</Enabled>", create = 0 } = {}) =>
    (args: string[]) => {
      calls.push(args);
      if (args[0] === "/query")
        return { status: registered ? 0 : 1, stdout: registered };
      return { status: create, stdout: "" };
    };

  beforeEach(() => {
    homeDir = mkdtempSync(join(tmpdir(), "oma-memory-window-"));
    file = join(homeDir, ".agentmemory", "oma-agentmemory.task.xml");
    mkdirSync(dirname(file));
    calls = [];
  });
  afterEach(() => rmSync(homeDir, { recursive: true, force: true }));

  it.each([
    ["cmd", { executable: "C:\\a & b\\agentmemory.cmd" }],
    ["powershell.exe", { runtimePath: "C:\\node" }],
  ])("wraps a %s task and never starts or ends it", (command, spec) => {
    const current = renderWindowsTaskXml({ homeDir, port: 3520, ...spec });
    const old = withWindow(current);
    expect(old).toContain(`<Command>${command}</Command>`);
    writeFileSync(file, old);

    expect(hideAgentMemoryTaskWindow({ homeDir, run: runner() })).toBe(file);
    expect(readFileSync(file, "utf8")).toBe(current);
    const name = ["/tn", "OMA AgentMemory"];
    expect(calls).toEqual([
      ["/query", ...name, "/xml"],
      ["/create", ...name, "/xml", file, "/f"],
    ]);

    calls = [];
    expect(
      hideAgentMemoryTaskWindow({ homeDir, run: runner() }),
    ).toBeUndefined();
    expect(calls).toEqual([]);
  });

  it.each([
    ["removed", { registered: "" }],
    ["switched off", { registered: "<Enabled>false</Enabled>" }],
    ["not accepted", { create: 1 }],
  ])("keeps the file when the task was %s", (_, state) => {
    const old = withWindow(renderWindowsTaskXml({ homeDir, port: 3111 }));
    writeFileSync(file, old);
    expect(
      hideAgentMemoryTaskWindow({ homeDir, run: runner(state) }),
    ).toBeUndefined();
    expect(readFileSync(file, "utf8")).toBe(old);
  });

  it("does nothing without an installed task", () => {
    expect(
      hideAgentMemoryTaskWindow({ homeDir, run: runner() }),
    ).toBeUndefined();
    expect(calls).toEqual([]);
  });
});
