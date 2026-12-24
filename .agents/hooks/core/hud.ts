#!/usr/bin/env bun
/**
 * oh-my-agent — HUD
 *
 * Lightweight status display for Claude Code / Qwen Code / agy (statusLine):
 * stdin = vendor payload, stdout = ANSI text consumed by the native
 * status-line renderer. Field names line up across vendors; vendor-specific
 * extras are best-effort.
 *
 * Set `OMA_HUD_DEBUG=1` to dump the raw stdin payload to
 * `<hookDir>/../last-hud-input.json` for schema reverse-engineering.
 */

import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { ModeState } from "./types.ts";

// ── ANSI Colors ───────────────────────────────────────────────

const dim = (s: string) => `\x1b[2m${s}\x1b[22m`;
const bold = (s: string) => `\x1b[1m${s}\x1b[22m`;
const green = (s: string) => `\x1b[32m${s}\x1b[39m`;
const yellow = (s: string) => `\x1b[33m${s}\x1b[39m`;
const red = (s: string) => `\x1b[31m${s}\x1b[39m`;
const cyan = (s: string) => `\x1b[36m${s}\x1b[39m`;

function colorByThreshold(value: number, text: string): string {
  if (value >= 85) return red(text);
  if (value >= 70) return yellow(text);
  return green(text);
}

// ── Stdin ─────────────────────────────────────────────────────

interface RateLimit {
  used_percentage?: number;
  resets_at?: string;
}

interface StatuslineStdin {
  cwd?: string;
  /** Claude / Qwen: the session the statusline is drawn for. */
  session_id?: string;
  model?: string | { id?: string; display_name?: string; name?: string };
  context_window?: {
    context_window_size?: number;
    used_percentage?: number;
    // agy 1.0.0 StatusLine adds these — Claude does not.
    total_input_tokens?: number;
    total_output_tokens?: number;
  };
  cost?: {
    total_cost_usd?: number;
    total_lines_added?: number;
    total_lines_removed?: number;
    total_duration_ms?: number;
  };
  rate_limits?: {
    five_hour?: RateLimit;
    seven_day?: RateLimit;
  };
  // Qwen Code statusLine fields (git branch + line metrics live under
  // different keys than Claude/agy). Schema: qwen-code statusLine docs.
  git?: { branch?: string };
  metrics?: {
    files?: { total_lines_added?: number; total_lines_removed?: number };
  };
  // agy StatusLine fields (snake_case; Antigravity hides $cost / rate-limits).
  // Schema: antigravity.google StatusLine "Available JSON fields".
  agent_state?: string;
  sandbox?: { enabled?: boolean; allow_network?: boolean };
  product?: string;
  conversation_id?: string;
  workspace?: { current_dir?: string; project_dir?: string };
  vcs?: { type?: string; branch?: string; client?: string; dirty?: boolean };
  agent?: { name?: string };
  subagents?: Array<{ name?: string; role?: string; status?: string }>;
  background_tasks?: Array<{ name?: string; status?: string; index?: number }>;
  pending_input_count?: number;
  tool_confirmation_pending?: boolean;
  /** Qwen Code: present only while vim keybindings are enabled. */
  vim?: { mode?: string };
  terminal_width?: number;
}

async function readStdin(
  timeoutMs = STDIN_TIMEOUT_MS,
): Promise<StatuslineStdin> {
  // Some vendors (notably agy) spawn the statusline without closing the stdin
  // pipe; a synchronous readFileSync(0) then blocks until the vendor's
  // statusline timeout SIGKILLs the process. Read asynchronously and give up
  // after timeoutMs, letting main() fall back to a payload-less line.
  const read = (async () => {
    const chunks: Buffer[] = [];
    for await (const chunk of process.stdin) {
      chunks.push(chunk as Buffer);
    }
    const raw = Buffer.concat(chunks).toString("utf-8");
    maybeDumpDebugPayload(raw);
    try {
      return JSON.parse(raw) as StatuslineStdin;
    } catch {
      return {};
    }
  })();

  let timer: ReturnType<typeof setTimeout> | undefined;
  const timeout = new Promise<never>((_, reject) => {
    timer = setTimeout(() => reject(new Error("stdin timeout")), timeoutMs);
  });

  try {
    return await Promise.race([read, timeout]);
  } finally {
    clearTimeout(timer);
  }
}

/** Max time to wait for the vendor to deliver (and close) the stdin payload. */
const STDIN_TIMEOUT_MS = 800;

/**
 * When `OMA_HUD_DEBUG=1`, capture the raw stdin payload to a sibling file so
 * vendor-specific schemas can be reverse-engineered (notably agy's StatusLine,
 * which has no public docs at v1.0.0). Best-effort — failures are swallowed.
 */
