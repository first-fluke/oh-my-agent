import { execFileSync } from "node:child_process";
import {
  existsSync,
  lstatSync,
  readdirSync,
  readFileSync,
  statSync,
} from "node:fs";
import { basename, join } from "node:path";
import {
  AGENTS_DIR,
  AGENTS_RESULTS_DIR,
  agentsPathFromRoot,
} from "../../constants/paths.js";
import { tryGit } from "../../io/git.js";
import { TaskContractSchema } from "../../state/task-contract.js";
import type { VerifyCheck } from "../../types/index.js";
import { checkClosure } from "../../utils/skill-outputs.js";
import { type AgentType, parseAgent } from "./agent-types.js";
import { createCheck } from "./check-utils.js";
import {
  findResultFile,
  resolveArtifactRoot,
  resolveVerifySelection,
  type VerifySelection,
} from "./run-selection.js";

export const TEST_APPROACHES = ["tdd", "test_after", "not_applicable"] as const;
export type TestApproach = (typeof TEST_APPROACHES)[number];

/** A plan may name a role either way: "db" or "db-engineer". */
function isTaskOf(task: { agent?: string }, agentType: string): boolean {
  return parseAgent(task.agent ?? "") === agentType;
}

export interface PlanTask {
  required_checks?: unknown;
  id?: string;
  agent?: string;
  scope?: string[];
  test_approach?: string;
  test_scope?: string[];
  tdd_evidence_required?: boolean;
  test_approach_rationale?: string;
  alternative_verification?: string;
}

export function findLatestPlan(
  workspace: string,
  selection: VerifySelection = {},
): string | null {
  workspace =
    selection.artifactRoot ??
    resolveArtifactRoot(workspace, selection.sessionId);
  const resultsDir = agentsPathFromRoot(workspace, AGENTS_RESULTS_DIR);
  if (selection.sessionId) {
    const file = join(resultsDir, `plan-${selection.sessionId}.json`);
    return existsSync(file) ? file : null;
  }
  if (existsSync(resultsDir)) {
    const planFiles = readdirSync(resultsDir).filter(
      (f) => f.startsWith("plan-") && f.endsWith(".json"),
    );
    if (planFiles.length > 1)
      throw new Error("Multiple plans found; supply --session-id or --run-id");
    if (planFiles[0]) return join(resultsDir, planFiles[0]);
  }
  const legacyPath = join(
    agentsPathFromRoot(workspace, AGENTS_DIR),
    "plan.json",
  );
  return existsSync(legacyPath) ? legacyPath : null;
}

/** The tasks of this role in the selected plan; none without a readable one. */
export function agentTasks(
  workspace: string,
  agentType: AgentType,
  selection: VerifySelection = {},
): PlanTask[] {
  try {
    const path = findLatestPlan(workspace, selection);
    const tasks: PlanTask[] = path
      ? (JSON.parse(readFileSync(path, "utf-8")).tasks ?? [])
      : [];
    return tasks.filter(
      (task) =>
        isTaskOf(task, agentType) &&
        (!selection.taskId || task.id === selection.taskId),
    );
  } catch {
    // Several plans or a broken one: the scope check reports that.
    return [];
  }
}

/** NUL-separated paths from a Git command, or null when it fails. */
function gitPaths(cwd: string, args: string[]): string[] | null {
  try {
    const output = execFileSync("git", args, {
      cwd,
      encoding: "utf-8",
      stdio: "pipe",
      maxBuffer: 64 * 1024 * 1024,
    });
    return String(output).split("\0").filter(Boolean);
  } catch {
    return null;
  }
}

/** What every agent is told to write, whatever its scope is. */
const RUN_OUTPUT =
  /(?:^|\/)(?:\.agents\/(?:results|state)|\.serena\/memories)\//;
/** OMA's own folders. New files there come from installing or running it. */
const OMA_FOLDER = /(?:^|\/)\.(?:agents|serena)\//;

/** When the plan was written, or 0 without one: then every untracked file is new. */
function plannedAt(planPath: string | null): number {
  if (!planPath) return 0;
  const plan = statSync(planPath);
  return Math.min(plan.birthtimeMs || plan.mtimeMs, plan.mtimeMs);
}

/**
 * Files Git does not track yet; `git diff` leaves them out until `git add`.
 * A file last written before the plan was there before this run, so it is
 * nobody's work. Paths are relative to the repository root, like the diff.
 */
