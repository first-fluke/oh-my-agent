#!/usr/bin/env python3
"""Self-test of round two's scripts (DESIGN-2.md). It calls no model and reads no upstream project.

Exit status 1 if a case failed.
"""
from __future__ import annotations

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from harness.selftest_oracle import run_cases  # noqa: E402
from round2.selftest_contracts import CASES as CONTRACT_CASES  # noqa: E402
from round2.selftest_selection import CASES as SELECTION_CASES  # noqa: E402

CASES = {**SELECTION_CASES, **CONTRACT_CASES}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--only", nargs="*", help="only the cases whose name has one of these words")
    args = parser.parse_args()
    chosen = {name: case for name, case in CASES.items() if not args.only or any(word in name for word in args.only)}
    rows = run_cases(chosen)
    for row in rows:
        print(f"{row['id']}: {'ok' if not row['problems'] else 'FAILED ' + '; '.join(row['problems'])}", flush=True)
    failed = sum(bool(row["problems"]) for row in rows)
    print(f"{failed} of {len(rows)} cases failed")
    return 1 if failed or not rows else 0


if __name__ == "__main__":
    sys.exit(main())
