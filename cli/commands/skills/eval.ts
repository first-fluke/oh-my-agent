import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve, sep } from "node:path";
import { AGENTS_DIR } from "../../constants/paths.js";
import { resolveVendor } from "../../platform/agent-config.js";
import {
  buildJudgeDispatchFn,
  buildLiveDispatchFn,
  resolveSkillIsolation,
} from "./eval/dispatch.js";
import { loadRolloutEntries, loadTaskFixtures } from "./eval/fixtures.js";
import {
  discoverNeighborTasks,
  type MeasureNegativeTransferOptions,
  measureNegativeTransfer,
} from "./eval/negative-transfer.js";
import {
  renderSkillUtilityReport,
  serializeSkillUtilityReport,
} from "./eval/report.js";
import {
  buildRolloutExpectation,
  collectLiveRollouts,
  loadSkillMdBody,
  MAX_TRIALS,
  promptConfirm,
  writeRolloutRecord,
} from "./eval/rollouts.js";
import {
  catalogHash,
  loadRoutingRecord,
  loadSkillCatalog,
  measureRouting,
  type RoutingEntry,
  type SkillRoutingSummary,
  summarizeRouting,
  writeRoutingRecord,
} from "./eval/routing.js";
import { computeUtility } from "./eval/scoring.js";
import type {
  IsolationStatus,
  SkillsEvalOptions,
  SkillUtilityReport,
  TaskFixture,
} from "./eval/types.js";

// --- Re-exports (module facade; original public API surface) ---

export {
  buildJudgeDispatchFn,
  buildLiveDispatchFn,
  isolateEvalMemory,
  resolveSkillIsolation,
  runEvalDispatch,
  setupIsolatedSkillsDir,
} from "./eval/dispatch.js";
export {
  parseVendorUsage,
  resolveDispatchResult,
  unwrapVendorEnvelope,
} from "./eval/envelope.js";
export {
  assessRolloutStaleness,
  loadRolloutEntries,
  loadTaskFixtures,
} from "./eval/fixtures.js";
export {
  discoverNeighborTasks,
  measureNegativeTransfer,
  negativeTransferRecordDir,
  scoreNeighborInMock,
} from "./eval/negative-transfer.js";
export {
  renderSkillUtilityReport,
  serializeSkillUtilityReport,
} from "./eval/report.js";
export {
  buildRolloutExpectation,
  collectLiveRollouts,
  contentHash,
  judgeVerdict,
  loadSkillMdBody,
  parseJudgeVerdict,
  promptConfirm,
  taskFixtureHash,
  taskSetHash,
  writeRolloutRecord,
} from "./eval/rollouts.js";
export type { ScoreSkillBodyOptions } from "./eval/score-skill-body.js";
export { scoreSkillBody } from "./eval/score-skill-body.js";
export type { ComputeUtilityOptions } from "./eval/scoring.js";
export {
  computeUtility,
  pairedLiftInterval,
  scoreChecker,
} from "./eval/scoring.js";
export type {
  IsolationStatus,
  JudgeDispatchFn,
  LiveDispatchFn,
  LoadTaskFixturesResult,
  NegativeTransfer,
  NegativeTransferCoverage,
  RolloutEntry,
  RolloutExpectation,
  RolloutStaleReason,
  SkillsEvalOptions,
  SkillUtilityFinding,
  SkillUtilityReport,
  TaskChecker,
  TaskFixture,
} from "./eval/types.js";
export {
  JUDGE_DEFAULT_RUBRIC,
  MIN_TASKS,
  NEG_TRANSFER_FAIL,
  REGEX_OUTPUT_MAX_LEN,
  REGEX_PATTERN_MAX_LEN,
  SKILL_EVAL_PROTOCOL_REVISION,
  UTILITY_FAIL_LIFT,
  UTILITY_WARN_LIFT,
} from "./eval/types.js";

// --- Input validation ---

/** A skill ID names a directory: no path separators, no `..`. */
function assertSafeSkillId(skillId: string): void {
  if (
    skillId.includes("..") ||
    skillId.includes("/") ||
    skillId.includes(sep)
  ) {
    throw new Error(
      `--skill must be a simple identifier (no path separators or '..'): ${skillId}`,
    );
  }
}

/**
 * Resolve `taskDir` to an absolute path and assert it stays under `workspace`.
 * Prevents directory traversal via `--task-dir ../../etc`.
 */
function resolveAndAssertTaskDir(taskDir: string, workspace: string): string {
  const resolved = resolve(taskDir);
  const workspaceResolved = resolve(workspace);
  if (
    resolved !== workspaceResolved &&
    !resolved.startsWith(workspaceResolved + sep)
  ) {
    throw new Error(
      `--task-dir must be inside the workspace root (${workspaceResolved}): got ${resolved}`,
    );
  }
  return resolved;
}

