// commandcode is deliberately absent: its hook surface has no prompt event
// (only PreToolUse/PostToolUse/Stop per commandcode.ai/docs/hooks/reference),
// and the probe exercises the prompt-injection flow.
export type ProbeVendor =
  | "antigravity"
  | "claude"
  | "codex"
  | "cursor"
  | "grok"
  | "kimi"
  | "kiro"
  | "minimax"
  | "qoder"
  | "qwen";

export const PROBE_VENDORS: ProbeVendor[] = [
  "claude",
  "codex",
  "cursor",
  "grok",
  "kimi",
  "kiro",
  "minimax",
  "qoder",
  "qwen",
  "antigravity",
];

export interface VendorCase {
  promptEvent: string;
  /** The event whose answer brings the context, where it is not the prompt. */
  contextEvent?: string;
  expectedHookEvent: string;
  injectionFields: string[];
  usesHookSpecificOutput: boolean;
  build(
    projectDir: string,
    vendorSid: string,
    prompt: string,
  ): {
    input: Record<string, unknown>;
    env: Record<string, string>;
  };
}

export const VENDOR_CASES: Record<ProbeVendor, VendorCase> = {
  antigravity: {
    promptEvent: "PreInvocation",
    expectedHookEvent: "PreInvocation",
    injectionFields: ["injectSteps[].ephemeralMessage"],
    usesHookSpecificOutput: false,
    build: (projectDir, vendorSid, prompt) => ({
      input: {
        hook_event_name: "PreInvocation",
        sessionId: vendorSid,
        cwd: projectDir,
        prompt,
      },
      env: { ANTIGRAVITY_PROJECT_DIR: projectDir },
    }),
  },
  claude: {
    promptEvent: "UserPromptSubmit",
    expectedHookEvent: "UserPromptSubmit",
    injectionFields: ["additionalContext"],
    usesHookSpecificOutput: false,
    build: (projectDir, vendorSid, prompt) => ({
      input: {
        hook_event_name: "UserPromptSubmit",
        sessionId: vendorSid,
        prompt,
      },
      env: { CLAUDE_PROJECT_DIR: projectDir },
    }),
  },
  codex: {
    promptEvent: "UserPromptSubmit",
    expectedHookEvent: "UserPromptSubmit",
    injectionFields: ["hookSpecificOutput.additionalContext"],
    usesHookSpecificOutput: true,
    build: (projectDir, vendorSid, prompt) => ({
      input: {
        hook_event_name: "UserPromptSubmit",
        session_id: vendorSid,
        cwd: projectDir,
        prompt,
      },
      env: {},
    }),
  },
  cursor: {
    promptEvent: "beforeSubmitPrompt",
    expectedHookEvent: "UserPromptSubmit",
    injectionFields: ["additionalContext", "additional_context"],
    usesHookSpecificOutput: false,
    build: (projectDir, vendorSid, prompt) => ({
      input: {
        hook_event_name: "beforeSubmitPrompt",
        sessionId: vendorSid,
        cwd: projectDir,
        prompt,
      },
      env: {},
    }),
  },
  grok: {
    promptEvent: "UserPromptSubmit",
    contextEvent: "PostToolUse",
    expectedHookEvent: "PostToolUse",
    injectionFields: ["hookSpecificOutput.additionalContext"],
    usesHookSpecificOutput: true,
    build: (projectDir, vendorSid, prompt) => ({
      input: {
        sessionId: vendorSid,
        cwd: projectDir,
        workspaceRoot: projectDir,
        prompt,
        toolName: "read_file",
        toolInput: { target_file: "README.md" },
      },
      env: { GROK_WORKSPACE_ROOT: projectDir },
    }),
  },
  kimi: {
    // Kimi Code CLI: blockable UserPromptSubmit hook; stdout (exit 0) is
    // appended to context as plain text. snake_case session_id + cwd in stdin;
    // no project-dir env var (the hook runs with cwd = project dir).
    promptEvent: "UserPromptSubmit",
    expectedHookEvent: "UserPromptSubmit",
    injectionFields: ["additionalContext"],
    usesHookSpecificOutput: false,
    build: (projectDir, vendorSid, prompt) => ({
      input: {
        hook_event_name: "UserPromptSubmit",
        session_id: vendorSid,
        cwd: projectDir,
        prompt,
      },
      env: {},
    }),
  },
  kiro: {
    promptEvent: "userPromptSubmit",
    expectedHookEvent: "userPromptSubmit",
    injectionFields: ["additionalContext"],
    usesHookSpecificOutput: false,
    build: (projectDir, vendorSid, prompt) => ({
      input: {
        hook_event_name: "userPromptSubmit",
        sessionId: vendorSid,
        cwd: projectDir,
        prompt,
      },
      env: { KIRO_PROJECT_DIR: projectDir },
    }),
  },
  minimax: {
    // MiniMax Code (mcode) config-file hooks get a Claude-compatible snake_case
    // payload plus MINIMAX_PROJECT_DIR (and CLAUDE_PROJECT_DIR) in the env.
    promptEvent: "UserPromptSubmit",
    expectedHookEvent: "UserPromptSubmit",
    injectionFields: ["hookSpecificOutput.additionalContext"],
    usesHookSpecificOutput: true,
    build: (projectDir, vendorSid, prompt) => ({
      input: {
        hook_event_name: "UserPromptSubmit",
        session_id: vendorSid,
        cwd: projectDir,
        prompt,
      },
      env: { MINIMAX_PROJECT_DIR: projectDir },
    }),
  },
  qoder: {
    promptEvent: "UserPromptSubmit",
    expectedHookEvent: "UserPromptSubmit",
    injectionFields: ["hookSpecificOutput.additionalContext"],
    usesHookSpecificOutput: true,
    build: (projectDir, vendorSid, prompt) => ({
      input: {
        hook_event_name: "UserPromptSubmit",
        session_id: vendorSid,
        cwd: projectDir,
        prompt,
      },
      env: { QODER_PROJECT_DIR: projectDir, QODER_SESSION_ID: vendorSid },
    }),
  },
  qwen: {
    promptEvent: "UserPromptSubmit",
    expectedHookEvent: "UserPromptSubmit",
    injectionFields: ["hookSpecificOutput.additionalContext"],
    usesHookSpecificOutput: true,
    build: (projectDir, vendorSid, prompt) => ({
      input: {
        hook_event_name: "UserPromptSubmit",
        sessionId: vendorSid,
        prompt,
      },
      env: { QWEN_PROJECT_DIR: projectDir },
    }),
  },
};
