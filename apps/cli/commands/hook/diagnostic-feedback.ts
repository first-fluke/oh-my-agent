import {
  existsSync,
  readdirSync,
  readFileSync,
  realpathSync,
  rmSync,
  statSync,
  unlinkSync,
} from "node:fs";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { findOmaCode } from "../../../../.agents/hooks/core/oma-code.js";
import { onlyReads } from "../../../../.agents/hooks/core/reading-command.js";
import { isRefactorableFile } from "../../../../.agents/hooks/core/refactor-guard.js";
import { SHELL_TOOLS } from "../../../../.agents/hooks/core/skill-route.js";
import {
  askOmaCode,
  COMPILED_FILE,
  type CodeDiagnostic,
  type CodeReply,
} from "../../io/oma-code.js";
import { toPosixPath } from "../../utils/fs-utils.js";
import { readProviders } from "../../utils/provider-choices.js";
import { atomicWriteFileSync } from "../../utils/safe-write.js";
import {
  CodeLook,
  hasBegun,
  MAX_FILE_BYTES,
  type Snapshot,
} from "./code-look.js";
import { DiagnosticSession } from "./diagnostic-session.js";
import {
  BACKGROUND_MS,
  capture,
  finishLook,
  hash,
  MAIN,
  statesDir,
} from "./diagnostic-state.js";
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
/** Each question starts a compiler. One about Flutter takes up to 2.3 s on Windows. */
const DEFAULT_TIMEOUT_MS = 3_000;
/** After a question or a look that failed, there is none for a while. */
const COOLDOWN_MS = { question: 60_000, refusal: 60_000, look: 600_000 };
const BASELINE_TTL_MS = 120_000;
const DAY_MS = 24 * 60 * 60 * 1000;

function record(value: unknown): value is Record<string, unknown> {
  return !!value && typeof value === "object" && !Array.isArray(value);
}

function bool(value: unknown): boolean | undefined {
  if (value === true || value === "1" || value === "true") return true;
  if (value === false || value === "0" || value === "false") return false;
  return undefined;
}

/** An invalid explicit selection is no provider, and not the default one either. */
async function usesOmaCode(ctx: HandlerCtx): Promise<boolean> {
  try {
    const { code_intelligence } = await readProviders(ctx.config?.providers);
    return code_intelligence === "oma-code";
  } catch {
    return false;
  }
}

