import type { Command } from "commander";
import { goalRuns, listAgentRuns } from "../../state/agent-results.js";
import { loadSessionPlan } from "../../state/task-contract.js";
import {
  addOutputOptions,
  printResult,
  runAction,
} from "../../utils/cli-framework.js";
import { resolveProjectRoot } from "../../utils/fs-utils.js";

/** The numbers that `_shared/core/dispatch.md` (Limits) gives to agents. */
export const REVIEW_ROUNDS = 2;
export const TASK_ATTEMPTS = 3;

/** Exit code 1 stays free for a question that could not be answered. */
const NO_ROUND_LEFT = 3;

/**
 * Tell whether a review may take place once more. The receipts of its runs say
 * how often it did, so no agent has to count: the answer is the same after a
 * compaction, in a new session of the same plan, and on a host without hooks.
 */
export function registerGoalCycle(program: Command): void {
  addOutputOptions(
    program
      .command("goal:cycle")
      .description(
        "Tell whether a review round is left, counted from the run receipts of that review",
      )
      .requiredOption("--session-id <id>", "Session that the review runs in")
      .requiredOption("--task-id <id>", "Task ID of the review")
      .option(
        "--max <n>",
        "Review rounds that the change may have",
        String(REVIEW_ROUNDS),
      ),
  ).action(
    runAction(
      (options) => {
        const { sessionId, taskId } = options;
        const max = Number(options.max);
        if (!Number.isInteger(max) || max < 1)
          throw new Error("--max must be a whole number, 1 or more");

        const root = resolveProjectRoot();
        const plan = loadSessionPlan(root, sessionId);
        const task = plan?.tasks.find(({ id }) => id === taskId);
        if (plan && !task)
          throw new Error(`The plan of ${sessionId} has no task ${taskId}`);
        // `oma agent begin` counts attempts by the same two keys.
        const runs = goalRuns(
          listAgentRuns(root),
          plan?.lineage_id ?? sessionId,
          task?.goal_id ?? taskId,
        );
        const finished = runs.filter(
          (run) => run.status === "completed",
        ).length;
        // A reviewer that broke off used no round, but it used an attempt.
        const attempts = Math.max(plan?.max_attempts ?? TASK_ATTEMPTS, max);
        const left = finished < max && runs.length < attempts;
        if (!left) process.exitCode = NO_ROUND_LEFT;

        printResult(
          options,
          { sessionId, taskId, finished, max, runs: runs.length, left },
          () => {
            const counted = runs.length
              ? `${finished} finished, ${runs.length} of ${attempts} attempts used`
              : `no run of ${taskId} in session ${sessionId} yet`;
            return left
              ? `Review round ${finished + 1}/${max} may start: ${counted}.`
              : `No review round is left: ${counted}. Repair nothing more, keep the results and report what is still open.`;
          },
        );
      },
      { supportsJsonOutput: true },
    ),
  );
}
