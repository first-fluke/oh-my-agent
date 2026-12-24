import { pairedLiftInterval, scoreRollout, weightedMean } from "./scoring.js";
import type { SkillVersion } from "./skill-version.js";
import type { EvalArm, RolloutEntry, TaskFixture } from "./types.js";

const TEXT_OF_ARM = {
  baseline: "none",
  draft: "draft",
  treatment: "current",
} as const satisfies Record<EvalArm, string>;

interface Passes {
  passed: number;
  runs: number;
}

/** What one text reached, over the trials that every text has. */
export interface TextResult extends Passes {
  text: "none" | "draft" | "current";
  /** SKILL.md at four bytes per token. */
  tokens: number;
  /** Means per run; null when the CLI reported nothing. */
  costUsd: number | null;
  seconds: number | null;
  domains: Record<string, Passes>;
}

/** The text that `--against` names. */
export interface Draft {
  path: string;
  version: SkillVersion;
}

/** The draft against the installed text, in the weights of the tasks. */
export interface DraftResult {
  path: string;
  difference: number;
  differenceCi95: { lower: number; upper: number } | null;
}

function mean(values: number[]): number | null {
  return values.length > 0
    ? values.reduce((sum, value) => sum + value, 0) / values.length
    : null;
}

/** Count what each text passed, and compare the draft with the installed text. */
export function compareTexts(
  tasks: TaskFixture[],
  rollouts: RolloutEntry[],
  skill: SkillVersion,
  draft?: Draft,
): { texts: TextResult[]; draft?: DraftResult } {
  const bodies: Array<[EvalArm, string]> = [
    ["baseline", ""],
    ...(draft ? [["draft", draft.version.body] as [EvalArm, string]] : []),
    ["treatment", skill.body],
  ];
  const results = bodies.map(([arm, body]) => ({
    arm,
    text: TEXT_OF_ARM[arm],
    tokens: Math.ceil(Buffer.byteLength(body) / 4),
    passed: 0,
    runs: 0,
    domains: {} as Record<string, Passes>,
    costs: [] as number[],
    durations: [] as number[],
  }));
  const differences: number[] = [];
  const weights: number[] = [];

  for (const task of tasks) {
    const own = rollouts.filter((entry) => entry.taskId === task.id);
    const taskDifferences: number[] = [];
    for (const trial of new Set(own.map((entry) => entry.trial ?? 0))) {
      const scores = new Map<EvalArm, number>();
      const entries = own.filter((entry) => (entry.trial ?? 0) === trial);
      for (const entry of entries) {
        const score = scoreRollout(task, entry);
        if (score !== null) scores.set(entry.arm, score);
      }
      if (results.some(({ arm }) => !scores.has(arm))) continue;
      for (const result of results) {
        const { costUsd, durationMs } =
          entries.find(({ arm }) => arm === result.arm)?.usage ?? {};
        if (typeof costUsd === "number") result.costs.push(costUsd);
        if (typeof durationMs === "number") result.durations.push(durationMs);
        const domain = result.domains[task.domain] ?? { passed: 0, runs: 0 };
        result.domains[task.domain] = domain;
        for (const count of [result, domain]) {
          count.runs += 1;
          count.passed += scores.get(result.arm) ?? 0;
        }
      }
      taskDifferences.push(
        (scores.get("draft") ?? 0) - (scores.get("treatment") ?? 0),
      );
    }
    const difference = mean(taskDifferences);
    if (difference === null) continue;
    differences.push(difference);
    weights.push(task.weight);
  }

  return {
    texts: results.map(({ arm: _, costs, durations, ...result }) => {
      const milliseconds = mean(durations);
      return {
        ...result,
        costUsd: mean(costs),
        seconds: milliseconds === null ? null : milliseconds / 1000,
      };
    }),
    ...(draft
      ? {
          draft: {
            path: draft.path,
            difference: weightedMean(differences, weights),
            differenceCi95: pairedLiftInterval(differences, weights),
          },
        }
      : {}),
  };
}
