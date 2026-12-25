import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { hostFolder, hostPath, sameFolder } from "./host-folder.js";

const links = vi.hoisted(() => new Map<string, string>());

vi.mock("node:path", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:path")>();
  return actual.win32;
});

// Nothing is there but these links; a junction gives its target like this.
vi.mock("node:fs", () => {
  const missing = () => {
    throw new Error("ENOENT");
  };
  return {
    lstatSync: (path: string) =>
      links.has(path) ? { isSymbolicLink: () => true } : missing(),
    readlinkSync: (path: string) => links.get(path) ?? missing(),
    readdirSync: missing,
    realpathSync: missing,
    statSync: missing,
  };
});

const home = "C:\\Users\\An Na";
const claude = (CLAUDE_CONFIG_DIR: string) =>
  hostFolder("claude", { env: { CLAUDE_CONFIG_DIR }, home });

describe("the folder of a host with Windows paths", () => {
  beforeEach(() => {
    vi.spyOn(process, "platform", "get").mockReturnValue("win32");
  });
  afterEach(() => {
    links.clear();
    vi.restoreAllMocks();
    vi.unstubAllEnvs();
  });

  it("can lie on another drive", () => {
    vi.stubEnv("CLAUDE_CONFIG_DIR", "D:\\Claude Config\\");
    expect(claude("D:\\Claude Config\\").install).toBe("D:\\Claude Config");
    expect(hostPath(home, ".claude/hooks/oma-hook.sh", true)).toBe(
      "D:\\Claude Config\\hooks\\oma-hook.sh",
    );
    expect(hostPath(home, ".cursor/hooks.json", true)).toBe(
      "C:\\Users\\An Na\\.cursor\\hooks.json",
    );
  });

  it("is the standard one in another spelling", () => {
    const standard = "C:\\Users\\An Na\\.claude";
    expect(claude("c:/users/an na/.CLAUDE")).toEqual({
      install: standard,
      read: standard,
      standard,
      named: true,
    });
    expect(sameFolder("C:\\A\\b", "c:/a/B/")).toBe(true);
  });

  it("is a mirror through a junction or a link", () => {
    for (const target of [
      "C:\\Users\\An Na\\.claude\\skills\\",
      "\\\\?\\C:\\Users\\An Na\\.claude\\skills",
      "..\\..\\Users\\an na\\.claude\\skills",
    ]) {
      links.set("C:\\Accounts\\one\\skills", target);
      expect(claude("C:\\Accounts\\one").install).toBe(
        "C:\\Users\\An Na\\.claude",
      );
    }
    links.set("C:\\Accounts\\one\\skills", "D:\\Users\\An Na\\.claude\\skills");
    expect(claude("C:\\Accounts\\one").install).toBe("C:\\Accounts\\one");
  });

  it("follows ~ with a backslash, and Kiro's rule for folders above HOME", () => {
    const read = (host: "qwen" | "kiro", env: NodeJS.ProcessEnv) =>
      hostFolder(host, { env, home }).read;
    expect(read("qwen", { QWEN_HOME: "~\\qwen" })).toBe(
      "C:\\Users\\An Na\\qwen",
    );
    expect(read("kiro", { KIRO_HOME: "C:\\Users" })).toBe(
      "C:\\Users\\An Na\\.kiro",
    );
    expect(read("kiro", { KIRO_HOME: "D:\\kiro" })).toBe("D:\\kiro");
  });
});
