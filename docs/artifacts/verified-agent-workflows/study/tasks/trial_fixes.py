#!/usr/bin/env python3
"""Can the contracts that do not accept the upstream fix be met at all? (DESIGN.md Amendment 21)

For each of these tasks (Amendment 20) an isolated session wrote a trial fix from the statement, the contract and the
reproduction test alone: `trial/<task>.patch`. This script applies it to the task's base, without the mutation M, and runs

- the contract: the required checks of the fixed node, as in oracle (a1);
- upstream's own tests: the held-out files of the sealed fix commit, copied over the product, as in oracle (b).

Each part has a clean copy of its own. As in contracts_on_fixes.py, the manual CI job `contracts` gives this script the
sealed manifest, which nobody opens, and it prints fixed words only: pass or fail, and for a failed check the reason.

`--rehearse` reads no manifest and no fix. Known tests stand in for upstream's: the reproduction test, and the base's own
tests and recorded output that the contract names. They fail on the base. With the trial fix they pass, or only the
recorded output differs, if the trial fix changes it.

Exit status 1 means that a check has no result because of a set-up error, or that a rehearsal did not go as stated. A trial
fix that fails is a result.
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from oracle import oracle  # noqa: E402
from studylib.common import run  # noqa: E402
from studylib.tasks import TASKS, counts  # noqa: E402
from tasks.contracts_on_fixes import (  # noqa: E402
    PASS, SET_UP_ERROR, TEST_FAILURE, command_line, contract_checks, copy_with, print_results, study_base, verdict)
from tasks.select.heldout_files import Stopped, fetch_fix, heldout_files, step  # noqa: E402
from tasks.select.verify_candidates import expand  # noqa: E402

TRIAL = TASKS / "trial"
BASE, TRIAL_FIX = "base", "trial fix"
UPSTREAM_TESTS, KNOWN_TESTS = "upstream's tests", "known tests"
# The results that are printed, and the name of the tests beside the contract.
RUN, REHEARSAL = ((TRIAL_FIX,), UPSTREAM_TESTS), ((BASE, TRIAL_FIX), KNOWN_TESTS)
ONLY_RECORDED_OUTPUT = "fail (only recorded output differs)"


def upstream_tests(spec: dict, pool: dict, sealed: dict, dest: Path) -> dict:
    """The held-out files of the sealed fix commit, by the rule of section 4 (b)."""
    base, fix = spec["upstream_base"], sealed["fix"]
    step("fetching the fix", fetch_fix, spec["repo"], base, fix, dest)
    heldout = step("reading the fix", heldout_files, dest, base, fix, pool)
    if heldout["tests"] != sorted(sealed["heldout_tests"]):
        raise Stopped("comparing the test files with the sealed list")
    return heldout


def known_tests(spec: dict, pool: dict, project: Path) -> dict:
    """What stands in for them in a rehearsal, in the form of `heldout_files` and by the same paths."""
    node = next(n for n in spec["plan"]["tasks"] if n["id"] == spec["id"])
    of_the_tests = (*pool["tests"], *pool["expected_output"])
    files = {name: (project / name).read_bytes() for name in sorted({*spec["files"], *node["inputs"]})
             if name.startswith(of_the_tests) and (project / name).is_file()}
    tests = [name for name in files if name.startswith(tuple(pool["tests"]))]
    return {"files": files, "tests": tests, "command": expand(pool["heldout_argv"], tests),
            "regenerate": pool.get("regenerate_env")}


def heldout_verdict(heldout: dict, outcome: dict, copy: Path) -> str:
    """Oracle (b) in fixed words. `outcome` is what oracle.check_b returns."""
    if outcome.get("only_recorded_output_differs"):
        return ONLY_RECORDED_OUTPUT
    output = outcome["stdout"] + "\n" + outcome["stderr"]
    found = counts(output)
    # The oracle keeps the end of the output. If the file that failed ran earlier, only tap's last lines tell.
    if re.search(r"^# failed \d", output, re.MULTILINE):
        found["not ok"] = 1
    return verdict({"command": heldout["command"], "cwd": "."}, {**outcome, "unchanged": True, "counts": found}, copy)


def apply_fix(patch: Path, copy: Path) -> None:
    if run(["git", "apply", "--whitespace=nowarn", str(patch)], copy)["exit"] != 0:
        raise RuntimeError("the trial fix does not apply")


def check_trial(spec: dict, pool: dict, patch: Path, sealed: dict | None, work: Path) -> dict:
    """{result: {check: fixed words}} for one task. A rehearsal (no `sealed`) shows the base as well."""
    names, tests = REHEARSAL if sealed is None else RUN
    heldout = None if sealed is None else upstream_tests(spec, pool, sealed, work / "fix")
    project, checks = work / "project", contract_checks(spec)
    base = step("preparing the base", study_base, spec, project)
    if sealed is None:
        heldout = known_tests(spec, pool, project)
    environment = step("installing", oracle.prepare, project, base, spec, work / "oracle-env")

    def clean_copy(result: str, name: str) -> Path:
        copy = step("making the clean copy", copy_with, {}, spec, project, base, environment, work / name)
        if result == TRIAL_FIX:
            step("applying the trial fix", apply_fix, patch, copy)
        return copy

    results = {}
    for number, result in enumerate(names, 1):
        copy = clean_copy(result, f"a-{number}")
        outcomes = step("running the checks", oracle.check_a1, copy, checks, environment)["results"]
        results[result] = {check["id"]: verdict(check, outcome, copy) for check, outcome in zip(checks, outcomes)}
        copy = clean_copy(result, f"b-{number}")
        outcome = step(f"running {tests}", oracle.check_b, copy, heldout, environment)
        results[result][tests] = heldout_verdict(heldout, outcome, copy)
    return results


def as_rehearsed(results: dict, patch: Path, pool: dict) -> bool:
    """The known tests end as stated, and the base passes all of the contract but the reproduction test."""
    changed = re.findall(r"^\+\+\+ b/(.+)$", patch.read_text(encoding="utf-8"), re.MULTILINE)
    recorded = any(name.startswith(tuple(pool["expected_output"])) for name in changed)
    return (results[TRIAL_FIX][KNOWN_TESTS] == (ONLY_RECORDED_OUTPUT if recorded else PASS)
            and all(words == (TEST_FAILURE if check in ("repro", KNOWN_TESTS) else PASS)
                    for check, words in results[BASE].items()))


def check_trials(tasks: list[tuple[dict, dict]], sealed: dict | None, work: Path, trial: Path = TRIAL) -> int:
    """Check the trial fix of each task and print the results. Without `sealed` it is a rehearsal."""
    names, tests = REHEARSAL if sealed is None else RUN

    def patch_of(spec: dict) -> Path:
        return trial / f"{spec['id']}.patch"

    def rows(spec: dict) -> list[str]:
        return [*(check["id"] for check in contract_checks(spec)), tests]

    def results_of(spec: dict, pool: dict, dest: Path) -> dict:
        return check_trial(spec, pool, patch_of(spec), sealed[spec["id"]] if sealed is not None else None, dest)

    found = print_results(tasks, names, rows, results_of, work)
    contract = [task for task, results in found.items()
                if all(words == PASS for check, words in results[TRIAL_FIX].items() if check != tests)]
    print(f"{len(contract)} of {len(found)} trial fixes pass the contract")
    if sealed is None:
        return 0 if all(as_rehearsed(found[spec["id"]], patch_of(spec), pool) for spec, pool in tasks) else 1
    both = [task for task in contract if found[task][TRIAL_FIX][tests] == PASS]
    print(f"{len(both)} of {len(found)} trial fixes pass the contract and {tests}")
    return 1 if any(SET_UP_ERROR in results[TRIAL_FIX].values() for results in found.values()) else 0


def main() -> int:
    return check_trials(*command_line(__doc__, among={patch.stem for patch in TRIAL.glob("*.patch")}))


if __name__ == "__main__":
    sys.exit(main())
