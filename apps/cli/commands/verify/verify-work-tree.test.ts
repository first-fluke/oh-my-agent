import { execFileSync, spawnSync } from "node:child_process";
import {
  mkdirSync,
  mkdtempSync,
  rmSync,
  utimesSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { Command } from "commander";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { runAction } from "../../utils/cli-framework.js";
import { parseAgent, VALID_AGENTS } from "./agent-types.js";
import { checkHardcodedSecrets, checkTodoComments } from "./codebase-checks.js";
import {
  checkScopeViolation,
  checkTddEvidence,
  taskChanges,
} from "./plan-checks.js";
import { checkQaReport } from "./role-checks.js";

const SECRET = 'const password = "abcdef1234567890";\n';

let base: string;
let root: string;

function write(path: string, content = "x\n", under = root): string {
  const file = join(under, path);
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, content);
  return file;
}

function git(...args: string[]): void {
  execFileSync(
    "git",
    [
      "-c",
      "core.hooksPath=/dev/null",
      "-c",
      "user.name=OMA test",
      "-c",
      "user.email=test@example.com",
      "-c",
      "commit.gpgsign=false",
      ...args,
    ],
    { cwd: root, stdio: "ignore" },
  );
}

function plan(tasks: object[]): void {
  write(".agents/results/plan-s1.json", JSON.stringify({ tasks }));
}

const SHARED_PLAN = [
  { id: "T1", agent: "backend", scope: ["src/api/"] },
  { id: "T2", agent: "frontend-engineer", scope: ["src/web/"] },
];
const session = { sessionId: "s1" };

beforeEach(() => {
  base = mkdtempSync(join(tmpdir(), "oma-verify-tree-"));
  root = join(base, "project");
  mkdirSync(root);
  git("init", "--quiet");
  write("src/api/add.ts");
  write("src/web/page.ts");
  write(".gitignore", ".venv/\ndist/\n");
  git("add", "-A");
  git("commit", "--quiet", "-m", "base");
});

afterEach(() => {
  vi.restoreAllMocks();
  rmSync(base, { recursive: true, force: true });
});

describe("scope check in a shared work tree", () => {
  it("leaves the files of another task to that task", () => {
    plan(SHARED_PLAN);
    write("src/api/add.ts", "changed\n");
    write("src/web/page.ts", "changed\n");
    write("src/web/new.ts");

    expect(checkScopeViolation(root, "backend", session).status).toBe("pass");
    expect(checkScopeViolation(root, "frontend", session).status).toBe("pass");
  });

  it("fails on a new file that no task owns", () => {
    plan(SHARED_PLAN);
    write("infra/new.tf");

    expect(checkScopeViolation(root, "backend", session)).toMatchObject({
      status: "fail",
      message: "1 out-of-scope: infra/new.tf",
    });
  });

  it("does not count files from before the plan, ignored ones or OMA's", () => {
    const before = write("notes.txt");
    utimesSync(before, new Date("2020-01-01"), new Date("2020-01-01"));
    plan(SHARED_PLAN);
    write("dist/out.js");
    write(".agents/results/result-backend-s1.md");
    write(".agents/skills/local/SKILL.md");
    git("worktree", "add", "--quiet", "--detach", join(root, "nested"));
    write("src/api/add.ts", "changed\n");

    expect(checkScopeViolation(root, "backend", session)).toMatchObject({
      status: "pass",
      message: "All 1 files in scope",
    });
  });
});

describe("scope of a project below the repository root", () => {
  it("starts at the project, although Git names files from the repository", () => {
    const project = join(root, "apps/shop");
    write(".agents/oma-config.yaml", "language: en\n", project);
    write(
      ".agents/results/plan-s1.json",
      JSON.stringify({ tasks: SHARED_PLAN }),
      project,
    );
    write("src/api/new.ts", "x\n", project);
    write("src/web/new.ts", "x\n", project);

    expect(checkScopeViolation(project, "backend", session)).toMatchObject({
      status: "pass",
      message: "All 2 files in scope",
    });
    expect(taskChanges(project, "backend", session)?.files).toEqual([
      { path: "apps/shop/src/api/new.ts", status: "added" },
    ]);

    // The same folder at the root of the repository is not the project's.
    write("src/api/add.ts", "changed\n");
    expect(checkScopeViolation(project, "backend", session)).toMatchObject({
      status: "fail",
      message: "1 out-of-scope: src/api/add.ts",
    });
  });
});

