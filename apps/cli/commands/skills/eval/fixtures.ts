import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join, resolve, sep } from "node:path";
import { parse as parseYaml } from "yaml";
import { isRecord } from "../../../utils/type-guards.js";
import { PROJECT_REPO } from "./project.js";
import {
  type LoadTaskFixturesResult,
  type RolloutEntry,
  type RolloutExpectation,
  type RolloutStaleReason,
  rolloutEntrySchema,
  type TaskFixture,
  taskFixtureSchema,
} from "./types.js";

// --- Task loading ---

/**
 * Apply judge-default resolution to a raw parsed fixture object (in-place).
 *
 * Design 016 amendment 2026-06-04: judge is the DEFAULT checker.
 * - No `checker` field at all → inject `{ type: "judge" }`.
 * - `checker` present but `type` absent → set `type: "judge"`.
 * - `checker` present with explicit `type` → leave unchanged.
 *
 * If a top-level `rubric` field exists and `checker` was absent, it is folded
 * into the injected judge checker so fixtures can be written as:
 *   rubric: "Does the output …?"   (no checker block at all)
 */
function applyCheckerDefaults(fixture: unknown): unknown {
  if (!isRecord(fixture)) return fixture;
  if (!isRecord(fixture.checker)) {
    const { rubric } = fixture;
    fixture.checker = {
      type: "judge",
      ...(typeof rubric === "string" && rubric ? { rubric } : {}),
    };
  } else if (typeof fixture.checker.type !== "string") {
    fixture.checker.type = "judge";
  }
  return fixture;
}

/**
 * Decide whether a recorded rollout entry still describes the inputs currently
 * on disk. Returns `null` when the entry is usable, or the reason it is not.
 *
 * Rules, given a caller-supplied {@link RolloutExpectation}:
 * - `treatment` arm must carry a `skillBodyHash` matching the current SKILL.md
 *   body. A treatment output is a function of that body; replaying one recorded
 *   under a different body reports a stale score as a current measurement.
 * - Both arms must carry a `promptHash` matching the current fixture prompt when
 *   the caller supplied a hash for that taskId.
 * - Both arms must match the full task/evaluator hash when supplied. This pins
 *   effective judge rubrics and the scorer protocol, including implicit defaults.
 * - A recording that predates provenance tracking is unverifiable, so it is
 *   rejected rather than trusted. Re-run `--live --record` to replace it.
 *
 * A dimension the caller left `undefined` is not checked — it has nothing to
 * compare against and inventing a verdict would be worse than skipping it.
 */
export function assessRolloutStaleness(
  entry: RolloutEntry,
  expect: RolloutExpectation,
): RolloutStaleReason | null {
  if (expect.skillBodyHash !== undefined && entry.arm === "treatment") {
    if (entry.skillBodyHash === undefined) return "missing-provenance";
    if (entry.skillBodyHash !== expect.skillBodyHash) {
      return "skill-body-changed";
    }
  }

  const expectedPromptHash = expect.promptHashes?.get(entry.taskId);
  if (expectedPromptHash !== undefined) {
    if (entry.promptHash === undefined) return "missing-provenance";
    if (entry.promptHash !== expectedPromptHash) return "prompt-changed";
  }

  const expectedTaskHash = expect.taskHashes?.get(entry.taskId);
  if (expectedTaskHash !== undefined) {
    if (entry.taskHash === undefined) return "missing-provenance";
    if (entry.taskHash !== expectedTaskHash) return "task-changed";
  }

  return null;
}

/** The folder of a task's project; it has to lie beside the task files. */
function resolveProject(project: string, taskDir: string): string {
  const root = resolve(taskDir);
  const folder = resolve(root, project);
  if (
    !folder.startsWith(root + sep) ||
    !existsSync(join(folder, PROJECT_REPO))
  ) {
    throw new Error(
      `project ${project} needs a folder ${PROJECT_REPO}/ beside the task`,
    );
  }
  return folder;
}

const STALE_REASON_TEXT: Record<RolloutStaleReason, string> = {
  "missing-provenance":
    "recorded before provenance tracking, so it cannot be verified",
  "skill-body-changed":
    "recorded against a different SKILL.md or other files beside it",
  "prompt-changed": "recorded against a different fixture prompt",
  "task-changed":
    "recorded against a different task/checker contract or evaluator protocol",
};

