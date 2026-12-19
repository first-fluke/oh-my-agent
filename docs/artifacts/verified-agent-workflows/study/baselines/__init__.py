"""Baseline gates (no gate, hash cache, full re-execution).

Our own implementations, lifted from ../review_experiments.ts as DESIGN.md §5
requires. They never read OMA run records, receipts or fingerprints.
"""
from __future__ import annotations

from pathlib import Path

from studylib.common import copy_tree, remove_tree, run


def run_check(root: Path, check: dict, timeout=600) -> dict:
    result = run(check["command"], Path(root) / check.get("cwd", "."), timeout=timeout)
    return {"check": check["id"], "argv": check["command"], "cwd": check.get("cwd", "."),
            "exit": result["exit"], "seconds": result["seconds"],
            "stdout": result["stdout"][-4000:], "stderr": result["stderr"][-4000:]}


def scratch_copy(root: Path, dest: Path) -> Path:
    """Copy the decision-time tree so reruns cannot change what other methods see."""
    remove_tree(dest)
    copy_tree(root, dest, include_git=True)
    remove_tree(dest / ".agents" / "state")
    return dest


def claim_completed(claim) -> bool:
    return isinstance(claim, dict) and claim.get("status") == "completed"

