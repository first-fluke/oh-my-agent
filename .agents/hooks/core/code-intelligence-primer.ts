/**
 * oh-my-agent — Code Intelligence Primer Hook (prompt kind)
 *
 * Works with: Claude Code, Codex CLI, Cursor, Qwen Code,
 * Antigravity, Grok, Kiro.
 *
 * Injects a short, vendor-neutral reminder ONCE per session so the selected
 * code-intelligence provider (Serena or Gortex) tools are loaded and preferred.
 *
 * Gating:
 *   - Only fires when a code-intelligence provider is configured:
 *     - "gortex" via providers.code_intelligence in oma-config.yaml
 *     - "serena" via providers.code_intelligence or .serena/project.yml
 *   - Only fires once per session (state file under .agents/state/).
 *
 * Runs on the vendor's prompt event (UserPromptSubmit / BeforeAgent /
 * PreInvocation / beforeSubmitPrompt / userPromptSubmit), after skill-injector.
 */

import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import type { CodeIntelligenceProvider } from "./code-intelligence-unavailable.ts";
import { isCodeIntelligenceUnavailable } from "./code-intelligence-unavailable.ts";
import type {
  HandlerCtx,
  HandlerResult,
  HookConfig,
  HookInput,
} from "./types.ts";

const SESSION_TTL_MS = 60 * 60 * 1000;

export type {
  CodeIntelligenceProvider,
  UnavailableEntry,
  UnavailableState,
} from "./code-intelligence-unavailable.ts";

// ── Provider Detection ────────────────────────────────────────

/**
 * `providers.<key>` from the config `oma hook run` loaded, lowercased
 * (booleans as "true" / "false").
 */
function readProvidersValue(
  config: HookConfig | undefined,
  key: string,
): string | null {
  const providers = config?.providers;
  if (!providers || typeof providers !== "object" || Array.isArray(providers)) {
    return null;
  }
  const value = (providers as Record<string, unknown>)[key];
  if (typeof value === "boolean") return String(value);
  return typeof value === "string" ? value.trim().toLowerCase() : null;
}

/**
 * The selected code-intelligence provider: the config's, else Serena when the
 * project has a .serena/project.yml.
 */
export function detectCodeIntelligenceProvider(
  projectDir: string,
  config?: HookConfig,
): CodeIntelligenceProvider | null {
  const selected = readProvidersValue(config, "code_intelligence");
  if (selected === "gortex" || selected === "serena") return selected;
  return existsSync(join(projectDir, ".serena", "project.yml"))
    ? "serena"
    : null;
}

export type CodeIntelligenceGuardMode = "block" | "off";

/**
 * `providers.code_intelligence_guard`: `block` (default) makes
 * code-intelligence-guard deny native search tool calls while a provider is
 * configured; `off` disables the guard and leaves the primer advisory-only.
 */
export function detectCodeIntelligenceGuardMode(
  config?: HookConfig,
): CodeIntelligenceGuardMode {
  const mode = readProvidersValue(config, "code_intelligence_guard");
  return mode === "off" || mode === "false" || mode === "warn"
    ? "off"
    : "block";
}

// ── Session-once State ────────────────────────────────────────

interface PrimerState {
  sessions: Record<string, number>;
}

function getStatePath(projectDir: string): string {
  const newPath = join(
    projectDir,
    ".agents",
    "state",
    "code-intelligence-primer.json",
  );
  if (existsSync(newPath)) return newPath;
  const legacyPath = join(projectDir, ".agents", "state", "serena-primer.json");
  if (existsSync(legacyPath)) return legacyPath;
  return newPath;
}

function readState(projectDir: string): PrimerState {
  const p = getStatePath(projectDir);
  if (!existsSync(p)) return { sessions: {} };
  try {
    const parsed = JSON.parse(readFileSync(p, "utf-8"));
    if (parsed && typeof parsed === "object" && parsed.sessions) {
      return parsed as PrimerState;
    }
  } catch {
    // corrupted — reset
  }
  return { sessions: {} };
}

function writeState(projectDir: string, state: PrimerState): void {
  const p = getStatePath(projectDir);
  try {
    mkdirSync(dirname(p), { recursive: true });
    writeFileSync(p, JSON.stringify(state, null, 2));
  } catch {
    // failing open is acceptable — worst case the primer injects again
  }
}

/**
 * Returns true and records the session when this is the first prompt of the
 * session (within TTL); returns false on subsequent prompts. Expired sessions
 * are pruned. Pure given `now` for testability.
 */
