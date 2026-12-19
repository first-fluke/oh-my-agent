#!/usr/bin/env python3
"""Test files for induction N (DESIGN.md §3.4), taken mechanically from a non-selected candidate.

Reads the counting selection run's `selection-candidates` and `selection-verified-*`
artifacts (CI only; nobody opens them by hand), drops every candidate whose base
commit is a selected task's base (`tasks/manifest.public.json`), keeps candidates
that passed fail-before/pass-after on every runner, and takes the newest remaining
one per repository slot. For that candidate it writes only:

- its test files, as they are at its fix commit, under `<out>/<slot>/files/<path>`;
- `<out>/<slot>/record.json`: slot, its rank among all candidates and among the
  remaining ones (newest first), its base commit, its subject and the test paths.

It never prints or writes a fix SHA, and nothing about a selected commit beyond
the count of dropped candidates. A non-selected candidate's own fix SHA is not
written either; its base commit and subject identify it.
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
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--candidates", type=Path, required=True)
    parser.add_argument("--verified", type=Path, nargs="+", required=True)
    parser.add_argument("--manifest", type=Path, default=_HERE.parent / "manifest.public.json")
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    candidates = read_json(args.candidates)["candidates"]
    runs = [read_json(p)["results"] for p in args.verified]
    ok = set.intersection(*({r["sha"] for r in results if r["qualified"]} for results in runs))
    selected = {t["base"] for t in read_json(args.manifest)["tasks"] if t.get("base")}
    work = args.work.resolve()
    work.mkdir(parents=True, exist_ok=True)
    for slot in sorted({c["slot"] for c in candidates}):
        mine = sorted((c for c in candidates if c["slot"] == slot), key=lambda c: c["date"], reverse=True)
        remaining = [c for c in mine if c["base"] not in selected]
        verified = [c for c in remaining if c["sha"] in ok]
        dropped = len(mine) - len(remaining)
        if not verified:
            print(f"{slot}: no verified non-selected candidate ({dropped} selected dropped)")
            continue
        chosen = verified[0]
        clone = work / slot
        remove_tree(clone)
        git(work, "clone", "-q", "--single-branch", "--no-checkout", chosen["repo"], str(clone))
        out = args.out / slot
        for path in chosen["test_files"]:
            content = git(clone, "show", f"{chosen['sha']}:{path}")["stdout"]
            write_text(out / "files" / path, content)
        record = {"slot": slot, "repo": chosen["repo"], "rank_among_all": mine.index(chosen) + 1,
                  "rank_among_remaining": remaining.index(chosen) + 1, "candidates": len(mine),
                  "selected_dropped": dropped, "base": chosen["base"], "subject": chosen["subject"],
                  "test_files": chosen["test_files"]}
        write_json(out / "record.json", record)
        print(f"{slot}: rank {record['rank_among_all']} of {len(mine)} (first after dropping {dropped} selected), "
              f"base {chosen['base'][:12]}, {len(chosen['test_files'])} test file(s): {', '.join(chosen['test_files'])}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
