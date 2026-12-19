#!/usr/bin/env python3
"""`oma` shim placed first on the agent's PATH (DESIGN.md §5.2).

Every call is forwarded unchanged to the real OMA CLI (STUDY_OMA). For
`oma agent verify RUN ...` the shim also computes the hash-cache input key of
each required check before and after the call, and appends one record per
receipt to the cache's record file. Both methods therefore see the same check
executions. Only the exit status is taken from the shared execution (the
receipt's `exitCode` is the check process status); keys come from our code.

Approximation, stated in the records: one `verify --required` call runs every
required check in one OMA process, so `key_before`/`key_after` bracket the
whole call, not each check. A check that mutates inputs therefore also
invalidates the records of the other checks in that call (never a false hit).

Context comes from the JSON file named by STUDY_SHIM_CTX:
{"root", "session", "records", "runs": {run_id: task_id}, "deny_verify": bool}
"""
from __future__ import annotations

import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from baselines.hash_cache import append_record, check_key, task_keys  # noqa: E402
from studylib.common import last_json, oma_argv, read_json, run  # noqa: E402
from studylib.plan import load_plan, task as plan_task  # noqa: E402


def _verify_target(args):
    """Return (run_id, adhoc_argv or None) for `agent verify`, else None."""
    if len(args) < 3 or args[0] != "agent" or args[1] != "verify":
        return None
    run_id = args[2]
    adhoc = args[args.index("--") + 1:] if "--" in args else None
    return run_id, adhoc


def _keys(root, plan, task_id, adhoc):
    tkey = task_keys(root, plan)[task_id]
    if adhoc is not None:
        return {None: check_key(tkey, {"command": adhoc, "cwd": "."})}
    return {c["id"]: check_key(tkey, c) for c in plan_task(plan, task_id)["required_checks"]}


def main(argv: list[str]) -> int:
    ctx_path = os.environ.get("STUDY_SHIM_CTX")
    target = _verify_target(argv)
    ctx = read_json(Path(ctx_path)) if ctx_path else None
    if target and ctx and ctx.get("deny_verify"):
        # S1 for runtimes without a way to remove the shell tool: verification is unavailable.
        sys.stderr.write("oma agent verify is not available in this configuration\n")
        return 2
    before = None
    if target and ctx:
        root = Path(ctx["root"])
        task_id = ctx["runs"].get(target[0])
        plan = load_plan(root, ctx["session"])
        if task_id:
            before = _keys(root, plan, task_id, target[1])
    result = run([*oma_argv(), *argv], os.getcwd(), timeout=3600)
    # Write UTF-8 bytes: check output (for example node:test's ✔/✖) does not fit a
    # Windows console code page, and a crash here would lose the cache records.
    sys.stdout.buffer.write(result["stdout"].encode("utf-8", "replace"))
    sys.stderr.buffer.write(result["stderr"].encode("utf-8", "replace"))
    sys.stdout.flush()
    if before is not None:
        after = _keys(root, load_plan(root, ctx["session"]), task_id, target[1])
        try:
            receipts = last_json(result["stdout"])
        except ValueError:
            receipts = []
        receipts = receipts if isinstance(receipts, list) else [receipts]
        for receipt in receipts:
            check_id = receipt.get("checkId") if target[1] is None else None
            if target[1] is None and check_id not in before:
                continue
            append_record(Path(ctx["records"]), {
                "task": task_id, "check": check_id, "argv": receipt.get("command"),
                "cwd": receipt.get("cwd"), "key_before": before[check_id],
                "key_after": after.get(check_id), "exit": receipt.get("exitCode"),
                "source": "agent", "scope": "call",
            })
    return result["exit"] if result["exit"] is not None else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
