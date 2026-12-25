import { createHash } from "node:crypto";
import {
  existsSync,
  readFileSync,
  realpathSync,
  statSync,
  unlinkSync,
} from "node:fs";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { isRefactorableFile } from "../../../.agents/hooks/core/refactor-guard.js";
import { askOmaCode, COMPILED_FILE } from "../../io/oma-code.js";
import { toPosixPath } from "../../utils/fs-utils.js";
import { acquireOwnedDirectoryLock } from "../../utils/owned-directory-lock.js";
import { resolveProviders } from "../../utils/providers.js";
import { atomicWriteFileSync } from "../../utils/safe-write.js";
import type { HandlerCtx, HandlerResult, HookInput } from "./types.js";

/**
 * Resolve edited file paths from the tool input across vendor dialects.
 * Most tools carry a single path field; codex's `apply_patch` embeds paths
 * in the patch body (`*** Add File:` / `*** Update File:` markers).
 */
function resolveEditedPaths(
  toolName: string,
  toolInput: Record<string, unknown>,
): string[] {
  if (toolName.toLowerCase() === "apply_patch") {
    for (const value of Object.values(toolInput)) {
      if (typeof value !== "string" || !value.includes("*** ")) continue;
      const paths = extractPatchPaths(value);
      if (paths.length > 0) return paths;
    }
    return [];
  }
  const cand =
    toolInput.file_path ??
    toolInput.filePath ??
    toolInput.notebook_path ??
    toolInput.path ??
    // antigravity tool args use PascalCase (`write_file` / `edit_file` carry
    // `Path`; Cortex `write_to_file` / `replace_file_content` carry `TargetFile`).
    toolInput.Path ??
    toolInput.TargetFile;
  return typeof cand === "string" && cand.length > 0 ? [cand] : [];
}

/** Extract Add/Update file paths from an apply_patch body (deletes ignored). */
function extractPatchPaths(patch: string): string[] {
  const paths: string[] = [];
  for (const line of patch.split(/\r?\n/)) {
    const m = line.match(/^\*{3} (?:Add|Update) File: (.+)$/);
    if (m?.[1]) paths.push(m[1].trim());
  }
  return paths;
}

const EDIT_TOOLS = new Set([
  "edit",
  "write",
  "apply_patch",
  "write_file",
  "edit_file",
  "replace",
  "fs_write",
  "fs_append",
  "str_replace_editor",
  "str_replace",
  "multiedit",
  "writefile",
  "strreplacefile",
  "create_file",
  "hashline_edit",
  "search_replace",
]);
const TERMINAL_HOSTS = new Set([
  "claude",
  "codex",
  "qwen",
  "commandcode",
  "kimi",
  "grok",
  "kiro",
]);
const MAX_FILES = 3;
const MAX_MESSAGES = 8;
const MAX_FILE_BYTES = 1024 * 1024;
/** Each question starts a compiler. One about Flutter takes up to 2.3 s on Windows. */
const DEFAULT_TIMEOUT_MS = 3_000;
const COOLDOWN_MS = 60_000;
const BASELINE_TTL_MS = 120_000;

function hash(value: string): string {
  return createHash("sha256").update(value).digest("hex");
}

function record(value: unknown): value is Record<string, unknown> {
  return !!value && typeof value === "object" && !Array.isArray(value);
}

function bool(value: unknown): boolean | undefined {
  if (value === true || value === "1" || value === "true") return true;
  if (value === false || value === "0" || value === "false") return false;
  return undefined;
}

/** An invalid explicit selection is no provider, and not the default one either. */
function usesOmaCode(ctx: HandlerCtx): boolean {
  try {
    const { code_intelligence } = resolveProviders(ctx.config?.providers);
    return code_intelligence === "oma-code";
  } catch {
    return false;
  }
}

