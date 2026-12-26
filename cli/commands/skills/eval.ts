import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve, sep } from "node:path";
import { INSTALLED_SKILLS_DIR } from "../../constants/index.js";
import { AGENTS_DIR } from "../../constants/paths.js";
import { compareTexts, type Draft } from "./eval/compare-texts.js";
import { createDispatchPool } from "./eval/concurrency.js";
import {
  buildJudgeDispatchFn,
  buildLiveDispatchFn,
  canWorkInProject,
  resolveEvalRunner,
  resolveSkillIsolation,
} from "./eval/dispatch.js";
import { modelLabel } from "./eval/envelope.js";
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
import {
  isWorkflow,
  loadDraft,
  loadSkill,
  type SkillVersion,
  skillMentions,
  skillVersion,
} from "./eval/skill-version.js";
import type {
  EvalRunner,
  IsolationStatus,
  JudgeDispatchFn,
  LiveDispatchFn,
  SkillsEvalOptions,
  SkillUtilityReport,
  TaskFixture,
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
  skill: SkillVersion,
  live?: Pick<
    MeasureNegativeTransferOptions,
    "dispatchFn" | "judgeFn" | "runner" | "record"
  >,
): ReturnType<typeof measureNegativeTransfer> {
  if (options.negTransfer && target)
    return measureNegativeTransfer({
      skill,
      domains,
      evalRoot,
      mode: live ? "live" : "mock",
      maxTasks: options.maxTasks,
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
  runner: EvalRunner,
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
  const texts = options.against ? 3 : 2;
  const arms = tasks.length * texts * trials + neighbors.length * 2;
  const judges =
    judged(tasks) * texts * trials + judged(neighbors.map((n) => n.task)) * 2;
  const routing = options.routing && target ? tasks.length : 0;

  info("\nSkill eval live run preview:");
  info(`  skill: ${skillId}`);
  info(
    `  tasks: ${tasks.length}  trials: ${trials}  spawns: ${arms} arm + ${judges} judge${routing ? ` + ${routing} routing` : ""} = ${arms + judges + routing} dispatches`,
  );
  info(`  vendor/model: ${modelLabel(runner)}`);
  if (options.against)
    info(`  against: ${options.against} (runs besides the installed skill)`);
  const projects = tasks.filter((task) => task.project).length;
  if (projects < tasks.length)
    info("  read-only: enforced (all spawns use readOnly: true)");
  if (projects > 0)
    info(
      `  projects: ${projects} of ${tasks.length} tasks change a project in a sandbox; their checks then run the changed code here`,
    );
  if (options.record)
    info(`  record: rollouts will be written to ${taskDir}/_rollouts/`);
  if (options.negTransfer)
    info("  neg-transfer: enabled — will sample same-domain neighbor tasks");
  info("");
  return options.yes === true || promptConfirm("Proceed? [y/N] ");
}

/** What the run measures; the `_all` aggregate has no single text. */
function loadTarget({ options, target, workspace }: EvalRun): SkillVersion {
  if (!target) return skillVersion("", "");
  const skill = loadSkill(target, workspace);
  if (options.routing && isWorkflow(skill))
    throw new Error(
      `--routing measures which skill a model loads; the workflow ${target} is started by name`,
    );
  return skill;
}

/** Stop before the first model runs when a task could not measure anything. */
function assertMeasurable(
  tasks: TaskFixture[],
  skill: SkillVersion,
  { vendor }: EvalRunner,
  /** Folder the skill was read from; absent when no single skill is measured. */
  folder?: string,
): void {
  const team = isWorkflow(skill);
  if (!team && folder && !existsSync(join(folder, "SKILL.md")))
    throw new Error(
      `Skill ${skill.id} is not installed: no SKILL.md in ${folder}`,
    );
  const needed = team
    ? "Claude model, which starts the agents of a workflow"
    : "Claude or Codex model";
  for (const { id, project, replace_in_skill: names = {} } of tasks) {
    const missing = Object.keys(names).find(
      (name) => !skillMentions(skill, name),
    );
    if (missing)
      throw new Error(
        `Task ${id} replaces "${missing}", which ${skill.id} does not contain`,
      );
    if (project && !canWorkInProject(vendor, team))
      throw new Error(
        `Task ${id} changes a project. Set agents.eval to a ${needed}; ${vendor} is not kept in its folder.`,
      );
  }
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
  const runner = resolveEvalRunner();
  const skill = loadTarget(run);
  const draft: Draft | undefined = options.against
    ? { path: options.against, version: loadDraft(options.against, skill) }
    : undefined;
  assertMeasurable(
    tasks,
    skill,
    runner,
    target && join(workspace, INSTALLED_SKILLS_DIR, target),
  );
  if (!(await confirmLiveEval(run, trials, runner, info))) {
    info("Aborted by user. No spawns issued.");
    return null;
  }

  // The target skill is withheld from runtime discovery in both arms. That can
  // only be claimed for the real dispatch path and a single skill.
  const isolationVendor = options._liveDispatchFn ? undefined : runner.vendor;
  const isolation: IsolationStatus =
    isolationVendor && target
      ? resolveSkillIsolation(isolationVendor, target)
      : "n/a";
  if (isolation !== "enforced" && isolation !== "n/a") {
    console.warn(
      `[oma skill eval] isolation: ${isolation} for vendor ${isolationVendor} — baseline may be contaminated; result is low-confidence.`,
    );
  }
  const live =
    options._liveDispatchFn ?? buildLiveDispatchFn(workspace, target);
  const judge = options._judgeDispatchFn ?? buildJudgeDispatchFn();
  const pool = createDispatchPool();
  const dispatchFn: LiveDispatchFn = (...args) => pool(() => live(...args));
  const judgeFn: JudgeDispatchFn = (prompt) => pool(() => judge(prompt));

  // Judge and command tasks get their verdict computed inline.
  info("Running live arms...");
  const { rollouts: answers, cleanupTmp } = await collectLiveRollouts({
    tasks,
    skill,
    draft: draft?.version,
    dispatchFn,
    judgeFn,
    trials,
  });
  try {
    const rollouts = answers.map((entry) => ({ ...entry, runner }));
    // Verdicts (entry.score) are persisted so --mock replay is offline.
    if (options.record)
      info(`Rollouts recorded: ${writeRolloutRecord(taskDir, rollouts)}`);
    const transfer = await measureTransfer(run, skill, {
      dispatchFn,
      judgeFn,
      runner,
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
    if (target)
      Object.assign(report, compareTexts(tasks, rollouts, skill, draft));
    if (options.routing) {
      if (!target) {
        attachRouting(report, tasks, [], "unavailable", 0);
      } else {
        // Which skill would be loaded for each task, given every installed
        // description. The baseline dispatch keeps the target body withheld.
        const catalog = loadSkillCatalog(workspace);
        const routingBase = mkdtempSync(join(tmpdir(), "oma-run-"));
        let entries: RoutingEntry[];
        try {
          const choices = await measureRouting({
            tasks,
            target,
            catalog,
            dispatchFn,
            workspace: routingBase,
          });
          entries = choices.map((entry) => ({ ...entry, runner }));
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

/** Say when a replayed recording was made with another CLI or model. */
function warnOnChangedModel(entries: Array<{ runner?: EvalRunner }>): void {
  const recorded = new Set(
    entries.flatMap(({ runner }) => (runner ? [modelLabel(runner)] : [])),
  );
  if (recorded.size === 0) return;
  const current = modelLabel(resolveEvalRunner());
  recorded.delete(current);
  if (recorded.size > 0)
    console.warn(
      `[oma skill eval] recorded with ${[...recorded].join(" and ")}; the eval role now runs ${current}. Do not compare these scores with new ones.`,
    );
}

/** Replay recorded rollouts and judge scores; no LLM dispatch. */
async function evaluateMock(run: EvalRun): Promise<SkillUtilityReport> {
  const { options, workspace, skillId, target, taskDir, tasks } = run;
  // Replay is only sound while the recorded inputs still match what is on disk.
  // `_all` has no single skill to validate; task, evaluator, and prompt drift
  // are still checked.
  const skill = loadTarget(run);
  const transfer = await measureTransfer(run, skill);
  const rollouts = loadRolloutEntries(
    taskDir,
    buildRolloutExpectation(tasks, target && skill.hash),
  );
  const report = computeUtility(skillId, {
    tasks,
    rollouts,
    skippedFiles: run.skippedFiles,
    negativeTransfer: transfer.entries,
    negativeTransferCoverage: transfer.coverage,
  });
  if (target) Object.assign(report, compareTexts(tasks, rollouts, skill));
  const replayed: Array<{ runner?: EvalRunner }> = [
    ...rollouts,
    ...transfer.entries,
  ];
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
      replayed.push(...entries);
    }
  }
  warnOnChangedModel(replayed);
  return report;
}

export async function runSkillsEval(
  jsonMode: boolean,
  options: SkillsEvalOptions = {},
): Promise<void> {
  const workspace = options._workspace ?? process.cwd();
  const skillId = options.skill ?? "_all";
  assertSafeSkillId(skillId);
  if (options.against && !(options.live && options.skill))
    throw new Error("--against needs --live and --skill");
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
