// PreToolUse hook — Block staging of likely-secret files (oma-scm enforcement),
// and `git commit` while a subagent of the session is still running.
// It also runs the project's merge check, which is in merge-invariants.ts.
// Enforces `scm.forbidden_patterns` from oma-config mechanically:
// before this hook the pattern list was advisory-only (model compliance).
// Works with: Claude Code, Codex CLI, Cursor, Grok, Kimi, Kiro, Qwen Code.
//
// Scope decisions:
//  - For secrets, `git add` / `git stage` and `git commit -a` are guarded: a new
//    file only reaches a commit through `git add`, and `commit -a` stages the
//    changes of files that are already tracked.
//  - Broad staging (`git add -A`, `git add .`, `git add <folder>`) is not blocked
//    for being broad: that rule depends on user consent the hook cannot observe.
//    Git is asked which new or changed files it would stage, and only a
//    likely-secret one blocks. A path git cannot resolve here (a shell glob or
//    variable) is checked by its name only.
//  - `git commit <path>` is not checked: a path cannot be told from message text.
//  - Escape hatch: `OMA_SCM_ALLOW_SECRETS=1` as an env-assignment prefix of the
//    very git segment being guarded (e.g.
//    `OMA_SCM_ALLOW_SECRETS=1 git add file`) bypasses the guard for THAT
//    segment only, mirroring SKILL.md Guardrail 0 (explicit user override —
//    surface once, then proceed). The token elsewhere (another segment, an
//    echo/comment, or a pathspec argument) never disables scanning.

import { execFileSync } from "node:child_process";
import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { join, resolve } from "node:path";
import {
  blockMergeInvariant,
  MAIN_CONFIG_RELPATH,
  MINIMAX_INVARIANT_BUDGET_MS,
  SEGMENT_SPLIT_RE,
} from "./merge-invariants.ts";
import type {
  HandlerCtx,
  HandlerResult,
  HookConfig,
  HookInput,
} from "./types.ts";

// --- Defaults (mirror the `scm` block of .agents/oma-config.yaml) ---
// Used when the config is absent or sets no patterns.

const DEFAULT_FORBIDDEN_PATTERNS = [
  "*.env",
  "*.env.*",
  "credentials.json",
  "secrets.yaml",
  "*.pem",
  "*.key",
  ".env.local",
  "*.p12",
  "*.pfx",
  "id_rsa*",
  "id_ed25519*",
  ".npmrc",
  "service-account*.json",
  "*.keystore",
  "*.jks",
  "*.tfvars",
  "*.tfstate",
  "*.tfstate.*",
  ".netrc",
  ".pypirc",
];

const DEFAULT_ALLOWED_EXCEPTIONS = ["*.example", "*.sample", "*.template"];

/**
 * Varlock schemas describe variables and hold no values. Always allowed, so
 * projects whose config lists its own exceptions can commit them too.
 */
const SCHEMA_EXCEPTION = "*.env.schema";

const BYPASS_TOKEN = "OMA_SCM_ALLOW_SECRETS=1";

interface GuardConfig {
  forbidden: string[];
  exceptions: string[];
}

function stringList(value: unknown): string[] | null {
  if (!Array.isArray(value)) return null;
  const items = value.filter(
    (item): item is string => typeof item === "string" && item.length > 0,
  );
  return items.length > 0 ? items : null;
}

/** `scm.forbidden_patterns` from the config `oma hook run` loaded. */
export function loadGuardConfig(config?: HookConfig): GuardConfig {
  const scm = (config?.scm ?? {}) as Record<string, unknown>;
  return {
    forbidden: stringList(scm.forbidden_patterns) ?? DEFAULT_FORBIDDEN_PATTERNS,
    exceptions:
      stringList(scm.allowed_exceptions) ?? DEFAULT_ALLOWED_EXCEPTIONS,
  };
}

// --- Glob matching (basename semantics, like .gitignore basename patterns) ---

function globToRegExp(pattern: string): RegExp {
  const escaped = pattern
    .replace(/[.+^${}()|[\]\\]/g, "\\$&")
    .replace(/\*/g, "[^/]*")
    .replace(/\?/g, "[^/]");
  return new RegExp(`^${escaped}$`);
}

function basename(path: string): string {
  // Windows pathspecs use `\` separators; normalize so basename-exact
  // patterns (credentials.json, .npmrc, …) match `config\credentials.json`.
  const normalized = path.replace(/\\/g, "/");
  const trimmed = normalized.replace(/\/+$/, "");
  const idx = trimmed.lastIndexOf("/");
  return idx === -1 ? trimmed : trimmed.slice(idx + 1);
}

