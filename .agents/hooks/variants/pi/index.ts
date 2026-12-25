/**
 * oh-my-agent — pi (Earendil pi-coding-agent) hook bridge.
 *
 * SSOT source. At install time `installPiExtension` copies this file to
 * `.pi/extensions/oma/index.ts`, where pi auto-discovers it as a directory
 * extension.
 *
 * pi has no settings-file hooks: it loads in-process extensions and dispatches
 * `pi.on(event, handler)`. This bridge passes each event to
 * `oma hook run --raw` and applies the result.
 *
 * Event mapping (see README.md):
 *   before_agent_start  ← UserPromptSubmit  (keyword-detector + skill-injector)
 *   tool_call (bash)    ← PreToolUse        (scm-guard + test-filter)
 *   tool_result         ← PostToolUse       (skill-route, observation only)
 *   agent_settled       ← Stop              (persistent-mode + re-entry)
 *
 * tool_call blocking: a handler that returns `{ block: true, reason }` blocks
 * the tool call (documented pi extension contract — see
 * badlogic/pi-mono packages/coding-agent/docs/extensions.md). scm-guard uses
 * this to deny `git add` of likely-secret files.
 *
 * persistent-mode: `agent_settled` fires once a run has fully settled (no
 * pending retry / compaction / queued continuation) — the pi analog of a Stop
 * hook. If persistent-mode returns a `block` there, the bridge re-enters the loop with the reinforcement text via
 * `pi.sendUserMessage` (which always triggers a fresh turn). This event was
 * added after pi 0.78.1, so its registration is capability-guarded: on older
 * pi builds the handler is simply never emitted and persistent workflows
 * degrade to re-injection on the next user turn (the historical behavior).
 */

import { spawnSync } from "node:child_process";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";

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
      ["hook", "run", "--vendor", "pi", "--event", event, "--raw"],
      {
        input: JSON.stringify({ ...payload, cwd }),
        cwd,
        encoding: "utf-8",
        timeout: ["PreToolUse", "Stop"].includes(event) ? 40_000 : 15_000,
        maxBuffer: 4 * 1024 * 1024,
        env: { ...process.env, ...(OMA_HOME && { OMA_HOME }) },
        shell,
      },
    );
    return stdout ? (JSON.parse(stdout) as HookResult) : null;
  } catch {
    return null;
  }
}

// Dedup: pi auto-discovers extensions from BOTH `~/.pi/agent/extensions/`
// (global) and `.pi/extensions/` (project). When oma is installed in both
// global and project mode, this module loads twice in the SAME pi process —
// a single globalThis guard registers handlers exactly once.
const guard = globalThis as { __OMA_PI_EXT_REGISTERED?: boolean };

// Prefix that persistent-mode.ts prepends to every reinforcement reason (see
// `.agents/hooks/core/persistent-mode.ts`). The bridge re-injects that reason
// as a user message, so it re-enters this extension as a `before_agent_start`
// event too — this sentinel lets the bridge tell its own re-entry turn apart
// from a genuine user prompt.
const REENTRY_SENTINEL = "[OMA PERSISTENT MODE:";

// Runaway backstop: hard ceiling on consecutive programmatic re-entries within
// a single pi process, reset on every genuine user turn. persistent-mode's own
// state file (5-reinforcement cap) is the primary terminator; this only defends
// against a pathological state file that never exhausts.
//
// Env-overridable for tests: each re-entry spawns a real oma
// subprocess (spawnSync), so proving the cap at 50 costs 55 sequential
// spawns — enough to blow the test timeout on a loaded machine. Tests lower
// the cap instead of paying for it.
const MAX_REENTRIES = Number.parseInt(
  process.env.OMA_PI_MAX_REENTRIES ?? "50",
  10,
);

/** Read a stable per-session id from pi's context, or undefined if unavailable. */
function sessionIdOf(ctx: unknown): string | undefined {
  const sm = (ctx as { sessionManager?: { getSessionId?: () => string } })
    ?.sessionManager;
  try {
    const sid = sm?.getSessionId?.();
    return sid || undefined;
  } catch {
    return undefined;
  }
}

/**
 * The prompt as the user typed it. pi hands a called skill over as its whole
 * text, whose words the hooks would take for those of the user.
 */
function asTyped(prompt: string): string {
  const call =
    /^<skill name="([^"]+)" [^>]*>\n[\s\S]*?\n<\/skill>(?:\n\n([\s\S]+))?$/.exec(
      prompt,
    );
  return call ? `/${call[1]} ${call[2] ?? ""}`.trimEnd() : prompt;
}

