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
- The environment is an allowlist (studylib/common.py `agent_env`) plus
  CLAUDE_CONFIG_DIR, the login. So no variable of a parent Claude Code session and
  no API key reaches the CLI.
- Model and effort level are passed on every run, so nothing rests on a default of
  the CLI (Amendment 12). DISABLE_AUTOUPDATER keeps the pinned version in place.
- CLAUDE_CODE_DISABLE_AUTO_MEMORY=1 switches auto memory off (Amendment 13). Its
  directory lies in the config directory and is named after the project's path, so a
  resolution run could read what the repetition at the same path had noted.
- Every run has a folder of its own for temporary files, which the driver deletes
  (Amendment 16). The CLI keeps the output of background commands in `claude/` there,
  for about 30 days, so in the machine's folder the agent of a later run could read it.
  In the config directory a run leaves only an empty folder, `session-env/<session id>`.
- In Git Bash, `/tmp` is that own folder only if no other Git Bash is open. On Windows,
  the record therefore says which programs of a Git Bash were running when the CLI was
  started and when it had ended (Amendment 17). The run goes on in either case.
- The init event has to show the pinned runtime and nothing of the user's or the
  machine's own configuration (`foreign`). The rules ask where an entry comes from and
  not for its name, because the lists of built-in skills, subagents and plugins can
  change with server-side flags although the version is pinned. The lists are recorded.
- The init event does not name instruction files above the project, which
  `--setting-sources project` also loads, so the driver looks for those itself.
