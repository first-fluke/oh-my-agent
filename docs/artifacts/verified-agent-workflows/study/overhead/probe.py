#!/usr/bin/env python3
"""Runtime overhead probe (DESIGN.md §8.2, §8.3). Credential-free.

For each repository size and input scope, measures the wall time of a bare
check and of `oma agent begin`, `verify --required`, `finish` and
`resume --dry-run` around the same check, and the bytes OMA stores. The CI
self-test runs a small matrix as a smoke test; the study run uses the sizes
fixed by amendment. Output is never study evidence unless written by the
study run itself under study/evidence/overhead/.
"""
from __future__ import annotations

import argparse
import json
import os
import statistics
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from studylib.common import init_repo, last_json, oma_argv, oma_env, remove_tree, run, write_json, write_text  # noqa: E402
from studylib.plan import save_plan  # noqa: E402

CHECK = ["node", "-e", "0"]


def make_repo(root: Path, files: int) -> None:
    remove_tree(root)
    for i in range(files):
        write_text(root / "src" / f"d{i // 500:03d}" / f"f{i:06d}.txt", f"file {i}\n")
    init_repo(root)


def scope_inputs(scope: str):
    return {"literal": ["src/d000/f000000.txt", "src/d000/f000001.txt", "src/d000/f000002.txt"],
            "directory": ["src"], "none": None}[scope]


def stored_bytes(state_home: Path, root: Path) -> dict:
    def total(path: Path):
        return sum(p.stat().st_size for p in path.rglob("*") if p.is_file()) if path.exists() else 0
    runs = [p for p in state_home.rglob("agent-runs/*.json") if not p.name.startswith("_")]
    return {"state_home": total(state_home), "project_agents_dir": total(root / ".agents"),
            "run_records": len(runs), "largest_run_record": max((p.stat().st_size for p in runs), default=0)}


def measure(root: Path, scope: str, reps: int, state_home: Path) -> dict:
    env = oma_env(state_home)
    times = {k: [] for k in ("bare", "begin", "verify", "finish", "resume_dry_run")}
    for rep in range(reps):
        session = f"overhead-{scope}-{rep}"
        task = {"id": "t", "agent": "study-agent", "task": "overhead probe",
                "acceptance_criteria": [{"id": "AC1", "description": "no-op check passes"}],
                "required_checks": [{"id": "noop", "criteria": ["AC1"], "command": CHECK, "cwd": "."}],
                "dependencies": [], "retry_policy": "safe"}
        if scope_inputs(scope):
            task["inputs"] = scope_inputs(scope)
        save_plan(root, session, {"max_attempts": 3, "tasks": [task]})
        times["bare"].append(run(CHECK, root)["seconds"])
        begin = run([*oma_argv(), "agent", "begin", "study-agent", "t", session, "--project-root", str(root),
                     "--workspace", str(root)], root, env=env)
        if begin["exit"] != 0:
            raise RuntimeError(begin["stderr"][-1500:])
        run_id = last_json(begin["stdout"])["runId"]
        times["begin"].append(begin["seconds"])
        verify = run([*oma_argv(), "agent", "verify", run_id, "--required", "--project-root", str(root)], root, env=env)
        times["verify"].append(verify["seconds"])
        claim = root / ".agents" / "results" / f"overhead-claim-{rep}.json"
        write_text(claim, json.dumps({"status": "completed", "changedFiles": [], "unresolved": [], "artifacts": []}))
        finish = run([*oma_argv(), "agent", "finish", run_id, str(claim), "--project-root", str(root)], root, env=env)
        status = last_json(finish["stdout"]).get("status") if finish["stdout"].strip() else None
        times["finish"].append(finish["seconds"])
        resume = run([*oma_argv(), "agent", "resume", session, "--dry-run", "--project-root", str(root)], root, env=env)
        times["resume_dry_run"].append(resume["seconds"])
        if status != "completed":
            raise RuntimeError(f"overhead run did not complete: {status} {finish['stderr'][-800:]}")

    def summary(values):
        ordered = sorted(values)
        q = statistics.quantiles(ordered, n=4) if len(ordered) >= 2 else [ordered[0]] * 3
        return {"median": statistics.median(ordered), "q1": q[0], "q3": q[2], "n": len(ordered)}
    result = {k: summary(v) for k, v in times.items()}
    result["verify_overhead_median"] = result["verify"]["median"] - result["bare"]["median"]
    result["stored"] = stored_bytes(state_home, root)
    return result


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sizes", type=int, nargs="+", default=[100, 2000])
    parser.add_argument("--scopes", nargs="+", default=["literal", "directory", "none"])
    parser.add_argument("--reps", type=int, default=3)
    parser.add_argument("--out", type=Path, default=Path(tempfile.gettempdir()) / "study-overhead")
    args = parser.parse_args()
    out = args.out.resolve()
    rows = []
    for size in args.sizes:
        root = out / f"repo-{size}"
        make_repo(root, size)
        for scope in args.scopes:
            state_home = out / f"state-{size}-{scope}"
            remove_tree(state_home)
            row = {"files": size, "scope": scope, "platform": os.name, **measure(root, scope, args.reps, state_home)}
            rows.append(row)
            print(f"files={size} scope={scope} verify-bare={row['verify_overhead_median']:.3f}s "
                  f"state={row['stored']['state_home']}B", flush=True)
        remove_tree(root)
    oma_version = run([*oma_argv(), "--version"], out)["stdout"].strip()
    write_json(out / "overhead-summary.json", {"oma_version": oma_version, "rows": rows})
    return 0


if __name__ == "__main__":
    sys.exit(main())
