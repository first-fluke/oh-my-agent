import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createInterface } from "node:readline";
import pMap from "p-map";
import { sha256Hex } from "../../../utils/hash.js";
import { evalConcurrency } from "./concurrency.js";
import {
  awaitDispatchResult,
  type DispatchUsage,
  unwrapVendorEnvelope,
} from "./envelope.js";
import {
  checkProject,
  prepareProject,
  projectDiff,
  projectHash,
} from "./project.js";
import { isWorkflow, placeSkill, type SkillVersion } from "./skill-version.js";
import {
  type EvalArm,
  JUDGE_DEFAULT_RUBRIC,
  type JudgeDispatchFn,
  type LiveDispatchFn,
  type RolloutEntry,
  type RolloutExpectation,
  SKILL_EVAL_PROTOCOL_REVISION,
  type TaskFixture,
} from "./types.js";

// --- Live execution (M2) ---

/**
 * Deterministic short content hash (sha256, first 16 hex chars).
 * Used for rollout provenance (task and prompt) so `--mock` can tell a recording
 * apart from one made against different inputs.
 */
export function contentHash(text: string): string {
  return sha256Hex(text).slice(0, 16);
}

/** Pin the effective checker and protocol so cached judge scores cannot survive evaluator changes. */
export function taskFixtureHash(task: TaskFixture): string {
  const checker =
    task.checker.type === "judge"
      ? { type: "judge", rubric: task.checker.rubric ?? JUDGE_DEFAULT_RUBRIC }
      : task.checker;
  return contentHash(
    JSON.stringify({
      protocolRevision: SKILL_EVAL_PROTOCOL_REVISION,
      id: task.id,
      skill: task.skill,
      domain: task.domain,
      prompt: task.prompt,
      checker,
      weight: task.weight,
      replaceInSkill: task.replace_in_skill,
      project: task.project && projectHash(task.project),
    }),
  );
}

/**
 * Build the {@link RolloutExpectation} describing the inputs currently on disk,
 * for `loadRolloutEntries` to validate recorded rollouts against.
 *
 * Pass `skillBodyHash: undefined` when there is no single skill to compare — the
 * `_all` aggregate spans many skills — which skips that validation while still
 * checking the task/evaluator contract and prompt drift.
 */
export function buildRolloutExpectation(
  tasks: TaskFixture[],
  skillBodyHash: string | undefined,
): RolloutExpectation {
  return {
    skillBodyHash,
    promptHashes: new Map(tasks.map((t) => [t.id, contentHash(t.prompt)])),
    taskHashes: new Map(tasks.map((task) => [task.id, taskFixtureHash(task)])),
  };
}

/**
 * Compute a deterministic hash for a set of task IDs (sorted).
 * Used to name rollout files so replay is hash-addressed and not date/random-based.
 */
export function taskSetHash(taskIds: string[]): string {
  return contentHash([...taskIds].sort().join("\n"));
}

/** Judge responses are kept for audit; a verdict alone cannot be reviewed. */
export const JUDGE_RESPONSE_LIMIT = 2_000;

export interface JudgeVerdict {
  score: 0 | 1;
  /** Unwrapped judge text, bounded to JUDGE_RESPONSE_LIMIT characters. */
  response: string;
  usage: DispatchUsage;
}

/**
 * Parse a PASS/FAIL verdict from judge text. The leading token decides when
 * present; otherwise the first occurrence wins; anything else is a FAIL.
 */
export function parseJudgeVerdict(text: string): 0 | 1 {
  const upper = unwrapVendorEnvelope(text).trim().toUpperCase();
  if (upper.startsWith("PASS")) return 1;
  if (upper.startsWith("FAIL")) return 0;
  const passIdx = upper.indexOf("PASS");
  const failIdx = upper.indexOf("FAIL");
  if (passIdx === -1) return 0;
  if (failIdx === -1) return 1;
  return passIdx < failIdx ? 1 : 0;
}

/**
 * Grade a single arm's output using an LLM judge and keep the judge's text.
 *
 * Judge prompt format (design 016):
 *   task prompt + candidate output + rubric + "Answer with exactly PASS or FAIL"
 *
 * The candidate output and the judge response are unwrapped from vendor
 * envelopes first, so grading and parsing see answers rather than JSON
 * bookkeeping. Deterministic for a fixed dispatchFn.
 */