function newFiles(workspace: string, planPath: string | null): string[] {
  const root = tryGit(workspace, ["rev-parse", "--show-toplevel"]);
  if (!root) return [];
  const untracked =
    gitPaths(root, ["ls-files", "-z", "--others", "--exclude-standard"]) ?? [];
  const planned = plannedAt(planPath);
  return untracked.filter((file) => {
    // Git names a nested repository or worktree as a folder, not as files.
    if (file.endsWith("/") || OMA_FOLDER.test(file)) return false;
    try {
      return lstatSync(join(root, file)).mtimeMs >= planned;
    } catch {
      return false;
    }
  });
}

/**
 * Tells whether a file is in the scope of one of these tasks. Git names files
 * from the root of the repository, a plan from the project, which can be below.
 */
function scopeMatcher(
  workspace: string,
  selection: VerifySelection,
): (tasks: PlanTask[], file: string) => boolean {
  const project =
    selection.artifactRoot ??
    resolveArtifactRoot(workspace, selection.sessionId);
  const prefix = tryGit(project, ["rev-parse", "--show-prefix"]) ?? "";
  return (tasks, file) =>
    tasks.some((task) =>
      task.scope?.some((scope) => file.startsWith(prefix + scope)),
    );
}

/** Changed and new files of the work tree, without the run's own reports. */
function changedFiles(workspace: string, planPath: string): string[] {
  const tracked =
    gitPaths(workspace, ["diff", "--name-only", "-z", "HEAD"]) ??
    gitPaths(workspace, ["diff", "--name-only", "-z", "--cached"]) ??
    [];
  return [...new Set([...tracked, ...newFiles(workspace, planPath)])].filter(
    (file) => !RUN_OUTPUT.test(file),
  );
}

export interface FileChange {
  /** From the repository root, "/"-separated. */
  path: string;
  status: "added" | "modified" | "deleted" | "renamed";
}

export interface TaskChanges {
  root: string;
  files: FileChange[];
}

/** `--name-status -z` output: a status, then one path, or two for a rename. */
function parseNameStatus(fields: string[]): FileChange[] {
  const files: FileChange[] = [];
  for (let index = 0; index < fields.length; index += 2) {
    const status = fields[index] as string;
    if (status.startsWith("R") || status.startsWith("C")) index++;
    const path = fields[index + 1] as string;
    // A file that only moved reads as before, so nobody changed it.
    if (status === "R100") continue;
    files.push({
      path,
      status: status.startsWith("A")
        ? "added"
        : status.startsWith("D")
          ? "deleted"
          : status.startsWith("R")
            ? "renamed"
            : "modified",
    });
  }
  return files;
}

/**
 * What this role changed since the plan was written, commits included; without
 * a plan, what is not committed. A file in another task's scope is that task's.
 * Null outside Git.
 */
export function taskChanges(
  workspace: string,
  agentType: AgentType,
  selection: VerifySelection = {},
): TaskChanges | null {
  const root = tryGit(workspace, ["rev-parse", "--show-toplevel"]);
  if (!root) return null;

  let planPath: string | null = null;
  let tasks: PlanTask[] = [];
  try {
    planPath = findLatestPlan(workspace, selection);
    if (planPath)
      tasks = JSON.parse(readFileSync(planPath, "utf-8")).tasks ?? [];
  } catch {
    // Several plans or a broken one: the scope check reports that.
  }

  const planned = plannedAt(planPath);
  const base =
    (planned &&
      tryGit(root, [
        "rev-list",
        "-1",
        `--before=@${Math.floor(planned / 1000)}`,
        "HEAD",
      ])) ||
    "HEAD";
  const diff = ["diff", "--name-status", "-z", "-M"];
  const tracked = parseNameStatus(
    gitPaths(root, [...diff, base]) ??
      gitPaths(root, [...diff, "--cached"]) ??
      [],
  );
  const untracked: FileChange[] = newFiles(workspace, planPath).map((path) => ({
    path,
    status: "added",
  }));

  const own = tasks.filter(
    (task) =>
      isTaskOf(task, agentType) &&
      (!selection.taskId || task.id === selection.taskId),
  );
  const inScope = scopeMatcher(workspace, selection);
  const others = tasks.filter((task) => !own.includes(task));
  return {
    root,
    files: [...tracked, ...untracked].filter(
      ({ path }) =>
        !RUN_OUTPUT.test(path) &&
        (inScope(own, path) || !inScope(others, path)),
    ),
  };
}

