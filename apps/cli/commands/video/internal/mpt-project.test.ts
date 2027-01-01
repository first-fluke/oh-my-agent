import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { runCapture } from "./exec.js";
import {
  defaultMptCacheDir,
  getMptProjectStatus,
  installMptProject,
  MPT_COMMIT,
  MPT_REPO_URL,
  mptVenvPython,
} from "./mpt-project.js";

vi.mock("./exec.js", () => ({ runCapture: vi.fn() }));

// Regression test for FIX 2: mptVenvPython must return the correct interpreter
// path for each platform. On win32 the venv layout is Scripts\python.exe; on
// POSIX it is bin/python.
describe("mptVenvPython platform branch", () => {
  const originalPlatform = process.platform;

  beforeEach(() => {
    vi.resetModules();
  });

  afterEach(() => {
    // Restore the real platform descriptor after each test.
    Object.defineProperty(process, "platform", {
      value: originalPlatform,
      configurable: true,
    });
  });

  it("returns the POSIX path on linux/darwin", () => {
    Object.defineProperty(process, "platform", {
      value: "linux",
      configurable: true,
    });
    const result = mptVenvPython("/some/mpt");
    expect(result).toBe(path.join("/some/mpt", ".venv", "bin", "python"));
    expect(result).not.toContain("Scripts");
    expect(result).not.toContain(".exe");
  });

  it("returns the Windows path on win32", () => {
    Object.defineProperty(process, "platform", {
      value: "win32",
      configurable: true,
    });
    const result = mptVenvPython("C:\\mpt");
    expect(result).toBe(path.join("C:\\mpt", ".venv", "Scripts", "python.exe"));
    expect(result).toContain("Scripts");
    expect(result).toContain("python.exe");
  });

  it("uses platform from process.platform at call time (not module load time)", () => {
    // Verify the branch reads process.platform dynamically on each invocation.
    Object.defineProperty(process, "platform", {
      value: "darwin",
      configurable: true,
    });
    const posix = mptVenvPython("/dir");

    Object.defineProperty(process, "platform", {
      value: "win32",
      configurable: true,
    });
    const win = mptVenvPython("/dir");

    expect(posix).not.toBe(win);
    expect(posix).toContain("bin");
    expect(win).toContain("Scripts");
  });
});

describe("the MoneyPrinterTurbo version", () => {
  let home: string;

  beforeEach(() => {
    home = mkdtempSync(path.join(os.tmpdir(), "oma-mpt-project-"));
    vi.stubEnv("HOME", home);
    vi.stubEnv("USERPROFILE", home);
    vi.stubEnv("OMA_VIDEO_MPT_DIR", "");
    vi.mocked(runCapture)
      .mockReset()
      .mockResolvedValue({ code: 0, stdout: "", stderr: "" });
  });

  afterEach(() => {
    vi.unstubAllEnvs();
    rmSync(home, { recursive: true, force: true });
  });

  /** A checkout with a venv, as an older oma left it. */
  function checkOut(dir: string): string {
    for (const file of [
      path.join(dir, "app", "services", "task.py"),
      mptVenvPython(dir),
    ]) {
      mkdirSync(path.dirname(file), { recursive: true });
      writeFileSync(file, "");
    }
    return dir;
  }

  const commands = () =>
    vi.mocked(runCapture).mock.calls.map(([bin, args]) => [bin, ...args]);

  it("moves an older checkout in the cache to the version oma is made for", async () => {
    const dir = checkOut(defaultMptCacheDir());
    expect(getMptProjectStatus()).toEqual({
      dir,
      installed: false,
      venvPython: null,
    });

    expect(await installMptProject()).toMatchObject({ ok: true, dir });
    expect(commands()).toEqual([
      ["git", "init", "--quiet"],
      ["git", "fetch", "--depth", "1", MPT_REPO_URL, MPT_COMMIT],
      ["git", "checkout", "--quiet", "--detach", "FETCH_HEAD"],
      // The lock file of MPT names every package with its version and hash.
      ["uv", "sync", "--frozen", "--no-dev", "--python", "3.13"],
    ]);
    expect(getMptProjectStatus()).toEqual({
      dir,
      installed: true,
      venvPython: mptVenvPython(dir),
    });
  });

  it("does not count a broken install as installed", async () => {
    checkOut(defaultMptCacheDir());
    vi.mocked(runCapture).mockImplementation(async (bin) =>
      bin === "uv"
        ? { code: 2, stdout: "", stderr: "no space left on device" }
        : { code: 0, stdout: "", stderr: "" },
    );
    expect(await installMptProject()).toMatchObject({
      ok: false,
      detail: "uv sync exit 2: no space left on device",
    });
    expect(getMptProjectStatus().installed).toBe(false);
  });

  it("leaves a checkout alone that OMA_VIDEO_MPT_DIR names", async () => {
    const dir = checkOut(path.join(home, "my-mpt"));
    vi.stubEnv("OMA_VIDEO_MPT_DIR", dir);
    expect(getMptProjectStatus()).toMatchObject({ dir, installed: true });
    expect(await installMptProject()).toMatchObject({ ok: true, dir });
    expect(commands()).toEqual([]);
  });
});
