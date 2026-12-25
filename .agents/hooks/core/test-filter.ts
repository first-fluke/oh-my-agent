// PreToolUse hook — Filter test output to show only failures
// Works with: Claude Code, Codex CLI, Qwen Code

import { existsSync } from "node:fs";
import { join } from "node:path";
import { omaHome } from "./oma-home.ts";
import type { HandlerCtx, HandlerResult, HookInput } from "./types.ts";

// --- Test runner patterns ---

/** Words that start a part without being its program: `CI=1`, `time`, `if`, `(`. */
const LEADING =
  /^(?:(?:[A-Za-z_]\w*=(?:"[^"]*"|'[^']*'|[^\s"']*)|env|cross-env|sudo|command|time|nice|nohup|timeout\s+\S+|if|then|else|do|while|!)\s+|[({]\s*)+/;
/** Starts a tool of the project: `npx jest`, `uv run pytest`, `bundle exec rspec`. */
const RUNNER = String.raw`(?:(?:npx|bunx|bun\s+(?:x|run)|(?:yarn|pnpm)(?:\s+(?:run|exec|dlx))?|npm\s+exec(?:\s+--)?|uv\s+run|poetry\s+run|pipenv\s+run|bundle\s+exec)(?:\s+--?[\w-]+(?:=\S+)?)*\s+)?`;
/** The folders before a program name: `.venv/bin/`, `./node_modules/.bin/`. */
const DIRS = String.raw`(?:[\w.~@-]*\/)*`;

/** A part of a command runs tests when it starts like one of these. */
const TEST_COMMANDS = [
  // JS/TS, Python, Ruby, PHP
  `${RUNNER}${DIRS}(?:vitest|jest|mocha|pytest|rspec|phpunit)`,
  String.raw`(?:npm|pnpm|yarn|bun)\s+(?:run\s+)?test`,
  String.raw`${RUNNER}${DIRS}python[\d.]*\s+-m\s+(?:unittest|pytest)`,
  // Go, Rust, Swift, .NET, Flutter, Dart, Elixir, JVM
  String.raw`(?:fvm\s+)?${DIRS}(?:go|cargo|swift|dotnet|flutter|dart|mix|mvnw?|gradlew?)\s+test`,
].map((pattern) => new RegExp(String.raw`^${pattern}\b`));

/** `jest --init` and `vitest init` ask questions; they run no tests. */
const SETUP = /\s(?:--)?init\b/;
/** A heredoc body is the input of a command, not a command. */
export const HEREDOC =
  /((?<!<)<<(?!<)-?[ \t]*(["']?)(\w+)\2[^\n]*)\n[\s\S]*?\n[ \t]*\3(?![^\n])/g;
/** Parts of a command. Quoted text stays together, as in code-intelligence-guard. */
const PARTS = /(?:"[^"]*"|'[^']*'|[^;|&\n])+/g;

/**
 * True when a part of the command starts a test program. A command that only
 * names one (`cat vitest.config.ts`) keeps its whole output.
 */
function runsTests(command: string): boolean {
  return (command.replace(HEREDOC, "$1").match(PARTS) ?? []).some((part) => {
    const program = part.trim().replace(LEADING, "");
    return (
      TEST_COMMANDS.some((pattern) => pattern.test(program)) &&
      !SETUP.test(program)
    );
  });
}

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

  if (!runsTests(command)) return null;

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

  // The command runs in a subshell, so that its output can go through the
  // filter. The subshell writes down its directory and the current shell goes
  // there afterwards, so that a `cd` in the command still counts.
  // The command sits on its own lines: a trailing `# comment` would otherwise
  // swallow what follows, and a heredoc's terminator must stay alone on its
  // line (`EOF)` never matches).
  const filteredCmd = [
    "set -o pipefail; __oma_cwd=$(mktemp); (",
    command,
    '__oma_code=$?; pwd >| "$__oma_cwd"; exit $__oma_code',
    `) 2>&1 | bash "${filterScript}"; __oma_code=$?`,
    '[ -s "$__oma_cwd" ] && builtin cd -- "$(command cat "$__oma_cwd")" 2>/dev/null; command rm -f "$__oma_cwd"; (exit $__oma_code)',
  ].join("\n");
  const usesCommandLine =
    typeof toolInput.CommandLine === "string" &&
    typeof toolInput.command !== "string";
  const updatedInput: Record<string, unknown> = usesCommandLine
    ? { ...toolInput, CommandLine: filteredCmd }
    : { ...toolInput, command: filteredCmd };

  return { type: "mutate", updatedInput };
}
