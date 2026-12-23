"""R2: OpenHands CLI headless driver (DESIGN.md §2.2, D-O3). Not executed in CI.

Confirmed in the mini-win smoke test (OpenHands CLI 1.16.0, SDK 1.21.0, native
Windows, no Docker, tools in the local shell):
- Install: `uv tool install openhands==1.16.0 --python 3.12` with the release's
  own uv.lock versions as `--constraints`. Unconstrained, uv resolves
  fastmcp 4.x, which no longer pulls in authlib, and the CLI fails at import.
- `openhands --headless --json --override-with-envs -f <file>` runs one task
  without UI and auto-approves actions. With `--override-with-envs` it needs
  LLM_MODEL and LLM_API_KEY (and LLM_BASE_URL for an OpenAI-compatible
  endpoint) and no persisted settings.
- On a non-UTF-8 Windows console (cp949 on mini-win) the CLI crashes printing
  ✓ and emoji, so PYTHONUTF8=1 and PYTHONIOENCODING=utf-8 are set.
- `--json` stdout interleaves human-readable lines with one-line JSON events;
  only lines starting with `{` are events. Agent actions carry `action` and
  `tool_name` (`terminal`, `file_editor`, `task_tracker`, `finish`, ...).
- The events carry no token or cost fields. They are in the conversation's
  `base_state.json` under `stats.usage_to_metrics.<usage_id>`
  (`agent`, `condenser`): `accumulated_cost`, `accumulated_token_usage`
  {`prompt_tokens`, `completion_tokens`, `cache_read_tokens`,
  `cache_write_tokens`, `reasoning_tokens`} and one `token_usages` entry per
  LLM call. `accumulated_cost` is 0.0 for endpoints litellm has no price for.
  The driver points OPENHANDS_CONVERSATIONS_DIR into the run's output folder to
  find that file. The API key is stored masked there.
- The terminal tool runs PowerShell on Windows; `oma` resolves to the shim's
  oma.cmd through PATHEXT.
- The environment is an allowlist (studylib/common.py `agent_env`) plus the key and
  the address of the endpoint. The agent's shell can read the key: OpenHands removes
  only SESSION_API_KEY from it (openhands/sdk/utils/command.py, v1.21.0; §9).
- When the conversation ends in an error (seen in the smoke test: the endpoint's
  429 "insufficient balance"), the stream carries a `ConversationErrorEvent`
  with `code` and `detail`. They are copied into the run's metrics and returned
  as `runtime_error`, so run_task classes the run as a harness failure with its
  cause instead of an agent failure. `code` is the class name of the SDK's error;
  every HTTP 429 becomes `LLMRateLimitError` (openhands/sdk/llm/exceptions/mapping.py,
  v1.21.0), which is the one signal for a limit (Amendment 12).
- New conversations always get the default CLI tools (terminal, file_editor,
  task_tracker, task_tool_set); no flag or setting removes the terminal. The
  no-shell configuration (S1, P1) therefore uses the shim's `deny_verify` mode:
  the agent can still run commands, but `oma agent verify` is refused, which
  gives the same evidence state (no receipts). This difference from R1 is
  recorded.
"""
from __future__ import annotations

import json
import os
import time
from collections import Counter
from pathlib import Path

from studylib.common import read_json

from .base import NOT_PINNED, executable, lines, own_variables, run_cli, version_problem, write_prompt

TOKEN_KEYS = ("prompt_tokens", "completion_tokens", "cache_read_tokens", "cache_write_tokens", "reasoning_tokens")


def parse_events(stream) -> list[dict]:
    events = []
    for line in stream:
        if not line.startswith("{"):
            continue
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            continue
        if isinstance(event, dict):
            events.append(event)
    return events


def conversation_metrics(conversations: Path) -> dict:
    states = sorted(conversations.glob("*/base_state.json"), key=lambda p: p.stat().st_mtime)
    if not states:
        return {}
    state = read_json(states[-1])
    usage = (state.get("stats") or {}).get("usage_to_metrics") or {}
    metrics = {"conversation_id": state.get("id"), "execution_status": state.get("execution_status"),
               "tools": [t.get("name") for t in (state.get("agent") or {}).get("tools", [])],
               "cost": 0.0, "llm_calls": 0, **{k: 0 for k in TOKEN_KEYS}, "by_usage": {}}
    for usage_id, entry in usage.items():
        tokens = entry.get("accumulated_token_usage") or {}
        calls = len(entry.get("token_usages") or [])
        metrics["by_usage"][usage_id] = {"model": entry.get("model_name"), "cost": entry.get("accumulated_cost"),
                                         "llm_calls": calls, **{k: tokens.get(k, 0) for k in TOKEN_KEYS}}
        metrics["cost"] += entry.get("accumulated_cost") or 0.0
        metrics["llm_calls"] += calls
        for key in TOKEN_KEYS:
            metrics[key] += tokens.get(key) or 0
    metrics["model"] = (metrics["by_usage"].get("agent") or {}).get("model")
    return metrics


