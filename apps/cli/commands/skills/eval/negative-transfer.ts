import { randomUUID } from "node:crypto";
import { existsSync, readdirSync } from "node:fs";
import { join } from "node:path";
import pMap from "p-map";
import { evalConcurrency } from "./concurrency.js";
import { loadRolloutEntries, loadTaskFixtures } from "./fixtures.js";
import {
  buildRolloutExpectation,
  collectLiveRollouts,
  contentHash,
  taskFixtureHash,
  writeRolloutRecord,
} from "./rollouts.js";
import { scoreChecker } from "./scoring.js";
import type { SkillVersion } from "./skill-version.js";
import type {
  EvalRunner,
  JudgeDispatchFn,
  LiveDispatchFn,
  NegativeTransfer,
  NegativeTransferCoverage,
  RolloutEntry,
  RolloutExpectation,
  TaskFixture,
} from "./types.js";

/** Find tasks belonging to other skills in the selected domains. */
/** Cross-domain fallback sample size when no same-domain neighbor exists. */
export const CROSS_DOMAIN_NEIGHBOR_LIMIT = 6;

export type NeighborScope = "same-domain" | "cross-domain";

export interface NeighborTask {
  otherSkill: string;
  task: TaskFixture;
  scope: NeighborScope;
}

/**
 * Neighbor tasks for negative-transfer measurement. Same-domain tasks of other
 * skills come first. When a skill's domain has no neighbor at all, a bounded
 * cross-domain sample (round-robin over the other skills) is used instead:
 * interference by an injected body is not limited to its own domain, and a
 * unique domain must not make the check impossible. The scope is reported so
 * the two samples are never mistaken for each other.
 */
export function discoverNeighborTasks(
  skillId: string,
  domains: Set<string>,
  evalRoot: string,
): NeighborTask[] {
  if (!existsSync(evalRoot)) return [];
  let entries: string[];
  try {
    entries = readdirSync(evalRoot);
  } catch {
    return [];
  }

  const sameDomain: NeighborTask[] = [];
  const perSkill: Array<{ otherSkill: string; tasks: TaskFixture[] }> = [];
  for (const entry of entries.sort()) {
    if (entry === skillId || entry.startsWith("_")) continue;
    const otherDir = join(evalRoot, entry);
    try {
      readdirSync(otherDir);
    } catch {
      continue;
    }
    // A project costs many turns, too many for a side check, and a made-up name
    // stands only in the skill of the task itself.
    const fixtures = loadTaskFixtures(otherDir).fixtures.filter(
      (task) => !task.project && !task.replace_in_skill,
    );
    if (fixtures.length === 0) continue;
    perSkill.push({ otherSkill: entry, tasks: fixtures });
    for (const task of fixtures) {
      if (domains.has(task.domain))
        sameDomain.push({ otherSkill: entry, task, scope: "same-domain" });
    }
  }
  if (sameDomain.length > 0) return sameDomain;

  const crossDomain: NeighborTask[] = [];
  for (
    let index = 0;
    crossDomain.length < CROSS_DOMAIN_NEIGHBOR_LIMIT;
    index += 1
  ) {
    let added = false;
    for (const { otherSkill, tasks } of perSkill) {
      const task = tasks[index];
      if (!task) continue;
      crossDomain.push({ otherSkill, task, scope: "cross-domain" });
      added = true;
      if (crossDomain.length >= CROSS_DOMAIN_NEIGHBOR_LIMIT) break;
    }
    if (!added) break;
  }
  return crossDomain;
}

type NeighborScores = {
  scoreWithoutX: number;
  scoreWithX: number;
  runner?: EvalRunner;
};

/** Candidate recordings are separate from the neighbor's own evaluation. */
export function negativeTransferRecordDir(
  evalRoot: string,
  skill: SkillVersion,
  otherSkill: string,
): string {
  return join(evalRoot, skill.id, "_negative-transfer", otherSkill, skill.hash);
}

function scorePair(
  task: TaskFixture,
  entries: RolloutEntry[],
): NeighborScores | null {
  const baseline = entries.find((entry) => entry.arm === "baseline");
  const treatment = entries.find((entry) => entry.arm === "treatment");
  if (!baseline || !treatment) return null;
  try {
    const scoreWithoutX = scoreChecker(
      task.checker,
      baseline.output,
      baseline.score,
    );
    const scoreWithX = scoreChecker(
      task.checker,
      treatment.output,
      treatment.score,
    );
    if (!Number.isFinite(scoreWithoutX) || !Number.isFinite(scoreWithX))
      return null;
    return { scoreWithoutX, scoreWithX, runner: treatment.runner };
  } catch {
    console.warn(
      `[oma skill eval] neg-transfer: skipping neighbor task ${task.id}: missing or invalid checker score.`,
    );
    return null;
  }
}

