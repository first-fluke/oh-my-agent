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
import { TSC_PACKAGE, TY_WHEEL } from "../__tests__/oma-code-packages.js";
import { sha256Hex } from "../utils/hash.js";
import { installOmaCode, type OmaCodeRelease } from "./oma-code-install.js";

const isWindows = process.platform === "win32";
const EXE = isWindows ? ".exe" : "";
const DOWNLOADS = {
  "oma-code": Buffer.from("the program"),
  "oma-code.gz": gzipSync("the program"),
  tsc: TSC_PACKAGE,
  ty: TY_WHEEL,
};

describe("installOmaCode", () => {
  const server = createServer((request, reply) => {
    const name = request.url?.slice(1) as keyof typeof DOWNLOADS;
    reply.statusCode = name in DOWNLOADS ? 200 : 503;
    reply.end(DOWNLOADS[name]);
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
    program = pin("oma-code");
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

  const pin = (name: keyof typeof DOWNLOADS) => ({
    url: `http://127.0.0.1:${(server.address() as AddressInfo).port}/${name}`,
    sha256: sha256Hex(DOWNLOADS[name]),
  });
  const install = (onProgress?: (message: string) => void) =>
    installOmaCode(onProgress, release);

  it.each([
    ["a program as it is", "oma-code"],
    ["a packed program", "oma-code.gz"],
  ] as const)("fetches %s once", async (_, file) => {
    Object.assign(program, pin(file));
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

  it("puts the compilers that a release names where the program looks for them", async () => {
    release.versions = { "oma-code": "0.1.0", tsc: "7.0.2", ty: "1.5.0" };
    release.platforms = {
      [`${process.platform}-${process.arch}`]: {
        "oma-code": program,
        tsc: pin("tsc"),
        ty: pin("ty"),
      },
    };
    await install();
    const folder = join(versions, "0.1.0");
    const text = (path: string) => readFileSync(join(folder, path), "utf8");
    expect(text(`tsc/lib/tsc${EXE}`)).toBe("tsc");
    expect(text("tsc/package.json")).toBe("{}");
    expect(text(`ty/ty${EXE}`)).toBe("ty ".repeat(30));
    expect(readdirSync(folder).sort()).toEqual([OMA_CODE_PROGRAM, "tsc", "ty"]);
  });

  it("leaves one complete version when two run at the same time", async () => {
    await Promise.all([install(), install()]);
    expect(readdirSync(versions)).toEqual(["0.2.0"]);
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
      `Refused oma-code from 127.0.0.1:${(server.address() as AddressInfo).port}: its SHA-256 is ${sha256Hex("the program")}`,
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