describe("run artifacts live at the project root", () => {
  it("finds the plan from a workspace below the root", () => {
    plan(SHARED_PLAN);
    write("infra/new.tf");

    expect(
      checkScopeViolation(join(root, "src/api"), "backend", session).status,
    ).toBe("fail");
  });

  it("finds the plan from a worktree of its own", () => {
    plan(SHARED_PLAN);
    const worktree = join(base, "worktree");
    git("worktree", "add", "--quiet", "--detach", worktree);
    write("src/api/add.ts", "changed\n", worktree);
    vi.spyOn(process, "cwd").mockReturnValue(root);

    expect(checkScopeViolation(worktree, "backend", session)).toMatchObject({
      status: "pass",
      message: "All 1 files in scope",
    });
  });

  it("reads a report written to .agents/results/", () => {
    plan([{ id: "T1", agent: "backend", test_approach: "tdd" }]);
    write(
      ".agents/results/result-backend-T1-r1-s1.md",
      "TDD_EVIDENCE:\n- task: T1\n  red: failed\n  green: passed\n",
    );

    expect(
      checkTddEvidence(root, "backend", {
        sessionId: "s1",
        taskId: "T1",
        runId: "r1",
      }).status,
    ).toBe("pass");
  });
});

describe("QA report", () => {
  it("fails without a report and without a verdict", () => {
    expect(checkQaReport(root, session).status).toBe("fail");
    write(".agents/results/result-qa-s1.md", "Looked at the code.\n");
    expect(checkQaReport(root, session).status).toBe("fail");
  });

  it("takes the newest report of the session, under either role name", () => {
    const first = write(".agents/results/result-qa-T3-r1-s1.md", "no verdict");
    utimesSync(first, new Date("2020-01-01"), new Date("2020-01-01"));
    write(".agents/results/result-qa-reviewer-T3-r2-s1.md", "Verdict: FAIL\n");
    write(".agents/results/result-qa-T3-r9-s2.md", "no verdict");

    expect(checkQaReport(root, session)).toMatchObject({
      status: "pass",
      message: "result-qa-reviewer-T3-r2-s1.md names a verdict",
    });
  });
});

describe("source files come from Git", () => {
  it("does not read what Git ignores", () => {
    write(".venv/lib/vendor.py", SECRET);
    write("dist/bundle.js", "// TODO\n");

    expect(checkHardcodedSecrets(root).status).toBe("pass");
    expect(checkTodoComments(root).status).toBe("pass");
  });

  it("reads a new file before it is added", () => {
    write("src/api/config.ts", SECRET);

    expect(checkHardcodedSecrets(root)).toMatchObject({
      status: "fail",
      message: "Found in: src/api/config.ts",
    });
  });

  it("still reads a workspace that Git ignores as a whole", () => {
    write("dist/config.ts", SECRET);

    expect(checkHardcodedSecrets(join(root, "dist")).status).toBe("fail");
  });
});

describe("agent types", () => {
  const FULL_NAMES = [
    "architecture-reviewer",
    "design-reviewer",
    "qa-reviewer",
    "judge",
    "pm-planner",
    "engineer",
    "backend-engineer",
    "frontend-engineer",
    "mobile-engineer",
    "db-engineer",
    "debug-investigator",
    "refactor-engineer",
    "docs-curator",
    "tf-infra-engineer",
    "research-explorer",
  ];

  it("takes every role by its short and its full name", async () => {
    expect(FULL_NAMES.map(parseAgent)).toEqual([...VALID_AGENTS]);
    for (const name of [...VALID_AGENTS, ...FULL_NAMES]) {
      const seen: string[] = [];
      const program = new Command();
      program.command("agent <agent-type>").action(
        runAction(async (type: string) => {
          seen.push(type);
        }),
      );
      await program.parseAsync(["agent", name], { from: "user" });
      expect(seen).toEqual([name]);
    }
    expect(parseAgent("eval")).toBeUndefined();
    expect(parseAgent("nobody")).toBeUndefined();
  });

  it("runs the call that the workflows make, by a full name", () => {
    plan(SHARED_PLAN);
    const entry = resolve("commands/verify/command.ts");
    const argv = ["bun", "oma", "verify", "agent", "db-engineer"];
    const options = ["--workspace", root, "--session-id", "s1", "--json"];
    const child = spawnSync(
      "bun",
      [
        "-e",
        `import { Command } from "commander"; import { registerVerify } from ${JSON.stringify(entry)}; const program = new Command(); registerVerify(program); await program.parseAsync(${JSON.stringify([...argv, ...options])});`,
      ],
      { encoding: "utf8", timeout: 30_000 },
    );

    expect(child.status, child.stderr || child.stdout).toBe(0);
    expect(JSON.parse(child.stdout)).toMatchObject({ agent: "db", ok: true });
  });
});
