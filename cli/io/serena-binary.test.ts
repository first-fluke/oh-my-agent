import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("node:child_process", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:child_process")>();
  return { ...actual, execFileSync: vi.fn() };
});
// The machine that runs this may have a real serena on PATH.
vi.mock("../utils/find-executable.js", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../utils/find-executable.js")>()),
  findExecutable: vi.fn(),
}));

import { execFileSync } from "node:child_process";
import { findExecutable } from "../utils/find-executable.js";
import { probeSerenaBinary } from "./serena/binary.js";
import {
  ensureSerenaBinary,
  isUvAvailable,
  SERENA_INSTALL_HINT,
} from "./serena.js";

const mockExec = vi.mocked(execFileSync);
const mockFind = vi.mocked(findExecutable);
const SERENA_PATH = "/home/someone/.local/bin/serena";

/** A successful probe — execFileSync returns stdout (string with stdio:ignore). */
function ok(): string {
  return "";
}
function fail(): never {
  throw new Error("ENOENT: command not found");
}
/** What Node throws when it stops a command at the end of its `timeout`. */
function timeOut(): never {
  throw Object.assign(new Error("spawnSync serena ETIMEDOUT"), {
    code: "ETIMEDOUT",
  });
}
/** What Node throws when a command ends with exit code 1. */
function exitWithError(): never {
  throw Object.assign(new Error("Command failed: serena --version"), {
    status: 1,
  });
}

describe("serena binary helpers", () => {
  beforeEach(() => {
    mockExec.mockReset();
  });

  it("isUvAvailable reflects the probe result", () => {
    mockExec.mockReturnValueOnce(ok());
    expect(isUvAvailable()).toBe(true);
  });

  it("SERENA_INSTALL_HINT is the uv tool install command", () => {
    expect(SERENA_INSTALL_HINT).toBe(
      "uv tool install -p 3.13 serena-agent@latest",
    );
  });
});

describe("probeSerenaBinary", () => {
  beforeEach(() => {
    mockExec.mockReset();
    mockFind.mockReset();
  });

  it("reads the version", () => {
    mockExec.mockReturnValueOnce("Serena 2.1.0\n");
    expect(probeSerenaBinary()).toEqual({
      status: "read",
      version: "Serena 2.1.0",
    });
  });

  it("gives a cold start more than the 8.8 s that one took", () => {
    mockExec.mockReturnValueOnce("Serena 2.1.0\n");
    probeSerenaBinary();
    expect(mockExec).toHaveBeenCalledWith(
      "serena",
      ["--version"],
      expect.objectContaining({ timeout: 20_000 }),
    );
  });

  it("says that the check did not finish when Serena is on PATH", () => {
    mockExec.mockImplementationOnce(timeOut);
    mockFind.mockReturnValue(SERENA_PATH);
    expect(probeSerenaBinary()).toEqual({
      status: "unchecked",
      timedOut: true,
      message: `Serena is installed (${SERENA_PATH}), but \`serena --version\` did not finish within 20 seconds, so its version was not checked.`,
    });
  });

  it("says that the check failed when Serena is on PATH", () => {
    mockExec.mockImplementationOnce(exitWithError);
    mockFind.mockReturnValue(SERENA_PATH);
    expect(probeSerenaBinary()).toEqual({
      status: "unchecked",
      timedOut: false,
      message: `Serena is installed (${SERENA_PATH}), but \`serena --version\` failed, so its version was not checked.`,
    });
  });

  it("calls Serena missing only when it is not on PATH", () => {
    mockExec.mockImplementationOnce(fail);
    mockFind.mockReturnValue(undefined);
    expect(probeSerenaBinary()).toEqual({ status: "missing" });
    expect(mockFind).toHaveBeenCalledWith("serena");
  });
});

