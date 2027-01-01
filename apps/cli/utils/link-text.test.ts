import { join, resolve } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { tryGit } from "../io/git.js";
import { files, written } from "../test/files-in-memory.js";
import {
  isLinkText,
  leavesLinkText,
  linksInGit,
  linkTextAtFolder,
  linkTextInTheWay,
  linkTextTarget,
  throughLinkText,
} from "./link-text.js";
import { atomicWriteFileSync, safeWriteFile } from "./safe-write.js";

vi.mock(
  "node:fs",
  async () => (await import("../test/files-in-memory.js")).fsInMemory,
);
vi.mock("../io/git.js", () => ({ tryGit: vi.fn() }));

const root = resolve("/project");
const at = (path: string) => join(root, path);
/** What `git ls-files -s -z` says: links, and one regular file. */
const inGit = (links: string[], file = "README.md") =>
  vi
    .mocked(tryGit)
    .mockReturnValue(
      [
        ...links.map((path) => `120000 47dc3e3d863c 0\t${path}\0`),
        `100644 43c994c2d361 0\t${file}\0`,
      ].join(""),
    );

afterEach(() => {
  files.clear();
  vi.clearAllMocks();
});

describe("the text of a link", () => {
  it("is a path in one line without a line break", () => {
    files.set(at(".claude/skills"), "../.agents/skills");
    files.set(at("CLAUDE.md"), "AGENTS.md");
    expect(linkTextTarget(at(".claude/skills"))).toBe(at(".agents/skills"));
    expect(linkTextTarget(at("CLAUDE.md"))).toBe(at("AGENTS.md"));
    expect(linkTextTarget(at(".claude"))).toBeUndefined();
    expect(linkTextTarget(at("missing"))).toBeUndefined();
  });

  it.each([
    "",
    "AGENTS.md\n",
    "# Rules\n\nBe kind.",
    "{}",
    '{ "a": 1 }',
    "[]",
    'model = "x"',
    "a".repeat(4097),
  ])("is not %j", (text) => {
    files.set(at("file"), text);
    expect(linkTextTarget(at("file"))).toBeUndefined();
  });

  it("is found in place of a folder and above it, also without Git", () => {
    files.set(at(".claude"), "../shared/claude");
    files.set(at(".codex/config.toml"), "");
    expect(linkTextAtFolder(at(".claude"))).toBe(at(".claude"));
    expect(linkTextAtFolder(at(".claude/skills/oma-qa"))).toBe(at(".claude"));
    expect(linkTextAtFolder(at(".codex"))).toBeUndefined();
    expect(linkTextAtFolder(at(".codex/agents"))).toBeUndefined();
    expect(tryGit).not.toHaveBeenCalled();
  });

  it("counts for a file only when Git has a link there", () => {
    files.set(at("CLAUDE.md"), "AGENTS.md");
    files.set(at("GEMINI.md"), "AGENTS.md");
    inGit(["CLAUDE.md"], "GEMINI.md");
    expect(isLinkText(at("CLAUDE.md"))).toBe(true);
    expect(isLinkText(at("GEMINI.md"))).toBe(false);
    expect(throughLinkText(at("CLAUDE.md"))).toBe(at("AGENTS.md"));
    expect(throughLinkText(at("GEMINI.md"))).toBe(at("GEMINI.md"));

    vi.mocked(tryGit).mockReturnValue(null);
    expect(isLinkText(at("CLAUDE.md"))).toBe(false);
  });

  it("asks Git once for all names, and not for none", () => {
    inGit([".claude/skills", "docs/a b.md"]);
    expect(linksInGit(root, [".claude", "docs"])).toEqual(
      new Set([".claude/skills", "docs/a b.md"]),
    );
    expect(linksInGit(root, [])).toEqual(new Set());
    expect(tryGit).toHaveBeenCalledTimes(1);
  });
});

describe("a write", () => {
  it.each([
    [".mcp.json", "shared/mcp.json", ".mcp.json"],
    [".claude/agents", "../.agents/agents", ".claude/agents/qa-reviewer.md"],
  ])("leaves the text of a link at %s as it is", (link, target, file) => {
    files.set(at(link), target);
    inGit([link]);
    expect(linkTextInTheWay(at(file))).toBe(at(link));
    atomicWriteFileSync(at(file), "new");
    safeWriteFile(at(file), "new");
    expect(written).not.toHaveBeenCalled();
  });

  it("copies what it can beside such a text", () => {
    const release = resolve("/release/.agents");
    files.set(join(release, "rules/quality.md"), "");
    files.set(at(".agents/rules/quality.md"), "../../docs/quality.md");
    files.set(at(".agents/hooks"), "../shared/hooks");
    inGit(["quality.md"]);
    const copies = (path: string) =>
      leavesLinkText(join(release, path), at(`.agents/${path}`));
    expect(copies("rules")).toBe(true);
    expect(copies("rules/quality.md")).toBe(false);
    files.set(join(release, "hooks/core/hud.ts"), "");
    expect(copies("hooks")).toBe(false);
    files.set(at(".agents/rules/quality.md"), "# Mine\n");
    expect(copies("rules/quality.md")).toBe(true);
  });
});
