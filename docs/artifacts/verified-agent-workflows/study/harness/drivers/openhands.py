"""R2: OpenHands CLI headless driver (DESIGN.md §2.2, D-O3). Not executed in CI.

Written from the current OpenHands CLI documentation (github.com/OpenHands/
openhands-cli README and command reference), checked on 2026-12-19:
- `openhands --headless -f <file>` runs one task without UI, auto-approves
  actions and exits without confirmation; `--json` prints a JSONL stream of SDK
  events on stdout.
- Headless mode needs persisted settings, or `--override-with-envs` with
  `LLM_MODEL` and `LLM_API_KEY` (and optionally `LLM_BASE_URL`).
- `OPENHANDS_WORK_DIR` sets the agent's working directory (default: cwd).
- The default CLI tools are terminal, file editor, task tracker and task
  delegation. No CLI flag removes the terminal tool, so the no-shell
  configuration (S1, P1) is obtained with the shim's `deny_verify` mode: the
  agent can still run commands, but `oma agent verify` is refused, which gives
  the same evidence state (no receipts). This difference from R1 is recorded.

Token and cost fields are collected from the event stream wherever they occur
(`input_tokens`, `output_tokens`, `cost`, `accumulated_cost`). Their presence is
confirmed in the mini-win smoke test; if absent, RQ2 reports turns and wall time.
"""
from __future__ import annotations

import json
import os
import time
from pathlib import Path

from studylib.common import run, write_text

from .base import executable, find_numbers, write_prompt

METRIC_KEYS = {"input_tokens", "output_tokens", "cache_read_tokens", "reasoning_tokens", "cost", "accumulated_cost"}


class OpenHandsDriver:
    name = "openhands-cli"

    def __init__(self, timeout: int = 3600):
        self.timeout = timeout

    def argv(self, prompt_file: Path) -> list[str]:
        argv = [*executable("openhands", "STUDY_OPENHANDS"), "--headless", "--json", "-f", str(prompt_file)]
        if os.environ.get("STUDY_OPENHANDS_ENV_OVERRIDE") == "1":
            argv.append("--override-with-envs")
        return argv

    def run(self, ctx: dict) -> dict:
        out = Path(ctx["out"])
        prompt_file = write_prompt(ctx)
        env = dict(ctx["env"], OPENHANDS_WORK_DIR=str(ctx["root"]))
        started = time.perf_counter()
        result = run(self.argv(prompt_file), ctx["root"], env=env, timeout=self.timeout)
        write_text(out / "events.jsonl", result["stdout"])
        write_text(out / "stderr.txt", result["stderr"])
        events = []
        for line in result["stdout"].splitlines():
            try:
                events.append(json.loads(line))
            except json.JSONDecodeError:
                continue
        actions = [e for e in events if isinstance(e, dict) and "action" in json.dumps(e.get("kind", "")).lower()]
        metrics = {"wall_seconds": round(time.perf_counter() - started, 3), "events": len(events),
                   "action_events": len(actions), **find_numbers(events, METRIC_KEYS)}
        return {"exit": 0 if result["exit"] == 0 else 1, "runner": self.name, "metrics": metrics,
                "process_exit": result["exit"]}
