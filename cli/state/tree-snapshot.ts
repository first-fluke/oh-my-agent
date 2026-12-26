/**
 * The working tree as Git sees it. Two snapshots tell which files changed
 * between them. One costs a `git status`, however large the repository is:
 * nobody reads a file that Git calls unchanged.
 */
import { createHash } from "node:crypto";
import {
  existsSync,
  lstatSync,
  readdirSync,
  readFileSync,
  readlinkSync,
  type Stats,
} from "node:fs";
import { join, posix } from "node:path";
import { z } from "zod";
import { runGit } from "../io/git.js";
import { sha256Hex } from "../utils/hash.js";
import { atomicWriteJson } from "./events.js";
import { runtimeStateDir } from "./project-runtime.js";

const TreeSnapshotSchema = z.object({
  /** The tree of the commit that is checked out; null outside Git. */
  tree: z.string().nullable(),
  /**
   * What is not as in `tree`, by its path from the project folder: its mode and
   * blob id, or null for a file that is gone.
   */
  files: z.record(z.string(), z.string().nullable()),
});
export type TreeSnapshot = z.infer<typeof TreeSnapshotSchema>;

/** Size and time have to do for a larger file, and for all files after so many bytes. */
const LARGE_FILE = 10 * 1024 * 1024;
const LARGE_TREE = 100 * 1024 * 1024;
/** A folder with more files that Git does not know, such as node_modules, counts as one. */
const MANY_FILES = 1000;
/** Without Git, nobody looks at more files than these. */
const MOST_FILES = 20_000;

const generated =
  /^(?:\.agents\/(?:state|results)(?:\/|$)|\.serena\/memories(?:\/|$)|\.(?:opencode|kilo)\/agents\/oma-spawn-[^/]+\.md$)/;
/** Run evidence and coordination files, which are never product changes. */
export function isGeneratedEvidencePath(name: string): boolean {
  return generated.test(name.replaceAll("\\", "/"));
}

const byTime = (stat: Stats) => `${stat.size} bytes, ${stat.mtimeMs}`;

/**
 * Without the lock of the index, `git status` cannot get in the way of an agent
 * that commits at the same time, and it changes no file of the repository.
 */
const tryGit = (cwd: string, args: string[], input?: string) =>
  runGit(cwd, ["--no-optional-locks", ...args], input);

function git(cwd: string, args: string[], input?: string): string {
  const { ok, stdout, message } = tryGit(cwd, args, input);
  if (!ok) throw new Error(message || `git ${args[0]} failed`);
  return stdout;
}

/** Git names files from the root of the repository, a plan from the project. */
function fromProject(prefix: string, name: string): string {
  if (!prefix) return name;
  return posix.relative(prefix, name) + (name.endsWith("/") ? "/" : "");
}

/** Throws when nobody can tell what is in the folder. */
export function takeSnapshot(
  project: string,
  mostFiles = MOST_FILES,
): TreeSnapshot {
  const place = tryGit(project, [
    "rev-parse",
    "--show-toplevel",
    "--show-prefix",
  ]);
  if (!place.ok) return folderSnapshot(project, mostFiles);
  const [top = "", prefix = ""] = place.stdout.split("\n");
  return gitSnapshot(top, prefix);
}

interface Change {
  name: string;
  /** The mode in the folder of a file that Git has, or 000000 without one. */
  mode?: string;
  /** Mode and blob id in the commit. */
  committed?: string;
  submodule?: boolean;
}

function changes(top: string): Change[] {
  return (
    git(top, [
      "status",
      "--porcelain=v2",
      "-z",
      "--untracked-files=all",
      "--ignore-submodules=none",
      "--no-renames",
    ])
      .split("\0")
      // "# stash 1" and the like come first when somebody has set status.showStash.
      .filter((line) => line && !line.startsWith("#"))
      .map((line) => {
        const fields = line.split(" ");
        if (fields[0] === "?") return { name: line.slice(2) };
        const merging = fields[0] === "u";
        return {
          name: fields.slice(merging ? 10 : 8).join(" "),
          mode: fields[merging ? 6 : 5],
          committed: merging ? undefined : `${fields[3]} ${fields[6]}`,
          submodule: fields[2]?.startsWith("S"),
        };
      })
  );
}

