import * as fs from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  _setOmaStateDirForTests,
  daemonRegistryPath,
  readRegistry,
  writeRegistry,
} from "./registry.js";

vi.mock("node:fs", async (importOriginal) => ({
  ...(await importOriginal<typeof import("node:fs")>()),
}));

let directory: string;
const previousRegistry = {
  "project::oma": {
    root: "project",
    context: "oma",
    port: 12389,
    pid: 1234,
    startedAt: "2026-11-30T00:00:00.000Z",
  },
};

beforeEach(() => {
  directory = fs.mkdtempSync(join(tmpdir(), "oma-registry-write-"));
  _setOmaStateDirForTests(directory);
  writeRegistry(previousRegistry);
});

afterEach(() => {
  vi.restoreAllMocks();
  _setOmaStateDirForTests(null);
  fs.rmSync(directory, { recursive: true, force: true });
});

function onPlatform(platform: NodeJS.Platform, action: () => void): void {
  const original = process.platform;
  Object.defineProperty(process, "platform", { value: platform });
  try {
    action();
  } finally {
    Object.defineProperty(process, "platform", { value: original });
  }
}

describe("atomic registry publication", () => {
  it.each(["EPERM", "EACCES", "EBUSY"])(
    "retries a transient Windows %s without changing the existing snapshot",
    (code) => {
      const rename = vi.spyOn(fs, "renameSync").mockImplementationOnce(() => {
        expect(readRegistry()).toEqual(previousRegistry);
        throw Object.assign(new Error("Registry held open by a reader"), {
          code,
        });
      });

      onPlatform("win32", () => writeRegistry({}));

      expect(rename).toHaveBeenCalledTimes(2);
      expect(readRegistry()).toEqual({});
      expect(fs.readdirSync(directory)).toEqual([
        basename(daemonRegistryPath()),
      ]);
    },
  );

  it.each([
    { platform: "win32", code: "EPERM", attempts: 4 },
    { platform: "win32", code: "ENOSPC", attempts: 1 },
    { platform: "linux", code: "EPERM", attempts: 1 },
  ] as const)(
    "preserves the registry after $attempts attempts on $platform $code",
    ({ platform, code, attempts }) => {
      const error = Object.assign(new Error("Registry rename failed"), {
        code,
      });
      const rename = vi.spyOn(fs, "renameSync").mockImplementation(() => {
        throw error;
      });

      onPlatform(platform, () =>
        expect(() => writeRegistry({})).toThrow(error),
      );

      expect(rename).toHaveBeenCalledTimes(attempts);
      expect(readRegistry()).toEqual(previousRegistry);
      expect(fs.readdirSync(directory)).toEqual([
        basename(daemonRegistryPath()),
      ]);
    },
  );
});