function maybeDumpDebugPayload(raw: string): void {
  if (process.env.OMA_HUD_DEBUG !== "1" || !raw) return;
  try {
    const target = join(
      import.meta.dirname ?? process.cwd(),
      "..",
      "last-hud-input.json",
    );
    writeFileSync(target, `${raw.trim()}\n`, "utf-8");
  } catch {
    // intentionally silent
  }
}

// ── Active Workflow Detection ─────────────────────────────────

/** Without a sign of life for this long, a workflow is no longer shown. */
const SILENT_WORKFLOW_MS = 2 * 60 * 60 * 1000;

/**
 * The persistent workflow to show. With a session id (Claude/Qwen
 * `session_id`, agy `conversation_id`) only that session's state file counts,
 * so a concurrent session's workflow never appears here. Each file is judged
 * on its own: one corrupt or half-written file cannot hide the others.
 */
export function getActiveWorkflow(
  projectDir: string,
  sessionId?: string,
): ModeState | null {
  const stateDir = join(projectDir, ".agents", "state");
  if (!existsSync(stateDir)) return null;

  let files: string[];
  try {
    files = readdirSync(stateDir);
  } catch {
    return null;
  }
  const sessionSuffix = sessionId ? `-state-${sessionId}.json` : null;
  for (const file of files) {
    if (!file.endsWith(".json") || !file.includes("-state-")) continue;
    if (sessionSuffix && !file.endsWith(sessionSuffix)) continue;
    let state: ModeState;
    try {
      state = JSON.parse(readFileSync(join(stateDir, file), "utf-8"));
    } catch {
      continue;
    }
    if (!state || typeof state.workflow !== "string") continue;
    const lastMs = Date.parse(state.lastActiveAt ?? state.activatedAt);
    if (!Number.isFinite(lastMs)) continue;
    if (Date.now() - lastMs > SILENT_WORKFLOW_MS) continue;
    return state;
  }
  return null;
}

function statuslineSessionId(input: StatuslineStdin): string | undefined {
  const id =
    input.session_id ??
    input.conversation_id ??
    (process.env.OMA_HUD_VENDOR === "qoder"
      ? process.env.QODER_SESSION_ID
      : undefined);
  return typeof id === "string" && id.trim() ? id : undefined;
}

// ── Model Name Shortener ──────────────────────────────────────

export function shortModel(model?: StatuslineStdin["model"]): string {
  const value =
    typeof model === "string"
      ? model
      : model?.display_name || model?.name || model?.id;
  const name = typeof value === "string" ? value : "";
  if (!name) return "";
  // Claude: "Claude Opus 4.6 (1M context)" → "Opus 4.6"
  const claude = name.match(/(Opus|Sonnet|Haiku)[\s.]*([\d.]*)/i);
  if (claude) return `${claude[1]}${claude[2] ? ` ${claude[2]}` : ""}`;
  // Gemini / agy: "Gemini 3.6 Flash (High)" or "Gemini 2.5 Flash Lite" → "Gemini 3.6 Flash"
  const gemini = name.match(
    /(Gemini)\s+([\d.]+)\s+(Flash\s+Lite|Pro|Flash|Ultra|Nano|Thinking|Argon)/i,
  );
  if (gemini) return `${gemini[1]} ${gemini[2]} ${gemini[3]}`;
  // Gemini / agy slug: "antigravity/gemini-3.6-flash" or "gemini-2.5-flash-lite"
  const geminiSlug = name.match(
    /gemini-([\d.]+)-(flash-lite|pro|flash|ultra|nano|thinking|argon)/i,
  );
  if (geminiSlug) {
    const type = geminiSlug[2] ?? "";
    const capType = type
      .split("-")
      .map((part) => part.charAt(0).toUpperCase() + part.slice(1).toLowerCase())
      .join(" ");
    return `Gemini ${geminiSlug[1]} ${capType}`;
  }
  return name.split("/").pop()?.slice(0, 20) || "";
}

// ── Rate Limit Helpers ───────────────────────────────────────

function formatCountdown(resetsAt: string): string {
  const remaining = new Date(resetsAt).getTime() - Date.now();
  if (remaining <= 0) return "";
  const h = Math.floor(remaining / 3_600_000);
  const m = Math.floor((remaining % 3_600_000) / 60_000);
  return h > 0 ? `${h}h${m}m` : `${m}m`;
}

function formatRateLimit(label: string, rl?: RateLimit): string | null {
  if (!rl || rl.used_percentage == null) return null;
  const pct = Math.round(rl.used_percentage);
  const countdown = rl.resets_at ? formatCountdown(rl.resets_at) : "";
  const text = countdown
    ? `${label}:${pct}%(${countdown})`
    : `${label}:${pct}%`;
  return colorByThreshold(pct, text);
}

function formatTokens(n: number): string {
  if (n < 1000) return `${n}`;
  if (n < 1_000_000) return `${(n / 1000).toFixed(n < 10_000 ? 1 : 0)}k`;
  return `${(n / 1_000_000).toFixed(1)}M`;
}

