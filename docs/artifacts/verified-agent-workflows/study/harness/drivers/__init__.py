"""Real agent drivers. In CI they run with stand-ins only: R1 for the CLI, R2 for its endpoint.

A driver implements `run(ctx) -> {"exit", "runner", "metrics", ...}` with the
same context the scripted self-test runner receives (see harness/run_task.py).
If the runtime itself failed, the result also has `runtime_error`: `code`,
`detail` and `limit`, the named signal by which the runtime or the API reported
a usage, quota or rate limit (DESIGN.md §7.3, Amendment 12) or refused the key
(Amendment 15), or None.
"""
from __future__ import annotations

from .claude_code import ClaudeCodeDriver
from .openhands import OpenHandsDriver

DRIVERS = {"claude_code": ClaudeCodeDriver, "openhands": OpenHandsDriver}
# The pinned runtimes and their models (DESIGN.md §2.2, Amendments 2, 3, 12 and 15). How a CLI gets them is in its driver.
RUNTIMES = {
    "R1": {"driver": "claude_code", "version": "2.1.353", "model": "claude-opus-5-5", "effort": "medium"},
    # R2's model is GPT-6 Luna on OpenAI's own API (Amendment 15).
    # - `model` is OpenAI's model id with the name of the provider in front, as litellm needs it. The API gets the id alone.
    # - `canonical_name` is the model whose rules OpenHands applies. This OpenHands is older than GPT-6, so it is the newest
    #   model of OpenAI that it knows. The API never sees this name.
    # - OpenAI has no dated version of this model. What is pinned instead is the line of its page that would name one.
    "R2": {"driver": "openhands", "version": "1.16.0", "endpoint": "https://api.openai.com/v1", "model": "openai/gpt-6-luna",
           "effort": "medium", "canonical_name": "openai/gpt-5.5", "documented_version": "Default snapshot: `gpt-6-luna`",
           "documentation": "https://developers.openai.com/api/docs/models/gpt-6-luna.md"},
}


def load_driver(runtime: str):
    pins = dict(RUNTIMES[runtime])
    return DRIVERS[pins.pop("driver")](**pins)
