import type { Command } from "commander";
import {
  addOutputOptions,
  printResult,
  resolveJsonMode,
  runAction,
} from "../../utils/cli-framework.js";
import { isUnattended } from "../../utils/unattended.js";
import {
  assertClear,
  type MergePlan,
  type MergeReport,
  planMerge,
  runMerge,
  subjectOf,
} from "./merge.js";
import { listed, loadTasks, openProject, type Project } from "./tasks.js";
import { confirmCommits } from "./ui/confirm.js";
import { type FolderReport, makeFolders } from "./worktrees.js";

/** Rows with columns of one width; the last one may be as long as it is. */
function table(rows: string[][]): string[] {
  const widths = (rows[0] ?? []).map((_, column) =>
    Math.max(...rows.map((row) => row[column]?.length ?? 0)),
  );
  return rows.map((row) =>
    row
      .map((cell, i) =>
        i < row.length - 1 ? cell.padEnd(widths[i] ?? 0) : cell,
      )
      .join("  "),
  );
}

function renderFolders(report: FolderReport): string {
  const { branch, tasks, notCommitted } = report;
  const lines = table(
    tasks.map((task) => [
      task.taskId,
      task.role,
      task.folder
        ? `${task.state}  ${task.folder}  on ${task.branch ?? "no branch"}`
        : (task.reason ?? ""),
    ]),
  );
  if (tasks.length === 0) lines.push("The work of all tasks is joined.");
  if (tasks.some(({ state }) => state === "created"))
    lines.push(
      `A new folder starts from the last commit of ${branch}. It has the plan and docs/plans, but no installed packages and no ignored file such as .env.`,
    );
  if (notCommitted.length > 0)
    lines.push(
      `Not in the new folders, because it is not committed: ${listed(notCommitted)}`,
    );
  return lines.join("\n");
}

/** What a yes would do. */
function renderPlan(project: Project, { steps, left }: MergePlan): string {
  return [
    `This writes into ${project.branch}:`,
    ...table([
      ...steps.map((step) => {
        const { uncommitted, branch, head } = step.folder;
        const files = `${uncommitted.length} file${uncommitted.length === 1 ? "" : "s"}`;
        const commit =
          uncommitted.length > 0
            ? `commits ${files} as "${subjectOf(step)}", `
            : "";
        return [
          step.tasks.map(({ id }) => id).join(", "),
          step.tasks[0]?.role ?? "",
          `${commit}merges ${branch ?? head.slice(0, 9)}`,
        ];
      }),
      ...left.map(({ taskId, role, notes }) => [
        taskId,
        role,
        `left: ${notes.join("; ")}`,
      ]),
    ]),
  ].join("\n");
}

function renderReport(report: MergeReport): string {
  const { branch, tasks, checks, stopped } = report;
  const states = {
    merged: `merged into ${branch}`,
    joined: `is in ${branch}`,
    left: "left",
  };
  const lines = table(
    tasks.map(({ taskId, role, state, notes }) => [
      taskId,
      role,
      [states[state], ...notes].join("; "),
    ]),
  );
  if (tasks.length === 0) lines.push("No task has finished work yet.");
  lines.push(
    ...table(
      checks.map(({ id, command, exitCode }) => [
        id,
        exitCode === null ? "did not start" : `exit ${exitCode}`,
        command.join(" "),
      ]),
    ),
  );
  if (stopped) lines.push(stopped);
  return lines.join("\n");
}

export function registerRun(program: Command): void {
  addOutputOptions(
    program
      .command("run:worktrees")
      .description(
        "Give each task of a plan that can start a folder and a branch of its own",
      )
      .requiredOption("--session-id <id>", "Session of the plan")
      .option(
        "--task-id <ids...>",
        "Only these tasks, also when they are joined and need a repair",
      ),
  ).action(
    runAction(
      (options) => {
        const project = openProject(options.sessionId);
        const { list } = loadTasks(project);
        printResult(
          options,
          makeFolders(project, list, options.taskId),
          renderFolders,
        );
      },
      { supportsJsonOutput: true },
    ),
  );

  addOutputOptions(
    program
      .command("run:merge")
      .description(
        "Commit and merge the finished tasks of a plan into the current branch, then run its checks",
      )
      .requiredOption("--session-id <id>", "Session of the plan")
      .option("-y, --yes", "The user agreed to these commits"),
  ).action(
    runAction(
      async (options) => {
        const project = openProject(options.sessionId);
        const tasks = loadTasks(project);
        const plan = planMerge(project, tasks.list);
        assertClear(project, plan);
        if (plan.steps.length > 0 && !options.yes) {
          process.exitCode = 1;
          const ask = !resolveJsonMode(options) && !isUnattended();
          printResult(
            options,
            {
              sessionId: project.sessionId,
              branch: project.branch,
              wouldMerge: plan.steps.map((step) => ({
                taskIds: step.tasks.map(({ id }) => id),
                folder: step.folder.path,
                branch: step.folder.branch,
                commits: step.folder.uncommitted,
                subject: subjectOf(step),
              })),
              left: plan.left,
              ok: false,
            },
            () =>
              renderPlan(project, plan) +
              (ask
                ? ""
                : "\nNothing is changed. Run it again with --yes when the user has agreed to that."),
          );
          if (!ask || !(await confirmCommits(project.branch))) return;
        }
        const report = await runMerge(project, tasks, plan);
        process.exitCode = report.ok ? 0 : 1;
        printResult(options, report, renderReport);
      },
      { supportsJsonOutput: true },
    ),
  );
}
