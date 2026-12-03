#!/usr/bin/env bun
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

import {
  existsSync,
  mkdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { agyConversationId, readAgyPrompt } from "./agy-input.ts";
import { makePromptOutput } from "./hook-output.ts";
import { normalizePromptInput } from "./prompt-input.ts";
import type {
  HandlerCtx,
  HandlerResult,
  HookConfig,
  HookInput,
} from "./types.ts";
import { detectVendorFromInput, getProjectDir } from "./vendor-detect.ts";

const SESSION_TTL_MS = 60 * 60 * 1000;
export const UNAVAILABLE_TTL_MS = 15 * 60 * 1000;

export type CodeIntelligenceProvider = "serena" | "gortex";

// ── Provider Detection ────────────────────────────────────────

/**
 * Read a scalar `providers.<key>` value from oma-config yaml content without a
 * yaml dependency (core handlers must stay standalone). Returns the lowercased
 * value with trailing comments stripped, or null when absent.
 */
export function readProvidersValueFromYaml(
  content: string,
  key: string,
): string | null {
  const lines = content.split(/\r?\n/);
  const start = lines.findIndex((l) => /^providers:\s*(#.*)?$/.test(l));
  if (start === -1) return null;
  const keyRe = new RegExp(`^\\s+${key}:\\s*(\\S.*)$`);
  for (let i = start + 1; i < lines.length; i++) {
    const line = lines[i] ?? "";
    if (/^\s*(#|$)/.test(line)) continue;
    if (!/^\s/.test(line)) break;
    const match = line.match(keyRe)?.[1];
    if (match) {
      return match
        .replace(/#.*$/, "")
        .trim()
        .replace(/^["']|["']$/g, "")
        .toLowerCase();
    }
  }
  return null;
}

function readCodeIntelligenceFromYaml(
  content: string,
): CodeIntelligenceProvider | null {
  const val = readProvidersValueFromYaml(content, "code_intelligence");
  if (val === "gortex" || val === "serena") return val;
  return null;
}

/**
 * `providers.<key>` from the config `oma hook run` loaded, normalized like
 * the YAML reader (lowercased; booleans as "true" / "false").
 */
function readProvidersValueFromConfig(
  config: HookConfig,
  key: string,
): string | null {
  const providers = config.providers;
  if (!providers || typeof providers !== "object" || Array.isArray(providers)) {
    return null;
  }
  const value = (providers as Record<string, unknown>)[key];
  if (typeof value === "boolean") return String(value);
  return typeof value === "string" ? value.trim().toLowerCase() : null;
}

/**
 * Resolves the selected code-intelligence provider.
 * Uses `config` (CUE / local overlay aware, from `oma hook run`) when given,
 * otherwise oma-config.local.yaml and oma-config.yaml; falls back to
 * detecting .serena/project.yml.
 */
export function detectCodeIntelligenceProvider(
  projectDir: string,
  config?: HookConfig,
): CodeIntelligenceProvider | null {
  if (config) {
    const val = readProvidersValueFromConfig(config, "code_intelligence");
    if (val === "gortex" || val === "serena") return val;
  } else {
    for (const rel of [
      join(".agents", "oma-config.local.yaml"),
      join(".agents", "oma-config.yaml"),
    ]) {
      const p = join(projectDir, rel);
      if (existsSync(p)) {
        try {
          const val = readCodeIntelligenceFromYaml(readFileSync(p, "utf-8"));
          if (val) return val;
        } catch {
          // fall open
        }
      }
    }
  }
  if (existsSync(join(projectDir, ".serena", "project.yml"))) {
    return "serena";
  }
  return null;
}

/**
 * Backward-compatible helper: true when Serena is the active provider.
 */
export function isSerenaProject(projectDir: string): boolean {
  return detectCodeIntelligenceProvider(projectDir) === "serena";
}

export type CodeIntelligenceGuardMode = "block" | "off";

/**
 * Resolves `providers.code_intelligence_guard` (oma-config.local.yaml wins
 * over oma-config.yaml). `block` (default) makes code-intelligence-guard deny
 * native search tool calls while a provider is configured; `off` disables the
 * guard and leaves the primer advisory-only.
 */
export function detectCodeIntelligenceGuardMode(
  projectDir: string,
  config?: HookConfig,
): CodeIntelligenceGuardMode {
  if (config) {
    const val = readProvidersValueFromConfig(config, "code_intelligence_guard");
    return val === "off" || val === "false" || val === "warn" ? "off" : "block";
  }
  for (const rel of [
    join(".agents", "oma-config.local.yaml"),
    join(".agents", "oma-config.yaml"),
  ]) {
    const p = join(projectDir, rel);
    if (!existsSync(p)) continue;
    try {
      const val = readProvidersValueFromYaml(
        readFileSync(p, "utf-8"),
        "code_intelligence_guard",
      );
      if (val === "off" || val === "false" || val === "warn") return "off";
      if (val === "block" || val === "true") return "block";
    } catch {
      // fall open to the default
    }
  }
  return "block";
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

interface UnavailableEntry {
  at: number;
  reason: string;
}

interface UnavailableState {
  providers: Partial<Record<CodeIntelligenceProvider, UnavailableEntry>>;
}

function getUnavailablePath(projectDir: string): string {
  return join(
    projectDir,
    ".agents",
    "state",
    "code-intelligence-unavailable.json",
  );
}

function readUnavailableState(projectDir: string): UnavailableState {
  const p = getUnavailablePath(projectDir);
  if (!existsSync(p)) return { providers: {} };
  try {
    const parsed = JSON.parse(readFileSync(p, "utf-8"));
    if (
      parsed &&
      typeof parsed === "object" &&
      parsed.providers &&
      typeof parsed.providers === "object" &&
      !Array.isArray(parsed.providers)
    ) {
      return parsed as UnavailableState;
    }
  } catch {
    // corrupted — treat as empty
  }
  return { providers: {} };
}

/**
 * Records a short-lived unavailability marker for a code-intelligence provider
 * (e.g. daemon startup failure) so hooks fail open instead of deadlocking.
 */
export function recordCodeIntelligenceUnavailable(
  projectDir: string,
  provider: CodeIntelligenceProvider,
  reason: string,
  now: number = Date.now(),
): void {
  const p = getUnavailablePath(projectDir);
  const state = readUnavailableState(projectDir);
  for (const [key, entry] of Object.entries(state.providers)) {
    if (
      !entry ||
      typeof entry.at !== "number" ||
      now - entry.at > UNAVAILABLE_TTL_MS
    ) {
      delete state.providers[key as CodeIntelligenceProvider];
    }
  }
  state.providers[provider] = { at: now, reason };
  try {
    mkdirSync(dirname(p), { recursive: true });
    writeFileSync(p, JSON.stringify(state, null, 2));
  } catch {
    // failing open is acceptable
  }
}

/**
 * Clears the unavailability marker for a single provider, or removes the
 * marker file entirely when `provider` is omitted.
 */
export function clearCodeIntelligenceUnavailable(
  projectDir: string,
  provider?: CodeIntelligenceProvider,
): void {
  const p = getUnavailablePath(projectDir);
  if (!existsSync(p)) return;
  try {
    if (!provider) {
      rmSync(p, { force: true });
      return;
    }
    const state = readUnavailableState(projectDir);
    delete state.providers[provider];
    if (Object.keys(state.providers).length === 0) {
      rmSync(p, { force: true });
    } else {
      writeFileSync(p, JSON.stringify(state, null, 2));
    }
  } catch {
    // ignore cleanup failures
  }
}

/**
 * Returns true when the given provider is marked unavailable within TTL
 * (15 minutes) or `OMA_CODE_INTELLIGENCE_UNAVAILABLE=1` is set.
 */
export function isCodeIntelligenceUnavailable(
  projectDir: string,
  provider: CodeIntelligenceProvider,
  now: number = Date.now(),
): boolean {
  if (process.env.OMA_CODE_INTELLIGENCE_UNAVAILABLE === "1") return true;
  const state = readUnavailableState(projectDir);
  const entry = state.providers[provider];
  if (!entry || typeof entry.at !== "number") return false;
  return now - entry.at <= UNAVAILABLE_TTL_MS;
}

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

// ── Standalone entry (pi subprocess / direct bun invocation) ──

function getSessionId(input: Record<string, unknown>): string {
  return (
    (input.sessionId as string) ||
    (input.session_id as string) ||
    agyConversationId(input) ||
    "unknown"
  );
}

export async function runStandAlone() {
  const raw = readFileSync(0, "utf-8");
  let input: Record<string, unknown>;
  try {
    input = JSON.parse(raw);
  } catch {
    process.exit(0);
  }

  const vendor = detectVendorFromInput(input, "prompt", import.meta.filename);
  const projectDir = getProjectDir(vendor, input);
  const sessionId = getSessionId(input);
  let prompt = normalizePromptInput(input.prompt);

  // agy's PreInvocation stdin carries no `prompt`; recover it and only act on
  // the first invocation of a turn.
  if (vendor === "antigravity" && !prompt) {
    const invocationNum = input.invocationNum;
    if (typeof invocationNum === "number" && invocationNum > 1) process.exit(0);
    prompt = readAgyPrompt(input.transcriptPath, input.lastUserInput);
  }

  const hookInput: HookInput = { kind: "prompt", prompt, cwd: projectDir };
  const ctx: HandlerCtx = { vendor, cwd: projectDir, sid: sessionId };

  const result = await run(hookInput, ctx);
  if (result && result.type === "context") {
    process.stdout.write(makePromptOutput(vendor, result.additionalContext));
  }
  process.exit(0);
}

if (import.meta.main) {
  runStandAlone().catch(() => process.exit(0));
}
