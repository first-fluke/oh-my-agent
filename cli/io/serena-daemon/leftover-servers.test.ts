import {
  existsSync,
  mkdtempSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { reclaimIdleDaemons } from "../serena-daemon.js";
import {
  endLeftoverServers,
  lookUpProcesses,
  type ProcessMark,
  parsePosixProcesses,
  parseWindowsProcesses,
} from "./leftover-servers.js";
import { _setOmaStateDirForTests } from "./registry.js";

// No process is started or signalled here: `process.pid` and `process.ppid`
// stand in for living ones, and every kill is a mock.
const ENDED = 2 ** 30;
const PORT = 12389;
const daemon: ProcessMark = { pid: ENDED, started: 1000.9, name: "python3.13" };
const server: ProcessMark = {
  pid: process.ppid,
  started: 2000.7,
  name: "node",
};
/** The same process as `ps` shows it: whole seconds. */
const asListed = (mark: ProcessMark): ProcessMark => ({
  ...mark,
  started: Math.floor(mark.started),
});

let directory: string;
let file: string;
const kill = vi.fn();

beforeEach(() => {
  directory = mkdtempSync(join(tmpdir(), "oma-leftover-servers-"));
  file = join(directory, "serena-daemon-4242.servers.json");
  _setOmaStateDirForTests(directory);
  kill.mockReset();
});

afterEach(() => {
  _setOmaStateDirForTests(null);
  rmSync(directory, { recursive: true, force: true });
});

function record(owner = daemon, servers = [server]): void {
  writeFileSync(file, JSON.stringify({ daemon: owner, port: PORT, servers }));
}

describe("endLeftoverServers", () => {
  it("ends a server whose daemon is gone and forgets it once it is gone too", () => {
    record();
    const lookUp = vi.fn(() => [asListed(server)]);

    expect(endLeftoverServers([], kill, lookUp)).toEqual([server]);
    expect(lookUp).toHaveBeenCalledExactlyOnceWith([server.pid]);
    expect(kill).toHaveBeenCalledExactlyOnceWith(server.pid, "SIGKILL");
    expect(existsSync(file)).toBe(true);

    record(daemon, [{ ...server, pid: ENDED }]);
    expect(endLeftoverServers([], kill, lookUp)).toEqual([]);
    expect(lookUp).toHaveBeenCalledTimes(1);
    expect(existsSync(file)).toBe(false);
  });

  it("does so when the daemon's port already belongs to its successor", () => {
    record();
    endLeftoverServers([{ port: PORT }], kill, () => [asListed(server)]);
    expect(kill).toHaveBeenCalledExactlyOnceWith(server.pid, "SIGKILL");
  });

  it.each([
    ["started at another time", { started: 2010 }],
    ["runs another program", { name: "zsh" }],
    ["has a name that only begins the same", { name: "nod" }],
    ["has ended and waits for its parent", { name: "" }],
  ])("leaves a reused process id alone: the process %s", (_case, other) => {
    record();
    endLeftoverServers([], kill, () => [{ ...asListed(server), ...other }]);
    expect(kill).not.toHaveBeenCalled();
    expect(existsSync(file)).toBe(false);
  });

  it("recognises a long name that the process list cut off", () => {
    const long = { ...server, name: "typescript-language-server" };
    record(daemon, [long]);
    endLeftoverServers([], kill, () => [
      { ...asListed(long), name: "typescript-lang" },
    ]);
    expect(kill).toHaveBeenCalledExactlyOnceWith(server.pid, "SIGKILL");
  });

  it("does not touch the servers of a living daemon", () => {
    const living = { ...daemon, pid: process.pid };
    record(living);
    const lookUp = vi.fn(() => [asListed(living), asListed(server)]);

    endLeftoverServers([{ port: PORT }], kill, lookUp);
    expect(lookUp).not.toHaveBeenCalled();
    // Missing in the scan, as after a scan that failed: its identity decides.
    endLeftoverServers([], kill, lookUp);
    expect(lookUp).toHaveBeenCalledTimes(1);

    expect(kill).not.toHaveBeenCalled();
    expect(existsSync(file)).toBe(true);
  });

  it("knows a daemon as gone when another process has its id", () => {
    const reused = { ...daemon, pid: process.pid };
    record(reused);
    endLeftoverServers([], kill, () => [
      { ...asListed(reused), started: 5000 },
      asListed(server),
    ]);
    expect(kill).toHaveBeenCalledExactlyOnceWith(server.pid, "SIGKILL");
  });

  it.each([
    ["nothing", []],
    ["nothing about the daemon", [asListed(server)]],
  ])("changes nothing when the process list says %s", (_case, listed) => {
    record({ ...daemon, pid: process.pid });
    endLeftoverServers([], kill, () => listed);
    expect(kill).not.toHaveBeenCalled();
    expect(existsSync(file)).toBe(true);
  });

  it("goes on when a server ends before its signal", () => {
    const second = { ...server, pid: process.pid };
    record(daemon, [server, second]);
    kill.mockImplementationOnce(() => {
      throw Object.assign(new Error("no such process"), { code: "ESRCH" });
    });
    expect(
      endLeftoverServers([], kill, () => [asListed(server), asListed(second)]),
    ).toEqual([second]);
  });

  it.each([
    "",
    "[]",
    '{"daemon":{"pid":1}}',
    `{"daemon":${JSON.stringify(daemon)},"port":1,"servers":[{"pid":-1}]}`,
  ])("ignores a file it cannot read (%s)", (content) => {
    writeFileSync(file, content);
    writeFileSync(join(directory, "unrelated.json"), "{}");
    const lookUp = vi.fn(() => []);
    expect(endLeftoverServers([], kill, lookUp)).toEqual([]);
    expect(lookUp).not.toHaveBeenCalled();
    expect(readdirSync(directory)).toHaveLength(2);
  });
});

describe("the process list", () => {
  it("reads what ps prints on macOS and Linux", () => {
    const started = Date.UTC(2026, 11, 3, 14, 22, 47) / 1000;
    expect(
      parsePosixProcesses(
        [
          "  501 S    Thu Dec  3 14:22:47 2026     node            ",
          " 502 Zs   Thu Dec  3 14:22:47 2026 node <defunct>",
          " 503 Ss   Thu Dec  3 14:22:47 2026 Code Helper",
          "ps: bad option",
        ].join("\n"),
      ),
    ).toEqual([
      { pid: 501, started, name: "node" },
      { pid: 502, started, name: "" },
      { pid: 503, started, name: "Code Helper" },
    ]);
  });

  it("reads what Win32_Process answers", () => {
    expect(
      parseWindowsProcesses("4242 1798035766 node.exe\r\n\r\nerror text\r\n"),
    ).toEqual([{ pid: 4242, started: 1798035766, name: "node.exe" }]);
  });

  it("lets the cleanup sweep find a real process by what was recorded", () => {
    const [parent] = lookUpProcesses([process.ppid]);
    if (!parent) throw new Error("The process list does not show the parent");
    expect(parent.name).not.toBe("");
    expect(parent.started * 1000).toBeLessThanOrEqual(Date.now() + 2000);

    record(daemon, [{ ...parent, started: parent.started - 60 }]);
    reclaimIdleDaemons(Date.now(), kill, () => []);
    expect(kill).not.toHaveBeenCalled();

    record(daemon, [parent]);
    reclaimIdleDaemons(Date.now(), kill, () => []);
    expect(kill).toHaveBeenCalledExactlyOnceWith(process.ppid, "SIGKILL");
  });
});
