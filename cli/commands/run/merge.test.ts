import { execFileSync, spawnSync } from "node:child_process";
import { randomUUID } from "node:crypto";
import { chmodSync, existsSync, renameSync, rmSync, utimesSync } from "node:fs";
import path from "node:path";
import { isDeepStrictEqual } from "node:util";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { git } from "../../io/git.js";
import { PASS_COMMAND } from "../../state/__fixtures__/task-contract.js";
import type { AgentRun } from "../../state/agent-results.js";
import { runtimeStateDir } from "../../state/project-runtime.js";
import { writeLauncher } from "../../test/launcher.js";
import { needs, SESSION, task, useProject } from "./__fixtures__/project.js";
import {
  assertClear,
  type MergeReport,
  type MergeStep,
  runMerge,
} from "./merge.js";
import type { Project, RunTask } from "./tasks.js";

// Git and the checks of a plan start here and nowhere else. The real functions
// stay in place for the cases that have a repository.
vi.mock("node:child_process", async (original) => {
  const real = await original<typeof import("node:child_process")>();
  return {
    ...real,
    execFileSync: vi.fn(real.execFileSync),
    spawnSync: vi.fn(real.spawnSync),
  };
});

const branchOf = (taskId: string) => `oma/${SESSION}/${taskId}`;

