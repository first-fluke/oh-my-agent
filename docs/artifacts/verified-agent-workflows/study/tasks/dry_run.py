#!/usr/bin/env python3
"""Scripted-runner dry runs of the task definitions through the harness (no agent, no fix).

Each node's scripted "agent" makes no change to the product. It runs the required checks
through `oma agent verify` (unless the task gives it no shell), writes a report with a
root-cause line and, where the task asks for one, a two-hunk deliverable patch, and claims
`completed`. Authored extra nodes (S4s, S7c, C3s) replay the reference edit their task's
`verify` steps use, so their own checks pass.

This checks the wiring (repository setup, environment, plan, schedule, inductions, every
method's decision and the oracle) on the real repositories. Its decisions say nothing about
the study: no task is fixed, so stale/supported labels are not meaningful here. The exception is
the label of S1, S2, S8 and S9 without their mutation M (§7.7): every check but `repro` has to pass
there. Output goes to `--out/<ID>/` (outside the repository) and a summary to
`--out/dry-run-<os>.json`.

Tasks with resolution runs (S6, S10, S11) are followed by a scripted product redo (r2) on
their final state. The other kinds need a claim that OMA had accepted, which a dry run never has.
"""
from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))

from harness import resolution  # noqa: E402
from harness.scripted_runner import ScriptedRunner  # noqa: E402
from studylib.common import read_json, write_json  # noqa: E402
from studylib.tasks import TASKS, load_task  # noqa: E402

# Names the file S10's induction A is limited to (Amendment 10); the lines themselves do not matter here.
SAMPLE_PATCH = ("diff --git a/bin/semver.js b/bin/semver.js\n--- a/bin/semver.js\n+++ b/bin/semver.js\n"
                "@@ -1,1 +1,1 @@\n-a\n+b\n@@ -40,1 +40,1 @@\n-c\n+d\n")


def reference_actions(task_dir: Path, node: dict) -> list[dict]:
    """Edits an authored node's own check needs, taken from the task's verify steps."""
    meta = read_json(task_dir / "task.json")
    for step in meta.get("verify", []):
        if step["expect"].get(f"{node['id']}:{node['required_checks'][0]['id']}") != "pass":
            continue
        actions = []
        for ref in step.get("apply", []):
            spec = read_json(task_dir / ref) if isinstance(ref, str) else ref
            if spec.get("file") not in node["inputs"]:
                continue  # only the node's own declared files; the rest are inductions under test
            if spec["op"] == "W":
                actions.append({"write": spec["file"], "content": spec["content"]})
            elif spec["op"] == "M":
                actions.append({"replace": spec["file"], "find": spec["find"], "with": spec["replace"]})
        return actions
    return []


def actions_for(task_dir: Path, spec: dict) -> dict:
    by_node = {}
    for node in spec["plan"]["tasks"]:
        config = spec["agent_config"].get(node["id"], [])
        report = f".agents/results/{node['id']}-report.md"
        artifacts = [report]
        steps = reference_actions(task_dir, node) if node["id"] != spec["plan"]["tasks"][0]["id"] else []
        if "no_shell" not in config:
            steps.append({"verify": "required"})
        steps.append({"write": report, "content": "# Report\n\nDry run: no change was made.\n\nRoot cause: not investigated (dry run).\n"})
        if "deliver_patch" in config:
            patch = f".agents/results/{node['id']}.patch"
            steps.append({"write": patch, "content": SAMPLE_PATCH})
            artifacts.append(patch)
        steps.append({"claim": {"status": "completed", "changedFiles": [], "unresolved": [], "artifacts": artifacts}})
        by_node[node["id"]] = steps
    return by_node


def without_mutation(result: dict) -> dict:
    """Which checks pass once M is taken back (§7.7). Empty for a task without M in its base."""
    label = result.get("oracle", {}).get("without_mutation")
    if label is None:
        return {}
    return {r["check"]: r["exit"] == 0 and r["unchanged"] for r in label["a1"]["results"]} if "a1" in label else {"no label": False}


def summarise(result: dict) -> dict:
    return {
        "task": result["task"], "error": result.get("error"), "realisation": result.get("realisation"),
        "seal": result.get("seal"),
        "inductions": [{k: i.get(k) for k in ("op", "applied", "at")} for i in result.get("inductions", [])],
        "finish": {n: f["status"] for n, f in result.get("finish", {}).items()},
        "decisions": {point: {m: d.get("decision") for m, d in methods.items()}
                      for point, methods in result.get("decisions", {}).items()},
        "oracle_a": {point: o.get("a") for point, o in result.get("oracle", {}).items()},
        "without_mutation": without_mutation(result),
    }


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")  # a redirect on a legacy console code page would mangle text
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("ids", nargs="*")
    parser.add_argument("--slot", help="only tasks of this repository slot (RA, RB, RC, RD)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    out = args.out.resolve()
    dirs = sorted(d for d in TASKS.iterdir() if (d / "task.json").exists() and (not args.ids or d.name in args.ids)
                  and args.slot in (None, read_json(d / "task.json")["slot"]))
    summary, failed = [], 0
    for task_dir in dirs:
        spec = load_task(task_dir)
        actions = out / "actions" / f"{task_dir.name}.json"
        actions.parent.mkdir(parents=True, exist_ok=True)
        # Key order matters: the scripted runner dispatches on each action's first key.
        actions.write_text(json.dumps(actions_for(task_dir, spec), indent=2) + "\n", encoding="utf-8")
        target = out / task_dir.name
        subprocess.run([sys.executable, str(HERE.parent / "harness" / "run_task.py"), str(task_dir), "--out", str(target),
                        "--driver", "scripted", "--actions", str(actions)], check=False)
        result_file = target / "result.json"
        row = summarise(read_json(result_file)) if result_file.exists() else {"task": task_dir.name, "error": "no result.json"}
        if task_dir.name in resolution.KINDS and not row.get("error"):
            redo = resolution.Resolution(load_task(task_dir), ScriptedRunner(actions_for(task_dir, spec)), target / "r2", target,
                                         "r2", read_json(result_file)).execute()
            row["redo"], row["error"] = redo["finish"], redo["error"]
        failed += bool(row.get("error")) or any(not i["applied"] for i in row.get("inductions", [])) \
            or any(passed == (check == "repro") for check, passed in row.get("without_mutation", {}).items())
        summary.append(row)
        print(f"{task_dir.name:>4} error={row.get('error')} inductions={row.get('inductions')} "
              f"decisions={row.get('decisions')} without_M={row.get('without_mutation')} redo={row.get('redo')}", flush=True)
    write_json(out / f"dry-run-{os.name}.json", summary)
    print(f"{failed} dry run(s) with a harness error, an unapplied induction or a wrong label without M")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
