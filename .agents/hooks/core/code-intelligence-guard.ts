// PreToolUse hook — Deny native code search when a code-intelligence provider
// (Serena / Gortex / oma-code) is configured, so the CLAUDE.md "Code Search" rule is
// enforced mechanically instead of relying on model compliance.
// Works with: Claude Code, Codex CLI, Cursor, Grok, Kimi, Kiro, Qwen Code.
//
// Scope decisions:
//  - Native searches confined to provider-excluded or external paths pass.
//    Other `Grep` / `Glob` calls use the provider. `Read` / `LS`
//    style tools are never touched — the provider contract is about discovery,
//    not reading.
//  - Shell commands are denied only when a segment's leading command is a
//    recursive code search: `rg` / `ag` / `ack` / `fd`, `grep` with a
//    recursive flag, `find` with a name/path predicate, or `git grep`.
//    Non-recursive `grep` (filtering a pipe / a single file) and `find` without
//    a name predicate pass through — they are not discovery. So do `rg` / `ag` /
//    `ack` filtering a pipe, a search of named files only, and `--version`.
//  - Gating: only fires when `providers.code_intelligence` resolves (yaml or
//    `.serena/project.yml`) and `providers.code_intelligence_guard` is not
//    `off`. Fails open when `$OMA_HOME/state/code-intelligence-unavailable.json`
//    or `OMA_CODE_INTELLIGENCE_UNAVAILABLE=1` marks the provider unavailable,
//    and when `oma-code` is selected but not installed.
//  - Searches pass when every path lies outside the project, is a plain entry of
//    Serena's `ignored_paths`, or holds nothing but files git ignores. A path the
//    guard cannot resolve counts as project source.

import { existsSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { isAbsolute, resolve } from "node:path";
import {
  detectCodeIntelligenceGuardMode,
  detectCodeIntelligenceProvider,
} from "./code-intelligence-primer.ts";
import {
  isExcludedSearchScope,
  searchPathRoot,
} from "./code-intelligence-scope.ts";
import { isCodeIntelligenceUnavailable } from "./code-intelligence-unavailable.ts";
import type { CodeIntelligenceProvider } from "./code-provider.ts";
import { HEREDOC } from "./test-filter.ts";
import type { HandlerCtx, HandlerResult, HookInput } from "./types.ts";

// --- Tool classification ---

/**
 * Native search tools a provider replaces. Claude Code names only: the other
 * wired vendors register this handler under their shell-tool matcher, so their
 * native search tools (e.g. Qwen `grep_search`) never reach the chain and are
 * deliberately not listed — enforcement there is the shell branch only.
 */
const GREP_TOOLS = new Set(["Grep"]);
const GLOB_TOOLS = new Set(["Glob"]);

/** Shell tools across the wired vendors (same set as scm-guard / test-filter). */
const SHELL_TOOLS = new Set([
  "Bash",
  "run_shell_command",
  "Shell",
  "execute_bash",
  "run_command",
]);

// --- Shell command parsing ---

const RECURSIVE_SEARCHERS = new Set(["rg", "ag", "ack", "fd", "fdfind"]);
const GREP_BINARIES = new Set(["grep", "egrep", "fgrep", "ggrep"]);
/** Read a pipe instead of the tree when they get no path. `fd` does not. */
const PIPE_READERS = new Set(["rg", "ag", "ack"]);
const FIND_NAME_PREDICATES = new Set([
  "-name",
  "-iname",
  "-path",
  "-ipath",
  "-regex",
  "-iregex",
  "-wholename",
  "-iwholename",
]);

function tokenize(segment: string): string[] {
  return (segment.match(/"[^"]*"|'[^']*'|\S+/g) ?? []).map((t) =>
    t.replace(/^["']|["']$/g, ""),
  );
}

function commandSegments(
  command: string,
): { segment: string; piped: boolean }[] {
  // Preserve quoted regex alternation, semicolons and spaces.
  const parts = command.matchAll(/(?:"[^"]*"|'[^']*'|[^;|&\n])+/g);
  return Array.from(parts, (part) => ({
    segment: part[0],
    piped: /(?:^|[^|])\|&?\s*$/.test(command.slice(0, part.index)),
  }));
}

/** Programs that run what they read: a block they read is a list of commands. */
const SHELL_READERS = new Set([
  "sh",
  "bash",
  "zsh",
  "dash",
  "ash",
  "ksh",
  "ksh93",
  "mksh",
  "fish",
]);

/**
 * True when a shell runs the block that opens at `opener`: its lines are
 * commands, so the guard looks at them as it does today. Any other program
 * reads its block as input.
 */
function shellReadsBlock(command: string, opener: number): boolean {
  const before = command.slice(0, opener);
  const head = commandSegments(before).at(-1)?.segment ?? "";
  const lineEnd = command.indexOf("\n", opener);
  const rest = command.slice(opener, lineEnd === -1 ? undefined : lineEnd);
  return [head, ...commandSegments(rest).map((part) => part.segment)].some(
    (part) => {
      const [program = ""] = stripPrefixes(tokenize(part.trim()));
      return SHELL_READERS.has(basename(program));
    },
  );
}

/** The command without the text of the blocks a program reads as input. */
function withoutInputBlocks(command: string): string {
  let kept = "";
  let copied = 0;
  for (const match of command.matchAll(HEREDOC)) {
    const opener = match.index;
    kept += command.slice(copied, opener);
    kept += shellReadsBlock(command, opener) ? match[0] : (match[1] ?? "");
    copied = opener + match[0].length;
  }
  return kept + command.slice(copied);
}

/**
 * Strip leading env assignments / wrappers (`FOO=1`, `sudo`, `command`,
 * `env`, `time`, `nice`) so the actual binary is at index 0.
 */
function stripPrefixes(tokens: string[]): string[] {
  let i = 0;
  while (i < tokens.length) {
    const t = tokens[i] ?? "";
    if (/^[A-Za-z_][A-Za-z0-9_]*=/.test(t)) {
      i++;
      continue;
    }
    if (
      t === "sudo" ||
      t === "command" ||
      t === "env" ||
      t === "time" ||
      t === "nice"
    ) {
      i++;
      // skip their own short options (e.g. `sudo -u root`, `env -i`)
      while (i < tokens.length && (tokens[i] ?? "").startsWith("-")) i++;
      continue;
    }
    break;
  }
  return tokens.slice(i);
}

function basename(path: string): string {
  const idx = path.lastIndexOf("/");
  return idx === -1 ? path : path.slice(idx + 1);
}

function grepIsRecursive(args: string[]): boolean {
  for (const a of args) {
    if (a === "--") break;
    if (a === "--recursive" || a === "--dereference-recursive") return true;
    // Combined short flags: `-r`, `-rn`, `-Rin`, `-nri` … (not `--` long opts)
    if (/^-[A-Za-z]+$/.test(a) && /[rR]/.test(a)) return true;
  }
  return false;
}

function findHasNamePredicate(args: string[]): boolean {
  return args.some((a) => FIND_NAME_PREDICATES.has(a));
}

/** A redirection and its file, or quoted text, which is kept as it is. */
const REDIRECTION =
  /("[^"]*"|'[^']*')|\d*(?:>>?|<)\s*(?:"[^"]*"|'[^']*'|[^\s"'<>]+)?/g;

/** True when the search gets no path, so that it reads what is piped in. */
function filtersPipe(segment: string): boolean {
  const [program = "", ...args] = stripPrefixes(
    tokenize(segment.replace(REDIRECTION, "$1").trim()),
  );
  const bin = basename(program);
  if (!PIPE_READERS.has(bin) || args.includes("--files")) return false;
  if (bin !== "rg" && args.includes("-g")) return false; // file names
  return searchWords(bin, args)?.every((word) => word === "-") === true;
}

/** The search command of one segment, or null when it searches no tree. */
function searchBinary(segment: string, piped: boolean): string | null {
  const tokens = stripPrefixes(tokenize(segment.trim()));
  if (tokens.length === 0) return null;
  const bin = basename(tokens[0] ?? "");
  const args = tokens.slice(1);

  if (args.length === 1 && /^(?:--version|--help|-V)$/.test(args[0] ?? ""))
    return null;
  if (piped && filtersPipe(segment)) return null;
  if (RECURSIVE_SEARCHERS.has(bin)) return bin;
  if (GREP_BINARIES.has(bin) && grepIsRecursive(args)) return bin;
  if (bin === "find" && findHasNamePredicate(args)) return bin;
  if (bin === "git" && args[0] === "grep") return "git grep";
  return null;
}

/**
 * Returns the leading search command of the first shell segment that performs
 * a recursive code search, or null when the command is not a search.
 * Exported for tests.
 */
export function detectNativeSearchCommand(command: string): string | null {
  for (const { segment, piped } of commandSegments(
    withoutInputBlocks(command),
  )) {
    const bin = searchBinary(segment, piped);
    if (bin) return bin;
  }
  return null;
}

/** Words of a search command that can name a path; null when unknown. */
function searchWords(bin: string, args: string[]): string[] | null {
  if (bin === "git") return null; // revisions and pathspec magic
  if (bin === "find") {
    if (args.some((arg) => /^-(?:exec|ok)(?:dir)?$/.test(arg))) return null;
    const end = args.findIndex((arg) => arg.startsWith("-") || arg === "(");
    return end < 0 ? args : args.slice(0, end);
  }
  // Common options whose value is a separate word. The caller drops the value
  // of any other one, unless a path of that name exists.
  const isFd = bin.startsWith("fd");
  const takesValue = isFd
    ? /^-[deEt]$/
    : /^(?:-[ABCefgmtT]|--(?:regexp|file|i?glob|include|exclude(?:-dir)?|ignore-file|pre))$/;
  const words: string[] = [];
  let hasPattern = false;
  for (let i = 0; i < args.length; i++) {
    const arg = args[i] ?? "";
    if (!arg.startsWith("-")) words.push(arg);
    else if (!isFd && /^(?:-[ef]|--(?:regexp|files?)(?:=|$))/.test(arg))
      hasPattern = true;
    if (takesValue.test(arg)) i++;
  }
  return hasPattern ? words : words.slice(1);
}

/**
 * Redirections that only discard or merge output (`2>/dev/null`, `2>&1`,
 * `&>/dev/null`). They never name a search path, so they must not push an
 * otherwise resolvable search onto the unresolvable path.
 */
const DISCARD_REDIRECTION =
  /(^|\s)(?:[0-9]?>>?|&>>?)\s*(?:\/dev\/null|&[0-9])(?=\s|$|[;|&])/g;

function expandHome(path: string): string {
  if (path === "~") return homedir();
  return path.startsWith("~/") ? resolve(homedir(), path.slice(2)) : path;
}

function shellSearchRoots(
  command: string,
  sessionCwd: string,
): string[] | null {
  const cleaned = withoutInputBlocks(command)
    .replace(DISCARD_REDIRECTION, "$1")
    // `$HOME` is the one expansion agents routinely use for external paths.
    // Forward slashes on win32: a backslash would trip the escape check below.
    .replace(
      /\$\{?HOME\}?(?=\/|\s|$)/g,
      process.platform === "win32" ? homedir().replace(/\\/g, "/") : homedir(),
    );
  // Do not guess expansions, escapes or subshells.
  if (/[$`\\()]/.test(cleaned)) return null;
  const roots: string[] = [];
  // A literal `cd <dir>` moves the base later relative paths resolve from.
  let base = sessionCwd;
  for (const { segment, piped } of commandSegments(cleaned)) {
    const tokens = stripPrefixes(tokenize(segment.trim()));
    const bin = basename(tokens[0] ?? "");
    const searches = searchBinary(segment, piped) !== null;
    // A redirection in the part with the search or with `cd` hides what it
    // reads. One anywhere else changes nothing the guard looks at.
    if ((bin === "cd" || searches) && /[<>]/.test(segment)) return null;
    if (bin === "cd") {
      const target = tokens[1];
      if (tokens.length !== 2 || !target || searchPathRoot(target) !== target)
        return null;
      base = resolve(base, expandHome(target));
      continue;
    }
    if (["pushd", "popd"].includes(bin)) return null;
    if (!searches) continue;
    const words = searchWords(bin, tokens.slice(1));
    if (!words) return null;
    const before = roots.length;
    for (const word of words) {
      const literal = searchPathRoot(word);
      if (!literal) return null;
      const root = resolve(base, expandHome(literal));
      // An option value looks like a path too; only an existing one is a root.
      if (bin === "find" || existsSync(root)) roots.push(root);
    }
    if (roots.length === before) return null;
  }
  return roots;
}

function isFile(path: string): boolean {
  try {
    return statSync(path).isFile();
  } catch {
    return false;
  }
}

// --- Deny reasons ---

const PROVIDER_LABELS: Record<CodeIntelligenceProvider, string> = {
  serena: "Serena",
  gortex: "Gortex",
  "oma-code": "oma-code",
};

function replacementFor(
  provider: CodeIntelligenceProvider,
  kind: "grep" | "glob" | "shell",
): string {
  if (provider === "gortex") {
    return "the Gortex MCP search/navigation tools";
  }
  if (provider === "oma-code") {
    return {
      grep: "`code_search` for text or `code_symbols` for declarations",
      glob: "`code_files`",
      shell: "`code_search` for content and `code_files` for paths",
    }[kind];
  }
  switch (kind) {
    case "grep":
      return "`serena_repl` with `s.fs.search_for_pattern` or `s.lsp.find_symbol`";
    case "glob":
      return "`serena_repl` with `s.fs.find_file`";
    case "shell":
      return "`serena_repl` with `s.fs.search_for_pattern` for content and `s.fs.find_file` for paths";
  }
}

function denyReason(
  provider: CodeIntelligenceProvider,
  kind: "grep" | "glob" | "shell",
  detail: string,
): string {
  const label = PROVIDER_LABELS[provider];
  return (
    `[oma code-intelligence-guard] Blocked ${detail}: ${label} is the configured code-intelligence provider ` +
    `(providers.code_intelligence in .agents/oma-config.yaml). Use ${replacementFor(provider, kind)} instead; ` +
    `load the deferred ${label} tools first if needed. ` +
    `If ${label} MCP tools are absent from this session, \`git ls-files\` and scoped \`Read\` or non-recursive single-file \`grep -n\` reads are always permitted without bypassing the guard. ` +
    `Native search is only for paths outside this project or ignored paths. ` +
    `Searches scoped entirely to confirmed provider exclusions or external paths are already allowed; ` +
    `narrow the path if this search was meant to be one of those. ` +
    `Do not bypass this guard to search project source. ` +
    `Set providers.code_intelligence_guard: off to disable this guard.`
  );
}

// ── Pure handler (canonical ABI) ─────────────────────────────

/**
 * Pure decision function — denies native code search when a code-intelligence
 * provider is configured. Returns a `block` HandlerResult, else `null`
 * (fail-open: no provider, guard off, non-search tool/command).
 */
export async function run(
  input: HookInput,
  ctx: HandlerCtx,
): Promise<HandlerResult | null> {
  if (input.kind !== "pre_tool") return null;

  const { toolName, toolInput } = input;
  // Config and the project-scope check use the resolved project root; the
  // tool's relative paths are relative to the session's working directory.
  const projectDir = ctx.cwd || input.cwd;
  const sessionCwd = input.cwd || projectDir;

  const isGrep = GREP_TOOLS.has(toolName);
  const isGlob = GLOB_TOOLS.has(toolName);
  const isShell = SHELL_TOOLS.has(toolName);
  if (!isGrep && !isGlob && !isShell) return null;

  let searchBin: string | null = null;
  const shellCommand = isShell
    ? ((toolInput.command ?? toolInput.CommandLine) as string | undefined)
    : undefined;
  if (isShell) {
    if (!shellCommand) return null;
    searchBin = detectNativeSearchCommand(shellCommand);
    if (!searchBin) return null;
  }

  // Config reads happen after the cheap tool/command checks so the common
  // (non-search) path never touches the filesystem.
  const provider = detectCodeIntelligenceProvider(projectDir, ctx.config);
  if (!provider) return null;
  if (detectCodeIntelligenceGuardMode(ctx.config) === "off") {
    return null;
  }
  if (isCodeIntelligenceUnavailable(projectDir, provider)) {
    return null;
  }

  let roots: string[] | null = null;
  if (isShell) {
    roots = shellSearchRoots(shellCommand ?? "", sessionCwd);
  } else if (isGlob && typeof toolInput.pattern === "string") {
    const base =
      typeof toolInput.path === "string" ? toolInput.path : sessionCwd;
    const target = isAbsolute(toolInput.pattern)
      ? toolInput.pattern
      : `${resolve(sessionCwd, base)}/${toolInput.pattern}`;
    const root = searchPathRoot(target);
    if (root) roots = [root];
  } else if (typeof toolInput.path === "string") {
    roots = [resolve(sessionCwd, toolInput.path)];
  }
  if (roots && isExcludedSearchScope(projectDir, roots)) return null;
  // A search of named files reads those files and finds no other one.
  if (isShell && roots?.length && roots.every(isFile)) return null;

  if (isGrep) {
    return {
      type: "block",
      reason: denyReason(provider, "grep", `native \`${toolName}\``),
    };
  }
  if (isGlob) {
    return {
      type: "block",
      reason: denyReason(provider, "glob", `native \`${toolName}\``),
    };
  }
  return {
    type: "block",
    reason: denyReason(provider, "shell", `shell search \`${searchBin}\``),
  };
}
