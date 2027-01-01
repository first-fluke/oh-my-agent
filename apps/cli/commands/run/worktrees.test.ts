import { existsSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import { git } from "../../io/git.js";
import { task, useProject } from "./__fixtures__/project.js";
import type { FolderReport } from "./worktrees.js";

const CONTRACT = "docs/plans/contracts/login.md";

describe("oma run worktrees", () => {
  const app = useProject();

  it("lets the next attempt go on in the same folder, with the contracts of today", async () => {
    app.write(CONTRACT, "version 1\n");
    app.plan([task("task-1")]);
    await app.oma("worktrees");
    const folder = app.folder("task-1");
    const half = () => app.write("src/a.txt", "half\n", folder);
    app.agent("task-1", half, "failed");

    app.write(CONTRACT, "version 2\n");
    expect((await app.json<FolderReport>("worktrees")).tasks).toMatchObject([
      { taskId: "task-1", state: "exists", folder },
    ]);
    expect(app.read("src/a.txt", folder)).toBe("half\n");
    expect(app.read(CONTRACT, folder)).toBe("version 2\n");

    // What an agent wrote there is not taken back.
    const change = () => app.write(CONTRACT, "of the agent\n", folder);
    app.agent("task-1", change, "failed");
    await app.oma("worktrees");
    expect(app.read(CONTRACT, folder)).toBe("of the agent\n");
  });

  it("moves a folder that nobody has used yet to the newest commit", async () => {
    app.plan([task("task-1")]);
    await app.oma("worktrees");
    app.write("src/new.txt", "new\n");
    app.commit("more");
    await app.oma("worktrees");
    expect(app.read("src/new.txt", app.folder("task-1"))).toBe("new\n");
  });

  it("does not copy a plan that Git does not ignore, and names it", async () => {
    app.write(".gitignore", ".agents/results/\n.agents/state/\n");
    app.commit("plans are committed");
    app.write(CONTRACT, "not committed\n");
    app.plan([task("task-1")]);
    expect((await app.json<FolderReport>("worktrees")).notCommitted).toEqual([
      CONTRACT,
    ]);
    expect(existsSync(path.join(app.folder("task-1"), CONTRACT))).toBe(false);
  });

  it("names what is wrong with the tasks", async () => {
    app.plan([task("task-1"), task("Task-1")]);
    expect(await app.oma("worktrees", "--task-id", "task-9")).toMatch(
      /has no task task-9$/,
    );
    expect(await app.oma("worktrees")).toContain(
      "Two tasks of the plan would share the folder of Task-1.",
    );
    expect(process.exitCode).toBe(1);
    expect(git(app.dir, ["worktree", "list"]).split("\n")).toHaveLength(1);
  });

  it("starts only in the project folder and on a branch", async () => {
    app.plan([task("task-1")]);
    await app.oma("worktrees");
    app.cwd = app.folder("task-1");
    expect(await app.oma("worktrees")).toContain("is the folder of one task");
    app.cwd = app.dir;
    app.git("checkout", "-q", "--detach");
    expect(await app.oma("worktrees")).toContain("No branch is checked out");
    expect(process.exitCode).toBe(1);
  });
});
