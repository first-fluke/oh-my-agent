/**
 * oh-my-agent — opencode (Sst opencode) plugin bridge.
 *
 * SSOT source. At install time `installOpencodePlugin` copies this file to
 * `.opencode/plugins/oma/oma.ts`, and `registerOpencodePlugin` adds it to
 * `.opencode/opencode.jsonc` (the nested subdir is invisible to opencode's
 * flat auto-discovery).
 *
 * opencode has no settings-file hooks: it loads in-process plugins whose
 * handlers get an `(input, output)` pair and MUTATE `output` (return values
 * are ignored). This bridge passes each event to `oma hook run --raw` and
 * applies the result.
 *
 * Intentionally dependency-free (no @opencode-ai/plugin import) so this file
 * works in any user project without requiring opencode as a dev dependency.
 * Handler and client shapes are satisfied structurally via inline types.
 *
 * Event mapping:
 *   chat.message                        ← UserPromptSubmit
 *       Extracts user text from output.parts and stashes the resulting
 *       workflow and handoff context per session (keyed by input.sessionID). The session id is
 *       forwarded because keyword-detector refuses to persist a workflow
 *       without one.
 *   experimental.chat.system.transform  ← context injection
 *       Peeks the stashed context for input.sessionID and pushes it onto
 *       output.system. Non-consuming: the stash is refreshed (or cleared)
 *       every chat.message, so re-injection across model calls in a turn is
 *       harmless and a chat.message→transform ordering assumption cannot
 *       permanently drop context.
 *   tool.execute.before                 ← PreToolUse (shell tool only)
 *       A block (scm-guard) throws, opencode's documented block mechanism
 *       (opencode.ai/docs/plugins); a rewrite (test-filter) goes back onto
 *       output.args.command.
 *       Known upstream caveat: plugin hooks do not intercept subagent tool
 *       calls (anomalyco/opencode#5894), so the guard covers the primary
 *       agent only.
 *   tool.execute.after                  ← PostToolUse (skill-route)
 *       Observation only: records a skill load (`skill` tool, or a SKILL.md
 *       read through `read` / `bash`). Needs `input.args` (opencode 1.1.62+,
 *       Kilo); never mutates the output.
 *   event: "session.idle"               ← Stop (BEST-EFFORT / re-entrant)
 *       Runs persistent-mode. If it returns a block decision, the workflow is
 *       still active: re-enter the loop by posting the block reason as a new
 *       prompt via client.session.prompt. Best-effort — any failure is
 *       swallowed. persistent-mode's own reinforcement cap (5) is the primary
 *       terminator; a per-session consecutive-idle counter is a runaway
 *       backstop only.
 */

import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

/** The shell tool: `bash` on opencode 1.x / Kilo, `shell` on opencode 2.x. */
const SHELL_TOOLS = new Set(["bash", "shell"]);

/**
 * Prefix of every persistent-mode reinforcement. The bridge posts it as a
 * prompt, so it comes back through chat.message; it is not a user turn.
 */
const REENTRY_SENTINEL = "[OMA PERSISTENT MODE:";

/**
 * Tools that can load a skill: the native `skill` tool, `read`, and the shell.
 */
const SKILL_LOAD_TOOLS = new Set(["skill", "read", ...SHELL_TOOLS]);

/** The result of an oma hook event; `type` says which fields are set. */
interface HookResult {
  type?: "context" | "mutate" | "block";
  additionalContext?: string;
  updatedInput?: { command?: string };
  reason?: string;
}

/** Bound to the global OMA home by a global install. */
const OMA_HOME = "" as string;

/**
 * test-filter finds `filter-test-output.sh` beside this file when it ships as
 * the `oh-my-agent-opencode` npm package, outside the project tree.
 */