export async function judgeVerdict(
  taskPrompt: string,
  output: string,
  rubric: string,
  dispatchFn: JudgeDispatchFn,
): Promise<JudgeVerdict> {
  const gradingPrompt = [
    "You are a grading judge. Evaluate whether the following output correctly answers the task.",
    "",
    "## Task prompt",
    taskPrompt,
    "",
    "## Candidate output",
    unwrapVendorEnvelope(output),
    "",
    "## Grading rubric",
    rubric,
    "",
    "Answer with exactly PASS or FAIL (no other text).",
  ].join("\n");

  const result = await awaitDispatchResult(dispatchFn(gradingPrompt));
  const response = unwrapVendorEnvelope(result.output);
  return {
    score: parseJudgeVerdict(response),
    response: response.slice(0, JUDGE_RESPONSE_LIMIT),
    usage: result.usage,
  };
}

export const MAX_TRIALS = 10;

export interface LiveRolloutOptions {
  tasks: TaskFixture[];
  /** The installed skill, which the treatment arm gets. */
  skill: SkillVersion;
  /** Another version of it for a third arm. */
  draft?: SkillVersion;
  dispatchFn: LiveDispatchFn;
  judgeFn?: JudgeDispatchFn;
  trials?: number;
}

/**
 * Run every task once per trial without the skill (baseline), with the installed
 * one (treatment) and, when given, with the draft. A skill is loaded by its text
 * in front of the task, and its files lie in the folder that this text names.
 *
 * Judge tasks and commands get their verdict (0|1) right after the run. It is
 * stored in `entry.score`, so that --mock replays without a model.
 *
 * Every arm runs in a folder of its own under a session temp directory.
 * cleanupTmp() removes all of them, including failed comparisons.
 */
export async function collectLiveRollouts({
  tasks,
  skill,
  draft,
  dispatchFn,
  judgeFn,
  trials = 1,
}: LiveRolloutOptions): Promise<{
  rollouts: RolloutEntry[];
  cleanupTmp: () => void;
}> {
  if (!Number.isInteger(trials) || trials < 1 || trials > MAX_TRIALS)
    throw new Error(`trials must be an integer between 1 and ${MAX_TRIALS}`);
  // A throwaway workspace keeps arms away from project files. The model can see
  // its path, so no name says that this is an evaluation or which arm runs.
  const tmpBase = mkdtempSync(join(tmpdir(), "oma-run-"));
  const cleanupTmp = () => {
    try {
      rmSync(tmpBase, { recursive: true, force: true });
    } catch {
      // best-effort cleanup
    }
  };

  const versions: Array<[EvalArm, SkillVersion | undefined]> = [
    ["baseline", undefined],
    ["treatment", skill],
  ];
  if (draft) versions.push(["draft", draft]);

  const runArm = async (
    task: TaskFixture,
    arm: EvalArm,
    version: SkillVersion | undefined,
  ): Promise<RolloutEntry> => {
    const { checker, project } = task;
    const runDir = mkdtempSync(join(tmpBase, "work-"));
    const start = project ? await prepareProject(project, runDir) : "";
    // Trust boundary: SKILL.md and task.prompt are user-authored content from the
    // local workspace, and --live is an explicit opt-in.
    const prompt = version?.body
      ? `${placeSkill(version, runDir, task.replace_in_skill)}\n\n---\n\n${task.prompt}`
      : task.prompt;
    const work = version && isWorkflow(version) ? "team" : "work";
    const { output, usage } = await awaitDispatchResult(
      dispatchFn(arm, prompt, runDir, project ? work : "read"),
    );
    const entry: RolloutEntry = {
      taskId: task.id,
      arm,
      output,
      ...(usage.status === "actual" ? { usage } : {}),
      // No skillBodyHash on the baseline: it withholds the skill, so editing
      // SKILL.md does not invalidate that arm.
      ...(version ? { skillBodyHash: version.hash } : {}),
      promptHash: contentHash(task.prompt),
      taskHash: taskFixtureHash(task),
      ...(project ? { diff: await projectDiff(runDir, start) } : {}),
    };
    if (checker.type === "judge" && judgeFn) {
      const verdict = await judgeVerdict(
        task.prompt,
        project
          ? `${output}\n\n## Changes in the project\n${entry.diff || "none"}`
          : output,
        checker.rubric ?? JUDGE_DEFAULT_RUBRIC,
        judgeFn,
      );
      entry.score = verdict.score;
      entry.judgeResponse = verdict.response;
      if (verdict.usage.status === "actual") entry.judgeUsage = verdict.usage;
    }
    if (checker.type === "command" && project) {
      const check = await checkProject(project, runDir, checker.run, output);
      entry.score = check.score;
      entry.check = check.output;
    }
    return entry;
  };

  const collectTask = async (task: TaskFixture): Promise<RolloutEntry[]> => {
    const collected: RolloutEntry[] = [];
    for (let trial = 0; trial < trials; trial += 1) {
      // The arms of a trial start together in separate folders; the arm started
      // first changes with the trial, so that position cannot favor one arm.
      const shift = trial % versions.length;
      const order = [...versions.slice(shift), ...versions.slice(0, shift)];
      const runs = await Promise.allSettled(
        order.map(([arm, version]) => runArm(task, arm, version)),
      );
      const failure = runs.find((run) => run.status === "rejected");
      if (failure) {
        const { reason } = failure;
        console.warn(
          `[oma skill eval] trial ${trial + 1} of task ${task.id} could not be measured: ${reason instanceof Error ? reason.message : String(reason)}. Excluding it for every arm.`,
        );
        continue;
      }
      collected.push(
        ...runs
          .flatMap((run) => (run.status === "fulfilled" ? [run.value] : []))
          .map((entry) => (trials > 1 ? { ...entry, trial } : entry))
          .sort((a, b) => a.arm.localeCompare(b.arm)),
      );
    }
    return collected;
  };

  const perTask = await pMap(tasks, collectTask, {
    concurrency: evalConcurrency(),
  });
  return { rollouts: perTask.flat(), cleanupTmp };
}

