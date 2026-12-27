import { spawn } from "node:child_process";
import { once } from "node:events";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  symlinkSync,
  utimesSync,
  writeFileSync,
} from "node:fs";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { gzipSync } from "node:zlib";
import {
  afterAll,
  afterEach,
  beforeAll,
  beforeEach,
  describe,
  expect,
  it,
  vi,
} from "vitest";
import {
  OMA_CODE_PROGRAM,
  omaCodeVersions,
} from "../../.agents/hooks/core/oma-code.js";
import { sha256Hex } from "../utils/hash.js";
import { installOmaCode, type OmaCodeRelease } from "./oma-code-install.js";

const isWindows = process.platform === "win32";
const EXE = isWindows ? ".exe" : "";
const PACKED = gzipSync("the program");

describe("installOmaCode", () => {
  const server = createServer((request, reply) => {
    reply.statusCode = request.url === "/oma-code.gz" ? 200 : 503;
    reply.end(PACKED);
  });
  let home: string;
  let versions: string;
  let release: OmaCodeRelease;
  let program: { url: string; sha256: string };

  beforeAll(async () => {
    server.listen(0, "127.0.0.1");
    await once(server, "listening");
  });
  beforeEach(() => {
    home = mkdtempSync(join(tmpdir(), "oma-code-"));
    vi.stubEnv("OMA_HOME", home);
    versions = omaCodeVersions();
    program = {
      url: `http://127.0.0.1:${(server.address() as AddressInfo).port}/oma-code.gz`,
      sha256: sha256Hex(PACKED),
    };
    release = {
      versions: { "oma-code": "0.2.0" },
      platforms: {
        [`${process.platform}-${process.arch}`]: { "oma-code": program },
      },
    };
  });
  afterEach(() => {
    vi.unstubAllEnvs();
    vi.restoreAllMocks();
    rmSync(home, { recursive: true, force: true, maxRetries: 10 });
  });
  afterAll(() => {
    server.close();
  });

  const install = (onProgress?: (message: string) => void) =>
    installOmaCode(onProgress, release);

  it("fetches a packed program once", async () => {
    const onProgress = vi.fn();
    await install(onProgress);
    const folder = join(versions, "0.2.0");
    expect(readdirSync(folder)).toEqual([OMA_CODE_PROGRAM]);
    expect(readFileSync(join(folder, OMA_CODE_PROGRAM), "utf8")).toBe(
      "the program",
    );
    expect(onProgress).toHaveBeenCalledOnce();

    await install(onProgress);
    expect(onProgress).toHaveBeenCalledOnce();
  });

  it("leaves one complete version when two run at the same time", async () => {
    await Promise.all([install(), install()]);
    expect(readdirSync(versions)).toEqual(["0.2.0"]);
  });

  it("publishes the hook version only after installing a capable release", async () => {
    const marker = join(versions, "hook-v1");
    release.versions["oma-code"] = "0.3.3";
    await install();
    expect(existsSync(marker)).toBe(false);
    release.versions["oma-code"] = "0.3.4";
    program.sha256 = "0".repeat(64);
    await expect(install()).rejects.toThrow("Refused");
    expect(existsSync(marker)).toBe(false);
    program.sha256 = sha256Hex(PACKED);
    await install();
    expect(readFileSync(marker, "utf8")).toBe("0.3.4\n");
    rmSync(marker);
    await install();
    expect(readFileSync(marker, "utf8")).toBe("0.3.4\n");
  });

  it("fetches a version again that lost its program", async () => {
    await install();
    const file = join(versions, "0.2.0", OMA_CODE_PROGRAM);
    rmSync(file);
    await install();
    expect(existsSync(file)).toBe(true);
  });

  it("refuses a file with another hash and keeps nothing of it", async () => {
    program.sha256 = "0".repeat(64);
    await expect(install()).rejects.toThrow(
      `Refused oma-code from 127.0.0.1:${(server.address() as AddressInfo).port}: its SHA-256 is ${sha256Hex(PACKED)}`,
    );
    expect(existsSync(versions)).toBe(false);
  });

  it("says what could not be fetched and what to do", async () => {
    program.url += "-gone";
    await expect(install()).rejects.toThrow(
      /^Could not fetch oma-code from [\d.:]+ \(HTTP 503\)\. Run `oma code install`/,
    );
  });

  it("names a platform that has no oma-code", async () => {
    release.platforms = {};
    await expect(install()).rejects.toThrow(
      `There is no oma-code for ${process.platform}-${process.arch} yet.`,
    );
  });

  it.each([
    ["Debian on x64", "/lib64/ld-linux-x86-64.so.2", ""],
    ["Debian on arm64", "/lib/ld-linux-aarch64.so.1", ""],
    ["Alpine", "/lib/ld-musl-x86_64.so.1", "-musl"],
    ["NixOS", "/nix/store/1-glibc/lib/ld-linux-aarch64.so.1", "-musl"],
  ])("knows %s by the loader of Node", async (_, loader, suffix) => {
    const node = join(home, "node");
    writeFileSync(node, `ELF\0${loader}\0and the rest`);
    vi.spyOn(process, "platform", "get").mockReturnValue("linux");
    vi.spyOn(process, "execPath", "get").mockReturnValue(node);
    release.platforms = {};
    await expect(install()).rejects.toThrow(
      `There is no oma-code for linux-${process.arch}${suffix} yet.`,
    );
  });

  it("removes older versions and what a killed installation left", async () => {
    for (const name of ["0.1.0", "0.3.0", ".fresh", ".old"])
      mkdirSync(join(versions, name), { recursive: true });
    utimesSync(join(versions, ".old"), 0, 0);
    await install();
    expect(readdirSync(versions).sort()).toEqual([".fresh", "0.2.0", "0.3.0"]);
  });

  it("keeps an older version until no program runs from it", async () => {
    const program = join(versions, "0.1.0", OMA_CODE_PROGRAM);
    mkdirSync(dirname(program), { recursive: true });
    if (isWindows) copyFileSync(process.execPath, program);
    else symlinkSync(process.execPath, program);
    const running = spawn(
      program,
      ["-e", "console.log(1); setInterval(() => {}, 1000)"],
      { stdio: ["ignore", "pipe", "ignore"] },
    );
    await once(running.stdout, "data");

    const compiler = join(versions, "0.1.0", "ty", `ty${EXE}`);
    mkdirSync(dirname(compiler));
    writeFileSync(compiler, "ty");

    await install();
    expect([program, compiler].filter(existsSync)).toHaveLength(2);

    running.kill();
    await once(running, "exit");
    // Windows can need a moment until the file is free.
    await vi.waitFor(async () => {
      await install();
      expect(readdirSync(versions)).toEqual(["0.2.0"]);
    }, 10_000);
  });
});