/**
 * Load task fixture YAML files from a directory.
 * Files that fail to parse or fail schema validation are skipped with a
 * console.warn (no silent truncation — design T1-c).
 */
export function loadTaskFixtures(taskDir: string): LoadTaskFixturesResult {
  if (!existsSync(taskDir)) return { fixtures: [], skippedFiles: [] };
  let entries: string[];
  try {
    entries = readdirSync(taskDir);
  } catch {
    return { fixtures: [], skippedFiles: [] };
  }

  const fixtures: TaskFixture[] = [];
  const skippedFiles: string[] = [];

  for (const entry of entries.sort()) {
    // Skip rollouts sub-directory and non-yaml files
    if (entry.startsWith("_")) continue;
    if (!entry.endsWith(".yaml") && !entry.endsWith(".yml")) continue;
    const filePath = join(taskDir, entry);
    try {
      const raw = readFileSync(filePath, "utf-8");
      const parsed = applyCheckerDefaults(parseYaml(raw));
      const { error } = taskFixtureSchema.safeParse(parsed);
      if (error)
        throw new Error(
          `does not match TaskFixture schema (${error.issues[0]?.message})`,
        );
      // The file's own object: its hash depends on the order of its keys.
      const task = parsed as TaskFixture;
      if (task.project) task.project = resolveProject(task.project, taskDir);
      fixtures.push(task);
    } catch (err) {
      const reason = err instanceof Error ? err.message : String(err);
      console.warn(`[oma skill eval] skipped ${entry}: ${reason}`);
      skippedFiles.push(entry);
    }
  }
  return { fixtures, skippedFiles };
}

/**
 * Load rollout entries from `_rollouts/` under a task directory.
 * Deterministic: files are sorted before reading; no Date.now/random.
 *
 * When `expect` is supplied, entries that no longer match the inputs on disk are
 * discarded and reported via console.warn (one line per file — no silent
 * truncation, design T1-c). Callers that pass nothing get every well-formed
 * entry, which is only correct when there is no current state to compare
 * against. See {@link assessRolloutStaleness}.
 */
export function loadRolloutEntries(
  taskDir: string,
  expect?: RolloutExpectation,
): RolloutEntry[] {
  const rolloutsDir = join(taskDir, "_rollouts");
  if (!existsSync(rolloutsDir)) return [];
  let entries: string[];
  try {
    entries = readdirSync(rolloutsDir);
  } catch {
    return [];
  }

  const validating =
    expect !== undefined &&
    (expect.skillBodyHash !== undefined ||
      expect.promptHashes !== undefined ||
      expect.taskHashes !== undefined);

  const rollouts: RolloutEntry[] = [];
  for (const entry of entries.sort()) {
    if (!entry.endsWith(".json")) continue;
    const filePath = join(rolloutsDir, entry);
    const parsedEntries: RolloutEntry[] = [];
    try {
      const raw = readFileSync(filePath, "utf-8");
      const parsed: unknown = JSON.parse(raw);
      // Each file may contain a single entry or an array of entries
      for (const item of Array.isArray(parsed) ? parsed : [parsed]) {
        const result = rolloutEntrySchema.safeParse(item);
        if (result.success) parsedEntries.push(result.data);
      }
    } catch {
      // Skip malformed rollout files
      continue;
    }

    if (!validating) {
      rollouts.push(...parsedEntries);
      continue;
    }

    const reasons = new Set<RolloutStaleReason>();
    let discarded = 0;
    for (const item of parsedEntries) {
      const reason = assessRolloutStaleness(item, expect);
      if (reason === null) {
        rollouts.push(item);
        continue;
      }
      reasons.add(reason);
      discarded++;
    }

    if (discarded > 0) {
      const why = [...reasons].map((r) => STALE_REASON_TEXT[r]).join("; ");
      console.warn(
        `[oma skill eval] discarded ${discarded} stale rollout ${
          discarded === 1 ? "entry" : "entries"
        } from _rollouts/${entry}: ${why}. Re-run --live --record to refresh.`,
      );
    }
  }
  return rollouts;
}