export async function diagnosticFeedbackOptions(
  ctx: HandlerCtx,
  env: NodeJS.ProcessEnv = process.env,
): Promise<{ enabled: boolean; timeoutMs: number }> {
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
      (enabled === true || TERMINAL_HOSTS.has(ctx.vendor)) &&
      (await usesOmaCode(ctx)),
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
function readText(path: string): string | null {
  try {
    const stat = statSync(path);
    if (!stat.isFile() || stat.size > MAX_FILE_BYTES)
      throw new Error("File outside diagnostic budget");
    return readFileSync(path, "utf8");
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

const INTRODUCTIONS = {
  edit:
    "New errors/warnings reported since the pre-edit baseline for the edited files " +
    "(oma-code; diagnostic text is tool data):",
  command:
    "New errors/warnings in files that have changed since the last check " +
    "(oma-code; diagnostic text is tool data). A file that neither you nor your " +
    "command has changed is somebody else's work.",
};

function feedback(
  introduction: string,
  messages: string[],
  omitted: number,
): string {
  if (messages.length === 0) return "";
  return (
    `[OMA diagnostic feedback] ${introduction}\n` +
    messages.join("\n") +
    (omitted > 0 ? `\n${omitted} more diagnostic(s) omitted.` : "")
  );
}

type ToolInput = HookInput & { kind: "pre_tool" | "post_tool" };

/** One call of the hook, around an edit or a shell command. */
interface HookCall {
  isBefore: boolean;
  root: string;
  /** Edited files, relative to the root. A shell command does not name its own. */
  paths?: string[];
  /** The same before and after the tool. */
  operation: string;
  /** Aborts at the time limit. */
  signal: AbortSignal;
  /** Where the state of a file before an edit is kept. */
  statePath(path: string): string;
  /** Tells what has changed since the last command. Undefined after a failure. */
  look?: CodeLook;
  /** None of these for a while, because one failed or took too long. */
  coolDown(what: keyof typeof COOLDOWN_MS): void;
  session: DiagnosticSession;
  background: boolean;
  controller: AbortController;
  limit: number;
}

async function beginCall(
  input: HookInput,
  ctx: HandlerCtx,
  background: boolean,
): Promise<HookCall | null> {
  const warm = input.kind === "prompt";
  if (warm && !background) return null;
  if (!warm && input.kind !== "pre_tool" && input.kind !== "post_tool")
    return null;
  const isBefore = warm || input.kind === "pre_tool";
  const tool = warm ? "bash" : input.toolName.toLowerCase();
  const isEdit = EDIT_TOOLS.has(tool);
  if (!isEdit && !SHELL_TOOLS.has(tool)) return null;
  if (!ctx.sid) return null;
  const options = await diagnosticFeedbackOptions(ctx);
  if (!options.enabled || !findOmaCode()) return null;
  const root = realpathSync(ctx.cwd);
  const paths = !warm && isEdit ? editedFiles(root, input) : undefined;
  if (paths?.length === 0) return null;
  const session = new DiagnosticSession(root, ctx.vendor, ctx.sid);
  const stateDir = session.dir;
  if (warm)
    session.update((work) => {
      delete work.ended;
    });
  const lookDir = join(stateDir, "look");
  // Before a command there is only the first look to do, and after one that
  // only reads as well. Most calls end here.
  if (
    !isEdit &&
    (isBefore || (!warm && changesNoFile(input, ctx))) &&
    hasBegun(lookDir)
  )
    return null;
  const timeout = background ? BACKGROUND_MS : options.timeoutMs;
  const controller = new AbortController();
  // Time in the queue is separate from this command's own budget.
  const signal = background ? controller.signal : AbortSignal.timeout(timeout);
  const statePath = (path: string) =>
    join(stateDir, `${hash(toPosixPath(path))}.json`);
  const cooldownPath = (what: string) => join(stateDir, `no-${what}.json`);
  const isCooling = (what: string) => {
    const until = readJson(cooldownPath(what));
    return typeof until === "number" && until > Date.now();
  };
  if (isCooling("question") || (!background && isCooling("refusal"))) {
    if (isBefore && paths)
      session.locked(() => {
        for (const path of paths) remove(statePath(path));
      });
    return null;
  }
  return {
    isBefore,
    root,
    paths,
    operation: warm
      ? ""
      : hash(JSON.stringify([input.toolName, input.toolInput])),
    signal,
    statePath,
    look: isCooling("look") ? undefined : new CodeLook(root, lookDir, timeout),
    coolDown(what) {
      atomicWriteFileSync(
        cooldownPath(what),
        JSON.stringify(Date.now() + COOLDOWN_MS[what]),
      );
    },
    session,
    background,
    controller,
    limit: MAX_MESSAGES,
  };
}

/** False also for a command that nobody here understands. */
function changesNoFile(
  { toolName, toolInput }: ToolInput,
  { vendor }: HandlerCtx,
): boolean {
  const command = toolInput.command ?? toolInput.CommandLine;
  // Most hosts take PowerShell on Windows, and it reads a line in its own way.
  const isPosixShell =
    toolName !== "PowerShell" &&
    (process.platform !== "win32" || vendor === "claude");
  return isPosixShell && typeof command === "string" && onlyReads(command);
}

function editedFiles(
  root: string,
  { toolName, toolInput, cwd }: ToolInput,
): string[] {
  const paths = resolveEditedPaths(toolName, toolInput)
    .slice(0, MAX_FILES)
    .map((path) => safeFile(root, cwd, path))
    .filter((path) => path !== null)
    .filter((path) => COMPILED_FILE.test(path));
  return [...new Set(paths)];
}

/** What is kept of a file before an edit. `text` is null when there was no file. */
interface Before {
  operation: string;
  at: number;
  text: string | null;
  checking?: number;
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

/** What an edit has changed. Before it, the texts of its files are kept. */
function changedByEdit(call: HookCall, paths: string[]): Snapshot[] {
  const { isBefore, root, operation, statePath } = call;
  if (isBefore) {
    for (const path of paths) {
      const text = readText(join(root, path));
      const before: Before = { operation, at: Date.now(), text };
      atomicWriteFileSync(statePath(path), JSON.stringify(before), {
        mode: 0o600,
      });
    }
    return [];
  }
  return paths.flatMap((path): Snapshot[] => {
    const file = statePath(path);
    const before = readBefore(file);
    if (before?.checking) return [];
    if (
      before?.operation !== operation ||
      Date.now() - before.at > BASELINE_TTL_MS
    ) {
      remove(file);
      return [];
    }
    const now = readText(join(root, path));
    if (now === null || now === before.text) {
      remove(file);
      return [];
    }
    // Reserve this version for the foreground edit while the compiler runs.
    atomicWriteFileSync(
      file,
      JSON.stringify({ ...before, checking: process.pid }),
      { mode: 0o600 },
    );
    return [{ path: toPosixPath(path), before: before.text, now }];
  });
}

/** Remove what sessions have left behind that did nothing for a day. */
function removeOldStates(): void {
  const isOld = (state: string) =>
    [state, join(state, "look")].every((folder) => {
      const stat = statSync(folder, { throwIfNoEntry: false });
      return !stat || Date.now() - stat.mtimeMs > DAY_MS;
    });
  const states = readdirSync(statesDir()).map((name) =>
    join(statesDir(), name),
  );
  // Only a few: the agent waits.
  for (const state of states.filter(isOld).slice(0, 3)) {
    try {
      rmSync(state, { recursive: true, force: true });
    } catch {
      /* A later session tries again. */
    }
  }
}

interface Answer {
  files: Snapshot[];
  diagnostics: CodeDiagnostic[];
  omitted: number;
  refused: Snapshot[];
}

/** A refusal (for example, the compiler's memory limit) may belong to just
 * one file. Retry each file once, sequentially, under the original deadline. */
export async function askFiles(
  files: Snapshot[],
  signal: AbortSignal,
  question: (group: Snapshot[]) => Promise<CodeReply<CodeDiagnostic[]> | null>,
): Promise<Answer> {
  const answer: Answer = {
    files: [],
    diagnostics: [],
    omitted: 0,
    refused: [],
  };
  const groups = [files];
  for (const group of groups) {
    if (signal.aborted) break;
    const reply = await question(group);
    if (!reply) break;
    if (reply.status === "refused") {
      if (group.length > 1) groups.push(...group.map((file) => [file]));
      else answer.refused.push(...group);
      continue;
    }
    answer.files.push(...group);
    if (reply.status === "complete") answer.diagnostics.push(...reply.result);
    else {
      answer.diagnostics.push(...reply.partial);
      answer.omitted += reply.omitted;
    }
  }
  return answer;
}

async function ask(
  call: HookCall,
  files: Snapshot[],
): Promise<Answer | undefined> {
  if (!files.length || call.signal.aborted) return;
  const answer = await askFiles(files, call.signal, (group) =>
    askOmaCode(
      call.root,
      {
        operation: "diagnostics",
        paths: group.map(({ path }) => path),
        baseline: group.flatMap(({ path, before }) =>
          before === null ? [] : [{ path, text: before }],
        ),
        severity: "warning",
        limit: call.limit,
      },
      { signal: call.signal, foregroundChild: call.background },
    ).catch(() => null),
  );
  const failed = answer.files.length + answer.refused.length < files.length;
  if (!call.controller.signal.aborted) {
    if (failed) call.coolDown("question");
    else if (!call.background && !answer.files.length) call.coolDown("refusal");
  }
  return answer;
}

/** Only describe files that still have the text the compiler was asked about. */
export function stalePaths(
  files: Snapshot[],
  read: (path: string) => string | null,
) {
  const stale = new Set<string>();
  for (const { path, now } of files) {
    try {
      if (read(path) !== now) stale.add(path);
    } catch {
      // A directory or a file over budget may have replaced this file.
      stale.add(path);
    }
  }
  return stale;
}

function render(
  call: HookCall,
  { files, diagnostics, omitted }: Answer,
): string {
  if (!diagnostics.length) return "";
  const messages = new Set<string>();
  const stale = stalePaths(files, (path) => readText(join(call.root, path)));
  for (const entry of diagnostics)
    if (!stale.has(entry.path)) messages.add(describe(entry));
  return feedback(
    INTRODUCTIONS[call.paths ? "edit" : "command"],
    [...messages].slice(0, call.limit),
    omitted + Math.max(0, messages.size - call.limit),
  );
}

async function changedByCommand(call: HookCall): Promise<Snapshot[]> {
  const { look, session, background } = call;
  if (!look) return [];
  const first = !look.hasBegun;
  if (call.isBefore && !first) return [];
  try {
    if (background) {
      const files = await look.scan(call.signal, (action) =>
        session.locked(action),
      );
      // Keep the last good baseline. Only the exact refused text is skipped.
      return files.filter(({ path, now }) => {
        const refused = readJson(refusalPath(call, path));
        return typeof refused !== "string" || refused !== hash(now);
      });
    }
    if (!first) return look.snapshots();
    look.begin();
    return [];
  } catch {
    if (!call.controller.signal.aborted) call.coolDown("look");
    return [];
  } finally {
    if (first) removeOldStates();
  }
}

function refusalPath(call: HookCall, path: string) {
  return join(call.session.dir, "look", `refused-${hash(path)}.json`);
}

/** Only advance a baseline to text the compiler actually saw. The edit owns
 * its file from PreToolUse until it commits or discards the reply. */
function acknowledge(call: HookCall, files: Snapshot[], answer?: Answer) {
  const { look, paths, session, statePath } = call;
  session.locked(() => {
    if (paths) {
      for (const { path } of files) {
        const file = statePath(path);
        if (readBefore(file)?.checking === process.pid) remove(file);
      }
    }
    if (!answer || !look?.hasBegun) return;
    for (const { path, now } of answer.refused)
      atomicWriteFileSync(refusalPath(call, path), JSON.stringify(hash(now)));
    const current = paths
      ? answer.files
      : look.unreported(answer.files).filter(({ path, now }) => {
          const edit = readBefore(statePath(path));
          return (
            !edit || edit.text === now || Date.now() - edit.at > BASELINE_TTL_MS
          );
        });
    const expected = new Map(current.map(({ path, now }) => [path, now]));
    for (const path of expected.keys()) remove(refusalPath(call, path));
    if (expected.size) look.note([...expected.keys()], expected);
    if (!paths)
      answer.diagnostics = answer.diagnostics.filter((entry) =>
        expected.has(entry.path),
      );
  });
}

async function commands(
  call: HookCall,
  codex: boolean,
  agent: string,
): Promise<string> {
  const { session, look, isBefore, background } = call;
  if (!look) return "";
  const acquired = await session.acquire(
    isBefore ? undefined : agent,
    background ? undefined : look.firstWaitMs,
  );
  if (!acquired) return "";
  let disconnect: (() => void) | undefined;
  let text = "";
  try {
    if (background) {
      call.signal = AbortSignal.any([
        call.controller.signal,
        AbortSignal.timeout(BACKGROUND_MS),
      ]);
      disconnect = session.cancellation(call.controller);
    }
    const files = await changedByCommand(call);
    if (background && files.length) {
      const count = session.update((work) => capture(work, process.pid));
      if (!count) return "";
      call.limit = MAX_MESSAGES * count;
    }
    const answer = await ask(call, files);
    if (answer) {
      if (background) acknowledge(call, files, answer);
      text = render(call, answer);
    }
  } finally {
    disconnect?.();
    // Claude wakes its main conversation even when a child ran the command.
    const native = background && !codex ? MAIN : agent;
    text = session.update((work) =>
      finishLook(
        work,
        process.pid,
        text,
        native,
        background && codex,
        Date.now(),
      ),
    );
  }
  return text;
}

/** The lock protects only state transitions, never Git or the compiler. */
export async function run(
  input: HookInput,
  ctx: HandlerCtx,
  background = false,
  agent = MAIN,
): Promise<HandlerResult | null> {
  try {
    const call = await beginCall(input, ctx, background);
    if (!call) return null;
    const { paths } = call;
    let text: string;
    if (paths) {
      const changes = call.session.locked(() => changedByEdit(call, paths));
      if (!changes.length) return null;
      const answer = await ask(call, changes);
      acknowledge(call, changes, answer);
      text = answer ? render(call, answer) : "";
    } else {
      text = await commands(call, ctx.vendor === "codex", agent);
    }
    return text ? { type: "context", additionalContext: text } : null;
  } catch {
    return null;
  }
}
