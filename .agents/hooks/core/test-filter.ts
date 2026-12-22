// PreToolUse hook — Filter test output to show only failures
// Works with: Claude Code, Codex CLI, Qwen Code

import { existsSync } from "node:fs";
import { join } from "node:path";
import { omaHome } from "./oma-home.ts";
import type { HandlerCtx, HandlerResult, HookInput } from "./types.ts";

// --- Test runner patterns ---

const TEST_PATTERNS = [
  // JS/TS
  /\bvitest\b/,
  /\bjest\b/,
  /\bmocha\b/,
  /\bnpm\s+(run\s+)?test\b/,
  /\bbun\s+(run\s+)?test\b/,
  /\byarn\s+test\b/,
  /\bpnpm\s+(run\s+)?test\b/,
  // Python
  /\bpytest\b/,
  /\bpython\s+-m\s+unittest\b/,
  // Go / Rust
  /\bgo\s+test\b/,
  /\bcargo\s+test\b/,
  // Flutter / Dart
  /\bflutter\s+test\b/,
  /\bdart\s+test\b/,
  // Swift / .NET / JVM
  /\bswift\s+test\b/,
  /\bdotnet\s+test\b/,
  /\b(gradle|gradlew|\.\/gradlew)\s+test\b/,
  /\bmvn\s+test\b/,
  // Ruby / Elixir / PHP
  /\brspec\b/,
  /\bmix\s+test\b/,
  /\bphpunit\b/,
];

// Commands that mention test runners but aren't running tests
const EXCLUDE_PATTERNS = [
  /\b(install|add|remove|uninstall|init)\b/,
  /\b(cat|head|tail|less|more|wc)\b.*\.(test|spec)\./,
];

// ── Pure handler (canonical ABI) ─────────────────────────────

/**
 * Pure decision function — the single logic source for test-filter.
 *
 * Returns a `mutate` HandlerResult when a test command should be piped through
 * the failure-filter script, or `null` when the input is not a test command /
 * the filter script is not installed.
 * `ctx.cwd` must be the resolved project root (see fs-utils resolveProjectRoot).
 */
export async function run(
  input: HookInput,
  ctx: HandlerCtx,
): Promise<HandlerResult | null> {
  if (input.kind !== "pre_tool") return null;

  const { toolName, toolInput } = input;

  // Claude-family uses Bash; some CLIs use run_shell_command; Cursor names its
  // terminal tool "Shell" (matches cursor.json's preToolUse matcher); Kiro's
  // canonical shell tool is execute_bash (the agent-JSON matcher name).
  if (
    toolName !== "Bash" &&
    toolName !== "run_shell_command" &&
    toolName !== "Shell" &&
    toolName !== "execute_bash" &&
    toolName !== "run_command"
  )
    return null;

  const command = (toolInput.command ?? toolInput.CommandLine) as
    | string
    | undefined;
  if (!command) return null;

  // The rewrite below is Bash-only (`set -o pipefail`, subshell, pipe to
  // bash). On Windows the host shell is PowerShell/cmd, which fails to parse
  // it before the test runner even starts (#618). Losing the failure filter
  // is acceptable; breaking `npm test` is not.
  if (process.platform === "win32") return null;

  // Hook re-entry guard: a command already piping through the filter script
  // must pass through unchanged, not get wrapped a second time (#618).
  if (command.includes("filter-test-output.sh")) return null;

  const isTestCommand = TEST_PATTERNS.some((p) => p.test(command));
  if (!isTestCommand) return null;

  const isExcluded = EXCLUDE_PATTERNS.some((p) => p.test(command));
  if (isExcluded) return null;

  // The bridge dir a packaged host plugin exports (the opencode npm package and
  // the Command Code mod live outside the project), then the installed hook
  // core of the project, then the one of a global install.
  const filterScript = [
    process.env.OMA_HOOK_BRIDGE_DIR,
    ...[ctx.cwd || input.cwd, omaHome()].map((root) =>
      join(root, ".agents", "hooks", "core"),
    ),
  ]
    .filter((dir): dir is string => Boolean(dir))
    .map((dir) => join(dir, "filter-test-output.sh"))
    .find((path) => existsSync(path));
  if (!filterScript) return null;

  // The original command sits on its own lines inside the subshell: a
  // trailing `# comment` would otherwise swallow the closing paren, and a
  // heredoc's terminator must stay alone on its line (`EOF)` never matches).
  const filteredCmd = `set -o pipefail; (\n${command}\n) 2>&1 | bash "${filterScript}"`;
  const usesCommandLine =
    typeof toolInput.CommandLine === "string" &&
    typeof toolInput.command !== "string";
  const updatedInput: Record<string, unknown> = usesCommandLine
    ? { ...toolInput, CommandLine: filteredCmd }
    : { ...toolInput, command: filteredCmd };

  return { type: "mutate", updatedInput };
}