function gitSnapshot(top: string, prefix: string): TreeSnapshot {
  const head = tryGit(top, ["rev-parse", "--verify", "--quiet", "HEAD^{tree}"]);
  // Before the first commit there is only the empty tree.
  const tree = (
    head.ok ? head.stdout : git(top, ["hash-object", "-t", "tree", "--stdin"])
  ).trim();
  const files = new Map<string, string | null>();
  const committed = new Map<string, string>();
  const regular: (Change & { stat: Stats })[] = [];
  for (const change of changes(top)) {
    const { name } = change;
    // Git names a repository inside this one as a folder.
    if (name.endsWith("/")) continue;
    if (isGeneratedEvidencePath(fromProject(prefix, name))) continue;
    if (change.committed) committed.set(name, change.committed);
    const file = join(top, name);
    const stat =
      change.mode === "000000"
        ? undefined
        : lstatSync(file, { throwIfNoEntry: false });
    if (stat && change.submodule) files.set(name, submoduleState(file));
    else if (stat?.isSymbolicLink())
      files.set(name, `120000 ${linkBlob(tree, file)}`);
    else if (stat?.isFile()) regular.push({ ...change, stat });
    else files.set(name, null);
  }

  const topFolder = ({ name, mode }: Change) =>
    mode ? "" : name.slice(0, name.indexOf("/") + 1);
  const folders = Map.groupBy(regular, topFolder);
  let bytes = 0;
  const hashed: typeof regular = [];
  for (const [folder, group] of folders) {
    if (folder && group.length > MANY_FILES) {
      const list = group.map(({ name, stat }) => `${name}\0${byTime(stat)}\n`);
      files.set(folder, `${group.length} files, ${sha256Hex(list.join(""))}`);
      continue;
    }
    for (const entry of group) {
      const { size } = entry.stat;
      if (size > LARGE_FILE || bytes + size > LARGE_TREE) {
        files.set(entry.name, byTime(entry.stat));
        continue;
      }
      bytes += size;
      hashed.push(entry);
    }
  }
  const blobs = blobIds(
    top,
    hashed.map(({ name }) => name),
  );
  for (const [index, { name, mode, stat }] of hashed.entries()) {
    const executable = process.platform !== "win32" && stat.mode & 0o100;
    files.set(
      name,
      `${mode ?? (executable ? "100755" : "100644")} ${blobs[index]}`,
    );
  }
  return {
    tree,
    files: Object.fromEntries(
      [...files]
        // What is staged in another form can still be as in the commit.
        .filter(([name, state]) => state !== committed.get(name))
        .map(([name, state]) => [fromProject(prefix, name), state] as const)
        .sort(([a], [b]) => (a < b ? -1 : 1)),
    ),
  };
}

/** The blob ids that a commit would give these files. */
function blobIds(top: string, names: string[]): string[] {
  if (names.length === 0) return [];
  if (!names.some((name) => name.includes("\n"))) {
    const { ok, stdout } = tryGit(
      top,
      ["hash-object", "--stdin-paths"],
      `${names.join("\n")}\n`,
    );
    if (ok) return stdout.trim().split("\n");
  }
  // One file that nobody can read, such as an open database, stops Git.
  if (names.length === 1) {
    const stat = lstatSync(join(top, names[0] as string), {
      throwIfNoEntry: false,
    });
    return [stat ? byTime(stat) : "gone"];
  }
  const half = Math.ceil(names.length / 2);
  return [
    ...blobIds(top, names.slice(0, half)),
    ...blobIds(top, names.slice(half)),
  ];
}

function linkBlob(tree: string, file: string): string {
  const target = Buffer.from(readlinkSync(file));
  return createHash(tree.length === 64 ? "sha256" : "sha1")
    .update(`blob ${target.length}\0`)
    .update(target)
    .digest("hex");
}

/** The commit of a submodule, and what in its folder is not as in that. */
function submoduleState(folder: string): string {
  const commit = git(folder, ["rev-parse", "HEAD"]).trim();
  const own = gitSnapshot(folder, "");
  return `160000 ${commit}${Object.keys(own.files).length ? ` ${nameOf(own)}` : ""}`;
}