/** Replay only a paired comparison explicitly recorded for this candidate. */
export function scoreNeighborInMock(
  task: TaskFixture,
  recordDir: string,
  expect?: RolloutExpectation,
  candidateSkill?: string,
): NeighborScores | null {
  if (!candidateSkill || !expect?.skillBodyHash) {
    console.warn(
      `[oma skill eval] neg-transfer: skipping neighbor task ${task.id}: candidate provenance is required.`,
    );
    return null;
  }
  const taskHash = taskFixtureHash(task);
  const rollouts = loadRolloutEntries(recordDir, expect).filter(
    (entry) =>
      entry.taskId === task.id &&
      entry.candidateSkill === candidateSkill &&
      entry.skillBodyHash === expect.skillBodyHash &&
      entry.promptHash === contentHash(task.prompt) &&
      entry.taskHash === taskHash &&
      typeof entry.comparisonId === "string" &&
      entry.comparisonId.length > 0,
  );
  const comparisons = new Map<string, RolloutEntry[]>();
  for (const entry of rollouts) {
    const id = entry.comparisonId as string;
    comparisons.set(id, [...(comparisons.get(id) ?? []), entry]);
  }
  for (const pair of comparisons.values()) {
    // Duplicate or unmatched arms cannot prove one matched comparison.
    if (pair.length !== 2 || pair[0]?.arm === pair[1]?.arm) continue;
    const scores = scorePair(task, pair);
    if (scores) return scores;
  }
  console.warn(
    `[oma skill eval] neg-transfer: skipping neighbor task ${task.id}: no matched candidate recording; run --live --neg-transfer --record.`,
  );
  return null;
}

/** Run both arms now, with the same dispatch and separate workspaces. */
async function collectNeighborPair(
  task: TaskFixture,
  skill: SkillVersion,
  dispatchFn: LiveDispatchFn,
  judgeFn: JudgeDispatchFn | undefined,
  runner: EvalRunner | undefined,
): Promise<{ scores: NeighborScores; rollouts: RolloutEntry[] } | null> {
  if (task.checker.type === "judge" && !judgeFn) {
    console.warn(
      `[oma skill eval] neg-transfer: skipping judge neighbor task ${task.id}: no judge dispatch function.`,
    );
    return null;
  }
  const collected = await collectLiveRollouts({
    tasks: [task],
    skill,
    dispatchFn,
    judgeFn,
  });
  collected.cleanupTmp();
  const comparisonId = randomUUID();
  const rollouts = collected.rollouts.map((entry) => ({
    ...entry,
    candidateSkill: skill.id,
    comparisonId,
    skillBodyHash: skill.hash,
    ...(runner ? { runner } : {}),
  }));
  const scores = scorePair(task, rollouts);
  return scores ? { scores, rollouts } : null;
}

export interface MeasureNegativeTransferOptions {
  skill: SkillVersion;
  domains: Set<string>;
  evalRoot: string;
  mode: "mock" | "live";
  maxTasks?: number;
  dispatchFn?: LiveDispatchFn;
  judgeFn?: JudgeDispatchFn;
  runner?: EvalRunner;
  record?: boolean;
}

/** Explicit coverage prevents an empty or partial result from meaning no regression. */
export async function measureNegativeTransfer(
  options: MeasureNegativeTransferOptions,
): Promise<{
  entries: NegativeTransfer[];
  coverage: NegativeTransferCoverage;
}> {
  const { skill, domains, evalRoot, mode, maxTasks, dispatchFn, judgeFn } =
    options;
  const neighbors = discoverNeighborTasks(skill.id, domains, evalRoot);
  const sampled =
    maxTasks !== undefined && maxTasks > 0
      ? neighbors.slice(0, maxTasks)
      : neighbors;
  if (sampled.length < neighbors.length) {
    console.warn(
      `[oma skill eval] neg-transfer: ${neighbors.length} neighbor tasks found; capping at --max-tasks=${maxTasks} (${neighbors.length - sampled.length} dropped).`,
    );
  }
  const measureNeighbor = async ({
    otherSkill,
    task,
  }: NeighborTask): Promise<NegativeTransfer | null> => {
    const recordDir = negativeTransferRecordDir(evalRoot, skill, otherSkill);
    let scored: NeighborScores | null;
    if (mode === "mock") {
      scored = scoreNeighborInMock(
        task,
        recordDir,
        buildRolloutExpectation([task], skill.hash),
        skill.id,
      );
    } else if (dispatchFn) {
      const comparison = await collectNeighborPair(
        task,
        skill,
        dispatchFn,
        judgeFn,
        options.runner,
      );
      scored = comparison?.scores ?? null;
      if (comparison && options.record)
        writeRolloutRecord(recordDir, comparison.rollouts);
    } else {
      scored = null;
    }
    if (!scored) return null;
    return {
      otherSkill,
      domain: task.domain,
      taskId: task.id,
      candidateSkill: skill.id,
      skillBodyHash: skill.hash,
      ...(scored.runner ? { runner: scored.runner } : {}),
      delta: scored.scoreWithX - scored.scoreWithoutX,
    };
  };
  const measured = await pMap(sampled, measureNeighbor, {
    concurrency: evalConcurrency(),
  });
  const entries: NegativeTransfer[] = measured.filter(
    (entry): entry is NegativeTransfer => entry !== null,
  );
  return {
    entries,
    coverage: {
      status:
        sampled.length > 0 && entries.length === sampled.length
          ? "measured"
          : "insufficient",
      expected: sampled.length,
      scored: entries.length,
      ...(sampled[0] ? { scope: sampled[0].scope } : {}),
    },
  };
}
