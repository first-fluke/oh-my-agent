import { existsSync } from "node:fs";
import type { Command } from "commander";
import { verifyJudgeArtifacts } from "../../state/judge-verifier.js";
import {
  addOutputOptions,
  resolveJsonMode,
  runAction,
} from "../../utils/cli-framework.js";
import { resolveProjectRoot } from "../../utils/fs-utils.js";
import { collectVerifyReport, isValidAgent, VALID_AGENTS } from "./report.js";
import type { VerifySelection } from "./run-selection.js";
import {
  DEFAULT_MAX_FALSE_FIRE_PCT,
  DEFAULT_MAX_MISSED_FIRE_PCT,
  runVerifyTriggers,
} from "./triggers-command.js";
import { renderTriggersReport } from "./triggers-ui.js";
import {
  printVerifyError,
  renderJudgeVerification,
  renderVerifyReport,
} from "./ui.js";

export async function verify(
  agentType: string,
  workspace: string,
  jsonMode = false,
  selection: VerifySelection = {},
): Promise<void> {
  const normalized = agentType.toLowerCase();
  if (!isValidAgent(normalized)) {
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

  const report = collectVerifyReport(normalized, resolvedWorkspace, selection);

  if (jsonMode) {
    console.log(JSON.stringify(report, null, 2));
    process.exit(report.summary.failed > 0 ? 1 : 0);
  }

  renderVerifyReport(report);
  process.exit(report.summary.failed > 0 ? 1 : 0);
}

export interface VerifyTriggersOptions {
  json?: boolean;
  output?: string;
  corpus?: string;
  maxFalseFire?: string;
  maxMissedFire?: string;
}

export async function verifyTriggers(
  options: VerifyTriggersOptions,
): Promise<void> {
  const jsonMode = resolveJsonMode(options);
  const maxFalseFire = options.maxFalseFire
    ? Number(options.maxFalseFire)
    : DEFAULT_MAX_FALSE_FIRE_PCT;
  const maxMissedFire = options.maxMissedFire
    ? Number(options.maxMissedFire)
    : DEFAULT_MAX_MISSED_FIRE_PCT;

  const { report, thresholds, passed } = await runVerifyTriggers({
    corpusPath: options.corpus,
    maxFalseFire,
    maxMissedFire,
  });

  if (jsonMode) {
    console.log(JSON.stringify({ ok: passed, thresholds, report }, null, 2));
  } else {
    renderTriggersReport(report, thresholds, passed);
  }
  process.exit(passed ? 0 : 1);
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
 * judge report is bound to an independent qa-reviewer run, or the inline
 * fallback is on record. Reads artifacts only.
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

/**
 * `verify` is a parent command with three faces:
 *   - `oma verify agent <agent-type>` verifies a subagent's output against
 *     acceptance checks.
 *   - `oma verify judge` checks that the `/oma-mode` judge report is bound to
 *     an independent qa-reviewer run.
 *   - `oma verify triggers` measures the keyword detector's trigger accuracy
 *     against a labeled prompt corpus.
 * The old short form `oma verify <agent-type>` was removed when command paths
 * were standardized: the canonical surface (utils/command-surface.ts) rejects
 * it before Commander parses, and the error names `oma verify agent
 * <agent-type>` (see REMOVED_POSITIONAL_FORMS). Do not re-add it as an alias.
 */
export function registerVerify(program: Command): void {
  const verifyCmd = program
    .command("verify")
    .description(
      "Verify subagent output (backend/frontend/mobile/qa/debug/pm), the /oma-mode judge run, or keyword-detector trigger accuracy",
    );

  addOutputOptions(
    verifyCmd
      .command("agent <agent-type>", { isDefault: true, hidden: true })
      .description(
        "Run the check battery on one agent's output (backend, frontend, mobile, qa, debug, pm)",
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
        "Check that the /oma-mode judge report is bound to an independent qa-reviewer run",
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
      .command("triggers")
      .description(
        "Measure keyword-detector trigger accuracy against a labeled prompt corpus",
      )
      .option("--corpus <path>", "Override the trigger corpus JSON path")
      .option(
        "--max-false-fire <pct>",
        `Fail if false-fire rate exceeds this percent (default ${DEFAULT_MAX_FALSE_FIRE_PCT})`,
      )
      .option(
        "--max-missed-fire <pct>",
        `Fail if missed-fire rate exceeds this percent (default ${DEFAULT_MAX_MISSED_FIRE_PCT})`,
      ),
  ).action(
    runAction(
      async (options) => {
        await verifyTriggers(options);
      },
      { supportsJsonOutput: true },
    ),
  );
}
