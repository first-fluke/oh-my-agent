import { randomUUID } from "node:crypto";
import {
  chmodSync,
  closeSync,
  existsSync,
  mkdirSync,
  openSync,
  readdirSync,
  readSync,
  renameSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, sep } from "node:path";
import { setTimeout } from "node:timers/promises";
import {
  OMA_CODE_PROGRAM,
  omaCodeVersions,
} from "../../.agents/hooks/core/oma-code.js";
import pinned from "../../.agents/hooks/core/oma-code.json";
import { type PackedFile, readTarGz, readZip } from "../utils/archives.js";
import { sha256Hex } from "../utils/hash.js";
import { listProcesses } from "./process-list.js";
import { isOutdated } from "./self-update.js";
import { describeError, fetchBinary } from "./tarball.js";

const EXE = process.platform === "win32" ? ".exe" : "";

/** Each program, and where oma-code looks for it: beside itself. */
const PROGRAMS = {
  "oma-code": OMA_CODE_PROGRAM,
  tsrs: `tsrs/tsrs${EXE}`,
  // The compiler of oma-code 0.2, as long as oma-code.json names that.
  tsc: `tsc/lib/tsc${EXE}`,
  ty: `ty/ty${EXE}`,
};
type Program = keyof typeof PROGRAMS;
const NAMES = Object.keys(PROGRAMS) as Program[];

/**
 * What the release of oma-code writes into oma-code.json. It was tested with
 * exactly these compilers, so its version stands for all three programs.
 */
export interface OmaCodeRelease {
  versions: { "oma-code": string } & Partial<Record<Program, string>>;
  platforms: Partial<
    Record<string, Partial<Record<Program, { url: string; sha256: string }>>>
  >;
}

/** What starts a program made for glibc, on x64 and on arm64. */
const GLIBC_LOADERS = [
  "\0/lib64/ld-linux-x86-64.so.2\0",
  "\0/lib/ld-linux-aarch64.so.1\0",
];

/** `tsrs` starts with glibc 2.34 and newer: Debian 12, Ubuntu 22.04, RHEL 9. */
const GLIBC_MINOR = 34;

/** Does this Linux have that glibc at its usual place? */
function hasGlibc(): boolean {
  // The program that runs this shows whether there is one: the beginning of its
  // file names the loader that has started it.
  const start = Buffer.alloc(4096);
  const file = openSync(process.execPath, "r");
  try {
    readSync(file, start);
  } finally {
    closeSync(file);
  }
  if (!GLIBC_LOADERS.some((loader) => start.includes(loader))) return false;
  // Otherwise Node asks for the names of all open connections, and that can
  // take seconds. The types do not know this property yet.
  Object.assign(process.report, { excludeNetwork: true });
  const report = process.report.getReport() as {
    header?: { glibcVersionRuntime?: string };
  };
  const version = report.header?.glibcVersionRuntime;
  return !version || Number(version.split(".")[1]) >= GLIBC_MINOR;
}

/**
 * Like `darwin-arm64`. `linux-x64-musl` is a Linux without glibc, like Alpine
 * and NixOS, or with an old one, like Debian 11. The programs for it need none.
 */
function platformName(): string {
  const name = `${process.platform}-${process.arch}`;
  return process.platform !== "linux" || hasGlibc() ? name : `${name}-musl`;
}

async function download(
  name: Program,
  { url, sha256 }: { url: string; sha256: string },
): Promise<Buffer> {
  const source = `${name} from ${new URL(url).host}`;
  const bytes = await fetchBinary(url).catch((error) => {
    throw new Error(
      `Could not fetch ${source} (${describeError(error)}). Run \`oma code install\` to try again.`,
    );
  });
  const found = sha256Hex(bytes);
  if (found !== sha256)
    throw new Error(
      `Refused ${source}: its SHA-256 is ${found}, and this OMA expects ${sha256}.`,
    );
  return bytes;
}