export function checkScopeViolation(
  workspace: string,
  agentType: AgentType,
  selection: VerifySelection = {},
): VerifyCheck {
  let planPath: string | null;
  try {
    planPath = findLatestPlan(workspace, selection);
  } catch (error) {
    return createCheck("Scope Check", "fail", (error as Error).message);
  }
  if (!planPath)
    return createCheck("Scope Check", "skip", "No plan file found");

  let plan: { tasks?: PlanTask[] };
  try {
    plan = JSON.parse(readFileSync(planPath, "utf-8"));
  } catch {
    return createCheck("Scope Check", "skip", "Invalid plan file");
  }

  const tasks = plan.tasks?.filter(
    (t) =>
      isTaskOf(t, agentType) &&
      (!selection.taskId || t.id === selection.taskId),
  );
  if (!tasks || tasks.length === 0) {
    return createCheck("Scope Check", "skip", "No tasks for this agent");
  }

  if (!tasks.some((t) => t.scope?.length)) {
    return createCheck("Scope Check", "skip", "No scope defined in plan");
  }

  const changed = changedFiles(workspace, planPath);
  if (changed.length === 0)
    return createCheck("Scope Check", "pass", "No files changed");

  // Agents share the work tree: a file in another task's scope is that task's.
  const inScope = scopeMatcher(workspace, selection);
  const violations = changed.filter((file) => !inScope(plan.tasks ?? [], file));

  if (violations.length > 0) {
    return createCheck(
      "Scope Check",
      "fail",
      `${violations.length} out-of-scope: ${violations[0]}${violations.length > 1 ? ` +${violations.length - 1}` : ""}`,
    );
  }
  return createCheck(
    "Scope Check",
    "pass",
    `All ${changed.length} files in scope`,
  );
}

/**
 * Contract validation for the opt-in per-task test strategy (issue #671).
 * `test_approach` is optional; when present it must be a known value,
 * `not_applicable` must carry a rationale plus an alternative verification
 * method, and refactor tasks keep their characterization-test model instead
 * of TDD. Approach selection never waives project-defined coverage requirements.
 */
export function validateTestApproach(tasks: PlanTask[]): string[] {
  const errors: string[] = [];
  tasks.forEach((task, index) => {
    const id = task.id || `tasks[${index}]`;
    const approach = task.test_approach;
    if (approach === undefined || approach === "") return;
    if (!(TEST_APPROACHES as readonly string[]).includes(approach)) {
      errors.push(
        `${id}: invalid test_approach "${approach}" (expected ${TEST_APPROACHES.join("|")})`,
      );
      return;
    }
    if (approach === "tdd" && isTaskOf(task, "refactor")) {
      errors.push(
        `${id}: refactor tasks keep characterization tests; test_approach must not be "tdd"`,
      );
    }
    if (approach === "not_applicable") {
      if (!task.test_approach_rationale?.trim()) {
        errors.push(`${id}: not_applicable requires test_approach_rationale`);
      }
      if (!task.alternative_verification?.trim()) {
        errors.push(`${id}: not_applicable requires alternative_verification`);
      }
    }
  });
  return errors;
}

export function checkPmPlan(
  workspace: string,
  selection: VerifySelection = {},
): VerifyCheck {
  let planPath: string | null;
  try {
    planPath = findLatestPlan(workspace, selection);
  } catch (error) {
    return createCheck("PM Plan", "fail", (error as Error).message);
  }
  if (!planPath) return createCheck("PM Plan", "warn", "No plan file found");
  let plan: { tasks?: PlanTask[] };
  try {
    plan = JSON.parse(readFileSync(planPath, "utf-8"));
  } catch {
    return createCheck("PM Plan", "fail", "Invalid JSON");
  }
  const errors = validateTestApproach(plan.tasks ?? []);
  for (const task of plan.tasks ?? []) {
    if (task.required_checks === undefined) continue;
    const contract = TaskContractSchema.safeParse(task);
    if (!contract.success)
      errors.push(
        `acceptance contract for ${task.id ?? "unknown task"}: ${contract.error.issues[0]?.message}`,
      );
  }
  if (errors.length > 0) {
    return createCheck(
      "PM Plan",
      "fail",
      `test_approach contract: ${errors[0]}${errors.length > 1 ? ` (+${errors.length - 1} more)` : ""}`,
    );
  }
  return createCheck("PM Plan", "pass", "Valid JSON");
}

/**
 * For tasks marked `test_approach: "tdd"` (unless the task opts out via
 * `tdd_evidence_required: false`), the agent's result file must contain a
 * `TDD_EVIDENCE:` block naming each task id with RED and GREEN entries.
 * Tasks with `test_after` / `not_applicable` are intentionally not checked.
 */
