import * as fs from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { projectStateDir } from "../../../.agents/hooks/core/session-storage.ts";
import {
  removeLockOwner,
  withStateIndexLock,
} from "../../../.agents/hooks/core/state-index-lock.ts";

vi.mock("node:fs", async (importOriginal) => ({
  ...(await importOriginal<typeof import("node:fs")>()),
}));

const failWith = (code: string) => () => {
  throw Object.assign(new Error(code), { code });
};

describe("releasing a lock folder", () => {
  let root: string;
  let lock: string;

  beforeEach(() => {
    root = fs.mkdtempSync(join(tmpdir(), "oma-lock-release-"));
    lock = join(root, "lock");
    fs.mkdirSync(lock);
    fs.writeFileSync(join(lock, "owner-1"), "");
  });
  afterEach(() => {
    vi.restoreAllMocks();
    fs.rmSync(root, { recursive: true, force: true });
  });

  it.each(["EPERM", "EACCES", "EBUSY"])(
    "leaves the emptied folder to the next process on Windows after %s",
    (code) => {
      removeLockOwner(lock, "owner-1", "win32", failWith(code));
      expect(fs.readdirSync(lock)).toEqual([]);
    },
  );

  it.each([
    ["linux", "EPERM"],
    ["darwin", "EACCES"],
    ["win32", "ENOTDIR"],
  ] as const)("reports other failures: %s %s", (platform, code) => {
    expect(() =>
      removeLockOwner(lock, "owner-1", platform, failWith(code)),
    ).toThrow(code);
  });

  it("takes over a folder that stayed behind", () => {
    const left = join(projectStateDir(root), "locks", "session-index");
    fs.mkdirSync(left, { recursive: true });
    expect(withStateIndexLock(root, () => "done")).toBe("done");
    expect(fs.existsSync(left)).toBe(false);
  });

  it("times out when the folder can never be removed", () => {
    const left = join(projectStateDir(root), "locks", "session-index");
    fs.mkdirSync(left, { recursive: true });
    // Windows does not rename onto a folder, not even an empty one.
    vi.spyOn(fs, "renameSync").mockImplementation(failWith("EPERM"));
    const rmdir = fs.rmdirSync;
    vi.spyOn(fs, "rmdirSync").mockImplementation((path) =>
      path === left ? failWith("EPERM")() : rmdir(path),
    );
    const action = vi.fn();
    expect(() => withStateIndexLock(root, action, 50)).toThrow(
      /Timed out waiting for state index lock/,
    );
    expect(action).not.toHaveBeenCalled();
  });
});