// --- Main entry point ---

function attachRouting(
  report: SkillUtilityReport,
  tasks: TaskFixture[],
  entries: RoutingEntry[],
  status: SkillRoutingSummary["status"],
  catalogSize: number,
): void {
  report.routing = summarizeRouting(tasks, entries, status, catalogSize);
  const byTask = new Map(entries.map((entry) => [entry.taskId, entry]));
  for (const finding of report.findings) {
    const entry = byTask.get(finding.taskId);
    if (entry) finding.routing = entry.outcome;
  }
}

function capTasks<T>(tasks: T[], maxTasks = 0): T[] {
  return maxTasks > 0 ? tasks.slice(0, maxTasks) : tasks;
}

/** The inputs that live and mock evaluation share. */
interface EvalRun {
  options: SkillsEvalOptions;
  workspace: string;
  skillId: string;
  /** Absent for the `_all` aggregate, which has no single skill to withhold. */
  target: string | undefined;
  taskDir: string;
  tasks: TaskFixture[];
  skippedFiles: string[];
  evalRoot: string;
  /** Domains of the skill's own tasks; neighbor tasks are drawn from them. */
  domains: Set<string>;
}

async function measureTransfer(
  { options, target, evalRoot, domains }: EvalRun,
  body: string,
  live?: Pick<
    MeasureNegativeTransferOptions,
    "dispatchFn" | "judgeFn" | "record"
  >,
): ReturnType<typeof measureNegativeTransfer> {
  if (options.negTransfer && target)
    return measureNegativeTransfer({
      skill: target,
      domains,
      evalRoot,
      mode: live ? "live" : "mock",
      maxTasks: options.maxTasks,
      body,
      ...live,
    });
  return {
    entries: [],
    coverage: {
      status: options.negTransfer ? "insufficient" : "not-requested",
      expected: 0,
      scored: 0,
    },
  };
}

/** Print what a live run will cost and ask unless `--yes`. */
async function confirmLiveEval(
  { options, skillId, target, taskDir, tasks, evalRoot, domains }: EvalRun,
  trials: number,
  vendor: string,
  info: (line: string) => void,
): Promise<boolean> {
  const neighbors =
    options.negTransfer && target
      ? capTasks(
          discoverNeighborTasks(target, domains, evalRoot),
          options.maxTasks,
        )
      : [];
  const judged = (list: TaskFixture[]) =>
    list.filter((task) => task.checker.type === "judge").length;
  // Neighbor (negative-transfer) tasks run once; only target tasks repeat.
  const arms = tasks.length * 2 * trials + neighbors.length * 2;
  const judges =
    judged(tasks) * 2 * trials + judged(neighbors.map((n) => n.task)) * 2;
  const routing = options.routing && target ? tasks.length : 0;

  info("\nSkill eval live run preview:");
  info(`  skill: ${skillId}`);
  info(
    `  tasks: ${tasks.length}  trials: ${trials}  spawns: ${arms} arm + ${judges} judge${routing ? ` + ${routing} routing` : ""} = ${arms + judges + routing} dispatches`,
  );
  info(`  vendor/model: ${vendor}`);
  info("  read-only: enforced (all spawns use readOnly: true)");
  if (options.record)
    info(`  record: rollouts will be written to ${taskDir}/_rollouts/`);
  if (options.negTransfer)
    info("  neg-transfer: enabled — will sample same-domain neighbor tasks");
  info("");
  return options.yes === true || promptConfirm("Proceed? [y/N] ");
}

