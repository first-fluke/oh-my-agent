import {
  mkdirSync,
  mkdtempSync,
  rmSync,
  statSync,
  symlinkSync,
  utimesSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { git } from "../io/git.js";
import { useGitProject } from "./__fixtures__/git-project.js";
import {
  changedFiles,
  loadSnapshot,
  saveSnapshot,
  takeSnapshot,
} from "./tree-snapshot.js";

const FILES = {
  "lib/a.mjs": "export const a = 1;\n",
  "lib/b.mjs": "export const b = 1;\n",
  "docs/usage.md": "# Usage\n",
  ".gitignore": "cache/\n",
};

describe("what changed in a project with Git", () => {
  const app = useGitProject(FILES);
  /** The names that differ after this change. */
  const changedBy = (change: () => void) => {
    const before = takeSnapshot(app.dir);
    change();
    return changedFiles(app.dir, before, takeSnapshot(app.dir));
  };

  it("names files that are edited, new or gone, but not ignored ones", () => {
    expect(
      changedBy(() => {
        app.edit("lib/a.mjs", "1", "2");
        app.write("lib/a file ü.mjs", "new\n");
        rmSync(join(app.dir, "docs/usage.md"));
        app.write("cache/build.txt", "ignored\n");
      }),
    ).toEqual(["docs/usage.md", "lib/a file ü.mjs", "lib/a.mjs"]);
  });

  it("names a file that was edited already, when it is edited again", () => {
    app.edit("lib/a.mjs", "1", "2");
    app.write("new.txt", "one\n");
    expect(changedBy(() => app.edit("lib/a.mjs", "2", "3"))).toEqual([
      "lib/a.mjs",
    ]);
    expect(changedBy(() => app.write("new.txt", "two\n"))).toEqual(["new.txt"]);
  });

  it("sees no change in a commit, a branch or an index with the same files", () => {
    app.edit("lib/a.mjs", "1", "2");
    app.write("new.txt", "new\n");
    rmSync(join(app.dir, "docs/usage.md"));
    expect(changedBy(() => app.git("add", "-A"))).toEqual([]);
    expect(changedBy(() => app.commit())).toEqual([]);
    expect(
      changedBy(() => {
        app.git("switch", "-q", "-c", "other");
        app.git("commit", "-q", "--amend", "-m", "another message");
        app.git("rm", "-q", "--cached", "lib/b.mjs");
      }),
    ).toEqual([]);
  });

  it("names what another commit brings", () => {
    app.edit("lib/a.mjs", "1", "2");
    app.commit();
    app.write("new.txt", "not committed\n");
    expect(changedBy(() => app.git("reset", "-q", "--hard", "HEAD~1"))).toEqual(
      ["lib/a.mjs"],
    );
  });

  it("reads no stash as a file, whatever the user has set", () => {
    app.git("config", "status.showStash", "true");
    app.git("config", "status.branch", "true");
    app.edit("lib/a.mjs", "1", "2");
    app.edit("lib/b.mjs", "1", "2");
    const before = takeSnapshot(app.dir);
    app.git("stash", "push", "-q", "lib/b.mjs");
    const after = takeSnapshot(app.dir);
    expect(Object.keys(after.files)).toEqual(["lib/a.mjs"]);
    expect(changedFiles(app.dir, before, after)).toEqual(["lib/b.mjs"]);
  });

  it("leaves out what oma keeps in the project", () => {
    expect(
      changedBy(() => {
        app.write(".agents/results/result-qa.md", "report\n");
        app.write(".agents/state/memories/notes.md", "notes\n");
        app.write(".serena/memories/notes.md", "notes\n");
        app.write(".opencode/agents/oma-spawn-qa.md", "wrapper\n");
        app.write(".agents/skills/own/SKILL.md", "skill\n");
      }),
    ).toEqual([".agents/skills/own/SKILL.md"]);
  });

  it("does not touch the repository", () => {
    const index = join(app.dir, ".git/index");
    const { mtimeMs } = statSync(index);
    // Git would now like to note in its index that the file is as before.
    utimesSync(join(app.dir, "lib/a.mjs"), new Date(), new Date(2020, 1));
    expect(takeSnapshot(app.dir).files).toEqual({});
    expect(statSync(index).mtimeMs).toBe(mtimeMs);
  });

  it("counts a folder with very many unknown files as one", () => {
    mkdirSync(join(app.dir, "node_modules/dep"), { recursive: true });
    for (let index = 0; index < 1001; index++)
      app.write(`node_modules/dep/${index}.js`, `${index}\n`);
    app.write("tools/one.js", "1\n");
    const { files } = takeSnapshot(app.dir);
    expect(Object.keys(files)).toEqual(["node_modules/", "tools/one.js"]);
    expect(files["node_modules/"]).toMatch(/^1001 files, /);
    expect(
      changedBy(() => app.write("node_modules/dep/7.js", "other\n")),
    ).toEqual(["node_modules/"]);
  });

  it("goes by size and time for a large file", () => {
    app.write("data.bin", "x".repeat(10 * 1024 * 1024 + 1));
    expect(takeSnapshot(app.dir).files["data.bin"]).toMatch(
      /^10485761 bytes, /,
    );
    expect(
      changedBy(() => utimesSync(join(app.dir, "data.bin"), 1, 1)),
    ).toEqual(["data.bin"]);
  });

  it("follows a submodule, but no other repository in the folder", () => {
    const other = mkdtempSync(join(tmpdir(), "oma-submodule-"));
    try {
      git(other, ["init", "-q", "-b", "main"]);
      const identity = ["-c", "user.name=T", "-c", "user.email=t@example.com"];
      writeFileSync(join(other, "part.mjs"), "export const part = 1;\n");
      git(other, ["add", "-A"]);
      git(other, [...identity, "commit", "-q", "-m", "part"]);
      app.git(
        "-c",
        "protocol.file.allow=always",
        "submodule",
        "--quiet",
        "add",
        other,
        "vendor/part",
      );
      app.commit();
      expect(takeSnapshot(app.dir).files).toEqual({});
      const edit = (text: string) => () =>
        app.write("vendor/part/part.mjs", text);
      expect(changedBy(edit("export const part = 2;\n"))).toEqual([
        "vendor/part",
      ]);
      expect(changedBy(edit("export const part = 3;\n"))).toEqual([
        "vendor/part",
      ]);
      expect(changedBy(edit("export const part = 3;\n"))).toEqual([]);

      app.write("nested/file.txt", "text\n");
      git(join(app.dir, "nested"), ["init", "-q"]);
      expect(changedBy(() => app.write("nested/file.txt", "other\n"))).toEqual(
        [],
      );
    } finally {
      rmSync(other, { recursive: true, force: true, maxRetries: 5 });
    }
  });

  describe.skipIf(process.platform === "win32")("with links", () => {
    it("reads a link, not its target", () => {
      const link = join(app.dir, "lib/link.mjs");
      symlinkSync("a.mjs", link);
      app.commit();
      expect(takeSnapshot(app.dir).files).toEqual({});
      rmSync(link);
      expect(changedBy(() => symlinkSync("b.mjs", link))).toEqual([
        "lib/link.mjs",
      ]);
      expect(changedBy(() => app.commit())).toEqual([]);
    });
  });

  it("cannot tell when Git no longer has the commit", () => {
    const before = { tree: "a".repeat(40), files: {} };
    expect(changedFiles(app.dir, before, takeSnapshot(app.dir))).toBeNull();
  });

  it("keeps equal snapshots once, beside the receipts", () => {
    app.edit("lib/a.mjs", "1", "2");
    const name = saveSnapshot(app.dir, takeSnapshot(app.dir));
    expect(saveSnapshot(app.dir, takeSnapshot(app.dir))).toBe(name);
    expect(loadSnapshot(app.dir, name)).toEqual(takeSnapshot(app.dir));
    expect(loadSnapshot(app.dir, "../../secret")).toBeNull();
    expect(loadSnapshot(app.dir, undefined)).toBeNull();
    expect(app.git("status", "--porcelain")).toBe(" M lib/a.mjs");
  });
});

describe("what changed in a project below the root of its repository", () => {
  const app = useGitProject(FILES, "apps/web");

  it("names files from the project", () => {
    const before = takeSnapshot(app.dir);
    app.edit("lib/a.mjs", "1", "2");
    app.write("../api/main.py", "print(1)\n");
    app.write(".agents/results/report.md", "report\n");
    const edited = takeSnapshot(app.dir);
    const names = ["../api/main.py", "lib/a.mjs"];
    expect(changedFiles(app.dir, before, edited)).toEqual(names);
    app.git("reset", "-q");
    app.commit();
    const committed = takeSnapshot(app.dir);
    expect(changedFiles(app.dir, before, committed)).toEqual(names);
    expect(changedFiles(app.dir, edited, committed)).toEqual([]);
  });
});

describe("before the first commit, and without Git", () => {
  it("goes on from an empty repository", () => {
    const dir = mkdtempSync(join(tmpdir(), "oma-empty-"));
    try {
      git(dir, ["init", "-q", "-b", "main"]);
      git(dir, ["config", "core.autocrlf", "false"]);
      writeFileSync(join(dir, "a.txt"), "a\n");
      const before = takeSnapshot(dir);
      git(dir, ["add", "-A"]);
      const identity = ["-c", "user.name=T", "-c", "user.email=t@example.com"];
      git(dir, [...identity, "commit", "-q", "-m", "first"]);
      expect(changedFiles(dir, before, takeSnapshot(dir))).toEqual([]);
    } finally {
      rmSync(dir, { recursive: true, force: true, maxRetries: 5 });
    }
  });

  it("goes by size and time in a plain folder", () => {
    const dir = mkdtempSync(join(tmpdir(), "oma-plain-"));
    try {
      mkdirSync(join(dir, "node_modules"));
      mkdirSync(join(dir, "src"));
      writeFileSync(join(dir, "src/a.txt"), "a\n");
      writeFileSync(join(dir, "src/b.txt"), "b\n");
      const before = takeSnapshot(dir);
      expect(before.tree).toBeNull();
      writeFileSync(join(dir, "node_modules/x.js"), "x\n");
      expect(changedFiles(dir, before, takeSnapshot(dir, 2))).toEqual([]);
      expect(() => takeSnapshot(dir, 1)).toThrow("More than 1 files");
      writeFileSync(join(dir, "src/a.txt"), "another\n");
      rmSync(join(dir, "src/b.txt"));
      expect(changedFiles(dir, before, takeSnapshot(dir))).toEqual([
        "src/a.txt",
        "src/b.txt",
      ]);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});
