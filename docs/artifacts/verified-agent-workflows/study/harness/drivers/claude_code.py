"""R1: Claude Code headless driver (DESIGN.md §2.2, D-O3). Not executed in CI.

Written from the current Claude Code documentation (code.claude.com, "Run
Claude Code programmatically" / CLI reference), checked on 2026-12-19:
- `claude -p <prompt> --output-format json` prints one JSON result with
  `result`, `is_error`, `num_turns`, `total_cost_usd`, `usage`, `modelUsage`
  and `session_id`. `is_error` must be checked: sign-in or rate-limit errors
  set it while `subtype` stays "success".
- `--permission-mode bypassPermissions` lets a headless run act without prompts;
  `--disallowedTools Bash` removes the shell for the no-shell configuration (S1, P1).
- `--max-turns N` bounds a run.

It uses the installation's existing login. It never requires or sets
ANTHROPIC_API_KEY. Turns, tokens and cost are recorded only where the JSON
reports them; the model identifier is taken from the `modelUsage` keys.

To confirm in the mini-win smoke test: the `claude` path (npm `.cmd` shim or
native `.exe`), that Bash can run `oma` (the shim launcher `oma.cmd` is first on
PATH), and the JSON fields above on the installed version.
"""
from __future__ import annotations

import json
import os
import time
from pathlib import Path

from studylib.common import run, write_text

from .base import executable, pointer, write_prompt


class ClaudeCodeDriver:
    name = "claude-code"

    def __init__(self, max_turns: int = 80, timeout: int = 3600):
        self.max_turns, self.timeout = max_turns, timeout

    def argv(self, ctx: dict, prompt_file: Path) -> list[str]:
        argv = [*executable("claude", "STUDY_CLAUDE"), "-p", pointer(prompt_file), "--output-format", "json",
                "--max-turns", str(self.max_turns)]
        if "no_shell" in ctx["config"]:
            argv += ["--permission-mode", "acceptEdits", "--disallowedTools", "Bash"]
        else:
            argv += ["--permission-mode", "bypassPermissions"]
        if os.environ.get("STUDY_CLAUDE_MODEL"):
            argv += ["--model", os.environ["STUDY_CLAUDE_MODEL"]]
        return argv

    def run(self, ctx: dict) -> dict:
        out = Path(ctx["out"])
        prompt_file = write_prompt(ctx)
        env = dict(ctx["env"])
        started = time.perf_counter()
        result = run(self.argv(ctx, prompt_file), ctx["root"], env=env, timeout=self.timeout)
        write_text(out / "stdout.json", result["stdout"])
        write_text(out / "stderr.txt", result["stderr"])
        metrics = {"wall_seconds": round(time.perf_counter() - started, 3)}
        try:
            data = json.loads(result["stdout"])
        except json.JSONDecodeError:
            data = None
        if isinstance(data, dict):
            for key in ("num_turns", "total_cost_usd", "usage", "session_id", "is_error", "subtype"):
                if key in data:
                    metrics[key] = data[key]
            if isinstance(data.get("modelUsage"), dict):
                metrics["models"] = sorted(data["modelUsage"])
                metrics["model_usage"] = data["modelUsage"]
        failed = result["exit"] != 0 or not isinstance(data, dict) or data.get("is_error")
        return {"exit": 1 if failed else 0, "runner": self.name, "metrics": metrics,
                "process_exit": result["exit"]}
