import { existsSync } from "node:fs";
import type { Command } from "commander";
import { verifyJudgeArtifacts } from "../../state/judge-verifier.js";
import { verifyReviewRuns } from "../../state/reviews-verifier.js";
import {
  addOutputOptions,
  resolveJsonMode,
  runAction,
} from "../../utils/cli-framework.js";
import { resolveProjectRoot } from "../../utils/fs-utils.js";
import { collectVerifyReport, parseAgent, VALID_AGENTS } from "./report.js";
import type { VerifySelection } from "./run-selection.js";
import {
  printVerifyError,
  renderJudgeVerification,
  renderReviewsVerification,
  renderVerifyReport,
} from "./ui.js";

export async function verify(
  agentType: string,
  workspace: string,
  jsonMode = false,
  selection: VerifySelection = {},
): Promise<void> {
  const role = parseAgent(agentType);
  if (!role) {
    const error = `Invalid agent type: ${agentType}. Valid types: ${VALID_AGENTS.join(", ")}`;
    if (jsonMode) console.log(JSON.stringify({ ok: false, error }));
    else printVerifyError(error);
    process.exit(2);
  }

  const resolvedWorkspace = workspace || process.cwd();
  if (!existsSync(resolvedWorkspace)) {
    const error = `Workspace not found: ${resolvedWorkspace}`;
    if (jsonMode) console.log(JSON.stringify({ ok: false, error }));
    else printVerifyError(error);
    process.exit(2);
  }

  const report = await collectVerifyReport(role, resolvedWorkspace, selection);

  if (jsonMode) {
    console.log(JSON.stringify(report, null, 2));
    process.exit(report.summary.failed > 0 ? 1 : 0);
  }

  renderVerifyReport(report);
  process.exit(report.summary.failed > 0 ? 1 : 0);
}

export interface VerifyJudgeOptions {
  json?: boolean;
  output?: string;
  sessionId: string;
  iteration?: string;
  emit?: boolean;
}

/**
 * `/oma-mode` judge gate (oma-mode.md Steps 5 and 6): exit 0 only when the
 * judge report is bound to an independent judge run, or the inline fallback is
 * on record, within the limit of judgments. Reads artifacts only.
 */
export async function verifyJudge(options: VerifyJudgeOptions): Promise<void> {
  const result = await verifyJudgeArtifacts({
    projectDir: resolveProjectRoot(),
    sessionId: options.sessionId,
    iteration:
      options.iteration === undefined ? undefined : Number(options.iteration),
    emitOnFail: options.emit !== false,
  });
  if (resolveJsonMode(options)) console.log(JSON.stringify(result, null, 2));
  else renderJudgeVerification(result);
  if (!result.ok) process.exitCode = 1;
}

export interface VerifyReviewsOptions {
  json?: boolean;
  output?: string;
  sessionId: string;
  emit?: boolean;
}

/**
 * `/ultrawork` review gate: exit 0 only when each review that the run recorded
 * as due has a finished reviewer run of its own. Reads artifacts only.
 */
export async function verifyReviews(
  options: VerifyReviewsOptions,
): Promise<void> {
  const result = await verifyReviewRuns({
    projectDir: resolveProjectRoot(),
    sessionId: options.sessionId,
    emitOnFail: options.emit !== false,
  });
  if (resolveJsonMode(options)) console.log(JSON.stringify(result, null, 2));
  else renderReviewsVerification(result);
  if (!result.ok) process.exitCode = 1;
}

/**
 * `verify` is a parent command with three faces:
 *   - `oma verify agent <agent-type>` verifies a subagent's output against
 *     acceptance checks.
 *   - `oma verify reviews` checks that each due `/ultrawork` review has a
 *     reviewer run of its own.
 *   - `oma verify judge` checks that the `/oma-mode` judge report is bound to
 *     an independent judge run.
 * The old short form `oma verify <agent-type>` was removed when command paths
 * were standardized: the canonical surface (utils/command-surface.ts) rejects
 * it before Commander parses, and the error names `oma verify agent
 * <agent-type>` (see REMOVED_POSITIONAL_FORMS). Do not re-add it as an alias.
 */
export function registerVerify(program: Command): void {
  const verifyCmd = program
    .command("verify")
    .description(
      "Verify an agent's output, the /oma-mode judge run or the /ultrawork reviews",
    );

  addOutputOptions(
    verifyCmd
      .command("agent <agent-type>", { isDefault: true, hidden: true })
      .description(
        `Run the check battery on one agent's output. Roles: ${VALID_AGENTS.join(", ")} (or the full agent name, such as db-engineer)`,
      )
      .option("-w, --workspace <path>", "Workspace path", process.cwd())
      .option(
        "--session-id <id>",
        "Verify the specified session plan and reports",
      )
      .option(
        "--task-id <id>",
        "Select one task's scope and report in the session",
      )
      .option(
        "--run-id <id>",
        "Verify one exact run; infer session/task from its receipt",
      ),
  ).action(
    runAction(
      async (agentType, options) => {
        await verify(agentType, options.workspace, resolveJsonMode(options), {
          sessionId: options.sessionId,
          taskId: options.taskId,
          runId: options.runId,
        });
      },
      { supportsJsonOutput: true },
    ),
  );

  addOutputOptions(
    verifyCmd
      .command("judge")
      .description(
        "Check that the /oma-mode judge report is bound to an independent judge run",
      )
      .requiredOption(
        "--session-id <id>",
        "oma-mode session ID in the judge report filename",
      )
      .option(
        "--iteration <n>",
        "Judge iteration to check (default: the latest report)",
      )
      .option(
        "--no-emit",
        "Do not append a gate.failed event when the check fails",
      ),
  ).action(
    runAction(
      async (options) => {
        await verifyJudge(options);
      },
      { supportsJsonOutput: true },
    ),
  );

  addOutputOptions(
    verifyCmd
      .command("reviews")
      .description(
        "Check that each due /ultrawork review has a reviewer run of its own",
      )
      .requiredOption(
        "--session-id <id>",
        "ultrawork session ID in the name of the reviews record",
      )
      .option(
        "--no-emit",
        "Do not append a gate.failed event when the check fails",
      ),
  ).action(
    runAction(
      async (options) => {
        await verifyReviews(options);
      },
      { supportsJsonOutput: true },
    ),
  );
}