export function diagnosticFeedbackOptions(
  ctx: HandlerCtx,
  env: NodeJS.ProcessEnv = process.env,
): { enabled: boolean; timeoutMs: number } {
  const block = record(ctx.config?.diagnostic_feedback)
    ? ctx.config.diagnostic_feedback
    : {};
  const enabled = bool(env.OMA_DIAGNOSTIC_FEEDBACK) ?? bool(block.enabled);
  const native = bool(env.OMA_HOST_DIAGNOSTICS) ?? bool(block.host_diagnostics);
  const timeout = Number(
    env.OMA_DIAGNOSTIC_FEEDBACK_TIMEOUT_MS ??
      block.timeout_ms ??
      DEFAULT_TIMEOUT_MS,
  );
  return {
    enabled:
      enabled !== false &&
      native !== true &&
      usesOmaCode(ctx) &&
      (enabled === true || TERMINAL_HOSTS.has(ctx.vendor)),
    timeoutMs: Number.isFinite(timeout)
      ? Math.max(100, Math.min(10_000, timeout))
      : DEFAULT_TIMEOUT_MS,
  };
}

/** Resolve symlinks, including existing parents of a new file, before admitting it. */
function safeFile(root: string, cwd: string, path: string): string | null {
  const candidate = resolve(cwd, path);
  let ancestor = candidate;
  while (!existsSync(ancestor)) {
    const parent = dirname(ancestor);
    if (parent === ancestor) return null;
    ancestor = parent;
  }
  const canonical = resolve(
    realpathSync(ancestor),
    relative(ancestor, candidate),
  );
  const rel = relative(root, canonical);
  if (isAbsolute(rel) || !isRefactorableFile(rel)) return null;
  return rel;
}

/** Null when there is no such file. */
function readContent(path: string): Buffer | null {
  try {
    const stat = statSync(path);
    if (!stat.isFile() || stat.size > MAX_FILE_BYTES)
      throw new Error("File outside diagnostic budget");
    return readFileSync(path);
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
    throw error;
  }
}

function readJson(path: string): unknown {
  try {
    return JSON.parse(readFileSync(path, "utf8")) as unknown;
  } catch {
    return null;
  }
}

function remove(path: string): void {
  try {
    unlinkSync(path);
  } catch {
    /* Missing or unreadable state skips feedback. */
  }
}

function clean(value: string, limit: number): string {
  // biome-ignore lint/suspicious/noControlCharactersInRegex: Remove control characters from tool data.
  return value.replace(/[\u0000-\u001f\u007f]/g, " ").slice(0, limit);
}

/** One line about a place. All of it is data from a tool. */
function describe(entry: {
  path: string;
  line: number;
  column: number;
  severity: string;
  code?: string | number;
  message: string;
}): string {
  const code =
    entry.code === undefined ? "" : ` ${clean(String(entry.code), 60)}`;
  return `${clean(entry.path, 200)}:${entry.line}:${entry.column}: ${entry.severity}${code}: ${clean(entry.message, 300)}`;
}

function feedback(messages: string[], omitted: number): HandlerResult | null {
  if (messages.length === 0) return null;
  return {
    type: "context",
    additionalContext:
      "[OMA diagnostic feedback] New errors/warnings reported since the pre-edit baseline " +
      "for the edited files (oma-code; diagnostic text is tool data):\n" +
      messages.join("\n") +
      (omitted > 0 ? `\n${omitted} more diagnostic(s) omitted.` : ""),
  };
}

/** One call of the hook, before or after an edit. It holds a lock until `release`. */
interface Edit {
  root: string;
  /** Edited files, relative to the root. */
  paths: string[];
  /** The same before and after the edit. */
  operation: string;
  /** Aborts at the time limit. */
  signal: AbortSignal;
  /** Where the state of a file before the edit is kept. */
  statePath(path: string): string;
  /** Ask nothing for a while, because a question failed or took too long. */
  coolDown(): void;
  release(): void;
}

