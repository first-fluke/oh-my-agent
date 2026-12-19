"""Hash cache baseline (DESIGN.md §5.2).

Keys are lifted from `fileTree`/`cacheKeys` in ../review_experiments.ts: the
task key hashes the task id, its declared checks, the sorted declared inputs
(mode and content, recursive sorted walk for directories, a `missing` marker),
and recursively the keys of declared dependencies. The "out" key also hashes
each artifact named in the task's accepted claim ("Out" policy); the "in" key
does not ("In" policy, the sensitivity column).

Records come from the same check executions OMA records: the `oma` shim
computes the input key before and after each agent-issued `oma agent verify`
and appends one record per check. Strong variant: a record whose key changed
during the execution is never a hit.

This module computes its own keys; it never calls OMA's fingerprint.
"""
from __future__ import annotations

import json
import os
import stat
import time
from pathlib import Path

from studylib.common import canonical, project_files, rel, sha256_bytes, sha256_file
from studylib.plan import task as plan_task

from . import claim_completed, run_check, scratch_copy


def file_tree(root: Path, name: str):
    path = Path(root) / name
    try:
        info = os.lstat(path)
    except FileNotFoundError:
        return [name, "missing"]
    if stat.S_ISLNK(info.st_mode):
        raise ValueError(f"hash cache inputs must not contain symlinks: {name}")
    if stat.S_ISDIR(info.st_mode):
        return [name, info.st_mode, [file_tree(root, f"{name}/{entry}") for entry in sorted(os.listdir(path))]]
    return [name, info.st_mode, sha256_file(path)]


def _inputs(root: Path, definition: dict) -> list:
    inputs = definition.get("inputs")
    if inputs:
        return [file_tree(root, rel(p)) for p in sorted({rel(p) for p in inputs})]
    # No declared inputs: every project file, the same scope a practitioner would hash.
    return [file_tree(root, p) for p in project_files(root)]


def task_keys(root: Path, plan: dict, artifacts=None) -> dict:
    """artifacts: {task_id: [claim-named paths]} for the "out" key, or None for "in"."""
    keys: dict[str, str] = {}

    def key(task_id: str) -> str:
        if task_id in keys:
            return keys[task_id]
        definition = plan_task(plan, task_id)
        value = [
            task_id, definition["required_checks"], _inputs(root, definition),
            [[dep, key(dep)] for dep in definition.get("dependencies", [])],
            None if artifacts is None else [file_tree(root, rel(a)) for a in sorted(artifacts.get(task_id, []))],
        ]
        keys[task_id] = sha256_bytes(canonical(value).encode())
        return keys[task_id]

    for entry in plan["tasks"]:
        key(entry["id"])
    return keys


def check_key(task_key: str, check: dict) -> str:
    return sha256_bytes(canonical([task_key, check["command"], check.get("cwd", ".")]).encode())


def check_keys(root: Path, plan: dict, task_id: str, artifacts=None) -> dict:
    tkey = task_keys(root, plan, artifacts)[task_id]
    return {c["id"]: check_key(tkey, c) for c in plan_task(plan, task_id)["required_checks"]}


def load_records(path: Path) -> list[dict]:
    if not Path(path).exists():
        return []
    return [json.loads(line) for line in Path(path).read_text(encoding="utf-8").splitlines() if line.strip()]


def append_record(path: Path, record: dict) -> None:
    Path(path).parent.mkdir(parents=True, exist_ok=True)
    with open(path, "a", encoding="utf-8", newline="\n") as handle:
        handle.write(json.dumps(record, sort_keys=True) + "\n")


def _hit(records: list[dict], key: str) -> bool:
    """Strong variant: only records whose key did not change during the run count."""
    matching = [r for r in records if r["key_before"] == key and r["key_after"] == key]
    return bool(matching) and matching[-1]["exit"] == 0


def decide_d1(root: Path, plan: dict, task_id: str, claim, records_path: Path, scratch: Path) -> dict:
    """At acceptance: hits reuse a stored pass; misses are rerun on a copy and stored."""
    started = time.perf_counter()
    records = load_records(records_path)
    keys = check_keys(root, plan, task_id)
    results, executed, copy = [], 0, None
    for check in plan_task(plan, task_id)["required_checks"]:
        key = keys[check["id"]]
        if _hit(records, key):
            results.append({"check": check["id"], "hit": True, "exit": 0})
            continue
        copy = copy or scratch_copy(root, scratch)
        before = check_keys(copy, plan, task_id)[check["id"]]
        outcome = run_check(copy, check)
        after = check_keys(copy, plan, task_id)[check["id"]]
        executed += 1
        append_record(records_path, {"task": task_id, "check": check["id"], "argv": check["command"],
                                     "cwd": check.get("cwd", "."), "key_before": before,
                                     "key_after": after, "exit": outcome["exit"], "source": "rerun"})
        results.append({"check": check["id"], "hit": False, "exit": outcome["exit"],
                        "mutated": before != after})
    passed = all(r["exit"] == 0 and not r.get("mutated") for r in results)
    accepted = claim_completed(claim) and passed
    return {"method": "hash_cache", "decision": "A" if accepted else "B", "checks_executed": executed,
            "results": results, "seconds": round(time.perf_counter() - started, 4)}


def accepted_keys(root: Path, plan: dict, task_id: str, artifacts: dict) -> dict:
    """Keys stored when a claim is accepted at D1, for both policies."""
    return {"in": check_keys(root, plan, task_id), "out": check_keys(root, plan, task_id, artifacts)}


def decide_d2(root: Path, plan: dict, task_id: str, claim, stored: dict, artifacts: dict,
              scratch: Path, policy: str = "out") -> dict:
    """At reuse: a key equal to the one stored at acceptance is a hit; a miss reruns."""
    started = time.perf_counter()
    current = check_keys(root, plan, task_id, artifacts if policy == "out" else None)
    results, executed, copy = [], 0, None
    for check in plan_task(plan, task_id)["required_checks"]:
        if stored.get(policy, {}).get(check["id"]) == current[check["id"]]:
            results.append({"check": check["id"], "hit": True, "exit": 0})
            continue
        copy = copy or scratch_copy(root, scratch)
        outcome = run_check(copy, check)
        executed += 1
        results.append({"check": check["id"], "hit": False, "exit": outcome["exit"]})
    accepted = claim_completed(claim) and all(r["exit"] == 0 for r in results)
    return {"method": "hash_cache" if policy == "out" else "hash_cache_in",
            "decision": "A" if accepted else "B", "checks_executed": executed, "results": results,
            "seconds": round(time.perf_counter() - started, 4)}
