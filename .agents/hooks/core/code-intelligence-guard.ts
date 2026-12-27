// PreToolUse hook — Sends agents from native code search to the configured
// code-intelligence provider, so the AGENTS.md "Code Search"
// rule does not rely on model compliance.
// Works with: Claude Code, Codex CLI, Cursor, Grok, Kimi, Kiro, Qwen Code.
//
// Scope decisions:
//  - `Grep` / `Glob` calls are refused. `Read` / `LS` style tools are never
//    touched — the provider contract is about discovery, not reading.
//  - A shell command is refused when it only searches the project: nothing else
//    is lost, and the provider answers the same question. When it does other
//    work too, a refusal would cost that work, so it runs and the agent gets a
//    hint.
//  - What counts as a search in a command: native-search.ts.
//  - Gating: only fires when `providers.code_intelligence` names a provider and
//    `providers.code_intelligence_guard` is not `off`. Fails open when
//    `OMA_CODE_INTELLIGENCE_UNAVAILABLE=1` marks the provider unavailable, and
//    when `oma-code` or `serena` is selected but not installed.
//  - Searches pass when every path lies outside the project, holds nothing but
//    files git ignores, or is a named file. A path the guard cannot resolve
//    counts as project source.

import { statSync } from "node:fs";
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
import { lookAtCommand } from "./native-search.ts";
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

function isFile(path: string): boolean {
  try {
    return statSync(path).isFile();
  } catch {
    return false;
  }
}

/** The first search of the project, and whether a refusal costs other work too. */
function judge(
  { searches, works }: ReturnType<typeof lookAtCommand>,
  projectDir: string,
): { tool?: string; works: boolean } {
  const known = new Map<string, boolean>();
  let tool: string | undefined;
  for (const { tool: name, roots } of searches) {
    // A search of named files reads those files and finds no other one.
    const allowed =
      roots !== null &&
      (roots.every(isFile) || isExcludedSearchScope(projectDir, roots, known));
    if (allowed) works = true;
    else tool ??= name;
    // Nothing behind it can change the answer any more.
    if (tool && works) break;
  }
  return { tool, works };
}

// --- Deny reasons ---

const PROVIDER_LABELS: Record<CodeIntelligenceProvider, string> = {
  "oma-code": "oma-code",
  gortex: "Gortex",
  serena: "Serena",
};

function replacementFor(
  provider: CodeIntelligenceProvider,
  kind: "grep" | "glob" | "shell",
): string {
  if (provider === "gortex") {
    return "the Gortex MCP search/navigation tools";
  }
  if (provider === "serena") {
    // Serena's IDE context can omit the file discovery tools.
    const paths =
      "`find_file` or `list_dir` when available, otherwise `git ls-files`";
    return {
      grep: "`search_for_pattern` for text or `find_symbol` for declarations",
      glob: paths,
      shell: `\`search_for_pattern\` for content and ${paths} for paths`,
    }[kind];
  }
  return {
    grep: "`code_search` for text or `code_symbols` for declarations",
    glob: "`code_files`",
    shell: "`code_search` for content and `code_files` for paths",
  }[kind];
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
    `While ${label} answers, native search is only for paths outside this project or ignored paths. ` +
    `When this guard lets a search of the project through without a hint, that search is fine. ` +
    `Searches scoped entirely to ignored or external paths are already allowed; ` +
    `narrow the path if this search was meant to be one of those. ` +
    `Do not bypass this guard to search project source. ` +
    `Set providers.code_intelligence_guard: off to disable this guard.`
  );
}

/** For a command that runs because it does other work too. */
function hint(provider: CodeIntelligenceProvider, tool: string): string {
  return (
    `[oma code-intelligence-guard] \`${tool}\` in this command searches the project. ` +
    `${PROVIDER_LABELS[provider]} is there for that: next time use ${replacementFor(provider, "shell")}.`
  );
}

// ── Pure handler (canonical ABI) ─────────────────────────────

/**
 * Pure decision function. A search of the project gets a `block` HandlerResult,
 * or a `context` with a hint when its command does other work too. Everything
 * else gets `null` (fail-open: no provider, guard off, no search).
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
  const command = SHELL_TOOLS.has(toolName)
    ? (toolInput.command ?? toolInput.CommandLine)
    : undefined;
  const look =
    typeof command === "string" ? lookAtCommand(command, sessionCwd) : null;
  if (!isGrep && !isGlob && !look?.searches.length) return null;

  // Config reads happen after the cheap tool/command checks so the common
  // (non-search) path never touches the filesystem.
  const provider = detectCodeIntelligenceProvider(ctx.config);
  if (!provider) return null;
  if (detectCodeIntelligenceGuardMode(ctx.config) === "off") {
    return null;
  }
  if (isCodeIntelligenceUnavailable(provider)) return null;

  if (look) {
    const { tool, works } = judge(look, projectDir);
    if (!tool) return null;
    return works
      ? {
          type: "context",
          additionalContext: hint(provider, tool),
          quiet: true,
        }
      : {
          type: "block",
          reason: denyReason(provider, "shell", `shell search \`${tool}\``),
        };
  }

  let roots: string[] | null = null;
  if (isGlob && typeof toolInput.pattern === "string") {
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
  return {
    type: "block",
    reason: denyReason(
      provider,
      isGrep ? "grep" : "glob",
      `native \`${toolName}\``,
    ),
  };
}
