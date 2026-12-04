import {
  chmodSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { Command } from "commander";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { type ScheduleJob, writeManifest } from "../../io/schedule/manifest.js";
import { expectedScheduleCommand } from "../../io/schedule/port.js";
import { syncSchedules } from "../../io/schedule/sync.js";
import { registerSchedule } from "./command.js";

const fixture = vi.hoisted(() => ({
  home: "/unused-fixture-home",
  cron: "",
  registrations: [] as string[][],
}));
vi.mock("node:os", async (original) => ({
  ...(await original<typeof import("node:os")>()),
  homedir: () => fixture.home,
}));
vi.mock("node:child_process", () => ({
  execFileSync: vi.fn(
    (command: string, args: string[], options?: { input?: string }) => {
      if (command === "id") return "1\n";
      if (command === "crontab" && args[0] === "-l") return fixture.cron;
      if (command === "crontab" && args[0] === "-")
        fixture.cron = options?.input ?? "";
      if (command === "schtasks" && args[0] === "/Query")
        return '"TaskName","Next Run Time","Status"\n';
      fixture.registrations.push([command, ...args]);
      return "";
    },
  ),
  execSync: vi.fn(() => "fixture\n"),
  spawn: vi.fn(),
  spawnSync: vi.fn(),
}));

const hostPlatform = process.platform;
const platforms =
  hostPlatform === "win32"
    ? (["win32"] as const)
    : (["darwin", "linux", "freebsd"] as const);
let scratch: string;
let temporary: string;
let launcher: string;
let runtime: string;
let originalPlatform: NodeJS.Platform;
let originalExecPath: string;
let originalArgv: string[];

function executable(file: string): string {
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, "#!/bin/sh\nexit 0\n");
  chmodSync(file, 0o755);
  return file;
}

function job(
  id = "sch_fixture1",
  workspace = join(scratch, "project"),
): ScheduleJob {
  return {
    id,
    workspace,
    osJobLabel: `dev.oma.${id}`,
    cron: "0 9 * * *",
    agentId: "fixture",
    prompt: "fixture",
    promptPath: null,
    vendor: null,
    projectLabel: "fixture",
    recurring: true,
    maxAgeDays: 0,
    capturedEnvRef: null,
    createdAt: "2026-01-01T00:00:00.000Z",
    lastFiredAt: null,
    osBackend: "fixture",
  };
}

beforeEach(() => {
  originalPlatform = process.platform;
  originalExecPath = process.execPath;
  originalArgv = process.argv;
  scratch = mkdtempSync(join(process.cwd(), ".oma-schedule-persistence-"));
  temporary = mkdtempSync(join(tmpdir(), "oma-schedule-transient-"));
  fixture.home = join(scratch, "home");
  fixture.cron = "";
  fixture.registrations = [];
  runtime = executable(join(scratch, "bin", "bun"));
  launcher = executable(
    join(
      scratch,
      "installed",
      originalPlatform === "win32" ? "oma.cmd" : "oma",
    ),
  );
  Object.defineProperty(process, "execPath", { value: runtime });
  process.argv = [runtime, executable(join(temporary, "cli.ts"))];
  vi.stubEnv("HOME", fixture.home);
  vi.stubEnv("USERPROFILE", fixture.home);
  vi.stubEnv("OMA_HOME", join(fixture.home, ".oma"));
  vi.stubEnv("OMA_STATE_HOME", join(scratch, "state"));
  vi.stubEnv("PATH", dirname(launcher));
  vi.stubEnv("PATHEXT", ".CMD;.EXE");
});
afterEach(() => {
  process.argv = originalArgv;
  Object.defineProperty(process, "execPath", { value: originalExecPath });
  Object.defineProperty(process, "platform", { value: originalPlatform });
  vi.unstubAllEnvs();
  vi.restoreAllMocks();
  rmSync(scratch, { recursive: true, force: true });
  rmSync(temporary, { recursive: true, force: true });
});

async function explicitSync(): Promise<void> {
  const program = new Command();
  registerSchedule(program);
  await program.parseAsync(["schedule:sync"], { from: "user" });
}

function persisted(): string {
  const label = job().osJobLabel;
  const plist = join(fixture.home, "Library", "LaunchAgents", `${label}.plist`);
  const service = join(
    fixture.home,
    ".config",
    "systemd",
    "user",
    `${label}.service`,
  );
  return [
    fixture.cron,
    ...[plist, service]
      .filter(existsSync)
      .map((file) => readFileSync(file, "utf8")),
    fixture.registrations.map((args) => args.join(" ")).join("\n"),
  ].join("\n");
}

