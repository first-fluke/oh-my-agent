import * as childProcess from "node:child_process";
import * as fs from "node:fs";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  realpathSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { useGitProject } from "../../state/__fixtures__/git-project.js";
import * as processes from "../../utils/process-alive.js";
import * as storage from "../../utils/safe-write.js";
import { CodeLook } from "./code-look.js";

// Give the timeout cases spyable copies of the built-ins, local to this suite.
vi.mock("node:child_process", async (original) => ({
  ...(await original<typeof import("node:child_process")>()),
}));
vi.mock("node:fs", async (original) => ({
  ...(await original<typeof import("node:fs")>()),
}));

let folder: string;
function useLookFolder() {
  beforeEach(() => {
    folder = mkdtempSync(join(realpathSync(tmpdir()), "oma look "));
  });
  afterEach(() => rmSync(folder, { recursive: true, force: true }));
}

const lookInto = (project: string) =>
  new CodeLook(project, join(folder, "look"), 60_000);

function firstLook(project: string): CodeLook {
  const look = lookInto(project);
  look.begin();
  return look;
}

describe("a look at the code of a project", () => {
  useLookFolder();
  const project = useGitProject({
    "src/cart.ts": "cart\n",
    "src/total.py": "total\n",
    "README.md": "shop\n",
    ".gitignore": "ignored/\n",
  });

  it("names what has changed since the last one, with the text before it", () => {
    const look = firstLook(project.dir);
    expect(look.changes()).toEqual([]);

    project.write("src/cart.ts", "cart 2\n");
    project.write("src/장바 구니 ü.ts", "new\n");
    rmSync(join(project.dir, "src/total.py"));

    expect(look.changes()).toEqual([
      { path: "src/cart.ts", before: "cart\n" },
      { path: "src/장바 구니 ü.ts", before: null },
    ]);
    expect(look.changes()).toEqual([]);

    project.write("src/cart.ts", "cart 3\n");
    project.write("src/장바 구니 ü.ts", "newer\n");
    project.write("src/total.py", "back\n");
    expect(look.changes()).toEqual([
      { path: "src/cart.ts", before: "cart 2\n" },
      { path: "src/total.py", before: null },
      { path: "src/장바 구니 ü.ts", before: "new\n" },
    ]);
  });

  it("knows what nobody had committed at the first one", () => {
    project.write("src/cart.ts", "cart 2\n");
    project.write("src/new.ts", "new\n");
    const look = firstLook(project.dir);
    expect(look.changes()).toEqual([]);

    project.git("checkout", "-q", "--", "src/cart.ts");
    project.write("src/new.ts", "newer\n");
    expect(look.changes()).toEqual([
      { path: "src/cart.ts", before: "cart 2\n" },
      { path: "src/new.ts", before: "new\n" },
    ]);
  });

  it("names each new file, also where Git keeps which ones a folder has", () => {
    const look = firstLook(project.dir);
    const paths = ["src/1.ts", "src/2.ts", "src/new/1.ts", "src/new/2.ts"];
    for (const path of [...paths, "3.ts"]) {
      project.write(path, "new\n");
      expect(look.changes()).toEqual([{ path, before: null }]);
    }
    rmSync(join(project.dir, "src/new"), { recursive: true });
    expect(look.changes()).toEqual([]);

    project.write("src/new/2.ts", "new\n");
    expect(look.changes()).toEqual([{ path: "src/new/2.ts", before: null }]);
  });

  it("does not name a file of which only the time is new", () => {
    const look = firstLook(project.dir);
    project.write("src/cart.ts", "cart\n");
    project.write("src/new.ts", "new\n");
    expect(look.changes()).toEqual([{ path: "src/new.ts", before: null }]);

    project.write("src/new.ts", "new\n");
    expect(look.changes()).toEqual([]);
  });

  it("goes by the files and not by commits", () => {
    const look = firstLook(project.dir);
    project.git("checkout", "-q", "-b", "other");
    project.write("src/cart.ts", "other cart\n");
    project.write("src/other.ts", "other\n");
    expect(look.changes()).toHaveLength(2);

    project.commit();
    expect(look.changes()).toEqual([]);

    project.git("checkout", "-q", "main");
    expect(look.changes()).toEqual([
      { path: "src/cart.ts", before: "other cart\n" },
    ]);
  });

  it.each(["false", "true"])(
    "leaves the repository as it is, with core.splitIndex %s",
    (split) => {
      project.git("config", "core.splitIndex", split);
      project.write("src/cart.ts", "staged\n");
      project.git("add", "-A");
      project.write("src/cart.ts", "cart 2\n");
      const git = join(project.dir, ".git");
      const state = () => [
        readdirSync(git),
        readFileSync(join(git, "index")).toString("base64"),
        project.git("count-objects"),
      ];
      const before = state();

      const look = firstLook(project.dir);
      // Git splits an index anew when enough of its files are new.
      for (const name of ["1", "2", "3"])
        project.write(`src/${name}.ts`, `${name}\n`);
      expect(look.changes()).toHaveLength(3);
      expect(state()).toEqual(before);
      expect(project.git("status", "--porcelain")).toBe(
        "MM src/cart.ts\n?? src/1.ts\n?? src/2.ts\n?? src/3.ts",
      );
    },
  );

  it("does not name what no compiler looks at", () => {
    const look = firstLook(project.dir);
    project.write("README.md", "shop 2\n");
    project.write("main.rs", "new\n");
    project.write("ignored/new.ts", "new\n");
    project.write("dist/new.js", "new\n");
    project.write(".agents/hooks/new.ts", "new\n");
    project.write("src/.venv/new.py", "new\n");
    project.write("large.js", "x".repeat(1024 * 1024 + 1));
    mkdirSync(join(project.dir, "folder.ts"));
    symlinkSync(folder, join(project.dir, "link.ts"), "junction");

    expect(look.changes()).toEqual([]);
  });

  it("has no text of the 51st file that changes at once", () => {
    const look = firstLook(project.dir);
    const names = Array.from({ length: 51 }, (_, i) => `src/${100 + i}.ts`);
    for (const name of names) project.write(name, `${name} 1\n`);
    expect(look.changes().map(({ path }) => path)).toEqual(names.slice(0, 50));
    expect(look.changes()).toEqual([]);

    project.write("src/150.ts", "2\n");
    expect(look.changes()).toEqual([]);
    project.write("src/150.ts", "3\n");
    expect(look.changes()).toEqual([{ path: "src/150.ts", before: "2\n" }]);
  });

  it("does not name a file that the caller has noted, without a call of Git", () => {
    const look = firstLook(project.dir);
    project.write("src/cart.ts", "cart 2\n");
    project.write("src/new.ts", "new\n");
    const { PATH } = process.env;
    vi.stubEnv("PATH", folder);
    look.note(["src/cart.ts"]);
    expect(() => look.changes()).toThrow("ENOENT");
    vi.stubEnv("PATH", PATH);

    expect(look.changes()).toEqual([{ path: "src/new.ts", before: null }]);
  });

  it("names a file that has become a folder", () => {
    project.write("cart.js", "cart\n");
    const look = firstLook(project.dir);
    rmSync(join(project.dir, "cart.js"));
    project.write("cart.js/index.js", "new\n");

    expect(look.changes()).toEqual([
      { path: "cart.js/index.js", before: null },
    ]);
  });

  it("goes on when a folder has become a file", () => {
    const look = firstLook(project.dir);
    project.write("src/new/page.ts", "new\n");
    expect(look.changes()).toHaveLength(1);

    rmSync(join(project.dir, "src/new"), { recursive: true });
    project.write("src/new", "no folder\n");
    project.write("src/cart.ts", "cart 2\n");
    expect(look.changes()).toEqual([{ path: "src/cart.ts", before: "cart\n" }]);
  });

  it("goes on after a call of Git that was stopped", () => {
    const look = firstLook(project.dir);
    project.write("src/cart.ts", "cart 2\n");
    writeFileSync(join(folder, "look", "index.lock"), "");

    expect(look.changes()).toHaveLength(1);
    expect(look.changes()).toEqual([]);
  });

  it("begins again when it is told to", () => {
    const look = lookInto(project.dir);
    expect(look.hasBegun).toBe(false);
    look.begin();
    expect(look.hasBegun).toBe(true);

    project.write("src/cart.ts", "cart 2\n");
    look.begin();
    expect(look.changes()).toEqual([]);
  });

  it("takes over a merge with conflicts", () => {
    project.git("checkout", "-q", "-b", "other");
    project.write("src/cart.ts", "other\n");
    project.commit();
    project.git("checkout", "-q", "main");
    project.write("src/cart.ts", "main\n");
    project.commit();
    expect(() => project.git("merge", "other")).toThrow("CONFLICT");
    const look = firstLook(project.dir);
    const conflict = project.read("src/cart.ts");

    project.write("src/cart.ts", "both\n");
    expect(look.changes()).toEqual([{ path: "src/cart.ts", before: conflict }]);
  });

  it("looks into another working tree of the repository", () => {
    const tree = join(folder, "tree");
    project.git("worktree", "add", "-q", tree);
    const look = firstLook(tree);
    project.write("src/cart.ts", "not here\n");
    rmSync(join(tree, "src/total.py"));
    expect(look.changes()).toEqual([]);

    project.git("worktree", "remove", "--force", tree);
  });

  it("needs no commit", () => {
    rmSync(join(project.dir, ".git"), { recursive: true });
    project.git("init", "-q");
    const look = firstLook(project.dir);
    project.write("src/cart.ts", "cart 2\n");

    expect(look.changes()).toEqual([{ path: "src/cart.ts", before: "cart\n" }]);
  });

  it("needs a repository", () => {
    rmSync(join(project.dir, ".git"), { recursive: true });
    expect(() => firstLook(project.dir)).toThrow("rev-parse");
    expect(existsSync(join(folder, "look"))).toBe(false);
  });
});

