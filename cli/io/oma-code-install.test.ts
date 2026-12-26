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
import { NPM_PACKAGE, TY_WHEEL } from "../__tests__/oma-code-packages.js";
import { sha256Hex } from "../utils/hash.js";
import { installOmaCode, type OmaCodeRelease } from "./oma-code-install.js";

const isWindows = process.platform === "win32";
const EXE = isWindows ? ".exe" : "";
const DOWNLOADS = {
  "oma-code": Buffer.from("the program"),
  tsrs: NPM_PACKAGE,
  tsc: NPM_PACKAGE,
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
  let pins: Record<"oma-code" | "tsrs" | "ty", { url: string; sha256: string }>;

  beforeAll(async () => {
    server.listen(0, "127.0.0.1");
    await once(server, "listening");
  });
  beforeEach(() => {
    home = mkdtempSync(join(tmpdir(), "oma-code-"));
    vi.stubEnv("OMA_HOME", home);
    versions = omaCodeVersions();
    pins = { "oma-code": pin("oma-code"), tsrs: pin("tsrs"), ty: pin("ty") };
    release = {
      versions: { "oma-code": "0.2.0", tsrs: "7.1.0", ty: "1.5.0" },
      platforms: { [`${process.platform}-${process.arch}`]: pins },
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

  it("puts the program and its compilers where the program looks for them", async () => {
    const onProgress = vi.fn();
    await install(onProgress);

    const text = (path: string) =>
      readFileSync(join(versions, "0.2.0", path), "utf8");
    expect(text(OMA_CODE_PROGRAM)).toBe("the program");
    expect(text(`tsrs/tsrs${EXE}`)).toBe("tsrs");
    expect(text("tsrs/package.json")).toBe("{}");
    expect(text(`ty/ty${EXE}`)).toBe("ty ".repeat(30));
    // The same program once more.
    expect(existsSync(join(versions, "0.2.0", "tsrs", "tsgo.exe"))).toBe(false);
    expect(onProgress).toHaveBeenCalledOnce();

    await install(onProgress);
    expect(onProgress).toHaveBeenCalledOnce();
  });

  it("installs a release with the compiler before that one", async () => {
    const { tsrs: _, ...others } = pins;
    release.versions = { "oma-code": "0.1.0", tsc: "7.0.2", ty: "1.5.0" };
    release.platforms = {
      [`${process.platform}-${process.arch}`]: { ...others, tsc: pin("tsc") },
    };
    await install();
    expect(readdirSync(join(versions, "0.1.0")).sort()).toEqual([
      OMA_CODE_PROGRAM,
      "tsc",
      "ty",
    ]);
    expect(existsSync(join(versions, "0.1.0", "tsc", "lib", `tsc${EXE}`))).toBe(
      true,
    );
  });

  it("leaves one complete version when two run at the same time", async () => {
    await Promise.all([install(), install()]);
    expect(readdirSync(versions)).toEqual(["0.2.0"]);
  });

  it("fetches a version again that lost a program", async () => {
    await install();
    const ty = join(versions, "0.2.0", "ty", `ty${EXE}`);
    rmSync(ty);
    await install();
    expect(existsSync(ty)).toBe(true);
  });

  it("refuses a file with another hash and keeps nothing of it", async () => {
    pins.ty.sha256 = "0".repeat(64);
    await expect(install()).rejects.toThrow(
      `Refused ty from 127.0.0.1:${(server.address() as AddressInfo).port}: its SHA-256 is ${sha256Hex(TY_WHEEL)}`,
    );
    expect(existsSync(versions)).toBe(false);
  });

  it("says what could not be fetched and what to do", async () => {
    pins.tsrs.url += "-gone";
    await expect(install()).rejects.toThrow(
      /^Could not fetch tsrs from [\d.:]+ \(HTTP 503\)\. Run `oma code install`/,
    );
  });

  it("names a platform that has no oma-code", async () => {
    release.platforms = {};
    await expect(install()).rejects.toThrow(
      `There is no oma-code for ${process.platform}-${process.arch} yet.`,
    );
  });

  it.each([
    ["Debian 13 on x64", "/lib64/ld-linux-x86-64.so.2", "2.41", ""],
    ["Debian 12 on arm64", "/lib/ld-linux-aarch64.so.1", "2.36", ""],
    ["Debian 11 on x64", "/lib64/ld-linux-x86-64.so.2", "2.31", "-musl"],
    ["Alpine", "/lib/ld-musl-x86_64.so.1", undefined, "-musl"],
    ["NixOS", "/nix/store/1-glibc/lib/ld-linux-aarch64.so.1", "2.42", "-musl"],
  ])("knows %s by what runs OMA", async (_, loader, glibc, suffix) => {
    const node = join(home, "node");
    writeFileSync(node, `ELF\0${loader}\0and the rest`);
    vi.spyOn(process, "platform", "get").mockReturnValue("linux");
    vi.spyOn(process, "execPath", "get").mockReturnValue(node);
    vi.spyOn(process.report, "getReport").mockImplementation(() => {
      expect(process.report).toHaveProperty("excludeNetwork", true);
      return { header: { glibcVersionRuntime: glibc } };
    });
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
