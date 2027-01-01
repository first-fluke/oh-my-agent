import {
  existsSync,
  readdirSync,
  readFileSync,
  realpathSync,
  statSync,
} from "node:fs";
import { basename, join, resolve } from "node:path";
import {
  AGENTS_DIR,
  AGENTS_RESULTS_DIR,
  agentsPathFromRoot,
} from "../../constants/paths.js";
import { tryGit } from "../../io/git.js";
import { getCoordinationStoreDirs, getResultsPath } from "../../io/memory.js";
import {
  AGENT_CONFIG_ALIASES,
  normalizeAgentId,
} from "../../platform/agent-config/agent-ids.js";
import { runtimeStateDir } from "../../state/project-runtime.js";
import { resolveProjectRoot } from "../../utils/fs-utils.js";

function receiptFiles(root: string): string[] {
  const dir = runtimeStateDir(root, "agent-runs");
  if (!existsSync(dir)) return [];
  return readdirSync(dir)
    .filter(
      (name) =>
        name.endsWith(".json") &&
        !name.endsWith(".claim.json") &&
        name !== "_sequence.json",
    )
    .map((name) => join(dir, name));
}

export interface VerifySelection {
  sessionId?: string;
  taskId?: string;
  runId?: string;
  artifactRoot?: string;
  /** Role name the run was started with, such as "backend-engineer". */
  agentId?: string;
}

function hasPlan(root: string, sessionId?: string): boolean {
  const resultsDir = agentsPathFromRoot(root, AGENTS_RESULTS_DIR);
  if (sessionId) return existsSync(join(resultsDir, `plan-${sessionId}.json`));
  if (existsSync(join(agentsPathFromRoot(root, AGENTS_DIR), "plan.json")))
    return true;
  return (
    existsSync(resultsDir) &&
    readdirSync(resultsDir).some(
      (name) => name.startsWith("plan-") && name.endsWith(".json"),
    )
  );
}

/** A checkout and its worktrees share one Git directory. */
function sameRepository(left: string, right: string): boolean {
  const [first, second] = [left, right].map((dir) => {
    const gitDir = tryGit(dir, ["rev-parse", "--git-common-dir"]);
    return gitDir ? realpathSync(resolve(dir, gitDir)) : null;
  });
  return !!first && first === second;
}

/**
 * Where the plan and the reports of a run are: the root of the project, also
 * when the workspace is a folder below it. A worktree of its own has no plan,
 * so it is the root of the checkout this command runs in.
 */
export function resolveArtifactRoot(
  workspace: string,
  sessionId?: string,
): string {
  const own = resolveProjectRoot(workspace);
  if (hasPlan(own, sessionId)) return own;
  const here = resolveProjectRoot();
  return here !== own && hasPlan(here, sessionId) && sameRepository(own, here)
    ? here
    : own;
}

/** The protocol's place for reports first, then the ones older runs used. */
function reportDirs(root: string): string[] {
  return [getResultsPath(root), ...getCoordinationStoreDirs(root)];
}

function hasAgentType(
  run: Record<string, unknown>,
  agentType: string,
): run is Record<string, unknown> & { agentId: string } {
  return (
    typeof run.agentId === "string" &&
    normalizeAgentId(run.agentId) === agentType
  );
}

export function resolveVerifySelection(
  workspace: string,
  agentType: string,
  selection: VerifySelection = {},
): VerifySelection {
  for (const [key, value] of Object.entries(selection)) {
    if (
      key !== "artifactRoot" &&
      value !== undefined &&
      !/^[\w-]+$/.test(value)
    )
      throw new Error(`Invalid verification ${key}`);
  }
  if (!selection.runId) return selection;

  for (const root of new Set([
    selection.artifactRoot ??
      resolveArtifactRoot(workspace, selection.sessionId),
    workspace,
    process.cwd(),
  ])) {
    const file = join(
      runtimeStateDir(root, "agent-runs"),
      `${selection.runId}.json`,
    );
    if (!existsSync(file)) continue;
    const run = JSON.parse(readFileSync(file, "utf8")) as Record<
      string,
      unknown
    >;
    if (
      run.runId !== selection.runId ||
      !hasAgentType(run, agentType) ||
      typeof run.workspace !== "string" ||
      resolve(run.workspace) !== resolve(workspace) ||
      typeof run.sessionId !== "string" ||
      !/^[\w-]+$/.test(run.sessionId) ||
      typeof run.taskId !== "string" ||
      !/^[\w-]+$/.test(run.taskId) ||
      (selection.sessionId && run.sessionId !== selection.sessionId) ||
      (selection.taskId && run.taskId !== selection.taskId)
    )
      throw new Error(
        "Agent run does not match the verification identity/workspace",
      );
    return {
      ...selection,
      sessionId: run.sessionId,
      taskId: run.taskId,
      artifactRoot: root,
      agentId: run.agentId,
    };
  }
  if (!selection.sessionId || !selection.taskId)
    throw new Error(
      "Run receipt not found; supply --session-id and --task-id with --run-id",
    );
  return selection;
}

