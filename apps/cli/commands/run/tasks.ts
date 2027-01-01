/**
 * Where the tasks of a plan stand: which folder has the work of a task, and
 * whether that work is in the branch of the project.
 *
 * The run of a task tells where it worked, not the name of a folder. So it does
 * not matter who made the folder: `oma run worktrees`, `oma agent spawn`, the
 * agents of the host, or Orca.
 */
import {
  existsSync,
  mkdirSync,
  readFileSync,
  realpathSync,
  statSync,
} from "node:fs";
import path from "node:path";
import { git, runGit, tryGit } from "../../io/git.js";
import {
  listWorktrees,
  sanitize,
  type Worktree,
  worktreeStatus,
} from "../../io/worktree.js";
import { type AgentRun, listAgentRuns } from "../../state/agent-results.js";
import { atomicWriteJson } from "../../state/events.js";
import { runtimeStateDir } from "../../state/project-runtime.js";
import {
  loadSessionPlanSnapshot,
  sessionPlanPath,
  type TaskContract,
} from "../../state/task-contract.js";
import { isGeneratedEvidencePath } from "../../state/tree-snapshot.js";
import { resolveProjectRoot } from "../../utils/fs-utils.js";

export interface Project {
  sessionId: string;
  /** The folder with `.agents/`. */
  root: string;
  /** The root of its worktree, and the way from there to `root`. */
  top: string;
  inner: string;
  /** The branch that the work of the tasks goes into. */
  branch: string;
}

export interface TaskFolder extends Worktree {
  /** The project inside this worktree. */
  root: string;
  /** Files of the task that no commit has, and those not staged either. */
  uncommitted: string[];
  unstaged: string[];
  /** `oma run worktrees` made it, so oma may also remove it. */
  own: boolean;
}

export interface RunTask {
  id: string;
  role: string;
  title: string;
  scope: string[];
  dependencies: string[];
  checks: TaskContract["required_checks"];
  /**
   * open: it never ran, or its last run is not completed.
   * finished: completed, and its work is not in the branch yet.
   * joined: its work is in the branch.
   */
  state: "open" | "finished" | "joined";
  /** How its last run ended, or `running`. */
  lastRun?: AgentRun["status"];
  /** Where it worked, unless that was the project folder. */
  folder?: TaskFolder;
  /** Other folders with finished work of this task that is not joined. */
  rivals: string[];
}

export function openProject(sessionId: string): Project {
  const root = realpathSync.native(resolveProjectRoot());
  const show = tryGit(root, ["rev-parse", "--show-toplevel"]);
  if (!show) throw new Error(`${root} is not in a Git repository`);
  if (!tryGit(root, ["rev-parse", "--verify", "HEAD"]))
    throw new Error(`The repository of ${root} has no commit yet`);
  const branch = tryGit(root, ["symbolic-ref", "--short", "HEAD"]);
  if (!branch)
    throw new Error(
      `No branch is checked out in ${root}. Switch to the branch that the work belongs to`,
    );
  if (branch.startsWith(taskBranch(sessionId, "")))
    throw new Error(
      `${root} is the folder of one task. Run this in the project folder`,
    );
  const top = realpathSync.native(show);
  return { sessionId, root, top, inner: path.relative(top, root), branch };
}

/** Names for a message that stays readable when there are many. */
export function listed(names: string[]): string {
  const more = names.length > 10 ? ` and ${names.length - 10} more` : "";
  return names.slice(0, 10).join(", ") + more;
}

/** Ids such as task-1 come back in every plan, so the session is in the name. */
export function taskBranch(sessionId: string, taskId: string): string {
  return `oma/${sessionId}/${sanitize(taskId)}`;
}

export function taskFolderPath(
  project: Project,
  taskId: string,
  sessionId = project.sessionId,
): string {
  return `${project.top}-${sessionId}-${sanitize(taskId)}`;
}

/** Where `oma agent begin` looks for the plan when it runs in `worktree`. */
export function projectIn(project: Project, worktree: string): string {
  return resolveProjectRoot(path.join(worktree, project.inner));
}

/** Reports and notes of the run, which are never part of the work. */
export function isRunFile(project: Project, file: string): boolean {
  const inner = project.inner && `${project.inner.replaceAll("\\", "/")}/`;
  return isGeneratedEvidencePath(
    file.startsWith(inner) ? file.slice(inner.length) : file,
  );
}

/** Without the files of the run, and without nested repositories. */
export function workFiles(project: Project, files: string[]): string[] {
  return files.filter(
    (file) => !file.endsWith("/") && !isRunFile(project, file),
  );
}

/** Files below `folders` that no commit brings, as paths from `root`. */
export function localFiles(root: string, folders: string[]): string[] {
  const untracked = (...options: string[]) =>
    git(root, ["ls-files", "-z", "--others", ...options, "--", ...folders])
      .split("\0")
      .filter(Boolean);
  const notIgnored = new Set(untracked("--exclude-standard"));
  return untracked().filter(
    (file) => isGeneratedEvidencePath(file) || !notIgnored.has(file),
  );
}

