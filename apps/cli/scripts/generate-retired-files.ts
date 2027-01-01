#!/usr/bin/env bun
/**
 * Writes the list that migration 043 uses to remove files of older releases:
 * every path under `.agents/` that this branch once had and the tree has no
 * more, with the hash of every content it ever had there.
 *
 *   bun apps/cli/scripts/generate-retired-files.ts          write the list
 *   bun apps/cli/scripts/generate-retired-files.ts --check  fail when it is stale
 *
 * The check costs time only when the push deletes or renames something under
 * `.agents/`. In a shallow clone it says that it cannot check.
 */
import { spawnSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
// The rows, not the migration: the migration imports the list this script
// writes, and a merge conflict in that list must not stop the script.
import { RETIRED_FILES } from "../commands/migrations/retired-files-rows.js";
import { normalizeLineEndings, sha256Hex } from "../utils/hash.js";

/** The list, relative to the repository root. */
export const LIST = "apps/cli/commands/migrations/043-retired-files.json";

/** 16 characters of a hash are enough to tell two contents apart. */
const HASH_LENGTH = 16;

const FILE_MODES = new Set(["100644", "100755"]);

/** What an update never copies into a project (see `shouldCopyProjectAsset`). */
const NEVER_COPIED = [
  ".agents/eval",
  ".agents/evolution",
  ".agents/results",
  ".agents/state",
];

/** Files an update leaves out of the copy, one by one. */
const NOT_COPIED = [
  ".agents/skills/_version.json",
  ".agents/skills/oma-video/config/video-config.yaml",
  ".agents/skills/oma-image/config/image-config.yaml",
];

/**
 * Git exports repository-local variables in hooks, and a hook would then read
 * another repository. The folder the script stands in is the one to read.
 */
function gitEnv(): NodeJS.ProcessEnv {
  const env: NodeJS.ProcessEnv = { GIT_OPTIONAL_LOCKS: "0" };
  for (const [name, value] of Object.entries(process.env))
    if (!name.startsWith("GIT_")) env[name] = value;
  return env;
}

function git(root: string, args: string[], input?: string): Buffer {
  const result = spawnSync("git", args, {
    cwd: root,
    input,
    maxBuffer: 2 ** 30,
    // Reading history must not refresh the index of the repository.
    env: gitEnv(),
  });
  if (result.status !== 0)
    throw new Error(
      `git ${args.join(" ")} failed: ${result.stderr?.toString("utf8").trim()}`,
    );
  return result.stdout;
}

/** Paths under `.agents/` in the tree of HEAD. */
function treePaths(root: string): Set<string> {
  const out = git(root, [
    "ls-tree",
    "-r",
    "--name-only",
    "-z",
    "HEAD",
    "--",
    ".agents",
  ]);
  return new Set(out.toString("utf8").split("\0").filter(Boolean));
}

/** Every blob each path under `.agents/` ever had on this branch. */
function readHistory(root: string): Map<string, Set<string>> {
  // One process for the whole history: a process per file takes minutes on
  // Windows. `-z` keeps the paths unquoted.
  const out = git(root, [
    "log",
    "--raw",
    "--no-renames",
    "--no-abbrev",
    "--full-history",
    "--format=%H",
    "-z",
    "--",
    ".agents",
  ]);
  const history = new Map<string, Set<string>>();
  const add = (path: string, mode?: string, sha?: string) => {
    if (!mode || !sha || !FILE_MODES.has(mode) || /^0+$/.test(sha)) return;
    const shas = history.get(path) ?? new Set<string>();
    shas.add(sha);
    history.set(path, shas);
  };
  const tokens = out.toString("utf8").split("\0");
  for (let at = 0; at < tokens.length; at++) {
    const header =
      /:(\d{6}) (\d{6}) ([0-9a-f]{40}) ([0-9a-f]{40}) [A-Z]\d*\s*$/.exec(
        tokens[at] ?? "",
      );
    const path = tokens[at + 1];
    if (!header || path === undefined) continue;
    add(path, header[1], header[3]);
    add(path, header[2], header[4]);
  }
  return history;
}

/** The hash of every blob, with one `git cat-file --batch`. */
function hashBlobs(root: string, shas: Set<string>): Map<string, string> {
  const out = git(
    root,
    ["cat-file", "--batch"],
    `${[...shas].sort().join("\n")}\n`,
  );
  const hashes = new Map<string, string>();
  let offset = 0;
  while (offset < out.length) {
    const end = out.indexOf(0x0a, offset);
    if (end < 0) break;
    const header = out.subarray(offset, end).toString("utf8");
    const [sha, type, size] = header.split(" ");
    const length = Number(size);
    if (!sha || type !== "blob" || !Number.isInteger(length))
      throw new Error(`git cat-file answered: ${header}`);
    const content = out.subarray(end + 1, end + 1 + length);
    offset = end + 1 + length + 1;
    hashes.set(
      sha,
      sha256Hex(normalizeLineEndings(content.toString("utf8"))).slice(
        0,
        HASH_LENGTH,
      ),
    );
  }
  return hashes;
}

/** The settings of the user under `.agents/config`, in every form. */
const USER_SETTINGS = [
  ".agents/config/models.yaml",
  ".agents/config/user-preferences.yaml",
];

/** Settings of the user, in every form they once had. */
function isUserSetting(path: string): boolean {
  return (
    /^\.agents\/oma-config\.[^/]+$/.test(path) ||
    path === ".agents/mcp.json" ||
    USER_SETTINGS.includes(path) ||
    // A stack belongs to the project, not to the release.
    /^\.agents\/skills\/[^/]+\/stack\//.test(path)
  );
}

/**
 * A skill whose whole folder is gone stays with the user: `oma doctor` names
 * it and leaves the removal to them.
 */
function isGoneSkill(path: string, skills: Set<string>): boolean {
  const name = /^\.agents\/skills\/([^/]+)\//.exec(path)?.[1];
  return name !== undefined && !skills.has(name);
}

export function collectRetiredFiles(root: string): Record<string, string[]> {
  const tree = treePaths(root);
  const skills = new Set(
    [...tree]
      .map((path) => /^\.agents\/skills\/([^/]+)\//.exec(path)?.[1])
      .filter((name): name is string => name !== undefined),
  );
  const rows = new Set(RETIRED_FILES.map((file) => file.path));
  const wanted = new Map<string, Set<string>>();
  for (const [path, shas] of readHistory(root)) {
    if (tree.has(path)) continue;
    if (NEVER_COPIED.some((folder) => path.includes(folder))) continue;
    if (NOT_COPIED.includes(path) || isUserSetting(path)) continue;
    if (rows.has(path) || isGoneSkill(path, skills)) continue;
    wanted.set(path, shas);
  }
  const hashes = hashBlobs(
    root,
    new Set([...wanted.values()].flatMap((shas) => [...shas])),
  );
  const list: Record<string, string[]> = {};
  for (const path of [...wanted.keys()].sort()) {
    const shas = wanted.get(path) ?? new Set<string>();
    const found = [...shas].map((sha) => hashes.get(sha));
    list[path] = [
      ...new Set(found.filter((hash): hash is string => hash !== undefined)),
    ].sort();
  }
  return list;
}

/** One path per line, so that a change reads well. */
export function renderList(list: Record<string, string[]>): string {
  const lines = Object.entries(list).map(
    ([path, hashes]) =>
      `  ${JSON.stringify(path)}: [${hashes.map((hash) => JSON.stringify(hash)).join(", ")}]`,
  );
  return `{\n${lines.join(",\n")}\n}\n`;
}

/** The list as it is committed, or nothing when it is not there. */
function readList(root: string): string | undefined {
  try {
    return readFileSync(join(root, LIST), "utf8");
  } catch {
    return undefined;
  }
}

function isShallow(root: string): boolean {
  const out = git(root, ["rev-parse", "--is-shallow-repository"]);
  return out.toString("utf8").trim() === "true";
}

function resolves(root: string, ref: string): string | undefined {
  const result = spawnSync("git", ["rev-parse", "--verify", "--quiet", ref], {
    cwd: root,
    env: gitEnv(),
  });
  return result.status === 0
    ? result.stdout.toString("utf8").trim()
    : undefined;
}

/** Whether the push deletes or renames something under `.agents/`. */
function somethingLeftTheTree(root: string): boolean {
  const base = ["@{upstream}", "origin/main"]
    .map((ref) => resolves(root, ref))
    .find((ref) => ref !== undefined);
  if (!base) return true;
  const out = git(root, [
    "diff",
    "--name-status",
    "--diff-filter=DR",
    base,
    "HEAD",
    "--",
    ".agents",
  ]);
  return out.toString("utf8").trim().length > 0;
}

function main(argv: string[]): number {
  const root = join(import.meta.dirname, "..", "..", "..");
  const check = argv.includes("--check");
  if (isShallow(root)) {
    if (!check) {
      console.error(
        "[generate-retired-files] this clone is shallow, so the history is not whole. Run `git fetch --unshallow` first.",
      );
      return 1;
    }
    console.log(
      "[generate-retired-files] this clone is shallow, so the list cannot be checked here",
    );
    return 0;
  }
  if (check && !somethingLeftTheTree(root)) {
    console.log(
      "[generate-retired-files] nothing under .agents was deleted or renamed, so the list is current",
    );
    return 0;
  }
  const next = renderList(collectRetiredFiles(root));
  if (check) {
    if (readList(root) === next) {
      console.log("[generate-retired-files] the list is current");
      return 0;
    }
    console.error(
      `[generate-retired-files] ${LIST} does not fit the tree. Run \`bun apps/cli/scripts/generate-retired-files.ts\` and commit the result.`,
    );
    return 1;
  }
  writeFileSync(join(root, LIST), next);
  const written = JSON.parse(next) as Record<string, string[]>;
  const paths = Object.keys(written).length;
  const hashes = Object.values(written).flat().length;
  console.log(
    `[generate-retired-files] wrote ${paths} paths and ${hashes} hashes (${Buffer.byteLength(next)} bytes) to ${LIST}`,
  );
  return 0;
}

if (resolve(process.argv[1] ?? "") === fileURLToPath(import.meta.url)) {
  process.exitCode = main(process.argv.slice(2));
}
