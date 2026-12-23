"""Real agent drivers (not executed in CI; a later worker smoke-tests them on mini-win).

A driver implements `run(ctx) -> {"exit", "runner", "metrics", ...}` with the
same context the scripted self-test runner receives (see harness/run_task.py).
If the runtime itself failed, the result also has `runtime_error`: `code`,
`detail` and `limit`, the named signal by which the runtime or the API reported
a usage, quota or rate limit, or None (DESIGN.md §7.3, Amendment 12).
"""
from __future__ import annotations

from .claude_code import ClaudeCodeDriver
from .openhands import OpenHandsDriver

DRIVERS = {"claude_code": ClaudeCodeDriver, "openhands": OpenHandsDriver}
# The pinned runtimes (DESIGN.md §2.2, Amendments 2, 3 and 12). Everything passed to a CLI on purpose is here.
RUNTIMES = {
    "R1": {"driver": "claude_code", "version": "2.1.353", "model": "claude-opus-5-5", "effort": "medium"},
    "R2": {"driver": "openhands", "version": "1.16.0", "model": None},  # open until R2's smoke test (Amendment 3)
}


def load_driver(runtime: str):
    pins = dict(RUNTIMES[runtime])
    return DRIVERS[pins.pop("driver")](**pins)
