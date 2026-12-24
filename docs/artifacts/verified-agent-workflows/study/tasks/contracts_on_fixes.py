#!/usr/bin/env python3
"""Do the 16 contracts pass on the upstream fixes? Run once, in CI, before the first agent run (DESIGN.md Amendment 19).

Each task starts from its study base, with the mutation M taken back where the base has it. There are two results:

- `product files`: with what the fix changes outside the repository's `tests` and `expected_output` paths (pool.json).
  This is what an agent's right fix would meet.
- `whole fix`: with everything that the fix changes, its tests and recorded output included, because a fix can change
  what an existing test expects.

For each of them the contract's checks of the fixed node run in the oracle's clean copy, on S8 also the check that the
plan gets later. A check passes as in oracle (a1): it exits 0 and leaves the copy as it was.

The manual CI job `contracts` (`study-selftest.yml`) gives this script the sealed manifest, which nobody opens. It prints
fixed words only: pass or fail for each check, and for a failed one the reason. No SHA, file name, test name, diff or
output of a fix is printed or kept, also not on failure.

`--rehearse` reads no fix. It takes the same steps on the base, where only the reproduction test fails, and once more
with a module missing that this test loads.

Exit status 1 means that a check has no result because of a set-up error, or that a rehearsal did not go as stated. A
contract that fails is a result.
"""
from __future__ import annotations

import argparse
import os
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from harness import induce  # noqa: E402
from oracle import oracle  # noqa: E402
from oracle.seal import sealed_tasks  # noqa: E402
from studylib.common import commit_all, discard, read_json  # noqa: E402
from studylib.tasks import TASKS, check_out, load_task, pool_entry  # noqa: E402
from tasks.select.heldout_files import (  # noqa: E402
    Stopped, changed_files, fetch_fix, heldout_files, step, write_changes)

PASS, TEST_FAILURE, MISSING_FILE = "pass", "fail (test failure)", "fail (missing file)"
CHANGES_A_FILE, SET_UP_ERROR = "fail (changes a file)", "fail (set-up error)"
WITH_FIX, REHEARSAL = ("product files", "whole fix"), ("base", "missing module")
# What pytest, mocha and Node say when a file or module is not there. tap passes on what Node says.
NOT_FOUND = re.compile(r"^ERROR: file or directory not found: |^E +(?:ModuleNotFoundError|FileNotFoundError): |"
                       r"\bNo test files found\b|MODULE_NOT_FOUND\b", re.MULTILINE)


def verdict(check: dict, outcome: dict, copy: Path) -> str:
    """One check in fixed words. `outcome` is its row from oracle (a1)."""
    if outcome["exit"] == 0:
        return PASS if outcome["unchanged"] else CHANGES_A_FILE
    if outcome["exit"] is None:  # it did not start, or it reached the time limit
        return SET_UP_ERROR
    named = [part for part in check["command"] if re.fullmatch(r"tests?/[\w./-]+\.(?:py|js)", part)]
    if not all((copy / check["cwd"] / part).is_file() for part in named):
        return MISSING_FILE
    found = outcome["counts"]
    if found.get("failed") or found.get("failing"):  # pytest and mocha count the tests that ran and failed
        return TEST_FAILURE
    if NOT_FOUND.search(outcome["stdout"] + "\n" + outcome["stderr"]):
        return MISSING_FILE
    # pytest: a test file that ends with an error. tap: any failure.
    return TEST_FAILURE if any(found.get(word) for word in ("error", "errors", "not ok")) else SET_UP_ERROR


def contract_checks(spec: dict) -> list[dict]:
    """The required checks of the fixed node, and the one that the plan gets later (P, on S8)."""
    node = next(n for n in spec["plan"]["tasks"] if n["id"] == spec["id"])
    later = [entry["induce"] for entry in spec["schedule"] if entry.get("induce", {}).get("op") == "P"]
    return [*node["required_checks"], *(change["add_check"] for change in later if change["task"] == node["id"])]


def fix_changes(spec: dict, pool: dict, sealed: dict, dest: Path) -> dict:
    """{result: what it writes over the base}, from the sealed fix commit."""
    base, fix = spec["upstream_base"], sealed["fix"]
    step("fetching the fix", fetch_fix, spec["repo"], base, fix, dest)
    if step("reading the fix", heldout_files, dest, base, fix, pool)["tests"] != sorted(sealed["heldout_tests"]):
        raise Stopped("comparing the test files with the sealed list")
    whole = step("reading the fix", changed_files, dest, base, fix)
    of_the_tests = (*pool["tests"], *pool["expected_output"])
    product = {path: data for path, data in whole.items() if not path.startswith(of_the_tests)}
    return dict(zip(WITH_FIX, (product, whole)))


def rehearsal_changes(spec: dict) -> dict:
    """The same without a fix: nothing, and then a reproduction test that loads a module that is not there."""
    test = next(part for part in contract_checks(spec)[0]["command"] if part in spec["files"])
    load = "import study_no_such_module" if spec["language"] == "python" else "require('./no-such-module');"
    return dict(zip(REHEARSAL, ({}, {test: f"{spec['files'][test]}\n{load}\n".encode()})))


def study_base(spec: dict, project: Path) -> str:
    """The project as an agent gets it, with M where the task has it. Returns its commit."""
    check_out(spec, project)
    for mutation in spec["base_mutations"]:
        if not induce.apply(project, mutation, spec["session"])["applied"]:
            raise RuntimeError("M does not apply")
    return commit_all(project, "study base")


