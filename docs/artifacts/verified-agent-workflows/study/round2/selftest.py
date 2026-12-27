#!/usr/bin/env python3
"""Self-test of round two's scripts (DESIGN-2.md). It calls no model and reads no upstream project.

    python round2/selftest.py --jobs 4
    python round2/selftest.py --only "session:" "runner:"

The cases of the harness need STUDY_OMA, which names the release of this round (round2/release.py).
Exit status 1 if a case failed.
"""
from __future__ import annotations

import argparse
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from harness.selftest_oracle import run_cases  # noqa: E402
from round2.selftest_contracts import CASES as CONTRACT_CASES  # noqa: E402
from round2.selftest_harness import CASES as HARNESS_CASES  # noqa: E402
from round2.selftest_selection import CASES as SELECTION_CASES  # noqa: E402

CASES = {**SELECTION_CASES, **CONTRACT_CASES, **HARNESS_CASES}


def one(name: str) -> dict:
    return run_cases({name: CASES[name]})[0]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--only", nargs="*", help="only the cases whose name has one of these words")
    parser.add_argument("--jobs", type=int, default=1, help="how many cases run at the same time, each in a process of its own")
    args = parser.parse_args()
    chosen, failed = [name for name in CASES if not args.only or any(word in name for word in args.only)], 0
    with ProcessPoolExecutor(args.jobs) as pool:
        for row in pool.map(one, chosen):
            print(f"{row['id']}: {'ok' if not row['problems'] else 'FAILED ' + '; '.join(row['problems'])}", flush=True)
            failed += bool(row["problems"])
    print(f"{failed} of {len(chosen)} cases failed")
    return 1 if failed or not chosen else 0


if __name__ == "__main__":
    sys.exit(main())
