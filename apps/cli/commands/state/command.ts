import type { Command } from "commander";
import { syncCoordinationViews } from "../../state/coordination-projection.js";
import {
  listAgentDecisionSubjects,
  listRequiredDecisionCheckpoints,
  resolveDecisionVerifierSid,
  verifyRequiredDecisions,
  verifyRunDecisions,
} from "../../state/decision-verifier.js";
import { setActiveSession } from "../../state/events.js";
import {
  migrateRuntimeState,
  renderRuntimeMigration,
} from "../../state/runtime-migration.js";
import {
  migrateLegacySessions,
  sessionMigrationActions,
} from "../../state/session-migration.js";
import {
  exportSessionSummary,
  renderSessionSummaryResult,
} from "../../state/session-summary.js";
import {
  addOutputOptions,
  printResult,
  runAction,
} from "../../utils/cli-framework.js";
import { resolveProjectRoot } from "../../utils/fs-utils.js";
import { viewInjectLog } from "./inject-log.js";
import {
  archiveStateSessions,
  purgeStateSessions,
  repairStateSessions,
} from "./maintenance.js";
import {
  renderArchivedStateList,
  renderGlobalStateList,
  renderInjectLogView,
  renderRepairResult,
  renderSessionView,
  renderStateList,
  renderSweepResult,
} from "./render.js";
import {
  collectArchivedState,
  collectGlobalState,
  collectState,
  viewSession,
} from "./sessions.js";
import { registerTrajectory } from "./trajectory/command.js";

