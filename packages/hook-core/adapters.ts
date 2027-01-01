// Raw stdin → HookInput normalisation — design 019, Section 2.
// Converts the vendor-native JSON payload from stdin into the canonical
// HookInput discriminated union understood by handlers.

import {
  agyConversationId,
  agyProjectDir,
  isAgyInput,
  isAgyNonBlockingStopReason,
  readAgyPrompt,
  readAgyResponse,
} from "../../.agents/hooks/core/agy-input.js";
import { normalizePromptInput } from "../../.agents/hooks/core/prompt-input.js";
import type {
  Vendor as CoreVendor,
  HookInput,
} from "../../.agents/hooks/core/types.js";

/** Copilot shares core handlers through the CLI compatibility adapter. */
export type Vendor = CoreVendor | "copilot";

type Payload = Record<string, unknown>;

let last: { raw: string; payload: unknown } | undefined;

/**
 * What a host has sent, or an empty payload for nothing. Throws when it is no
 * JSON. It can have a whole file in it, and each step of a hook asks for it.
 */
export function parsePayload(raw: string): unknown {
  if (last?.raw !== raw)
    last = { raw, payload: raw.trim() ? JSON.parse(raw) : {} };
  return last.payload;
}

/** Copilot runs the core handlers as Claude; its input and output differ. */
export function coreHookVendor(vendor: Vendor): CoreVendor {
  return vendor === "copilot" ? "claude" : vendor;
}

/** Native event name → canonical kind. An event that is absent runs no chain. */
const EVENT_KINDS: Readonly<Record<string, HookInput["kind"]>> = {
  UserPromptSubmit: "prompt",
  userPromptSubmit: "prompt", // kiro
  userPromptSubmitted: "prompt", // copilot
  beforeSubmitPrompt: "prompt", // cursor
  PreInvocation: "prompt", // antigravity
  PreToolUse: "pre_tool",
  preToolUse: "pre_tool", // kiro, cursor
  PostToolUse: "post_tool",
  PostToolUseFailure: "post_tool", // claude
  postToolUse: "post_tool", // kiro, cursor
  Stop: "stop",
  stop: "stop", // kiro, cursor
  agentStop: "stop", // copilot
};

/**
 * Hosts whose session start injects context. It runs the prompt handlers with
 * an empty prompt, so they inject their once-per-session context.
 */
const SESSION_START_HOSTS: ReadonlySet<Vendor> = new Set<Vendor>([
  "claude",
  "commandcode",
  "copilot",
  "cursor",
  "minimax",
  "qoder",
  "qwen",
]);

export function nativeEventToKind(
  vendor: Vendor,
  nativeEvent: string,
): HookInput["kind"] | null {
  if (nativeEvent === "SessionStart" || nativeEvent === "sessionStart") {
    return SESSION_START_HOSTS.has(vendor) ? "prompt" : null;
  }
  return Object.hasOwn(EVENT_KINDS, nativeEvent)
    ? (EVENT_KINDS[nativeEvent] ?? null)
    : null;
}

/** Variables that name the project directory; the first set one counts. */
const PROJECT_ENV: Partial<Record<Vendor, readonly string[]>> = {
  antigravity: [
    "ANTIGRAVITY_PROJECT_DIR",
    "AGY_PROJECT_DIR",
    "GEMINI_PROJECT_DIR",
  ],
  cursor: ["CURSOR_PROJECT_DIR"],
  grok: ["GROK_WORKSPACE_ROOT"],
  kiro: ["KIRO_PROJECT_DIR"],
  qoder: ["QODER_PROJECT_DIR", "QODER_WORKING_DIR"],
  qwen: ["QWEN_PROJECT_DIR"],
};

/** Hosts whose variable wins over the payload's cwd. */
const ENV_FIRST: ReadonlySet<Vendor> = new Set<Vendor>([
  "grok",
  "kiro",
  "qwen",
]);

function resolveCwd(vendor: Vendor, payload: Payload): string {
  const env = PROJECT_ENV[vendor]?.map((name) => process.env[name]) ?? [];
  // Cursor's base payload carries workspace_roots; a top-level cwd is present
  // only on server-requested tool calls.
  const roots = vendor === "cursor" ? payload.workspace_roots : undefined;
  const candidates = [
    vendor === "antigravity" && isAgyInput(payload) && agyProjectDir(payload),
    payload.cwd,
    Array.isArray(roots) && roots[0],
  ];
  const ordered = ENV_FIRST.has(vendor)
    ? [...env, ...candidates]
    : [...candidates, ...env];
  return (
    ordered.find(
      (dir): dir is string => typeof dir === "string" && dir !== "",
    ) ?? ""
  );
}

/** The project folder that a raw payload or the environment names, or "". */
export function extractCwd(vendor: Vendor, raw: string): string {
  try {
    return resolveCwd(vendor, parsePayload(raw) as Payload);
  } catch {
    return "";
  }
}

/**
 * Handlers filter on the Claude tool names. MiniMax names its tools in
 * lowercase, Copilot has names of its own; an unknown tool keeps its name.
 * Grok matches `Bash` to its shell tool, but its payload says how the tool is
 * really called.
 */
const TOOL_NAMES: Partial<Record<Vendor, Readonly<Record<string, string>>>> = {
  copilot: {
    bash: "Bash",
    powershell: "Bash",
    view: "Read",
    create: "Write",
    edit: "Edit",
    str_replace_editor: "Edit",
    apply_patch: "Edit",
    grep: "Grep",
    rg: "Grep",
    glob: "Glob",
  },
  grok: {
    run_terminal_command: "Bash",
    run_terminal_cmd: "Bash",
  },
  minimax: {
    bash: "Bash",
    read: "Read",
    write: "Write",
    edit: "Edit",
    grep: "Grep",
    glob: "Glob",
    task: "Task",
  },
};