describe("schedule sync persistence through real scheduler adapters", () => {
  it.each(
    platforms.flatMap((platform) =>
      [
        ".bun/install/cache/.bunx-1000",
        ".npm/_npx/fixture",
        "pnpm-cache/dlx/fixture",
      ].map((cache) => ({ platform, cache })),
    ),
  )(
    "uses a stable installed fallback behind transient PATH entries on $platform via $cache",
    async ({ platform, cache }) => {
      Object.defineProperty(process, "platform", { value: platform });
      // Native path helpers still use the host OS; command discovery uses the
      // selected platform's PATH/PATHEXT conventions.
      if (platform === "win32")
        launcher = executable(join(scratch, "installed", "oma.cmd"));
      else launcher = executable(join(scratch, "installed", "oma"));
      const transient = executable(
        join(scratch, cache, platform === "win32" ? "oma.cmd" : "oma"),
      );
      const alias = join(scratch, "alias");
      symlinkSync(dirname(transient), alias, "junction");
      vi.stubEnv(
        "PATH",
        [dirname(transient), alias, dirname(launcher)].join(
          platform === "win32" ? ";" : ":",
        ),
      );
      writeManifest({ version: 1, jobs: [job()] });
      await explicitSync();
      expect(persisted()).toContain(launcher);
      expect(persisted()).not.toContain(dirname(transient));
      expect(persisted()).not.toContain(temporary);
      await explicitSync();
      expect(persisted()).not.toContain(temporary);
    },
  );

  it.skipIf(hostPlatform === "win32")(
    "retains an existing stable launcher, migrates legacy command syntax and becomes idempotent",
    async () => {
      Object.defineProperty(process, "platform", { value: "darwin" });
      writeManifest({ version: 1, jobs: [job()] });
      await explicitSync();
      const before = persisted();
      fixture.registrations = [];
      vi.stubEnv("PATH", dirname(process.argv[1] as string));
      await explicitSync();
      await explicitSync();
      expect(fixture.registrations).toEqual([]);
      const plist = join(
        fixture.home,
        "Library",
        "LaunchAgents",
        `${job().osJobLabel}.plist`,
      );
      writeFileSync(
        plist,
        readFileSync(plist, "utf8").replace(
          /<string>schedule<\/string>\s*<string>run<\/string>/,
          "<string>schedule:run</string>",
        ),
      );
      await explicitSync();
      expect(readFileSync(plist, "utf8")).toContain(
        "<string>schedule</string>",
      );
      expect(before).toContain(launcher);
    },
  );

  it.each(platforms)(
    "leaves prior registrations untouched when no stable launcher is available on %s",
    async (platform) => {
      Object.defineProperty(process, "platform", { value: platform });
      const transient = executable(
        join(temporary, platform === "win32" ? "oma.cmd" : "oma"),
      );
      vi.stubEnv("PATH", dirname(transient));
      writeManifest({ version: 1, jobs: [job()] });
      fixture.cron =
        "# BEGIN oma-schedule\n0 9 * * * /old/oma schedule:run sch_fixture1 # oma:dev.oma.sch_fixture1\n# END oma-schedule\n";
      await explicitSync();
      await explicitSync();
      expect(fixture.cron).toContain("/old/oma schedule:run");
      expect(
        fixture.registrations.filter((args) =>
          ["bootout", "bootstrap", "/Create", "daemon-reload", "-"].some(
            (arg) => args.includes(arg),
          ),
        ),
      ).toEqual([]);
      expect(existsSync(join(fixture.home, "Library", "LaunchAgents"))).toBe(
        false,
      );
    },
  );

  it.skipIf(hostPlatform === "win32")(
    "limits automatic project sync to its workspace while explicit sync remains global",
    async () => {
      Object.defineProperty(process, "platform", { value: "darwin" });
      const own = job();
      const foreign = job("sch_fixture2", join(scratch, "other-project"));
      writeManifest({ version: 1, jobs: [own, foreign] });
      expect((await syncSchedules({ workspace: own.workspace })).synced).toBe(
        1,
      );
      expect(fixture.registrations.flat()).not.toContain(foreign.osJobLabel);
      await explicitSync();
      expect(
        existsSync(
          join(
            fixture.home,
            "Library",
            "LaunchAgents",
            `${foreign.osJobLabel}.plist`,
          ),
        ),
      ).toBe(true);
    },
  );

  it.skipIf(hostPlatform === "win32")(
    "preserves legitimate stable source-mode sync when the entrypoint changes",
    async () => {
      Object.defineProperty(process, "platform", { value: "darwin" });
      const own = job();
      writeManifest({ version: 1, jobs: [own] });
      process.argv = [runtime, executable(join(scratch, "old", "cli.ts"))];
      await explicitSync();
      process.argv = [runtime, executable(join(scratch, "new", "cli.ts"))];
      expect((await syncSchedules()).resynced).toBe(1);
      expect(persisted()).toContain(process.argv[1]);
      expect(expectedScheduleCommand(own.id)).toContain(process.argv[1]);
    },
  );
});
