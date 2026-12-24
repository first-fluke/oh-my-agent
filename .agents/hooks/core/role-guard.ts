// PreToolUse hook — Keep a role within its limits when it writes a file.
//
//  - A role that only reviews or researches changes no file of the project.
//  - No role changes the `.agents/` folder that `oma install` made, because
//    `oma update` replaces its files.
//
// The files that a run writes for itself stay allowed: `.agents/results/`,
// `.agents/state/`, the notes folder of `.agents/mcp.json`, and everything
// outside of the project.
//
// The host has to name the role in the tool event, as Claude Code and Codex do.
// A file that a shell command writes (`sed -i`, `cat > file`) is not seen.
//
// ON by default:
//     # .agents/oma-config.yaml
//     role_guard:
//       enabled: false

import { existsSync, readFileSync, realpathSync } from "node:fs";
import {
  basename,
  dirname,
  isAbsolute,
  join,
  relative,
  resolve,
} from "node:path";
import { toPosixPath } from "./fs-utils.ts";
import type {
  HandlerCtx,
  HandlerResult,
  HookConfig,
  HookInput,
} from "./types.ts";

/** The roles that change nothing, as their definitions say. */
export const REVIEWING_ROLES: ReadonlySet<string> = new Set([
  "qa-reviewer",
  "design-reviewer",
  "judge",
  "research-explorer",
]);

/** A role of oma: its name, or the name with the scope of oma's own plugin. */
const ROLE_RE = /^(?:(?:oma(?:-[a-z]+)?|oh-my-agent):)?([\w-]+)$/;

const EDIT_TOOL_RE = /^(?:Write|Edit|MultiEdit|NotebookEdit)$/;
const PATCH_PATH_RE = /^\*{3} (?:(?:Add|Update|Delete) File|Move to): (.+)$/gm;

function isEnabled(config?: HookConfig): boolean {
  const block = config?.role_guard as { enabled?: unknown } | null | undefined;
  return !/^(?:false|no|off)$/i.test(String(block?.enabled));
}

/** The files a tool call writes, as the call names them. */
function writtenPaths(
  toolName: string,
  toolInput: Record<string, unknown>,
): string[] {
  if (toolName === "apply_patch")
    return [...String(toolInput.command).matchAll(PATCH_PATH_RE)].flatMap(
      ([, path]) => path?.trim() || [],
    );
  if (!EDIT_TOOL_RE.test(toolName)) return [];
  const path = toolInput.file_path ?? toolInput.notebook_path;
  return typeof path === "string" && path !== "" ? [path] : [];
}

/** `path` without links, also when its last parts do not exist yet. */
function withoutLinks(path: string): string {
  try {
    return realpathSync(path);
  } catch {
    const parent = dirname(path);
    return parent === path ? path : join(withoutLinks(parent), basename(path));
  }
}

function readJson(path: string): Record<string, unknown> | null {
  try {
    return JSON.parse(readFileSync(path, "utf-8"));
  } catch {
    return null;
  }
}

/** `file` as a path below `dir`, or null when it is somewhere else. */
function below(dir: string, file: string): string | null {
  const path = toPosixPath(relative(dir, file));
  return path === "" || /^\.\.(?:\/|$)/.test(path) || isAbsolute(path)
    ? null
    : path;
}

/** The folder with the innermost `.agents/` around `file`, and the rest. */
function splitAtAgentsDir(file: string): { root: string; rest: string } | null {
  const path = toPosixPath(file);
  const at = path.lastIndexOf("/.agents/");
  return at === -1
    ? null
    : { root: file.slice(0, at), rest: path.slice(at + "/.agents/".length) };
}

/** True for a file in the notes folder that `.agents/mcp.json` sets. */
function isNote(root: string, file: string): boolean {
  const memory = readJson(join(root, ".agents", "mcp.json"))?.memoryConfig as
    | { basePath?: unknown }
    | undefined;
  return (
    typeof memory?.basePath === "string" &&
    below(withoutLinks(resolve(root, memory.basePath)), file) !== null
  );
}

/**
 * True for an `.agents/` that `oma install` or `oma update` wrote and that
 * defines the role. In a source repository, such as the one of oma, the version
 * file names no install mode, and `.agents/` is there to be edited.
 */
function isInstalledFor(root: string, role: string): boolean {
  const agentsDir = join(root, ".agents");
  return (
    existsSync(join(agentsDir, "agents", `${role}.md`)) &&
    readJson(join(agentsDir, "skills", "_version.json"))?.mode !== undefined
  );
}

/** Why `role` must not write `file`, or null when it may. */
function refusal(role: string, root: string, file: string): string | null {
  const agentsDir = splitAtAgentsDir(file);
  if (agentsDir && /^(?:results|state)\//.test(agentsDir.rest)) return null;

  const inProject = below(root, file);
  if (REVIEWING_ROLES.has(role) && inProject)
    return (
      `\`${role}\` does not change the project (${inProject}). ` +
      "Describe the change in your report, so that the session that started you can have it made."
    );
  if (agentsDir && isInstalledFor(agentsDir.root, role))
    return (
      `a role does not change \`.agents/\` (.agents/${agentsDir.rest}). ` +
      "Say in your report what should change there, so that the session that started you can do it."
    );
  return null;
}

// ── Pure handler (canonical ABI) ─────────────────────────────

/** Blocks an edit that the definition of the calling role forbids. */
export async function run(
  input: HookInput,
  ctx: HandlerCtx,
): Promise<HandlerResult | null> {
  if (input.kind !== "pre_tool" || !input.agentType) return null;
  const role = input.agentType.match(ROLE_RE)?.[1];
  const paths = writtenPaths(input.toolName, input.toolInput);
  if (!role || paths.length === 0 || !isEnabled(ctx.config)) return null;

  const root = withoutLinks(ctx.cwd || input.cwd);
  for (const path of paths) {
    const file = withoutLinks(resolve(input.cwd || ctx.cwd, path));
    const reason = refusal(role, root, file);
    if (reason && !isNote(root, file))
      return { type: "block", reason: `[oma role-guard] Blocked: ${reason}` };
  }
  return null;
}