/** Tool name and input: flat keys, or antigravity's nested `toolCall`. */
function resolveTool(
  vendor: Vendor,
  payload: Payload,
): { toolName: string; toolInput: Payload } {
  const toolCall = payload.toolCall as
    | { name?: unknown; args?: unknown }
    | undefined;
  const name = String(
    payload.tool_name ??
      payload.toolName ??
      (typeof toolCall?.name === "string" ? toolCall.name : ""),
  );
  let input =
    payload.tool_input ??
    (vendor === "copilot" ? payload.toolArgs : undefined) ??
    payload.toolInput ??
    toolCall?.args;
  if (vendor === "copilot" && typeof input === "string") {
    try {
      input = JSON.parse(input);
    } catch {
      input = {};
    }
  }
  const toolInput =
    input && typeof input === "object" && !Array.isArray(input)
      ? { ...(input as Payload) }
      : {};
  if (vendor === "copilot" && typeof toolInput.path === "string") {
    toolInput.file_path ??= toolInput.path;
  }
  return { toolName: TOOL_NAMES[vendor]?.[name] ?? name, toolInput };
}

/** Parse the raw stdin of a vendor hook; null when no handler should run. */
export function normalizeInput(
  vendor: Vendor,
  nativeEvent: string,
  raw: string,
): HookInput | null {
  const kind = nativeEventToKind(vendor, nativeEvent);
  if (!kind) return null;

  let payload: Payload;
  try {
    payload = parsePayload(raw) as Payload;
  } catch {
    return null;
  }
  const cwd = resolveCwd(vendor, payload);
  const agy = vendor === "antigravity" && isAgyInput(payload);

  switch (kind) {
    case "prompt": {
      // Grok reports what an agent tells its subagent like a prompt of the
      // user, in a session of its own.
      if (vendor === "grok" && payload.subagentType) return null;
      // agy fires PreInvocation before every model call; only the first one of
      // a user turn counts.
      if (
        vendor === "antigravity" &&
        typeof payload.invocationNum === "number" &&
        payload.invocationNum > 1
      ) {
        return null;
      }
      const prompt = agy
        ? readAgyPrompt(payload.transcriptPath, payload.lastUserInput) || ""
        : normalizePromptInput(payload.prompt);
      // `source` (startup|resume|clear|compact) lets session-once handlers
      // inject again after a compaction, which keeps the session id.
      return {
        kind,
        prompt,
        cwd,
        ...(typeof payload.source === "string" && payload.source
          ? { source: payload.source }
          : {}),
      };
    }
    case "pre_tool": {
      const agentType = payload.agent_type ?? payload.agentType;
      return {
        kind,
        ...resolveTool(vendor, payload),
        cwd,
        ...(typeof agentType === "string" && agentType ? { agentType } : {}),
      };
    }
    case "post_tool": {
      const toolResponse = (payload.tool_response ?? payload.toolResponse) as
        | Payload
        | undefined;
      return {
        kind,
        ...resolveTool(vendor, payload),
        ...(toolResponse ? { toolResponse } : {}),
        cwd,
      };
    }
    case "stop": {
      // Some hosts report a child as Stop with parent metadata. It must
      // neither run the parent's completion gate nor checkpoint its work.
      if (
        payload.agent_id ||
        payload.agentId ||
        payload.parent_session_id ||
        payload.parentSessionId ||
        payload.parent_agent_id ||
        payload.parentAgentId ||
        payload.subagent_type ||
        payload.subagentType
      )
        return null;
      if (vendor === "antigravity" && isAgyNonBlockingStopReason(payload)) {
        return null;
      }
      // Grok reports the end of the session as one more Stop, which nothing
      // can hold back.
      if (vendor === "grok" && (payload.reason ?? "end_turn") !== "end_turn") {
        return null;
      }
      // Assistant text, so persistent-mode can honor "workflow done" on a host
      // without a prompt event.
      const responseText = [
        payload.prompt_response,
        vendor === "qoder" ? payload.last_assistant_message : undefined,
        payload.response,
        payload.content,
        payload.message,
        payload.transcript,
        agy ? readAgyResponse(payload.transcriptPath) : undefined,
      ]
        .filter((v): v is string => typeof v === "string")
        .join(" ");
      // Claude Code and Grok list what wakes the session: subagents and
      // background commands that still run, and wake-ups. A recurring one is a
      // timetable, nothing that the session waits for.
      const tasks = payload.background_tasks ?? payload.backgroundTasks;
      const crons = payload.session_crons ?? payload.sessionCrons;
      const wakeUps = Array.isArray(crons)
        ? crons.filter((cron) => cron?.recurring === false)
        : [];
      return {
        kind,
        cwd,
        responseText: responseText || undefined,
        ...(Array.isArray(tasks)
          ? { backgroundWork: tasks.length + wakeUps.length > 0 }
          : {}),
      };
    }
  }
}

/**
 * A stable session id from the vendor payload, so handlers can isolate
 * per-session state. Without it every call would share the state of "unknown".
 */
export function extractSessionId(
  vendor: Vendor,
  raw: string,
): string | undefined {
  const fallback =
    vendor === "qoder" ? process.env.QODER_SESSION_ID || undefined : undefined;
  let payload: Payload;
  try {
    payload = parsePayload(raw) as Payload;
  } catch {
    return fallback;
  }
  if (!payload || typeof payload !== "object") return fallback;
  const id =
    (vendor === "antigravity" &&
      isAgyInput(payload) &&
      agyConversationId(payload)) ||
    (payload.sessionId ??
      payload.session_id ??
      payload.conversationId ??
      payload.conversation_id);
  return typeof id === "string" && id.length > 0 ? id : fallback;
}
