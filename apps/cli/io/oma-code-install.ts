import { spawnSync } from "node:child_process";
import { randomUUID } from "node:crypto";
import {
  chmodSync,
  closeSync,
  existsSync,
  lstatSync,
  mkdirSync,
  openSync,
  readdirSync,
  readSync,
  renameSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { join, sep } from "node:path";
import { setTimeout } from "node:timers/promises";
import { gunzipSync } from "node:zlib";
import {
  OMA_CODE_PROGRAM,
  omaCodeVersions,
} from "../../../.agents/hooks/core/oma-code.js";
import pinned from "../../../.agents/hooks/core/oma-code.json";
import { sha256Hex } from "../utils/hash.js";
import { supportsHookFront } from "../utils/hook-protocol.js";
import { atomicWriteFileSync } from "../utils/safe-write.js";
import { listProcesses } from "./process-list.js";
import { isOutdated } from "./self-update.js";
import { describeError, fetchBinary } from "./tarball.js";

/** A program, packed with gzip. */
interface Download {
  url: string;
  sha256: string;
}

/** What the release of oma-code writes into oma-code.json. */
export interface OmaCodeRelease {
  versions: { "oma-code": string };
  platforms: Partial<Record<string, { "oma-code": Download }>>;
}

/** What starts a program made for glibc, on x64 and on arm64. */
const GLIBC_LOADERS = [
  "\0/lib64/ld-linux-x86-64.so.2\0",
  "\0/lib/ld-linux-aarch64.so.1\0",
];

/**
 * Like `darwin-arm64`. `linux-x64-musl` is a Linux without glibc at its usual
 * place, like Alpine and NixOS. The program that runs this shows which one it
 * is: the beginning of its file names the loader that has started it.
 */
function platformName(): string {
  const name = `${process.platform}-${process.arch}`;
  if (process.platform !== "linux") return name;
  const file = openSync(process.execPath, "r");
  try {
    const start = Buffer.alloc(4096);
    readSync(file, start);
    const hasGlibc = GLIBC_LOADERS.some((loader) => start.includes(loader));
    return hasGlibc ? name : `${name}-musl`;
  } finally {
    closeSync(file);
  }
}

async function download({ url, sha256 }: Download): Promise<Buffer> {
  const source = `oma-code from ${new URL(url).host}`;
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
  return gunzipSync(bytes);
}

const isComplete = (folder: string) =>
  existsSync(join(folder, OMA_CODE_PROGRAM));

// Also check a cached program and the winner of a concurrent installation.
// Merely having the right directory name does not establish the protocol.
function enableHookFront(folder: string, version: string, marker: string) {
  if (!supportsHookFront(version)) return;
  const program = join(folder, OMA_CODE_PROGRAM);
  if (!lstatSync(program).isFile()) return;
  const { status, stdout } = spawnSync(program, ["--version"], {
    encoding: "utf8",
    stdio: ["ignore", "pipe", "ignore"],
    windowsHide: true,
    timeout: 3000,
  });
  if (status === 0 && stdout.trim() === `oma-code ${version}`)
    atomicWriteFileSync(marker, `${version}\n`);
}

/** Give a complete folder its name. Another process can be first with its own. */
async function publish(made: string, folder: string): Promise<void> {
  // Windows refuses it as long as a virus scanner reads one of the new files.
  for (let triesLeft = 50; !isComplete(folder); triesLeft--) {
    try {
      // A version that lost its program.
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
 * Fetch oma-code, unless this version is there, and remove older versions. A
 * version is there completely or not at all, also when two of these run at the
 * same time.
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
  // Disarm stale wrappers even on a downgrade or failed download.
  const marker = join(versions, "hook-v2");
  for (const path of [join(versions, "hook-v1"), marker]) {
    try {
      rmSync(path, { force: true });
    } catch {
      // Try the other marker independently.
    }
  }
  if (!isComplete(folder)) {
    const platform = platformName();
    const downloads = release.platforms[platform];
    if (!downloads)
      throw new Error(
        `There is no oma-code for ${platform} yet. Choose another code_intelligence provider, or set OMA_CODE_BIN to a program that you built.`,
      );
    onProgress(`Fetching oma-code ${version}.`);
    const program = await download(downloads["oma-code"]);
    const made = join(versions, `.${randomUUID()}`);
    try {
      mkdirSync(made, { recursive: true });
      writeFileSync(join(made, OMA_CODE_PROGRAM), program);
      chmodSync(join(made, OMA_CODE_PROGRAM), 0o755);
      await publish(made, folder);
    } finally {
      rmSync(made, { recursive: true, force: true, maxRetries: 10 });
    }
  }
  try {
    if (!existsSync(marker)) enableHookFront(folder, version, marker);
  } catch {
    // Optional acceleration. The wrapper can still run Node directly.
  }
  try {
    removeOlder(versions, version);
  } catch {
    // The next update tries again.
  }
}
