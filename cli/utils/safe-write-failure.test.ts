/**
 * Rename-failure tests for the safe-write helpers (torn-write protection).
 *
 * Kept in a separate file because vi.mock("node:fs") is hoisted to the top of
 * the module and replaces all fs calls — which would break the other tests in
 * safe-write.test.ts that rely on real filesystem I/O.
 */
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

// Hoist: replace node:fs with real implementations so we can control renameSync
vi.mock("node:fs", async (importOriginal) => {
  const real = await importOriginal<typeof import("node:fs")>();
  return { ...real };
});

let tmpDir: string;

beforeEach(() => {
  tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "safe-write-failure-"));
});

afterEach(() => {
  fs.rmSync(tmpDir, { recursive: true, force: true });
  vi.restoreAllMocks();
});

describe("atomicWriteFileSync", () => {
  it("a failed swap leaves the previous content intact, never a partial file", async () => {
    const { atomicWriteFileSync } = await import("./safe-write.js");

    const target = path.join(tmpDir, "atomic.md");
    atomicWriteFileSync(target, "original");

    vi.spyOn(fs, "renameSync").mockImplementationOnce(() => {
      throw new Error("simulated swap failure");
    });

    expect(() => atomicWriteFileSync(target, "replacement")).toThrow(
      /simulated swap failure/,
    );

    // Old content survives whole, and the temp file is cleaned up.
    expect(fs.readFileSync(target, "utf-8")).toBe("original");
    expect(fs.readdirSync(tmpDir)).toEqual(["atomic.md"]);
  });
});
