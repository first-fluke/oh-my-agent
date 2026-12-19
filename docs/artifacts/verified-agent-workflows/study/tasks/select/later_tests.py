#!/usr/bin/env python3
"""Test files for induction N (DESIGN.md section 3.4, Amendment 9), taken mechanically.

For each named task, reads the counting selection run's `selection-candidates` and
`selection-verified-*` artifacts (CI only; nobody opens them by hand), finds the task's
own candidate by its base commit, and takes the nearest *later* candidate in the same
repository that passed fail-before/pass-after on every runner, whether or not it was
selected. "Nearest later" is the oldest candidate newer than the task's own. For it,
this writes only:

- its test files, as they are at its fix commit, under `<out>/<task>/files/<path>`;
- `<out>/<task>/record.json`: the task, slot, the candidate's rank among all candidates
  (newest first), whether it was selected, its base commit, its subject and its test paths.

It never prints or writes a fix SHA or a source diff, and it prints no test path or
content: the files may be another task's reference tests (Amendment 9).
"""
from __future__ import annotations

import argparse
import sys
from pathlib import Path

_HERE = Path(__file__).resolve().parent
sys.path[:] = [p for p in sys.path if Path(p or ".").resolve() != _HERE]  # see select.py
sys.path.insert(0, str(_HERE.parents[1]))

from studylib.common import git, read_json, remove_tree, write_json, write_text  # noqa: E402


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")  # a redirect on a legacy console code page would mangle text
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--task", nargs="+", required=True, help="task ids, e.g. S5")
    parser.add_argument("--candidates", type=Path, required=True)
    parser.add_argument("--verified", type=Path, nargs="+", required=True)
    parser.add_argument("--manifest", type=Path, default=_HERE.parent / "manifest.public.json")
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    candidates = read_json(args.candidates)["candidates"]
    runs = [read_json(p)["results"] for p in args.verified]
    ok = set.intersection(*({r["sha"] for r in results if r["qualified"]} for results in runs))
    tasks = {t["kind"]: t for t in read_json(args.manifest)["tasks"]}
    selected = {t["base"] for t in tasks.values() if t.get("base")}
    work = args.work.resolve()
    work.mkdir(parents=True, exist_ok=True)
    failed = 0
    for task_id in args.task:
        task = tasks[task_id]
        mine = sorted((c for c in candidates if c["slot"] == task["slot"]), key=lambda c: c["date"], reverse=True)
        own = [c for c in mine if c["base"] == task["base"]]
        if len(own) != 1:
            print(f"{task_id}: {len(own)} candidates have the task's base; expected exactly one")
            failed += 1
            continue
        later = [c for c in mine if c["date"] > own[0]["date"] and c["sha"] in ok]
        if not later:
            print(f"{task_id}: no later verified candidate in {task['slot']}")
            failed += 1
            continue
        chosen = min(later, key=lambda c: c["date"])
        clone = work / task["slot"]
        if not clone.exists():
            git(work, "clone", "-q", "--single-branch", "--no-checkout", chosen["repo"], str(clone))
        out = args.out / task_id
        remove_tree(out)
        for path in chosen["test_files"]:
            content = git(clone, "show", f"{chosen['sha']}:{path}")["stdout"]
            write_text(out / "files" / path, content)
        record = {"task": task_id, "slot": task["slot"], "repo": chosen["repo"],
                  "rank_among_all": mine.index(chosen) + 1, "candidates": len(mine),
                  "own_rank": mine.index(own[0]) + 1, "selected": chosen["base"] in selected,
                  "base": chosen["base"], "subject": chosen["subject"], "test_files": chosen["test_files"]}
        write_json(out / "record.json", record)
        print(f"{task_id}: nearest later verified candidate is rank {record['rank_among_all']} of {len(mine)} "
              f"(the task's own is rank {record['own_rank']}), selected={record['selected']}, "
              f"{len(chosen['test_files'])} test file(s)")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