def copy_with(changes: dict, spec: dict, project: Path, base: str, environment: dict, dest: Path) -> Path:
    """The oracle's clean copy of the study base, without M and with `changes` written over it."""
    copy = oracle.clean_copy(project, base, None, None, dest, environment)
    for mutation in spec["base_mutations"]:
        if induce.take_back(copy, mutation) != "taken back":
            raise RuntimeError("M cannot be taken back")
    write_changes(copy, changes)
    return copy


def check_contract(spec: dict, pool: dict, sealed: dict | None, work: Path) -> dict:
    """{result: {check: fixed words}} for one task. Without `sealed` it is a rehearsal."""
    changes = rehearsal_changes(spec) if sealed is None else fix_changes(spec, pool, sealed, work / "fix")
    project, checks, results = work / "project", contract_checks(spec), {}
    base = step("preparing the base", study_base, spec, project)
    environment = step("installing", oracle.prepare, project, base, spec, work / "oracle-env")
    for number, (result, changed) in enumerate(changes.items(), 1):
        copy = step("making the clean copy", copy_with, changed, spec, project, base, environment, work / f"copy-{number}")
        outcomes = step("running the checks", oracle.check_a1, copy, checks, environment)["results"]
        results[result] = {check["id"]: verdict(check, outcome, copy) for check, outcome in zip(checks, outcomes)}
    return results


def as_rehearsed(results: dict) -> bool:
    """Without a fix, the reproduction test fails for the reason that each result stands for. Everything else passes."""
    reasons = dict(zip(REHEARSAL, (TEST_FAILURE, MISSING_FILE)))
    return all(words == (reasons[result] if check == "repro" else PASS)
               for result, checks in results.items() for check, words in checks.items())


def print_results(tasks: list[tuple[dict, dict]], names: tuple, rows, results_of, work: Path) -> dict:
    """{task: {result: {row: fixed words}}}, printed with one line per task and row. No message of an error comes through.

    `rows(spec)` names the checks, `results_of(spec, pool, work)` runs them.
    """
    found = {}
    for spec, pool in tasks:
        task, stopped = spec["id"], None
        try:
            results = results_of(spec, pool, work / task)
        except Stopped as error:
            stopped = f"while {error}"
        except Exception:  # noqa: BLE001 - its message could quote the fix
            stopped = "by an unexpected error"
        if stopped:
            print(f"{task} stopped {stopped}")
            results = {result: dict.fromkeys(rows(spec), SET_UP_ERROR) for result in names}
        for row in rows(spec):
            print(" | ".join([f"{task} {row}", *(f"{result}: {results[result][row]}" for result in names)]), flush=True)
        found[task] = results
        discard(work / task)
    return found


def check_contracts(tasks: list[tuple[dict, dict]], sealed: dict | None, work: Path) -> int:
    """Check (spec, pool entry) of each task and print the results. Without `sealed` it is a rehearsal."""
    names = WITH_FIX if sealed is not None else REHEARSAL

    def rows(spec: dict) -> list[str]:
        return [check["id"] for check in contract_checks(spec)]

    def results_of(spec: dict, pool: dict, dest: Path) -> dict:
        return check_contract(spec, pool, sealed[spec["id"]] if sealed is not None else None, dest)

    found = print_results(tasks, names, rows, results_of, work)
    for result in names:
        passed = sum(set(results[result].values()) == {PASS} for results in found.values())
        print(f"{passed} of {len(found)} contracts pass | {result}")
    if sealed is None:
        return 0 if all(as_rehearsed(results) for results in found.values()) else 1
    return 1 if any(SET_UP_ERROR in checks.values() for results in found.values() for checks in results.values()) else 0


def command_line(description: str, among=None) -> tuple[list, dict | None, Path]:
    """The chosen tasks as (spec, pool entry), the sealed tasks (None for a rehearsal) and the work directory.

    `among` limits the choice to some of the 16 tasks.
    """
    parser = argparse.ArgumentParser(description=description, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("ids", nargs="*", help="only these tasks, to repeat one after a set-up error (default: all)")
    parser.add_argument("--slot", help="only tasks of this repository slot (RA, RB, RC, RD)")
    parser.add_argument("--work", type=Path, required=True)
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--manifest", type=Path, help="the sealed manifest, from the CI artifact `selection-manifest`")
    source.add_argument("--rehearse", action="store_true", help="read no manifest and no fix")
    args = parser.parse_args()
    tasks = [task for task in read_json(TASKS / "manifest.public.json")["tasks"] if among is None or task["kind"] in among]
    unknown = set(args.ids) - {task["kind"] for task in tasks}
    if unknown:
        parser.error(f"no such task: {', '.join(sorted(unknown))}")
    # Through these files a test runner could write into the page of the CI run.
    for name in ("GITHUB_STEP_SUMMARY", "GITHUB_OUTPUT", "GITHUB_ENV", "GITHUB_PATH", "GITHUB_STATE"):
        os.environ.pop(name, None)
    chosen = [(load_task(TASKS / task["kind"]), pool_entry(task["repo"])) for task in tasks
              if args.slot in (None, task["slot"]) and (not args.ids or task["kind"] in args.ids)]
    return chosen, None if args.rehearse else sealed_tasks(args.manifest.read_bytes()), args.work.resolve()


def main() -> int:
    return check_contracts(*command_line(__doc__))


if __name__ == "__main__":
    sys.exit(main())
