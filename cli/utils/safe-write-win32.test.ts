import { renameSync } from "node:fs";
import { resolve } from "node:path";
import { afterEach, expect, it, vi } from "vitest";
import { atomicWriteFileSync } from "./safe-write.js";

vi.mock("node:fs", async () => ({
  ...(await import("../test/files-in-memory.js")).fsInMemory,
  renameSync: vi.fn(),
}));

const rename = vi.mocked(renameSync);
const inUse = () => {
  throw Object.assign(new Error("in use"), { code: "EPERM" });
};
const write = (platform: NodeJS.Platform) => {
  vi.spyOn(process, "platform", "get").mockReturnValue(platform);
  atomicWriteFileSync(resolve("/project/work.json"), "{}");
};

afterEach(() => {
  rename.mockReset();
  vi.restoreAllMocks();
});

it("replaces a file on Windows as soon as nobody reads it any more", () => {
  rename.mockImplementationOnce(inUse).mockImplementationOnce(inUse);
  write("win32");
  expect(rename).toHaveBeenCalledTimes(3);
});

it("gives up when the file stays in use, and at once on other systems", () => {
  rename.mockImplementation(inUse);
  expect(() => write("darwin")).toThrow("in use");
  expect(rename).toHaveBeenCalledOnce();
  vi.spyOn(performance, "now").mockReturnValueOnce(0).mockReturnValue(501);
  expect(() => write("win32")).toThrow("in use");
  expect(rename).toHaveBeenCalledTimes(2);
});
