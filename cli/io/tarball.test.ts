import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  afterAll,
  afterEach,
  beforeEach,
  describe,
  expect,
  it,
  vi,
} from "vitest";

const state = vi.hoisted(() => ({
  routes: new Map<string, () => unknown>(),
  requested: [] as string[],
  gitCalls: [] as string[][],
  gitImpl: null as null | ((args: string[]) => void),
}));

function httpError(status: number): Error {
  return Object.assign(new Error(`Request failed with status code ${status}`), {
    isAxiosError: true,
    response: { status },
  });
}

vi.mock("./http.js", () => ({
  http: {
    get: vi.fn(async (url: string) => {
      state.requested.push(url);
      const route = state.routes.get(url);
      if (!route) throw httpError(404);
      return { data: route() };
    }),
  },
  isAxiosError: (error: unknown) =>
    typeof error === "object" &&
    error !== null &&
    (error as { isAxiosError?: boolean }).isAxiosError === true,
}));

vi.mock("../package.json", () => ({ default: { version: "9.9.9" } }));

vi.mock("node:child_process", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:child_process")>();
  return {
    ...actual,
    execFileSync: vi.fn(
      (command: string, args: string[], options?: Record<string, unknown>) => {
        if (command === "git") {
          state.gitCalls.push(args);
          if (!state.gitImpl) throw new Error("git clone disabled in tests");
          state.gitImpl(args);
          return Buffer.alloc(0);
        }
        return actual.execFileSync(command, args, options as never);
      },
    ),
  };
});

const {
  DownloadIntegrityError,
  downloadAndExtract,
  parseSha256File,
  readExtractedVersion,
  releaseAssetUrls,
  resolveReleaseVersion,
  resolveUpdateChannel,
} = await import("./tarball.js");

const VERSION = "9.9.9";
const MAIN_URLS = [
  "https://api.github.com/repos/first-fluke/oh-my-agent/tarball/main",
  "https://codeload.github.com/first-fluke/oh-my-agent/tar.gz/main",
  "https://github.com/first-fluke/oh-my-agent/archive/main.tar.gz",
];

const fixtureRoot = mkdtempSync(join(tmpdir(), "oma-tarball-fixtures-"));
let fixtureSeq = 0;

/** Build a .tar.gz whose entries live under `prefix` (or at the root). */
function makeArchive(version: string, prefix?: string): Buffer {
  const srcName = `src-${fixtureSeq++}`;
  const src = join(fixtureRoot, srcName);
  const top = prefix ? join(src, prefix) : src;
  mkdirSync(join(top, ".agents", "skills"), { recursive: true });
  mkdirSync(join(top, ".agents", "workflows"), { recursive: true });
  writeFileSync(
    join(top, ".agents", "skills", "_version.json"),
    JSON.stringify({ version }),
  );
  writeFileSync(join(top, ".agents", "workflows", "work.md"), "# work\n");
  const out = `archive-${fixtureSeq++}.tar.gz`;
  // Relative paths: GNU tar on Windows reads `C:\...` as a remote host.
  execFileSync("tar", ["-czf", out, "-C", srcName, prefix ?? ".agents"], {
    cwd: fixtureRoot,
  });
  return readFileSync(join(fixtureRoot, out));
}

function sha256(bytes: Buffer): string {
  return createHash("sha256").update(bytes).digest("hex");
}

function serveAsset(archive: Buffer, digest = sha256(archive)): void {
  const { archive: archiveUrl, checksum } = releaseAssetUrls(VERSION);
  state.routes.set(checksum, () => `${digest}  agent-skills.tar.gz\n`);
  state.routes.set(archiveUrl, () => archive);
}

const cleanups: Array<() => void> = [];

beforeEach(() => {
  state.routes.clear();
  state.requested.length = 0;
  state.gitCalls.length = 0;
  state.gitImpl = null;
  vi.stubEnv("OMA_UPDATE_CHANNEL", "");
});

afterEach(() => {
  for (const cleanup of cleanups.splice(0)) cleanup();
  vi.unstubAllEnvs();
});

afterAll(() => {
  rmSync(fixtureRoot, { recursive: true, force: true });
});

