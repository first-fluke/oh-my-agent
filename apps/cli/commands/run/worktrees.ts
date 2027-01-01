/** `oma run worktrees`: a folder and a branch for each task that can start. */
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  statSync,
  utimesSync,
} from "node:fs";
import path from "node:path";
import { REVIEWING_ROLES } from "../../../../.agents/hooks/core/role-guard.ts";
import { withStateIndexLock } from "../../../../.agents/hooks/core/state-index-lock.ts";
import { git, runGit, tryGit } from "../../io/git.js";
import { listWorktrees, worktreeStatus } from "../../io/worktree.js";
import { normalizeAgentId } from "../../platform/agent-config/agent-ids.js";
import { pinSessionPlan, sessionPlanPath } from "../../state/task-contract.js";
import {
  localFiles,
  madeAt,
  type Project,
  projectIn,
  type RunTask,
  taskBranch,
  taskFolderPath,
  workFiles,
} from "./tasks.js";

/** Plans and contracts that a task may be told to read. Git ignores them. */
const LOCAL_FOLDERS = [".agents/results/api-contracts", "docs/plans"];

/** Roles that change no file, so they need no folder of their own. */
const READING_ROLES = new Set([...REVIEWING_ROLES].map(normalizeAgentId));

export interface FolderRow {
  taskId: string;
  role: string;
  /** Where the agent of the task works; missing when it has to wait. */
  folder?: string;
  /** Null when no branch is checked out there. */
  branch?: string | null;
  state: "created" | "exists" | "none";
  /** Why there is no folder. */
  reason?: string;
}

export interface FolderReport {
  sessionId: string;
  /** What the new folders start from. */
  branch: string;
  tasks: FolderRow[];
  /** Files that the new folders do not have, because no commit has them. */
  notCommitted: string[];
}

function reasonToWait(task: RunTask, tasks: RunTask[]): string | undefined {
  if (READING_ROLES.has(normalizeAgentId(task.role)))
    return "changes no file and works in the project folder";
  const open = task.dependencies.filter(
    (id) => tasks.find((other) => other.id === id)?.state !== "joined",
  );
  return open.length > 0 ? `waits for ${open.join(", ")}` : undefined;
}

/** Give the folder what an agent needs and a commit does not have. */
function copyLocalFiles(project: Project, folder: string): void {
  const { root, inner, sessionId } = project;
  const copies = [
    [
      sessionPlanPath(root, sessionId),
      sessionPlanPath(projectIn(project, folder), sessionId),
    ],
    ...localFiles(root, LOCAL_FOLDERS).map((file) => [
      path.join(root, file),
      path.join(folder, inner, file),
    ]),
  ];
  for (const [from, to] of copies as [string, string][]) {
    // An agent changed it there. The next attempt goes on with that.
    if (existsSync(to) && statSync(to).mtimeMs > madeAt(folder)) continue;
    mkdirSync(path.dirname(to), { recursive: true });
    copyFileSync(from, to);
    const time = madeAt(folder) / 1000 - 1;
    utimesSync(to, time, time);
  }
}

function prepareFolder(project: Project, task: RunTask): FolderRow {
  // The next attempt goes on where the last one worked. A repair of a joined
  // task starts from the joined state, in a folder of its own.
  const inUse =
    task.state !== "joined" && task.lastRun ? task.folder : undefined;
  const folder = inUse?.path ?? taskFolderPath(project, task.id);
  const branch = inUse ? inUse.branch : taskBranch(project.sessionId, task.id);
  const exists = listWorktrees(project.top).some(({ path }) => path === folder);
  if (!exists && branch) {
    if (existsSync(folder))
      throw new Error(`${folder} is not a worktree of this repository`);
    const ref = `refs/heads/${branch}`;
    const known = tryGit(project.top, ["rev-parse", "--verify", ref]);
    git(project.top, [
      "worktree",
      "add",
      ...(known ? [folder, branch] : ["-b", branch, folder]),
    ]);
  }
  // Git moves an older branch only when that loses nothing.
  if (!inUse)
    runGit(folder, ["merge", "--ff-only", `refs/heads/${project.branch}`]);
  copyLocalFiles(project, folder);
  return {
    taskId: task.id,
    role: task.role,
    folder: path.join(folder, project.inner),
    branch,
    state: exists ? "exists" : "created",
  };
}

/** `wanted` names tasks that get a folder again, such as one to be repaired. */
export function makeFolders(
  project: Project,
  tasks: RunTask[],
  wanted: string[] = [],
): FolderReport {
  const unknown = wanted.filter((id) => !tasks.some((task) => task.id === id));
  if (unknown.length > 0)
    throw new Error(
      `The plan of ${project.sessionId} has no task ${unknown.join(", ")}`,
    );
  const names = tasks.map(({ id }) =>
    taskBranch(project.sessionId, id).toLowerCase(),
  );
  const twice = names.findIndex((name, index) => names.indexOf(name) < index);
  if (twice >= 0)
    throw new Error(
      `Two tasks of the plan would share the folder of ${tasks[twice]?.id}. Give them ids that differ in letters or digits`,
    );

  // From here on, the folders have copies of the plan.
  withStateIndexLock(project.root, () =>
    pinSessionPlan(project.root, project.sessionId),
  );
  const rows = tasks
    .filter(({ id, state }) =>
      wanted.length > 0 ? wanted.includes(id) : state !== "joined",
    )
    .map((task): FolderRow => {
      const reason =
        wanted.length === 0 && task.state === "finished"
          ? "finished; `oma run merge` joins its work"
          : reasonToWait(task, tasks);
      return reason
        ? { taskId: task.id, role: task.role, state: "none", reason }
        : prepareFolder(project, task);
    });
  const { uncommitted } = worktreeStatus(project.top);
  return {
    sessionId: project.sessionId,
    branch: project.branch,
    tasks: rows,
    notCommitted: workFiles(project, uncommitted),
  };
}