def runtime_error(status: int | None, errors: list[dict], metrics: dict, model: str | None) -> dict | None:
    """How the runtime itself failed, or None. A run that reached its step cap ended by the agent's own work."""
    failures = [e for e in errors if e["code"] != "MaxIterationsReached"]
    limit = None
    if status is None:
        code, detail = "timeout", "the run reached its time limit"
    elif failures:
        code, detail = str(failures[-1]["code"]), str(failures[-1]["detail"])
        limit = {"signal": f"ConversationErrorEvent with code {code}"} if code == "LLMRateLimitError" else None
    elif status != 0 and not errors and metrics.get("execution_status") != "finished":
        code, detail = "exit status", f"the CLI exited with status {status} and without an error event"
    elif model and metrics.get("model") != model:
        code, detail = NOT_PINNED, f"the conversation reports the model {metrics.get('model')}"
    else:
        return None
    return {"code": code, "detail": detail[:500], "limit": limit}


class OpenHandsDriver:
    name = "openhands-cli"

    def __init__(self, version: str, model: str | None, timeout: int = 3600):
        self.pins = {"version": version, "model": model}
        self.timeout = timeout

    def problem(self, work: Path | None = None) -> str | None:
        """Why no run can start with this installation, or None."""
        if not self.pins["model"]:
            return "no pinned model id yet (DESIGN.md, Amendment 3)"
        return version_problem("openhands", "STUDY_OPENHANDS", self.pins["version"])

    def argv(self, prompt_file: Path) -> list[str]:
        argv = [*executable("openhands", "STUDY_OPENHANDS"), "--headless", "--json", "-f", str(prompt_file)]
        if os.environ.get("STUDY_OPENHANDS_ENV_OVERRIDE") == "1":
            argv.append("--override-with-envs")
        return argv

    def run(self, ctx: dict) -> dict:
        out = Path(ctx["out"])
        prompt_file = write_prompt(ctx)
        conversations = out / "conversations"
        env = {**ctx["env"], **own_variables("LLM_API_KEY", "LLM_BASE_URL", "LLM_MODEL"),
               "OPENHANDS_WORK_DIR": str(ctx["root"]), "OPENHANDS_CONVERSATIONS_DIR": str(conversations),
               "OPENHANDS_SUPPRESS_BANNER": "1", "PYTHONUTF8": "1", "PYTHONIOENCODING": "utf-8"}
        if self.pins["model"]:
            env["LLM_MODEL"] = self.pins["model"]  # read with --override-with-envs
        started = time.perf_counter()
        status = run_cli(self.argv(prompt_file), ctx, env, self.timeout, out / "stdout.txt", out / "stderr.txt")
        events = parse_events(lines(out / "stdout.txt"))
        actions = [e for e in events if e.get("source") == "agent" and "action" in e]
        tools = Counter(e.get("tool_name") for e in actions)
        metrics = {"wall_seconds": round(time.perf_counter() - started, 3), "events": len(events),
                   "action_events": len(actions), "tool_calls": dict(tools),
                   "command_tool_calls": tools.get("terminal", 0), **conversation_metrics(conversations)}
        errors = [{"code": e.get("code"), "detail": e.get("detail")} for e in events
                  if e.get("kind") == "ConversationErrorEvent"]
        if errors:
            # For example {"code": "LLMRateLimitError", "detail": "... insufficient balance"}: the
            # endpoint failed, not the agent. run_task classes the run as a harness failure with it.
            metrics["runtime_errors"] = errors
        failed = status != 0 or metrics.get("execution_status") not in ("finished", None)
        outcome = {"exit": 1 if failed else 0, "runner": self.name, "metrics": metrics, "process_exit": status}
        error = runtime_error(status, errors, metrics, self.pins["model"])
        return {**outcome, "runtime_error": error} if error else outcome
