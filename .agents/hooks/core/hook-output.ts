// Vendor-specific hook output. Each runtime expects a slightly different stdout
// shape; one record per host keeps the handlers vendor-agnostic.

import type { Vendor } from "./types.ts";

type Json = Record<string, unknown>;

export interface HostOutput {
  /**
   * Context for the model. `event` is the host event the text answers. For
   * "PreToolUse" it never carries a permission decision, so it cannot
   * auto-approve the call; a host without such a channel returns "". There the
   * person sees the text as well, unless it is `quiet`.
   */
  context: (text: string, event?: string, quiet?: boolean) => string;
  /** Keep the agent working when it wants to stop. */
  stop: (reason: string) => string;
  /** Refuse a tool call. */
  deny: (reason: string) => string;
  /** Replace the input of a tool call. */
  mutate: (updatedInput: Json, context?: string, quiet?: boolean) => string;
}

const PROMPT = "UserPromptSubmit";
const json = JSON.stringify;

const block = (reason: string) => json({ decision: "block", reason });

const preTool = (fields: Json, top: Json = {}) =>
  json({
    ...top,
    hookSpecificOutput: { hookEventName: "PreToolUse", ...fields },
  });

const denial = (reason: string) => ({
  permissionDecision: "deny",
  permissionDecisionReason: reason,
});

/** `systemMessage` is shown to the user, `additionalContext` to the model. */
const preToolContext = (text: string, quiet = false) =>
  preTool({ additionalContext: text }, quiet ? {} : { systemMessage: text });

/** New tool input without a permission decision. */
const rewrite = (updatedInput: Json, context?: string) =>
  preTool({
    updatedInput,
    ...(context ? { additionalContext: context } : {}),
  });

/** Context rendering of a host that has no pre-tool context channel. */
const promptOnly =
  (render: (text: string, event: string) => string) =>
  (text: string, event = PROMPT) =>
    event === "PreToolUse" ? "" : render(text, event);

/** The documented `hookSpecificOutput` contract. */
const codex: HostOutput = {
  context: (text, event = PROMPT, quiet) =>
    event === "PreToolUse"
      ? preToolContext(text, quiet)
      : json({
          hookSpecificOutput: { hookEventName: event, additionalContext: text },
        }),
  stop: block,
  deny: (reason) => preTool(denial(reason)),
  // Codex requires `permissionDecision: "allow"` alongside `updatedInput`
  // (developers.openai.com/codex/hooks); Claude documents the same shape.
  mutate: (updatedInput, context, quiet) =>
    preTool(
      {
        permissionDecision: "allow",
        updatedInput,
        ...(context ? { additionalContext: context } : {}),
      },
      context && !quiet ? { systemMessage: context } : {},
    ),
};

/** The same plus a top-level `additionalContext`, which older builds read. */
const claudeFamily = (sessionStart: Json = {}): HostOutput => ({
  ...codex,
  context: (text, event = PROMPT, quiet) =>
    event === "PreToolUse"
      ? preToolContext(text, quiet)
      : json({
          additionalContext: text,
          hookSpecificOutput: {
            hookEventName: event,
            additionalContext: text,
            ...(event === "SessionStart" ? sessionStart : {}),
          },
        }),
});

export const HOST_OUTPUT: Readonly<Record<Vendor | "copilot", HostOutput>> = {
  codex,
  qwen: codex,
  // MiniMax Code throws an answer away that has another key at the top.
  minimax: codex,
  commandcode: claudeFamily(),
  // Claude Code scans the skill and command directories again when a
  // SessionStart hook sets `reloadSkills`.
  claude: claudeFamily({ reloadSkills: true }),
  qoder: { ...codex, mutate: rewrite },
  // Kimi appends the stdout of a hook that exits 0 to the context. For a block
  // it documents both the decision keys and the permission decision.
  kimi: {
    context: (text) => text,
    stop: (reason) =>
      json({ decision: "block", reason, hookSpecificOutput: denial(reason) }),
    deny: (reason) => preTool(denial(reason), { decision: "block", reason }),
    mutate: (updatedInput) => codex.mutate(updatedInput),
  },
  // Kiro adds the stdout of a prompt hook to the context, but reads what a hook
  // after a tool says only from JSON (kiro.dev/docs/hooks/types).
  kiro: {
    context: promptOnly((text, event) =>
      event === "postToolUse" ? codex.context(text, "PostToolUse") : text,
    ),
    stop: block,
    deny: block,
    mutate: (updatedInput) => codex.mutate(updatedInput),
  },
  // Cursor's `stop` ignores a block decision; `followup_message` is submitted as
  // the next turn. preToolUse reads the flat keys (cursor.com/docs/hooks).
  cursor: {
    context: promptOnly((text, event) =>
      json({
        additionalContext: text,
        additional_context: text,
        hookSpecificOutput: { hookEventName: event, additionalContext: text },
      }),
    ),
    stop: (reason) => json({ followup_message: reason }),
    deny: (reason) =>
      json({
        permission: "deny",
        user_message: reason,
        agent_message: reason,
      }),
    mutate: (updatedInput) =>
      preTool({ updatedInput }, { updated_input: updatedInput }),
  },
  // Grok drops what a prompt hook returns. Its tool hooks reach the model with
  // the nested keys (docs.x.ai/build/features/hooks).
  grok: {
    context: (text, event = PROMPT) =>
      event === PROMPT
        ? ""
        : json({
            hookSpecificOutput: {
              hookEventName: event,
              additionalContext: text,
            },
          }),
    stop: block,
    deny: (reason) => json({ decision: "deny", reason }),
    mutate: rewrite,
  },
  // agy (antigravity.google/docs/hooks) injects a transient system message with
  // `injectSteps`; `decision: "continue"` on Stop re-enters the loop.
  antigravity: {
    context: promptOnly((text) =>
      json({ injectSteps: [{ ephemeralMessage: text }] }),
    ),
    stop: (reason) => json({ decision: "continue", reason }),
    deny: (reason) => json({ decision: "deny", reason }),
    mutate: (overwrite) => json({ decision: "allow", overwrite }),
  },
  // Read by the in-process bridge in `.pi/extensions/oma/index.ts`.
  pi: {
    context: promptOnly((text) => json({ additionalContext: text })),
    stop: (reason) => json({ block: true, reason }),
    deny: codex.deny,
    mutate: (updatedInput) => json({ updatedInput }),
  },
  // Copilot ignores the output of prompt-submission hooks.
  copilot: {
    context: (text, event) =>
      /^(?:SessionStart|PostToolUse)$/i.test(event ?? "")
        ? json({ additionalContext: text })
        : "",
    stop: block,
    deny: (reason) => json(denial(reason)),
    mutate: (modifiedArgs) => json({ modifiedArgs }),
  },
};
