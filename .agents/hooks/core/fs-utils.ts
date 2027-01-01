import {
  existsSync,
  lstatSync,
  readFileSync,
  readlinkSync,
  statSync,
} from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve, sep } from "node:path";

/**
 * Normalize a filesystem path to POSIX (forward-slash) form so output
 * shown to the model and string comparisons stay platform-independent
 * on Windows. Mirrors `apps/cli/utils/fs-utils.ts#toPosixPath`.
 */
export function toPosixPath(p: string): string {
  return sep === "/" ? p : p.split(sep).join("/");
}

/**
 * The folder for the notes of a run: `memoryConfig.basePath` of
 * `.agents/mcp.json`, or its default.
 */
export function notesDir(projectDir: string): string {
  let basePath: unknown;
  try {
    const config = readFileSync(
      join(projectDir, ".agents", "mcp.json"),
      "utf-8",
    );
    basePath = JSON.parse(config).memoryConfig?.basePath;
  } catch {
    // no such file, or not JSON
  }
  return resolve(
    projectDir,
    typeof basePath === "string" && basePath
      ? basePath
      : ".agents/state/memories",
  );
}

/** Maximum byte length of a Git link-text file (`linkedPath` skips larger files). */
const MAX_LINK_TEXT_BYTES = 4096;

/**
 * Where a link leads. A checkout of Git without links holds the path in a plain
 * file in place of the link.
 */
export function linkedPath(path: string): string | undefined {
  try {
    const stat = lstatSync(path);
    if (stat.isSymbolicLink()) {
      const target = readlinkSync(path);
      return target ? resolve(dirname(path), target) : undefined;
    }
    if (!stat.isFile() || stat.size > MAX_LINK_TEXT_BYTES) return undefined;
    const target = /^(?:\.\.\/)+[^\n]+$/.exec(readFileSync(path, "utf-8"))?.[0];
    return target && resolve(dirname(path), target);
  } catch {
    return undefined;
  }
}

/** Same underlying file (hardlink). bigint: win32 file IDs exceed 2^53. */
export function isSameFile(a: string, b: string): boolean {
  try {
    const left = statSync(a, { bigint: true });
    const right = statSync(b, { bigint: true });
    return left.dev === right.dev && left.ino === right.ino && left.ino !== 0n;
  } catch {
    return false;
  }
}

/**
 * Whether `file` shows the workflow at the path `workflow`: as a link, also when
 * the workflow is gone, or as a copy where Windows can make no link.
 */
export function showsWorkflow(file: string, workflow: string): boolean {
  if (isSameFile(file, workflow) || linkedPath(file) === workflow) return true;
  const text = (path: string) =>
    readFileSync(path, "utf-8").replaceAll("\r\n", "\n");
  try {
    return text(workflow) === text(file);
  } catch {
    return false;
  }
}

/**
 * Whether `file` is a workflow manifest (`metadata.oma-kind: workflow` in its
 * YAML frontmatter). Zero-dependency so standalone hooks can import it.
 */
export function hasWorkflowKindFrontmatter(file: string): boolean {
  let text: string;
  try {
    const stat = lstatSync(file);
    if (stat.isDirectory()) return false;
    text = readFileSync(file, "utf-8");
  } catch {
    return false;
  }
  const fm = /^---[ \t]*\r?\n([\s\S]*?)\r?\n---[ \t]*(?:\r?\n|$)/.exec(
    text,
  )?.[1];
  if (!fm) return false;
  if (
    /^metadata:\s*\{[^}]*\boma-kind\s*:\s*['"]?workflow['"]?(?:\s*[,}])/m.test(
      fm,
    )
  )
    return true;
  let inMetadata = false;
  for (const line of fm.split(/\r?\n/)) {
    if (/^metadata:[ \t]*(?:#.*)?$/.test(line)) {
      inMetadata = true;
      continue;
    }
    if (!inMetadata) continue;
    if (/^[ \t]*$|^[ \t]*#/.test(line)) continue;
    if (!/^[ \t]+/.test(line)) {
      inMetadata = false;
      continue;
    }
    if (/^[ \t]+oma-kind:[ \t]*['"]?workflow['"]?[ \t]*(?:#.*)?$/.test(line))
      return true;
  }
  return false;
}

/**
 * Whether `<skillsDir>/<name>/SKILL.md` is a link or copy showing a legacy or
 * user-created `.agents/workflows/<name>.md` file.
 */
export function isLegacyWorkflowLinkFolder(
  skillsDir: string,
  name: string,
): boolean {
  const workflow = resolve(skillsDir, "..", "workflows", `${name}.md`);
  return (
    existsSync(workflow) &&
    showsWorkflow(join(skillsDir, name, "SKILL.md"), workflow)
  );
}

/**
 * Whether the folder `name` in a project's `.agents/skills` holds a workflow
 * rather than a skill: either a workflow manifest (`metadata.oma-kind:
 * workflow`) or a link showing `.agents/workflows/<name>.md`. Such a folder is
 * no skill.
 */
export function isWorkflowFolder(skillsDir: string, name: string): boolean {
  return (
    isLegacyWorkflowLinkFolder(skillsDir, name) ||
    hasWorkflowKindFrontmatter(join(skillsDir, name, "SKILL.md"))
  );
}

const MAX_DEPTH = 20;

/**
 * Files under `<dir>/.agents/` that mark an OMA install. A bare `.agents/`
 * holding only runtime output (a stray `state/` or `backup/` tree written from
 * a sub-directory) is not an install and never becomes the project root.
 */
export const OMA_INSTALL_MARKERS = [
  "oma-config.yaml",
  "oma-config.local.yaml",
  join("skills", "_version.json"),
] as const;

export function hasOmaInstall(dir: string): boolean {
  const agentsDir = join(dir, ".agents");
  return OMA_INSTALL_MARKERS.some((marker) =>
    existsSync(join(agentsDir, marker)),
  );
}

function homeDirectory(): string | null {
  try {
    return resolve(homedir());
  } catch {
    return null;
  }
}

/**
 * Resolve the OMA project root. Shared by the hooks (standalone and
 * `oma hook run`) and the CLI so state and config always land in the same
 * place for a given working directory.
 *
 * Walks up from `startDir` and returns the nearest directory whose `.agents/`
 * holds an install marker, without crossing the enclosing git root; otherwise
 * that git root; otherwise `startDir`. A sub-package with its own install
 * (`apps/api/.agents/oma-config.yaml`) is its own root, while a nested
 * directory without one resolves to the repository. Outside a repository the
 * walk stops at the home directory, whose `.agents/` is the global install
 * rather than a project.
 */
export function resolveProjectRoot(startDir: string): string {
  const start = resolve(startDir);
  const home = homeDirectory();
  let dir = start;
  for (let i = 0; i < MAX_DEPTH; i++) {
    const isGitRoot = existsSync(join(dir, ".git"));
    if (dir === home && !isGitRoot) break;
    if (isGitRoot || hasOmaInstall(dir)) return dir;
    const parent = dirname(dir);
    if (parent === dir) break;
    dir = parent;
  }
  return start;
}
