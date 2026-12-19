"""R1: Claude Code headless driver (DESIGN.md §2.2, D-O3). Not executed in CI.

Confirmed in the mini-win smoke test (Claude Code 2.1.353, native
`~/.local/bin/claude.exe`, claude.ai login, no API key):
- `claude -p <prompt> --output-format stream-json --verbose` prints one JSON
  event per line. The first is `{"type": "system", "subtype": "init", "model",
  "tools", ...}`; the last is `{"type": "result", ...}` with the same fields as
  `--output-format json`: `num_turns`, `total_cost_usd`, `duration_ms`,
  `duration_api_ms`, `usage` (`input_tokens`, `output_tokens`,
  `cache_creation_input_tokens`, `cache_read_input_tokens`), `modelUsage`
  (per model: `inputTokens`, `outputTokens`, `cacheReadInputTokens`,
  `cacheCreationInputTokens`, `costUSD`), `session_id`, `is_error`, `subtype`,
  `terminal_reason`, `permission_denials`. `modelUsage` also lists a small
  helper model, so the agent's model is taken from the init event.
  The stream is kept because its `tool_use` blocks show which tools ran.
- The login lives in the config directory named by CLAUDE_CONFIG_DIR (on
  mini-win an Orca profile; the default ~/.claude is not signed in). The driver
  never requires or sets ANTHROPIC_API_KEY, and `--bare` is not used because it
  ignores OAuth logins.
- The prompt is passed on stdin. A pointer to a prompt file outside the
  repository fails in the no-shell configuration: under `acceptEdits` the Read
  of a path outside the working directory is a permission denial.
- `--setting-sources project --strict-mcp-config` keeps the user's settings
  (hooks, plugins, model, statusline) and MCP servers out of the run.
- `--tools` pins the tool set. The default adds PowerShell on Windows plus
  agent-spawning tools; the study gives Bash and the file tools only, and for
  the no-shell configuration (S1, P1) the file tools only.
- Variables that mark a nested Claude Code session (CLAUDECODE,
  CLAUDE_CODE_*, CLAUDE_EFFORT, ...) are removed so a harness started from inside
  Claude Code behaves like one started from a plain shell.
"""
from __future__ import annotations

import json
import os
import time
from collections import Counter
from pathlib import Path

from studylib.common import run, write_text

from .base import executable, write_prompt

SHELL_TOOLS = "Bash,Read,Edit,Write,Glob,Grep"
NO_SHELL_TOOLS = "Read,Edit,Write,Glob,Grep"
COMMAND_TOOLS = {"Bash", "PowerShell", "Monitor"}
# Session markers of a parent Claude Code process; CLAUDE_CONFIG_DIR (the login) is kept.
NESTED_ENV = ("CLAUDECODE", "CLAUDE_PID", "CLAUDE_EFFORT", "CLAUDE_AGENT_SDK_VERSION")


def clean_env(env: dict) -> dict:
    return {k: v for k, v in env.items()
            if k not in NESTED_ENV and not k.startswith("CLAUDE_CODE_") and k != "ANTHROPIC_API_KEY"}


def parse_stream(stdout: str) -> tuple[dict | None, dict | None, Counter]:
    init, result, tools = None, None, Counter()
    for line in stdout.splitlines():
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            continue
        if not isinstance(event, dict):
            continue
        if event.get("type") == "system" and event.get("subtype") == "init":
            init = event
        elif event.get("type") == "result":
            result = event
        elif event.get("type") == "assistant":
            for block in (event.get("message") or {}).get("content") or []:
                if isinstance(block, dict) and block.get("type") == "tool_use":
                    tools[block.get("name")] += 1
    return init, result, tools


class ClaudeCodeDriver:
    name = "claude-code"

    def __init__(self, max_turns: int = 80, timeout: int = 3600):
        self.max_turns, self.timeout = max_turns, timeout

    def argv(self, ctx: dict) -> list[str]:
        no_shell = "no_shell" in ctx["config"]
        argv = [*executable("claude", "STUDY_CLAUDE"), "-p",
                "--output-format", "stream-json", "--verbose", "--max-turns", str(self.max_turns),
                "--setting-sources", "project", "--strict-mcp-config", "--no-session-persistence",
                "--tools", NO_SHELL_TOOLS if no_shell else SHELL_TOOLS,
                "--permission-mode", "acceptEdits" if no_shell else "bypassPermissions"]
        if os.environ.get("STUDY_CLAUDE_MODEL"):
            argv += ["--model", os.environ["STUDY_CLAUDE_MODEL"]]
        if os.environ.get("STUDY_CLAUDE_EFFORT"):
            argv += ["--effort", os.environ["STUDY_CLAUDE_EFFORT"]]
        return argv

    def run(self, ctx: dict) -> dict:
        out = Path(ctx["out"])
        write_prompt(ctx)
        env = clean_env(ctx["env"])
        argv = self.argv(ctx)
        started = time.perf_counter()
        # The prompt goes on stdin: a pointer to prompt.md outside the repository is
        # refused under acceptEdits (no-shell runs), and stdin avoids multi-line argv.
        result = run(argv, ctx["root"], env=env, timeout=self.timeout, input_text=ctx["prompt"])
        write_text(out / "events.jsonl", result["stdout"])
        write_text(out / "stderr.txt", result["stderr"])
        init, data, tools = parse_stream(result["stdout"])
        metrics = {"wall_seconds": round(time.perf_counter() - started, 3), "argv": argv[1:],
                   "tool_calls": dict(tools),
                   "command_tool_calls": sum(n for t, n in tools.items() if t in COMMAND_TOOLS)}
        if init:
            metrics.update(model=init.get("model"), tools=init.get("tools"),
                           claude_code_version=init.get("claude_code_version"))
        if data:
            for key in ("num_turns", "total_cost_usd", "duration_ms", "duration_api_ms", "usage", "session_id",
                        "is_error", "subtype", "terminal_reason", "stop_reason"):
                if key in data:
                    metrics[key] = data[key]
            metrics["permission_denials"] = len(data.get("permission_denials") or [])
            if isinstance(data.get("modelUsage"), dict):
                metrics["model_usage"] = data["modelUsage"]
        if "no_shell" in ctx["config"] and metrics["command_tool_calls"]:
            metrics["no_shell_violated"] = True
        # `is_error` must be checked: sign-in or rate-limit errors set it while `subtype` stays "success".
        failed = result["exit"] != 0 or not data or data.get("is_error") or metrics.get("no_shell_violated")
        return {"exit": 1 if failed else 0, "runner": self.name, "metrics": metrics,
                "process_exit": result["exit"]}