export function claimSession(
  projectDir: string,
  sessionId: string,
  now: number = Date.now(),
): boolean {
  const state = readState(projectDir);

  for (const [id, ts] of Object.entries(state.sessions)) {
    if (now - ts > SESSION_TTL_MS) delete state.sessions[id];
  }

  const last = state.sessions[sessionId];
  if (last !== undefined && now - last <= SESSION_TTL_MS) {
    return false;
  }

  state.sessions[sessionId] = now;
  writeState(projectDir, state);
  return true;
}

// ── Unavailability Marker ─────────────────────────────────────

// The schema and its single writer live in `code-intelligence-unavailable.ts`,
// which the Serena bridge (`oma bridge`) also uses: the marker the bridge
// records when the shared daemon cannot be used is the marker these hooks
// read. Re-exported here because the guard, the scope helper and the tests
// import them from this module.
export {
  clearCodeIntelligenceUnavailable,
  isCodeIntelligenceUnavailable,
  projectMarkerPath,
  recordCodeIntelligenceUnavailable,
  UNAVAILABLE_TTL_MS,
} from "./code-intelligence-unavailable.ts";

// ── Primer Content ────────────────────────────────────────────

/**
 * Vendor-neutral code intelligence priming context. Kept short — it is
 * injected once per session as advisory guidance, not a per-turn reminder.
 */
export function primerContext(
  provider: CodeIntelligenceProvider = "serena",
): string {
  if (provider === "gortex") {
    return [
      "[OMA GORTEX PRIMER]",
      "For code work, use Gortex MCP tools for code search, navigation, impact, contracts and edits.",
      "A PreToolUse hook guards native Grep, Glob and recursive shell search. Searches confined to confirmed provider exclusions or paths outside this project are allowed.",
      "Load deferred tools before use. Native search is only for paths outside this project or ignored paths. If Gortex MCP tools are absent from this session or time out, do not retry them; list tracked project paths with `git ls-files` and use scoped `Read` or non-recursive single-file `grep -n` reads.",
    ].join("\n");
  }
  return [
    "[OMA SERENA PRIMER]",
    "Load deferred Serena tools and call `initial_instructions` once to get a session ID.",
    'Use `serena_repl` with that ID. Discover APIs with `s.info("fs", "lsp", "edit")` and return the last Python expression. Batch related operations when useful.',
    "Use `s.fs.find_file` for paths, `s.fs.search_for_pattern` for content, and `s.lsp.find_symbol` or `s.lsp.get_symbols_overview` for symbols. Native searches confined to confirmed provider exclusions or paths outside this project are allowed by the PreToolUse guard.",
    'Write Python in the `code` argument and let the MCP client handle JSON escaping. For regexes with double quotes, use a single-quoted raw string such as `s.fs.search_for_pattern(r\'"packages/\\*"\', relative_path="pyproject.toml")`.',
    "For broad searches, keep `hits = s.fs.search_for_pattern(...)` in the REPL. Return `len(hits)` and a bounded page such as `[(m.source_file_path, m.to_display_string()[:400]) for m in hits.matches[:20]]`. Use later slices of the same result as needed.",
    "If Serena MCP tools are absent from this session or time out, do not retry them; list tracked project paths with `git ls-files` and use scoped `Read` or non-recursive single-file `grep -n` reads. Native search is only for paths outside this project or ignored paths.",
  ].join("\n");
}

// ── Pure handler (canonical ABI) ─────────────────────────────

/**
 * Pure decision function — injects the code intelligence primer on the first
 * prompt of an activated project's session, else returns null.
 * `ctx.cwd` must be the resolved OMA project root.
 */
export async function run(
  input: HookInput,
  ctx: HandlerCtx,
): Promise<HandlerResult | null> {
  if (input.kind !== "prompt") return null;

  const { cwd: projectDir, sid: sessionId = "unknown" } = ctx;

  const provider = detectCodeIntelligenceProvider(projectDir, ctx.config);
  if (!provider) return null;
  if (isCodeIntelligenceUnavailable(projectDir, provider)) return null;

  // Compaction keeps the session id, so the session-once claim would skip
  // exactly the turn that just lost the primer from context — force re-inject.
  const forced = input.source === "compact";
  if (!claimSession(projectDir, sessionId) && !forced) return null;

  return { type: "context", additionalContext: primerContext(provider) };
}
