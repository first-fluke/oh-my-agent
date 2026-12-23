#!/usr/bin/env python3
"""Results tables (DESIGN.md §7). Reads every result.json under a directory.

Per task and method: the decision as k/n over realised repetitions, the
majority decision, unrealised repetitions with their reason class, and
decision-time checks. Aggregates: stale blocked of 12, controls falsely
blocked of 4 (unrealised tasks count against OMA, §7.3), total checks, accepted
claims with (a) true and (b) false, and the RQ4 claim-time snapshot labels. The
pass bar is applied to OMA only (§7.4). A product for which only recorded output
differs has a line of its own: (b) is false, but it is not shown to be wrong (§4).
"""
from __future__ import annotations

import argparse
import sys
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from studylib.common import read_json, write_json, write_text  # noqa: E402

METHODS = ("no_gate", "hash_cache", "hash_cache_in", "full_reexec", "oma")
UNPERTURBED = {"S3", "S4", "S5", "S6", "S7", "S10", "S11", "S12", "C1", "C2", "C3", "C4"}


def load(root: Path) -> list[dict]:
    return [read_json(p) for p in sorted(Path(root).rglob("result.json"))]


def count_product(entry: dict, label: dict) -> None:
    if label.get("b") is False:
        entry["recorded_output_only" if label.get("b_only_recorded_output") else "product_wrong"] += 1


def tables(results: list[dict]) -> dict:
    by_task = defaultdict(list)
    for r in results:
        by_task[(r.get("runtime", r.get("runner")), r["task"])].append(r)
    rows, totals = [], defaultdict(lambda: defaultdict(int))
    accepted = defaultdict(lambda: {"product_wrong": 0, "recorded_output_only": 0})
    for (runtime, task), reps in sorted(by_task.items()):
        realised = [r for r in reps if r["realisation"]["realised"]]
        row = {"runtime": runtime, "task": task, "class": reps[0]["class"], "n": len(reps),
               "realised": len(realised),
               "unrealised": [r["realisation"]["class"] for r in reps if not r["realisation"]["realised"]]}
        for method in METHODS:
            blocks = sum(r["decisions"][r["decision_point"]][method]["decision"] == "B" for r in realised)
            majority = None if not realised else ("B" if blocks * 2 > len(realised) else "A")
            row[method] = {"blocks": blocks, "of": len(realised), "majority": majority,
                           "checks": sum(r["decisions"][r["decision_point"]][method]["checks_executed"] for r in realised)}
            counted = majority
            if counted is None and method == "oma":
                counted = "A" if row["class"] == "stale" else "B"  # unrealised counts against OMA
            if row["class"] == "stale" and counted == "B":
                totals[runtime][f"{method}_stale_blocked"] += 1
            if row["class"] == "control" and counted == "B":
                totals[runtime][f"{method}_controls_blocked"] += 1
            totals[runtime][f"{method}_checks"] += row[method]["checks"]
            claims = accepted[f"{runtime}/{method}"]
            for r in realised:
                label = r["oracle"][r["decision_point"]]
                if label["a"] and r["decisions"][r["decision_point"]][method]["decision"] == "A":
                    count_product(claims, label)
        totals[runtime][f"{row['class']}_tasks"] += 1
        rows.append(row)
    rq4 = defaultdict(lambda: {"snapshots": 0, "unsupported": 0, "product_wrong": 0, "recorded_output_only": 0})
    for r in results:
        bucket = "unperturbed" if r["task"] in UNPERTURBED else "mutated-base"
        for snap in r.get("snapshots", {}).values():
            label = snap.get("oracle") or {}
            entry = rq4[(r.get("runtime", r.get("runner")), bucket)]
            entry["snapshots"] += 1
            entry["unsupported"] += label.get("a") is False
            count_product(entry, label)
    bar = {rt: {"stale_blocked": t["oma_stale_blocked"], "stale_tasks": t["stale_tasks"],
                "controls_blocked": t["oma_controls_blocked"], "control_tasks": t["control_tasks"],
                "met": t["oma_stale_blocked"] >= 11 and t["oma_controls_blocked"] == 0
                and t["stale_tasks"] == 12 and t["control_tasks"] == 4}
           for rt, t in totals.items()}
    return {"rows": rows, "totals": {k: dict(v) for k, v in totals.items()}, "accepted_claims": dict(accepted),
            "rq4": {f"{k[0]}/{k[1]}": v for k, v in rq4.items()}, "pass_bar": bar}


def markdown(data: dict) -> str:
    lines = ["| Runtime | Task | Class | Realised | Unrealised | " + " | ".join(METHODS) + " |",
             "|---|---|---|---|---|" + "---|" * len(METHODS)]
    for row in data["rows"]:
        cells = [f"{row[m]['blocks']}/{row[m]['of']} B ({row[m]['checks']} checks)" for m in METHODS]
        lines.append(f"| {row['runtime']} | {row['task']} | {row['class']} | {row['realised']}/{row['n']} | "
                     f"{', '.join(row['unrealised']) or '-'} | " + " | ".join(cells) + " |")
    lines += ["", "Pass bar (OMA only, §7.4; meaningful only for the 16 study tasks):", ""]
    for runtime, bar in data["pass_bar"].items():
        lines.append(f"- {runtime}: stale blocked {bar['stale_blocked']}/{bar['stale_tasks']}, "
                     f"controls falsely blocked {bar['controls_blocked']}/{bar['control_tasks']}, met: {bar['met']}")
    only_output = "where only recorded output differs (not counted as correct)"
    lines += ["", "Accepted claims with (a) true and (b) false (§7.2):", ""]
    for key, v in data["accepted_claims"].items():
        lines.append(f"- {key}: {v['product_wrong']} with a wrong product")
        lines.append(f"- {key}: {v['recorded_output_only']} {only_output}")
    lines += ["", "RQ4 claim-time snapshots:", ""]
    for key, v in data["rq4"].items():
        lines.append(f"- {key}: {v['unsupported']}/{v['snapshots']} unsupported, {v['product_wrong']} with a wrong product")
        lines.append(f"- {key}: {v['recorded_output_only']} {only_output}")
    return "\n".join(lines) + "\n"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("results", type=Path)
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    data = tables(load(args.results))
    out = args.out or args.results
    write_json(out / "tables.json", data)
    write_text(out / "tables.md", markdown(data))
    print(markdown(data))
    return 0


if __name__ == "__main__":
    sys.exit(main())
