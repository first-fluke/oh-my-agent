"""Real agent drivers. In CI they run with stand-ins only: R1 for the CLI, R2 for its endpoint.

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
    # R2's endpoint and model are the owner's choice and still open (Amendments 3 and 14).
    # - `canonical_name` is the model name whose rules OpenHands applies. It is `model` itself, unless OpenHands does not know it.
    # - A model name can be an alias that the provider moves to a newer version. So the version that the provider's
    #   documentation names for it is pinned too, with the page that has to name it.
    "R2": {"driver": "openhands", "version": "1.16.0", "endpoint": None, "model": None, "canonical_name": None,
           "documented_version": None, "documentation": None},
}


def load_driver(runtime: str):
    pins = dict(RUNTIMES[runtime])
    return DRIVERS[pins.pop("driver")](**pins)
