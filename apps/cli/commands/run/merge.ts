/**
 * `oma run merge`: commit what the finished tasks left, merge them into the
 * branch of the project one after the other, and run the checks of the plan on
 * the result. It never pushes, never skips a hook of the project and never
 * resolves a conflict.
 */
import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  lstatSync,
  mkdirSync,
  readFileSync,
  statSync,
} from "node:fs";
import path from "node:path";
import { blockMergeInvariant } from "../../../../.agents/hooks/core/merge-invariants.ts";
import {
  loadGuardConfig,
  matchesForbidden,
} from "../../../../.agents/hooks/core/scm-guard.ts";
import { git, runGit, tryGit } from "../../io/git.js";
import { IGNORED_DIRS } from "../../io/project-languages.js";
import { sanitize, worktreeStatus } from "../../io/worktree.js";
import { loadOmaConfig } from "../../utils/config.js";
import { isRecord } from "../../utils/type-guards.js";
import { prepareCommand } from "../../utils/windows-cmd.js";
import {
  isRunFile,
  listed,
  localFiles,
  madeAt,
  type Project,
  type RunTask,
  type TaskFolder,
  type Tasks,
  workFiles,
} from "./tasks.js";

export interface MergeStep {
  folder: TaskFolder;
  /** The tasks that worked in the folder, usually one. */
  tasks: RunTask[];
  /** Everything that the merge brings, committed or not. */
  files: string[];
}

export interface TaskRow {
  taskId: string;
  role: string;
  state: "merged" | "joined" | "left";
  /** What the user has to know: why it is left, or what remains. */
  notes: string[];
}

export interface CheckRow {
  id: string;
  taskIds: string[];
  command: string[];
  cwd: string;
  /** Null when the program could not start. */
  exitCode: number | null;
}

export interface MergeReport {
  sessionId: string;
  branch: string;
  tasks: TaskRow[];
  checks: CheckRow[];
  /** Why it did not go on, and how to. */
  stopped?: string;
  ok: boolean;
}

export interface MergePlan {
  steps: MergeStep[];
  /** Tasks with a run or a folder that cannot be joined now. */
  left: TaskRow[];
}

const paths = (cwd: string, args: string[]) =>
  git(cwd, args).split("\0").filter(Boolean);

/** After a conflict or a refused merge, which stays open for the user. */
const WAYS_ON =
  "Resolve the files there, commit, and run `oma run merge` again: it goes on with the tasks that are left. Or take the merge back with `git merge --abort`.";

/** A merge that waits for its commit, or files with an open conflict. */
const hasOpenMerge = (cwd: string) =>
  tryGit(cwd, ["rev-parse", "--verify", "MERGE_HEAD"]) !== null ||
  git(cwd, ["ls-files", "--unmerged"]) !== "";

const idsOf = (tasks: RunTask[]) => tasks.map(({ id }) => id).join(", ");

/** What can be joined now, in the order of the dependencies, and what not. */
export function planMerge(project: Project, tasks: RunTask[]): MergePlan {
  const steps: MergeStep[] = [];
  const left: TaskRow[] = [];
  const joined = new Set(
    tasks.filter(({ state }) => state === "joined").map(({ id }) => id),
  );
  for (const task of tasks) {
    const { id, role, folder, lastRun, state } = task;
    if (state === "joined") continue;
    const leave = (note: string) =>
      left.push({ taskId: id, role, state: "left", notes: [note] });
    if (state === "open" || !folder) {
      const place = folder ? ` in ${folder.path}` : "";
      if (lastRun) leave(`its last run${place} is ${lastRun}`);
      else if (folder) leave(`no run of it is known${place}`);
      continue;
    }
    const missing = task.dependencies.filter((other) => !joined.has(other));
    const busy = tasks.find(
      (other) => other.state === "open" && other.folder?.path === folder.path,
    );
    if (missing.length > 0) leave(`waits for ${missing.join(", ")}`);
    else if (busy) leave(`${busy.id} is not finished in the same folder`);
    else {
      joined.add(id);
      const same = steps.find((step) => step.folder.path === folder.path);
      if (same) same.tasks.push(task);
      else {
        const range = `HEAD...${folder.head}`;
        const committed = paths(project.top, [
          "diff",
          "--name-only",
          "--no-renames",
          "-z",
          range,
        ]);
        steps.push({
          folder,
          tasks: [task],
          files: [...new Set([...committed, ...folder.uncommitted])],
        });
      }
    }
  }
  return { steps, left };
}