describe("a project below the root of the repository", () => {
  useLookFolder();
  const project = useGitProject({ "src/cart.ts": "cart\n" }, ".trees/shop");

  it("names its files from its own folder, and no other ones", () => {
    const look = firstLook(project.dir);
    project.write("src/cart.ts", "cart 2\n");
    project.write("../api/server.ts", "new\n");

    expect(look.changes()).toEqual([{ path: "src/cart.ts", before: "cart\n" }]);
  });
});

describe("when Git takes too long", () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  const lookIntoShop = () => new CodeLook("shop", "look", 3_000);
  const total = join("shop", "src/total.py");
  const timeout = Object.assign(new Error("ETIMEDOUT"), { code: "ETIMEDOUT" });

  function shop() {
    const files = new Map([[total, "total\n"]]);
    const read = (path: fs.PathOrFileDescriptor) => {
      const text = files.get(String(path));
      if (text === undefined) throw new Error(`Unexpected read of ${path}`);
      return text;
    };
    const write = (
      path: fs.PathOrFileDescriptor,
      data: string | NodeJS.ArrayBufferView,
    ) => {
      files.set(String(path), String(data));
    };
    vi.spyOn(fs, "existsSync").mockImplementation((path) =>
      files.has(String(path)),
    );
    vi.spyOn(fs, "mkdirSync").mockReturnValue(undefined);
    vi.spyOn(fs, "rmSync").mockImplementation((path) => {
      files.delete(String(path));
    });
    vi.spyOn(fs, "readFileSync").mockImplementation(read);
    vi.spyOn(fs, "writeFileSync").mockImplementation(write);
    vi.spyOn(storage, "atomicWriteFileSync").mockImplementation(write);
    vi.spyOn(fs, "lstatSync").mockImplementation(
      (path) =>
        ({
          isFile: () => true,
          size: read(path).length,
          mtimeMs: 1,
          ctimeMs: 1,
        }) as fs.Stats,
    );

    vi.spyOn(Date, "now").mockReturnValue(1_000);
    const alive = vi.spyOn(processes, "isProcessAlive").mockReturnValue(true);
    const child: Partial<childProcess.ChildProcess> = {
      pid: 1234,
      on: vi.fn(),
      unref: vi.fn(),
    };
    const spawn = vi
      .spyOn(childProcess, "spawn")
      .mockReturnValue(child as childProcess.ChildProcess);
    const git = vi
      .spyOn(childProcess, "execFileSync")
      .mockReturnValueOnce(Buffer.from("\n.git/index\n"))
      .mockThrow(new Error("Unexpected Git call"));
    return { files, git, spawn, alive, child };
  }

  it("begins with what Git has read when nobody waited any more", () => {
    const { files, git, spawn, alive, child } = shop();
    const look = lookIntoShop();
    git.mockThrowOnce(timeout);
    look.begin();
    expect(look.hasBegun).toBe(false);
    expect(git).toHaveBeenLastCalledWith(
      "git",
      expect.arrayContaining(["status"]),
      expect.objectContaining({ timeout: 1_000 }),
    );
    expect(spawn).toHaveBeenCalledWith(
      "git",
      git.mock.lastCall?.[1],
      expect.objectContaining({ detached: true }),
    );
    expect(child.unref).toHaveBeenCalledOnce();

    look.begin();
    expect(alive).toHaveBeenCalledWith(child.pid);
    expect(look.hasBegun).toBe(false);
    expect(spawn).toHaveBeenCalledTimes(1);

    alive.mockReturnValue(false);
    const status = Buffer.from("? src/total.py\0");
    git.mockReturnValueOnce(status);
    look.begin();
    expect(look.hasBegun).toBe(true);

    // Only the resumed look could have saved the text of this untracked file.
    files.set(total, "total 2\n");
    git.mockReturnValueOnce(status);
    expect(lookIntoShop().changes()).toEqual([
      { path: "src/total.py", before: "total\n" },
    ]);
  });

  it("does not wait for a Git that is too slow, and loses nothing", () => {
    const { files, git, spawn, alive } = shop();
    const look = lookIntoShop();
    git.mockReturnValueOnce(Buffer.alloc(0));
    look.begin();
    files.set(total, "total 2\n");
    git.mockThrowOnce(timeout);
    expect(look.changes()).toEqual([]);
    expect(git).toHaveBeenLastCalledWith(
      "git",
      expect.arrayContaining(["status"]),
      expect.objectContaining({ timeout: 500 }),
    );
    expect(lookIntoShop().changes()).toEqual([]);

    alive.mockReturnValue(false);
    git.mockThrowOnce(timeout);
    expect(() => look.changes()).toThrow("ETIMEDOUT");
    expect(spawn).toHaveBeenCalledTimes(1);

    // This file was clean at the beginning. Git still has its original text.
    const blob = "a".repeat(40);
    git
      .mockReturnValueOnce(
        Buffer.from(
          `1 .M N... 100644 100644 100644 ${blob} ${blob} src/total.py\0`,
        ),
      )
      .mockReturnValueOnce(Buffer.from(`${blob} blob 6\ntotal\n\n`));
    expect(look.changes()).toEqual([
      { path: "src/total.py", before: "total\n" },
    ]);
  });
});
