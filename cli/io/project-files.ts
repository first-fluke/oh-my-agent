import { execFileSync } from "node:child_process";
import { type Dirent, lstatSync, readdirSync } from "node:fs";
import { join } from "node:path";

/**
 * What Git tracks below `workspace` and what it does not ignore, relative to
 * it. Null without Git, and for a folder that Git ignores as a whole.
 */
function gitFiles(workspace: string): string[] | null {
  const git = (args: string[]) =>
    execFileSync("git", args, {
      cwd: workspace,
      encoding: "utf-8",
      stdio: "pipe",
      maxBuffer: 64 * 1024 * 1024,
    });
  const list = (...args: string[]) =>
    String(git(["ls-files", "-z", ...args]))
      .split("\0")
      .filter(Boolean);
  try {
    const files = [
      ...list("--cached", "--recurse-submodules"),
      ...list("--others", "--exclude-standard"),
    ];
    if (files.length > 0) return files;
  } catch {
    return null;
  }
  try {
    git(["check-ignore", "-q", "."]);
    return null;
  } catch {
    return [];
  }
}

/** Every file below `workspace`, for a folder that Git cannot list. */
function walkedFiles(
  workspace: string,
  skipped: ReadonlySet<string>,
  strict: boolean,
): string[] {
  const files: string[] = [];
  const pending = [""];
  while (pending.length > 0) {
    const directory = pending.pop() as string;
    let entries: Dirent[];
    try {
      entries = readdirSync(join(workspace, directory), {
        withFileTypes: true,
      });
    } catch (error) {
      if (strict) throw error;
      continue;
    }
    for (const entry of entries) {
      const path = directory ? `${directory}/${entry.name}` : entry.name;
      if (entry.isFile()) files.push(path);
      else if (entry.isDirectory() && !skipped.has(entry.name))
        pending.push(path);
    }
  }
  return files;
}

function isRegularFile(path: string): boolean {
  try {
    return lstatSync(path).isFile();
  } catch {
    return false;
  }
}

/**
 * The names below `workspace`, outside the `skipped` folders, as Git lists
 * them: a tracked file that is gone from the disk is still among them.
 * With `strict` a folder that cannot be read is an error, not an empty one.
 */
export function listedFiles(
  workspace: string,
  skipped: ReadonlySet<string>,
  strict = false,
): string[] {
  const listed = gitFiles(workspace);
  if (!listed) return walkedFiles(workspace, skipped, strict);
  return listed.filter(
    (file) =>
      !file
        .split("/")
        .slice(0, -1)
        .some((directory) => skipped.has(directory)),
  );
}

/** The project's own files: {@link listedFiles} that are there to be read. */
export function projectFiles(
  workspace: string,
  skipped: ReadonlySet<string>,
  strict = false,
): string[] {
  return listedFiles(workspace, skipped, strict).filter((file) =>
    isRegularFile(join(workspace, file)),
  );
}
