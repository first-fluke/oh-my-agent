import { execFileSync } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { setTimeout } from "node:timers/promises";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { restoreSerena } from "../io/serena-adapter.js";
import { foreignHomeReason } from "../utils/account-home.js";
import { isProcessAlive } from "../utils/process-alive.js";
import {
  retireSerena,
  serenaTimers,
  untilSerenaIsUnused,
} from "./serena-retirement.js";

vi.mock("../io/serena-adapter.js", () => ({ restoreSerena: vi.fn() }));
vi.mock("../utils/account-home.js", () => ({ foreignHomeReason: vi.fn() }));
vi.mock("node:timers/promises", () => ({ setTimeout: vi.fn() }));
// The scheduler of this computer must not hear of a test.
const scheduler = vi.hoisted(() => vi.fn());
vi.mock("node:child_process", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:child_process")>();
  return {
    ...actual,
    spawnSync: (command: string, args: string[], options: object) =>
      command === "taskkill"
        ? actual.spawnSync(command, args, options)
        : scheduler([command, ...args].join(" ")),
  };
});

/** A server, with a process of its own as a language server is one. */
const SERVER = [
  'const { spawn } = require("node:child_process");',
  'const own = spawn(process.execPath, ["-e", "setInterval(() => {}, 1e3)"]);',
  "console.log(own.pid);",
  "setInterval(() => {}, 1e3);",
].join(" ");
/** Starts it as OMA did, and ends: the server is nobody's child then. */
const START = [
  'const { spawn } = require("node:child_process");',
  'const args = ["-e", ...process.argv.slice(1)];',
  'const stdio = ["ignore", "pipe", "ignore"];',
  "const server = spawn(process.execPath, args, { detached: true, stdio });",
  'server.stdout.once("data", (own) => {',
  "  console.log(server.pid, Number(own)); process.exit();",
  "});",
].join(" ");
const PORT = 18_500;
/** The number of a process that does not exist. */
const GONE = 2 ** 30;

const platform = Object.getOwnPropertyDescriptor(
  process,
  "platform",
) as PropertyDescriptor;
const pretend = (value: string) =>
  Object.defineProperty(process, "platform", { ...platform, value });

let home: string;
let state: string;
let older: string;
let started: number[];

function startServer(): number[] {
  const command = ["serena", "start-mcp-server", "--port", String(PORT)];
  const output = execFileSync(
    process.execPath,
    ["-e", START, SERVER, ...command],
    { encoding: "utf8" },
  );
  started = output.trim().split(" ").map(Number);
  return started;
}
function write(path: string, content = ""): string {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, content);
  return path;
}
const list = (folder: string, ...servers: object[]) =>
  write(
    join(folder, "serena-daemons.json"),
    JSON.stringify(Object.fromEntries(Object.entries(servers))),
  );

beforeEach(() => {
  home = mkdtempSync(join(tmpdir(), "oma-serena-retirement-"));
  for (const name of ["HOME", "USERPROFILE"]) vi.stubEnv(name, home);
  vi.stubEnv("OMA_HOME", join(home, ".oma"));
  state = join(home, ".oma", "state", "serena");
  older = join(home, ".config", "oma");
  started = [];
  vi.mocked(restoreSerena).mockReset().mockReturnValue([]);
  vi.mocked(setTimeout).mockReset();
  vi.mocked(foreignHomeReason).mockReset();
  scheduler.mockReset();
});
afterEach(() => {
  Object.defineProperty(process, "platform", platform);
  vi.unstubAllEnvs();
  for (const pid of started.filter(isProcessAlive)) process.kill(pid);
  rmSync(home, { recursive: true, force: true });
});