/** The files that count in a download, by their place beside oma-code. */
function unpack(name: Program, bytes: Buffer): PackedFile[] {
  switch (name) {
    case "oma-code":
      return [[PROGRAMS[name], bytes]];
    // An npm package: the compiler and the library of types that it reads. For
    // Windows it also has a copy of the compiler with another name.
    case "tsrs":
    case "tsc":
      return readTarGz(bytes)
        .filter(([path]) => path !== "package/tsgo.exe")
        .map(([path, data]) => [path.replace(/^package\//, `${name}/`), data]);
    // A Python wheel.
    case "ty":
      return readZip(bytes)
        .filter(([path]) => path.endsWith(`/scripts/ty${EXE}`))
        .map(([, data]) => [PROGRAMS[name], data]);
  }
}

const isComplete = (folder: string, names: Program[]) =>
  names.every((name) => existsSync(join(folder, PROGRAMS[name])));

/** Give a complete folder its name. Another process can be first with its own. */
async function publish(
  made: string,
  folder: string,
  names: Program[],
): Promise<void> {
  // Windows refuses it as long as a virus scanner reads one of the new files.
  for (let triesLeft = 50; !isComplete(folder, names); triesLeft--) {
    try {
      // A version that lost one of its programs.
      rmSync(folder, { recursive: true, force: true });
      renameSync(made, folder);
    } catch (error) {
      if (triesLeft === 0) throw error;
      await setTimeout(200);
    }
  }
}

const DAY_MS = 24 * 60 * 60 * 1000;

/** Remove older versions, except those that a process still runs from. */
function removeOlder(versions: string, current: string): void {
  // Left behind by an installation that was killed.
  const isAbandoned = (name: string) =>
    name.startsWith(".") &&
    Date.now() - statSync(join(versions, name)).mtimeMs > DAY_MS;
  const older = readdirSync(versions).filter(
    (name) => isOutdated(name, current) || isAbandoned(name),
  );
  if (older.length === 0) return;
  const running = process.platform === "win32" ? "" : listProcesses();
  for (const name of older) {
    const folder = join(versions, name);
    if (running.includes(folder + sep)) continue;
    try {
      // First the program: Windows refuses this while it runs, and without it
      // nobody starts this version any more.
      rmSync(join(folder, OMA_CODE_PROGRAM), { force: true });
      rmSync(folder, { recursive: true, force: true });
    } catch {
      // The next update tries again.
    }
  }
}

/**
 * Fetch oma-code and the compilers it starts, unless this version is there, and
 * remove older versions. A version is there completely or not at all, also when
 * two of these run at the same time.
 *
 * @throws with a message for the user when there is no oma-code afterwards.
 */
export async function installOmaCode(
  onProgress: (message: string) => void = () => {},
  release: OmaCodeRelease = pinned,
): Promise<void> {
  const version = release.versions["oma-code"];
  const versions = omaCodeVersions();
  const folder = join(versions, version);
  const names = NAMES.filter((name) => release.versions[name]);
  if (!isComplete(folder, names)) {
    const platform = platformName();
    const downloads = release.platforms[platform];
    if (!downloads)
      throw new Error(
        `There is no oma-code for ${platform} yet. Choose another code_intelligence provider, or set OMA_CODE_BIN to a program that you built.`,
      );
    onProgress(`Fetching oma-code ${version} and the compilers it starts.`);
    const files = await Promise.all(
      names.map(async (name) => {
        const pin = downloads[name];
        if (!pin) throw new Error(`This OMA has no ${name} for ${platform}.`);
        return unpack(name, await download(name, pin));
      }),
    );
    const made = join(versions, `.${randomUUID()}`);
    try {
      for (const [path, data] of files.flat()) {
        mkdirSync(dirname(join(made, path)), { recursive: true });
        writeFileSync(join(made, path), data);
      }
      for (const name of names) chmodSync(join(made, PROGRAMS[name]), 0o755);
      await publish(made, folder, names);
    } finally {
      rmSync(made, { recursive: true, force: true, maxRetries: 10 });
    }
  }
  try {
    removeOlder(versions, version);
  } catch {
    // They only take space.
  }
}
