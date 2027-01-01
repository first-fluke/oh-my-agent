import {
  mkdirSync,
  mkdtempSync,
  realpathSync,
  rmSync,
  symlinkSync,
  unlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { canCreateFileSymlink } from "../test/link-assertions.js";
import {
  claudeStateFile,
  FOLDER_HOSTS,
  type FolderHost,
  hostFolder,
  hostPath,
  isFolderHost,
  readFolders,
  sameFolder,
} from "./host-folder.js";

const HOSTS: [host: FolderHost, variable: string, standard: string][] = [
  ["claude", "CLAUDE_CONFIG_DIR", ".claude"],
  ["codex", "CODEX_HOME", ".codex"],
  ["copilot", "COPILOT_HOME", ".copilot"],
  ["grok", "GROK_HOME", ".grok"],
  ["hermes", "HERMES_HOME", ".hermes"],
  ["kilo", "XDG_CONFIG_HOME", ".config/kilo"],
  ["kimi", "KIMI_CODE_HOME", ".kimi-code"],
  ["kiro", "KIRO_HOME", ".kiro"],
  ["minimax", "MINIMAX_DATA_DIR", ".minimax"],
  ["opencode", "XDG_CONFIG_HOME", ".config/opencode"],
  ["pi", "PI_CODING_AGENT_DIR", ".pi/agent"],
  ["qoder", "QODER_CONFIG_DIR", ".qoder"],
  ["qwen", "QWEN_HOME", ".qwen"],
];

let root: string;
let home: string;

beforeEach(() => {
  root = realpathSync(mkdtempSync(join(tmpdir(), "oma host folder ")));
  home = join(root, "home");
  mkdirSync(home);
});

afterEach(() => {
  vi.unstubAllEnvs();
  rmSync(root, { recursive: true, force: true });
});

/** A folder with real entries, or one that is a link when a target is given. */
function folder(path: string, target?: string): string {
  mkdirSync(target ? dirname(path) : path, { recursive: true });
  if (target) symlinkSync(target, path, "junction");
  return path;
}

it("knows the hosts of this table", () => {
  expect(HOSTS.map(([host]) => host)).toEqual(FOLDER_HOSTS);
  expect(isFolderHost("claude")).toBe(true);
  // These have no variable that is known to move hooks or agents.
  for (const host of ["cursor", "commandcode", "antigravity", "zcode"])
    expect(isFolderHost(host)).toBe(false);
});

describe.each(HOSTS)("the folder of %s", (host, variable, path) => {
  // XDG_CONFIG_HOME names the parent of the folder.
  const place = (parent: string) =>
    variable === "XDG_CONFIG_HOME" ? join(parent, basename(path)) : parent;
  const of = (value?: string) =>
    hostFolder(host, { env: { [variable]: value }, home });

  it("is the standard one while the variable is not set or blank", () => {
    const standard = join(home, path);
    for (const value of [undefined, "", "  \t"])
      expect(of(value)).toEqual({
        install: standard,
        read: standard,
        standard,
        named: false,
      });
  });

  it("is the one that the variable names, there or not", () => {
    const named = join(root, "an other");
    const expected = {
      install: place(named),
      read: place(named),
      standard: join(home, path),
      named: true,
    };
    expect(of(named)).toEqual(expected);
    folder(join(place(named), "skills", "mine"));
    folder(join(home, path, "skills"));
    expect(of(` ${named} `)).toEqual(expected);
  });

  it("is the standard one when the variable names just that", () => {
    const standard = join(home, path);
    const value =
      variable === "XDG_CONFIG_HOME" ? join(home, ".config") : standard;
    const expected = {
      install: standard,
      read: standard,
      standard,
      named: true,
    };
    expect(of(value)).toEqual(expected);
    // Also through a link, once the folder is there.
    folder(standard);
    expect(of(folder(join(root, "alias"), value))).toEqual(expected);
  });

  it("is the standard one for oma in a mirror, which the host reads", () => {
    const standard = join(home, path);
    const mirror = join(root, "an account");
    folder(join(standard, "skills"));
    folder(join(place(mirror), "skills"), join(standard, "skills"));
    expect(of(mirror)).toEqual({
      install: standard,
      read: place(mirror),
      standard,
      named: true,
    });
  });
});

describe("a mirror", () => {
  let standard: string;
  let named: string;
  const installs = (value = named) =>
    hostFolder("claude", { env: { CLAUDE_CONFIG_DIR: value }, home }).install;

  beforeEach(() => {
    standard = folder(join(home, ".claude"));
    folder(join(standard, "skills", "one"));
    folder(join(standard, "projects"));
    named = folder(join(root, "account"));
  });

  it("can have a relative link, or one to another mirror", () => {
    folder(join(named, "skills"), join("..", "home", ".claude", "skills"));
    expect(installs()).toBe(standard);
    const second = folder(join(root, "second"));
    folder(join(second, "skills"), join(named, "skills"));
    expect(installs(second)).toBe(standard);
    expect(installs(folder(join(root, "alias"), second))).toBe(standard);
  });

  it("is one also when the standard skills lie elsewhere, or are gone", () => {
    folder(join(named, "skills"), join(standard, "skills"));
    rmSync(join(standard, "skills"), { recursive: true });
    expect(installs()).toBe(standard);
    folder(join(standard, "skills"), folder(join(root, "dotfiles", "skills")));
    expect(installs()).toBe(standard);
  });

  it("is one also when the standard folder is a link itself", () => {
    const real = folder(join(root, "dotfiles", "claude", "skills"));
    rmSync(standard, { recursive: true });
    folder(standard, dirname(real));
    folder(join(named, "skills"), real);
    expect(installs()).toBe(standard);
  });

  it("can link the skills one by one, beside those of Claude Code", () => {
    folder(join(named, "skills", "synced"));
    folder(join(named, "skills", ".system"));
    folder(join(named, "projects"), join(standard, "projects"));
    expect(installs()).toBe(standard);
    folder(join(named, "skills", "one"), join(standard, "skills", "one"));
    folder(join(named, "skills", "of-this-account"));
    expect(installs()).toBe(standard);
  });

  it("can have no skills, but another folder that is a link", () => {
    folder(join(named, "projects"), join(standard, "projects"));
    expect(installs()).toBe(standard);
  });

  it("is one also when it linked skills that are gone, and drops the links", () => {
    folder(join(named, "projects"), join(standard, "projects"));
    folder(join(named, "skills", "one"), join(standard, "skills", "one"));
    rmSync(join(standard, "skills"), { recursive: true });
    expect(installs()).toBe(standard);
    unlinkSync(join(named, "skills", "one"));
    expect(installs()).toBe(standard);
  });

  it("is none with skills of its own, whatever else is a link", () => {
    folder(join(named, "skills", "mine"));
    folder(join(named, "projects"), join(standard, "projects"));
    expect(installs()).toBe(named);
  });

  it("is none when only one of its skills is a link", () => {
    folder(join(named, "skills", "one"), join(standard, "skills", "one"));
    expect(installs()).toBe(named);
  });

  it("is none when its skills lead to a third place", () => {
    folder(join(named, "skills"), folder(join(root, "dotfiles", "skills")));
    folder(join(named, "projects"), join(standard, "projects"));
    expect(installs()).toBe(named);
  });

  it("is none with links into the folder of another host", () => {
    const codex = folder(join(home, ".codex", "skills"));
    folder(join(named, "skills"), codex);
    expect(installs()).toBe(named);
  });

  it("is none when its links lead in a circle", () => {
    folder(join(named, "skills"), join(named, "other"));
    folder(join(named, "other"), join(named, "skills"));
    expect(installs()).toBe(named);
  });

  it("is none for the link of a file", {
    skip: !canCreateFileSymlink(),
  }, () => {
    writeFileSync(join(standard, "settings.json"), "{}");
    symlinkSync(join(standard, "settings.json"), join(named, "settings.json"));
    expect(installs()).toBe(named);
  });
});

describe("what a host makes of its variable", () => {
  it("follows ~ only where the host does", () => {
    const read = (host: FolderHost, env: NodeJS.ProcessEnv) =>
      hostFolder(host, { env, home }).read;
    expect(read("qwen", { QWEN_HOME: "~/q" })).toBe(join(home, "q"));
    expect(read("pi", { PI_CODING_AGENT_DIR: "~" })).toBe(home);
    expect(read("codex", { CODEX_HOME: "~/c" })).toBe(
      join(process.cwd(), "~", "c"),
    );
  });

  it("takes KIRO_HOME only as an absolute path that does not hold HOME", () => {
    const read = (KIRO_HOME: string) =>
      hostFolder("kiro", { env: { KIRO_HOME }, home }).read;
    for (const value of ["relative", home, root])
      expect(read(value)).toBe(join(home, ".kiro"));
    expect(read(join(home, "kiro"))).toBe(join(home, "kiro"));
  });

  it("asks the second variable of MiniMax Code when the first is blank", () => {
    const env = { MINIMAX_DATA_DIR: " ", MAVIS_DATA_DIR: join(root, "m") };
    expect(hostFolder("minimax", { env, home }).read).toBe(join(root, "m"));
  });
});

describe("hostPath", () => {
  let named: string;
  beforeEach(() => {
    named = join(root, "claude config");
    vi.stubEnv("CLAUDE_CONFIG_DIR", named);
  });

  it("puts a global path into the folder that the host has", () => {
    expect(hostPath(home, ".claude/hooks/a.sh", true)).toBe(
      join(named, "hooks", "a.sh"),
    );
    expect(hostPath(home, ".claude", true)).toBe(named);
    expect(hostPath(home, ".codex/hooks.json", true)).toBe(
      join(home, ".codex", "hooks.json"),
    );
  });

  it("leaves what is not below such a folder in HOME", () => {
    for (const path of [
      ".claude.json",
      ".claude-x/a",
      ".cursor/a",
      "AGENTS.md",
    ])
      expect(hostPath(home, path, true)).toBe(join(home, path));
  });

  it("keeps a project's files in the project", () => {
    expect(hostPath(root, ".claude/hooks", false)).toBe(
      join(root, ".claude", "hooks"),
    );
  });

  it("can ask for the folder that the host reads", () => {
    const standard = folder(join(home, ".claude", "skills"));
    folder(join(named, "skills"), standard);
    expect(hostPath(home, ".claude/a", true)).toBe(join(home, ".claude", "a"));
    expect(hostPath(home, ".claude/a", true, readFolders(home))).toBe(
      join(named, "a"),
    );
  });
});

describe("claudeStateFile", () => {
  const file = (env: NodeJS.ProcessEnv, which: "install" | "read") =>
    claudeStateFile(hostFolder("claude", { env, home })[which], { env, home });

  it("lies beside ~/.claude, and inside a folder that is named", () => {
    const named = join(root, "named");
    const env = { CLAUDE_CONFIG_DIR: named };
    expect(file({}, "read")).toBe(join(home, ".claude.json"));
    expect(file(env, "install")).toBe(join(named, ".claude.json"));
    // Claude Code looks inside as soon as the variable names a folder.
    const standard = { CLAUDE_CONFIG_DIR: join(home, ".claude") };
    expect(file(standard, "read")).toBe(join(home, ".claude", ".claude.json"));
  });

  it("is the shared one for oma in a mirror", () => {
    const mirror = join(root, "mirror");
    const env = { CLAUDE_CONFIG_DIR: mirror };
    folder(join(mirror, "skills"), folder(join(home, ".claude", "skills")));
    expect(file(env, "install")).toBe(join(home, ".claude.json"));
    expect(file(env, "read")).toBe(join(mirror, ".claude.json"));
  });
});

it("sees through links whether two paths are one folder", () => {
  const real = folder(join(root, "real"));
  const alias = folder(join(root, "alias"), real);
  expect(sameFolder(alias, real)).toBe(true);
  // Also for a part that is not there yet.
  expect(sameFolder(join(alias, "new"), join(real, "new"))).toBe(true);
  expect(sameFolder(real, join(root, "other"))).toBe(false);
});