/** The rules of the project, as its hooks read them. */
const configOf = (project: Project) =>
  (loadOmaConfig(project.root) ?? {}) as Record<string, unknown>;

/** The line that the project wants below its commits, when it wants one. */
function coAuthorOf(project: Project): string | undefined {
  const { scm } = configOf(project);
  const author = isRecord(scm) ? scm.co_author : undefined;
  if (!isRecord(author) || author.enabled !== true) return undefined;
  const { name, email } = author;
  return name && email ? `Co-authored-by: ${name} <${email}>` : undefined;
}

/**
 * Everything that has to be settled before the first commit, as one message.
 * The changes of the user stay as they are, so the user is the one to move them.
 */
export function assertClear(project: Project, { steps }: MergePlan): void {
  const { top, inner } = project;
  const problems: string[] = [];
  for (const place of [top, ...steps.map(({ folder }) => folder.path)])
    if (hasOpenMerge(place))
      throw new Error(`A merge is open in ${place}. ${WAYS_ON}`);

  const status = worktreeStatus(top);
  const untracked = new Set(status.untracked);
  const changed = workFiles(
    project,
    status.uncommitted.filter((file) => !untracked.has(file)),
  );
  if (changed.length > 0)
    problems.push(
      `${top} has changes that are not committed: ${listed(changed)}. The checks would run on a mixture of them and the tasks. They are the user's to commit or to put aside`,
    );

  // On a Mac and on Windows, two spellings of a name are one file.
  const tracked = new Set(
    paths(top, ["ls-files", "-z"]).map((file) => file.toLowerCase()),
  );
  const guard = loadGuardConfig(configOf(project));
  for (const { folder, tasks, files } of steps) {
    const ids = idsOf(tasks);
    for (const task of tasks)
      if (task.rivals.length > 0)
        problems.push(
          `${task.id} has finished work in more than one folder: ${[folder.path, ...task.rivals].join(", ")}. Remove the worktree that is not wanted`,
        );
    const inTheWay = files.filter((file) => {
      const here = path.join(top, file);
      return (
        !tracked.has(file.toLowerCase()) &&
        existsSync(here) &&
        !statSync(here).isDirectory()
      );
    });
    if (inTheWay.length > 0)
      problems.push(
        `${ids} brings files that are in ${top} already, unknown to Git: ${listed(inTheWay)}. The user decides whether they go here or in ${folder.path}`,
      );
    const secrets = folder.uncommitted.filter(
      (file) =>
        matchesForbidden(file, guard) &&
        existsSync(path.join(folder.path, file)),
    );
    if (secrets.length > 0)
      problems.push(
        `${ids} would commit what looks like a secret: ${listed(secrets)}. Remove it, or commit it yourself in ${folder.path} when the user wants that`,
      );
    const scope = tasks.flatMap((task) => task.scope);
    const outside = folder.uncommitted.filter((file) => {
      const names = [
        file,
        path.posix.relative(inner.replaceAll("\\", "/"), file),
      ];
      return !scope.some((rawPrefix) => {
        const prefix = rawPrefix.replaceAll("\\", "/").replace(/^\.\//, "");
        if (!prefix) return false;
        return names.some((name) =>
          prefix.endsWith("/")
            ? name.startsWith(prefix)
            : name === prefix || name.startsWith(`${prefix}/`),
        );
      });
    });
    if (tasks.every((task) => task.scope.length > 0) && outside.length > 0)
      problems.push(
        `${ids} changed files outside its scope: ${listed(outside)}. Undo them, or commit them yourself in ${folder.path} when they belong to the task`,
      );
  }
  if (problems.length > 0) throw new Error(`${problems.join(".\n")}.`);
}

/** The subject of the commit with what a folder has left. */
export const subjectOf = ({ tasks }: MergeStep) =>
  tasks.map(({ title }) => title).join("; ");

/** Commit what the task left, as the user and through the project's hooks. */
function commitWork(project: Project, step: MergeStep): string | undefined {
  const { path: cwd, uncommitted, unstaged } = step.folder;
  if (uncommitted.length === 0) return undefined;
  const staging =
    "--literal-pathspecs add -A --pathspec-from-file=- --pathspec-file-nul";
  const staged =
    unstaged.length > 0
      ? runGit(cwd, staging.split(" "), unstaged.join("\0"))
      : { ok: true, message: "" };
  // Only the line ends or the time of the files may have differed.
  if (staged.ok && runGit(cwd, ["diff", "--cached", "--quiet"]).ok)
    return undefined;
  const coAuthor = coAuthorOf(project);
  const text = coAuthor ? [subjectOf(step), coAuthor] : [subjectOf(step)];
  const commit = staged.ok
    ? runGit(cwd, ["commit", ...text.flatMap((part) => ["-m", part])])
    : staged;
  return commit.ok
    ? undefined
    : `The work of ${idsOf(step.tasks)} was not committed in ${cwd}:\n${commit.message}\nIt is still there. Settle that, commit it there yourself, and run \`oma run merge\` again.`;
}

async function mergeWork(
  project: Project,
  { folder, tasks }: MergeStep,
): Promise<string | undefined> {
  const { top, branch } = project;
  const ref = folder.branch ?? git(folder.path, ["rev-parse", "HEAD"]);
  // The hook with this check sees only a merge that is typed into a shell.
  const check = await blockMergeInvariant(
    `git merge ${ref}`,
    project.root,
    configOf(project),
  );
  if (check?.type === "block")
    return `${idsOf(tasks)} was not merged. ${check.reason}`;
  const merge = runGit(top, ["merge", "--no-edit", ref]);
  if (merge.ok) return undefined;
  if (!hasOpenMerge(top))
    return `Git did not merge ${idsOf(tasks)}, and ${top} is as before:\n${merge.message}`;
  const files = paths(top, ["diff", "--name-only", "--diff-filter=U", "-z"]);
  const reason =
    files.length > 0
      ? `${idsOf(tasks)} conflicts with ${branch} in ${listed(files)}.`
      : `The merge of ${idsOf(tasks)} was refused:\n${merge.message}`;
  return `${reason}\nThe merge is open in ${top}. ${WAYS_ON}`;
}

function sameContent(a: string, b: string): boolean {
  try {
    return readFileSync(a).equals(readFileSync(b));
  } catch {
    return false; // A folder, or a link that leads nowhere.
  }
}

/** Reports, contracts and plans that Git ignores would go with the folder. */
function bringLocalFiles(
  project: Project,
  folder: TaskFolder,
  taskId: string,
): string[] {
  const kept: string[] = [];
  // Without a committed `.agents/`, the reports are at the root of the worktree.
  const roots = new Set([folder.root, path.join(folder.path, project.inner)]);
  for (const root of [...roots].filter((dir) => existsSync(dir)))
    for (const file of localFiles(root, [".agents/results", "docs/plans"])) {
      const from = path.join(root, file);
      const stat = lstatSync(from);
      if (!stat.isFile() || stat.mtimeMs <= madeAt(folder.path)) continue;
      const wanted = path.join(project.root, file);
      const { dir, name, ext } = path.parse(wanted);
      let target = wanted;
      for (let n = 1; existsSync(target) && !sameContent(from, target); n++)
        target = path.join(
          dir,
          `${name}-${sanitize(taskId)}${n > 1 ? `-${n}` : ""}${ext}`,
        );
      if (existsSync(target)) continue;
      mkdirSync(dir, { recursive: true });
      copyFileSync(from, target);
      if (target !== wanted)
        kept.push(
          `${file} differs here, so its version is ${path.basename(target)} beside it`,
        );
    }
  return kept;
}

/** Ignored files that would be lost with the folder. Git does not ask. */
function onlyThere(project: Project, folder: TaskFolder): string[] {
  return worktreeStatus(folder.path).ignored.filter((entry) => {
    if (isRunFile(project, entry)) return false;
    const here = path.join(project.top, entry);
    const name = path.basename(entry);
    if (entry.endsWith("/"))
      return !IGNORED_DIRS.has(name) && !existsSync(here);
    if (!existsSync(here)) return true;
    return (
      name.startsWith(".env") &&
      !sameContent(path.join(folder.path, entry), here)
    );
  });
}

/** Remove a folder from `oma run worktrees`, unless something is only there. */
function removeFolder(project: Project, folder: TaskFolder): string[] {
  if (!folder.own)
    return [
      `${folder.path} stays, because \`oma run worktrees\` did not make it`,
    ];
  const held = onlyThere(project, folder);
  if (held.length > 0)
    return [`${folder.path} stays, only there is ${listed(held)}`];
  const removed = runGit(project.top, ["worktree", "remove", folder.path]);
  if (!removed.ok) return [`${folder.path} stays: ${removed.message}`];
  const branch = runGit(project.top, ["branch", "-d", folder.branch ?? ""]);
  return branch.ok ? [] : [`${folder.branch} stays: ${branch.message}`];
}

/** The checks of these tasks, each command once, also when one of them fails. */
function runChecks(project: Project, tasks: RunTask[]): CheckRow[] {
  const rows = new Map<string, CheckRow>();
  for (const task of tasks)
    for (const { id, command, cwd } of task.checks) {
      const key = JSON.stringify([command, path.normalize(cwd)]);
      const known = rows.get(key);
      if (known) {
        known.taskIds.push(task.id);
        continue;
      }
      const checkCwd = path.resolve(project.root, cwd);
      let status: number | null;
      try {
        const prepared = prepareCommand(
          command[0] as string,
          command.slice(1),
          { cwd: checkCwd },
        );
        // What a check prints goes to stderr, so that --json stays readable.
        ({ status } = spawnSync(prepared.command, prepared.args, {
          cwd: checkCwd,
          stdio: ["ignore", 2, 2],
          shell: false,
          windowsHide: true,
          ...(prepared.windowsVerbatimArguments
            ? { windowsVerbatimArguments: true }
            : {}),
        }));
      } catch {
        status = null;
      }
      rows.set(key, { id, taskIds: [task.id], command, cwd, exitCode: status });
    }
  return [...rows.values()];
}

export async function runMerge(
  project: Project,
  { list, markJoined }: Tasks,
  { steps, left }: MergePlan,
): Promise<MergeReport> {
  const rows: TaskRow[] = [];
  /** The work is in the branch: keep that in mind, then clear the folder. */
  const finish = (
    { folder, tasks }: Pick<MergeStep, "folder" | "tasks">,
    state: "merged" | "joined",
  ) => {
    markJoined(
      tasks.map(({ id }) => id),
      git(folder.path, ["rev-parse", "HEAD"]),
    );
    const notes = [
      ...bringLocalFiles(project, folder, tasks[0]?.id ?? ""),
      ...removeFolder(project, folder),
    ];
    for (const [index, { id, role }] of tasks.entries())
      rows.push({ taskId: id, role, state, notes: index === 0 ? notes : [] });
  };
  const report = (checks: CheckRow[], stopped?: string): MergeReport => ({
    sessionId: project.sessionId,
    branch: project.branch,
    tasks: [...rows, ...left],
    checks,
    stopped,
    ok:
      stopped === undefined &&
      rows.length > 0 &&
      left.length === 0 &&
      checks.every(({ exitCode }) => exitCode === 0),
  });

  // Tasks that were joined before may still have a folder: after a conflict that
  // the user resolved, or because something was only there.
  const inUse = new Set(
    [...steps, ...list.filter(({ state }) => state === "open")].map(
      ({ folder }) => folder?.path,
    ),
  );
  const before = list.filter(({ state }) => state === "joined");
  for (const task of before) {
    const { id, role, folder } = task;
    if (folder && !inUse.has(folder.path) && existsSync(folder.path))
      finish({ folder, tasks: [task] }, "joined");
    else rows.push({ taskId: id, role, state: "joined", notes: [] });
  }

  for (const [index, step] of steps.entries()) {
    const stopped =
      commitWork(project, step) ?? (await mergeWork(project, step));
    if (!stopped) {
      finish(step, "merged");
      continue;
    }
    const rest = steps.slice(index).flatMap(({ tasks }) => tasks);
    for (const { id, role } of rest)
      rows.push({ taskId: id, role, state: "left", notes: [] });
    return report([], stopped);
  }
  return report(
    runChecks(project, [...before, ...steps.flatMap(({ tasks }) => tasks)]),
  );
}