export function checkTddEvidence(
  workspace: string,
  agentType: string,
  identity: VerifySelection = {},
): VerifyCheck {
  let selection: VerifySelection;
  let planPath: string | null;
  try {
    selection = resolveVerifySelection(workspace, agentType, identity);
    if (selection.taskId && !selection.sessionId)
      throw new Error("--task-id requires --session-id or --run-id");
    planPath = findLatestPlan(workspace, selection);
  } catch (error) {
    return createCheck("TDD Evidence", "fail", (error as Error).message);
  }
  if (!planPath)
    return createCheck(
      "TDD Evidence",
      selection.sessionId ? "fail" : "skip",
      "No plan file found",
    );

  let plan: { tasks?: PlanTask[] };
  try {
    plan = JSON.parse(readFileSync(planPath, "utf-8"));
  } catch {
    return createCheck("TDD Evidence", "fail", "Invalid plan file");
  }

  if (
    selection.taskId &&
    !(plan.tasks ?? []).some(
      (task) => task.id === selection.taskId && isTaskOf(task, agentType),
    )
  )
    return createCheck(
      "TDD Evidence",
      "fail",
      `No ${agentType} task ${selection.taskId} in the selected plan`,
    );
  const tddTasks = (plan.tasks ?? []).filter(
    (t) =>
      isTaskOf(t, agentType) &&
      (!selection.taskId || t.id === selection.taskId) &&
      t.test_approach === "tdd" &&
      t.tdd_evidence_required !== false,
  );
  if (tddTasks.length === 0) {
    return createCheck("TDD Evidence", "skip", "No tdd tasks for this agent");
  }

  const sessionId =
    selection.sessionId ??
    (basename(planPath).startsWith("plan-")
      ? basename(planPath, ".json").slice(5)
      : undefined);
  for (const task of tddTasks) {
    let resultFile: string | null;
    try {
      resultFile = findResultFile(
        workspace,
        agentType,
        { ...selection, sessionId, taskId: task.id },
        basename(planPath) === "plan.json" &&
          !identity.sessionId &&
          !identity.runId,
      );
    } catch (error) {
      return createCheck("TDD Evidence", "fail", (error as Error).message);
    }
    if (!resultFile)
      return createCheck(
        "TDD Evidence",
        "fail",
        `No result file for ${task.id ?? "tdd task"}`,
      );
    const content = readFileSync(resultFile, "utf-8");
    const markerIndex = content.indexOf("TDD_EVIDENCE:");
    if (markerIndex === -1)
      return createCheck(
        "TDD Evidence",
        "fail",
        `TDD_EVIDENCE block missing for ${task.id}`,
      );
    const entries = content
      .slice(markerIndex)
      .split(/(?=^[ \t]*-[ \t]*task[ \t]*[:=])/m);
    const evidence = entries.find((entry) => {
      const id = entry.match(
        /^[ \t]*-[ \t]*task[ \t]*[:=][ \t]*["']?([^\s"']+)["']?[ \t]*\r?$/m,
      )?.[1];
      return id === task.id;
    });
    if (!evidence)
      return createCheck("TDD Evidence", "fail", `No evidence for: ${task.id}`);
    const entryLines = evidence.trimStart().split(/\r?\n/).slice(1);
    const boundary = entryLines.findIndex(
      (line) => line.trim() && !/^[ \t]+/.test(line),
    );
    const fields = (
      boundary === -1 ? entryLines : entryLines.slice(0, boundary)
    ).join("\n");
    const hasRed = /^[ \t]+red[ \t]*[:=][ \t]*\S/im.test(fields);
    const hasGreen = /^[ \t]+green[ \t]*[:=][ \t]*\S/im.test(fields);
    if (!hasRed || !hasGreen)
      return createCheck(
        "TDD Evidence",
        "fail",
        `Evidence incomplete for ${task.id}: missing ${[!hasRed && "RED", !hasGreen && "GREEN"].filter(Boolean).join(" and ")} entry`,
      );
  }

  return createCheck(
    "TDD Evidence",
    "pass",
    `RED/GREEN evidence present for ${tddTasks.length} tdd task(s)`,
  );
}

export function checkDeclaredOutputs(
  workspace: string,
  agentType: string,
): VerifyCheck {
  const result = checkClosure(resolveArtifactRoot(workspace), agentType);
  if (!result.hasStructuredOutputs) {
    return createCheck(
      "Declared outputs",
      "skip",
      "No structured outputs block",
    );
  }
  if (result.missingRequired.length === 0) {
    return createCheck(
      "Declared outputs",
      "pass",
      `${result.declared.length} declared, all required artifacts present`,
    );
  }
  const missing = result.missingRequired
    .map((d) => `${d.name} (${d.artifact})`)
    .join(", ");
  return createCheck(
    "Declared outputs",
    "fail",
    `Missing required: ${missing}`,
  );
}
