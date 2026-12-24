import { execFileSync } from "node:child_process";
import {
  existsSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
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

export interface ExtractedRepo {
  /** Directory whose `.agents/` subtree is the downloaded payload. */
  dir: string;
  cleanup: () => void;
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

/** Abort a download or an extraction that takes longer than this. */
const TIMEOUT_MS = 60_000;

const RELEASE_VERSION_RE = /^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/;

const MAIN_ARCHIVE_URL = `https://codeload.github.com/${REPO}/tar.gz/main`;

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

/** Why a download failed, in a few words. */
export function describeError(error: unknown): string {
  if (isAxiosError(error)) {
    return error.response?.status
      ? `HTTP ${error.response.status}`
      : `${error.code ?? "UNKNOWN"}: ${error.message}`;
  }
  return error instanceof Error ? error.message : String(error);
}

export async function fetchBinary(url: string): Promise<Buffer> {
  const res = await http.get<ArrayBuffer>(url, {
    responseType: "arraybuffer",
    timeout: TIMEOUT_MS,
  });
  return Buffer.from(res.data);
}

/**
 * Extract a gzipped tarball into a fresh temp dir and check that it holds the
 * payload. The dir is removed when anything fails.
 */
function extractPayload(
  archive: Buffer,
  label: string,
  options: { stripComponents?: number; version?: string } = {},
): Pick<ExtractedRepo, "dir" | "cleanup"> {
  const dir = mkdtempSync(join(tmpdir(), "oh-my-agent-"));
  const cleanup = () => rmSync(dir, { recursive: true, force: true });
  try {
    const archiveName = ".oma-download.tar.gz";
    writeFileSync(join(dir, archiveName), archive);
    // Relative to cwd: GNU tar (e.g. Git for Windows) reads `C:\...` as a
    // remote `host:path` archive.
    execFileSync(
      "tar",
      [
        "-xzf",
        archiveName,
        `--strip-components=${options.stripComponents ?? 0}`,
      ],
      { cwd: dir, stdio: "pipe", timeout: TIMEOUT_MS },
    );
    rmSync(join(dir, archiveName), { force: true });
    if (!existsSync(join(dir, ".agents")))
      throw new Error(`${label} did not contain an .agents/ directory`);
    const actual = readExtractedVersion(dir);
    if (options.version && actual !== options.version)
      throw new DownloadIntegrityError(
        `${label} contains .agents/skills/_version.json version ${actual ?? "(missing)"}; refusing to install mismatched content.`,
      );
    return { dir, cleanup };
  } catch (error) {
    cleanup();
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
  const asset = `${releaseTag(version)}/${RELEASE_ASSET_NAME}`;
  const { archive, checksum } = releaseAssetUrls(version);
  try {
    const expected = parseSha256File((await fetchBinary(checksum)).toString());
    if (!expected) {
      throw new DownloadIntegrityError(
        `${asset}.sha256 is not a sha256 digest. Refusing to install.`,
      );
    }
    const bytes = await fetchBinary(archive);
    const actual = sha256Hex(bytes);
    if (actual !== expected) {
      throw new DownloadIntegrityError(
        `Checksum mismatch for ${asset}: expected ${expected}, got ${actual}. Refusing to install.`,
      );
    }
    return { ...extractPayload(bytes, asset, { version }), warnings: [] };
  } catch (error) {
    if (error instanceof DownloadIntegrityError) throw error;
    const latest = await fetchLatestVersion();
    const published =
      latest && latest !== version
        ? ` The latest published version is ${latest}: run \`npx ${PACKAGE_NAME}@${latest} update\`.`
        : "";
    throw new Error(
      `Could not download the checksum-verified release asset ${asset} (${describeError(error)}). ` +
        `oh-my-agent ${version} was not installed: a release is installed only from its verified asset, never from an unverified source archive. ` +
        `The release may still be publishing, or it was tagged without being published.${published} ` +
        `Set ${UPDATE_CHANNEL_ENV}=main to install unreleased main-branch content instead.`,
    );
  }
}

async function downloadMain(): Promise<ExtractedRepo> {
  try {
    const archive = await fetchBinary(MAIN_ARCHIVE_URL);
    return {
      ...extractPayload(archive, "main archive", { stripComponents: 1 }),
      warnings: [
        `${UPDATE_CHANNEL_ENV}=main: installing unreleased content from the main branch — not a tagged release and not checksum-verified.`,
      ],
    };
  } catch (error) {
    throw new Error(
      `Failed to download the oh-my-agent main branch from ${MAIN_ARCHIVE_URL} (${describeError(error)})`,
    );
  }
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
