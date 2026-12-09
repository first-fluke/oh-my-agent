import { execFileSync } from "node:child_process";
import {
  existsSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import https from "node:https";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { REPO } from "../constants/vendors.js";
import pkg from "../package.json";
import { sha256Hex } from "../utils/hash.js";
import { http, isAxiosError } from "./http.js";
import { fetchLatestVersion, PACKAGE_NAME } from "./self-update.js";

/**
 * `release` (default) installs the published `cli-v<version>` release;
 * `main` installs unreleased main-branch content and must be opted into.
 */
export type UpdateChannel = "release" | "main";

/** Where the extracted `.agents/` payload came from. */
export type ExtractedRepoSource =
  | "release-asset"
  | "main-archive"
  | "main-clone";

export interface ExtractedRepo {
  /** Directory whose `.agents/` subtree is the downloaded payload. */
  dir: string;
  cleanup: () => void;
  source: ExtractedRepoSource;
  /** Release the payload is pinned to; null for the explicit main channel. */
  version: string | null;
  /** Notices for the caller to surface (unreleased main-branch content). */
  warnings: string[];
}

export interface DownloadOptions {
  /** Release to install. Defaults to {@link resolveReleaseVersion}. */
  version?: string;
  /** Defaults to `OMA_UPDATE_CHANNEL` (`main` opts in; anything else = release). */
  channel?: UpdateChannel;
}

/**
 * An integrity failure (checksum or version mismatch): the published release
 * itself is inconsistent or tampered.
 */
export class DownloadIntegrityError extends Error {
  constructor(message: string) {
    super(message);
    this.name = "DownloadIntegrityError";
  }
}

export const UPDATE_CHANNEL_ENV = "OMA_UPDATE_CHANNEL";

/** Published by `.github/workflows/release-please.yml` (publish-artifacts). */
export const RELEASE_ASSET_NAME = "agent-skills.tar.gz";

/** Connection timeout — abort if TCP handshake takes longer than this */
const CONNECT_TIMEOUT_MS = 5_000;
/** Total response timeout — abort if entire download takes longer than this */
const RESPONSE_TIMEOUT_MS = 60_000;
const EXTRACT_TIMEOUT_MS = 60_000;
const CLONE_TIMEOUT_MS = 60_000;

const RELEASE_VERSION_RE = /^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/;

const MAIN_ARCHIVE_URLS = [
  `https://api.github.com/repos/${REPO}/tarball/main`,
  `https://codeload.github.com/${REPO}/tar.gz/main`,
  `https://github.com/${REPO}/archive/main.tar.gz`,
];

export function resolveUpdateChannel(
  env: NodeJS.ProcessEnv = process.env,
): UpdateChannel {
  return env[UPDATE_CHANNEL_ENV]?.trim().toLowerCase() === "main"
    ? "main"
    : "release";
}

export function releaseTag(version: string): string {
  return `cli-v${version}`;
}

export function releaseAssetUrls(version: string): {
  archive: string;
  checksum: string;
} {
  const base = `https://github.com/${REPO}/releases/download/${releaseTag(version)}`;
  return {
    archive: `${base}/${RELEASE_ASSET_NAME}`,
    checksum: `${base}/${RELEASE_ASSET_NAME}.sha256`,
  };
}

/**
 * The release `oma install` and `oma update` install: the running CLI's own
 * version. The CLI and its `.agents/` payload are cut from one tag and
 * published behind one test gate, and the CLI's migrations and link logic
 * match that payload. A pointer read from the main branch can name a release
 * that was tagged but never published.
 */
export function resolveReleaseVersion(): string {
  return pkg.version;
}

/** Parse `sha256sum` output (`<64 hex>  <name>`) into a lowercase digest. */
export function parseSha256File(content: string): string | null {
  const match = content.trim().match(/^([0-9a-fA-F]{64})(?:\s|$)/);
  return match?.[1]?.toLowerCase() ?? null;
}

/** Version stamped into the payload's `.agents/skills/_version.json`. */
export function readExtractedVersion(dir: string): string | null {
  try {
    const parsed = JSON.parse(
      readFileSync(join(dir, ".agents", "skills", "_version.json"), "utf-8"),
    ) as { version?: unknown };
    return typeof parsed.version === "string" ? parsed.version : null;
  } catch {
    return null;
  }
}

function describeError(error: unknown): string {
  if (isAxiosError(error)) {
    return error.response?.status
      ? `HTTP ${error.response.status}`
      : `${error.code ?? "UNKNOWN"}: ${error.message}`;
  }
  return error instanceof Error ? error.message : String(error);
}

function downloadAgent(): https.Agent {
  return new https.Agent({ family: 4, timeout: CONNECT_TIMEOUT_MS });
}

async function fetchBinary(
  url: string,
  headers?: Record<string, string>,
): Promise<Buffer> {
  const res = await http.get<ArrayBuffer>(url, {
    headers,
    responseType: "arraybuffer",
    maxRedirects: 5,
    timeout: RESPONSE_TIMEOUT_MS,
    httpsAgent: downloadAgent(),
  });
  return Buffer.from(res.data);
}

async function fetchText(url: string): Promise<string> {
  const res = await http.get<string>(url, {
    responseType: "text",
    maxRedirects: 5,
    timeout: RESPONSE_TIMEOUT_MS,
    httpsAgent: downloadAgent(),
  });
  return String(res.data);
}

/** Extract a gzipped tarball into `destDir` without a shell. */
function extractTarGz(
  archive: Buffer,
  destDir: string,
  stripComponents: number,
): void {
  const archiveName = ".oma-download.tar.gz";
  const archivePath = join(destDir, archiveName);
  writeFileSync(archivePath, archive);
  try {
    // Relative to cwd: GNU tar (e.g. Git for Windows) reads `C:\...` as a
    // remote `host:path` archive.
    const args = ["-xzf", archiveName];
    if (stripComponents > 0) {
      args.push(`--strip-components=${stripComponents}`);
    }
    execFileSync("tar", args, {
      cwd: destDir,
      stdio: "pipe",
      timeout: EXTRACT_TIMEOUT_MS,
    });
  } finally {
    rmSync(archivePath, { force: true });
  }
}

function assertPayload(dir: string, label: string): void {
  if (!existsSync(join(dir, ".agents"))) {
    throw new Error(`${label} did not contain an .agents/ directory`);
  }
}

function assertReleaseVersion(
  dir: string,
  version: string,
  label: string,
): void {
  const actual = readExtractedVersion(dir);
  if (actual !== version) {
    throw new DownloadIntegrityError(
      `${label} for ${releaseTag(version)} contains .agents/skills/_version.json version ${actual ?? "(missing)"}; refusing to install mismatched content.`,
    );
  }
}

function makeResult(
  root: string,
  dir: string,
  source: ExtractedRepoSource,
  version: string | null,
  warnings: string[],
): ExtractedRepo {
  return {
    dir,
    cleanup: () => rmSync(root, { recursive: true, force: true }),
    source,
    version,
    warnings,
  };
}

/** Run `load` against a fresh temp dir, removing it when `load` throws. */
async function withTempRoot<T>(load: (root: string) => Promise<T>): Promise<T> {
  const root = mkdtempSync(join(tmpdir(), "oh-my-agent-"));
  try {
    return await load(root);
  } catch (error) {
    rmSync(root, { recursive: true, force: true });
    throw error;
  }
}

/**
 * The release asset is the only release-channel source: `.agents/` only
 * (~1MB), checksum-verified before anything is extracted. GitHub's tag source
 * archive and a clone of the tag carry no published checksum, so a release
 * without the asset is refused instead of installed from them.
 */
async function downloadRelease(version: string): Promise<ExtractedRepo> {
  if (!RELEASE_VERSION_RE.test(version)) {
    throw new Error(`Invalid release version: ${JSON.stringify(version)}`);
  }
  const tag = releaseTag(version);
  const { archive, checksum } = releaseAssetUrls(version);
  try {
    return await withTempRoot(async (root) => {
      const expected = parseSha256File(await fetchText(checksum));
      if (!expected) {
        throw new DownloadIntegrityError(
          `${tag}/${RELEASE_ASSET_NAME}.sha256 is not a sha256 digest. Refusing to install.`,
        );
      }
      const bytes = await fetchBinary(archive);
      const actual = sha256Hex(bytes);
      if (actual !== expected) {
        throw new DownloadIntegrityError(
          `Checksum mismatch for ${tag}/${RELEASE_ASSET_NAME}: expected ${expected}, got ${actual}. Refusing to install.`,
        );
      }
      extractTarGz(bytes, root, 0);
      assertPayload(root, `${tag}/${RELEASE_ASSET_NAME}`);
      assertReleaseVersion(
        root,
        version,
        `Release asset ${RELEASE_ASSET_NAME}`,
      );
      return makeResult(root, root, "release-asset", version, []);
    });
  } catch (error) {
    if (error instanceof DownloadIntegrityError) throw error;
    const latest = await fetchLatestVersion();
    const published =
      latest && latest !== version
        ? ` The latest published version is ${latest}: run \`npx ${PACKAGE_NAME}@${latest} update\`.`
        : "";
    throw new Error(
      `Could not download the checksum-verified release asset ${tag}/${RELEASE_ASSET_NAME} (${describeError(error)}). ` +
        `oh-my-agent ${version} was not installed: a release is installed only from its verified asset, never from an unverified source archive. ` +
        `The release may still be publishing, or it was tagged without being published.${published} ` +
        `Set ${UPDATE_CHANNEL_ENV}=main to install unreleased main-branch content instead.`,
    );
  }
}

async function downloadMain(): Promise<ExtractedRepo> {
  const warning = `${UPDATE_CHANNEL_ENV}=main: installing unreleased content from the main branch — not a tagged release and not checksum-verified.`;
  const failures: string[] = [];

  for (const url of MAIN_ARCHIVE_URLS) {
    try {
      return await withTempRoot(async (root) => {
        extractTarGz(
          await fetchBinary(url, { Accept: "application/vnd.github+json" }),
          root,
          1,
        );
        assertPayload(root, "main archive");
        return makeResult(root, root, "main-archive", null, [warning]);
      });
    } catch (error) {
      failures.push(`${url}: ${describeError(error)}`);
    }
  }

  try {
    return await withTempRoot(async (root) => {
      const cloneDir = join(root, "repo");
      execFileSync(
        "git",
        [
          "clone",
          "--depth",
          "1",
          "--branch",
          "main",
          `https://github.com/${REPO}.git`,
          cloneDir,
        ],
        { stdio: "pipe", timeout: CLONE_TIMEOUT_MS },
      );
      assertPayload(cloneDir, "main clone");
      return makeResult(root, cloneDir, "main-clone", null, [warning]);
    });
  } catch (error) {
    failures.push(`git clone main: ${describeError(error)}`);
  }

  throw new Error(
    `Failed to download the oh-my-agent main branch: ${failures.join("; ")}`,
  );
}

/**
 * Download the `.agents/` payload: the checksum-verified asset of the release
 * matching the running CLI (or `options.version`). A release without that
 * asset is an error, never a reason to install another source. Unreleased
 * main-branch content is used only when the caller (or
 * `OMA_UPDATE_CHANNEL=main`) opts in.
 */
export async function downloadAndExtract(
  options: DownloadOptions = {},
): Promise<ExtractedRepo> {
  const channel = options.channel ?? resolveUpdateChannel();
  if (channel === "main") return downloadMain();
  return downloadRelease(options.version ?? resolveReleaseVersion());
}
