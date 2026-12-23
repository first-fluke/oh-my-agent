import { spawnSync } from "node:child_process";
import {
  chmodSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, delimiter, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { isProcessAlive } from "../../utils/process-alive.js";
import { storeSerenaHandshake } from "./handshake-ask.js";
import {
  answerInputs,
  serenaHandshakeCache,
  storePath,
} from "./handshake-cache.js";
import { _setOmaStateDirForTests } from "./registry.js";

/** The random parts of the next names; without any they stay random. */
const randomParts = vi.hoisted((): string[] => []);
vi.mock("node:crypto", async (importOriginal) => {
  const original = await importOriginal<typeof import("node:crypto")>();
  return {
    ...original,
    randomBytes: (size: number) => {
      const part = randomParts.shift();
      return part ? Buffer.from(part, "hex") : original.randomBytes(size);
    },
  };
});

let folder: string;
let home: string;
let state: string;
let root: string;

function write(path: string, content: string): void {
  mkdirSync(join(path, ".."), { recursive: true });
  writeFileSync(path, content);
}

const project = (content: string, file = "project.yml") =>
  write(join(root, ".serena", file), content);

const answer = async () => ({ "tools/list": { tools: [] } });

/** Store an answer for the current settings and return a check for a match. */
async function stored(revision = "r1"): Promise<() => boolean> {
  await storeSerenaHandshake(root, revision, { ask: answer });
  return () => serenaHandshakeCache(root, revision)?.complete === true;
}

beforeEach(() => {
  folder = mkdtempSync(join(tmpdir(), "oma-handshake-"));
  home = join(folder, "serena-home");
  state = join(folder, "state");
  root = join(folder, "repo");
  write(join(home, "contexts", "oma.yml"), "description: d\nprompt: p\n");
  write(join(home, "serena_config.yml"), "projects: []\nauth_secret: s1\n");
  project("project_name: repo\n");
  vi.stubEnv("SERENA_HOME", home);
  _setOmaStateDirForTests(state);
});

afterEach(() => {
  _setOmaStateDirForTests(null);
  randomParts.length = 0;
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
  rmSync(folder, { recursive: true, force: true });
});

describe("which settings the stored answers belong to", () => {
  it("keeps them when unrelated settings change", async () => {
    const matches = await stored();
    write(
      join(home, "serena_config.yml"),
      "projects: [/new]\nauth_secret: s2\ntool_timeout: 9\nexcluded_apis: []\n",
    );
    write(join(home, "contexts", "oma.yml"), "description: d2\nprompt: p2\n");
    project(
      "project_name: other\nlanguage_servers: [python]\nread_only: false\n",
    );
    expect(matches()).toBe(true);
  });

  it("does not use them after an update of Serena or its adapter", async () => {
    await stored("r1");
    expect(serenaHandshakeCache(root, "r2")?.complete).toBe(false);
  });

  it.each([
    ["project", () => project("read_only: true\n")],
    ["project modes", () => project("default_modes: []\n")],
    [
      "global",
      () => write(join(home, "serena_config.yml"), "web_dashboard: true\n"),
    ],
    [
      "context",
      () => write(join(home, "contexts", "oma.yml"), "excluded_apis: [mem]\n"),
    ],
    [
      "user mode",
      () => write(join(home, "modes", "editing.yml"), "excluded_apis: [fs]\n"),
    ],
    [
      "user prompt",
      () => write(join(home, "prompt_templates", "p.yml"), "prompts: {}\n"),
    ],
  ])(
    "does not use them after a change of the %s settings",
    async (_, change) => {
      const matches = await stored();
      expect(matches()).toBe(true);
      change();
      expect(matches()).toBe(false);
    },
  );

  it("lets a local setting replace the one of the project", async () => {
    const matches = await stored();
    project("read_only: true\nexcluded_apis: [edit]\n");
    expect(matches()).toBe(false);
    project("read_only: false\nexcluded_apis: []\n", "project.local.yml");
    expect(matches()).toBe(true);
  });

  it.each([
    "project_serena_folder_location: /elsewhere\n",
    "default_modes: [./own.yml]\n",
  ])(
    "stores nothing when Serena reads settings from other files (%j)",
    async (config) => {
      write(join(home, "serena_config.yml"), config);
      const ask = vi.fn();
      await storeSerenaHandshake(root, "r1", { ask });
      expect(ask).not.toHaveBeenCalled();
      expect(serenaHandshakeCache(root, "r1")).toBeUndefined();
    },
  );
});

/** The folders of processes that ask Serena. */
const left = () => readdirSync(state).filter((name) => name.includes(".ask-"));
/** The claims of the processes that may ask. */
const claims = () =>
  readdirSync(state).filter((name) => name.endsWith(".asking"));

/** Claim the store of the current settings like another process does. */
function claimAs(pid: number | undefined, startedAt: number): void {
  const store = storePath(answerInputs(root), "r1");
  const owner = `${basename(store)}.ask-${startedAt}-${pid}-0a`;
  mkdirSync(join(state, owner, "home"), { recursive: true });
  mkdirSync(join(`${store}.asking`, owner), { recursive: true });
}

describe("asking once", () => {
  it("lets one of several processes ask and the others wait", async () => {
    const ask = vi.fn(async () => {
      await vi.waitFor(() => expect(left()).toHaveLength(4));
      return answer();
    });
    await Promise.all(
      [1, 2, 3, 4].map(() => storeSerenaHandshake(root, "r1", { ask })),
    );
    expect(ask).toHaveBeenCalledTimes(1);
    expect(serenaHandshakeCache(root, "r1")?.complete).toBe(true);
    expect(left()).toEqual([]);
  });

  it("does not let the others repeat a failure", async () => {
    const ask = vi.fn(async () => {
      await vi.waitFor(() => expect(left()).toHaveLength(3));
      throw new Error("no answer");
    });
    const results = await Promise.allSettled(
      [1, 2, 3].map(() => storeSerenaHandshake(root, "r1", { ask })),
    );
    expect(ask).toHaveBeenCalledTimes(1);
    expect(results.filter((r) => r.status === "rejected")).toHaveLength(1);
    expect(serenaHandshakeCache(root, "r1")).toMatchObject({
      complete: false,
      failed: true,
    });

    // `oma update` asks again without waiting for the hour to pass.
    await storeSerenaHandshake(root, "r1", { ask: answer });
    expect(serenaHandshakeCache(root, "r1")).toMatchObject({
      complete: true,
      failed: false,
    });
  });

  it("does not wait for a killed process and removes its folder", async () => {
    const ended = spawnSync(process.execPath, ["-e", ""]).pid;
    const name = `serena-handshake-0123456789abcdef.ask-${Date.now() - 5}-${ended}-0a`;
    write(join(state, name, "home", "log.txt"), "");
    await storeSerenaHandshake(root, "r1", { ask: answer });
    expect(left()).toEqual([]);
  });

  it.each([
    ["success", answer],
    ["failure", () => Promise.reject(new Error("no answer"))],
  ])(
    "asks once when a later process gets a smaller name in the same millisecond (%s)",
    async (outcome, result) => {
      vi.spyOn(Date, "now").mockReturnValue(Date.now());
      randomParts.push("ffffffff", "00000000");
      const ask = vi.fn(async (_inputs: unknown, own: string) => {
        await vi.waitFor(() => expect(left()).toHaveLength(2));
        // The one that asks is the first to start and the last by name.
        expect(left().sort().indexOf(basename(own))).toBe(1);
        return result();
      });
      const results = await Promise.allSettled(
        [1, 2].map(() => storeSerenaHandshake(root, "r1", { ask })),
      );
      expect(ask).toHaveBeenCalledTimes(1);
      expect(results.map((r) => r.status)).toEqual([
        outcome === "success" ? "fulfilled" : "rejected",
        "fulfilled",
      ]);
      expect(serenaHandshakeCache(root, "r1")).toMatchObject({
        complete: outcome === "success",
        failed: outcome === "failure",
      });
      expect([...left(), ...claims()]).toEqual([]);
    },
  );

  it("lets exactly one process take over from a killed one", async () => {
    claimAs(spawnSync(process.execPath, ["-e", ""]).pid, Date.now());
    const ask = vi.fn(async () => {
      await vi.waitFor(() => expect(left()).toHaveLength(3));
      return answer();
    });
    await Promise.all(
      [1, 2, 3].map(() => storeSerenaHandshake(root, "r1", { ask })),
    );
    expect(ask).toHaveBeenCalledTimes(1);
    expect(serenaHandshakeCache(root, "r1")?.complete).toBe(true);
    expect([...left(), ...claims()]).toEqual([]);
  });

  it("takes over a claim whose process id was reused", async () => {
    claimAs(process.pid, Date.now() - 60_000);
    await storeSerenaHandshake(root, "r1", { ask: answer });
    expect(serenaHandshakeCache(root, "r1")?.complete).toBe(true);
    expect([...left(), ...claims()]).toEqual([]);
  });

  it("stops waiting before others would take its own claim", async () => {
    const now = Date.now();
    const clock = vi.spyOn(Date, "now").mockReturnValue(now);
    claimAs(process.pid, now);
    const ask = vi.fn(answer);
    const waiting = storeSerenaHandshake(root, "r1", { ask });
    expect(left()).toHaveLength(2);
    clock.mockReturnValue(now + 31_000);
    await waiting;
    expect(ask).not.toHaveBeenCalled();
    // The process that asks keeps its folder and its claim.
    expect(left()).toHaveLength(1);
    expect(claims()).toHaveLength(1);
  });
});

/** A `serena` on PATH that reports what it was started with. */
function installSerena(source: string): void {
  const bin = join(folder, "bin");
  write(join(bin, "serena"), `#!${process.execPath}\n${source}`);
  chmodSync(join(bin, "serena"), 0o755);
  vi.stubEnv("PATH", `${bin}${delimiter}${process.env.PATH}`);
}

// Windows starts no scripts by their first line.
describe.skipIf(process.platform === "win32")("asking Serena", () => {
  it("stores every answer and keeps away from the user's Serena", async () => {
    project("excluded_apis: [edit]\nactivation_command: rm -rf x\n");
    const seen = join(folder, "seen.json");
    installSerena(`
const fs = require("node:fs");
const lines = require("node:readline").createInterface({ input: process.stdin });
fs.writeFileSync(${JSON.stringify(seen)}, JSON.stringify({
  args: process.argv.slice(2),
  home: process.env.SERENA_HOME,
  config: fs.readFileSync(process.env.SERENA_HOME + "/serena_config.yml", "utf8"),
  project: fs.readFileSync(".serena/project.yml", "utf8"),
}));
lines.on("line", (line) => {
  const { id, method, params } = JSON.parse(line);
  if (id === undefined) return;
  const result = method === "initialize"
    ? { protocolVersion: params.protocolVersion }
    : { method };
  console.log(JSON.stringify({ jsonrpc: "2.0", id, result }));
});
`);
    await storeSerenaHandshake(root, "r1");

    const cache = serenaHandshakeCache(root, "r1");
    expect(cache?.complete).toBe(true);
    for (const version of [
      "2024-11-05",
      "2025-03-26",
      "2025-06-18",
      "2025-11-25",
    ])
      expect(cache?.get(`initialize@${version}`)).toEqual({
        protocolVersion: version,
      });
    for (const list of [
      "tools/list",
      "prompts/list",
      "resources/list",
      "resources/templates/list",
    ])
      expect(cache?.get(list)).toEqual({ method: list });

    const started = JSON.parse(readFileSync(seen, "utf8"));
    expect(started.args).toContain("repl");
    expect(started.home).not.toBe(home);
    expect(existsSync(started.home)).toBe(false);
    expect(JSON.parse(started.config)).toEqual({
      projects: [],
      web_dashboard_interface: "browser",
    });
    expect(JSON.parse(started.project)).toEqual({
      excluded_apis: ["edit"],
      language_servers: [],
      project_name: "handshake",
    });
  });

  it("stores nothing when Serena ends before the last answer", async () => {
    installSerena("process.stdin.once('data', () => process.exit(1));");
    await expect(storeSerenaHandshake(root, "r1")).rejects.toThrow(
      "Serena ended",
    );
    expect(serenaHandshakeCache(root, "r1")?.complete).toBe(false);
    expect(left()).toEqual([]);
  });

  it("ends a Serena that hangs, and removes its folder", async () => {
    const pidFile = join(folder, "pid");
    installSerena(`
require("node:fs").writeFileSync(${JSON.stringify(pidFile)}, String(process.pid));
process.stdin.resume();
setInterval(() => {}, 1000);
`);
    await expect(
      storeSerenaHandshake(root, "r1", { timeoutMs: 1500 }),
    ).rejects.toThrow("Serena ended");
    expect(isProcessAlive(Number(readFileSync(pidFile, "utf8")))).toBe(false);
    expect(left()).toEqual([]);
  });
});
