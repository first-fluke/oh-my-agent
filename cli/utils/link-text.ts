/**
 * Links that Git wrote as text. Where `core.symlinks` is off, which is usual on
 * Windows, Git puts a small file with the path in place of the link. A host
 * finds nothing behind it. OMA leaves such a file as it is: whatever takes its
 * place would be committed instead of the link.
 */
import { existsSync, lstatSync, readFileSync } from "node:fs";
import { basename, dirname, resolve } from "node:path";
import { tryGit } from "../io/git.js";
import { isFolder } from "./fs-utils.js";

/** The longest path of a system that has links. */
const MAX_BYTES = 4096;

/**
 * Where the link leads if the file at `path` is the text of one: a path in one
 * line without a line break. JSON and TOML have quotes or brackets.
 */
export function linkTextTarget(path: string): string | undefined {
  try {
    const stat = lstatSync(path);
    if (!stat.isFile() || stat.size > MAX_BYTES) return undefined;
    const text = readFileSync(path, "utf-8");
    return /^[^\n\r"[\]{}]+$/.test(text)
      ? resolve(dirname(path), text)
      : undefined;
  } catch {
    return undefined;
  }
}

/**
 * The text of a link that stands where `folder` has to be, or above it. Git is
 * not asked: a file is in that place, so nothing can be made there anyway.
 */
export function linkTextAtFolder(folder: string): string | undefined {
  if (linkTextTarget(folder) !== undefined) return folder;
  const parent = dirname(folder);
  return parent === folder || existsSync(folder)
    ? undefined
    : linkTextAtFolder(parent);
}

/** The modes in Git at or below `names`, by path from `folder` with `/`. */
export function modesInGit(
  folder: string,
  names: readonly string[],
): Map<string, string> {
  const listed =
    names.length > 0
      ? tryGit(folder, [
          "--literal-pathspecs",
          ...["ls-files", "-s", "-z", "--"],
          ...names,
        ])
      : undefined;
  return new Map(
    (listed ?? "")
      .split("\0")
      .filter(Boolean)
      .map((line) => [line.slice(line.indexOf("\t") + 1), line.slice(0, 6)]),
  );
}

/** The mode of a link in Git. */
export const LINK_MODE = "120000";

/** The links in Git at or below `names`, as paths from `folder` with `/`. */
export function linksInGit(
  folder: string,
  names: readonly string[],
): Set<string> {
  return new Set(
    [...modesInGit(folder, names)]
      .filter(([, mode]) => mode === LINK_MODE)
      .map(([path]) => path),
  );
}

/**
 * Whether Git has a link at `path` and wrote its text here. A file that people
 * wrote can hold nothing but a path, too, so Git decides.
 */
export function isLinkText(path: string): boolean {
  const name = basename(path);
  return (
    linkTextTarget(path) !== undefined &&
    linksInGit(dirname(path), [name]).has(name)
  );
}

/** The text of a link that keeps OMA from writing the file `path`, if any. */
export function linkTextInTheWay(path: string): string | undefined {
  return isLinkText(path) ? path : linkTextAtFolder(dirname(path));
}

/** For `cpSync`: copy nothing to where Git wrote a link as text. */
export function leavesLinkText(src: string, dest: string): boolean {
  return isFolder(src) ? !linkTextAtFolder(dest) : !isLinkText(dest);
}

/**
 * `path`, or the file that the link leads to whose text is there. For a
 * document that people link to another one, such as `AGENTS.md` to `CLAUDE.md`.
 */
export function throughLinkText(path: string): string {
  return (isLinkText(path) && linkTextTarget(path)) || path;
}