async function evaluateLive(
  run: EvalRun,
  info: (line: string) => void,
): Promise<SkillUtilityReport | null> {
  const { options, workspace, skillId, target, taskDir, tasks } = run;
  const trials = options.trials ?? 1;
  if (!Number.isInteger(trials) || trials < 1 || trials > MAX_TRIALS) {
    throw new Error(`--trials must be an integer between 1 and ${MAX_TRIALS}`);
  }
  const { vendor } = resolveVendor("eval-agent");
  if (!(await confirmLiveEval(run, trials, vendor, info))) {
    info("Aborted by user. No spawns issued.");
    return null;
  }

  const body = target ? loadSkillMdBody(target, workspace) : "";
  // The target skill is withheld from runtime discovery in both arms. That can
  // only be claimed for the real dispatch path and a single skill.
  const isolationVendor = options._liveDispatchFn ? undefined : vendor;
  const isolation: IsolationStatus =
    isolationVendor && target
      ? resolveSkillIsolation(isolationVendor, target)
      : "n/a";
  if (isolation !== "enforced" && isolation !== "n/a") {
    console.warn(
      `[oma skill eval] isolation: ${isolation} for vendor ${isolationVendor} — baseline may be contaminated; result is low-confidence.`,
    );
  }
  const dispatchFn =
    options._liveDispatchFn ?? buildLiveDispatchFn(workspace, target);
  const judgeFn = options._judgeDispatchFn ?? buildJudgeDispatchFn();

  // Judge tasks get their verdict computed inline.
  info("Running live arms...");
  const { rollouts, cleanupTmp } = await collectLiveRollouts(
    tasks,
    body,
    dispatchFn,
    workspace,
    judgeFn,
    trials,
  );
  try {
    // Judge verdicts (entry.score) are persisted so --mock replay is offline.
    if (options.record)
      info(`Rollouts recorded: ${writeRolloutRecord(taskDir, rollouts)}`);
    const transfer = await measureTransfer(run, body, {
      dispatchFn,
      judgeFn,
      record: options.record,
    });
    const report = computeUtility(skillId, {
      tasks,
      rollouts,
      skippedFiles: run.skippedFiles,
      negativeTransfer: transfer.entries,
      negativeTransferCoverage: transfer.coverage,
      isolation,
      isolationVendor,
    });
    if (options.routing) {
      if (!target) {
        attachRouting(report, tasks, [], "unavailable", 0);
      } else {
        // Which skill would be loaded for each task, given every installed
        // description. The baseline dispatch keeps the target body withheld.
        const catalog = loadSkillCatalog(workspace);
        const routingBase = mkdtempSync(join(tmpdir(), "oma-eval-routing-"));
        let entries: RoutingEntry[];
        try {
          entries = await measureRouting({
            tasks,
            target,
            catalog,
            dispatchFn,
            workspace: routingBase,
          });
        } finally {
          rmSync(routingBase, { recursive: true, force: true });
        }
        if (options.record)
          info(
            `Routing recorded: ${writeRoutingRecord(taskDir, target, catalogHash(catalog), entries)}`,
          );
        attachRouting(
          report,
          tasks,
          entries,
          entries.length === tasks.length ? "measured" : "stale",
          catalog.length,
        );
      }
    }
    return report;
  } finally {
    cleanupTmp();
  }
}

/** Replay recorded rollouts and judge scores; no LLM dispatch. */
async function evaluateMock(run: EvalRun): Promise<SkillUtilityReport> {
  const { options, workspace, skillId, target, taskDir, tasks } = run;
  // Replay is only sound while the recorded inputs still match what is on disk.
  // `_all` has no single body to validate; task, evaluator, and prompt drift
  // are still checked.
  const body = target ? loadSkillMdBody(target, workspace) : undefined;
  const transfer = await measureTransfer(run, body ?? "");
  const report = computeUtility(skillId, {
    tasks,
    rollouts: loadRolloutEntries(taskDir, buildRolloutExpectation(tasks, body)),
    skippedFiles: run.skippedFiles,
    negativeTransfer: transfer.entries,
    negativeTransferCoverage: transfer.coverage,
  });
  if (options.routing) {
    if (!target) {
      attachRouting(report, tasks, [], "unavailable", 0);
    } else {
      const catalog = loadSkillCatalog(workspace);
      const { entries, status } = loadRoutingRecord(
        taskDir,
        target,
        catalogHash(catalog),
        tasks,
      );
      attachRouting(report, tasks, entries, status, catalog.length);
    }
  }
  return report;
}

export async function runSkillsEval(
  jsonMode: boolean,
  options: SkillsEvalOptions = {},
): Promise<void> {
  const workspace = options._workspace ?? process.cwd();
  const skillId = options.skill ?? "_all";
  assertSafeSkillId(skillId);
  const taskDir = options.taskDir
    ? resolveAndAssertTaskDir(options.taskDir, workspace)
    : join(workspace, AGENTS_DIR, "eval", skillId);
  const { fixtures, skippedFiles } = loadTaskFixtures(taskDir);
  const tasks = capTasks(fixtures, options.maxTasks);
  const run: EvalRun = {
    options,
    workspace,
    skillId,
    target: skillId === "_all" ? undefined : skillId,
    taskDir,
    tasks,
    skippedFiles,
    evalRoot: options._evalRoot ?? join(workspace, AGENTS_DIR, "eval"),
    domains: new Set(tasks.map((task) => task.domain)),
  };

  // With --json, stdout carries only the report.
  const report = options.live
    ? await evaluateLive(run, jsonMode ? console.error : console.log)
    : await evaluateMock(run);
  if (!report) return;
  if (jsonMode) console.log(serializeSkillUtilityReport(report));
  else renderSkillUtilityReport(report);

  // Insufficient coverage carries no verdict: exit 0 unless --require-coverage.
  const uncovered =
    report.coverage === "insufficient" ||
    report.negativeTransferCoverage?.status === "insufficient";
  if (report.decision === "fail" || (options.requireCoverage && uncovered))
    process.exit(1);
}