export default function omaHooks(pi: ExtensionAPI): void {
  if (guard.__OMA_PI_EXT_REGISTERED) return;
  guard.__OMA_PI_EXT_REGISTERED = true;

  // Consecutive programmatic re-entries since the last genuine user turn.
  let reentryCount = 0;

  // before_agent_start ← UserPromptSubmit.
  // Inject workflow + skill context into the system prompt for this turn.
  pi.on("before_agent_start", async (event, ctx) => {
    // A bridge-driven re-entry re-fires this event with the reinforcement text
    // as the prompt. Skip injection for it: re-running keyword-detector would
    // re-activate the workflow and reset persistent-mode's reinforcement cap,
    // defeating the primary terminator. A genuine user turn resets the backstop.
    if (event.prompt?.startsWith(REENTRY_SENTINEL)) return undefined;
    reentryCount = 0;

    const sessionId = sessionIdOf(ctx);
    const context = omaHook(
      "UserPromptSubmit",
      {
        prompt: asTyped(event.prompt ?? ""),
        // Without a session id keyword-detector refuses to persist a workflow.
        ...(sessionId ? { sessionId } : {}),
      },
      process.cwd(),
    )?.additionalContext;
    if (!context) return undefined;
    return { systemPrompt: `${event.systemPrompt}\n\n${context}` };
  });

  // tool_call ← PreToolUse (Bash). scm-guard first: it denies `git add` of
  // likely-secret files by returning pi's documented `{ block: true, reason }`
  // shape. Then test-filter rewrites test-runner commands so only failures
  // reach the model. pi exposes `event.input` as mutable, so we rewrite the
  // command in place.
  pi.on("tool_call", async (event) => {
    if (event.toolName !== "bash") return undefined;
    const input = event.input as { command?: string } | undefined;
    const command = input?.command;
    if (!command) return undefined;

    const result = omaHook(
      "PreToolUse",
      { tool_name: "Bash", tool_input: { command } },
      process.cwd(),
    );
    if (result?.type === "block") {
      return {
        block: true,
        reason: result.reason ?? "Blocked by oma scm-guard.",
      };
    }
    const updated = result?.updatedInput?.command;
    if (updated && input) input.command = updated;
    return undefined;
  });

  // tool_result ← PostToolUse. skill-route records a skill load: pi has no
  // skill tool, so the model loads a skill body by `read` (or `bash`) on its
  // SKILL.md. Observation only — the result is never altered. Spawns only when
  // the input names a SKILL.md, since every tool call passes through here.
  try {
    pi.on("tool_result", async (event, ctx) => {
      try {
        if (event.isError) return undefined;
        if (event.toolName !== "read" && event.toolName !== "bash") {
          return undefined;
        }
        const input = event.input as Record<string, unknown> | undefined;
        if (!input || !JSON.stringify(input).includes("SKILL.md")) {
          return undefined;
        }
        const sessionId = sessionIdOf(ctx);
        omaHook(
          "PostToolUse",
          {
            tool_name: event.toolName,
            tool_input: input,
            ...(sessionId ? { sessionId } : {}),
          },
          process.cwd(),
        );
      } catch {
        // Observation only: never fail a tool result.
      }
      return undefined;
    });
  } catch {
    // pi build without `tool_result` — skill loads are not recorded there.
  }

  // agent_settled ← Stop. Persistent-mode re-entry: after a run fully settles,
  // ask oma whether a workflow is still active; if so, re-enter
  // the loop with its reinforcement text. Capability-guarded — pi builds before
  // this event existed never emit it, so this is a no-op there (workflows then
  // degrade to next-user-turn re-injection, the historical behavior).
  try {
    pi.on("agent_settled", async (_event, ctx) => {
      try {
        if (reentryCount >= MAX_REENTRIES) return undefined;
        // Never re-enter while the user has queued input, and require the
        // re-entry API (absent on very old pi builds).
        if (ctx?.hasPendingMessages?.()) return undefined;
        if (typeof pi.sendUserMessage !== "function") return undefined;

        const sessionId = sessionIdOf(ctx);
        const result = omaHook(
          "Stop",
          sessionId ? { sessionId } : {},
          process.cwd(),
        );
        if (result?.type !== "block" || !result.reason) return undefined;

        reentryCount += 1;
        void pi.sendUserMessage(result.reason);
      } catch {
        // Best-effort: a broken persistent-mode must never wedge pi.
      }
      return undefined;
    });
  } catch {
    // pi build predates `agent_settled` — persistent-mode re-entry unavailable.
  }
}
