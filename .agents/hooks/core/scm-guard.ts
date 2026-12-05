// PreToolUse hook — Block staging of likely-secret files (oma-scm enforcement),
// and `git commit` while a subagent of the session is still running.
// Enforces `scm.forbidden_patterns` from oma-config (legacy oma-scm
// commit-config.yaml is still read as a fallback) mechanically:
// before this hook the pattern list was advisory-only (model compliance).
// Works with: Claude Code, Codex CLI, Cursor, Grok, Kimi, Kiro, Qwen Code.
//
// Scope decisions:
//  - For secrets, only `git add` segments are guarded. Untracked secrets must pass through
//    `git add` to ever reach a commit (`git commit <path>` / `-a` only touch
//    already-tracked files), so staging is the single choke point.
//  - Broad staging (`git add -A` / `git add .`) is NOT blocked here: the rule
//    ("never without explicit permission") depends on user consent the hook
//    cannot observe. It stays an agent-level guardrail.
//  - Escape hatch: `OMA_SCM_ALLOW_SECRETS=1` as an env-assignment prefix of the
//    very `git add` segment being guarded (e.g.
//    `OMA_SCM_ALLOW_SECRETS=1 git add file`) bypasses the guard for THAT
//    segment only, mirroring SKILL.md Guardrail 0 (explicit user override —
//    surface once, then proceed). The token elsewhere (another segment, an
//    echo/comment, or a pathspec argument) never disables scanning.

import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { makePreToolDenyOutput } from "./hook-output.ts";
import type {
  HandlerCtx,
  HandlerResult,
  HookConfig,
  HookInput,
  Vendor,
} from "./types.ts";
import { detectVendorFromInput, getProjectDir } from "./vendor-detect.ts";

// --- Defaults (mirror .agents/skills/oma-scm/config/commit-config.yaml) ---
// Used when the config file is absent (global installs without project config,
// or repos that removed the skill). Keep in sync with the yaml SSOT.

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

const BYPASS_TOKEN = "OMA_SCM_ALLOW_SECRETS=1";

const MAIN_CONFIG_RELPATH = join(".agents", "oma-config.yaml");
const SKILL_CONFIG_RELPATH = join(
  ".agents",
  "skills",
  "oma-scm",
  "config",
  "commit-config.yaml",
);

// --- Config loading (regex-based, consistent with core's yaml handling) ---

/**
 * Extract a top-level or indented yaml string-list section (`key:` followed by `- "item"`
 * lines) without a yaml dependency — core handlers must stay standalone.
 */
