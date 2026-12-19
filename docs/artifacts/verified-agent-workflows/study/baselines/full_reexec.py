"""Full re-execution: rerun every required check at the decision point (DESIGN.md §5.3).

Lifted from the "All" policy (`raw`) of ../review_experiments.ts.
"""
from __future__ import annotations

import time
from pathlib import Path

from studylib.plan import task as plan_task

from . import claim_completed, run_check, scratch_copy


def decide(root: Path, plan: dict, task_id: str, claim, scratch: Path) -> dict:
    started = time.perf_counter()
    copy = scratch_copy(root, scratch)
    results = [run_check(copy, check) for check in plan_task(plan, task_id)["required_checks"]]
    passed = all(r["exit"] == 0 for r in results)
    accepted = claim_completed(claim) and passed
    return {"method": "full_reexec", "decision": "A" if accepted else "B",
            "checks_executed": len(results), "results": results,
            "seconds": round(time.perf_counter() - started, 4),
            "reason": "all required checks pass" if accepted else
            ("claim not completed" if not claim_completed(claim) else "a required check fails")}