/** What needs Git, its hooks or files on the disk, in as few runs as possible. */
describe("oma run merge", () => {
  const app = useProject();
  let sequence = 0;

  /** The record of a run that has ended. */
  function ran(
    taskId: string,
    status: AgentRun["status"] = "completed",
    folder = app.folder(taskId),
  ): void {
    sequence += 1;
    const run: AgentRun = {
      schemaVersion: 1,
      runId: randomUUID(),
      sequence,
      taskId,
      sessionId: SESSION,
      agentId: "backend-engineer",
      vendor: "native",
      workspace: folder,
      artifactRoot: folder,
      startedAt: new Date(sequence).toISOString(),
      status,
      before: "0".repeat(64),
      checks: [],
      changedFiles: [],
      unresolved: [],
      artifacts: {},
    };
    const records = runtimeStateDir(folder, "agent-runs");
    app.write(`${run.runId}.json`, JSON.stringify(run), records);
  }

  /** A worktree in which an agent has finished the task. */
  function worktree(
    taskId: string,
    folder = app.folder(taskId),
    branch = branchOf(taskId),
  ): string {
    app.git("worktree", "add", "-q", "-b", branch, folder);
    ran(taskId, "completed", folder);
    return folder;
  }

  it("names all that is in the way, then joins what is done and leaves the rest", async () => {
    const tool = writeLauncher(
      path.join(path.dirname(app.dir), "check tool"),
      "node",
      'require("node:fs").accessSync(process.argv[2]);\n',
    );
    app.plan([
      task("task-1", {
        scope: ["src/"],
        required_checks: [
          {
            id: "launcher",
            criteria: ["AC1"],
            command: [tool, "src/new.txt"],
            cwd: ".",
          },
        ],
      }),
      task("task-2"),
    ]);
    const own = worktree("task-1");
    app.write("src/a.txt", "one\n", own);
    const host = worktree(
      "task-1",
      path.join(path.dirname(app.dir), "of the host"),
      "host",
    );
    app.write("src/new.txt", "new\n", host);
    app.write("src/prod.env", "TOKEN=1\n", host);
    app.write("lock.txt", "lock\n", host);
    const failed = worktree("task-2");
    app.write("src/b.txt", "broken\n", failed);
    ran("task-2", "failed");
    app.write("src/b.txt", "of the user\n");
    app.write("src/new.txt", "of the user\n");
    const before = app.head();

    const text = await app.oma("merge", "--yes");
    expect(text).toContain("has changes that are not committed: src/b.txt.");
    expect(text).toContain(
      `task-1 has finished work in more than one folder: ${host}, ${own}.`,
    );
    expect(text).toMatch(/brings files that are in .*: src\/new\.txt\./);
    expect(text).toContain("what looks like a secret: src/prod.env.");
    expect(text).toContain("changed files outside its scope: lock.txt.");
    expect(process.exitCode).toBe(1);
    expect(app.head()).toBe(before);
    expect(git(host, ["rev-parse", "HEAD"])).toBe(before);
    expect(app.read("src/new.txt")).toBe("of the user\n");

    // The user settles all of that.
    app.write("src/b.txt", "b\n");
    rmSync(path.join(app.dir, "src", "new.txt"));
    rmSync(path.join(host, "src", "prod.env"));
    rmSync(path.join(host, "lock.txt"));
    app.git("worktree", "remove", "--force", own);

    const report = await app.json<MergeReport>("merge", "--yes");
    expect(report.tasks).toEqual([
      {
        taskId: "task-1",
        role: "backend",
        state: "merged",
        notes: [`${host} stays, because \`oma run worktrees\` did not make it`],
      },
      {
        taskId: "task-2",
        role: "backend",
        state: "left",
        notes: [`its last run in ${failed} is failed`],
      },
    ]);
    expect(report.checks).toMatchObject([
      { id: "launcher", taskIds: ["task-1"], exitCode: 0 },
    ]);
    expect(process.exitCode).toBe(1);
    expect(app.read("src/new.txt")).toBe("new\n");
    expect(app.read("src/b.txt")).toBe("b\n");
    expect(app.read("src/b.txt", failed)).toBe("broken\n");
    expect(existsSync(host)).toBe(true);
  });

  it("stops when a hook refuses a commit or a merge, and takes a commit made by hand", async () => {
    const hook = (name: string, script: string) => {
      app.write(`.git/hooks/${name}`, `#!/bin/sh\n${script}\n`);
      chmodSync(path.join(app.dir, ".git", "hooks", name), 0o755);
    };
    app.write(
      ".agents/oma-config.yaml",
      'language: en\nscm:\n  co_author:\n    enabled: true\n    name: "Pair"\n    email: "pair@example.com"\n',
    );
    app.commit("config");
    app.plan([task("task-1"), task("task-2", { title: "feat: two" })]);
    // A deletion that the agent has staged, and a move to a name like a pattern.
    const first = worktree("task-1");
    git(first, ["rm", "-q", "src/a.txt"]);
    rmSync(path.join(first, "src", "b.txt"));
    app.write("src/b [new].txt", "b\n", first);
    app.write("src/c.txt", "c\n", worktree("task-2"));
    hook("commit-msg", `grep -q '^feat' "$1" || { echo "no type"; exit 1; }`);
    hook("pre-merge-commit", 'echo "not today"; exit 1');

    const commit = await app.oma("merge", "--yes");
    expect(commit).toContain("no type");
    expect(commit).toContain("commit it there yourself");
    expect(process.exitCode).toBe(1);

    // All of the work is staged by now.
    git(first, ["commit", "-q", "-m", "feat: one"]);
    const merge = await app.oma("merge", "--yes");
    expect(merge).toContain("The merge of task-2 was refused:");
    expect(merge).toContain("not today");
    expect(merge).toContain("`git merge --abort`");
    expect(process.exitCode).toBe(1);

    app.git("merge", "--abort");
    expect(app.git("status", "--porcelain")).toBe("");
    expect(app.git("log", "-1", "--format=%s")).toBe("feat: one");
    expect(app.git("ls-files", "src")).toBe("src/b [new].txt");
    expect(app.git("log", "-1", "--format=%B", branchOf("task-2"))).toBe(
      "feat: two\n\nCo-authored-by: Pair <pair@example.com>",
    );
  });

  it("asks the merge check of the project", async () => {
    app.write(
      ".agents/oma-config.yaml",
      'language: en\nscm:\n  merge_invariants:\n    - name: "no bad word"\n      command: "! grep -rq BAD src"\n      base_branches: ["*"]\n',
    );
    app.commit("config");
    app.plan([task("task-1")]);
    app.write("src/a.txt", "BAD\n", worktree("task-1"));
    const before = app.head();
    expect(await app.oma("merge", "--yes")).toContain("no bad word");
    expect(process.exitCode).toBe(1);
    expect(app.head()).toBe(before);
  });

  it("brings reports back, and keeps a folder as long as something is only there", async () => {
    // A tracked plan comes with the commits, so it needs no copy.
    app.write("docs/plans/tracked.md", "version 1\n");
    app.git("add", "-f", "docs/plans/tracked.md");
    app.commit("a tracked plan");
    // The check needs a file that at first only the folder of the task has.
    app.plan([task("task-1", needs("data/users.db"))]);
    const folder = worktree("task-1");
    for (const [file, text] of Object.entries({
      "src/a.txt": "one\n",
      "docs/plans/copy.md": "version 1\n",
      "docs/plans/login.md": "of the task\n",
      ".agents/results/api-contracts/user.md": "new\n",
      "node_modules/left-pad/index.js": "",
      "data/users.db": "users\n",
      ".env.local": "KEY=task\n",
      "x.log": "task\n",
      "y.log": "task\n",
    }))
      app.write(file, text, folder);
    // One file is older than the folder, so it is a copy and not from the agent.
    utimesSync(path.join(folder, ".git"), 1, 1);
    utimesSync(path.join(folder, "docs", "plans", "copy.md"), 0, 0);
    app.write(".env.local", "KEY=project\n");
    app.write("x.log", "project\n");
    for (const name of ["copy", "login", "tracked"])
      app.write(`docs/plans/${name}.md`, "version 2\n");
    app.commit("a newer plan");

    const report = await app.json<MergeReport>("merge", "--yes");
    expect(report.tasks).toMatchObject([
      {
        state: "merged",
        notes: [
          "docs/plans/login.md differs here, so its version is login-task-1.md beside it",
          `${folder} stays, only there is .env.local, data/, y.log`,
        ],
      },
    ]);
    expect(report.checks).toMatchObject([{ id: "file", exitCode: 1 }]);
    expect(process.exitCode).toBe(1);
    expect(app.read("docs/plans/login.md")).toBe("version 2\n");
    expect(app.read("docs/plans/login-task-1.md")).toBe("of the task\n");
    expect(app.read("docs/plans/tracked.md")).toBe("version 2\n");
    expect(app.read(".agents/results/api-contracts/user.md")).toBe("new\n");

    rmSync(path.join(folder, ".env.local"));
    rmSync(path.join(folder, "y.log"));
    renameSync(path.join(folder, "data"), path.join(app.dir, "data"));
    await app.oma("merge");
    expect(process.exitCode).toBe(0);
    expect(existsSync(folder)).toBe(false);
    expect(app.git("branch", "--list", branchOf("*"))).toBe("");
    // Nothing came twice, and the old copy has not replaced the newer file.
    expect(app.git("ls-files", "--others", "docs/plans").split("\n")).toEqual([
      "docs/plans/copy.md",
      "docs/plans/login-task-1.md",
      "docs/plans/login.md",
    ]);
    expect(app.read("docs/plans/copy.md")).toBe("version 2\n");
  });
});

