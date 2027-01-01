// Hook-runtime types shared across Claude Code, Codex CLI, Cursor,
// and the other host CLIs in VENDORS. Functions live in `fs-utils.ts` and
// `hook-output.ts`; this file is types-only. The `Vendor` type is derived
// from the `VENDORS` runtime constant in `constants.ts` so the two stay
// in sync.
//
// This file is the SSOT for canonical handler contracts (HookInput,
// HandlerResult, HandlerCtx). It is self-contained — no imports
// from `apps/cli/` — so that both `apps/cli/` and the `.agents/hooks/core/` handlers
// can import from here without creating a circular dependency.
// `apps/cli/commands/hook/types.ts` re-exports these symbols plus the dispatch
// envelope types (HookRequest, HookResponse).

import type { VENDORS } from "./constants.ts";

export type Vendor = (typeof VENDORS)[number];

/**
 * Optional goal contract for a persistent workflow (design-prime-agent-adoption
 * Track B). Written by `oma goal set`; read by the persistent-mode Stop hook.
 */
export interface ModeGoal {
  /** Human description of the objective. Informational only. */
  description?: string;
  budget?: {
    /**
     * Wall-clock budget in minutes, measured from `activatedAt`. When
     * exceeded the Stop hook deactivates the workflow and allows an honest
     * partial stop (machine verdict, not model discretion).
     */
    wallClockMinutes?: number;
  };
  completion?: {
    /**
     * Deterministic stop gate. MUST be an allowlist keyword ("typecheck" |
     * "test" | "lint") that maps to an existing package.json script; the hook
     * runs it as an argv array with no shell. Free-form strings are NEVER
     * executed — this value lives in an agent-writable state file, so
     * executing it verbatim would be an arbitrary-command-execution path
     * that bypasses the PreToolUse permission layer.
     */
    gate?: string;
  };
  /** The run ends without being complete. The next stop ends the workflow. */
  end?: {
    status: "partial" | "failed";
    /** What ended it, for the session record. */
    reason: string;
  };
}

export interface ModeState {
  workflow: string;
  sessionId: string;
  activatedAt: string;
  /** Last user message or Stop of the session; unset until the first one. */
  lastActiveAt?: string;
  /** Stops blocked since the last user message. */
  reinforcementCount: number;
  /** The last user message asked the agent to wait. */
  paused?: boolean;
  /**
   * L1 session id (`oma-…`) recorded at activation so the Stop hook can emit
   * gate.passed / gate.failed events onto the same events.jsonl trail.
   */
  omaSid?: string;
  /** The Stop hook has asked for the decisions that the run had not recorded. */
  decisionsAsked?: boolean;
  goal?: ModeGoal;
}

// ---------------------------------------------------------------------------
// Canonical handler contracts — design 019 (hook → oma hook canonical ABI).
// These are the types every centralized handler must use. They are canonical
// here (not in apps/cli/) so that the standalone pi subprocess scripts can import
// them without depending on apps/cli/.
// ---------------------------------------------------------------------------

/**
 * HookInput — normalised event payload delivered to each handler.
 * Discriminated on `kind`; produced by adapters.ts normalizeInput().
 */
export type HookInput =
  | {
      kind: "prompt";
      prompt: string;
      cwd: string;
      /**
       * SessionStart trigger source (claude: startup|resume|clear|compact).
       * `compact` lets session-once handlers (code-intelligence-primer, state-boundary)
       * force re-injection: compaction keeps the session id, so their normal
       * dedup would otherwise skip exactly the turn that lost the context.
       */
      source?: string;
    }
  | {
      kind: "pre_tool";
      toolName: string;
      toolInput: Record<string, unknown>;
      cwd: string;
      /** Role of the agent that calls the tool, on a host that names it. */
      agentType?: string;
    }
  | {
      kind: "post_tool";
      toolName: string;
      toolInput: Record<string, unknown>;
      /** Vendor tool result payload (claude: `tool_response`), when provided. */
      toolResponse?: Record<string, unknown>;
      cwd: string;
    }
  | {
      kind: "stop";
      cwd: string;
      /**
       * Assistant response / transcript text from the stop payload, if any.
       * Carries deactivation phrases ("workflow done") so persistent-mode can
       * deactivate via the central `oma hook run` path, matching the standalone path.
       */
      responseText?: string;
      /**
       * Whether a subagent, a background command or a wake-up that the session
       * set itself will wake it. Undefined on a host that does not say.
       */
      backgroundWork?: boolean;
    };

/**
 * HandlerResult — what a single handler may return.
 *
 * Forward-compatible with pi's .on() interception result:
 *   context  ↔  systemPrompt inject  (pi: before_agent_start → { systemPrompt })
 *   mutate   ↔  event.input rewrite  (pi: tool_call event.input mutation)
 *   block    ↔  block                (pi: block decision on tool_call / stop)
 */
export type HandlerResult =
  | {
      type: "context";
      additionalContext: string;
      /** pre_tool: only for the model. Other context is shown to the person too. */
      quiet?: boolean;
    }
  | {
      type: "mutate";
      updatedInput: Record<string, unknown>;
      /** pre_tool: informational context from other handlers in the chain. */
      additionalContext?: string;
      quiet?: boolean;
    }
  | { type: "block"; reason: string };

/**
 * Resolved project config (CUE + YAML + local overlay) as loaded by the CLI.
 * Structural on purpose: this file stays free of `apps/cli/` imports, and each
 * handler validates only the keys it reads.
 */
export type HookConfig = Record<string, unknown>;

/** Context passed to every handler alongside the normalized HookInput. */
export interface HandlerCtx {
  /** Output dialect / handler identity. */
  vendor: Vendor;
  /**
   * Host to record in state and telemetry when it differs from the dialect
   * `vendor`: Copilot and the opencode family (opencode, Kilo) run handlers
   * in the Claude dialect. Absent when host and dialect are the same.
   */
  host?: string;
  /** Resolved OMA project root (config and state live under its `.agents/`). */
  cwd: string;
  sid?: string;
  /**
   * Project config loaded once by `oma hook run` from `<cwd>/.agents/`. Absent
   * when the project has no config or loading failed; handlers then use their
   * built-in defaults.
   */
  config?: HookConfig;
}