describe("downloadAndExtract — release channel", () => {
  it("installs the checksum-verified release asset", async () => {
    serveAsset(makeArchive(VERSION));

    const result = await downloadAndExtract({ version: VERSION });
    cleanups.push(result.cleanup);

    expect(result.source).toBe("release-asset");
    expect(result.version).toBe(VERSION);
    expect(result.warnings).toEqual([]);
    expect(readExtractedVersion(result.dir)).toBe(VERSION);
    expect(
      existsSync(join(result.dir, ".agents", "workflows", "work.md")),
    ).toBe(true);
    expect(existsSync(join(result.dir, ".oma-download.tar.gz"))).toBe(false);
    expect(state.requested).toEqual([
      releaseAssetUrls(VERSION).checksum,
      releaseAssetUrls(VERSION).archive,
    ]);

    result.cleanup();
    expect(existsSync(result.dir)).toBe(false);
  });

  it("rejects an asset whose checksum does not match", async () => {
    serveAsset(makeArchive(VERSION), "0".repeat(64));

    const error = await downloadAndExtract({ version: VERSION }).catch(
      (e: unknown) => e,
    );

    expect(error).toBeInstanceOf(DownloadIntegrityError);
    expect(String(error)).toMatch(/Checksum mismatch/);
    expect(state.requested).toEqual([
      releaseAssetUrls(VERSION).checksum,
      releaseAssetUrls(VERSION).archive,
    ]);
  });

  // cli-v26.0.0 was tagged but never published: its tag archive exists, its
  // release has no assets. Nothing without a checksum may be installed.
  it("refuses a release without assets instead of installing its tag source archive", async () => {
    const tag = "cli-v9.9.9";
    const unverified = [
      `https://codeload.github.com/first-fluke/oh-my-agent/tar.gz/refs/tags/${tag}`,
      `https://github.com/first-fluke/oh-my-agent/archive/refs/tags/${tag}.tar.gz`,
    ];
    for (const url of unverified) {
      state.routes.set(url, () => makeArchive(VERSION, `oh-my-agent-${tag}`));
    }
    state.gitImpl = () => {};

    const error = await downloadAndExtract({ version: VERSION }).catch(
      (e: unknown) => e as Error,
    );

    expect(error).toBeInstanceOf(Error);
    expect(error).not.toBeInstanceOf(DownloadIntegrityError);
    expect((error as Error).message).toMatch(
      /cli-v9\.9\.9\/agent-skills\.tar\.gz \(HTTP 404\)/,
    );
    expect((error as Error).message).toMatch(/never from an unverified/);
    expect(state.requested.some((url) => unverified.includes(url))).toBe(false);
    expect(state.requested.some((url) => MAIN_URLS.includes(url))).toBe(false);
    expect(state.gitCalls).toEqual([]);
  });

  it("refuses a release whose archive has no checksum file", async () => {
    state.routes.set(releaseAssetUrls(VERSION).archive, () =>
      makeArchive(VERSION),
    );

    await expect(downloadAndExtract({ version: VERSION })).rejects.toThrow(
      /was not installed/,
    );
    expect(state.requested).not.toContain(releaseAssetUrls(VERSION).archive);
  });

  it("refuses a checksum file that is not a sha256 digest", async () => {
    serveAsset(makeArchive(VERSION), "not-a-digest");

    await expect(
      downloadAndExtract({ version: VERSION }),
    ).rejects.toBeInstanceOf(DownloadIntegrityError);
  });

  it("names the latest published version when the release is unavailable", async () => {
    state.routes.set("https://registry.npmjs.org/oh-my-agent/latest", () => ({
      version: "9.9.8",
    }));

    await expect(downloadAndExtract({ version: VERSION })).rejects.toThrow(
      /latest published version is 9\.9\.8: run `npx oh-my-agent@9\.9\.8 update`/,
    );
  });

  it("rejects content whose _version.json does not match the release", async () => {
    serveAsset(makeArchive("9.9.8"));

    await expect(downloadAndExtract({ version: VERSION })).rejects.toThrow(
      /refusing to install mismatched content/,
    );
  });

  it("installs the running CLI's own release when no version is passed", async () => {
    serveAsset(makeArchive(VERSION));

    const result = await downloadAndExtract();
    cleanups.push(result.cleanup);

    expect(resolveReleaseVersion()).toBe(VERSION);
    expect(result.version).toBe(VERSION);
    expect(state.requested).toEqual([
      releaseAssetUrls(VERSION).checksum,
      releaseAssetUrls(VERSION).archive,
    ]);
  });

  it("refuses a malformed release version before any request", async () => {
    await expect(downloadAndExtract({ version: "../../main" })).rejects.toThrow(
      /Invalid release version/,
    );
    expect(state.requested).toEqual([]);
  });
});

describe("downloadAndExtract — main channel", () => {
  it("downloads main only when OMA_UPDATE_CHANNEL=main, with a warning", async () => {
    vi.stubEnv("OMA_UPDATE_CHANNEL", "main");
    state.routes.set(MAIN_URLS[0] as string, () =>
      makeArchive("1.0.0", "first-fluke-oh-my-agent-abc123"),
    );

    const result = await downloadAndExtract({ version: VERSION });
    cleanups.push(result.cleanup);

    expect(result.source).toBe("main-archive");
    expect(result.version).toBeNull();
    expect(result.warnings[0]).toMatch(
      /unreleased content from the main branch/,
    );
    expect(
      existsSync(join(result.dir, ".agents", "workflows", "work.md")),
    ).toBe(true);
    expect(state.requested).toEqual([MAIN_URLS[0]]);
  });
});

describe("helpers", () => {
  it("parses sha256sum output", () => {
    const digest = "a".repeat(64);
    expect(parseSha256File(`${digest}  agent-skills.tar.gz\n`)).toBe(digest);
    expect(parseSha256File(digest.toUpperCase())).toBe(digest);
    expect(parseSha256File("not-a-digest agent-skills.tar.gz")).toBeNull();
  });

  it("opts into main only for an explicit channel value", () => {
    expect(resolveUpdateChannel({})).toBe("release");
    expect(resolveUpdateChannel({ OMA_UPDATE_CHANNEL: "release" })).toBe(
      "release",
    );
    expect(resolveUpdateChannel({ OMA_UPDATE_CHANNEL: " MAIN " })).toBe("main");
  });
});
