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
import { CodeLook } from "./code-look.js";

let folder: string;
beforeEach(() => {
  folder = mkdtempSync(join(realpathSync(tmpdir()), "oma look "));
});
afterEach(() => rmSync(folder, { recursive: true, force: true }));

const lookInto = (project: string, timeoutMs = 60_000) =>
  new CodeLook(project, join(folder, "look"), timeoutMs);

function firstLook(project: string): CodeLook {
  const look = lookInto(project);
  look.begin();
  return look;
}

describe("a look at the code of a project", () => {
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

  it("does not wait for a Git that is too slow, and loses nothing", async () => {
    const look = firstLook(project.dir);
    project.write("src/cart.ts", "cart 2\n");
    const hasty = lookInto(project.dir, 1);

    // Git goes on, and nobody looks until it is done. Then it has a second try.
    expect(hasty.changes()).toEqual([]);
    expect(look.changes()).toEqual([]);
    await vi.waitFor(() => expect(() => hasty.changes()).toThrow("ETIMEDOUT"), {
      timeout: 10_000,
    });
    expect(look.changes()).toHaveLength(1);
  });

  it("begins with what Git has read when nobody waited any more", async () => {
    // It reads a file again of which the time is new, and that takes a while here.
    project.git("config", "filter.slow.clean", "sleep 2; cat");
    project.write(".gitattributes", "cart.ts filter=slow\n");
    project.write("src/cart.ts", "cart\n");
    const look = lookInto(project.dir, 3_000);
    look.begin();
    expect(look.hasBegun).toBe(false);

    const begin = () => {
      look.begin();
      expect(look.hasBegun).toBe(true);
    };
    await vi.waitFor(begin, { timeout: 10_000 });
    project.write("src/total.py", "total 2\n");
    expect(lookInto(project.dir).changes()).toEqual([
      { path: "src/total.py", before: "total\n" },
    ]);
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
  const project = useGitProject({ "src/cart.ts": "cart\n" }, ".trees/shop");

  it("names its files from its own folder, and no other ones", () => {
    const look = firstLook(project.dir);
    project.write("src/cart.ts", "cart 2\n");
    project.write("../api/server.ts", "new\n");

    expect(look.changes()).toEqual([{ path: "src/cart.ts", before: "cart\n" }]);
  });
});