"""
from __future__ import annotations

import csv
import json
import os
import re
import sys
import time
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path

from studylib.common import discard, run

from .base import (
    NOT_PINNED, executable, files_above, lines, own_temp, own_variables, refused, run_cli, version_problem, write_prompt,
)

SHELL_TOOLS = "Bash,Read,Edit,Write,Glob,Grep"
NO_SHELL_TOOLS = "Read,Edit,Write,Glob,Grep"
COMMAND_TOOLS = {"Bash", "PowerShell", "Monitor"}
# The names that the recorded init events of 2.1.353 list (16 drafting sessions and both smoke runs). A run may list
# others, see above. They only settle whether a listed name that this machine defines too can be the built-in one.
BUILT_IN = {"skills": frozenset("""
    batch claude-api claude-approvals code-review dataviz debug deep-research design-sync doctor eval-builder
    fewer-permission-prompts loop plugin-authoring run run-skill-generator schedule simplify update-config verify
    workflow-authoring""".split()),
            "agents": frozenset("claude Explore general-purpose Plan statusline-setup web-fetch".split())}
# Fields of the init event that a configuration can change, with the only value that the design allows.
UNCONFIGURED = {"mcp_servers": [], "output_style": "default", "additional_directories": [], "apiKeySource": "none",
                "fast_mode_state": "off", "sandbox_enabled": False}
# Instruction files that Claude Code also reads from the directories above the project (docs, page memory).
INSTRUCTIONS = ("CLAUDE.md", "CLAUDE.local.md", ".claude/CLAUDE.md", ".claude/rules", "AGENTS.md", ".claude/AGENTS.md")
# Where an organisation configures Claude Code for the whole machine (docs, page managed-settings).
MACHINE_WIDE = {"win32": Path(os.environ.get("PROGRAMFILES", "C:/Program Files"), "ClaudeCode"),
                "darwin": Path("/Library/Application Support/ClaudeCode")}.get(sys.platform, Path("/etc/claude-code"))


def instructions_from_outside(project: Path) -> str | None:
    """What would tell the agent something that is not in its project, or None. No base commit has such a file itself."""
    machine_wide = MACHINE_WIDE / "CLAUDE.md"
    found = files_above(project, INSTRUCTIONS) + ([str(machine_wide)] if machine_wide.exists() else [])
    return f"Claude Code would read instructions from outside the project: {', '.join(found)}" if found else None


def defined_here(project: Path) -> dict:
    """The names of all skills and subagents that the user, the machine or the project defines, whether loaded or not.

    The skills of a claude.ai account are synced to skills/synced/ and can change on any day, so every run looks again.
    """
    skills, subagents = set(), set()
    user = Path(os.environ.get("CLAUDE_CONFIG_DIR") or Path.home() / ".claude")
    for base in (user, MACHINE_WIDE / ".claude", Path(project) / ".claude"):
        for file in (base / "skills").rglob("SKILL.md"):
            skills.update((file.parent.name, *_name_field(file)))
        skills.update(file.stem for file in (base / "commands").rglob("*.md"))
        for file in (base / "agents").rglob("*.md"):
            subagents.update(_name_field(file))
    return {"skills": skills, "agents": subagents}


def _name_field(file: Path) -> list[str]:
    head = file.read_text(encoding="utf-8", errors="replace")[:4000]
    return re.findall(r"""(?m)^name:[ \t]*["']?([^"'\r\n]+?)["']?[ \t]*\r?$""", head)[:1]


def foreign(init: dict, tools: str, defined: dict) -> list[str]:
    """What the init event shows beyond the pinned runtime: a configuration of the user or the machine, or a memory.

    For plugins the event names the origin. For skills and subagents it gives names only. A name that is `defined` on
    this machine and is not known as built in shows that the definitions from here were loaded.
    """
    found = [f"{key} {init[key]}" for key, allowed in UNCONFIGURED.items() if init.get(key, allowed) != allowed]
    memory = init.get("memory_paths") or {}
    found += [f"memory path {path}" for path in (memory.values() if isinstance(memory, dict) else [memory]) if path]
    found += [f"plugin {p.get('name')}" for p in init.get("plugins") or [] if p.get("path") != "builtin"]
    found += [f"plugin {e.get('plugin')}" for e in init.get("plugin_errors") or [] if not str(e.get("plugin")).endswith("@builtin")]
    found += [f"{name} from the {kind} defined on this machine" for kind in ("skills", "agents")
              for name in init.get(kind) or [] if name in defined[kind] and name not in BUILT_IN[kind]]
    if set(init.get("tools") or []) != set(tools.split(",")):
        found.append(f"tools {init.get('tools')}")
    return found


def open_git_bash() -> list[str] | None:
    """The programs of a Git Bash that are running on this Windows machine, or None if Windows does not say (Amendment 17).

    They share one `/tmp`. Its place lies in the memory of their common runtime, msys-2.0.dll. The first program sets it, and it
    stays until the last one has ended. So every program with this runtime counts, not only the shell.
    """
    outcome = run(["tasklist", "/M", "msys-2.0.dll", "/FO", "CSV", "/NH"], Path.cwd(), timeout=60)
    if outcome["exit"] != 0:
        return None
    # Without such a program there is one line of text, in the language of the system.
    return sorted(row[0] for row in csv.reader(line for line in outcome["stdout"].splitlines() if line.startswith('"')))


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


def runtime_error(status: int | None, init: dict | None, data: dict | None, limit: dict | None, pins: dict,
                  found: list[str]) -> dict | None:
    """How the runtime itself failed, or None. A run that reached its turn cap ended by the agent's own work.

    `found` is what `foreign` says about the init event."""
    if status is None:
        code, detail = "timeout", "the run reached its time limit"
    elif not data:
        code, detail = "no result", f"the CLI exited with status {status} and without a result event"
    elif data.get("is_error") and data.get("subtype") != "error_max_turns":
        code, detail = str(data.get("api_error_status") or data.get("subtype")), str(data.get("result") or data.get("errors"))
    else:
        reported = {"model": (init or {}).get("model"), "version": (init or {}).get("claude_code_version")}
        found = [f"{key} {value}" for key, value in reported.items() if value != pins[key]] + found
        if not found:
            return None
        code, detail, limit = NOT_PINNED, f"the init event shows {', '.join(found)}", None
    return {"code": code, "detail": detail[:500], "limit": limit}


class ClaudeCodeDriver:
    name = "claude-code"

    def __init__(self, version: str, model: str, effort: str, max_turns: int = 80, timeout: int = 3600):
        self.pins = {"version": version, "model": model, "effort": effort}
        self.max_turns, self.timeout = max_turns, timeout

    def problem(self, work: Path | None = None) -> str | None:
        """Why no run can start with this installation, in projects below `work`, or None."""
        return version_problem("claude", "STUDY_CLAUDE", self.pins["version"], work) \
            or (instructions_from_outside(work / "project") if work else None)

    def tools(self, ctx: dict) -> str:
        return NO_SHELL_TOOLS if "no_shell" in ctx["config"] else SHELL_TOOLS

    def argv(self, ctx: dict) -> list[str]:
        no_shell = "no_shell" in ctx["config"]
        return [*executable("claude", "STUDY_CLAUDE"), "-p", "--model", self.pins["model"], "--effort", self.pins["effort"],
                "--output-format", "stream-json", "--verbose", "--max-turns", str(self.max_turns),
                "--setting-sources", "project", "--strict-mcp-config", "--no-session-persistence",
                "--tools", self.tools(ctx),
                "--permission-mode", "acceptEdits" if no_shell else "bypassPermissions"]

    def run(self, ctx: dict) -> dict:
        out = Path(ctx["out"])
        write_prompt(ctx)
        outside = instructions_from_outside(ctx["root"])
        if outside:
            return refused(self.name, outside)
        defined = defined_here(ctx["root"])
        argv, temp = self.argv(ctx), out / "tmp"
        env = {**ctx["env"], **own_temp(temp), **own_variables("CLAUDE_CONFIG_DIR"), "DISABLE_AUTOUPDATER": "1",
               "CLAUDE_CODE_DISABLE_AUTO_MEMORY": "1"}
        on_windows = os.name == "nt"
        git_bash = {"start": open_git_bash()} if on_windows else {}
        started = time.perf_counter()
        # The prompt goes on stdin: a pointer to prompt.md outside the repository is
        # refused under acceptEdits (no-shell runs), and stdin avoids multi-line argv.
        status = run_cli(argv, ctx, env, self.timeout, out / "events.jsonl", out / "stderr.txt", input_text=ctx["prompt"])
        seconds = round(time.perf_counter() - started, 3)
        if on_windows:
            git_bash["end"] = open_git_bash()
        discard(temp)
        init, data, tools, limit = parse_stream(lines(out / "events.jsonl"))
        metrics = {"wall_seconds": seconds, "argv": argv[1:], **({"git_bash": git_bash} if on_windows else {}),
                   "tool_calls": dict(tools),
                   "command_tool_calls": sum(n for t, n in tools.items() if t in COMMAND_TOOLS),
                   "defined_here": {kind: sorted(names) for kind, names in defined.items()}}
        if init:
            metrics.update(model=init.get("model"), tools=init.get("tools"),
                           claude_code_version=init.get("claude_code_version"),
                           listed={"skills": init.get("skills"), "subagents": init.get("agents"),
                                   "plugins": [plugin.get("name") for plugin in init.get("plugins") or []]})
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
        error = runtime_error(status, init, data, limit, self.pins, foreign(init or {}, self.tools(ctx), defined))
        return {**outcome, "runtime_error": error} if error else outcome
