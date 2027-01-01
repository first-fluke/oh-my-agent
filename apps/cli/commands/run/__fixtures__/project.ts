/** A project with a plan, and agents that work on it, for tests of `oma run`. */
import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { Command } from "commander";
import { afterEach, beforeEach, expect, vi } from "vitest";
import { git } from "../../../io/git.js";
import { testTask } from "../../../state/__fixtures__/task-contract.js";
import {
  beginAgentRun,
  finishAgentRun,
  verifyRequiredChecks,
} from "../../../state/agent-results.js";
import { createCommandSurface } from "../../../utils/command-surface.js";
import { registerRun } from "../command.js";

export const SESSION = "20261225-101500";
export const PLAN = `.agents/results/plan-${SESSION}.json`;

export const task = (id: string, extra: Record<string, unknown> = {}) =>
  testTask(id, {
    agent: "backend",
    title: `Title of ${id}`,
    dependencies: [],
    ...extra,
  });

/** The check of a task that passes only where `file` exists. */
export const needs = (file: string) => ({
  required_checks: [
    {
      id: "file",
      criteria: ["AC1"],
      command: [
        process.execPath,
        "-e",
        `require("node:fs").accessSync(${JSON.stringify(file)})`,
      ],
      cwd: ".",
    },
  ],
});

/** A project in Git, with a space in all names around it. */
class TestProject {
  /** The root of the repository, and the project in it. */
  top = "";
  dir = "";
  /** Where the user, or an agent, runs `oma`. */
  cwd = "";
  output: string[] = [];

  constructor(readonly inner: string) {}

  /** The project in the worktree that `oma run worktrees` makes for a task. */
  folder(taskId: string) {
    return path.join(`${this.top}-${SESSION}-${taskId}`, this.inner);
  }

  write(file: string, text: string, folder = this.dir) {
    mkdirSync(path.dirname(path.join(folder, file)), { recursive: true });
    writeFileSync(path.join(folder, file), text);
  }
  read(file: string, folder = this.dir) {
    return readFileSync(path.join(folder, file), "utf8");
  }

  git(...args: string[]) {
    return git(this.dir, args);
  }
  head() {
    return this.git("rev-parse", "HEAD");
  }
  commit(message: string, folder = this.dir) {
    git(folder, ["add", "-A"]);
    git(folder, ["commit", "-q", "-m", message]);
  }

  plan(tasks: ReturnType<typeof task>[]) {
    this.write(PLAN, JSON.stringify({ tasks }));
  }

  /** One run of a task. `work` is what the agent does in its folder. */
  agent(
    taskId: string,
    work: (folder: string) => void,
    status: "completed" | "failed" = "completed",
    folder = this.folder(taskId),
  ) {
    const { runId } = beginAgentRun({
      root: folder,
      workspace: folder,
      agentId: "backend-engineer",
      taskId,
      sessionId: SESSION,
      vendor: "native",
    });
    work(folder);
    const report = `.agents/results/result-backend-${taskId}.md`;
    this.write(report, `Report of ${taskId}\n`, folder);
    verifyRequiredChecks(folder, runId);
    const run = finishAgentRun(folder, runId, 0, {
      status,
      changedFiles: [],
      unresolved: [],
      artifacts: [report],
    });
    expect(run.status).toBe(status);
  }

  /** What `oma run …` prints for the plan of the project. */
  async oma(...args: string[]): Promise<string> {
    this.output = [];
    process.exitCode = 0;
    const program = new Command().exitOverride();
    registerRun(program);
    const argv = ["run", ...args, "--session-id", SESSION];
    await program.parseAsync(createCommandSurface(program).normalize(argv), {
      from: "user",
    });
    return this.output.join("\n");
  }
  async json<T>(...args: string[]): Promise<T> {
    return JSON.parse(await this.oma(...args, "--json"));
  }
}

/** `inner` is the way from the root of the repository to the project. */
export function useProject(inner = ""): TestProject {
  const app = new TestProject(inner);
  let base = "";
  let previousExitCode: typeof process.exitCode;

  beforeEach(() => {
    // A Git hook that runs these tests has them set for the repository of oma.
    for (const name of ["DIR", "COMMON_DIR", "WORK_TREE", "INDEX_FILE"])
      vi.stubEnv(`GIT_${name}`, undefined);
    previousExitCode = process.exitCode;
    base = realpathSync.native(mkdtempSync(path.join(tmpdir(), "oma run ")));
    app.top = path.join(base, "my app");
    app.dir = path.join(app.top, inner);
    app.cwd = app.dir;
    mkdirSync(app.dir, { recursive: true });
    git(app.top, ["init", "-q", "-b", "main"]);
    const config = [
      "user.name=Tester",
      "user.email=tester@example.com",
      "commit.gpgsign=false",
      "core.autocrlf=false",
    ];
    for (const entry of config) git(app.top, ["config", ...entry.split("=")]);
    app.write(
      ".gitignore",
      ".agents/results/\n.agents/state/\ndocs/plans/\nnode_modules/\ndata/\n.env.local\n*.log\n",
    );
    app.write(".agents/oma-config.yaml", "language: en\n");
    app.write("src/a.txt", "a\n");
    app.write("src/b.txt", "b\n");
    app.commit("init");
    app.git("checkout", "-q", "-b", "feature/login");
    vi.spyOn(process, "cwd").mockImplementation(() => app.cwd);
    for (const stream of ["log", "error"] as const)
      vi.spyOn(console, stream).mockImplementation((...values) => {
        app.output.push(values.join(" "));
      });
  });

  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllEnvs();
    process.exitCode = previousExitCode;
    rmSync(base, { recursive: true, force: true, maxRetries: 5 });
  });

  return app;
}