export function registerState(program: Command): void {
  addOutputOptions(
    program
      .command("state:migrate")
      .description("Migrate project state to the home profile")
      .option("--runtime", "Copy runtime files to HOME and preserve originals")
      .option(
        "--include-active",
        "Also migrate active sessions under session write locks",
      )
      .option("--dry-run", "Preview migration without writing files"),
  ).action(
    runAction(
      async (options) => {
        if (options.runtime === true) {
          if (options.includeActive === true)
            throw new Error(
              "--include-active applies only to session migration",
            );
          const result = await migrateRuntimeState({
            projectDir: resolveProjectRoot(),
            dryRun: options.dryRun === true,
          });
          printResult(options, result, renderRuntimeMigration);
          if (!result.ok) process.exitCode = 1;
          return;
        }
        const result = migrateLegacySessions({
          projectDir: resolveProjectRoot(),
          dryRun: options.dryRun === true,
          includeActive: options.includeActive === true,
        });
        printResult(
          options,
          result,
          () =>
            sessionMigrationActions(result).join("\n") ||
            "No legacy sessions to migrate",
        );
        if (result.failed.length > 0) process.exitCode = 1;
      },
      { supportsJsonOutput: true },
    ),
  );
  // Explicit lookup avoids the legacy `state repair` reserved-word dispatch.
  addOutputOptions(
    program
      .command("state:get <sid>", { hidden: true })
      .description("Inspect one OMA L1 session by ID"),
  ).action(
    runAction(
      async (sid: string, options) => {
        printResult(options, viewSession(sid), renderSessionView);
      },
      { supportsJsonOutput: true },
    ),
  );
  addOutputOptions(
    program
      .command("state [sid]")
      .description("Inspect OMA L1 workflow state")
      .option("--activate <sid>", "Set active session id")
      .option("--category <category>", "Active category", "main")
      .option("--archive", "Move inactive terminal sessions to state archive")
      .option("--archived", "List archived sessions")
      .option(
        "--all-projects",
        "List sessions from every project in the selected profile",
      )
      .option(
        "--project <project>",
        "Filter --all-projects by project ID or path",
      )
      .option("--search <text>", "Search --all-projects session metadata")
      .option("--purge", "Delete inactive sessions older than --older-than")
      .option("--older-than <duration>", "Purge age threshold", "90d")
      .option("--dry-run", "Preview purge without deleting sessions"),
  ).action(
    runAction(
      async (sid: string | undefined, options) => {
        const { activate, category, archive, archived, purge } = options;
        if ((options.project || options.search) && !options.allProjects)
          throw new Error("--project and --search require --all-projects");
        if (options.allProjects) {
          if (sid || activate || archive || archived || purge)
            throw new Error(
              "--all-projects is read-only and only supports --project and --search",
            );
          printResult(
            options,
            collectGlobalState(options),
            renderGlobalStateList,
          );
        } else if (sid === "repair")
          printResult(
            options,
            repairStateSessions(options),
            renderRepairResult,
          );
        else if (activate) {
          setActiveSession(resolveProjectRoot(), category, activate);
          printResult(
            options,
            { activated: activate, category },
            () => `Activated ${category}: ${activate}`,
          );
        } else if (purge)
          printResult(options, purgeStateSessions(options), renderSweepResult);
        else if (archive)
          printResult(
            options,
            archiveStateSessions(options),
            renderSweepResult,
          );
        else if (sid) printResult(options, viewSession(sid), renderSessionView);
        else if (archived)
          printResult(options, collectArchivedState(), renderArchivedStateList);
        else printResult(options, collectState(), renderStateList);
      },
      { supportsJsonOutput: true },
    ),
  );

  addOutputOptions(
    program
      .command("state:repair")
      .description("Repair OMA L1 workflow state files")
      .option("--dry-run", "Preview repairs without writing changes"),
  ).action(
    runAction(
      async (options) => {
        printResult(options, repairStateSessions(options), renderRepairResult);
      },
      { supportsJsonOutput: true },
    ),
  );

  addOutputOptions(
    program
      .command("state:verify")
      .description(
        "Verify that a workflow checkpoint, or a whole run, has its decisions",
      )
      .requiredOption("--workflow <workflow>", "Workflow name")
      .option(
        "--checkpoint <checkpoint>",
        "Required decision checkpoint (without it: every decision that a run of work, ultrawork or oma-mode needs)",
      )
      .option(
        "--instance <id>",
        "Current finding, revision, or attempt identifier (with --checkpoint)",
      )
      .option("--sid <sid>", "Target session id")
      .option("--category <category>", "Active category lookup", "main")
      .option(
        "--no-emit-missing",
        "Do not append a decision.missing event when verification fails",
      ),
  ).action(
    runAction(
      async (options) => {
        const { workflow, checkpoint } = options;
        if (options.instance && !checkpoint)
          throw new Error("--instance belongs to a --checkpoint");
        const projectDir = resolveProjectRoot();
        const sid = resolveDecisionVerifierSid({
          projectDir,
          sid: options.sid,
          category: options.category,
        });
        const emitMissing = options.emitMissing !== false;
        if (!checkpoint) {
          const run = await verifyRunDecisions({
            projectDir,
            sid,
            workflow,
            emitMissing,
          });
          printResult(options, run, ({ ok, missing }) =>
            ok
              ? `Every decision of this /${workflow} run is recorded -> ${sid}`
              : [
                  `Not recorded in this /${workflow} run -> ${sid}:`,
                  ...missing.map(
                    ({ subject, instanceId }) =>
                      `  - ${subject}: ${instanceId}`,
                  ),
                  "Leave out a decision that was never made.",
                ].join("\n"),
          );
          if (!run.ok) process.exitCode = 1;
          return;
        }
        const result = await verifyRequiredDecisions({
          projectDir,
          sid,
          workflow,
          checkpoint,
          instanceId: options.instance,
          emitMissing,
        });
        printResult(options, result, ({ ok, instanceId, missing }) =>
          [
            `${ok ? "Required decisions present" : "Missing required decisions"} for ${workflow}/${checkpoint} (${instanceId}) -> ${sid}${ok ? "" : ":"}`,
            ...missing.map(
              (decision) => `  - ${decision.subject}: ${decision.description}`,
            ),
          ].join("\n"),
        );
        if (!result.ok) process.exitCode = 1;
      },
      { supportsJsonOutput: true },
    ),
  );

  addOutputOptions(
    program
      .command("state:required-decisions [workflow]")
      .description(
        "List workflow checkpoints or available agent decision subjects",
      )
      .option("--agent <id>", "List decision subjects for this agent"),
  ).action(
    runAction(
      async (workflow: string | undefined, options) => {
        if (options.agent && workflow)
          throw new Error("Choose either a workflow or --agent, not both");
        if (options.agent)
          printResult(
            options,
            listAgentDecisionSubjects(options.agent as string),
            (agents) =>
              Object.entries(agents)
                .flatMap(([agentId, decisions]) => [
                  agentId,
                  ...decisions.map((d) => `  - ${d.subject}: ${d.description}`),
                ])
                .join("\n"),
          );
        else
          printResult(
            options,
            listRequiredDecisionCheckpoints(workflow),
            (table) =>
              Object.entries(table)
                .flatMap(([name, checkpoints]) => [
                  name,
                  ...Object.entries(checkpoints).flatMap(
                    ([checkpoint, decisions]) => [
                      `  ${checkpoint}`,
                      ...decisions.map((d) => `    - ${d.subject}`),
                    ],
                  ),
                ])
                .join("\n"),
          );
      },
      { supportsJsonOutput: true },
    ),
  );

  addOutputOptions(
    program
      .command("state:inject-log <sid>")
      .description("List or view per-boundary inject audit logs")
      .option("--entry <file>", "Print a specific inject-log entry"),
  ).action(
    runAction(
      async (sid: string, options) => {
        const view = viewInjectLog(sid, {
          entry: options.entry as string | undefined,
        });
        printResult(options, view, renderInjectLogView);
      },
      { supportsJsonOutput: true },
    ),
  );

  addOutputOptions(
    program
      .command("state:summary [sid]")
      .alias("state:mirror")
      .description("Export a session summary to the coordination store")
      .option("--category <category>", "Active category lookup", "main"),
  ).action(
    runAction(
      async (sid: string | undefined, options) => {
        const resolvedSid = resolveDecisionVerifierSid({
          projectDir: resolveProjectRoot(),
          sid,
          category: options.category as string | undefined,
        });
        const result = await exportSessionSummary({
          projectDir: resolveProjectRoot(),
          sid: resolvedSid,
        });
        printResult(options, result, renderSessionSummaryResult);
        if (!result.written) {
          process.exitCode = 1;
        }
      },
      { supportsJsonOutput: true },
    ),
  );

  addOutputOptions(
    program
      .command("state:sync-views")
      .description(
        "Project L1 workflow events and agent-run receipts into coordination Markdown views",
      )
      .option("--sid <sid>", "Target session id"),
  ).action(
    runAction(
      async (options) => {
        const result = syncCoordinationViews(
          resolveProjectRoot(),
          options.sid as string | undefined,
        );
        printResult(options, result, () =>
          result
            ? `Projected session ${result.sessionId}:\n  session: ${result.sessionPath}\n  task-board: ${result.taskBoardPath}`
            : "No active session or agent runs found to project.",
        );
      },
      { supportsJsonOutput: true },
    ),
  );

  registerTrajectory(program);
}