function bridgeEnv(): NodeJS.ProcessEnv {
  try {
    const dir = fileURLToPath(new URL(".", import.meta.url));
    return { OMA_HOOK_BRIDGE_DIR: dir, ...(OMA_HOME && { OMA_HOME }) };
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
      ["hook", "run", "--vendor", "opencode", "--event", event, "--raw"],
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

/** Join the text parts of a chat.message output into the user's prompt text. */
function extractPromptText(output: {
  message?: unknown;
  parts?: Array<{ type?: string; text?: string }>;
}): string {
  const parts = Array.isArray(output.parts) ? output.parts : [];
  const texts = parts
    .filter((p) => p && p.type === "text" && typeof p.text === "string")
    .map((p) => p.text as string);
  if (texts.length > 0) return stripWrappingQuotes(texts.join("\n"));
  // Defensive fallback: some builds may surface text on the message object.
  const msg = output.message as { text?: unknown } | undefined;
  if (msg && typeof msg.text === "string") return stripWrappingQuotes(msg.text);
  return "";
}

/**
 * `opencode run "<prompt>"` delivers the part text wrapped in literal double
 * quotes (`"work: …"`), which defeats keyword detection anchored at the prompt
 * start. A prompt that is entirely enclosed in one matching pair of quotes is
 * that CLI artifact — unwrap exactly one pair; interior quotes are untouched.
 */
function stripWrappingQuotes(text: string): string {
  const t = text.trim();
  if (t.length >= 2 && t.startsWith('"') && t.endsWith('"')) {
    return t.slice(1, -1);
  }
  return t;
}

// ── Per-session bridge state ──────────────────────────────────
//
// opencode plugins are loaded once per server process, so module-level maps
// persist across a session's handler invocations. Both maps are keyed by the
// opencode sessionID and bounded so a long-lived server cannot leak memory
// across many sessions.

const MAX_TRACKED_SESSIONS = 256;

/**
 * Context computed on chat.message, awaiting injection by the system-prompt
 * transform. Overwrite-per-session: each chat.message replaces the entry
 * (with `""` when nothing matched), so the transform never injects stale
 * context and a peek does not need to consume.
 */
const pendingContext = new Map<string, string>();

/**
 * Consecutive session.idle re-entries per session, reset by any chat.message.
 * A runaway backstop only — persistent-mode's reinforcement cap terminates the
 * loop first under normal operation.
 */
const idleReentryCount = new Map<string, number>();
const MAX_CONSECUTIVE_IDLE_REENTRIES = 50;

/** Set a bounded map entry, evicting the oldest key when over capacity. */
function setBounded<V>(map: Map<string, V>, key: string, value: V): void {
  if (map.has(key)) map.delete(key);
  map.set(key, value);
  while (map.size > MAX_TRACKED_SESSIONS) {
    const oldest = map.keys().next().value;
    if (oldest === undefined) break;
    map.delete(oldest);
  }
}

/**
 * Minimal structural view of the opencode SDK client used for loop re-entry.
 * Kept optional and dependency-free; the real client is a superset.
 */
type OmaOpencodeClient = {
  session?: {
    prompt?: (options: {
      path: { id: string };
      body: { parts: Array<{ type: "text"; text: string }> };
    }) => Promise<unknown>;
  };
};

/**
 * oh-my-agent opencode plugin.
 *
 * Structural shape satisfies the opencode `Plugin` contract without importing
 * @opencode-ai/plugin, keeping this bridge dependency-free in the user's
 * project. Handlers mutate their `output` argument (return values are ignored).
 *
 * @satisfies Plugin
 */
export default (async ({
  directory,
  client,
}: {
  directory?: string;
  client?: OmaOpencodeClient;
}) => {
  const cwd = directory ?? process.cwd();

  return {
    /**
     * chat.message ← UserPromptSubmit
     *
     * Stashes the returned context for this session so
     * `experimental.chat.system.transform` can inject it.
     */
    "chat.message": async (
      input: { sessionID?: string },
      output: {
        message?: unknown;
        parts?: Array<{ type?: string; text?: string }>;
      },
    ): Promise<void> => {
      const sessionID = input.sessionID ?? "";
      const prompt = extractPromptText(output);
      // The reinforcement names the phrase that ends the workflow, so running
      // the prompt handlers on it would end the workflow it continues.
      if (prompt.startsWith(REENTRY_SENTINEL)) return;
      // A genuine user turn resets the runaway idle backstop.
      if (sessionID) idleReentryCount.delete(sessionID);

      // OpenCode has no startup hook. The prompt chain resolves the workflow
      // and renders its handoff together, including on the first terse prompt.
      const context = omaHook(
        "UserPromptSubmit",
        { prompt, sessionId: sessionID, source: "prompt" },
        cwd,
      )?.additionalContext;
      // Overwrite per session — even with "" — so the transform reflects this
      // turn's detection and never re-injects a previous turn's context.
      if (sessionID) setBounded(pendingContext, sessionID, context ?? "");
    },

    /**
     * experimental.chat.system.transform ← context injection
     *
     * Peeks (non-consuming) the context stashed by chat.message for this
     * session and appends it to the system prompt. chat.message runs before the
     * system transform within a turn; peeking keeps injection idempotent across
     * multiple model calls in a turn and prevents an ordering race from
     * permanently dropping context (the stash is refreshed every chat.message).
     */
    "experimental.chat.system.transform": async (
      input: { sessionID?: string },
      output: { system?: string[] },
    ): Promise<void> => {
      const sessionID = input.sessionID;
      if (!sessionID) return;
      const ctx = pendingContext.get(sessionID);
      if (ctx && Array.isArray(output.system)) {
        output.system.push(ctx);
      }
    },

    /**
     * tool.execute.before ← PreToolUse (shell tool)
     *
     * `input.tool` is a plain string and the command lives on
     * `output.args.command`. Throwing is opencode's documented mechanism for
     * blocking a tool call (the ONE deliberate non-fail-open path in this
     * bridge). Otherwise a rewritten test command is written back, so only
     * failures reach the model. Other tools pass through unchanged.
     */
    "tool.execute.before": async (
      input: { tool?: string },
      output: { args?: { command?: string } },
    ): Promise<void> => {
      if (!input.tool || !SHELL_TOOLS.has(input.tool)) return;
      const command = output.args?.command;
      if (typeof command !== "string" || !command) return;

      const result = omaHook(
        "PreToolUse",
        { tool_name: "Bash", tool_input: { command } },
        cwd,
      );
      if (result?.type === "block") {
        throw new Error(result.reason ?? "Blocked by oma scm-guard.");
      }
      const updated = result?.updatedInput?.command;
      if (updated && output.args) output.args.command = updated;
    },

    /**
     * tool.execute.after ← PostToolUse (skill-route, observation only)
     *
     * Records which skill the model loaded: the native `skill` tool, or a
     * SKILL.md opened through `read` / `bash` (`shell` on opencode 2.x).
     * Spawns only for those tools when the arguments can name a skill, since
     * every tool call passes through here. Fail-open and never mutates output.
     */
    "tool.execute.after": async (input: {
      tool?: string;
      sessionID?: string;
      args?: unknown;
    }): Promise<void> => {
      const tool = input.tool;
      if (!tool || !SKILL_LOAD_TOOLS.has(tool)) return;
      const args = input.args;
      if (!args || typeof args !== "object" || Array.isArray(args)) return;
      if (tool !== "skill") {
        let serialized = "";
        try {
          serialized = JSON.stringify(args);
        } catch {
          return;
        }
        if (
          !serialized.includes("SKILL.md") &&
          !serialized.includes("skill://")
        ) {
          return;
        }
      }
      omaHook(
        "PostToolUse",
        {
          tool_name: tool,
          tool_input: args,
          sessionId: input.sessionID ?? "",
        },
        cwd,
      );
    },

    /**
     * event: "session.idle" ← Stop (BEST-EFFORT / re-entrant)
     *
     * opencode delivers session.idle over the event bus (it is no longer a
     * top-level hook). Unlike the Claude `Stop` hook this cannot block
     * termination, but the SDK client lets us re-enter the loop: run
     * persistent-mode and, if a persistent workflow is still active (block
     * decision), post the block reason back as a new prompt so the agent
     * continues.
     *
     * BEST-EFFORT: every step is wrapped so a failure can never throw into
     * opencode. persistent-mode's own reinforcement cap (5) terminates the
     * loop under normal operation; the per-session consecutive-idle counter is
     * a runaway backstop for pathological cases only.
     */
    event: async (input: {
      event?: { type?: string; properties?: Record<string, unknown> };
    }): Promise<void> => {
      const event = input.event;
      if (event?.type !== "session.idle") return;
      const sessionID = (event.properties as { sessionID?: string } | undefined)
        ?.sessionID;
      if (!sessionID) return;

      const count = idleReentryCount.get(sessionID) ?? 0;
      if (count >= MAX_CONSECUTIVE_IDLE_REENTRIES) return;

      const result = omaHook("Stop", { sessionId: sessionID }, cwd);
      if (result?.type !== "block") {
        // Workflow complete / not active — clear the backstop counter.
        idleReentryCount.delete(sessionID);
        return;
      }

      const reason =
        result.reason ||
        "The active OMA workflow is not complete. Continue executing it.";
      idleReentryCount.set(sessionID, count + 1);

      try {
        await client?.session?.prompt?.({
          path: { id: sessionID },
          body: { parts: [{ type: "text", text: reason }] },
        });
      } catch {
        // Best-effort re-entry — never throw into opencode.
      }
    },
  };
}) satisfies (ctx: {
  directory?: string;
  client?: OmaOpencodeClient;
}) => Promise<{
  "chat.message": (
    input: { sessionID?: string },
    output: {
      message?: unknown;
      parts?: Array<{ type?: string; text?: string }>;
    },
  ) => Promise<void>;
  "experimental.chat.system.transform": (
    input: { sessionID?: string },
    output: { system?: string[] },
  ) => Promise<void>;
  "tool.execute.before": (
    input: { tool?: string },
    output: { args?: { command?: string } },
  ) => Promise<void>;
  event: (input: {
    event?: { type?: string; properties?: Record<string, unknown> };
  }) => Promise<void>;
}>;
