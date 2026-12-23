/**
 * oh-my-agent — Command Code (commandcode.ai) mod bridge.
 *
 * SSOT source. `oma emit --target commandcode-mod` copies this file to
 * `commandcode-mod/mods/oma.ts`, the entry `package.json#commandcode.mods`
 * lists, so `cmd mods add oh-my-agent-commandcode` (or a local path) loads it.
 *
 * Command Code's settings-file hooks (`.agents/hooks/variants/commandcode.json`)
 * cover SessionStart / PostToolUse / Stop only — there is no prompt-submit
 * hook. A mod sees the full lifecycle through `cmd.hooks({...})`, so this
 * bridge maps the Command Code ModApi hooks onto oma events, one call of the
 * installed CLI (`oma hook run --raw`) each.
 *
 * Dependency-free: no `@commandcode/harness` import (the types are bundled
 * with the CLI, not installable), and the ModApi shape is satisfied
 * structurally. Fail-open everywhere: a missing `oma` binary, a timeout or
 * malformed output leaves the host unchanged. Command Code also catches a
 * throwing hook (`mod_error`), so nothing here can crash a session.
 *
 * Hook mapping:
 *   transformInput        ← UserPromptSubmit
 *       Stashes the context returned for the typed prompt. Returns `{action: "continue"}` — the prompt
 *       itself is never rewritten.
 *   appendSystemPrompt    ← context injection
 *       Appends the stashed session-start and prompt context to the system
 *       prompt. The value only changes when a new prompt is typed or a session
 *       starts, so it stays byte-stable across the rounds of one run (the
 *       provider prompt cache keys off the bytes).
 *   onSessionStart        ← SessionStart
 *       Stashes the context returned for the session start.
 *   beforeToolCall        ← PreToolUse (shell_command only)
 *       scm-guard first: a deny becomes `{block: true, additionalContext}`
 *       (the reason becomes the tool result the model sees). Then test-filter
 *       rewrites test-runner invocations via `{input: {...input, command}}`.
 *   afterToolCall         ← PostToolUse (skill-route, observation only)
 *       Records a skill load: `activate_skill`, or a SKILL.md read through
 *       `read_file` / `read_multiple_files` / `shell_command`. Never alters the
 *       result. A project whose settings-file PostToolUse hook also runs
 *       skill-route records the load once: routes dedup per vendor session.
 *   onStop                ← Stop (persistent-mode)
 *       Runs persistent-mode; a block decision becomes `{continue: true,
 *       reason}` — Command Code's documented force-continue channel (capped at
 *       8 consecutive continuations by the host; persistent-mode's own
 *       reinforcement cap terminates first). The run-end hook cannot alter
 *       the result, so it is not used for this.
 */

import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

/** Command Code's shell tool (`cmd mods inspect` and the bundled examples). */
const SHELL_TOOLS = new Set(["shell_command", "bash"]);

/** Tools that can load a skill: the native skill tool, file reads, shell. */
const SKILL_LOAD_TOOLS = new Set([
  "activate_skill",
  "read_file",
  "read_multiple_files",
  ...SHELL_TOOLS,
]);

// ── Structural ModApi subset ──────────────────────────────────

type TransformInputResult =
  | { action: "continue" }
  | { action: "transform"; text: string }
  | { action: "handled"; message?: string };

interface BeforeToolCallResult {
  block?: boolean;
  additionalContext?: string;
  input?: Record<string, unknown>;
}

interface OmaModHooks {
  transformInput?: (args: {
    text: string;
  }) =>
    | TransformInputResult
    | undefined
    | Promise<TransformInputResult | undefined>;
  appendSystemPrompt?: (args: {
    state?: unknown;
  }) => string | undefined | Promise<string | undefined>;
  onSessionStart?: (args: { source?: string }) => void | Promise<void>;
  beforeToolCall?: (args: {
    toolCallId?: string;
    toolName: string;
    input: Record<string, unknown>;
    state?: unknown;
  }) =>
    | BeforeToolCallResult
    | undefined
    | Promise<BeforeToolCallResult | undefined>;
  afterToolCall?: (args: {
    toolCallId?: string;
    toolName: string;
    input: Record<string, unknown>;
    isError?: boolean;
    state?: unknown;
  }) => undefined | Promise<undefined>;
  onStop?: (args: {
    state?: unknown;
    stopReason?: string;
    turnNumber?: number;
    lastAssistantText?: string;
  }) =>
    | { continue?: boolean; reason?: string }
    | undefined
    | Promise<{ continue?: boolean; reason?: string } | undefined>;
}

/** The ModApi members this bridge touches; the real `ModApi` is a superset. */
export interface OmaModApi {
  cwd?: string;
  hooks: (hooks: OmaModHooks) => unknown;
  on?: (
    event: string,
    handler: (event: Record<string, unknown>) => void,
  ) => unknown;
}

// ── Subprocess dispatch ───────────────────────────────────────

/** The result of an oma hook event; `type` says which fields are set. */
interface HookResult {
  type?: "context" | "mutate" | "block";
  additionalContext?: string;
  updatedInput?: { command?: string };
  reason?: string;
}

/** test-filter finds `filter-test-output.sh` in the package root. */
function bridgeEnv(): NodeJS.ProcessEnv {
  try {
    const dir = fileURLToPath(new URL("..", import.meta.url));
    return { OMA_HOOK_BRIDGE_DIR: dir };
  } catch {
    return {};
  }
}

