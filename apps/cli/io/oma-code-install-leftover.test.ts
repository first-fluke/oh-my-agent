import { spawnSync } from "node:child_process";
import { rmSync } from "node:fs";
import { join } from "node:path";
import { beforeEach, expect, it, vi } from "vitest";
import {
  OMA_CODE_PROGRAM,
  omaCodeVersions,
} from "../../../.agents/hooks/core/oma-code.js";
import release from "../../../.agents/hooks/core/oma-code.json";
import manifest from "../package.json";
import { atomicWriteFileSync } from "../utils/safe-write.js";
import { installOmaCode } from "./oma-code-install.js";

const cache = vi.hoisted(() => ({
  version: "0.3.6",
  status: 0,
  stdout: "",
  file: true,
  files: new Map<string, string>(),
}));
vi.mock("../../../.agents/hooks/core/oma-code.js", async (original) => ({
  ...(await original<
    typeof import("../../../.agents/hooks/core/oma-code.js")
  >()),
  get OMA_CODE_VERSION() {
    return cache.version;
  },
}));
vi.mock("node:child_process", () => ({
  spawnSync: vi.fn(() => ({ status: cache.status, stdout: cache.stdout })),
}));
vi.mock("node:fs", async (original) => ({
  ...(await original<typeof import("node:fs")>()),
  existsSync: (path: string) => cache.files.has(path),
  lstatSync: () => ({ isFile: () => cache.file }),
  readdirSync: () => [],
  rmSync: vi.fn((path: string) => cache.files.delete(path)),
}));
vi.mock("../utils/safe-write.js", () => ({
  atomicWriteFileSync: vi.fn((path: string, text: string) =>
    cache.files.set(path, text),
  ),
}));

const versions = omaCodeVersions();
const v1 = join(versions, "hook-v1");
const v2 = join(versions, "hook-v2");
const actual = { ...manifest };
beforeEach(() => {
  vi.clearAllMocks();
  Object.assign(manifest, actual);
  Object.assign(cache, {
    version: "0.3.6",
    stdout: "oma-code 0.3.6\n",
    status: 0,
    file: true,
  });
  cache.files.clear();
  cache.files.set(v1, "0.3.4\n");
  cache.files.set(v2, "0.3.7\n");
});

function install(version = cache.version, cli = version) {
  manifest.omaHookCodeVersion = cli;
  cache.files.set(join(versions, version, OMA_CODE_PROGRAM), "program");
  return installOmaCode(undefined, {
    versions: { "oma-code": version },
    platforms: {},
  });
}

it("publishes protocol 2 with the release pin", () => {
  expect(manifest.omaHookProtocol).toBe(2);
  expect(manifest.omaHookCodeVersion).toBe(release.versions["oma-code"]);
});

it.each(["0.3.5", "0.3.4", "0.3.6-beta.1", "0.3.06", "0.4.0"])(
  "clears both markers without starting %s",
  async (version) => {
    cache.version = version;
    await install();
    expect(spawnSync).not.toHaveBeenCalled();
    expect(cache.files.has(v1)).toBe(false);
    expect(cache.files.has(v2)).toBe(false);
  },
);

it("checks the installed executable and atomically replaces the marker", async () => {
  await install();
  expect(spawnSync).toHaveBeenCalledWith(
    join(versions, cache.version, OMA_CODE_PROGRAM),
    ["--version"],
    expect.objectContaining({ timeout: 3000 }),
  );
  expect(cache.files.has(v1)).toBe(false);
  expect(atomicWriteFileSync).toHaveBeenCalledExactlyOnceWith(v2, "0.3.6\n");
});

it.each([{ stdout: "oma-code 0.3.5\n" }, { status: 1 }, { file: false }])(
  "disarms a stale marker for an unverified executable %o",
  async (state) => {
    Object.assign(cache, state);
    await install();
    expect(cache.files.has(v2)).toBe(false);
  },
);

it("checks both pins and the protocol before inspecting the program", async () => {
  await install("0.3.7", "0.3.7");
  await install("0.3.6", "0.3.5");
  manifest.omaHookProtocol = 1;
  await install();
  expect(spawnSync).not.toHaveBeenCalled();
  expect(cache.files.has(v2)).toBe(false);
});

it("disarms before a failed download and retries each cleanup independently", async () => {
  vi.mocked(rmSync).mockImplementationOnce(() => {
    throw new Error("EPERM");
  });
  await expect(
    installOmaCode(undefined, {
      versions: { "oma-code": "0.3.6" },
      platforms: {},
    }),
  ).rejects.toThrow(/There is no oma-code/);
  expect(cache.files.has(v2)).toBe(false);
  vi.mocked(rmSync).mockImplementationOnce(() => {
    throw new Error("EPERM");
  });
  await expect(install()).resolves.toBeUndefined();
  expect(cache.files.get(v2)).toBe("0.3.6\n");
});
