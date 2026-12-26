import type { HookEvent, HookVariant } from "./variant-types.js";

/**
 * Tools that change files. The other hosts call the hook after a shell command
 * anyway, because the matcher of another hook names it.
 */
const MATCHERS: Readonly<Record<string, string>> = {
  claude: "Edit|Write|MultiEdit|Bash|PowerShell",
  codex: "apply_patch|Edit|Write",
  qwen: "write_file|edit|replace|edit_file",
  commandcode: "write|edit",
  kimi: "Write|Edit|WriteFile|StrReplaceFile",
  grok: "search_replace|write|hashline_edit|apply_patch|create_file|write_file|edit_file|str_replace",
  kiro: "fs_write|str_replace|fs_append",
};

/** After a tool that failed, Claude Code has an event of its own. */
const EVENTS: Readonly<Record<string, readonly string[]>> = {
  claude: ["PreToolUse", "PostToolUse", "PostToolUseFailure"],
  kiro: ["preToolUse", "postToolUse"],
};

/** Keep installer matchers and the bundled router aligned without rewriting definitions. */
export function withDiagnosticFeedbackHookEvents<T extends HookVariant>(
  variant: T,
): T {
  const matcher = MATCHERS[variant.vendor];
  if (!matcher) return variant;
  const events = { ...variant.events };
  for (const name of EVENTS[variant.vendor] ?? ["PreToolUse", "PostToolUse"]) {
    const original = events[name];
    const entries: HookEvent[] = original
      ? Array.isArray(original)
        ? [...original]
        : [original]
      : [];
    if (!entries.some((entry) => entry.hook === "diagnostic-feedback.ts")) {
      entries.push({ hook: "diagnostic-feedback.ts", matcher, timeout: 11 });
    }
    events[name] = entries;
  }
  return { ...variant, events };
}
