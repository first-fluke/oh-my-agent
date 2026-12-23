"""R2: OpenHands CLI headless driver (DESIGN.md §2.2, D-O3). In CI it runs with a stand-in for its endpoint only.

Confirmed in the mini-win smoke test (OpenHands CLI 1.16.0, SDK 1.21.0, native
Windows, no Docker, tools in the local shell):
- Install: `uv tool install openhands==1.16.0 --python 3.12` with the release's
  own uv.lock versions as `--constraints`. Unconstrained, uv resolves
  fastmcp 4.x, which no longer pulls in authlib, and the CLI fails at import.
- `openhands --headless --json --override-with-envs -f <file>` runs one task
  without UI and auto-approves actions. With `--override-with-envs` it takes
  LLM_MODEL, LLM_API_KEY and LLM_BASE_URL from the environment.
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
- The environment is an allowlist (studylib/common.py `agent_env`) plus the key, the
  pinned endpoint and the pinned model. The agent's shell can read the key: OpenHands
  removes only SESSION_API_KEY from it (openhands/sdk/utils/command.py, v1.21.0; §9).
- Nothing from outside the project is loaded (Amendment 14, read in the source of
  CLI 1.16.0, SDK 1.21.0 and litellm 1.83.14, the versions of the release's lock):
  - Settings, MCP servers, hooks, skills, subagents, LLM profiles and caches of the user
    lie below the home directory (`~/.openhands`, `~/.agents`). Only the first two have
    a variable of their own, so every run gets an empty home. It holds one file, the
    settings (`settings`): the CLI's default agent, with a log of the API's answers.
  - The CLI always loads public skills from github.com/OpenHands/extensions. Only the
    branch can be chosen (EXTENSIONS_REF).
  - litellm loads a `.env` file from any directory above its installation and its table
    of models from GitHub's main branch, unless two documented variables say otherwise.
    The SDK itself also looks in such a file, but only for the keys of a tracing service.
  - PowerShell starts with -NoProfile, and instruction files are read from the project's
    root only.
- The conversation directory shows what was loaded: skills and hooks in
  `base_state.json`, tools and subagents in the event with the system prompt, which
  `--json` leaves out. OpenHands does not store the list of MCP servers, because it can
  hold secrets, but their tools are in that event. The model is read from the agent's
  settings: the usage statistics can name another one, if there were settings before.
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

import http.client
import json
import os
import re
import time
import urllib.request
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path

from studylib.common import discard, read_json, write_json, write_text

from .base import NOT_PINNED, executable, lines, own_home, own_variables, refused, run_cli, version_problem, write_prompt

NOTHING_FROM_OUTSIDE = {
    "EXTENSIONS_REF": "no public skills",  # no branch can have this name, so no public skills are found
    "LITELLM_MODE": "PRODUCTION",
    "LITELLM_LOCAL_MODEL_COST_MAP": "True",
}
TOOLS = {"terminal", "file_editor", "task_tracker", "task", "finish", "think"}
SUBAGENTS = {"bash-runner", "code-explorer", "general-purpose"}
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
    usage, llm = (state.get("stats") or {}).get("usage_to_metrics") or {}, (state.get("agent") or {}).get("llm") or {}
    metrics = {"conversation_id": state.get("id"), "execution_status": state.get("execution_status"),
               "endpoint": llm.get("base_url"), "model": llm.get("model"),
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
    return metrics


def settings(target: dict, canonical_name: str | None, answers: Path) -> dict:
    """The CLI's default agent (openhands_cli/utils.py, v1.16.0) for this model, told to log the raw answers of the API.

    OpenHands knows some models by name. For DeepSeek's thinking mode, for example, it sends the reasoning of earlier turns
    back, which that API demands when tools are used, but only for the names in its list (sdk/llm/utils/model_features.py).
    `canonical_name` is OpenHands' own setting for a model that has another name.
    """
    llm = {"model": target["model"], "base_url": target["endpoint"], "model_canonical_name": canonical_name,
           "log_completions": True, "log_completions_folder": str(answers)}
    return {"kind": "Agent", "llm": {**llm, "usage_id": "agent"}, "system_prompt_kwargs": {"cli_mode": True},
            "condenser": {"kind": "LLMSummarizingCondenser", "llm": {**llm, "usage_id": "condenser"}, "max_size": 80, "keep_first": 4}}


def served_by(answers: Path) -> list[dict]:
    """What every answer of the API says about the model behind it. The logs themselves repeat the whole conversation."""
    logs = (read_json(file).get("response") for file in sorted(answers.glob("*.json")))
    return [{key: answer.get(key) for key in ("id", "created", "model", "system_fingerprint")} for answer in logs if answer]


def loaded(conversations: Path) -> dict:
    """What OpenHands says that it loaded, in the conversation of the run and in those of its subagents."""
    skills, found = {}, {"hooks": set(), "tools": set(), "subagents": set()}
    for file in conversations.rglob("base_state.json"):
        state = read_json(file)
        context = (state.get("agent") or {}).get("agent_context") or {}
        skills.update((skill["name"], skill.get("source")) for skill in context.get("skills") or [])
        found["hooks"] |= {f"{hook.get('command')} at {name}" for name, matchers in (state.get("hook_config") or {}).items()
                           for matcher in matchers for hook in matcher["hooks"]}
        for event in map(read_json, sorted((file.parent / "events").glob("event-*.json"))):
            for tool in event["tools"] if event.get("kind") == "SystemPromptEvent" else []:
                found["tools"].add(("MCP " if tool["kind"] == "MCPToolDefinition" else "") + tool["title"])
                if tool["title"] == "task":
                    found["subagents"] |= set(re.findall(r"(?m)^- \*\*(.+?)\*\*:", tool["description"]))
    return {"skills": skills, **{kind: sorted(names) for kind, names in found.items()}}


def foreign(found: dict, project: Path) -> list[str]:
    """What of it does not come from the project or the pinned CLI. No base commit has hooks or subagents of its own."""
    project = Path(project).resolve()
    return [*(f"the skill {name} from {source}" for name, source in found["skills"].items()
              if not source or not Path(source).resolve().is_relative_to(project)),
            *(f"the hook {hook}" for hook in found["hooks"]),
            *(f"the tool {name}" for name in found["tools"] if name not in TOOLS),
            *(f"the subagent {name}" for name in found["subagents"] if name not in SUBAGENTS)]


def documented(pins: dict) -> dict:
    """Whether the documentation of the model names the pinned version now. `named` is None if the page cannot be read."""
    found = {"version": pins["documented_version"], "page": pins["documentation"], "named": None,
             "read": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")}
    if found["page"] and found["version"]:
        try:
            with urllib.request.urlopen(urllib.request.Request(found["page"], headers={"User-Agent": "study-harness"}), timeout=60) as answer:
                found["named"] = found["version"] in answer.read().decode("utf-8", "replace")
        except (OSError, http.client.HTTPException) as error:
            found["problem"] = f"{type(error).__name__}: {error}"
    return found


def runtime_error(status: int | None, errors: list[dict], metrics: dict, target: dict, found: list[str]) -> dict | None:
    """How the runtime itself failed, or None. A run that reached its step cap ended by the agent's own work.

    `target` is the endpoint and the model that the run should use, and `found` is what `foreign` says about it."""
    failures = [e for e in errors if e["code"] != "MaxIterationsReached"]
    limit = None
    if status is None:
        code, detail = "timeout", "the run reached its time limit"
    elif failures:
        code, detail = str(failures[-1]["code"]), str(failures[-1]["detail"])
        limit = {"signal": f"ConversationErrorEvent with code {code}"} if code == "LLMRateLimitError" else None
    elif status != 0 and not errors and metrics.get("execution_status") != "finished":
        code, detail = "exit status", f"the CLI exited with status {status} and without an error event"
    else:
        found = [f"the {key} {metrics.get(key)}" for key, value in target.items() if metrics.get(key) != value] + found
        if not found:
            return None
        code, detail = NOT_PINNED, f"the conversation shows {', '.join(found)}"
    return {"code": code, "detail": detail[:500], "limit": limit}


class OpenHandsDriver:
    name = "openhands-cli"

    def __init__(self, version: str, endpoint: str | None, model: str | None, canonical_name: str | None,
                 documented_version: str | None, documentation: str | None, timeout: int = 3600):
        self.pins = {"version": version, "endpoint": endpoint, "model": model, "canonical_name": canonical_name,
                     "documented_version": documented_version, "documentation": documentation}
        self.timeout = timeout

    def problem(self, work: Path | None = None) -> str | None:
        """Why no run can start with this installation, or None."""
        still_open = [name for name, value in self.pins.items() if not value]
        if still_open:
            return f"not pinned yet: {', '.join(still_open)} (DESIGN.md, Amendments 3 and 14)"
        if not os.environ.get("LLM_API_KEY"):
            return "LLM_API_KEY is not set"
        problem, page = version_problem("openhands", "STUDY_OPENHANDS", self.pins["version"]), documented(self.pins)
        if problem or page["named"]:
            return problem
        return f"{page['page']} " + (f"cannot be read: {page['problem']}" if page["named"] is None else f"does not name {page['version']}")

    def argv(self, prompt_file: Path) -> list[str]:
        return [*executable("openhands", "STUDY_OPENHANDS"), "--headless", "--json", "--override-with-envs", "-f", str(prompt_file)]

    def run(self, ctx: dict) -> dict:
        out = Path(ctx["out"])
        prompt_file = write_prompt(ctx)
        # A smoke test before the pins are set takes the endpoint and the model from the machine's variables.
        target = {"endpoint": self.pins["endpoint"] or os.environ.get("LLM_BASE_URL"),
                  "model": self.pins["model"] or os.environ.get("LLM_MODEL")}
        page = documented(self.pins)
        if page["named"] is False:
            return refused(self.name, f"{page['page']} does not name {page['version']}")
        conversations, home, logs = out / "conversations", out / "home", out / "answers"
        env = {**ctx["env"], **own_home(home), **NOTHING_FROM_OUTSIDE, **own_variables("LLM_API_KEY"),
               "LLM_BASE_URL": target["endpoint"] or "", "LLM_MODEL": target["model"] or "",
               "OPENHANDS_WORK_DIR": str(ctx["root"]), "OPENHANDS_CONVERSATIONS_DIR": str(conversations),
               "OPENHANDS_SUPPRESS_BANNER": "1", "PYTHONUTF8": "1", "PYTHONIOENCODING": "utf-8"}
        write_json(home / ".openhands/agent_settings.json", settings(target, self.pins["canonical_name"], logs))
        started = time.perf_counter()
        status = run_cli(self.argv(prompt_file), ctx, env, self.timeout, out / "stdout.txt", out / "stderr.txt")
        events = parse_events(lines(out / "stdout.txt"))
        actions = [e for e in events if e.get("source") == "agent" and "action" in e]
        tools = Counter(e.get("tool_name") for e in actions)
        metrics = {"wall_seconds": round(time.perf_counter() - started, 3), "events": len(events),
                   "action_events": len(actions), "tool_calls": dict(tools),
                   "command_tool_calls": tools.get("terminal", 0), "documented": page, **conversation_metrics(conversations)}
        answers, found = served_by(logs), loaded(conversations)
        write_text(out / "answers.jsonl", "".join(json.dumps(answer) + "\n" for answer in answers))
        metrics["listed"] = {**found, "answers": sorted({f"{a['model']} {a['system_fingerprint']}" for a in answers})}
        for own in (home, logs):
            discard(own)
        errors = [{"code": e.get("code"), "detail": e.get("detail")} for e in events
                  if e.get("kind") == "ConversationErrorEvent"]
        if errors:
            # For example {"code": "LLMRateLimitError", "detail": "... insufficient balance"}: the
            # endpoint failed, not the agent. run_task classes the run as a harness failure with it.
            metrics["runtime_errors"] = errors
        failed = status != 0 or metrics.get("execution_status") not in ("finished", None)
        outcome = {"exit": 1 if failed else 0, "runner": self.name, "metrics": metrics, "process_exit": status}
        error = runtime_error(status, errors, metrics, target, foreign(found, ctx["root"]))
        return {**outcome, "runtime_error": error} if error else outcome
