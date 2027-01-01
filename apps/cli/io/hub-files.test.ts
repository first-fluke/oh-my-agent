import { dirname, join } from "node:path";
import { beforeEach, expect, it, vi } from "vitest";
import { appendDurable } from "../state/memory-retry-queue.js";
import { prepareHubWrite, readPrivate, writeHubJson } from "./hub-files.js";

// Exercise the production atomic JSON writer and durable journal append with
// normal 0022 creation semantics, including the mode of a renamed temp file.
const memory = vi.hoisted(() => ({
  files: new Map<string, string>(),
  modes: new Map<string, number>(),
  uid: 501,
}));
vi.mock("node:os", async (original) => ({
  ...(await original<typeof import("node:os")>()),
  platform: () => "darwin",
  homedir: () => home,
  userInfo: () => ({ uid: 501, homedir: home }),
}));
vi.mock("node:fs", async (original) => ({
  ...(await original<typeof import("node:fs")>()),
  existsSync: (path: string) => memory.modes.has(path),
  realpathSync: (path: string) => path,
  lstatSync: (path: string) =>
    !memory.modes.has(path)
      ? undefined
      : {
          size: memory.files.get(path)?.length ?? 0,
          mode: memory.modes.get(path),
          uid: memory.uid,
          nlink: 1,
          isFile: () => memory.files.has(path),
          isDirectory: () => !memory.files.has(path),
          isSymbolicLink: () => false,
        },
  mkdirSync: (path: string, options: { mode?: number }) => {
    if (!memory.modes.has(path))
      memory.modes.set(path, (options.mode ?? 0o777) & ~0o022);
  },
  writeFileSync: (
    path: string,
    value: string,
    options: { mode?: number } | string,
  ) => {
    if (!memory.modes.has(path))
      memory.modes.set(
        path,
        (typeof options === "string" ? 0o666 : (options.mode ?? 0o666)) &
          ~0o022,
      );
    memory.files.set(path, value);
  },
  openSync: (path: string, flag: string, mode?: number) => {
    if (flag === "wx" && memory.modes.has(path))
      throw new Error("Already exists");
    if ((flag === "a" || flag === "wx") && !memory.modes.has(path)) {
      memory.modes.set(path, (mode ?? 0o666) & ~0o022);
      memory.files.set(path, "");
    }
    return path;
  },
  unlinkSync: (path: string) => memory.files.delete(path),
  fsyncSync: vi.fn(),
  closeSync: vi.fn(),
  renameSync: (old: string, path: string) => {
    memory.modes.set(path, memory.modes.get(old) ?? 0);
    memory.files.set(path, memory.files.get(old) ?? "");
    memory.modes.delete(old);
    memory.files.delete(old);
  },
  readFileSync: (path: string) => memory.files.get(path),
}));
const home = join("/account", "user");
const root = join(home, ".oma-hub");
const state = join(root, "client-a", "state.json");
const ledger = join(root, "gateway-a.json");
beforeEach(() => {
  memory.files.clear();
  memory.modes.clear();
  memory.modes.set(root, 0o700);
  memory.uid = 501;
});
it("creates and replaces private state and ledgers, and appends private journals under a normal umask", () => {
  for (const path of [ledger, state]) {
    for (const revision of [1, 2]) {
      writeHubJson(path, { revision });
      expect(memory.modes.get(path)).toBe(0o600);
      expect(JSON.parse(readPrivate(path, 512))).toEqual({ revision });
    }
  }
  const journal = join(dirname(state), "a.jsonl");
  prepareHubWrite(journal);
  appendDurable(journal, "intent");
  expect(memory.modes.get(dirname(state))).toBe(0o700);
  expect(memory.modes.get(journal)).toBe(0o600);
  expect(readPrivate(journal, 512).trim()).toBe("intent");
});
it("rejects insecure or wrong-owner POSIX files before overwriting them", () => {
  writeHubJson(state, { revision: 1 });
  memory.modes.set(state, 0o644);
  expect(() => writeHubJson(state, { revision: 2 })).toThrow(
    "Unsafe hub permissions",
  );
  memory.modes.set(state, 0o600);
  memory.uid = 777;
  expect(() => readPrivate(state, 512)).toThrow("Unsafe hub permissions");
});
