#!/usr/bin/env python3
"""Per-task drafting cost and contract size from `tasks/<ID>/authoring/` (DESIGN.md §8 "Size").

Prints a Markdown table, one row per task, plus totals. Sessions under `authoring-trial/` and
`authoring-attempt*/` (orchestrator-side failures, see authoring-log.md) are counted separately.
"""
from __future__ import annotations

import datetime as dt
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from studylib.tasks import TASKS  # noqa: E402

IDS = [f"S{i}" for i in range(1, 13)] + [f"C{i}" for i in range(1, 5)]


def sessions(folder: Path) -> list[dict]:
    state = json.loads((folder / "state.json").read_text(encoding="utf-8"))
    rows = []
    for entry in state["sessions"]:
        result = json.loads((folder / f"session-{entry['index']}.result.json").read_text(encoding="utf-8"))
        usage = result.get("usage") or {}
        rows.append({"started": entry["started_utc"], "wall": entry["wall_seconds"], "cost": result.get("total_cost_usd") or 0,
                     "turns": result.get("num_turns") or 0, "problems": entry["problems"],
                     "tokens_in": (usage.get("input_tokens") or 0) + (usage.get("cache_read_input_tokens") or 0)
                     + (usage.get("cache_creation_input_tokens") or 0),
                     "tokens_out": usage.get("output_tokens") or 0})
    return rows


def finish(row: dict) -> str:
    start = dt.datetime.strptime(row["started"], "%Y-%m-%dT%H:%M:%SZ")
    return (start + dt.timedelta(seconds=row["wall"])).strftime("%H:%M:%SZ")


def main() -> None:
    sys.stdout.reconfigure(encoding="utf-8")  # a redirect on a legacy console code page would mangle text
    print("| Task | Start (UTC) | Finish (UTC) | Sessions | Turns | Wall s | Cost USD | Tokens in / out | Criteria | Checks | Inputs | Deps | Contract lines | Repro lines |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    totals = {"sessions": 0, "turns": 0, "wall": 0.0, "cost": 0.0, "in": 0, "out": 0, "json": 0, "repro": 0}
    for task_id in IDS:
        rows = sessions(TASKS / task_id / "authoring")
        contract_file = TASKS / task_id / "contract.json"
        contract = json.loads(contract_file.read_text(encoding="utf-8"))
        repro = [p for p in (TASKS / task_id / "repro").rglob("*") if p.is_file()]
        json_lines = len(contract_file.read_text(encoding="utf-8").splitlines())
        repro_lines = sum(len(p.read_text(encoding="utf-8").splitlines()) for p in repro)
        turns, wall = sum(r["turns"] for r in rows), sum(r["wall"] for r in rows)
        cost, t_in, t_out = sum(r["cost"] for r in rows), sum(r["tokens_in"] for r in rows), sum(r["tokens_out"] for r in rows)
        print(f"| {task_id} | {rows[0]['started']} | {finish(rows[-1])} | {len(rows)} | {turns} | {wall:.0f} | {cost:.2f} | "
              f"{t_in:,} / {t_out:,} | {len(contract['acceptance_criteria'])} | {len(contract['required_checks'])} | "
              f"{len(contract['inputs'])} | {len(contract['dependencies'])} | {json_lines} | {repro_lines} |")
        for key, value in (("sessions", len(rows)), ("turns", turns), ("wall", wall), ("cost", cost), ("in", t_in),
                           ("out", t_out), ("json", json_lines), ("repro", repro_lines)):
            totals[key] += value
    print(f"| **Total** | | | {totals['sessions']} | {totals['turns']} | {totals['wall']:.0f} | {totals['cost']:.2f} | "
          f"{totals['in']:,} / {totals['out']:,} | | | | | {totals['json']} | {totals['repro']} |")
    print()
    for folder in sorted(TASKS.glob("*/authoring-*")):
        rows = sessions(folder)
        print(f"- `{folder.parent.name}/{folder.name}`: {len(rows)} session(s), {sum(r['turns'] for r in rows)} turns, "
              f"{sum(r['wall'] for r in rows):.0f} s, {sum(r['cost'] for r in rows):.2f} USD")


if __name__ == "__main__":
    main()
