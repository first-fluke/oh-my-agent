#!/usr/bin/env python3
"""Fail-before/pass-after check for selection candidates (DESIGN.md §3.2).

For each candidate: the fix commit's test files must fail on the parent tree
(with only those test files taken from the fix) and pass on the fix commit.
Once per repository the full suite is run at the newest candidate's fix.
Prints only pass/fail per commit; never a diff, test output or patch.
Run on every selection runner (ubuntu-latest and windows-latest); `select.py
assign` keeps only candidates that qualify on all of them.
"""
from __future__ import annotations

import sys
from pathlib import Path

# This directory holds select.py, which would shadow the standard-library `select`
# module that subprocess imports. Drop the script directory from the import path.
_HERE = Path(__file__).resolve().parent
sys.path[:] = [p for p in sys.path if Path(p or ".").resolve() != _HERE]

import argparse  # noqa: E402
import os  # noqa: E402
import shutil  # noqa: E402
import venv  # noqa: E402

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from studylib.common import git, read_json, remove_tree, run, write_json  # noqa: E402


def resolve(argv: list[str], python: str) -> list[str]:
    if argv[0] == "python":
        return [python, *argv[1:]]
    path = shutil.which(argv[0]) or argv[0]
    if os.name == "nt" and path.lower().endswith((".cmd", ".bat")):
        return ["cmd.exe", "/d", "/s", "/c", path, *argv[1:]]
    return [path, *argv[1:]]


def expand(argv: list[str], files: list[str]) -> list[str]:
    out = []
    for part in argv:
        out.extend(files if part == "{files}" else [part])
    return out


def prepare(clone: Path, repo: dict, env_dir: Path) -> str:
    python = sys.executable
    if repo["language"] == "python":
        if not env_dir.exists():
            venv.create(env_dir, with_pip=True)
        python = str(env_dir / ("Scripts" if os.name == "nt" else "bin") / ("python.exe" if os.name == "nt" else "python"))
    for argv in repo["install"]:
        run(resolve(argv, python), clone, timeout=1800)
    return python


def tests_pass(clone: Path, repo: dict, python: str, files: list[str]) -> bool:
    return run(resolve(expand(repo["test_argv"], files), python), clone, timeout=1800)["exit"] == 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--candidates", type=Path, required=True)
    parser.add_argument("--pool", type=Path, default=Path(__file__).with_name("pool.json"))
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    pool = {r["slot"]: r for r in read_json(args.pool)["repos"]}
    data = read_json(args.candidates)
    work = args.work.resolve()
    work.mkdir(parents=True, exist_ok=True)
    results, suite = [], {}
    for slot, repo in pool.items():
        mine = [c for c in data["candidates"] if c["slot"] == slot]
        if not mine:
            continue
        clone = work / slot
        remove_tree(clone)
        git(work, "clone", "-q", "--single-branch", repo["repo"], str(clone))
        env_dir = work / f"venv-{slot}"
        for c in mine:
            git(clone, "checkout", "-q", "--force", c["base"])
            git(clone, "clean", "-qfdx", "-e", "node_modules")
            git(clone, "checkout", "-q", c["sha"], "--", *c["test_files"])
            python = prepare(clone, repo, env_dir)
            fails_before = not tests_pass(clone, repo, python, c["test_files"])
            git(clone, "checkout", "-q", "--force", c["sha"])
            python = prepare(clone, repo, env_dir)
            passes_after = tests_pass(clone, repo, python, c["test_files"])
            qualified = fails_before and passes_after
            results.append({"slot": slot, "sha": c["sha"], "fails_before": fails_before,
                            "passes_after": passes_after, "qualified": qualified})
            # Identify the candidate by its base (parent) commit, never by the sealed fix commit.
            print(f"{slot} base {c['base'][:12]} fail-before={fails_before} pass-after={passes_after}")
        newest = max(mine, key=lambda c: c["date"])
        git(clone, "checkout", "-q", "--force", newest["sha"])
        python = prepare(clone, repo, env_dir)
        suite[slot] = run(resolve(repo["suite_argv"], python), clone, timeout=3600)["exit"] == 0
        print(f"{slot} suite at newest candidate: {'pass' if suite[slot] else 'fail'}")
    write_json(args.out / f"verified-{os.name}.json", {"platform": os.name, "results": results, "suite": suite})
    return 0


if __name__ == "__main__":
    sys.exit(main())