// ── Claude / agy statusline ───────────────────────────────────

export function buildClaudeStatusline(input: StatuslineStdin): string {
  const projectDir =
    (process.env.OMA_HUD_VENDOR === "qoder"
      ? input.cwd ||
        process.env.QODER_PROJECT_DIR ||
        process.env.QODER_WORKING_DIR
      : undefined) ||
    process.env.CLAUDE_PROJECT_DIR ||
    process.env.QWEN_PROJECT_DIR ||
    input.workspace?.project_dir ||
    input.cwd ||
    input.workspace?.current_dir ||
    process.cwd();
  const parts: string[] = [];

  // 1. OMA label
  parts.push(bold(cyan("[OMA]")));

  // 2. Model
  const model = shortModel(input.model);
  if (model) parts.push(dim(model));

  // 2b. Qwen Code vim mode (absent unless vim keybindings are enabled).
  if (input.vim?.mode) parts.push(dim(`vim:${input.vim.mode}`));

  // 3. Context %
  const ctxPct = input.context_window?.used_percentage;
  if (typeof ctxPct === "number" && Number.isFinite(ctxPct)) {
    parts.push(colorByThreshold(ctxPct, `ctx:${Math.round(ctxPct)}%`));
  }

  // 4. Session cost (Claude)
  const cost = input.cost?.total_cost_usd;
  if (cost != null && cost > 0) {
    parts.push(dim(`$${cost.toFixed(2)}`));
  }

  // 5. Rate limits (Claude)
  const rl5 = formatRateLimit("5h", input.rate_limits?.five_hour);
  const rl7 = formatRateLimit("7d", input.rate_limits?.seven_day);
  if (rl5 || rl7) {
    parts.push([rl5, rl7].filter(Boolean).join(dim(" ")));
  }

  // 6. Lines changed (vendor-provided only; agy doesn't track this and we
  //    intentionally don't synthesize from git — keep what the vendor knows).
  const added =
    input.cost?.total_lines_added ?? input.metrics?.files?.total_lines_added;
  const removed =
    input.cost?.total_lines_removed ??
    input.metrics?.files?.total_lines_removed;
  if (added || removed) {
    const diffParts: string[] = [];
    if (added) diffParts.push(green(`+${added}`));
    if (removed) diffParts.push(red(`-${removed}`));
    parts.push(diffParts.join(dim("/")));
  }

  // 7. agy StatusLine signals (presence-guarded; Claude payloads omit these).
  //    git branch (+dirty marker), live agent state, active subagents,
  //    background tasks, queued inputs, and a pending tool-confirmation flag.
  const branch = input.vcs?.branch ?? input.git?.branch;
  if (branch) {
    parts.push(dim(`⎇ ${branch}${input.vcs?.dirty ? "*" : ""}`));
  }
  if (input.agent_state && input.agent_state !== "idle") {
    parts.push(yellow(input.agent_state));
  }
  const subagentCount = input.subagents?.length ?? 0;
  if (subagentCount > 0) {
    parts.push(cyan(`subagents:${subagentCount}`));
  }
  const backgroundCount = input.background_tasks?.length ?? 0;
  if (backgroundCount > 0) {
    parts.push(yellow(`bg:${backgroundCount}`));
  }
  if (
    typeof input.pending_input_count === "number" &&
    input.pending_input_count > 0
  ) {
    parts.push(dim(`queue:${input.pending_input_count}`));
  }
  if (input.tool_confirmation_pending) {
    parts.push(yellow("confirm?"));
  }
  if (input.sandbox?.enabled) {
    parts.push(dim("sandbox"));
  }

  // 8. Active workflow (this session's only, when the vendor says which)
  const workflow = getActiveWorkflow(projectDir, statuslineSessionId(input));
  if (workflow) {
    parts.push(yellow(`${workflow.workflow}:${workflow.reinforcementCount}`));
  }

  // 9. Tokens (agy exposes these; Claude usually does not). Keep this last
  // because the token string is visually noisy and mostly informational.
  const inTok = input.context_window?.total_input_tokens ?? 0;
  const outTok = input.context_window?.total_output_tokens ?? 0;
  if (inTok > 0 || outTok > 0) {
    parts.push(dim(`tok:${formatTokens(inTok)}↑${formatTokens(outTok)}↓`));
  }

  return parts.join(dim(" │ "));
}

// ── Main ──────────────────────────────────────────────────────

async function main() {
  let out: string;
  try {
    out = buildClaudeStatusline(await readStdin());
  } catch {
    // stdin timed out — a payload-less line beats a killed statusline
    out = buildClaudeStatusline({});
  }
  // Exit explicitly: after a timeout the pending stdin read would otherwise
  // keep the event loop (and the process) alive.
  process.stdout.write(out, () => process.exit(0));
}

if (import.meta.main) {
  void main();
}
