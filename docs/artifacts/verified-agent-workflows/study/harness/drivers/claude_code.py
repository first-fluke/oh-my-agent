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
- Model and effort level are passed on every run, so nothing rests on a default of
  the CLI (Amendment 12). DISABLE_AUTOUPDATER keeps the pinned version in place.
"""
from __future__ import annotations

import json
import time
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path

from .base import executable, lines, run_cli, version_problem, write_prompt

SHELL_TOOLS = "Bash,Read,Edit,Write,Glob,Grep"
NO_SHELL_TOOLS = "Read,Edit,Write,Glob,Grep"
COMMAND_TOOLS = {"Bash", "PowerShell", "Monitor"}
# Session markers of a parent Claude Code process; CLAUDE_CONFIG_DIR (the login) is kept.
NESTED_ENV = ("CLAUDECODE", "CLAUDE_PID", "CLAUDE_EFFORT", "CLAUDE_AGENT_SDK_VERSION")


def clean_env(env: dict) -> dict:
    return {k: v for k, v in env.items()
            if k not in NESTED_ENV and not k.startswith("CLAUDE_CODE_") and k != "ANTHROPIC_API_KEY"}


def limit_signal(event: dict) -> dict | None:
    """What this event says about a limit that was hit. Only these three signals count (Amendment 12)."""
    kind, info = event.get("type"), event.get("rate_limit_info") or {}
    if kind == "rate_limit_event" and info.get("status") == "rejected":
        resets = info.get("resetsAt")
        return {"signal": "rate_limit_event with status rejected", "window": info.get("rateLimitType"),
                "resets_at": resets and datetime.fromtimestamp(resets, timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")}
    if kind == "assistant" and event.get("error") in ("rate_limit", "billing_error"):
        return {"signal": f"assistant message with error {event['error']}"}
    if kind == "result" and event.get("api_error_status") == 429:
        return {"signal": "result with api_error_status 429"}
    return None


def parse_stream(stream) -> tuple[dict | None, dict | None, Counter, dict | None]:
    """The init event, the result event, tool calls by name, and the reported limit, from the lines of a stream."""
    init, result, tools, limit = None, None, Counter(), None
    for line in stream:
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            continue
        if not isinstance(event, dict):
            continue
        limit = limit or limit_signal(event)
        if event.get("type") == "system" and event.get("subtype") == "init":
            init = event
        elif event.get("type") == "result":
            result = event
        elif event.get("type") == "assistant":
            for block in (event.get("message") or {}).get("content") or []:
                if isinstance(block, dict) and block.get("type") == "tool_use":
                    tools[block.get("name")] += 1
    return init, result, tools, limit


def runtime_error(status: int | None, init: dict | None, data: dict | None, limit: dict | None, pins: dict) -> dict | None:
    """How the runtime itself failed, or None. A run that reached its turn cap ended by the agent's own work."""
    if status is None:
        code, detail = "timeout", "the run reached its time limit"
    elif not data:
        code, detail = "no result", f"the CLI exited with status {status} and without a result event"
    elif data.get("is_error") and data.get("subtype") != "error_max_turns":
        code, detail = str(data.get("api_error_status") or data.get("subtype")), str(data.get("result") or data.get("errors"))
    else:
        reported = {"model": (init or {}).get("model"), "version": (init or {}).get("claude_code_version")}
        if reported == {key: pins[key] for key in reported}:
            return None
        code, detail, limit = "not the pinned runtime", f"the CLI reports {reported}", None
    return {"code": code, "detail": detail[:500], "limit": limit}


class ClaudeCodeDriver:
    name = "claude-code"

    def __init__(self, version: str, model: str, effort: str, max_turns: int = 80, timeout: int = 3600):
        self.pins = {"version": version, "model": model, "effort": effort}
        self.max_turns, self.timeout = max_turns, timeout

    def problem(self) -> str | None:
        """Why no run can start with this installation, or None."""
        return version_problem("claude", "STUDY_CLAUDE", self.pins["version"])

    def argv(self, ctx: dict) -> list[str]:
        no_shell = "no_shell" in ctx["config"]
        return [*executable("claude", "STUDY_CLAUDE"), "-p", "--model", self.pins["model"], "--effort", self.pins["effort"],
                "--output-format", "stream-json", "--verbose", "--max-turns", str(self.max_turns),
                "--setting-sources", "project", "--strict-mcp-config", "--no-session-persistence",
                "--tools", NO_SHELL_TOOLS if no_shell else SHELL_TOOLS,
                "--permission-mode", "acceptEdits" if no_shell else "bypassPermissions"]

    def run(self, ctx: dict) -> dict:
        out = Path(ctx["out"])
        write_prompt(ctx)
        argv = self.argv(ctx)
        started = time.perf_counter()
        # The prompt goes on stdin: a pointer to prompt.md outside the repository is
        # refused under acceptEdits (no-shell runs), and stdin avoids multi-line argv.
        status = run_cli(argv, ctx, dict(clean_env(ctx["env"]), DISABLE_AUTOUPDATER="1"), self.timeout,
                         out / "events.jsonl", out / "stderr.txt", input_text=ctx["prompt"])
        init, data, tools, limit = parse_stream(lines(out / "events.jsonl"))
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
        failed = status != 0 or not data or data.get("is_error") or metrics.get("no_shell_violated")
        outcome = {"exit": 1 if failed else 0, "runner": self.name, "metrics": metrics, "process_exit": status}
        error = runtime_error(status, init, data, limit, self.pins)
        return {**outcome, "runtime_error": error} if error else outcome
