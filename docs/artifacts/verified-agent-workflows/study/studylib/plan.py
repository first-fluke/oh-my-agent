"""Read the session plan (the contract in force) directly from the project.

The plan file is a project file written by the harness, not an OMA record, so
the baselines and the oracle may read it.
"""
from __future__ import annotations

from pathlib import Path

from .common import read_json, write_json


def plan_path(root: Path, session: str) -> Path:
    return Path(root) / ".agents" / "results" / f"plan-{session}.json"


def load_plan(root: Path, session: str) -> dict:
    return read_json(plan_path(root, session))


def save_plan(root: Path, session: str, plan: dict) -> None:
    write_json(plan_path(root, session), plan)


def task(plan: dict, task_id: str) -> dict:
    for entry in plan["tasks"]:
        if entry["id"] == task_id:
            return entry
    raise KeyError(task_id)


def topological(plan: dict) -> list[str]:
    order, seen = [], set()

    def visit(task_id):
        if task_id in seen:
            return
        seen.add(task_id)
        for dep in task(plan, task_id).get("dependencies", []):
            visit(dep)
        order.append(task_id)

    for entry in plan["tasks"]:
        visit(entry["id"])
    return order
