import { existsSync } from "node:fs";
import { describe, expect, it, vi } from "vitest";
import { isUnattended } from "../../utils/unattended.js";
import {
  needs,
  PLAN,
  SESSION,
  task,
  useProject,
} from "./__fixtures__/project.js";
import type { MergeReport } from "./merge.js";
import { confirmCommits } from "./ui/confirm.js";
import type { FolderReport } from "./worktrees.js";

// CI runs this file on Windows too, so it has the main way and not every stop.
vi.mock("../../utils/unattended.js", () => ({
  isUnattended: vi.fn(() => true),
}));
vi.mock("./ui/confirm.js", () => ({ confirmCommits: vi.fn() }));

describe.each([
  ["at the root of its repository", ""],
  ["in a folder of its repository", "packages/web app"],
])("oma run for a project %s", (_place, inner) => {
  const app = useProject(inner);

  it("gives each task a folder and joins the finished work after a yes", async () => {
    app.write("docs/plans/contracts/login.md", "contract\n");
    app.write("notes.txt", "of the user\n");
    app.plan([
      task("task-1", { title: "Add the login API", ...needs("src/api ü.txt") }),
      task("task-2", needs("src/form.txt")),
      task("task-3", { dependencies: ["task-1", "task-2"] }),
      task("review", { agent: "qa", dependencies: ["task-3"] }),
    ]);

    const [first, second] = [app.folder("task-1"), app.folder("task-2")];
    const made = { role: "backend", state: "created" };
    expect(await app.json<FolderReport>("worktrees")).toEqual({
      sessionId: SESSION,
      branch: "feature/login",
      tasks: [
        {
          ...made,
          taskId: "task-1",
          folder: first,
          branch: `oma/${SESSION}/task-1`,
        },
        {
          ...made,
          taskId: "task-2",
          folder: second,
          branch: `oma/${SESSION}/task-2`,
        },
        {
          taskId: "task-3",
          role: "backend",
          state: "none",
          reason: "waits for task-1, task-2",
        },
        {
          taskId: "review",
          role: "qa",
          state: "none",
          reason: "changes no file and works in the project folder",
        },
      ],
      notCommitted: [inner ? `${inner}/notes.txt` : "notes.txt"],
    });
    for (const file of ["src/a.txt", "docs/plans/contracts/login.md", PLAN])
      expect(app.read(file, first)).toBe(app.read(file));

    app.agent("task-1", () => app.write("src/api ü.txt", "api\n", first));
    app.agent("task-2", () => {
      app.write("src/form.txt", "form\n", second);
      app.commit("feat: form", second);
    });
    const before = app.head();
    const preview = await app.oma("merge");
    expect(preview).toContain('commits 1 file as "Add the login API"');
    expect(preview).toContain("Nothing is changed.");
    expect(process.exitCode).toBe(1);
    expect(app.head()).toBe(before);

    const report = await app.json<MergeReport>("merge", "--yes");
    expect(process.exitCode).toBe(0);
    expect(report.tasks).toEqual([
      { taskId: "task-1", role: "backend", state: "merged", notes: [] },
      { taskId: "task-2", role: "backend", state: "merged", notes: [] },
    ]);
    // Before the merge, neither of these checks could pass in the project.
    expect(
      report.checks.map(({ taskIds, exitCode }) => `${taskIds}: ${exitCode}`),
    ).toEqual(["task-1: 0", "task-2: 0"]);
    expect(
      app.git("log", "--first-parent", "--format=%an: %s").split("\n"),
    ).toEqual([
      `Tester: Merge branch 'oma/${SESSION}/task-2' into feature/login`,
      "Tester: Add the login API",
      "Tester: init",
    ]);
    expect(app.read(".agents/results/result-backend-task-1.md")).toBe(
      "Report of task-1\n",
    );
    expect(app.read("notes.txt")).toBe("of the user\n");
    expect([first, second].filter((folder) => existsSync(folder))).toEqual([]);
    expect(app.git("branch", "--format=%(refname:short)")).toBe(
      "feature/login\nmain",
    );

    const joined = app.head();
    await app.oma("merge");
    expect(process.exitCode).toBe(0);
    expect(app.head()).toBe(joined);

    expect((await app.json<FolderReport>("worktrees")).tasks).toMatchObject([
      { taskId: "task-3", state: "created" },
      { taskId: "review", state: "none" },
    ]);
    expect(app.read("src/form.txt", app.folder("task-3"))).toBe("form\n");
  });
});

