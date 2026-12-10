import { mkdtempSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { hostname, tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { acquireRunLease } from "./run-lease.js";

describe("schedule execution lease", () => {
  let dir: string;
  beforeEach(() => {
    dir = mkdtempSync(join(tmpdir(), "oma-run-"));
  });
  afterEach(() => {
    vi.restoreAllMocks();
    rmSync(dir, { recursive: true, force: true });
  });
  it("excludes same job, allows independent jobs and subsequent runs", () => {
    const first = acquireRunLease(dir, "a");
    expect(first).toBeTypeOf("function");
    expect(acquireRunLease(dir, "a")).toBeUndefined();
    const other = acquireRunLease(dir, "b");
    expect(other).toBeTypeOf("function");
    first?.();
    const next = acquireRunLease(dir, "a");
    expect(next).toBeTypeOf("function");
    first?.();
    expect(acquireRunLease(dir, "a")).toBeUndefined();
    other?.();
    next?.();
  });
  it("reclaims a dead local runner but not a remote owner", () => {
    acquireRunLease(dir, "a");
    const running = join(dir, "running");
    const [name] = readdirSync(running);
    if (!name) throw new Error("Lease missing");
    const file = join(running, name);
    writeFileSync(file, JSON.stringify({ hostname: "other-host", pid: 123 }));
    expect(() => acquireRunLease(dir, "a")).toThrow(/Cannot verify/);
    writeFileSync(file, JSON.stringify({ hostname: hostname(), pid: 123 }));
    vi.spyOn(process, "kill").mockImplementation(() => {
      throw Object.assign(new Error("not running"), { code: "ESRCH" });
    });
    expect(acquireRunLease(dir, "a")).toBeTypeOf("function");
  });
});