/**
 * Run one event through the installed CLI. Null when no handler has anything
 * to say, and on any failure: a broken hook must never block the agent. The
 * time limit covers the handlers' own (25s for a stop gate, 20s for a merge
 * check), so oma stops a slow one and not this bridge.
 */
function omaHook(
  event: string,
  payload: Record<string, unknown>,
  cwd: string,
): HookResult | null {
  try {
    const bin = process.env.OMA_BIN || "oma";
    // Windows starts `oma.cmd`, which npm installs, only through the shell: as
    // a bare name or as a path. The arguments are fixed literals.
    const shell =
      process.platform === "win32" &&
      (!/[\\/]/.test(bin) || /\.(?:cmd|bat)$/i.test(bin));
    const { stdout } = spawnSync(
      shell ? `"${bin}"` : bin,
      ["hook", "run", "--vendor", "commandcode", "--event", event, "--raw"],
      {
        input: JSON.stringify({ ...payload, cwd }),
        cwd,
        encoding: "utf-8",
        timeout: ["PreToolUse", "Stop"].includes(event) ? 40_000 : 15_000,
        maxBuffer: 4 * 1024 * 1024,
        env: { ...process.env, ...bridgeEnv() },
        shell,
      },
    );
    return stdout ? (JSON.parse(stdout) as HookResult) : null;
  } catch {
    return null;
  }
}

// ── Mod factory ───────────────────────────────────────────────

/**
 * oh-my-agent Command Code mod.
 *
 * @satisfies ModFactory
 */
export default function omaMod(cmd: OmaModApi): void {
  const cwd = cmd.cwd || process.cwd();

  // The host session id arrives on `run_start` (and `session_start`), which
  // fire AFTER the first transformInput. persistent-mode state is keyed by
  // session, so the id is locked at first dispatch: a real id learned before
  // then wins, otherwise a per-process fallback keeps every handler of this
  // session on one key.
  const fallbackSessionId = `commandcode-${process.pid}-${Date.now().toString(36)}`;
  let hostSessionId = "";
  let lockedSessionId = "";
  const sessionId = (): string => {
    if (!lockedSessionId) lockedSessionId = hostSessionId || fallbackSessionId;
    return lockedSessionId;
  };
  const learnSessionId = (event: Record<string, unknown>): void => {
    const id = event.sessionId;
    if (typeof id === "string" && id && !hostSessionId) hostSessionId = id;
  };
  try {
    cmd.on?.("run_start", learnSessionId);
    cmd.on?.("session_start", learnSessionId);
  } catch {
    // Observation only — never fail the factory.
  }

  let sessionContext = "";
  let promptContext = "";

  cmd.hooks({
    onSessionStart: ({ source }) => {
      sessionContext =
        omaHook(
          "SessionStart",
          { prompt: "", sessionId: sessionId(), ...(source ? { source } : {}) },
          cwd,
        )?.additionalContext ?? "";
    },

    transformInput: ({ text }) => {
      // Overwrite — even with "" — so a previous prompt's context is never
      // re-injected for this one.
      promptContext =
        omaHook(
          "UserPromptSubmit",
          { prompt: text, sessionId: sessionId() },
          cwd,
        )?.additionalContext ?? "";
      return { action: "continue" };
    },

    appendSystemPrompt: () => {
      const joined = [sessionContext, promptContext]
        .filter(Boolean)
        .join("\n\n");
      return joined || undefined;
    },

    beforeToolCall: ({ toolName, input }) => {
      if (!SHELL_TOOLS.has(toolName)) return undefined;
      const command = input?.command;
      if (typeof command !== "string" || !command) return undefined;
      const result = omaHook(
        "PreToolUse",
        {
          tool_name: "Bash",
          tool_input: { command },
          sessionId: sessionId(),
        },
        cwd,
      );
      if (result?.type === "block") {
        return {
          block: true,
          additionalContext: result.reason ?? "Blocked by oma scm-guard.",
        };
      }
      const updated = result?.updatedInput?.command;
      if (updated && updated !== command) {
        return { input: { ...input, command: updated } };
      }
      return undefined;
    },

    afterToolCall: ({ toolName, input, isError }) => {
      if (isError || !SKILL_LOAD_TOOLS.has(toolName)) return undefined;
      // Spawn only for a skill tool or an input that names a SKILL.md.
      if (toolName !== "activate_skill") {
        try {
          if (!JSON.stringify(input ?? {}).includes("SKILL.md")) {
            return undefined;
          }
        } catch {
          return undefined;
        }
      }
      omaHook(
        "PostToolUse",
        {
          tool_name: toolName,
          tool_input: input ?? {},
          sessionId: sessionId(),
        },
        cwd,
      );
      return undefined;
    },

    onStop: ({ lastAssistantText }) => {
      const result = omaHook(
        "Stop",
        {
          sessionId: sessionId(),
          ...(lastAssistantText ? { response: lastAssistantText } : {}),
        },
        cwd,
      );
      if (result?.type !== "block") return undefined;
      const reason =
        result.reason ||
        "The active OMA workflow is not complete. Continue executing it.";
      return { continue: true, reason };
    },
  });
}