describe("retireSerena", () => {
  it("ends an unused server with its processes, and removes OMA's files", async () => {
    const processes = startServer();
    list(state, { pid: processes[0], port: PORT, clients: [GONE] });
    list(older, { pid: GONE, port: PORT + 1, clients: [] });
    write(join(older, "vault-index.json"));
    vi.mocked(restoreSerena).mockReturnValue(["serena-agent"]);

    expect(retireSerena()).toEqual(["serena-agent"]);

    await vi.waitFor(() =>
      expect(processes.filter(isProcessAlive)).toEqual([]),
    );
    expect(existsSync(state)).toBe(false);
    expect(readdirSync(older)).toEqual(["vault-index.json"]);
  });

  it.each(["state", "older"])(
    "does nothing while a session uses a server (%s folder)",
    (folder) => {
      const path = list(
        folder === "state" ? state : older,
        { pid: GONE, port: PORT, clients: [process.pid] },
        { pid: process.pid, port: PORT + 1, clients: [GONE, process.pid] },
      );

      expect(retireSerena()).toEqual([]);

      expect(existsSync(path)).toBe(true);
      expect(restoreSerena).not.toHaveBeenCalled();
    },
  );

  it("leaves a process alone that got the number of a server", () => {
    list(state, { pid: process.pid, port: PORT, clients: [] });

    retireSerena();

    expect(existsSync(state)).toBe(false);
  });

  it("goes on where the list of servers cannot be read", () => {
    write(join(state, "serena-daemons.json"), "{ broken");

    retireSerena();

    expect(existsSync(state)).toBe(false);
  });

  it("gets to its end as a job that launchd ends on the way", () => {
    pretend("darwin");
    write(join(state, "serena-daemon-18500.log"));
    for (const name of ["reaper", "daemon-gc"])
      write(join(home, `Library/LaunchAgents/dev.oma.serena-${name}.plist`));
    scheduler.mockImplementation(() => {
      throw new Error("the job has ended");
    });

    // The first timer goes; the second one still calls.
    expect(retireSerena).toThrow("the job has ended");
    expect(existsSync(state)).toBe(false);
    expect(serenaTimers()).toHaveLength(1);
    expect(retireSerena).toThrow("the job has ended");
    expect(serenaTimers()).toEqual([]);
  });
});

it.each([
  [
    "darwin",
    "Library/LaunchAgents",
    ["dev.oma.serena-reaper.plist", "dev.oma.serena-daemon-gc.plist"],
    [
      `launchctl bootout gui/${process.getuid?.()}/dev.oma.serena-reaper`,
      `launchctl bootout gui/${process.getuid?.()}/dev.oma.serena-daemon-gc`,
    ],
  ],
  [
    "linux",
    ".config/systemd/user",
    ["reaper", "daemon-gc"].flatMap((name) => [
      `oma-serena-${name}.service`,
      `oma-serena-${name}.timer`,
    ]),
    [
      "systemctl --user disable --now oma-serena-reaper.timer",
      "systemctl --user disable --now oma-serena-daemon-gc.timer",
    ],
  ],
  [
    "win32",
    ".serena",
    ["oma-serena-reaper.task.xml", "oma-serena-daemon-gc.task.xml"],
    [
      "schtasks /delete /tn OMA Serena Reaper /f",
      "schtasks /delete /tn OMA Serena Daemon GC /f",
    ],
  ],
])("removes the timers of %s", (system, folder, files, commands) => {
  pretend(system);
  write(join(home, folder, "another"));
  expect(retireSerena()).toEqual([]);
  for (const name of files) write(join(home, folder, name));

  expect(retireSerena()).toEqual(["removed OMA's timers for Serena"]);

  expect(scheduler.mock.calls.flat()).toEqual(commands);
  expect(readdirSync(join(home, folder))).toEqual(["another"]);

  // The timer of the account has the same name.
  scheduler.mockClear();
  vi.mocked(foreignHomeReason).mockReturnValue("not this account's home");
  for (const name of files) write(join(home, folder, name));
  retireSerena();
  expect(scheduler).not.toHaveBeenCalled();
  expect(readdirSync(join(home, folder))).toEqual(["another"]);
});

it("waits for the last session, and tells older releases that it does", async () => {
  list(state, { pid: process.pid, port: PORT, clients: [process.pid] });
  let waiting = "";
  vi.mocked(setTimeout).mockImplementation(async () => {
    waiting = readFileSync(join(state, "serena-daemon-gc-watcher.pid"), "utf8");
    list(state);
  });

  await untilSerenaIsUnused();

  expect(setTimeout).toHaveBeenCalledOnce();
  expect(waiting).toBe(`${process.pid}\n`);
});