export function findResultFile(
  workspace: string,
  agentType: string,
  selection: VerifySelection = {},
  allowLegacy = false,
): string | null {
  const root =
    selection.artifactRoot ??
    resolveArtifactRoot(workspace, selection.sessionId);
  const expected = new Set<string>();
  if (selection.sessionId && selection.taskId && selection.runId) {
    expected.add(
      `result-${selection.agentId ?? agentType}-${selection.taskId}-${selection.runId}-${selection.sessionId}.md`,
    );
  } else if (selection.sessionId) {
    const attempts = new Map<
      string,
      { startedAt: unknown; report: string }[]
    >();
    for (const file of receiptFiles(root)) {
      const name = basename(file);
      try {
        const run = JSON.parse(readFileSync(file, "utf8"));
        if (
          !hasAgentType(run, agentType) ||
          run.sessionId !== selection.sessionId ||
          typeof run.workspace !== "string" ||
          resolve(run.workspace) !== resolve(workspace) ||
          typeof run.taskId !== "string" ||
          !/^[\w-]+$/.test(run.taskId) ||
          typeof run.runId !== "string" ||
          !/^[\w-]+$/.test(run.runId) ||
          name !== `${run.runId}.json` ||
          (selection.taskId && run.taskId !== selection.taskId)
        )
          continue;
        attempts.set(run.taskId, [
          ...(attempts.get(run.taskId) ?? []),
          {
            startedAt: run.startedAt,
            report: `result-${run.agentId}-${run.taskId}-${run.runId}-${run.sessionId}.md`,
          },
        ]);
      } catch {
        // An unreadable receipt cannot bind a report to this task/session.
      }
    }
    // A task that was run again counts with its newest run; without the start
    // times the caller has to name one.
    for (const runs of attempts.values()) {
      const newest = runs.every((run) => typeof run.startedAt === "string")
        ? [...runs]
            .sort((a, b) =>
              String(a.startedAt).localeCompare(String(b.startedAt)),
            )
            .slice(-1)
        : runs;
      for (const run of newest) expected.add(run.report);
    }
  }
  if (expected.size > 1)
    throw new Error(
      "Multiple runs match; supply --session-id, --task-id and --run-id",
    );
  const matches = new Map<string, string>();
  let unboundReport = false;
  for (const dir of reportDirs(root)) {
    if (!existsSync(dir)) continue;
    for (const name of readdirSync(dir)) {
      let selected = expected.has(name);
      if (
        selection.sessionId &&
        !selection.runId &&
        !selected &&
        name.startsWith(`result-${agentType}-`) &&
        name.endsWith(`-${selection.sessionId}.md`)
      )
        unboundReport = true;
      if (
        allowLegacy &&
        (name === `result-${agentType}.md` ||
          name === `result-${agentType}-${selection.sessionId}.md`)
      )
        selected = true;
      // The first directory wins: later ones only mirror an older layout.
      if (selected && !matches.has(name)) matches.set(name, join(dir, name));
    }
  }
  const unique = [...matches.values()];
  if (unique.length === 0 && unboundReport)
    throw new Error(
      "Result report has no matching run receipt; supply --session-id, --task-id and --run-id",
    );
  if (unique.length > 1)
    throw new Error(
      "Multiple result reports match; supply --session-id, --task-id and --run-id",
    );
  return unique[0] ?? null;
}

/**
 * The newest report a role left: of the named run or task, else of the named
 * session, else any. Unlike findResultFile this does not bind a report to one
 * receipt, so a task that was run again has its latest report count.
 */
export function latestReport(
  workspace: string,
  role: string,
  selection: VerifySelection = {},
): string | null {
  const { sessionId, taskId, runId } = selection;
  const names = [
    role,
    ...Object.keys(AGENT_CONFIG_ALIASES).filter(
      (alias) => normalizeAgentId(alias) === role,
    ),
  ];
  const matches = (file: string) => {
    if (!file.startsWith("result-") || !file.endsWith(".md")) return false;
    const stem = file.slice("result-".length, -".md".length);
    return names.some((name) => {
      if (stem !== name && !stem.startsWith(`${name}-`)) return false;
      if (runId) return stem.includes(`-${runId}-`);
      if (sessionId && !stem.endsWith(`-${sessionId}`)) return false;
      return !taskId || stem.startsWith(`${name}-${taskId}-`);
    });
  };
  const root =
    selection.artifactRoot ?? resolveArtifactRoot(workspace, sessionId);
  const reports = reportDirs(root)
    .filter((dir) => existsSync(dir))
    .flatMap((dir) =>
      readdirSync(dir)
        .filter(matches)
        .map((file) => join(dir, file)),
    )
    .map((path) => ({ path, written: statSync(path).mtimeMs }))
    .sort((a, b) => b.written - a.written);
  return reports[0]?.path ?? null;
}