export function matchesForbidden(path: string, config: GuardConfig): boolean {
  const name = basename(path);
  if (!name) return false;
  if (
    [SCHEMA_EXCEPTION, ...config.exceptions].some((p) =>
      globToRegExp(p).test(name),
    )
  )
    return false;
  return config.forbidden.some((p) => globToRegExp(p).test(name));
}

// --- Command parsing ---

const ENV_PREFIX = String.raw`(?:[-\w]+=\S+\s+)*`;
const SHELL_WORD = String.raw`(?:"[^"]*"|'[^']*'|[^\s"'])+`;
/** `git` with its global options (`-C dir`, `-c k=v`, `--git-dir=…`), captured. */
const GIT = String.raw`git\s+((?:(?:-[cC]\s+|--(?:git-dir|work-tree|namespace)\s+)${SHELL_WORD}\s+|-(?![cC]\s)[-\w]+(?:=${SHELL_WORD})?\s+)*)`;
const GIT_ADD_RE = new RegExp(String.raw`\b${GIT}(?:add|stage)(?=\s|$)(.*)$`);
// Anchored at the segment start so `git log --grep commit` is not a commit.
const GIT_COMMIT_RE = new RegExp(
  String.raw`^${ENV_PREFIX}${GIT}commit(?=\s|$)(.*)$`,
);
const CD_RE = new RegExp(String.raw`^[({\s]*cd\s+(${SHELL_WORD})\s*$`);
// Bypass is granted only when the segment STARTS with an env-assignment chain
// containing the token, immediately followed by the `git` invocation.
// A token in an argument position (`echo OMA_SCM_ALLOW_SECRETS=1 git add …`),
// in another segment, or after the paths does not match this anchor.
const BYPASS_PREFIX_RE = new RegExp(
  String.raw`^${ENV_PREFIX}${BYPASS_TOKEN}\s+${ENV_PREFIX}git\s`,
);
/** Shell syntax this parser does not expand. */
const UNEXPANDED_RE = /[$`*?[{]/;

// A command can carry `git add .env` as text: a search for it, or a message
// about it. Only the two forms below are read as text, and only when nothing
// in the command makes the quoting hard to follow or runs text in a shell.

/** `git … -m "$(cat <<'EOF' … EOF)"`: a message, which no shell runs. */
const MESSAGE_HEREDOC_RE =
  /((?:^|[;|&\n][ \t]*)(?:git|gh)\s[^;|&\n]*?(?:\s-[a-zA-Z]*m|\s--message|\s--body)[ =])"\$\(cat\s+<<-?\s*'(\w+)'\n[\s\S]*?\n[ \t]*\2\n[ \t]*\)"/g;
const UNSURE_RE =
  /`|\$\(|\$'|<<|(?:^|[;|&\n(])\s*(?:(?:sudo|env|exec|nohup|time)\s+)*(?:\.\/|(?:\S*\/)?(?:(?:ba|z|da|k)?sh|source|\.|eval|xargs)(?=\s|$))/;
/** One command: quoted text and escaped characters stay inside it. */
const PLAIN_COMMAND_RE = /(?:\\.|"(?:\\.|[^"\\\n])*"|'[^'\n]*'|[^;|&\n"'\\])+/g;
/** A program whose quoted words are text, at the start of a command. */
const TEXT_PROGRAM_RE =
  /^[\s({]*(?:(?:if|then|else|do|!)\s+)*(?:[-\w]+=[^\s"']*\s+)*(?:grep|egrep|fgrep|rg|ag|echo|printf|git\s+(?:log|grep|show))(?=\s)/;
const ESCAPE_OR_QUOTED_RE = /(\\.)|"(?:\\.|[^"\\\n])*"|'[^'\n]*'/g;

/** The command without the text in it that only mentions a command. */
function withoutMentions(command: string): string {
  const rest = command.replace(MESSAGE_HEREDOC_RE, "$1''");
  if (UNSURE_RE.test(rest)) return rest;
  return rest.replace(PLAIN_COMMAND_RE, (part) =>
    TEXT_PROGRAM_RE.test(part)
      ? part.replace(ESCAPE_OR_QUOTED_RE, (_, escaped) => escaped ?? "''")
      : part,
  );
}

export interface StageSegment {
  /** Pathspecs as written, without options. */
  paths: string[];
  /** True only when the bypass token env-prefixes this very segment. */
  bypassed: boolean;
  /** Directory git runs in, or null when the command does not spell it out. */
  dir: string | null;
  /** `git ls-files` arguments that list what the segment would stage. */
  listArgs: string[];
}

function unquote(word: string): string {
  return word.replace(/^["']|["']$/g, "");
}

/** `path` resolved from `base`, or null when only the shell knows the result. */
function resolveDir(base: string | null, path: string): string | null {
  if (base === null || UNEXPANDED_RE.test(path)) return null;
  return resolve(base, path.replace(/^~(?=\/|$)/, homedir()));
}

/**
 * Parse every `git add` / `git stage` / `git commit -a` segment of a shell
 * command run in `cwd`. Naive quoting-aware-ish tokenizer: segments split on
 * shell control operators, redirections are dropped, options are not paths.
 */
export function extractStageSegments(
  command: string,
  cwd: string,
): StageSegment[] {
  const result: StageSegment[] = [];
  let shellDir: string | null = cwd;
  for (const raw of withoutMentions(command).split(SEGMENT_SPLIT_RE)) {
    const segment = raw.trim().replace(/^[({\s]+/, "");
    const cd = segment.match(CD_RE)?.[1];
    if (cd) {
      shellDir = resolveDir(shellDir, unquote(cd));
      continue;
    }
    const commit = segment.match(GIT_COMMIT_RE);
    const match = commit ?? segment.match(GIT_ADD_RE);
    if (!match) continue;
    const globals = match[1] ?? "";
    const rest = (match[2] ?? "")
      .replace(/\s[\d&]*>{1,2}\s*\S+/g, "")
      .replace(/[\s)]+$/, "");

    const options: string[] = [];
    const paths: string[] = [];
    let optionsEnded = false;
    for (const word of rest.match(/"[^"]*"|'[^']*'|\S+/g) ?? []) {
      // An unclosed quote starts text that continues past this segment.
      if (/^["'][^"']*$/.test(word)) break;
      const token = unquote(word);
      if (token === "--") optionsEnded = true;
      else if (!optionsEnded && token.startsWith("-")) options.push(token);
      else paths.push(token);
    }
    const has = (pattern: RegExp) => options.some((o) => pattern.test(o));
    if (commit && !has(/^(?:--all|-[einopqsvz]*a[a-zA-Z]*)$/)) continue;

    const trackedOnly = commit !== null || has(/^(?:--update|-[a-zA-Z]*u.*)$/);
    const whole = trackedOnly || has(/^(?:--all|-[a-zA-Z]*A.*)$/);
    const pathspecs =
      commit || (paths.length === 0 && whole)
        ? [":/"]
        : paths.filter((path) => !UNEXPANDED_RE.test(path));
    let dir = /--(?:git-dir|work-tree)/.test(globals) ? null : shellDir;
    for (const [, path] of globals.matchAll(
      new RegExp(String.raw`(?:^|\s)-C\s+(${SHELL_WORD})`, "g"),
    ))
      dir = resolveDir(dir, unquote(path ?? ""));

    result.push({
      paths: commit ? [] : paths,
      bypassed: BYPASS_PREFIX_RE.test(segment),
      dir: pathspecs.length > 0 ? dir : null,
      listArgs: [
        "-m",
        ...(trackedOnly ? [] : ["-o"]),
        ...(trackedOnly || has(/^(?:--force|-[a-zA-Z]*f.*)$/)
          ? []
          : ["--exclude-standard"]),
        "--",
        ...pathspecs,
      ],
    });
  }
  return result;
}

/**
 * New and changed files a segment would stage. Deletions are left out, so a
 * secret can always be removed. Fail-open: an error lists nothing.
 */
function filesToStage({ dir, listArgs }: StageSegment): string[] {
  if (dir === null) return [];
  try {
    return execFileSync("git", ["-C", dir, "ls-files", "-z", ...listArgs], {
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
      timeout: 2_000,
      windowsHide: true,
    })
      .split("\0")
      .filter((path) => path && existsSync(join(dir, path)));
  } catch {
    return [];
  }
}

// --- Commit while subagents run ---
//
// A pre-commit hook that stashes unstaged changes (hk, lint-staged, pre-commit)
// rewrites the working tree for the length of the commit. A subagent writing to
// the same tree in that window loses its edits when the stash is restored. The
// host's SubagentStart/SubagentStop events are recorded by open-subagents.ts
// (Claude Code, Codex, Copilot), so a commit made while one is open is refused.

const BUSY_BYPASS_TOKEN = "OMA_SCM_ALLOW_BUSY=1";
const BUSY_BYPASS_PREFIX_RE = new RegExp(
  `^(?:[-\\w]+=\\S+\\s+)*${BUSY_BYPASS_TOKEN}\\s`,
);
/** True when a segment of the command runs `git commit` without the bypass. */
export function hasGuardedGitCommit(command: string): boolean {
  return command.split(SEGMENT_SPLIT_RE).some((raw) => {
    const segment = raw.trim().replace(/^[({\s]+/, "");
    return GIT_COMMIT_RE.test(segment) && !BUSY_BYPASS_PREFIX_RE.test(segment);
  });
}

async function blockCommitWhileSubagentsRun(
  command: string,
  projectDir: string,
  { vendor, sid }: HandlerCtx,
): Promise<HandlerResult | null> {
  if (!hasGuardedGitCommit(command)) return null;
  try {
    // Loaded on demand: only a commit needs the open-subagent records.
    const { listOpenSubagents } = await import("./open-subagents.ts");
    const open = listOpenSubagents(projectDir, sid, Date.now(), vendor).map(
      (subagent) => subagent.agentType,
    );
    if (open.length === 0) return null;
    return {
      type: "block",
      reason:
        `[oma scm-guard] Blocked: ${open.length} subagent(s) are still running in this working tree (${open.join(", ")}). ` +
        `A pre-commit hook that stashes unstaged changes can discard the edits they are writing. ` +
        `Wait for them to finish or stop them, then commit. ` +
        `If the user confirms they are not editing this tree, ` +
        `re-run the commit segment prefixed with ${BUSY_BYPASS_TOKEN}.`,
    };
  } catch {
    return null; // fail-open: unreadable records never block a commit
  }
}

// ── Pure handler (canonical ABI) ─────────────────────────────

/**
 * Pure decision function — blocks `git add` of likely-secret files, and
 * `git commit` while a subagent of this session is still running.
 * Returns a `block` HandlerResult when a staged path matches
 * `forbidden_patterns` (minus `allowed_exceptions`) or a subagent is open,
 * else `null` (fail-open).
 */
export async function run(
  input: HookInput,
  ctx: HandlerCtx,
): Promise<HandlerResult | null> {
  if (input.kind !== "pre_tool") return null;

  const { toolName, toolInput } = input;
  // Config resolves at the project root, not the session's current directory.
  const projectDir = ctx.cwd || input.cwd;

  if (
    toolName !== "Bash" &&
    toolName !== "run_shell_command" &&
    toolName !== "Shell" &&
    toolName !== "execute_bash" &&
    toolName !== "run_command"
  )
    return null;

  const command = (toolInput.command ?? toolInput.CommandLine) as
    | string
    | undefined;
  if (!command) return null;
  if (!/\bgit\b/.test(command) && !/\bgh\s+(?:pr\s+merge|api)\b/.test(command))
    return null;

  const busy = await blockCommitWhileSubagentsRun(command, projectDir, ctx);
  if (busy) return busy;

  const invariant = await blockMergeInvariant(command, projectDir, ctx.config, {
    budgetMs:
      ctx.vendor === "minimax" ? MINIMAX_INVARIANT_BUDGET_MS : undefined,
  });
  if (invariant?.type === "block") return invariant;
  // Passed invariants report through the PreToolUse context channel, but the
  // secret-staging scan below still runs for the same command.
  const passed = invariant?.type === "context" ? invariant : null;

  // The bypass applies per segment: only the one env-prefixed by the token is
  // exempt; every other segment is still scanned.
  const segments = extractStageSegments(
    command,
    input.cwd || projectDir,
  ).filter((segment) => !segment.bypassed);
  if (segments.length === 0) return passed;

  const config = loadGuardConfig(ctx.config);
  const flagged = new Set(
    segments
      .flatMap((segment) => [
        // An exclude pathspec (`:!.env`) names a file that is left out.
        ...segment.paths.filter((path) => !/^:(?:[!^]|\(exclude)/.test(path)),
        ...filesToStage(segment),
      ])
      .filter((path) => matchesForbidden(path, config)),
  );
  if (flagged.size === 0) return passed;

  const names = [...flagged];
  return {
    type: "block",
    reason:
      `[oma scm-guard] Blocked: staging likely-secret file(s): ${names.slice(0, 10).join(", ")}` +
      `${names.length > 10 ? ` and ${names.length - 10} more` : ""} ` +
      `(matched forbidden_patterns in ${MAIN_CONFIG_RELPATH}). ` +
      `Surface this to the user; if they explicitly approve committing these files, ` +
      `re-run that git segment prefixed with ${BYPASS_TOKEN} ` +
      `(the bypass applies only to that segment). ` +
      `To leave a file out of a broad add, exclude it: git add <paths> ':!<file>'.`,
  };
}