describe("oma run", () => {
  const app = useProject();

  it("asks on a terminal and writes nothing without a yes", async () => {
    app.plan([task("task-1")]);
    await app.oma("worktrees");
    app.agent("task-1", (folder) => app.write("src/a.txt", "one\n", folder));
    const before = app.head();

    vi.mocked(isUnattended).mockReturnValueOnce(false);
    vi.mocked(confirmCommits).mockResolvedValueOnce(false);
    await app.oma("merge");
    expect(confirmCommits).toHaveBeenCalledWith("feature/login");
    expect(process.exitCode).toBe(1);
    expect(app.head()).toBe(before);

    vi.mocked(isUnattended).mockReturnValueOnce(false);
    vi.mocked(confirmCommits).mockResolvedValueOnce(true);
    await app.oma("merge");
    expect(process.exitCode).toBe(0);
    expect(app.read("src/a.txt")).toBe("one\n");
  });

  it("leaves a conflict open in the project and goes on once it is resolved", async () => {
    app.plan([task("task-1"), task("task-2"), task("task-3")]);
    await app.oma("worktrees");
    app.agent("task-1", (folder) => app.write("src/a.txt", "one\n", folder));
    app.agent("task-2", (folder) => app.write("src/a.txt", "two\n", folder));
    app.agent("task-3", (folder) => app.write("src/b.txt", "three\n", folder));

    const text = await app.oma("merge", "--yes");
    expect(text).toContain("task-2 conflicts with feature/login in src/a.txt.");
    expect(process.exitCode).toBe(1);
    expect(app.git("diff", "--name-only", "--diff-filter=U")).toBe("src/a.txt");
    expect(await app.oma("merge", "--yes")).toContain(
      `A merge is open in ${app.dir}.`,
    );

    app.write("src/a.txt", "one and two\n");
    app.commit("Merge task-2");
    expect((await app.json<MergeReport>("merge", "--yes")).tasks).toMatchObject(
      [
        { taskId: "task-1", state: "joined" },
        { taskId: "task-2", state: "joined" },
        { taskId: "task-3", state: "merged" },
      ],
    );
    expect(process.exitCode).toBe(0);
    expect(app.read("src/a.txt")).toBe("one and two\n");
    expect(app.read("src/b.txt")).toBe("three\n");
  });

  it("gives a joined task that needs a repair a folder with all joined work", async () => {
    app.plan([task("task-1"), task("task-2")]);
    await app.oma("worktrees");
    app.agent("task-1", (folder) => app.write("src/a.txt", "one\n", folder));
    app.agent("task-2", (folder) => app.write("src/b.txt", "two\n", folder));
    await app.oma("merge", "--yes");

    expect(
      (await app.json<FolderReport>("worktrees", "--task-id", "task-1")).tasks,
    ).toMatchObject([{ taskId: "task-1", state: "created" }]);
    app.agent("task-1", (folder) => {
      expect(app.read("src/b.txt", folder)).toBe("two\n");
      app.write("src/a.txt", "one, repaired\n", folder);
    });
    expect((await app.json<MergeReport>("merge", "--yes")).tasks).toMatchObject(
      [
        { taskId: "task-2", state: "joined" },
        { taskId: "task-1", state: "merged" },
      ],
    );
    expect(app.read("src/a.txt")).toBe("one, repaired\n");
  });
});