/** Older files in a worktree are copies, and newer ones are from an agent. */
export const madeAt = (worktree: string) =>
  statSync(path.join(worktree, ".git")).mtimeMs;

/** True when the branch of the project has `commit`. */
function hasCommit(project: Project, commit: string): boolean {
  return runGit(project.top, ["merge-base", "--is-ancestor", commit, "HEAD"])
    .ok;
}

interface Joined {
  commit: string;
  at: string;
}

function joinedPath(project: Project, lineageId: string): string {
  return path.join(
    runtimeStateDir(project.root, "joined-tasks"),
    `${lineageId}.json`,
  );
}

function readJoined(file: string): Record<string, Joined> {
  return existsSync(file) ? JSON.parse(readFileSync(file, "utf8")) : {};
}

export interface Tasks {
  /** A task comes after those that it depends on. */
  list: RunTask[];
  /** Keep in mind that the work of `ids` is in the branch, up to `commit`. */
  markJoined(ids: string[], commit: string): void;
}

export function loadTasks(project: Project): Tasks {
  const { root, sessionId } = project;
  const snapshot = loadSessionPlanSnapshot(root, sessionId);
  if (!snapshot)
    throw new Error(`There is no ${sessionPlanPath(root, sessionId)}`);
  const { plan } = snapshot;
  const lineageId = plan.lineage_id ?? sessionId;
  const joinedFile = joinedPath(project, lineageId);
  const joined = readJoined(joinedFile);

  const worktrees = listWorktrees(project.top).filter(
    (worktree) => worktree.path !== project.top,
  );
  const places = [undefined, ...worktrees].map((worktree) => ({
    worktree,
    runs: listAgentRuns(
      worktree ? projectIn(project, worktree.path) : root,
    ).filter((run) => (run.lineageId ?? run.sessionId) === lineageId),
  }));

  const folders = new Map<string, TaskFolder>();
  const folderOf = (worktree: Worktree, sid = sessionId) => {
    const known = folders.get(worktree.path);
    if (known) return known;
    const { uncommitted, unstaged } = worktreeStatus(worktree.path);
    const folder: TaskFolder = {
      ...worktree,
      root: projectIn(project, worktree.path),
      uncommitted: workFiles(project, uncommitted),
      unstaged: workFiles(project, unstaged),
      own: plan.tasks.some(
        ({ id }) =>
          worktree.path === taskFolderPath(project, id, sid) &&
          worktree.branch === taskBranch(sid, id),
      ),
    };
    folders.set(worktree.path, folder);
    return folder;
  };
  const hasNewWork = (folder: TaskFolder | undefined) =>
    folder !== undefined &&
    (folder.uncommitted.length > 0 || !hasCommit(project, folder.head));

  const byId = new Map(
    plan.tasks.map((task) => {
      const record = joined[task.id];
      // A rewritten branch, or another one, may not have the commit.
      const joinedAt = record && hasCommit(project, record.commit) && record.at;
      const attempts = places
        .flatMap(({ worktree, runs }) => {
          const last = runs.filter((run) => run.taskId === task.id).at(-1);
          if (!last) return [];
          return [
            { last, folder: worktree && folderOf(worktree, last.sessionId) },
          ];
        })
        .sort((a, b) => a.last.startedAt.localeCompare(b.last.startedAt));
      const newest = attempts.at(-1);
      const isNew = (run: AgentRun) => !joinedAt || run.startedAt > joinedAt;

      let state: RunTask["state"] = "open";
      if (joinedAt && !(newest && isNew(newest.last))) state = "joined";
      else if (newest?.last.status === "completed")
        state = hasNewWork(newest.folder) ? "finished" : "joined";

      const prepared = worktrees.find(
        ({ path }) => path === taskFolderPath(project, task.id),
      );
      const value: RunTask = {
        id: task.id,
        role: task.agent ?? "",
        title:
          String(task.title ?? "")
            .replace(/\s+/g, " ")
            .trim() || task.id,
        scope: Array.isArray(task.scope) ? task.scope.map(String) : [],
        dependencies: task.dependencies,
        checks: snapshot.taskContract(task.id)?.required_checks ?? [],
        state,
        lastRun: newest?.last.status,
        folder: newest ? newest.folder : prepared && folderOf(prepared),
        rivals: attempts
          .slice(0, -1)
          .filter(
            ({ last, folder }) =>
              last.status === "completed" && isNew(last) && hasNewWork(folder),
          )
          .flatMap(({ folder }) => folder?.path ?? []),
      };
      return [task.id, value] as const;
    }),
  );

  const list: RunTask[] = [];
  const visit = (task: RunTask | undefined) => {
    if (!task || list.includes(task)) return;
    for (const id of task.dependencies) visit(byId.get(id));
    list.push(task);
  };
  for (const task of byId.values()) visit(task);

  return {
    list,
    markJoined(ids, commit) {
      const at = new Date().toISOString();
      for (const id of ids) joined[id] = { commit, at };
      mkdirSync(path.dirname(joinedFile), { recursive: true, mode: 0o700 });
      atomicWriteJson(joinedFile, joined);
    },
  };
}
