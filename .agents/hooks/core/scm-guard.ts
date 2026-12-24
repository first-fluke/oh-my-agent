// PreToolUse hook — Block staging of likely-secret files (oma-scm enforcement),
// and `git commit` while a subagent of the session is still running.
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

import { execFileSync, spawnSync } from "node:child_process";
import {
  appendFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join, resolve, win32 } from "node:path";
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

const MAIN_CONFIG_RELPATH = join(".agents", "oma-config.yaml");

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
function loadGuardConfig(config?: HookConfig): GuardConfig {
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

const SEGMENT_SPLIT_RE = /&&|\|\||;|\||\n/;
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

// ── Project-declared merge invariants ─────────────────────────────

export interface MergeInvariant {
  name?: string;
  command?: string;
  hkStage?: string;
  hkCommand?: string;
  baseBranches?: string[];
  /** Pathspecs written to the candidate worktree (default: derived). */
  candidatePaths?: string[];
  invalidReason?: string;
}

export interface ScmMergeSegment {
  kind: "git_merge" | "git_push" | "gh_pr_merge" | "gh_api_merge";
  head?: string;
  remote?: string;
  dstBranch?: string;
  pr?: string;
  repo?: string;
  force?: boolean;
  cwd?: string;
}

/** Parse top-level `scm.merge_invariants` entries from YAML without a dependency. */
export function extractMergeInvariants(content: string): MergeInvariant[] {
  const lines = content.split(/\r?\n/);
  const scmIndex = lines.findIndex((line) => /^scm:\s*(?:#.*)?$/.test(line));
  if (scmIndex === -1) return [];
  const keyIndex = lines.findIndex(
    (line, index) =>
      index > scmIndex && /^\s{2}merge_invariants:\s*(?:#.*)?$/.test(line),
  );
  if (keyIndex === -1) return [];

  const result: MergeInvariant[] = [];
  let current: MergeInvariant | undefined;
  for (let i = keyIndex + 1; i < lines.length; i++) {
    const line = lines[i] ?? "";
    if (/^\S/.test(line)) break;
    const item = line.match(/^\s{4}-\s+(.*)$/);
    if (item) {
      if (current) result.push(current);
      current = {};
      const itemValue = item[1] ?? "";
      const inlineName = itemValue.match(/^name:\s*["']?([^"']+)["']?\s*$/);
      if (inlineName?.[1]) current.name = inlineName[1] ?? "";
      continue;
    }
    if (!current) continue;
    const name = line.match(/^\s{6}name:\s*["']?([^"']+)["']?\s*$/);
    const command = line.match(/^\s{6}command:\s*["']([^"']+)["']\s*$/);
    const hkStage = line.match(
      /^\s{6}hk_stage:\s*["']?([^"'#]+)["']?\s*(?:#.*)?$/,
    );
    const hkCommand = line.match(/^\s{6}hk_command:\s*["']([^"']+)["']\s*$/);
    const unquotedCommand = line.match(/^\s{6}command:\s*(.+?)\s*$/);
    const basesInline = line.match(/^\s{6}base_branches:\s*\[(.*)\]\s*$/);
    const pathsInline = line.match(/^\s{6}candidate_paths:\s*\[(.*)\]\s*$/);
    // Block lists (`base_branches:` / `candidate_paths:` then `- item` lines).
    const blockKey = line.match(
      /^\s{6}(base_branches|candidate_paths):\s*(?:#.*)?$/,
    )?.[1];
    if (blockKey) {
      const values: string[] = [];
      while (i + 1 < lines.length) {
        const entry = (lines[i + 1] ?? "").match(
          /^\s{6,}-\s+["']?([^"'#]+?)["']?\s*(?:#.*)?$/,
        );
        if (!entry?.[1]) break;
        values.push(entry[1].trim());
        i++;
      }
      if (blockKey === "base_branches") current.baseBranches = values;
      else current.candidatePaths = values;
    }
    if (pathsInline) {
      current.candidatePaths = (pathsInline[1] ?? "")
        .split(",")
        .map((value) => value.trim().replace(/^["']|["']$/g, ""))
        .filter(Boolean);
    }
    if (name?.[1]) current.name = name[1] ?? "";
    if (command?.[1]) current.command = command[1] ?? "";
    if (hkStage?.[1]) current.hkStage = hkStage[1]?.trim();
    if (hkCommand?.[1]) current.hkCommand = hkCommand[1] ?? "";
    else if (unquotedCommand && !line.trimStart().startsWith("command:")) {
      // handled below
    }
    if (basesInline) {
      current.baseBranches = (basesInline[1] ?? "")
        .split(",")
        .map((value) => value.trim().replace(/^["']|["']$/g, ""))
        .filter(Boolean);
    }
  }
  if (current) result.push(current);

  // Command may be quoted or an unquoted scalar on the definition line.
  for (let i = keyIndex + 1; i < lines.length; i++) {
    const line = lines[i] ?? "";
    const command = line.match(
      /^\s{6}command:\s*(?:["']([^"']+)["']|(.+))\s*$/,
    );
    if (!command) continue;
    const index = result.findIndex((entry) => entry.command === undefined);
    if (index >= 0) {
      const value = command?.[1] ?? command?.[2] ?? "";
      const target = result[index];
      if (value && target) target.command = value.trim();
    }
  }
  return result.map((entry) => {
    let invalidReason: string | undefined;
    if (!entry.name) invalidReason = "merge invariant is missing name";
    else if (!entry.command && !entry.hkStage && !entry.hkCommand)
      invalidReason = `merge invariant "${entry.name}" requires command, hk_stage, or hk_command`;
    else if (!entry.baseBranches || entry.baseBranches.length === 0)
      invalidReason = `merge invariant "${entry.name}" is missing base_branches`;
    return { ...entry, invalidReason };
  });
}

export function loadMergeInvariants(
  projectDir: string,
  config?: HookConfig,
): MergeInvariant[] {
  if (config) {
    const scm = config.scm;
    if (scm && typeof scm === "object" && !Array.isArray(scm)) {
      const raw = (scm as Record<string, unknown>).merge_invariants;
      if (raw === undefined) return [];
      if (!Array.isArray(raw)) {
        return [{ invalidReason: "merge_invariants must be a list" }];
      }
      return raw.map((item) => {
        if (!item || typeof item !== "object" || Array.isArray(item)) {
          return { invalidReason: "merge invariant entry must be an object" };
        }
        const value = item as Record<string, unknown>;
        const name =
          typeof value.name === "string" && value.name.trim()
            ? value.name.trim()
            : undefined;
        const command =
          typeof value.command === "string" && value.command.trim()
            ? value.command.trim()
            : undefined;
        const hkStage =
          typeof value.hk_stage === "string" && value.hk_stage.trim()
            ? value.hk_stage.trim()
            : undefined;
        const hkCommand =
          typeof value.hk_command === "string" && value.hk_command.trim()
            ? value.hk_command.trim()
            : undefined;
        const rawBranches = value.base_branches;
        const baseBranches =
          Array.isArray(rawBranches) &&
          rawBranches.every(
            (branch): branch is string =>
              typeof branch === "string" && branch.trim().length > 0,
          )
            ? rawBranches.map((branch) => branch.trim())
            : undefined;
        const rawPaths = value.candidate_paths;
        const candidatePaths =
          Array.isArray(rawPaths) &&
          rawPaths.every(
            (path): path is string =>
              typeof path === "string" && path.trim().length > 0,
          )
            ? rawPaths.map((path) => path.trim())
            : undefined;
        let invalidReason: string | undefined;
        if (!name) invalidReason = "merge invariant is missing name";
        else if (!command && !hkStage && !hkCommand)
          invalidReason = `merge invariant "${name}" requires command, hk_stage, or hk_command`;
        else if (!baseBranches || baseBranches.length === 0)
          invalidReason = `merge invariant "${name}" is missing base_branches`;
        else if (rawPaths !== undefined && !candidatePaths)
          invalidReason = `merge invariant "${name}" candidate_paths must be a list of paths`;
        return {
          name,
          command,
          hkStage,
          hkCommand,
          baseBranches,
          candidatePaths,
          invalidReason,
        };
      });
    }
  }

  const configPath = join(projectDir, MAIN_CONFIG_RELPATH);
  if (existsSync(configPath)) {
    try {
      return extractMergeInvariants(readFileSync(configPath, "utf-8"));
    } catch {
      return [{ invalidReason: "merge invariants could not be read" }];
    }
  }
  return [];
}

export function extractScmMergeSegments(command: string): ScmMergeSegment[] {
  const result: ScmMergeSegment[] = [];
  for (const raw of command.split(SEGMENT_SPLIT_RE)) {
    let segment = raw.trim().replace(/^[({\s]+/, "");
    segment = segment
      .replace(
        /^(?:[A-Za-z_][A-Za-z0-9_]*=(?:[^ \t]+|"(?:[^"]*)"|'(?:[^']*)')\s+)*/,
        "",
      )
      .trim();
    if (/^env\b/.test(segment)) {
      segment = segment
        .replace(
          /^env\s+(?:(?:-[A-Za-z]+|--[\w-]+)\s+|[A-Za-z_][A-Za-z0-9_]*=\S+\s+)*/,
          "",
        )
        .trim();
    }

    let gitCwd: string | undefined;
    if (/^git\b/.test(segment)) {
      const gitGlobal = segment.match(
        /^git\s+(?:-C\s+("[^"]*"|'[^']*'|\S+)\s+|--git-dir=(\S+)\s+)/,
      );
      if (gitGlobal) {
        gitCwd = (gitGlobal[1] ?? gitGlobal[2])?.replace(/^["']|["']$/g, "");
        segment = segment.slice(gitGlobal[0].length).trim();
        segment = `git ${segment}`;
      }
    }

    const gitMerge = segment.match(/^(?:[-\w]+=\S+\s+)*git\s+merge\b(.*)$/);
    if (gitMerge) {
      const mergeArgs = gitMerge?.[1] ?? "";
      if (/(\s|^)--(?:abort|continue)(\s|$)/.test(mergeArgs)) continue;
      const tokens = mergeArgs.match(/"[^"]*"|'[^']*'|\S+/g) ?? [];
      const values: string[] = [];
      for (let i = 0; i < tokens.length; i++) {
        const token = (tokens[i] ?? "").replace(/^["']|["']$/g, "");
        if (token === "-m" || token === "--message") {
          i++;
          continue;
        }
        if (token === "-X" || token === "--strategy-option") {
          i++;
          continue;
        }
        if (token && !token.startsWith("-")) values.push(token);
      }
      if (values.length > 0)
        result.push({ kind: "git_merge", head: values[0], cwd: gitCwd });
      continue;
    }

    const gitPush = segment.match(/^(?:[-\w]+=\S+\s+)*git\s+push\b(.*)$/);
    if (gitPush) {
      const pushArgs = gitPush[1] ?? "";
      const tokens = pushArgs.match(/"[^"]*"|'[^']*'|\S+/g) ?? [];
      const values = tokens
        .map((token) => token.replace(/^["']|["']$/g, ""))
        .filter((token) => token && !token.startsWith("-"));
      const force = /(^|\s)(?:-f|--force|--force-with-lease)(\s|$)/.test(
        pushArgs,
      );
      const remote = values[0];
      const refspec = values[1];
      if (!remote) continue;
      const colon = refspec?.indexOf(":") ?? -1;
      const dstBranch = colon >= 0 ? refspec?.slice(colon + 1) : refspec;
      const head = colon >= 0 ? refspec?.slice(0, colon) : (refspec ?? "HEAD");
      result.push({
        kind: "git_push",
        remote,
        dstBranch,
        head,
        force,
        cwd: gitCwd,
      });
      continue;
    }

    if (/^(?:gh\s+pr\s+merge\b|gh\s+api\b)/.test(segment)) {
      if (/^gh\s+api\b/.test(segment)) {
        const graphql = /\bgraphql\b|query=|mutation|pullRequestMerge/.test(
          segment,
        );
        const path =
          segment.match(/repos\/[^/\s]+\/[^/\s]+\/pulls\/([^/\s]+)\/merge/) ??
          segment.match(/pulls\/([^/\s]+)\/merge/);
        if (graphql)
          result.push({ kind: "gh_api_merge", pr: "__unsupported__" });
        else if (path) {
          const repo = segment.match(/repos\/([^/\s]+\/[^/\s]+)\/pulls\//)?.[1];
          result.push({ kind: "gh_api_merge", pr: path[1], repo });
        }
        continue;
      }
      const pr = segment.match(/\bgh\s+pr\s+merge(?:\s+([^\s]+))?/)?.[1];
      const repo = segment.match(/(?:--repo|-R)\s+([^\s]+)/)?.[1];
      result.push({
        kind: "gh_pr_merge",
        pr: pr && !pr.startsWith("-") ? pr : undefined,
        repo,
      });
    }
  }
  return result;
}

function execGit(projectDir: string, args: string[], timeout = 10_000): string {
  return execFileSync("git", ["-C", projectDir, ...args], {
    encoding: "utf8",
    stdio: ["ignore", "pipe", "pipe"],
    timeout,
  }).trim();
}

export function getConfiguredDefaultBranch(
  projectDir: string,
  config?: HookConfig,
): string | null {
  const scm =
    config?.scm && typeof config.scm === "object" && !Array.isArray(config.scm)
      ? (config.scm as Record<string, unknown>)
      : undefined;
  if (typeof scm?.default_branch === "string" && scm.default_branch.trim())
    return scm.default_branch.trim();

  const configPath = join(projectDir, MAIN_CONFIG_RELPATH);
  if (existsSync(configPath)) {
    try {
      const content = readFileSync(configPath, "utf-8");
      const match = content.match(
        /^\s{2}default_branch:\s*["']?([^"'#\s]+)["']?\s*(?:#.*)?$/m,
      );
      if (match?.[1]) return match[1];
    } catch {
      // Continue to remote detection.
    }
  }
  try {
    const ref = execGit(projectDir, [
      "symbolic-ref",
      "--short",
      "refs/remotes/origin/HEAD",
    ]);
    return ref.replace(/^origin\//, "");
  } catch {
    // No configured/remote HEAD available.
  }
  return null;
}

// ── Merge-invariant budget ───────────────────────────────────────
//
// The registered PreToolUse hook timeout (26s or more; MiniMax: 10s) is the
// vendor's kill switch, and a hook the vendor kills is a non-blocking error:
// the merge would run unchecked. So the whole evaluation (PR lookup, fetch,
// candidate, invariant commands, cleanup) runs against its own deadline under
// that timeout, every git/gh/invariant call gets at most the time left, and
// running out blocks. Evaluation is synchronous on purpose: the dispatcher's
// per-handler timer cannot preempt it, so only this deadline applies.

/** Budget for one merge-invariant evaluation, under the 26s hook timeout. */
export const INVARIANT_BUDGET_MS = 20_000;

/** MiniMax stops every hook after 10s, startup included. */
export const MINIMAX_INVARIANT_BUDGET_MS = 6_000;

/**
 * Part of the budget the invariant command may not use, so the candidate
 * worktree and pinned refs can still be removed after it times out. Without
 * it a timed-out invariant left cleanup 1ms per git call, and the refs stayed.
 * On Windows it also covers stopping a timed-out invariant's processes.
 */
export const CLEANUP_RESERVE_MS = 3_000;

/**
 * Share of the time left that stopping a timed-out invariant may use. On a
 * slow Windows machine it took the whole reserve, and removing the candidate
 * then got 1ms per git call.
 */
const STOP_SHARE = 2 / 3;

export interface InvariantDeadline {
  budgetMs: number;
  /** Milliseconds left, never below zero. */
  remaining: () => number;
  /** Timeout for one call: its own cap, never past the deadline (min 1ms). */
  timeout: (cap?: number) => number;
  /** Milliseconds left before the cleanup reserve, never below zero. */
  workRemaining: () => number;
  /** Like `timeout`, but leaves the cleanup reserve untouched (min 1ms). */
  workTimeout: (cap?: number) => number;
  /** Close the current step: record the time since the previous lap. */
  lap: (step: string) => void;
  /** Closed steps in order, in milliseconds (for the invariant log). */
  steps: () => Record<string, number>;
  /** Closed steps as "pr lookup 1.9s, fetch 2.6s, …" (for block reasons). */
  summary: () => string;
}

export function createInvariantDeadline(
  budgetMs = INVARIANT_BUDGET_MS,
  now: () => number = Date.now,
): InvariantDeadline {
  const startedAt = now();
  const endsAt = startedAt + budgetMs;
  const remaining = () => Math.max(0, endsAt - now());
  const reserve = Math.min(CLEANUP_RESERVE_MS, budgetMs / 4);
  const workRemaining = () => Math.max(0, remaining() - reserve);
  const laps: Array<[string, number]> = [];
  let lapStart = startedAt;
  return {
    budgetMs,
    remaining,
    workRemaining,
    timeout: (cap) =>
      Math.max(1, Math.min(cap ?? Number.POSITIVE_INFINITY, remaining())),
    workTimeout: (cap) =>
      Math.max(1, Math.min(cap ?? Number.POSITIVE_INFINITY, workRemaining())),
    lap: (step) => {
      const at = now();
      const existing = laps.find(([name]) => name === step);
      if (existing) existing[1] += at - lapStart;
      else laps.push([step, at - lapStart]);
      lapStart = at;
    },
    steps: () => Object.fromEntries(laps),
    summary: () =>
      laps.map(([name, ms]) => `${name} ${(ms / 1000).toFixed(1)}s`).join(", "),
  };
}

function budgetExhaustedReason(
  deadline: InvariantDeadline,
  step: string,
): string {
  const spent = deadline.summary();
  return (
    `[oma scm-guard] Blocked: the declared SCM merge invariant ran out of its ` +
    `${Math.round(deadline.budgetMs / 1000)}s budget before ${step}` +
    (spent ? ` (${spent})` : "") +
    ". The budget stays under the registered hook timeout so a slow check " +
    "blocks instead of being killed and waived. Run the invariant command " +
    "manually before merging, or retry when git/gh are responsive."
  );
}

/** A spawnSync/execFileSync failure caused by its `timeout` option. */
function isTimeout(error: unknown, signal?: string | null): boolean {
  const code = (error as { code?: string } | undefined)?.code;
  return code === "ETIMEDOUT" || (Boolean(error) && signal === "SIGTERM");
}

/** stderr (else the message) of a failed execFileSync, trimmed and capped. */
function execFailureDetail(error: unknown): string {
  const stderr = (error as { stderr?: unknown } | undefined)?.stderr;
  const text =
    typeof stderr === "string"
      ? stderr.trim()
      : Buffer.isBuffer(stderr)
        ? stderr.toString("utf8").trim()
        : "";
  const detail =
    text || (error instanceof Error ? error.message : String(error));
  return detail.length > 500 ? `…${detail.slice(-500)}` : detail;
}

// ── Candidate merge result ───────────────────────────────────────
//
// The proposed merge result is built without a checkout: `git merge-tree
// --write-tree` computes the merged tree from objects alone (a conflict is a
// construction failure, so it blocks). The invariant then runs in a
// `--no-checkout` linked worktree whose HEAD is the base commit and whose
// index is the merged tree, with only the paths the invariant needs written
// to disk. A full Windows checkout of a large tree took ~28s and ~12s to
// remove, past the hook timeout; a few files take well under a second.
//
// Candidate-tree contract for invariant commands (cwd = candidate worktree):
//  - OMA_SCM_CANDIDATE_TREE  merged tree object id (`git ls-tree -r`,
//    `git show $OMA_SCM_CANDIDATE_TREE:<path>`, `git diff
//    $OMA_SCM_MERGE_BASE $OMA_SCM_CANDIDATE_TREE`).
//  - The index holds the whole merged tree (`git ls-files`, `git show :<path>`).
//  - On disk: only `candidate_paths` (default: the directory of every
//    repository file the command names, else the whole tree).
//  - OMA_SCM_CANDIDATE_PATHS lists those pathspecs, one per line.
//  - OMA_SCM_MERGE_BASE / OMA_SCM_MERGE_HEAD are the pinned commits. A check
//    should read these rather than fetch and merge again: fetching twice
//    spends the budget twice and may check a different snapshot.

interface CandidateContext {
  cwd: string;
  env: Record<string, string>;
  baseSha: string;
  headSha: string;
  tree: string;
  /** Remove the candidate. Returns why it could not, else null. Never throws. */
  cleanup: () => string | null;
}

const TEMP_PR_REFS = [
  "refs/oma/scm-invariant/base",
  "refs/oma/scm-invariant/head",
];

/** `core.longpaths` lets deep paths check out under %TEMP% on Windows. */
function candidateGitPrefix(): string[] {
  return process.platform === "win32" ? ["-c", "core.longpaths=true"] : [];
}

/**
 * Remove the candidate worktree (and the pinned PR refs when asked). Never
 * throws: it reports what is left over so the caller can block on it.
 */
function removeCandidate(
  projectDir: string,
  cwd: string,
  deleteRefs: boolean,
  deadline: InvariantDeadline,
): string | null {
  const problems: string[] = [];
  let removed = false;
  try {
    execFileSync(
      "git",
      [
        ...candidateGitPrefix(),
        "-C",
        projectDir,
        "worktree",
        "remove",
        "--force",
        cwd,
      ],
      { stdio: "ignore", timeout: deadline.timeout(10_000), windowsHide: true },
    );
    removed = true;
  } catch {
    // Fall back to deleting the directory, then let git drop the entry.
  }
  if (!removed) {
    try {
      rmSync(cwd, { recursive: true, force: true, maxRetries: 3 });
    } catch {
      // Checked below.
    }
    try {
      execFileSync("git", ["-C", projectDir, "worktree", "prune"], {
        stdio: "ignore",
        timeout: deadline.timeout(10_000),
        windowsHide: true,
      });
    } catch {
      // Checked below through the directory; stale metadata alone is harmless.
    }
  }
  if (existsSync(cwd))
    problems.push(
      `temporary candidate worktree ${cwd} could not be removed (remove it with ` +
        `\`git worktree remove --force "${cwd}"\`, or delete it and run \`git worktree prune\`)`,
    );
  const refs = deleteRefs ? deleteTempPrRefs(projectDir, deadline) : null;
  if (refs) problems.push(refs);
  return problems.length > 0 ? problems.join("; ") : null;
}

/**
 * Delete the pinned PR refs in one `git update-ref --stdin` transaction (one
 * git start instead of one per ref; a missing ref is not an error). Returns
 * what could not be deleted, else null.
 */
function deleteTempPrRefs(
  projectDir: string,
  deadline: InvariantDeadline,
): string | null {
  try {
    execFileSync("git", ["-C", projectDir, "update-ref", "--stdin"], {
      input: TEMP_PR_REFS.map((ref) => `delete ${ref}\n`).join(""),
      stdio: ["pipe", "ignore", "ignore"],
      timeout: deadline.timeout(10_000),
      windowsHide: true,
    });
    return null;
  } catch {
    return TEMP_PR_REFS.map(
      (ref) =>
        `temporary ref ${ref} could not be deleted (\`git update-ref -d ${ref}\`)`,
    ).join("; ");
  }
}

/** The merged tree of base+head (a conflict is an error), or head's tree. */
function candidateTree(
  projectDir: string,
  baseSha: string,
  headSha: string,
  mergeHead: boolean,
  deadline: InvariantDeadline,
): { tree: string } | { error: string } {
  const args = mergeHead
    ? ["merge-tree", "--write-tree", "--no-messages", baseSha, headSha]
    : ["rev-parse", "--verify", `${headSha}^{tree}`];
  const timeout = deadline.workTimeout(15_000);
  const result = spawnSync("git", ["-C", projectDir, ...args], {
    encoding: "utf8",
    stdio: ["ignore", "pipe", "pipe"],
    timeout,
    windowsHide: true,
  });
  const label = mergeHead ? "git merge-tree --write-tree" : "git rev-parse";
  if (result.error)
    return {
      error: isTimeout(result.error, result.signal)
        ? `${label} timed out after ${Math.round(timeout / 1000)}s`
        : `${label} could not run: ${result.error.message}`,
    };
  const tree = String(result.stdout ?? "")
    .split(/\r?\n/)[0]
    ?.trim();
  if (mergeHead && result.status === 1)
    return {
      error:
        "the proposed merge has conflicts (git merge-tree); resolve them on the head branch, then retry",
    };
  if (result.status !== 0 || !tree || !/^[0-9a-f]{7,64}$/i.test(tree)) {
    const stderr = String(result.stderr ?? "").trim();
    return {
      error:
        `${label} failed (${stderr || `exit ${result.status ?? "unknown"}`})` +
        (mergeHead ? "; Git 2.38 or later is required" : ""),
    };
  }
  return { tree };
}

/** Command tokens that may name a repository file (scripts, relative paths). */
function pathLikeTokens(command: string): string[] {
  const tokens = command.match(/"[^"]*"|'[^']*'|\S+/g) ?? [];
  const result = new Set<string>();
  for (const raw of tokens) {
    const token = raw
      .replace(/^["']|["']$/g, "")
      .replace(/\\/g, "/")
      .replace(/^\.\//, "");
    if (!token || token.startsWith("-") || /[=$<>|&;*?]/.test(token)) continue;
    if (
      token.startsWith("/") ||
      /^[A-Za-z]:/.test(token) ||
      token.includes("..")
    )
      continue;
    if (
      token.includes("/") ||
      /\.(?:sh|bash|py|ts|mts|js|mjs|cjs|rb|pl)$/i.test(token)
    )
      result.add(token.replace(/\/+$/, ""));
  }
  return [...result];
}

/**
 * Pathspecs to write to disk for the given invariants: declared
 * `candidate_paths`; for a `command`, the directory of every repository file
 * it names (a root-level file by itself); otherwise — hk steps, or a command
 * naming no repository file — the whole tree (`.`).
 */
export function candidatePathspecs(
  projectDir: string,
  tree: string,
  invariants: MergeInvariant[],
  context: Record<string, string>,
  deadline: InvariantDeadline,
): string[] {
  const specs = new Set<string>();
  for (const invariant of invariants) {
    if (invariant.candidatePaths && invariant.candidatePaths.length > 0) {
      for (const path of invariant.candidatePaths) specs.add(path);
      continue;
    }
    const command = invariant.hkStage
      ? undefined
      : (invariant.hkCommand ?? invariant.command);
    if (!command || invariant.hkCommand) {
      specs.add(".");
      continue;
    }
    const tokens = pathLikeTokens(expandInvariantCommand(command, context));
    let listed: string[] = [];
    if (tokens.length > 0) {
      try {
        listed = execFileSync(
          "git",
          [
            "-C",
            projectDir,
            "ls-tree",
            "-r",
            "--name-only",
            tree,
            "--",
            ...tokens,
          ],
          {
            encoding: "utf8",
            stdio: ["ignore", "pipe", "ignore"],
            timeout: deadline.workTimeout(10_000),
            windowsHide: true,
          },
        )
          .split(/\r?\n/)
          .filter(Boolean);
      } catch {
        listed = [];
      }
    }
    let found = false;
    for (const token of tokens) {
      if (listed.includes(token)) {
        const slash = token.lastIndexOf("/");
        specs.add(slash > 0 ? token.slice(0, slash) : token);
        found = true;
      } else if (listed.some((path) => path.startsWith(`${token}/`))) {
        specs.add(token);
        found = true;
      }
    }
    if (!found) specs.add(".");
  }
  return specs.has(".") ? ["."] : [...specs].sort();
}

function tempCandidate(
  projectDir: string,
  baseSha: string,
  headSha: string,
  env: Record<string, string>,
  mergeHead: boolean,
  options: {
    invariants: MergeInvariant[];
    deadline: InvariantDeadline;
    deleteRefs?: boolean;
  },
): CandidateContext | { error: string } {
  const { deadline } = options;
  const deleteRefs = options.deleteRefs ?? false;
  // Failures before the worktree exists still drop the pinned PR refs.
  const early = (error: string): { error: string } => {
    const refs = deleteRefs ? deleteTempPrRefs(projectDir, deadline) : null;
    return { error: refs ? `${error}; cleanup also failed: ${refs}` : error };
  };
  const built = candidateTree(
    projectDir,
    baseSha,
    headSha,
    mergeHead,
    deadline,
  );
  deadline.lap("merge-tree");
  if ("error" in built) return early(built.error);
  const { tree } = built;

  let cwd: string;
  try {
    cwd = mkdtempSync(join(tmpdir(), "oma-scm-invariant-"));
  } catch (err) {
    return early(
      `could not create the temporary candidate directory: ${execFailureDetail(err)}`,
    );
  }
  const fail = (error: string): { error: string } => {
    const leftover = removeCandidate(projectDir, cwd, deleteRefs, deadline);
    return {
      error: leftover ? `${error}; cleanup also failed: ${leftover}` : error,
    };
  };

  const pathspecs = candidatePathspecs(
    projectDir,
    tree,
    options.invariants,
    env,
    deadline,
  );
  const prefix = candidateGitPrefix();
  const steps: Array<[string, string[]]> = [
    [
      "git worktree add --no-checkout",
      [
        ...prefix,
        "-C",
        projectDir,
        "worktree",
        "add",
        "--no-checkout",
        "--detach",
        cwd,
        baseSha,
      ],
    ],
    ["git read-tree", [...prefix, "-C", cwd, "read-tree", tree]],
    [
      `git checkout of ${pathspecs.join(", ")}`,
      [...prefix, "-C", cwd, "checkout", tree, "--", ...pathspecs],
    ],
  ];
  // Step times so far, for a block reason that names where the budget went.
  const spent = (): string => {
    deadline.lap("candidate");
    return ` (${deadline.summary()})`;
  };
  for (const [label, args] of steps) {
    if (deadline.workRemaining() <= 0)
      return fail(`the evaluation budget ran out before ${label}${spent()}`);
    const timeout = deadline.workTimeout(15_000);
    try {
      execFileSync("git", args, {
        encoding: "utf8",
        stdio: ["ignore", "ignore", "pipe"],
        timeout,
        windowsHide: true,
      });
    } catch (err) {
      const signal = (err as { signal?: string } | undefined)?.signal;
      return fail(
        isTimeout(err, signal)
          ? `${label} timed out after ${(timeout / 1000).toFixed(1)}s${spent()}`
          : `${label} failed: ${execFailureDetail(err)}`,
      );
    }
  }
  deadline.lap("candidate");

  return {
    cwd,
    env: {
      ...env,
      OMA_SCM_CANDIDATE_TREE: tree,
      OMA_SCM_CANDIDATE_PATHS: pathspecs.join("\n"),
    },
    baseSha,
    headSha,
    tree,
    cleanup: () => removeCandidate(projectDir, cwd, deleteRefs, deadline),
  };
}

function resolveCommit(projectDir: string, ref: string): string | null {
  try {
    return execGit(projectDir, ["rev-parse", "--verify", `${ref}^{commit}`]);
  } catch {
    return null;
  }
}

interface PrContext {
  base: string;
  head: string;
  baseSha: string;
  headSha: string;
  number?: string;
  url?: string;
}

function getPrContext(
  projectDir: string,
  pr: string | undefined,
  repo: string | undefined,
  deadline: InvariantDeadline,
): PrContext | null {
  const args = ["pr", "view"];
  if (pr && !pr.startsWith("-") && pr !== "__unsupported__") args.push(pr);
  args.push(
    "--json",
    "baseRefName,headRefName,baseRefOid,headRefOid,number,url",
  );
  if (repo) args.push("--repo", repo);
  try {
    const data = JSON.parse(
      execFileSync("gh", args, {
        cwd: projectDir,
        encoding: "utf8",
        stdio: ["ignore", "pipe", "pipe"],
        timeout: deadline.workTimeout(15_000),
        windowsHide: true,
      }),
    ) as Record<string, unknown>;
    if (
      typeof data.baseRefName !== "string" ||
      typeof data.headRefName !== "string" ||
      typeof data.baseRefOid !== "string" ||
      typeof data.headRefOid !== "string"
    )
      return null;
    return {
      base: data.baseRefName,
      head: data.headRefName,
      baseSha: data.baseRefOid,
      headSha: data.headRefOid,
      number: typeof data.number === "number" ? String(data.number) : undefined,
      url: typeof data.url === "string" ? data.url : undefined,
    };
  } catch {
    return null;
  }
}

const OBJECT_ID = /^(?:[0-9a-f]{40}|[0-9a-f]{64})$/i;

/**
 * gh's base/head OIDs when both are already commits in the local object
 * store: the same PR state a fetch would pin, without the network round trip
 * (about 2.6s for a large repository on Windows). One git start checks both.
 */
function localPrCommits(
  projectDir: string,
  pr: PrContext,
  deadline: InvariantDeadline,
): { baseSha: string; headSha: string } | null {
  if (!OBJECT_ID.test(pr.baseSha) || !OBJECT_ID.test(pr.headSha)) return null;
  try {
    const [base, head] = execFileSync(
      "git",
      [
        "-C",
        projectDir,
        "rev-parse",
        `${pr.baseSha}^{commit}`,
        `${pr.headSha}^{commit}`,
      ],
      {
        encoding: "utf8",
        stdio: ["ignore", "pipe", "ignore"],
        timeout: deadline.workTimeout(10_000),
        windowsHide: true,
      },
    )
      .trim()
      .split(/\r?\n/)
      .map((line) => line.trim().toLowerCase());
    if (base !== pr.baseSha.toLowerCase() || head !== pr.headSha.toLowerCase())
      return null;
    return { baseSha: base, headSha: head };
  } catch {
    return null; // Not local (or git failed): fetch them.
  }
}

/**
 * Pin the PR's base/head commits for the candidate. When gh's OIDs are local
 * commits they are used as they are (`pinnedRefs: false`, nothing to delete);
 * otherwise base and head are fetched into the temporary pinned refs.
 * `fetched` says whether a fetch ran, so only then are the refs deleted.
 */
function ensurePinnedPrObjects(
  projectDir: string,
  pr: PrContext,
  deadline: InvariantDeadline,
): (PrContext & { pinnedRefs: boolean }) | { failed: true; fetched: boolean } {
  const baseRef = pr.number
    ? `refs/heads/${pr.base.replace(/^refs\/heads\//, "")}`
    : null;
  const headRef = pr.number ? `refs/pull/${pr.number}/head` : null;
  if (!baseRef || !headRef || deadline.workRemaining() <= 0)
    return { failed: true, fetched: false };
  const local = localPrCommits(projectDir, pr, deadline);
  if (local) return { ...pr, ...local, pinnedRefs: false };
  const tempBase = "refs/oma/scm-invariant/base";
  const tempHead = "refs/oma/scm-invariant/head";
  try {
    execGit(
      projectDir,
      [
        "fetch",
        "--no-tags",
        "--force",
        "origin",
        `+${baseRef}:${tempBase}`,
        `+${headRef}:${tempHead}`,
      ],
      deadline.workTimeout(15_000),
    );
  } catch {
    return { failed: true, fetched: true };
  }
  const baseSha = resolveCommit(projectDir, tempBase);
  const headSha = resolveCommit(projectDir, tempHead);
  if (!baseSha || !headSha) return { failed: true, fetched: true };
  return { ...pr, baseSha, headSha, pinnedRefs: true };
}

function invariantApplies(
  invariant: MergeInvariant,
  base: string,
): string | null {
  if (invariant.invalidReason) return invariant.invalidReason;
  if (
    !invariant.baseBranches?.some((branch) => branch === "*" || branch === base)
  )
    return "__not_applicable__";
  return invariant.name &&
    (invariant.command || invariant.hkStage || invariant.hkCommand)
    ? null
    : "merge invariant is incomplete";
}

export function expandInvariantCommand(
  command: string,
  context: Record<string, string>,
): string {
  const pr =
    context.OMA_SCM_PR_NUMBER?.trim() || context.OMA_SCM_PR?.trim() || "";
  const source =
    context.OMA_SCM_PUSH_SRC?.trim() ||
    context.OMA_SCM_MERGE_HEAD_REF?.trim() ||
    "";
  const target = pr || source;
  return command
    .replace(/<PR number or branch>/gi, target)
    .replace(/<PR_NUMBER_OR_BRANCH>/gi, target)
    .replace(/\{\{\s*pr_number\s*\}\}/gi, pr)
    .replace(/\{\s*pr_number\s*\}/gi, pr)
    .replace(/\{\{\s*pr\s*\}\}/gi, pr)
    .replace(/\{\{\s*source_branch\s*\}\}/gi, source)
    .replace(/\{\{\s*branch\s*\}\}/gi, source)
    .replace(/\{\s*source_branch\s*\}/gi, source)
    .replace(/\{\s*branch\s*\}/gi, source);
}

// ── Invariant command shell ──────────────────────────────────────
//
// `command` / `hk_command` invariants are POSIX shell (Dahaejo's is
// `bash scripts/pre-merge-check.sh <PR number or branch>`). On macOS/Linux
// they run through `/bin/sh` as before. On Windows `shell: true` means
// cmd.exe, which neither parses POSIX syntax nor reliably finds Git Bash, and
// a bare `bash` there can even be the WSL launcher. So on Windows the expanded
// command runs as `<Git Bash>/bash.exe -c <command>`, and when no Git Bash can
// be found the merge is blocked with a diagnostic instead of guessing.

/** Environment variable naming Git Bash's bash.exe (checked first). */
export const GIT_BASH_ENV = "OMA_GIT_BASH";
/** oma-config.yaml setting naming Git Bash's bash.exe (after the env var). */
export const GIT_BASH_SETTING = "scm.git_bash";

export interface GitBashLookup {
  env?: Record<string, string | undefined>;
  /** Value of `scm.git_bash` from oma-config, when set. */
  configured?: string;
  exists?: (path: string) => boolean;
  /** Raw `where.exe bash` output; defaults to running where.exe. */
  where?: () => string;
}

export interface GitBashResolution {
  bash: string | null;
  /** Every location consulted, in order, for the not-found diagnostic. */
  searched: string[];
}

/** WSL's bash.exe (System32 / App Execution Alias) runs Linux, not Git Bash. */
function isWslBashLauncher(path: string): boolean {
  return (
    /[\\/](?:system32|sysnative|syswow64)[\\/]bash\.exe$/i.test(path) ||
    /[\\/]WindowsApps[\\/]/i.test(path)
  );
}

/**
 * Git for Windows ships two bash.exe: `Git\bin\bash.exe` sets up PATH
 * (`/mingw64/bin`, `/usr/bin`) before starting the shell, while
 * `Git\usr\bin\bash.exe` runs with the caller's PATH, where git/sed/cat are
 * missing under a GUI agent's minimal PATH. Prefer the launcher when present.
 */
function preferGitBinLauncher(
  path: string,
  exists: (path: string) => boolean,
): string {
  const match = path.match(/^(.*)[\\/]usr[\\/]bin[\\/]bash\.exe$/i);
  if (match?.[1]) {
    const launcher = win32.join(match[1], "bin", "bash.exe");
    if (exists(launcher)) return launcher;
  }
  return path;
}

/**
 * Windows environment names are case-insensitive, but a copied env object is
 * not: spawned from Git Bash, `ProgramFiles` arrives as `PROGRAMFILES`.
 */
function envValue(
  env: Record<string, string | undefined>,
  name: string,
): string | undefined {
  if (env[name] !== undefined) return env[name] || undefined;
  const lower = name.toLowerCase();
  for (const [key, value] of Object.entries(env)) {
    if (key.toLowerCase() === lower) return value || undefined;
  }
  return undefined;
}

/** Known Git for Windows install locations, most common first. */
export function gitBashInstallCandidates(
  env: Record<string, string | undefined>,
): string[] {
  const localAppData = envValue(env, "LOCALAPPDATA");
  const userProfile = envValue(env, "USERPROFILE");
  const roots = [
    envValue(env, "ProgramFiles") || "C:\\Program Files",
    envValue(env, "ProgramW6432"),
    envValue(env, "ProgramFiles(x86)"),
    localAppData ? win32.join(localAppData, "Programs") : undefined,
  ];
  const result: string[] = [];
  for (const root of roots) {
    if (!root) continue;
    result.push(win32.join(root, "Git", "bin", "bash.exe"));
    result.push(win32.join(root, "Git", "usr", "bin", "bash.exe"));
  }
  const scoop =
    envValue(env, "SCOOP") ||
    (userProfile ? win32.join(userProfile, "scoop") : undefined);
  if (scoop)
    result.push(win32.join(scoop, "apps", "git", "current", "bin", "bash.exe"));
  const seen = new Set<string>();
  return result.filter((path) => {
    const key = path.toLowerCase();
    if (seen.has(key)) return false;
    seen.add(key);
    return true;
  });
}

/**
 * Resolve Git Bash on Windows: `OMA_GIT_BASH`, then `scm.git_bash`, then
 * `where.exe bash` (skipping the WSL launcher), then the known Git for
 * Windows install locations. A configured path that does not exist is
 * reported in `searched` and resolution continues.
 */
export function resolveGitBash(lookup: GitBashLookup = {}): GitBashResolution {
  const env = lookup.env ?? process.env;
  const exists = lookup.exists ?? existsSync;
  const searched: string[] = [];

  const explicit: Array<[string, string | undefined]> = [
    [`${GIT_BASH_ENV} environment variable`, envValue(env, GIT_BASH_ENV)],
    [`${GIT_BASH_SETTING} setting`, lookup.configured],
  ];
  for (const [label, value] of explicit) {
    const path = value?.trim().replace(/^["']|["']$/g, "");
    if (!path) continue;
    searched.push(`${path} (${label})`);
    if (exists(path)) return { bash: path, searched };
  }

  searched.push("where.exe bash");
  let output = "";
  try {
    output = lookup.where
      ? lookup.where()
      : execFileSync("where.exe", ["bash"], {
          encoding: "utf8",
          stdio: ["ignore", "pipe", "ignore"],
          timeout: 5_000,
          windowsHide: true,
        });
  } catch {
    // where.exe exits 1 when nothing matches; fall through to known paths.
  }
  for (const line of output.split(/\r?\n/)) {
    const path = line.trim();
    if (!path || isWslBashLauncher(path) || !exists(path)) continue;
    return { bash: preferGitBinLauncher(path, exists), searched };
  }

  for (const path of gitBashInstallCandidates(env)) {
    searched.push(path);
    if (exists(path))
      return { bash: preferGitBinLauncher(path, exists), searched };
  }
  return { bash: null, searched };
}

/** Block reason when a Windows invariant command has no Git Bash to run in. */
export function gitBashNotFoundReason(
  invariantName: string | undefined,
  searched: string[],
): string {
  return (
    `[oma scm-guard] Blocked: SCM merge invariant "${invariantName ?? "unnamed"}" ` +
    "could not run: invariant command bash not found. " +
    `Searched: ${searched.join("; ")}. ` +
    "Install Git for Windows, or set the full path of Git Bash's bash.exe " +
    `(e.g. C:\\Program Files\\Git\\bin\\bash.exe) in the ${GIT_BASH_ENV} ` +
    `environment variable or the ${GIT_BASH_SETTING} setting in ` +
    `${MAIN_CONFIG_RELPATH.replaceAll("\\", "/")}, then retry. ` +
    "The merge stays blocked until the invariant runs."
  );
}

/** Read `scm.git_bash` from the parsed config, else from oma-config.yaml. */
export function loadGitBashSetting(
  projectDir: string,
  config?: HookConfig,
): string | undefined {
  const scm = config?.scm;
  if (scm && typeof scm === "object" && !Array.isArray(scm)) {
    const value = (scm as Record<string, unknown>).git_bash;
    return typeof value === "string" && value.trim() ? value.trim() : undefined;
  }
  const configPath = join(projectDir, MAIN_CONFIG_RELPATH);
  if (!existsSync(configPath)) return undefined;
  try {
    const lines = readFileSync(configPath, "utf-8").split(/\r?\n/);
    const scmIndex = lines.findIndex((line) => /^scm:\s*(?:#.*)?$/.test(line));
    if (scmIndex === -1) return undefined;
    for (let i = scmIndex + 1; i < lines.length; i++) {
      const line = lines[i] ?? "";
      if (/^\S/.test(line)) break;
      const match = line.match(
        /^\s{2}git_bash:\s*(?:"([^"]+)"|'([^']+)'|([^#\s][^#]*?))\s*(?:#.*)?$/,
      );
      if (!match) continue;
      // Double-quoted YAML escapes backslashes: "C:\\Git\\bin\\bash.exe".
      const value = match[1]?.replaceAll("\\\\", "\\") ?? match[2] ?? match[3];
      return value?.trim() || undefined;
    }
  } catch {
    // Unreadable config: resolution continues with where.exe and known paths.
  }
  return undefined;
}

type InvariantShellResult =
  { checked: ReturnType<typeof spawnSync> } | { blocked: string };

/**
 * Run an expanded invariant command in the candidate worktree: `/bin/sh` via
 * `shell: true` on POSIX (unchanged), Git Bash `-c` on Windows.
 */
export function runInvariantShellCommand(
  command: string,
  options: {
    cwd: string;
    env: Record<string, string | undefined>;
    invariantName?: string;
    platform?: NodeJS.Platform;
    gitBash?: () => GitBashResolution;
    /** Default 30s; merge invariants pass what is left of their budget. */
    timeoutMs?: number;
    /** Windows: time allowed (asked after a timeout) to stop what is left. */
    orphanKillTimeout?: () => number;
  },
): InvariantShellResult {
  const spawnOptions = {
    cwd: options.cwd,
    env: options.env,
    encoding: "utf8" as const,
    stdio: ["ignore", "pipe", "pipe"] as ["ignore", "pipe", "pipe"],
    timeout: options.timeoutMs ?? 30_000,
  };
  if ((options.platform ?? process.platform) !== "win32") {
    // Own process group, so a timeout stops what the shell started too.
    const checked = spawnSync(command, {
      ...spawnOptions,
      shell: true,
      ...POSIX_GROUP,
    });
    killTimedOutGroup(checked);
    return { checked };
  }
  const resolved = options.gitBash
    ? options.gitBash()
    : resolveGitBash({ env: options.env });
  if (!resolved.bash)
    return {
      blocked: gitBashNotFoundReason(options.invariantName, resolved.searched),
    };
  // The shell reports its process group first: after a timeout nothing else
  // leads to the processes it started (see killGitBashGroup).
  const checked = spawnSync(
    resolved.bash,
    ["-c", `echo "${SHELL_GROUP_MARK}$$" >&2; ${command}`],
    { ...spawnOptions, windowsHide: true },
  );
  const group = takeShellGroup(checked);
  if (isTimeout(checked.error, checked.signal)) {
    const timeoutMs = options.orphanKillTimeout?.() ?? 5_000;
    if (group) killGitBashGroup(resolved.bash, group, options.env, timeoutMs);
    else if (checked.pid) killOrphanedGitBash(checked.pid, timeoutMs);
  }
  return { checked };
}

/**
 * POSIX: start an invariant as the leader of its own process group
 * (`detached`, i.e. setsid). spawnSync's timeout signals only the leader, and
 * `/bin/sh -c "a; b"` does not exec `a`, so a timed-out check's children
 * (a Python checker, `hk` steps) kept running unless the group is stopped.
 */
const POSIX_GROUP = { detached: true } as Record<string, unknown>;

/**
 * POSIX: SIGKILL the timed-out invariant's whole process group. A pid of 0 or
 * 1 is never an invariant's group leader: `kill(-1)` signals every process
 * the user may signal, and `kill(-0)` the hook's own group.
 */
export function killTimedOutGroup(checked: ReturnType<typeof spawnSync>): void {
  if (process.platform === "win32") return;
  const pid = checked.pid;
  if (!isTimeout(checked.error, checked.signal) || !pid || pid <= 1) return;
  try {
    process.kill(-pid, "SIGKILL");
  } catch {
    // The group is already gone.
  }
}

/** Prefix of the stderr line on which Git Bash reports its process group. */
const SHELL_GROUP_MARK = "oma-invariant-shell-group:";

/** Take the process group line off a Git Bash run's stderr. */
function takeShellGroup(
  checked: ReturnType<typeof spawnSync>,
): number | undefined {
  if (typeof checked.stderr !== "string") return undefined;
  const line = new RegExp(`^${SHELL_GROUP_MARK}(\\d+)\\r?\\n`, "m");
  const match = line.exec(checked.stderr);
  if (!match) return undefined;
  checked.stderr = checked.stderr.replace(line, "");
  return Number(match[1]);
}

/**
 * Windows PIDs of the MSYS process group `$1`, one per line. Builtins only, so
 * it costs one bash start; a process that exits meanwhile is skipped.
 */
const LIST_GROUP_WINPIDS =
  'for d in /proc/[0-9]*; do read -r g <"$d/pgid" && [ "$g" = "$1" ] && ' +
  'read -r w <"$d/winpid" && echo "$w"; done 2>/dev/null; true';

/**
 * Windows: stop everything a timed-out Git Bash invariant started. The
 * spawnSync timeout terminates only the process it launched, which is not the
 * real shell: Git's `bin\bash.exe` runs `usr\bin\bash.exe` as a child, and a
 * Scoop shim puts one more process in front. Parent PIDs do not lead to the
 * rest either: a shim takes `bin\bash.exe` down with it, and MSYS replaces a
 * process on `exec`, so a script started by a script has a parent that is
 * gone. The MSYS process group outlives all of that, so its members are listed
 * and each is stopped with its native children (a Python checker, hk).
 * Best-effort, bounded by `timeoutMs` in total, never throws.
 */
function killGitBashGroup(
  bash: string,
  group: number,
  env: Record<string, string | undefined>,
  timeoutMs: number,
): void {
  if (group <= 1) return;
  const endsAt = Date.now() + timeoutMs;
  const left = () => Math.max(1, endsAt - Date.now());
  try {
    const listed = spawnSync(
      bash,
      ["-c", LIST_GROUP_WINPIDS, "oma", String(group)],
      {
        env,
        encoding: "utf8",
        stdio: ["ignore", "pipe", "ignore"],
        timeout: left(),
        windowsHide: true,
      },
    );
    const pids = String(listed.stdout ?? "")
      .split(/\s+/)
      .filter((pid) => /^[1-9]\d*$/.test(pid));
    if (pids.length === 0) return;
    spawnSync(
      "taskkill.exe",
      ["/T", "/F", ...pids.flatMap((pid) => ["/PID", pid])],
      { stdio: "ignore", timeout: left(), windowsHide: true },
    );
  } catch {
    // A leftover process surfaces as a cleanup failure, which blocks.
  }
}

/**
 * Fallback for a Git Bash that timed out before it reported its process group:
 * Windows keeps the dead launcher's PID as the child's ParentProcessId, so the
 * shell behind `bin\bash.exe` is found by it and stopped with its tree.
 * Best-effort, bounded, never throws.
 */
function killOrphanedGitBash(launcherPid: number, timeoutMs: number): void {
  if (!Number.isInteger(launcherPid) || launcherPid <= 0) return;
  try {
    spawnSync(
      "powershell.exe",
      [
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        `Get-CimInstance Win32_Process -Filter "ParentProcessId=${launcherPid} AND Name='bash.exe'" | ForEach-Object { taskkill.exe /T /F /PID $_.ProcessId | Out-Null }`,
      ],
      { stdio: "ignore", timeout: timeoutMs, windowsHide: true },
    );
  } catch {
    // A leftover process surfaces as a cleanup failure, which blocks.
  }
}

/** Last part of a failed check's output: stderr, else stdout, else the exit. */
function invariantFailureDetail(
  checked: ReturnType<typeof spawnSync>,
  timeoutMs?: number,
): string {
  if (isTimeout(checked.error, checked.signal))
    return `timed out after ${Math.round((timeoutMs ?? 30_000) / 1000)}s (kept under the registered hook timeout)`;
  if (checked.error) return checked.error.message;
  // Both streams: a checker may print its verdict to stdout while stderr only
  // carries tool warnings (uv's "--no-sync has no effect" in Dahaejo's case).
  const text = [checked.stderr, checked.stdout]
    .map((stream) => (typeof stream === "string" ? stream.trim() : ""))
    .filter(Boolean)
    .join("\n");
  const exit = `exit ${checked.status ?? "unknown"}`;
  if (!text) return exit;
  return `${text.length > 2_000 ? `…${text.slice(-2_000)}` : text} (${exit})`;
}

/** Project-local record of every merge invariant evaluation (gitignored state). */
export const INVARIANT_LOG_RELPATH = join(
  ".agents",
  "state",
  "scm-merge-invariants.jsonl",
);

/**
 * Append one evaluation to the project's invariant log so "did the hook run?"
 * has an answer after the fact. Best-effort: logging never changes a verdict.
 */
function recordInvariantRun(
  projectDir: string,
  entry: {
    invariant?: string;
    base: string;
    command?: string;
    exit?: number | null;
    outcome: "passed" | "failed" | "blocked";
    detail?: string;
    /** Milliseconds per evaluation step (pr lookup, fetch, candidate, …). */
    steps?: Record<string, number>;
  },
): void {
  try {
    const path = join(projectDir, INVARIANT_LOG_RELPATH);
    mkdirSync(join(projectDir, ".agents", "state"), { recursive: true });
    appendFileSync(
      path,
      `${JSON.stringify({ at: new Date().toISOString(), ...entry })}\n`,
    );
  } catch {
    // Read-only or missing project state: the vendor-visible line still shows.
  }
}

/** The vendor-visible line for an invariant that ran and passed. */
export function invariantPassedLine(name: string, command: string): string {
  return `[oma scm-guard] SCM merge invariant "${name}" passed: ${command} (exit 0)`;
}

type InvariantRun = { block: HandlerResult } | { passed: string[] };

/** Invariants that apply to `base` (invalid declarations are blocked earlier). */
function applicableInvariants(
  invariants: MergeInvariant[],
  base: string,
): MergeInvariant[] {
  return invariants.filter(
    (invariant) => invariantApplies(invariant, base) === null,
  );
}

function runProjectInvariants(
  projectDir: string,
  invariants: MergeInvariant[],
  base: string,
  candidate: CandidateContext | { error: string },
  gitBashSetting: string | undefined,
  deadline: InvariantDeadline,
): InvariantRun {
  // Records are written once cleanup has run, so each carries every step time.
  const records: Array<Parameters<typeof recordInvariantRun>[1]> = [];
  const block = (
    reason: string,
    entry: { invariant?: string; command?: string; exit?: number | null },
  ): InvariantRun => {
    records.push({
      ...entry,
      base,
      outcome: entry.exit === undefined ? "blocked" : "failed",
      detail: reason,
    });
    return { block: { type: "block", reason } };
  };
  const finish = (result: InvariantRun): InvariantRun => {
    const steps = deadline.steps();
    for (const record of records)
      recordInvariantRun(projectDir, { ...record, steps });
    return result;
  };
  if ("error" in candidate) {
    return finish(
      block(
        `[oma scm-guard] Blocked: declared SCM merge invariant could not evaluate the proposed merge result: ${candidate.error}.`,
        {},
      ),
    );
  }

  let outcome: InvariantRun;
  try {
    outcome = runInCandidate(
      invariants,
      candidate,
      gitBashSetting,
      deadline,
      block,
      (entry) => records.push({ ...entry, base }),
    );
  } catch (err) {
    outcome = block(
      `[oma scm-guard] Blocked: declared SCM merge invariant could not be evaluated: ${err instanceof Error ? err.message : String(err)}`,
      {},
    );
  }

  // Cleanup failure blocks too: a leftover candidate worktree or pinned ref
  // must be visible, not swallowed after a pass.
  const leftover = candidate.cleanup();
  deadline.lap("cleanup");
  if (!leftover) return finish(outcome);
  if ("block" in outcome) {
    const previous = outcome.block as { type: "block"; reason: string };
    return finish({
      block: {
        type: "block",
        reason: `${previous.reason} Candidate cleanup also failed: ${leftover}.`,
      },
    });
  }
  return finish(
    block(
      `[oma scm-guard] Blocked: candidate cleanup failed after the merge invariant ran: ${leftover}. ${outcome.passed.join(" ")}`.trim(),
      {},
    ),
  );
}

function runInCandidate(
  invariants: MergeInvariant[],
  candidate: CandidateContext,
  gitBashSetting: string | undefined,
  deadline: InvariantDeadline,
  block: (
    reason: string,
    entry: { invariant?: string; command?: string; exit?: number | null },
  ) => InvariantRun,
  recordPass: (entry: {
    invariant: string;
    command: string;
    exit: number;
    outcome: "passed";
  }) => void,
): InvariantRun {
  const passed: string[] = [];
  let gitBash: GitBashResolution | undefined;
  for (const invariant of invariants) {
    const environment = {
      ...process.env,
      ...candidate.env,
      OMA_SCM_MERGE_BASE: candidate.baseSha,
      OMA_SCM_MERGE_HEAD: candidate.headSha,
    };
    if (deadline.workRemaining() <= 0)
      return block(
        budgetExhaustedReason(deadline, `invariant "${invariant.name}" ran`),
        { invariant: invariant.name },
      );
    const timeoutMs = deadline.workTimeout();
    let checked: ReturnType<typeof spawnSync> | undefined;
    let ranCommand: string | undefined;
    if (invariant.hkStage) {
      const args = [
        "check",
        "--step",
        invariant.hkStage,
        "--all",
        "--no-progress",
      ];
      ranCommand = ["hk", ...args].join(" ");
      checked = spawnSync("hk", args, {
        cwd: candidate.cwd,
        env: environment,
        encoding: "utf8",
        stdio: ["ignore", "pipe", "pipe"],
        timeout: timeoutMs,
        windowsHide: true,
        ...(process.platform === "win32" ? {} : POSIX_GROUP),
      });
      killTimedOutGroup(checked);
    }
    const shellCommand = checked
      ? undefined
      : (invariant.hkCommand ?? invariant.command);
    if (shellCommand) {
      ranCommand = expandInvariantCommand(shellCommand, environment);
      const ran = runInvariantShellCommand(ranCommand, {
        cwd: candidate.cwd,
        env: environment,
        invariantName: invariant.name,
        timeoutMs,
        orphanKillTimeout: () =>
          deadline.timeout(Math.floor(deadline.remaining() * STOP_SHARE)),
        gitBash: () => {
          gitBash ??= resolveGitBash({
            env: environment,
            configured: gitBashSetting,
          });
          return gitBash;
        },
      });
      if ("blocked" in ran)
        return block(ran.blocked, {
          invariant: invariant.name,
          command: ranCommand,
        });
      checked = ran.checked;
    }
    deadline.lap("invariant");
    if (!checked || !ranCommand)
      return block(
        `[oma scm-guard] Blocked: SCM merge invariant "${invariant.name}" has nothing to run.`,
        { invariant: invariant.name },
      );
    if (checked.error || checked.status !== 0) {
      const timedOut = isTimeout(checked.error, checked.signal);
      const detail =
        invariantFailureDetail(checked, timeoutMs) +
        (timedOut ? `; step times: ${deadline.summary()}` : "");
      return block(
        `[oma scm-guard] Blocked: SCM merge invariant "${invariant.name}" failed or could not be evaluated: ${ranCommand}: ${detail}`,
        {
          invariant: invariant.name,
          command: ranCommand,
          exit: checked.status ?? null,
        },
      );
    }
    const name = invariant.name ?? "unnamed";
    passed.push(invariantPassedLine(name, ranCommand));
    recordPass({
      invariant: name,
      command: ranCommand,
      exit: 0,
      outcome: "passed",
    });
  }
  return { passed };
}

/**
 * Gate merge/push commands on the project's declared merge invariants.
 * Returns a `block`, a `context` carrying one "passed" line per evaluated
 * invariant (name, expanded command, exit 0) for the vendor's PreToolUse
 * context channel, or null when nothing applied. Any unexpected error while
 * invariants are declared blocks: throwing would reach the dispatcher's
 * fail-open path and let the merge run unchecked.
 */
export async function blockMergeInvariant(
  command: string,
  projectDir: string,
  config?: HookConfig,
  options: { budgetMs?: number } = {},
): Promise<HandlerResult | null> {
  const passed: string[] = [];
  try {
    const result = evaluateMergeInvariants(
      command,
      projectDir,
      config,
      passed,
      createInvariantDeadline(options.budgetMs),
    );
    if (result) return result;
  } catch (err) {
    const detail = err instanceof Error ? err.message : String(err);
    return {
      type: "block",
      reason: `[oma scm-guard] Blocked: declared SCM merge invariant could not be evaluated: ${detail}`,
    };
  }
  return passed.length > 0
    ? { type: "context", additionalContext: passed.join("\n") }
    : null;
}

/** Strip `refs/heads/`, so `HEAD:refs/heads/main` compares as `main`. */
function shortBranch(ref: string | undefined): string | undefined {
  return ref?.replace(/^refs\/heads\//, "");
}

function currentBranch(dir: string): string | undefined {
  try {
    return execGit(dir, ["symbolic-ref", "--short", "HEAD"]) || undefined;
  } catch {
    return undefined; // Detached HEAD.
  }
}

function evaluateMergeInvariants(
  command: string,
  projectDir: string,
  config: HookConfig | undefined,
  passed: string[],
  deadline: InvariantDeadline,
): HandlerResult | null {
  const invariants = loadMergeInvariants(projectDir, config);
  if (invariants.length === 0) return null;
  const segments = extractScmMergeSegments(command);
  if (segments.length === 0) return null;
  const gitBashSetting = loadGitBashSetting(projectDir, config);

  for (const invariant of invariants) {
    if (invariant.invalidReason)
      return {
        type: "block",
        reason: `[oma scm-guard] Blocked: invalid scm.merge_invariants declaration: ${invariant.invalidReason}.`,
      };
  }
  const run = (
    dir: string,
    applicable: MergeInvariant[],
    base: string,
    candidate: CandidateContext | { error: string },
  ): HandlerResult | null => {
    const result = runProjectInvariants(
      dir,
      applicable,
      base,
      candidate,
      gitBashSetting,
      deadline,
    );
    if ("block" in result) return result.block;
    passed.push(...result.passed);
    return null;
  };

  for (const segment of segments) {
    if (segment.kind === "git_push") {
      const segmentDir = segment.cwd
        ? /^[\\/]/.test(segment.cwd)
          ? segment.cwd
          : join(projectDir, segment.cwd)
        : projectDir;
      // `git push origin` and `git push origin HEAD` push the current branch.
      let dst = shortBranch(segment.dstBranch);
      if (!dst || dst === "HEAD") dst = currentBranch(segmentDir) ?? dst;
      const defaultBranch = getConfiguredDefaultBranch(segmentDir, config);
      if (!defaultBranch) {
        const applicable = invariants.some((invariant) =>
          invariant.baseBranches?.some(
            (branch) => branch === "*" || branch === dst,
          ),
        );
        if (dst && dst !== "HEAD" && applicable)
          return {
            type: "block",
            reason:
              "[oma scm-guard] Blocked: direct push destination matches an applicable declared merge invariant, but the default branch could not be established.",
          };
        if (!dst || dst === "HEAD")
          return {
            type: "block",
            reason:
              "[oma scm-guard] Blocked: direct push destination could not be established for a declared merge invariant.",
          };
        continue;
      }
      if (dst && dst !== "HEAD" && dst !== defaultBranch) continue;
      // Only a default-branch push is gated; a force push elsewhere (e.g.
      // --force-with-lease on a feature branch after a rebase) passes.
      if (segment.force)
        return {
          type: "block",
          reason:
            "[oma scm-guard] Blocked: force/force-with-lease direct pushes to a default branch cannot provide a guaranteed current merge-result candidate.",
        };
      const applicable = applicableInvariants(invariants, defaultBranch);
      if (applicable.length === 0) continue;
      const src = segment.head ?? "HEAD";
      const headSha = resolveCommit(segmentDir, src);
      deadline.lap("resolve");
      if (!headSha)
        return {
          type: "block",
          reason:
            "[oma scm-guard] Blocked: direct default-branch push candidate could not be resolved.",
        };
      const candidate = tempCandidate(
        segmentDir,
        headSha,
        headSha,
        {
          OMA_SCM_PUSH_REMOTE: segment.remote ?? "origin",
          OMA_SCM_PUSH_DST: defaultBranch,
          OMA_SCM_PUSH_SRC: src,
        },
        false,
        { invariants: applicable, deadline },
      );
      const blocked = run(segmentDir, applicable, defaultBranch, candidate);
      if (blocked) return blocked;
      continue;
    }

    if (segment.kind === "git_merge") {
      const segmentDir = segment.cwd
        ? /^[\\/]/.test(segment.cwd)
          ? segment.cwd
          : join(projectDir, segment.cwd)
        : projectDir;
      // Detached HEAD uses the symbolic branch name "HEAD".
      const base = currentBranch(segmentDir) ?? "HEAD";
      const applicable = applicableInvariants(invariants, base);
      if (applicable.length === 0) continue;
      const baseSha = resolveCommit(segmentDir, "HEAD");
      const headSha = resolveCommit(segmentDir, segment.head ?? "");
      deadline.lap("resolve");
      if (!baseSha || !headSha)
        return {
          type: "block",
          reason:
            "[oma scm-guard] Blocked: local merge base/head context could not be resolved.",
        };
      const candidate = tempCandidate(
        segmentDir,
        baseSha,
        headSha,
        {
          OMA_SCM_MERGE_BASE_BRANCH: base,
          OMA_SCM_MERGE_HEAD_REF: segment.head ?? "",
        },
        true,
        { invariants: applicable, deadline },
      );
      const blocked = run(segmentDir, applicable, base, candidate);
      if (blocked) return blocked;
      continue;
    }

    if (segment.kind === "gh_pr_merge" || segment.kind === "gh_api_merge") {
      if (segment.pr === "__unsupported__")
        return {
          type: "block",
          reason:
            "[oma scm-guard] Blocked: GraphQL or non-REST merge endpoints cannot be analyzed safely as a current merge result.",
        };
      const pr = getPrContext(projectDir, segment.pr, segment.repo, deadline);
      deadline.lap("pr lookup");
      if (!pr)
        return {
          type: "block",
          reason:
            deadline.workRemaining() <= 0
              ? budgetExhaustedReason(deadline, "the PR context was read")
              : "[oma scm-guard] Blocked: PR base/head context could not be obtained for the merge invariant.",
        };
      const applicable = applicableInvariants(invariants, pr.base);
      if (applicable.length === 0) continue;
      const pinned = ensurePinnedPrObjects(projectDir, pr, deadline);
      deadline.lap(
        "pinnedRefs" in pinned && !pinned.pinnedRefs
          ? "pin (local objects)"
          : "fetch",
      );
      if ("failed" in pinned) {
        const leftover = pinned.fetched
          ? deleteTempPrRefs(projectDir, deadline)
          : null;
        const reason =
          deadline.workRemaining() <= 0
            ? budgetExhaustedReason(deadline, "the PR commits were pinned")
            : "[oma scm-guard] Blocked: PR base/head commit objects could not be fetched into pinned temporary refs for the merge invariant.";
        return {
          type: "block",
          reason:
            reason + (leftover ? ` Cleanup also failed: ${leftover}.` : ""),
        };
      }
      const candidate = tempCandidate(
        projectDir,
        pinned.baseSha,
        pinned.headSha,
        {
          OMA_SCM_PR_NUMBER: pr.number ?? segment.pr ?? "",
          OMA_SCM_PR_URL: pr.url ?? "",
          OMA_SCM_MERGE_BASE_BRANCH: pr.base,
          OMA_SCM_MERGE_HEAD_REF: pr.head,
        },
        true,
        { invariants: applicable, deadline, deleteRefs: pinned.pinnedRefs },
      );
      const blocked = run(projectDir, applicable, pr.base, candidate);
      if (blocked) return blocked;
    }
  }
  return null;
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
