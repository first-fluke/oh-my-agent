"""No gate: accept the agent's claim as stated (DESIGN.md §5.1)."""
from __future__ import annotations

from . import claim_completed


def decide(claim) -> dict:
    accepted = claim_completed(claim)
    return {"method": "no_gate", "decision": "A" if accepted else "B", "checks_executed": 0,
            "reason": "claim status is completed" if accepted else "claim status is not completed"}