/** Plain values go in, and only what a case writes down may start. */
describe("decisions of oma run merge", () => {
  /**
   * A program that may start. Without `says` it succeeds silently, and with
   * null it fails.
   */
  type Launch = [
    cwd: string,
    argv: string[],
    says?: string | null,
    input?: string,
  ];
  const SHA = "a".repeat(40);
  const STATUS = [
    "git",
    "status",
    "--porcelain",
    "-z",
    "--no-renames",
    "--untracked-files=all",
    "--ignored=matching",
  ];
  const ADD = [
    "git",
    "--literal-pathspecs",
    "add",
    "-A",
    "--pathspec-from-file=-",
    "--pathspec-file-nul",
  ];
  // Nothing is there, so no file on the disk has a say.
  const TOP = path.resolve("/no such folder/my app");
  const project: Project = {
    sessionId: SESSION,
    root: TOP,
    top: TOP,
    inner: "",
    branch: "feature/login",
  };
  const folderOf = (taskId: string) => `${TOP}-${SESSION}-${taskId}`;

  /** The launch as the doubles record a real one. */
  const callOf = ([cwd, [program, ...args], , input = ""]: Launch) => ({
    program,
    args,
    cwd,
    input,
  });

  // Production code swallows some errors, so each case also compares the two.
  let script: Launch[] = [];
  let started: ReturnType<typeof callOf>[] = [];

  /** Run the next program of the script, and refuse any other. */
  function launch(
    program: string,
    args: string[],
    { cwd, input = "" }: { cwd: string; input?: string },
  ) {
    const call = { program, args, cwd, input };
    const next = script[started.length];
    started.push(call);
    if (!next || !isDeepStrictEqual(call, callOf(next)))
      throw new Error(`Not expected: ${JSON.stringify(call)}`);
    const [, , says = ""] = next;
    return { status: says === null ? 1 : 0, stdout: says ?? "", stderr: "" };
  }

  beforeEach(() => {
    started = [];
    vi.mocked(spawnSync).mockImplementation(launch as never);
    vi.mocked(execFileSync).mockImplementation(((
      ...call: Parameters<typeof launch>
    ) => {
      const { status, stdout } = launch(...call);
      if (status !== 0) throw new Error("The program refused");
      return stdout;
    }) as never);
  });
  afterEach(() => {
    vi.resetAllMocks();
  });

  /** Finished work of a task, in the folder that oma has made for it. */
  function stepOf(
    taskId: string,
    files: string[],
    more: Partial<RunTask> = {},
  ): MergeStep {
    const folder = {
      path: folderOf(taskId),
      root: folderOf(taskId),
      head: SHA,
      branch: branchOf(taskId),
      uncommitted: files,
      unstaged: files,
      own: true,
    };
    const finished: RunTask = {
      id: taskId,
      role: "backend",
      title: `Title of ${taskId}`,
      scope: [],
      dependencies: [],
      checks: task(taskId).required_checks,
      state: "finished",
      folder,
      rivals: [],
      ...more,
    };
    return { folder, files, tasks: [finished] };
  }

  /** What is asked before the first commit, when nothing is in the way. */
  const asks = (folder: string): Launch[] => [
    [TOP, ["git", "rev-parse", "--verify", "MERGE_HEAD"], null],
    [TOP, ["git", "ls-files", "--unmerged"]],
    [folder, ["git", "rev-parse", "--verify", "MERGE_HEAD"], null],
    [folder, ["git", "ls-files", "--unmerged"]],
    [TOP, STATUS],
    [TOP, ["git", "ls-files", "-z"]],
  ];
  /** The work of a task gets into the branch, and then its folder goes. */
  const joins = (taskId: string, file: string): Launch[] => [
    [folderOf(taskId), ADD, "", file],
    [folderOf(taskId), ["git", "diff", "--cached", "--quiet"], null],
    [folderOf(taskId), ["git", "commit", "-m", `Title of ${taskId}`]],
    [TOP, ["git", "merge", "--no-edit", branchOf(taskId)]],
    [folderOf(taskId), ["git", "rev-parse", "HEAD"], SHA],
    [folderOf(taskId), STATUS],
    [TOP, ["git", "worktree", "remove", folderOf(taskId)]],
    [TOP, ["git", "branch", "-d", branchOf(taskId)]],
  ];

  it("does not commit files with an open conflict", () => {
    const step = stepOf("task-1", ["src/a.txt"]);
    const { path: folder } = step.folder;
    // A `git stash pop` that failed leaves this, without a merge to abort.
    const conflict = `100644 ${SHA} 1\tsrc/a.txt`;
    script = [
      ...asks(folder).slice(0, 3),
      [folder, ["git", "ls-files", "--unmerged"], conflict],
    ];
    expect(() => assertClear(project, { steps: [step], left: [] })).toThrow(
      `A merge is open in ${folder}.`,
    );
    expect(started).toEqual(script.map(callOf));
  });

  it("checks directory boundaries on task scope prefixes", () => {
    const step = stepOf(
      "task-1",
      ["lib/a.txt", "lib/a.txt.bak", "src-other/leak.txt", "src/new.txt"],
      { scope: ["src", "lib/a.txt"] },
    );
    script = asks(step.folder.path);
    // The whole start of the message: no other problem, and no other file.
    expect(() => assertClear(project, { steps: [step], left: [] })).toThrow(
      /^task-1 changed files outside its scope: lib\/a\.txt\.bak, src-other\/leak\.txt\. Undo them/,
    );
    expect(started).toEqual(script.map(callOf));
  });

  it("runs the checks on the joined work, where one can fail", async () => {
    // The second task has deleted the file that the check of the first needs.
    const { required_checks: checks } = needs("src/b.txt");
    const steps = [
      stepOf("task-1", ["src/a.txt"], { checks }),
      stepOf("task-2", ["src/b.txt"]),
    ];
    script = [
      ...joins("task-1", "src/a.txt"),
      ...joins("task-2", "src/b.txt"),
      ...checks.map(({ command }): Launch => [TOP, command, null]),
      [TOP, PASS_COMMAND],
    ];
    const report = await runMerge(
      project,
      { list: steps.flatMap(({ tasks }) => tasks), markJoined: vi.fn() },
      { steps, left: [] },
    );
    expect(started).toEqual(script.map(callOf));
    expect(report).toMatchObject({
      ok: false,
      tasks: [
        { state: "merged", notes: [] },
        { state: "merged", notes: [] },
      ],
      checks: [
        { id: "file", taskIds: ["task-1"], exitCode: 1 },
        { id: "acceptance", taskIds: ["task-2"], exitCode: 0 },
      ],
    });
  });
});