describe("ensureSerenaBinary", () => {
  beforeEach(() => {
    mockExec.mockReset();
    mockFind.mockReset();
  });

  it("returns present when serena is already on PATH (no install attempted)", () => {
    mockExec.mockReturnValueOnce("Serena 2.1.0\n");
    const onInstallStart = vi.fn();

    expect(ensureSerenaBinary({ onInstallStart })).toEqual({
      status: "present",
    });
    expect(mockExec).toHaveBeenCalledTimes(1);
    expect(onInstallStart).not.toHaveBeenCalled();
  });

  it("returns incompatible when Serena v1 is on PATH and auto-update is disabled", () => {
    mockExec.mockReturnValueOnce("Serena 1.8.0\n");
    expect(ensureSerenaBinary({ autoUpdate: false })).toEqual({
      status: "incompatible",
      version: "Serena 1.8.0",
    });
    expect(mockExec).toHaveBeenCalledTimes(1);
  });

  it("upgrades Serena v1 and confirms the new version on PATH", () => {
    mockExec
      .mockReturnValueOnce("Serena 1.8.0")
      .mockReturnValueOnce(ok())
      .mockReturnValueOnce("Serena 2.1.0");
    expect(ensureSerenaBinary({ autoUpdate: true })).toEqual({
      status: "upgraded",
    });
    expect(mockExec.mock.calls[1]?.slice(0, 2)).toEqual([
      "uv",
      ["tool", "upgrade", "serena-agent"],
    ]);
  });

  it("reports when upgrading succeeds but PATH still resolves to Serena v1", () => {
    mockExec
      .mockReturnValueOnce("Serena 1.8.0")
      .mockReturnValueOnce(ok())
      .mockReturnValueOnce("Serena 1.8.0");
    expect(ensureSerenaBinary({ autoUpdate: true })).toEqual({
      status: "incompatible",
      version: "Serena 1.8.0",
    });
  });

  it("installs via uv when serena is missing but uv is present", () => {
    mockExec
      .mockImplementationOnce(fail) // serena --version → missing
      .mockReturnValueOnce(ok()) // uv --version → present
      .mockReturnValueOnce(ok()) // uv tool install → success
      .mockReturnValueOnce("Serena 2.1.0"); // serena --version → now runnable
    const onInstallStart = vi.fn();

    expect(ensureSerenaBinary({ onInstallStart })).toEqual({
      status: "installed",
    });
    expect(onInstallStart).toHaveBeenCalledTimes(1);
    // Third call is the install with the documented args.
    const installCall = mockExec.mock.calls[2];
    expect(installCall?.[0]).toBe("uv");
    expect(installCall?.[1]).toEqual([
      "tool",
      "install",
      "-p",
      "3.13",
      "serena-agent@latest",
    ]);
  });

  it("reports when uv installs serena but the binary is still not on PATH", () => {
    mockExec
      .mockImplementationOnce(fail) // serena --version → missing
      .mockReturnValueOnce(ok()) // uv --version → present
      .mockReturnValueOnce(ok()) // uv tool install → success
      .mockImplementationOnce(fail); // serena --version → still missing

    expect(ensureSerenaBinary()).toEqual({
      status: "installed-not-on-path",
    });
  });

  it("does not install Serena again when its check ran out of time", () => {
    mockExec.mockImplementationOnce(timeOut);
    mockFind.mockReturnValue(SERENA_PATH);
    const onInstallStart = vi.fn();

    expect(ensureSerenaBinary({ autoUpdate: true, onInstallStart })).toEqual(
      expect.objectContaining({ status: "unchecked", timedOut: true }),
    );
    expect(mockExec).toHaveBeenCalledTimes(1);
    expect(onInstallStart).not.toHaveBeenCalled();
  });

  it("lets uv repair a Serena on PATH whose check failed", () => {
    mockFind.mockReturnValue(SERENA_PATH);
    mockExec
      .mockImplementationOnce(exitWithError) // serena --version → broken
      .mockReturnValueOnce(ok()) // uv --version → present
      .mockReturnValueOnce(ok()) // uv tool install → success
      .mockReturnValueOnce("Serena 2.1.0"); // serena --version → repaired

    expect(ensureSerenaBinary()).toEqual({ status: "installed" });
  });

  it("does not call a Serena on PATH missing when uv cannot repair it", () => {
    mockExec.mockImplementation(exitWithError); // serena and uv both fail
    mockFind.mockReturnValue(SERENA_PATH);
    expect(ensureSerenaBinary()).toEqual(
      expect.objectContaining({ status: "unchecked", timedOut: false }),
    );
  });

  it("does not report a new Serena as off PATH when its first check is slow", () => {
    mockFind.mockReturnValueOnce(undefined).mockReturnValueOnce(SERENA_PATH);
    mockExec
      .mockImplementationOnce(fail) // serena --version → missing
      .mockReturnValueOnce(ok()) // uv --version → present
      .mockReturnValueOnce(ok()) // uv tool install → success
      .mockImplementationOnce(timeOut); // serena --version → cold start

    expect(ensureSerenaBinary()).toEqual(
      expect.objectContaining({ status: "unchecked", timedOut: true }),
    );
  });

  it("does not call a version that it cannot parse outdated", () => {
    mockExec.mockReturnValueOnce("unrecognized\n");
    expect(ensureSerenaBinary({ autoUpdate: true })).toEqual({
      status: "present",
    });
  });

  it("returns uv-missing when neither serena nor uv is available", () => {
    mockExec.mockImplementation(fail); // every probe fails
    expect(ensureSerenaBinary()).toEqual({ status: "uv-missing" });
  });

  it("returns install-failed when the uv install errors", () => {
    let call = 0;
    mockExec.mockImplementation(() => {
      call += 1;
      if (call === 1) fail(); // serena --version → missing
      if (call === 2) return ok(); // uv --version → present
      throw new Error("network unreachable"); // uv tool install → fails
    });

    const outcome = ensureSerenaBinary();
    expect(outcome).toMatchObject({
      status: "install-failed",
      error: expect.stringContaining("network unreachable"),
    });
  });
});