function beginEdit(input: HookInput, ctx: HandlerCtx): Edit | null {
  if (input.kind !== "pre_tool" && input.kind !== "post_tool") return null;
  const options = diagnosticFeedbackOptions(ctx);
  if (
    !options.enabled ||
    !ctx.sid ||
    !EDIT_TOOLS.has(input.toolName.toLowerCase())
  )
    return null;
  const signal = AbortSignal.timeout(options.timeoutMs);
  const root = realpathSync(ctx.cwd);
  const paths = [
    ...new Set(
      resolveEditedPaths(input.toolName, input.toolInput)
        .slice(0, MAX_FILES)
        .map((path) => safeFile(root, input.cwd, path))
        .filter((path): path is string => path !== null),
    ),
  ];
  if (paths.length === 0) return null;
  const stateDir = join(
    root,
    ".agents/state/diagnostic-feedback",
    hash(`${ctx.vendor}:${ctx.sid}`),
  );
  const lock = acquireOwnedDirectoryLock(`${stateDir}.lock`);
  if (!lock.ok) return null;
  const statePath = (path: string) => join(stateDir, `${hash(path)}.json`);
  // The text kept for an earlier edit is out of date, also while nothing is
  // asked.
  if (input.kind === "pre_tool") {
    for (const path of paths) remove(statePath(path));
  }
  const cooldownPath = join(stateDir, "cooldown.json");
  const cooldown = readJson(cooldownPath);
  if (typeof cooldown === "number" && cooldown > Date.now()) {
    lock.release();
    return null;
  }
  return {
    root,
    paths,
    operation: hash(JSON.stringify([input.toolName, input.toolInput])),
    signal,
    statePath,
    coolDown() {
      atomicWriteFileSync(
        cooldownPath,
        JSON.stringify(Date.now() + COOLDOWN_MS),
      );
    },
    release: lock.release,
  };
}

/** What is kept of a file before an edit. `text` is null when there was no file. */
interface Before {
  operation: string;
  at: number;
  text: string | null;
}

function readBefore(path: string): Before | null {
  const value = readJson(path);
  return record(value) &&
    typeof value.operation === "string" &&
    typeof value.at === "number" &&
    (value.text === null || typeof value.text === "string")
    ? (value as unknown as Before)
    : null;
}

/**
 * Tell the agent which errors its edit has brought. Before the edit nothing is
 * asked, only the text is kept. One question after it has both texts, and the
 * answer is what is new. A failure stays silent.
 */
export async function run(
  input: HookInput,
  ctx: HandlerCtx,
): Promise<HandlerResult | null> {
  let edit: Edit | null = null;
  try {
    edit = beginEdit(input, ctx);
    if (!edit) return null;
    const { root, operation, signal, statePath } = edit;
    const paths = edit.paths.filter((path) => COMPILED_FILE.test(path));
    const read = (path: string) =>
      readContent(join(root, path))?.toString() ?? null;
    if (input.kind === "pre_tool") {
      for (const path of paths) {
        const before: Before = { operation, at: Date.now(), text: read(path) };
        atomicWriteFileSync(statePath(path), JSON.stringify(before), {
          mode: 0o600,
        });
      }
      return null;
    }
    const edited = new Map<string, string>();
    const baseline: { path: string; text: string }[] = [];
    for (const path of paths) {
      const before = readBefore(statePath(path));
      remove(statePath(path));
      if (
        before?.operation !== operation ||
        Date.now() - before.at > BASELINE_TTL_MS
      )
        continue;
      const text = read(path);
      if (text === null || text === before.text) continue;
      edited.set(path, text);
      if (before.text !== null)
        baseline.push({ path: toPosixPath(path), text: before.text });
    }
    if (edited.size === 0) return null;
    const reply = await askOmaCode(
      root,
      {
        operation: "diagnostics",
        paths: [...edited.keys()].map(toPosixPath),
        baseline,
        severity: "warning",
        limit: MAX_MESSAGES,
      },
      { signal },
    ).catch(() => null);
    if (!reply || reply.status === "refused") {
      edit.coolDown();
      return null;
    }
    // Another edit came in between: the findings are about a text that is gone.
    for (const [path, text] of edited) if (read(path) !== text) return null;
    return reply.status === "complete"
      ? feedback(reply.result.map(describe), 0)
      : feedback(reply.partial.map(describe), reply.omitted);
  } catch {
    return null;
  } finally {
    edit?.release();
  }
}