/**
 * Write captured rollouts to `<taskDir>/_rollouts/<hash>.json`.
 * Filename is a deterministic hash of the task ID set — no Date.now/random.
 * Entries are sorted by (taskId, arm) for byte-identical output on repeated runs.
 * Judge verdicts (entry.score) are included so --mock replay is fully offline.
 *
 * Entries carry provenance (`skillBodyHash` on treatment; `promptHash` and full
 * `taskHash` on both) so replay rejects changed skill bodies, task/checker
 * contracts, or evaluator protocol revisions. See `loadRolloutEntries`.
 */
export function writeRolloutRecord(
  taskDir: string,
  rollouts: RolloutEntry[],
): string {
  const taskIds = [...new Set(rollouts.map((r) => r.taskId))];
  const hash = taskSetHash(taskIds);
  const rolloutsDir = join(taskDir, "_rollouts");
  mkdirSync(rolloutsDir, { recursive: true });

  // Sort entries for deterministic JSON
  const sorted = [...rollouts].sort((a, b) => {
    const idCmp = a.taskId.localeCompare(b.taskId);
    if (idCmp !== 0) return idCmp;
    const armCmp = a.arm.localeCompare(b.arm);
    if (armCmp !== 0) return armCmp;
    return (a.trial ?? 0) - (b.trial ?? 0);
  });

  const filePath = join(rolloutsDir, `${hash}.json`);
  writeFileSync(filePath, JSON.stringify(sorted, null, 2), "utf-8");
  return filePath;
}

/**
 * Prompt the user for a yes/no confirmation on stdin.
 * Returns a Promise<boolean> that resolves to true on "y"/"yes" (case-insensitive).
 * Resolves to false on any other input or when stdin is not a TTY.
 */
export function promptConfirm(question: string): Promise<boolean> {
  return new Promise((res) => {
    if (!process.stdin.isTTY) {
      // Non-interactive: reject by default (safe)
      res(false);
      return;
    }
    const rl = createInterface({
      input: process.stdin,
      // stdout is reserved for the report.
      output: process.stderr,
    });
    rl.question(question, (answer) => {
      rl.close();
      res(
        answer.trim().toLowerCase() === "y" ||
          answer.trim().toLowerCase() === "yes",
      );
    });
  });
}
