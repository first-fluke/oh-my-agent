import * as fs from "node:fs";
import { join, resolve } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { replaceLinkText } from "./vendor-links.js";

vi.mock("node:fs", () => ({
  readFileSync: vi.fn(),
  unlinkSync: vi.fn(),
  symlinkSync: vi.fn(),
  writeFileSync: vi.fn(),
  realpathSync: vi.fn(),
  lstatSync: vi.fn(),
  existsSync: vi.fn(),
  readdirSync: vi.fn(),
  rmdirSync: vi.fn(),
  mkdirSync: vi.fn(),
}));

const readFileSync = fs.readFileSync as unknown as ReturnType<typeof vi.fn>;
const unlinkSync = fs.unlinkSync as unknown as ReturnType<typeof vi.fn>;
const symlinkSync = fs.symlinkSync as unknown as ReturnType<typeof vi.fn>;
const writeFileSync = fs.writeFileSync as unknown as ReturnType<typeof vi.fn>;
const realpathSync = fs.realpathSync as unknown as ReturnType<typeof vi.fn>;

const originalPlatform = process.platform;

function setPlatform(platform: NodeJS.Platform): void {
  Object.defineProperty(process, "platform", {
    value: platform,
    configurable: true,
  });
}

describe("replaceLinkText on win32 long paths", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    setPlatform("win32");
  });

  afterEach(() => {
    setPlatform(originalPlatform);
  });

  it("applies the Win32 long-path prefix to path and absolute target", () => {
    const base = resolve("/", "a".repeat(250), ".agents");
    const linkPath = join(base, "skills", "daily", "SKILL.md");
    const target = join(base, "workflows", "daily.md");
    readFileSync.mockReturnValue(Buffer.from("../../workflows/daily.md"));
    realpathSync.mockImplementation((p: string) => p);

    expect(replaceLinkText(linkPath, target, "file", base)).toBeUndefined();

    expect(readFileSync).toHaveBeenCalledWith(`\\\\?\\${linkPath}`);
    expect(unlinkSync).toHaveBeenCalledWith(`\\\\?\\${linkPath}`);
    expect(symlinkSync).toHaveBeenCalledWith(
      `\\\\?\\${target}`,
      `\\\\?\\${linkPath}`,
      "file",
    );
    expect(writeFileSync).not.toHaveBeenCalled();
  });

  it("validates ssotBase containment when only the target exceeds MAX_PATH", () => {
    const base = resolve("/", "proj", ".agents");
    const deepName = "w".repeat(260);
    const linkPath = join(base, "skills", deepName, "SKILL.md");
    const target = join(base, "workflows", `${deepName}.md`);
    readFileSync.mockReturnValue(Buffer.from(`../../workflows/${deepName}.md`));
    realpathSync.mockImplementation((p: string) => p);

    expect(replaceLinkText(linkPath, target, "file", base)).toBeUndefined();
    expect(symlinkSync).toHaveBeenCalledWith(
      `\\\\?\\${target}`,
      `\\\\?\\${linkPath}`,
      "file",
    );
  });

  it("restores the original link-text without fallback copy when symlinkSync fails", () => {
    const base = resolve("/", "b".repeat(250), ".agents");
    const linkPath = join(base, "skills", "daily", "SKILL.md");
    const text = Buffer.from("../../workflows/daily.md");
    readFileSync.mockReturnValue(text);
    realpathSync.mockImplementation((p: string) => p);
    symlinkSync.mockImplementationOnce(() => {
      const err = new Error("EPERM") as NodeJS.ErrnoException;
      err.code = "EPERM";
      throw err;
    });

    expect(
      replaceLinkText(linkPath, "../../workflows/daily.md", "file", base),
    ).toBe("Git holds the link as text");

    expect(symlinkSync).toHaveBeenCalledWith(
      "../../workflows/daily.md",
      `\\\\?\\${linkPath}`,
      "file",
    );
    expect(writeFileSync).toHaveBeenCalledWith(`\\\\?\\${linkPath}`, text);
  });
});
