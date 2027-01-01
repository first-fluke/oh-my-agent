import * as fs from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { clearNonDirectory } from "../fs-utils.js";

vi.mock("node:fs", () => ({
  existsSync: vi.fn(),
  lstatSync: vi.fn(),
  unlinkSync: vi.fn(),
  readdirSync: vi.fn(),
}));

describe("fs-utils", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  describe("clearNonDirectory", () => {
    it("should unlink if path is not a directory", () => {
      (fs.lstatSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue({
        isDirectory: () => false,
      });

      clearNonDirectory("/some/path");

      expect(fs.unlinkSync).toHaveBeenCalledWith("/some/path");
    });

    it("should not unlink if path is a directory", () => {
      (fs.lstatSync as unknown as ReturnType<typeof vi.fn>).mockReturnValue({
        isDirectory: () => true,
      });

      clearNonDirectory("/some/dir");

      expect(fs.unlinkSync).not.toHaveBeenCalled();
    });

    it("should do nothing if path does not exist", () => {
      (fs.lstatSync as unknown as ReturnType<typeof vi.fn>).mockImplementation(
        () => {
          throw new Error("ENOENT");
        },
      );

      clearNonDirectory("/non/existent");

      expect(fs.unlinkSync).not.toHaveBeenCalled();
    });
  });
});
