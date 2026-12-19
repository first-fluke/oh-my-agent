"""Real agent drivers (not executed in CI; a later worker smoke-tests them on mini-win).

A driver implements `run(ctx) -> {"exit", "runner", "metrics", ...}` with the
same context the scripted self-test runner receives (see harness/run_task.py).
"""
from __future__ import annotations


def load_driver(name: str, spec: dict):
    if name == "claude_code":
        from .claude_code import ClaudeCodeDriver
        return ClaudeCodeDriver()
    if name == "openhands":
        from .openhands import OpenHandsDriver
        return OpenHandsDriver()
    raise ValueError(name)
