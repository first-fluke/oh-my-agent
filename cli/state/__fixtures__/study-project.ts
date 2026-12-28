/**
 * The small project of the study's self-test, for the states that it plays.
 * docs/artifacts/verified-agent-workflows/study/harness/selftest_cases.py has
 * the original, with one name (S12, C1, ...) for every state.
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { CheckExecution } from "../../io/command-execution.js";
import { FixtureSessionExecution } from "../../test/agent-execution-fixture.js";
import {
  type AgentClaim,
  type AgentRun,
  beginAgentRun,
  finishAgentRun,
} from "../agent-results.js";
import {
  planSessionResume,
  type ResumeProgressReport,
  type ResumeTask,
  resumeSession,
} from "../agent-resume.js";
import { atomicWriteJson } from "../events.js";
import { runtimeStateDir } from "../project-runtime.js";
import { type Decision, finishAndDecide } from "../recheck.js";
import { type GitProject, useGitProject } from "./git-project.js";

const test = (name: string, module: string, assertion: string) =>
  `import assert from "node:assert/strict";
import { test } from "node:test";
import ${module};
test("${name}", () => assert.equal(${assertion}));
`;
export const STUDY_FILES = {
  "lib/limit.mjs": `// Admits a request while the count is below the limit.
import { offset } from "./util.mjs";
export const allow = (count, limit) => count + offset <= limit;
`,
  "lib/util.mjs": "export const offset = 0;\n",
  "lib/other.mjs": "export const double = (x) => x * 2;\n",
  "tests/limit.test.mjs": test(
    "far above the limit is rejected",
    '{ allow } from "../lib/limit.mjs"',
    "allow(5, 3), false",
  ),
  "tests/repro.test.mjs": test(
    "at the limit is rejected, just below it is not",
    '{ allow } from "../lib/limit.mjs"',
    '[allow(3, 3), allow(2, 3)].join(), "false,true"',
  ),
  "tests/other.test.mjs": test(
    "double",
    '{ double } from "../lib/other.mjs"',
    "double(2), 4",
  ),
  "docs/usage.check.mjs": test(
    "the example holds",
    '{ allow } from "../lib/limit.mjs"',
    "allow(0, 3), true",
  ),
  "docs/usage.md": "`allow(0, 3)` admits the first request.\n",
  "README.md": "# Fixture\n",
};
export const BUGGY = "count + offset <= limit";
export const FIXED = "count + offset < limit";
export const check = (id: string, ...files: string[]) => ({
  id,
  criteria: ["AC1"],
  command: [process.execPath, ...files],
  cwd: ".",
});

/** Task `t` of the study: fix the limit. Its tests are its checks. */
export function studyTask(extra: Record<string, unknown> = {}) {
  return {
    id: "t",
    agent: "backend-engineer",
    task: "Fix the limit",
    acceptance_criteria: [{ id: "AC1", description: "The limit is right" }],
    required_checks: [
      check("repro", "tests/repro.test.mjs"),
      check("suite", "tests/limit.test.mjs"),
    ],
    inputs: ["lib/limit.mjs", "lib/util.mjs", "tests"],
    retry_policy: "safe",
    ...extra,
  };
}

export interface StudyProject extends GitProject {
  plan(...tasks: Record<string, unknown>[]): void;
  begin(taskId?: string): AgentRun;
  /** Record a claim, with what is open. No check runs for this. */
  finish(run: AgentRun, claim?: Partial<AgentClaim>): AgentRun;
  /** What `oma agent finish` does: record a claim, and decide about it. */
  settle(
    run: AgentRun,
    claim?: Partial<AgentClaim>,
    options?: { recheck?: boolean; execution?: CheckExecution },
  ): Promise<Decision>;
  /** What `oma agent resume s1 --dry-run` says about a task. */
  resume(taskId?: string): ResumeTask;
  /** What `oma agent resume s1 --no-agents` decides, parents first. */
  decide(
    options?: Partial<Parameters<typeof resumeSession>[0]>,
  ): Promise<ResumeProgressReport>;
  /** Make a record look like that of release 27.6.1, which kept less. */
  age(run: AgentRun, change?: Partial<AgentRun>): void;
}

export function useStudyProject(
  inner = "",
  files = useGitProject(STUDY_FILES, inner),
): StudyProject {
  const claimed = {
    status: "completed",
    changedFiles: [],
    unresolved: [],
    artifacts: [],
  };
  const project: StudyProject = Object.assign(files, {
    plan: (...tasks: Record<string, unknown>[]) =>
      project.write(
        ".agents/results/plan-s1.json",
        JSON.stringify({ max_attempts: 6, tasks }),
      ),
    begin: (taskId = "t") =>
      beginAgentRun({
        root: project.dir,
        workspace: project.dir,
        agentId: "backend-engineer",
        sessionId: "s1",
        taskId,
        vendor: "native",
      }),
    finish: (run: AgentRun, claim: Partial<AgentClaim> = {}) =>
      finishAgentRun(project.dir, run.runId, 0, { ...claimed, ...claim }),
    settle: (
      run: AgentRun,
      claim: Partial<AgentClaim> = {},
      {
        recheck,
        execution = new FixtureSessionExecution(),
      }: { recheck?: boolean; execution?: CheckExecution } = {},
    ) =>
      finishAndDecide(
        project.dir,
        run.runId,
        0,
        { ...claimed, ...claim },
        { execution, recheck },
      ),
    resume: (taskId = "t") => {
      const { tasks } = planSessionResume(project.dir, "s1");
      return tasks.find((task) => task.taskId === taskId) as ResumeTask;
    },
    decide: (options: Partial<Parameters<typeof resumeSession>[0]> = {}) =>
      resumeSession({
        root: project.dir,
        sessionId: "s1",
        execution: new FixtureSessionExecution(),
        ...options,
      }),
    age: (run: AgentRun, change: Partial<AgentRun> = {}) => {
      const file = join(
        runtimeStateDir(project.dir, "agent-runs"),
        `${run.runId}.json`,
      );
      const { checks, ...record }: AgentRun = JSON.parse(
        readFileSync(file, "utf8"),
      );
      for (const key of ["tree", "onlyChecksOpen", "recheck"] as const)
        delete record[key];
      atomicWriteJson(file, {
        ...record,
        checks: checks.map(
          ({ tree: _, recheck: __, alone: ___, place: ____, ...receipt }) =>
            receipt,
        ),
        ...change,
      });
    },
  });
  return project;
}