export function extractYamlList(content: string, key: string): string[] | null {
  const lines = content.split(/\r?\n/);
  const start = lines.findIndex((l) => new RegExp(`^\\s*${key}:\\s*$`).test(l));
  if (start === -1) return null;
  const items: string[] = [];
  for (let i = start + 1; i < lines.length; i++) {
    const line = lines[i] ?? "";
    if (/^\s*(#|$)/.test(line)) continue; // comments / blanks inside the list
    const item = line.match(/^\s+-\s+["']?([^"']+)["']?\s*$/)?.[1];
    if (!item) break; // end of the list block
    items.push(item);
  }
  return items;
}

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

/** `scm.forbidden_patterns` from the config `oma hook run` loaded, if set. */
function guardConfigFromConfig(config: HookConfig): GuardConfig | null {
  const scm = config.scm;
  if (!scm || typeof scm !== "object" || Array.isArray(scm)) return null;
  const block = scm as Record<string, unknown>;
  const forbidden = stringList(block.forbidden_patterns);
  if (!forbidden) return null;
  return {
    forbidden,
    exceptions:
      stringList(block.allowed_exceptions) ?? DEFAULT_ALLOWED_EXCEPTIONS,
  };
}

function loadGuardConfig(projectDir: string, config?: HookConfig): GuardConfig {
  // The dispatcher's config (CUE / local overlay aware) replaces the
  // oma-config.yaml read; the skill config and built-in defaults still back it.
  const fromConfig = config ? guardConfigFromConfig(config) : null;
  if (fromConfig) return fromConfig;
  const pathsToTry = [
    ...(config ? [] : [join(projectDir, MAIN_CONFIG_RELPATH)]),
    join(projectDir, SKILL_CONFIG_RELPATH),
  ];

  for (const configPath of pathsToTry) {
    if (!existsSync(configPath)) continue;
    try {
      const content = readFileSync(configPath, "utf-8");
      const forbidden = extractYamlList(content, "forbidden_patterns");
      if (forbidden && forbidden.length > 0) {
        return {
          forbidden,
          exceptions:
            extractYamlList(content, "allowed_exceptions") ??
            DEFAULT_ALLOWED_EXCEPTIONS,
        };
      }
    } catch {
      // Continue to next path or default
    }
  }

  return {
    forbidden: DEFAULT_FORBIDDEN_PATTERNS,
    exceptions: DEFAULT_ALLOWED_EXCEPTIONS,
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
  if (config.exceptions.some((p) => globToRegExp(p).test(name))) return false;
  return config.forbidden.some((p) => globToRegExp(p).test(name));
}

// --- Command parsing ---

const SEGMENT_SPLIT_RE = /&&|\|\||;|\||\n/;
const GIT_ADD_RE = /\bgit\s+(?:[-\w]+=\S+\s+)*add\b(.*)$/;
// Bypass is granted only when the segment STARTS with an env-assignment chain
// containing the token, immediately followed by the `git … add` invocation.
// A token in an argument position (`echo OMA_SCM_ALLOW_SECRETS=1 git add …`),
// in another segment, or after the paths does not match this anchor.
const BYPASS_PREFIX_RE = new RegExp(
  `^(?:[-\\w]+=\\S+\\s+)*${BYPASS_TOKEN}\\s+(?:[-\\w]+=\\S+\\s+)*git\\s+(?:[-\\w]+=\\S+\\s+)*add\\b`,
);

export interface GitAddSegment {
  paths: string[];
  /** True only when the bypass token env-prefixes this very `git add`. */
  bypassed: boolean;
}

/**
 * Parse every `git add` segment of a shell command. Naive quoting-aware-ish
 * tokenizer: segments split on shell control operators; option tokens (`-…`)
 * and the `--` separator are skipped. Each segment reports whether the bypass
 * token is an env-assignment prefix of that segment's own `git add`.
 */
export function extractGitAddSegments(command: string): GitAddSegment[] {
  const result: GitAddSegment[] = [];
  for (const segment of command.split(SEGMENT_SPLIT_RE)) {
    const m = segment.match(GIT_ADD_RE);
    if (!m) continue;
    const rest = m[1] ?? "";
    // Tokenize, honoring simple single/double quotes.
    const tokens = rest.match(/"[^"]*"|'[^']*'|\S+/g) ?? [];
    const paths: string[] = [];
    for (const raw of tokens) {
      const token = raw.replace(/^["']|["']$/g, "");
      if (token === "--") continue;
      if (token.startsWith("-")) continue; // options (incl. -A/--all; see header)
      paths.push(token);
    }
    result.push({ paths, bypassed: BYPASS_PREFIX_RE.test(segment.trim()) });
  }
  return result;
}

/**
 * Extract candidate pathspec tokens from every `git add` segment of a shell
 * command (including bypassed segments; callers decide what to scan).
 */
export function extractGitAddPaths(command: string): string[] {
  return extractGitAddSegments(command).flatMap((segment) => segment.paths);
}

// --- Commit while subagents run ---
//
// A pre-commit hook that stashes unstaged changes (hk, lint-staged, pre-commit)
// rewrites the working tree for the length of the commit. A subagent writing to
// the same tree in that window loses its edits when the stash is restored. The
// host's SubagentStart/SubagentStop events are recorded by open-subagents.ts
// (Claude Code, Codex, Copilot), so a commit made while one is open is refused.

const BUSY_BYPASS_TOKEN = "OMA_SCM_ALLOW_BUSY=1";
// Anchored at the segment start so `git log --grep commit` is not a commit.
const GIT_COMMIT_RE =
  /^(?:[-\w]+=\S+\s+)*git\s+(?:(?:-[cC]\s+\S+|--?[\w-]+(?:=\S+)?)\s+)*commit(?:\s|$)/;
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
  vendorSid: string | undefined,
): Promise<HandlerResult | null> {
  if (!hasGuardedGitCommit(command)) return null;
  try {
    // Loaded on demand: only a commit needs the open-subagent records.
    const { listOpenSubagents } = await import("./open-subagents.ts");
    const open = listOpenSubagents(projectDir, vendorSid).map(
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
        let invalidReason: string | undefined;
        if (!name) invalidReason = "merge invariant is missing name";
        else if (!command && !hkStage && !hkCommand)
          invalidReason = `merge invariant "${name}" requires command, hk_stage, or hk_command`;
        else if (!baseBranches || baseBranches.length === 0)
          invalidReason = `merge invariant "${name}" is missing base_branches`;
        return {
          name,
          command,
          hkStage,
          hkCommand,
          baseBranches,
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

interface CandidateContext {
  cwd: string;
  env: Record<string, string>;
  baseSha: string;
  headSha: string;
  cleanup: () => void;
}

function tempCandidate(
  projectDir: string,
  baseSha: string,
  headSha: string,
  env: Record<string, string>,
  mergeHead: boolean,
): CandidateContext | { error: string } {
  let cwd: string | undefined;
  try {
    cwd = mkdtempSync(join(tmpdir(), "oma-scm-invariant-"));
    execFileSync(
      "git",
      ["-C", projectDir, "worktree", "add", "--detach", cwd, baseSha],
      { stdio: "ignore", timeout: 10_000 },
    );
    if (mergeHead) {
      const merged = spawnSync(
        "git",
        ["-C", cwd, "merge", "--no-commit", "--no-ff", headSha],
        { stdio: "ignore", timeout: 30_000 },
      );
      if (merged.error || merged.status !== 0) {
        try {
          execFileSync(
            "git",
            ["-C", projectDir, "worktree", "remove", "--force", cwd],
            { stdio: "ignore", timeout: 10_000 },
          );
        } catch {
          rmSync(cwd, { recursive: true, force: true });
        }
        return { error: "could not construct the proposed merge result" };
      }
    }
    return {
      cwd,
      env,
      baseSha,
      headSha,
      cleanup: () => {
        try {
          execFileSync(
            "git",
            ["-C", projectDir, "worktree", "remove", "--force", cwd as string],
            { stdio: "ignore", timeout: 10_000 },
          );
        } catch {
          rmSync(cwd as string, { recursive: true, force: true });
        }
        try {
          execFileSync(
            "git",
            [
              "-C",
              projectDir,
              "update-ref",
              "-d",
              "refs/oma/scm-invariant/base",
            ],
            { stdio: "ignore", timeout: 10_000 },
          );
          execFileSync(
            "git",
            [
              "-C",
              projectDir,
              "update-ref",
              "-d",
              "refs/oma/scm-invariant/head",
            ],
            { stdio: "ignore", timeout: 10_000 },
          );
        } catch {
          // Temporary refs are best-effort cleanup; no branch/worktree is altered.
        }
      },
    };
  } catch {
    if (cwd) rmSync(cwd, { recursive: true, force: true });
    return { error: "could not construct the proposed merge result" };
  }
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
  pr?: string,
  repo?: string,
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
        timeout: 15_000,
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

function ensurePinnedPrObjects(
  projectDir: string,
  pr: PrContext,
): PrContext | null {
  const baseRef = pr.number
    ? `refs/heads/${pr.base.replace(/^refs\/heads\//, "")}`
    : null;
  const headRef = pr.number ? `refs/pull/${pr.number}/head` : null;
  if (!baseRef || !headRef) return null;
  const tempBase = "refs/oma/scm-invariant/base";
  const tempHead = "refs/oma/scm-invariant/head";
  try {
    execGit(projectDir, [
      "fetch",
      "--no-tags",
      "--force",
      "origin",
      `+${baseRef}:${tempBase}`,
      `+${headRef}:${tempHead}`,
    ]);
  } catch {
    return null;
  }
  const baseSha = resolveCommit(projectDir, tempBase);
  const headSha = resolveCommit(projectDir, tempHead);
  if (!baseSha || !headSha) return null;
  return { ...pr, baseSha, headSha };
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

function runProjectInvariants(
  invariants: MergeInvariant[],
  base: string,
  candidate: CandidateContext | { error: string },
): HandlerResult | null {
  if ("error" in candidate) {
    return {
      type: "block",
      reason: `[oma scm-guard] Blocked: declared SCM merge invariant could not evaluate the proposed merge result: ${candidate.error}.`,
    };
  }

  try {
    for (const invariant of invariants) {
      const notApplicable = invariantApplies(invariant, base);
      if (notApplicable === "__not_applicable__") continue;
      if (notApplicable !== null) {
        return {
          type: "block",
          reason: `[oma scm-guard] Blocked: invalid scm.merge_invariants declaration: ${notApplicable}.`,
        };
      }
      const environment = {
        ...process.env,
        ...candidate.env,
        OMA_SCM_MERGE_BASE: candidate.baseSha,
        OMA_SCM_MERGE_HEAD: candidate.headSha,
      };
      let checked: ReturnType<typeof spawnSync> | undefined;
      if (invariant.hkStage) {
        checked = spawnSync(
          "hk",
          ["check", "--step", invariant.hkStage, "--all", "--no-progress"],
          {
            cwd: candidate.cwd,
            env: environment,
            encoding: "utf8",
            stdio: ["ignore", "pipe", "pipe"],
            timeout: 30_000,
          },
        );
      }
      if (!checked && invariant.hkCommand) {
        checked = spawnSync(
          expandInvariantCommand(invariant.hkCommand, environment),
          {
            cwd: candidate.cwd,
            env: environment,
            shell: true,
            encoding: "utf8",
            stdio: ["ignore", "pipe", "pipe"],
            timeout: 30_000,
          },
        );
      }
      if (!checked && invariant.command) {
        checked = spawnSync(
          expandInvariantCommand(invariant.command, environment),
          {
            cwd: candidate.cwd,
            env: environment,
            shell: true,
            encoding: "utf8",
            stdio: ["ignore", "pipe", "pipe"],
            timeout: 30_000,
          },
        );
      }
      if (!checked) continue;
      if (checked.error || checked.status !== 0) {
        const detail =
          checked.error?.message ??
          (typeof checked.stderr === "string" && checked.stderr.trim()
            ? checked.stderr.trim()
            : `exit ${checked.status ?? "unknown"}`);
        return {
          type: "block",
          reason: `[oma scm-guard] Blocked: SCM merge invariant "${invariant.name}" failed or could not be evaluated: ${detail}`,
        };
      }
    }
    return null;
  } catch {
    return {
      type: "block",
      reason:
        "[oma scm-guard] Blocked: declared SCM merge invariant could not be evaluated.",
    };
  } finally {
    candidate.cleanup();
  }
}

export async function blockMergeInvariant(
  command: string,
  projectDir: string,
  config?: HookConfig,
): Promise<HandlerResult | null> {
  const invariants = loadMergeInvariants(projectDir, config);
  if (invariants.length === 0) return null;

  for (const invariant of invariants) {
    if (invariant.invalidReason) {
      const segments = extractScmMergeSegments(command);
      if (segments.length > 0)
        return {
          type: "block",
          reason: `[oma scm-guard] Blocked: invalid scm.merge_invariants declaration: ${invariant.invalidReason}.`,
        };
    }
  }

  for (const segment of extractScmMergeSegments(command)) {
    if (segment.kind === "git_push") {
      if (segment.force)
        return {
          type: "block",
          reason:
            "[oma scm-guard] Blocked: force/force-with-lease direct pushes to a default branch cannot provide a guaranteed current merge-result candidate.",
        };
      const segmentDir = segment.cwd
        ? /^[\\/]/.test(segment.cwd)
          ? segment.cwd
          : join(projectDir, segment.cwd)
        : projectDir;
      const defaultBranch = getConfiguredDefaultBranch(segmentDir, config);
      if (!defaultBranch) {
        const dst = segment.dstBranch;
        const applicable = invariants.some(
          (invariant) =>
            invariant.invalidReason === undefined &&
            invariant.baseBranches?.some(
              (branch) => branch === "*" || branch === dst,
            ),
        );
        if (dst && applicable)
          return {
            type: "block",
            reason:
              "[oma scm-guard] Blocked: direct push destination matches an applicable declared merge invariant, but the default branch could not be established.",
          };
        if (!dst)
          return {
            type: "block",
            reason:
              "[oma scm-guard] Blocked: direct push destination could not be established for a declared merge invariant.",
          };
        continue;
      }
      const dst = segment.dstBranch;
      if (dst && dst !== defaultBranch) continue;
      const src = segment.head ?? "HEAD";
      const headSha = resolveCommit(segmentDir, src);
      const baseSha = resolveCommit(segmentDir, defaultBranch);
      if (!headSha || !baseSha)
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
      );
      const result = runProjectInvariants(invariants, defaultBranch, candidate);
      if (result) return result;
      continue;
    }

    if (segment.kind === "git_merge") {
      const segmentDir = segment.cwd
        ? /^[\\/]/.test(segment.cwd)
          ? segment.cwd
          : join(projectDir, segment.cwd)
        : projectDir;
      const baseSha = resolveCommit(segmentDir, "HEAD");
      const headSha = resolveCommit(segmentDir, segment.head ?? "");
      if (!baseSha || !headSha)
        return {
          type: "block",
          reason:
            "[oma scm-guard] Blocked: local merge base/head context could not be resolved.",
        };
      let base = "HEAD";
      try {
        base = execGit(segmentDir, ["symbolic-ref", "--short", "HEAD"]);
      } catch {
        // Detached HEAD uses the symbolic branch name "HEAD".
      }
      const candidate = tempCandidate(
        segmentDir,
        baseSha,
        headSha,
        {
          OMA_SCM_MERGE_BASE_BRANCH: base,
          OMA_SCM_MERGE_HEAD_REF: segment.head ?? "",
        },
        true,
      );
      const result = runProjectInvariants(invariants, base, candidate);
      if (result) return result;
      continue;
    }

    if (segment.kind === "gh_pr_merge" || segment.kind === "gh_api_merge") {
      if (segment.pr === "__unsupported__")
        return {
          type: "block",
          reason:
            "[oma scm-guard] Blocked: GraphQL or non-REST merge endpoints cannot be analyzed safely as a current merge result.",
        };
      const pr = getPrContext(projectDir, segment.pr, segment.repo);
      if (!pr)
        return {
          type: "block",
          reason:
            "[oma scm-guard] Blocked: PR base/head context could not be obtained for the merge invariant.",
        };
      const pinned = ensurePinnedPrObjects(projectDir, pr);
      if (!pinned)
        return {
          type: "block",
          reason:
            "[oma scm-guard] Blocked: PR base/head commit objects could not be fetched into pinned temporary refs for the merge invariant.",
        };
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
      );
      const result = runProjectInvariants(invariants, pr.base, candidate);
      if (result) return result;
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

  const busy = await blockCommitWhileSubagentsRun(command, projectDir, ctx.sid);
  if (busy) return busy;

  const invariant = await blockMergeInvariant(command, projectDir, ctx.config);
  if (invariant) return invariant;

  // The bypass applies per segment: only the `git add` env-prefixed by the
  // token is exempt; every other segment is still scanned.
  const candidates = extractGitAddSegments(command)
    .filter((segment) => !segment.bypassed)
    .flatMap((segment) => segment.paths);
  if (candidates.length === 0) return null;

  const config = loadGuardConfig(projectDir, ctx.config);
  const flagged = candidates.filter((p) => matchesForbidden(p, config));
  if (flagged.length === 0) return null;

  return {
    type: "block",
    reason:
      `[oma scm-guard] Blocked: staging likely-secret file(s): ${flagged.join(", ")} ` +
      `(matched forbidden_patterns in ${MAIN_CONFIG_RELPATH}). ` +
      `Surface this to the user; if they explicitly approve committing these files, ` +
      `re-run the git add segment prefixed with ${BYPASS_TOKEN} ` +
      `(the bypass applies only to that segment).`,
  };
}

// ── Standalone entry (pi subprocess / direct bun invocation) ──

interface PreToolUseInput {
  tool_name: string;
  tool_input: {
    command?: string;
    [key: string]: unknown;
  };
  [key: string]: unknown;
}

function main() {
  const inputFile = process.env.OMA_HOOK_INPUT_FILE;
  const raw = inputFile
    ? readFileSync(inputFile, "utf-8")
    : readFileSync(0, "utf-8");
  if (!raw.trim()) process.exit(0);

  const parsed: PreToolUseInput = JSON.parse(raw);
  const vendor: Vendor = detectVendorFromInput(
    parsed,
    "tool",
    import.meta.filename,
  );
  const projectDir = getProjectDir(vendor, parsed);
  const toolCall = parsed.toolCall as
    | { name?: string; args?: Record<string, unknown> }
    | undefined;
  const toolName =
    parsed.tool_name ||
    (typeof toolCall?.name === "string" ? toolCall.name : "");
  const rawInput =
    parsed.tool_input ??
    (toolCall?.args && typeof toolCall.args === "object" ? toolCall.args : {});

  const hookInput: HookInput = {
    kind: "pre_tool",
    toolName,
    toolInput: { ...rawInput },
    cwd: projectDir,
  };

  run(hookInput, { vendor, cwd: projectDir })
    .then((result) => {
      if (result && result.type === "block") {
        console.log(makePreToolDenyOutput(vendor, result.reason));
      }
      process.exit(0);
    })
    .catch(() => process.exit(0));
}

if (import.meta.main) {
  main();
}