/** Without Git, the size and the time of each file have to do. */
function folderSnapshot(project: string, mostFiles: number): TreeSnapshot {
  const files: TreeSnapshot["files"] = {};
  let count = 0;
  const walk = (folder: string) => {
    for (const entry of readdirSync(join(project, folder), {
      withFileTypes: true,
    }).sort((a, b) => (a.name < b.name ? -1 : 1))) {
      if ([".git", "node_modules"].includes(entry.name)) continue;
      const name = `${folder}${entry.name}`;
      if (isGeneratedEvidencePath(name)) continue;
      if (entry.isDirectory()) {
        walk(`${name}/`);
        continue;
      }
      if (++count > mostFiles)
        throw new Error(`More than ${mostFiles} files without Git`);
      files[name] = byTime(lstatSync(join(project, name)));
    }
  };
  walk("");
  return { tree: null, files };
}

/** Those of the files that Git has, or all of them when nobody can tell. */
export function trackedFiles(project: string, files: string[]): string[] {
  if (files.length === 0) return files;
  const { ok, stdout } = tryGit(project, ["ls-files", "-z", "--", ":/"]);
  const tracked = new Set(stdout.split("\0"));
  return ok ? files.filter((file) => tracked.has(file)) : files;
}

/**
 * The files that differ between two snapshots of a project, or null when nobody
 * can tell, for example because Git no longer has the older commit.
 */
export function changedFiles(
  project: string,
  from: TreeSnapshot,
  to: TreeSnapshot,
): string[] | null {
  // What differs between the two commits, with its state in both of them.
  const commits = new Map<string, [string | null, string | null]>();
  if (from.tree !== to.tree) {
    if (!from.tree || !to.tree) return null;
    const place = tryGit(project, ["rev-parse", "--show-prefix"]);
    const diff = tryGit(project, [
      "diff-tree",
      "-r",
      "-z",
      "--raw",
      "--no-renames",
      from.tree,
      to.tree,
    ]);
    if (!place.ok || !diff.ok) return null;
    const fields = diff.stdout.split("\0");
    for (let index = 0; index + 1 < fields.length; index += 2) {
      const [modeA, modeB, blobA, blobB] = (fields[index] as string)
        .slice(1)
        .split(" ");
      const name = fromProject(
        place.stdout.trim(),
        fields[index + 1] as string,
      );
      commits.set(name, [
        modeA === "000000" ? null : `${modeA} ${blobA}`,
        modeB === "000000" ? null : `${modeB} ${blobB}`,
      ]);
    }
  }
  const names = new Set([
    ...Object.keys(from.files),
    ...Object.keys(to.files),
    ...commits.keys(),
  ]);
  return [...names]
    .filter((name) => {
      // Without an entry anywhere, a file is the same as in both commits.
      const [before, after] = commits.get(name) ?? [];
      const old = name in from.files ? from.files[name] : before;
      const now = name in to.files ? to.files[name] : after;
      return old !== now && !isGeneratedEvidencePath(name);
    })
    .sort();
}

const nameOf = (snapshot: TreeSnapshot) => sha256Hex(JSON.stringify(snapshot));

/** The folder of the snapshots, beside the records of the runs. */
export const SNAPSHOTS = "snapshots";

const snapshotPath = (project: string, name: string) =>
  join(runtimeStateDir(project, "agent-runs"), SNAPSHOTS, `${name}.json`);

/** Keep a snapshot beside the receipts, equal ones once. Returns its name. */
export function saveSnapshot(project: string, snapshot: TreeSnapshot): string {
  const name = nameOf(snapshot);
  const file = snapshotPath(project, name);
  if (!existsSync(file)) {
    try {
      atomicWriteJson(file, snapshot);
    } catch (error) {
      // Somebody else has just written the same one.
      if (!existsSync(file)) throw error;
    }
  }
  return name;
}

export function loadSnapshot(
  project: string,
  name: string | undefined,
): TreeSnapshot | null {
  if (!name || !/^[a-f0-9]{64}$/.test(name)) return null;
  try {
    return TreeSnapshotSchema.parse(
      JSON.parse(readFileSync(snapshotPath(project, name), "utf8")),
    );
  } catch {
    return null;
  }
}
