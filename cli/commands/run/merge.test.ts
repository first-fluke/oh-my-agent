import { chmodSync, existsSync, rmSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import { git, runGit } from "../../io/git.js";
import { writeLauncher } from "../../test/launcher.js";
import {
  needs,
  PLAN,
  SESSION,
  task,
  useProject,
} from "./__fixtures__/project.js";
import type { MergeReport } from "./merge.js";

describe("oma run merge", () => {
  const app = useProject();

  /** A folder for each task, with an agent that did `work` there. */
  async function finished(
    work: Record<string, (folder: string) => void>,
    extra: Record<string, unknown> = {},
  ): Promise<void> {
    app.plan(Object.keys(work).map((id) => task(id, extra)));
    await app.oma("worktrees");
    for (const [id, change] of Object.entries(work)) app.agent(id, change);
  }
  const change = (file: string, text: string) => (folder: string) =>
    app.write(file, text, folder);
  function hook(name: string, script: string): void {
    app.write(`.git/hooks/${name}`, `#!/bin/sh\n${script}\n`);
    chmodSync(path.join(app.dir, ".git", "hooks", name), 0o755);
  }

  it("names all that is in the way before it writes anything", async () => {
    await finished(
      {
        "task-1": (folder) => {
          app.write("src/new.txt", "new\n", folder);
          app.write("src/prod.env", "TOKEN=1\n", folder);
          app.write("lock.txt", "lock\n", folder);
        },
      },
      { scope: ["src/"] },
    );
    app.write("src/b.txt", "of the user\n");
    app.write("src/new.txt", "of the user\n");
    const before = app.head();

    const text = await app.oma("merge", "--yes");
    expect(text).toContain("has changes that are not committed: src/b.txt.");
    expect(text).toMatch(/brings files that are in .*: src\/new\.txt\./);
    expect(text).toContain("what looks like a secret: src/prod.env.");
    expect(text).toContain("changed files outside its scope: lock.txt.");
    expect(process.exitCode).toBe(1);
    expect(app.head()).toBe(before);
    expect(git(app.folder("task-1"), ["rev-parse", "HEAD"])).toBe(before);
    expect(app.read("src/new.txt")).toBe("of the user\n");
  });

  it("stops when a hook refuses the commit, and takes one made by hand", async () => {
    await finished({ "task-1": change("src/a.txt", "one\n") });
    hook("commit-msg", `grep -q '^feat' "$1" || { echo "no type"; exit 1; }`);
    const text = await app.oma("merge", "--yes");
    expect(text).toContain("no type");
    expect(text).toContain("commit it there yourself");
    expect(process.exitCode).toBe(1);

    app.commit("feat: one", app.folder("task-1"));
    await app.oma("merge", "--yes");
    expect(process.exitCode).toBe(0);
    expect(app.git("log", "-1", "--format=%s")).toBe("feat: one");
  });

  it("stops when a hook refuses the merge, and leaves it open", async () => {
    await finished({ "task-1": change("src/a.txt", "one\n") });
    app.write("src/b.txt", "of the user\n");
    app.commit("more");
    hook("pre-merge-commit", 'echo "not today"; exit 1');
    const text = await app.oma("merge", "--yes");
    expect(text).toContain("The merge of task-1 was refused:");
    expect(text).toContain("not today");
    expect(text).toContain("`git merge --abort`");
    app.git("merge", "--abort");
    expect(app.git("status", "--porcelain")).toBe("");
  });

  it("asks the merge check of the project", async () => {
    app.write(
      ".agents/oma-config.yaml",
      'language: en\nscm:\n  merge_invariants:\n    - name: "no bad word"\n      command: "! grep -rq BAD src"\n      base_branches: ["*"]\n',
    );
    app.commit("config");
    await finished({ "task-1": change("src/a.txt", "BAD\n") });
    const before = app.head();
    expect(await app.oma("merge", "--yes")).toContain("no bad word");
    expect(process.exitCode).toBe(1);
    expect(app.head()).toBe(before);
  });

  it("adds a co-author only when the project wants one", async () => {
    app.write(
      ".agents/oma-config.yaml",
      'language: en\nscm:\n  co_author:\n    enabled: true\n    name: "Pair"\n    email: "pair@example.com"\n',
    );
    app.commit("config");
    await finished({ "task-1": change("src/a.txt", "one\n") });
    await app.oma("merge", "--yes");
    expect(app.git("log", "-1", "--format=%B")).toBe(
      "Title of task-1\n\nCo-authored-by: Pair <pair@example.com>",
    );
  });

  it("commits a deletion that the agent has staged, and a move", async () => {
    await finished({
      "task-1": (folder) => git(folder, ["rm", "-q", "src/a.txt"]),
      "task-2": (folder) => {
        rmSync(path.join(folder, "src", "b.txt"));
        app.write("src/b [new].txt", "b\n", folder);
      },
    });
    await app.oma("merge", "--yes");
    expect(process.exitCode).toBe(0);
    expect(app.git("ls-files", "src")).toBe("src/b [new].txt");
  });

  it("does not commit files with an open conflict", async () => {
    await finished({
      "task-1": (folder) => {
        app.write("src/a.txt", "one\n", folder);
        git(folder, ["stash", "push", "-q"]);
        app.write("src/a.txt", "two\n", folder);
        app.commit("two", folder);
        expect(runGit(folder, ["stash", "pop"]).ok).toBe(false);
      },
    });
    expect(await app.oma("merge", "--yes")).toContain(
      `A merge is open in ${app.folder("task-1")}.`,
    );
    expect(app.read("src/a.txt")).toBe("a\n");
  });

  it("leaves tasks that are not done, and says so with the exit code", async () => {
    await finished({
      "task-1": change("src/a.txt", "one\n"),
      "task-2": change("src/b.txt", "two\n"),
    });
    app.agent("task-2", change("src/b.txt", "broken\n"), "failed");
    const report = await app.json<MergeReport>("merge", "--yes");
    expect(report.tasks).toEqual([
      { taskId: "task-1", role: "backend", state: "merged", notes: [] },
      {
        taskId: "task-2",
        role: "backend",
        state: "left",
        notes: [`its last run in ${app.folder("task-2")} is failed`],
      },
    ]);
    expect(process.exitCode).toBe(1);
    expect(app.read("src/b.txt")).toBe("b\n");
    expect(app.read("src/b.txt", app.folder("task-2"))).toBe("broken\n");
  });

  it("runs the checks on the joined work, where one can fail", async () => {
    app.plan([task("task-1", needs("src/b.txt")), task("task-2")]);
    await app.oma("worktrees");
    app.agent("task-1", change("src/a.txt", "needs b\n"));
    app.agent("task-2", (folder) => rmSync(path.join(folder, "src", "b.txt")));
    const report = await app.json<MergeReport>("merge", "--yes");
    expect(report).toMatchObject({
      ok: false,
      tasks: [{ state: "merged" }, { state: "merged" }],
      checks: [
        { id: "file", taskIds: ["task-1"], exitCode: 1 },
        { id: "acceptance", taskIds: ["task-2"], exitCode: 0 },
      ],
    });
    expect(process.exitCode).toBe(1);
  });

  it("joins a worktree that somebody else made, and leaves it there", async () => {
    app.plan([task("task-1")]);
    const host = path.join(path.dirname(app.dir), "of the host");
    app.git("worktree", "add", "-q", "-b", "host", host);
    app.write(PLAN, app.read(PLAN), host);
    app.agent("task-1", change("src/a.txt", "one\n"), "completed", host);
    expect((await app.json<MergeReport>("merge", "--yes")).tasks).toMatchObject(
      [
        {
          state: "merged",
          notes: [
            `${host} stays, because \`oma run worktrees\` did not make it`,
          ],
        },
      ],
    );
    expect(app.read("src/a.txt")).toBe("one\n");

    // Finished work of one task in two folders: the user has to choose.
    await app.oma("worktrees", "--task-id", "task-1");
    app.agent("task-1", change("src/a.txt", "two\n"));
    app.agent("task-1", change("src/a.txt", "three\n"), "completed", host);
    expect(await app.oma("merge", "--yes")).toContain(
      `task-1 has finished work in more than one folder: ${host}, ${app.folder("task-1")}.`,
    );
    expect(app.read("src/a.txt")).toBe("one\n");
  });

  it("keeps a folder as long as something is only there", async () => {
    app.write(".env.local", "KEY=project\n");
    app.write("x.log", "project\n");
    await finished({
      "task-1": (folder) => {
        app.write("src/a.txt", "one\n", folder);
        app.write("node_modules/left-pad/index.js", "", folder);
        app.write("data/users.db", "users\n", folder);
        app.write(".env.local", "KEY=task\n", folder);
        app.write("x.log", "task\n", folder);
        app.write("y.log", "task\n", folder);
      },
    });
    const folder = app.folder("task-1");
    expect((await app.json<MergeReport>("merge", "--yes")).tasks).toMatchObject(
      [
        {
          state: "merged",
          notes: [`${folder} stays, only there is .env.local, data/, y.log`],
        },
      ],
    );

    for (const name of [".env.local", "data", "y.log"])
      rmSync(path.join(folder, name), { recursive: true });
    await app.oma("merge");
    expect(process.exitCode).toBe(0);
    expect(existsSync(folder)).toBe(false);
    expect(app.git("branch", "--list", `oma/${SESSION}/*`)).toBe("");
  });

  it("brings reports and contracts back and overwrites nothing", async () => {
    // A tracked plan comes with the commits, so it needs no copy.
    app.write("docs/plans/tracked.md", "version 1\n");
    app.git("add", "-f", "docs/plans/tracked.md");
    app.commit("a tracked plan");
    app.write("docs/plans/login.md", "version 1\n");
    app.write("docs/plans/same.md", "same\n");
    await finished({
      "task-1": (folder) => {
        app.write("src/a.txt", "one\n", folder);
        app.write("docs/plans/login.md", "of the task\n", folder);
        app.write(".agents/results/api-contracts/user.md", "new\n", folder);
      },
    });
    app.write("docs/plans/login.md", "version 2\n");
    app.write("docs/plans/tracked.md", "version 2\n");
    app.commit("a newer plan");

    expect((await app.json<MergeReport>("merge", "--yes")).tasks).toMatchObject(
      [
        {
          state: "merged",
          notes: [
            "docs/plans/login.md differs here, so its version is login-task-1.md beside it",
          ],
        },
      ],
    );
    expect(app.read("docs/plans/login.md")).toBe("version 2\n");
    expect(app.read("docs/plans/login-task-1.md")).toBe("of the task\n");
    expect(app.read(".agents/results/api-contracts/user.md")).toBe("new\n");
    expect(app.read("docs/plans/tracked.md")).toBe("version 2\n");
    expect(app.git("ls-files", "--others", "docs/plans").split("\n")).toEqual([
      "docs/plans/login-task-1.md",
      "docs/plans/login.md",
      "docs/plans/same.md",
    ]);
  });

  it("checks directory boundaries on task scope prefixes", async () => {
    await finished(
      {
        "task-1": (folder) => {
          app.write("src/new.txt", "ok\n", folder);
          app.write("src-other/leak.txt", "outside\n", folder);
          app.write("lib/a.txt", "ok\n", folder);
          app.write("lib/a.txt.bak", "outside\n", folder);
        },
      },
      { scope: ["src", "lib/a.txt"] },
    );

    const text = await app.oma("merge", "--yes");
    expect(text).toContain(
      "changed files outside its scope: lib/a.txt.bak, src-other/leak.txt.",
    );
    expect(text).not.toContain("src/new.txt");
    expect(text).not.toContain("lib/a.txt,");
    expect(process.exitCode).toBe(1);
  });

  it("runs a launcher-based required check (including .cmd on Windows)", async () => {
    const checkBin = writeLauncher(
      path.join(path.dirname(app.dir), "check tool"),
      "node",
      'const fs = require("node:fs"); fs.accessSync(process.argv[2]);\n',
    );
    app.plan([
      task("task-1", {
        required_checks: [
          {
            id: "launcher",
            criteria: ["AC1"],
            command: [checkBin, "src/created.txt"],
            cwd: ".",
          },
        ],
      }),
    ]);
    await app.oma("worktrees");
    app.agent("task-1", change("src/created.txt", "ok\n"));

    const report = await app.json<MergeReport>("merge", "--yes");
    expect(report).toMatchObject({
      ok: true,
      checks: [{ id: "launcher", taskIds: ["task-1"], exitCode: 0 }],
    });
    expect(process.exitCode).toBe(0);
  });
});
