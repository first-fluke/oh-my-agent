"""Self-test cases for the check of the trial fixes (DESIGN.md Amendment 21).

The upstream and the tasks are those of selftest_contracts.py. No network, no OMA, no real task.
"""
from __future__ import annotations

from pathlib import Path

from harness.selftest_contracts import FILES, M, REPRO, SUITE, compare, node_test
from harness.selftest_contracts import task as contract_task
from harness.selftest_heldout import TEST_FILES, limit, upstream
from studylib.common import git, prepare_repo, write_text
from tasks.contracts_on_fixes import MISSING_FILE, PASS, SET_UP_ERROR, TEST_FAILURE
from tasks.trial_fixes import ONLY_RECORDED_OUTPUT, check_trials, heldout_verdict

DOUBLE = node_test("suite", "tests/study/double.test.js")
# Compares with the recorded output, or rewrites it, as tap does for node-semver.
RECORDED = {"tests/study/recorded.test.js": (
    "import assert from 'node:assert/strict';\nimport { readFileSync, writeFileSync } from 'node:fs';\n"
    "import { test } from 'node:test';\nimport { message } from '../../lib/limit.js';\n"
    "const recorded = new URL('../../recorded/limit.txt', import.meta.url);\n"
    "if (process.env.STUDY_REGENERATE === '1') writeFileSync(recorded, message(3, 3));\n"
    "test('the output is the recorded one', () => assert.equal(message(3, 3), readFileSync(recorded, 'utf8')));\n")}


def task(*args, **other) -> tuple[dict, dict]:
    """As there, but the held-out tests report in TAP, as those of node-semver do."""
    spec, pool = contract_task(*args, **other)
    return spec, {**pool, "heldout_argv": ["node", "--test", "--test-reporter=tap", "{files}"]}


def trial_fix(work: Path, repo: Path, base: str, task_id: str, **files: str) -> None:
    """`trial/<task>.patch` in `work`: what is different once `files` are written over the base."""
    root = work / f"writes-{task_id}"
    prepare_repo(root, str(repo), base, files)
    write_text(work / "trial" / f"{task_id}.patch", git(root, "diff", "--no-color")["stdout"])


def trials(work: Path):
    return lambda tasks, sealed, dest: check_trials(tasks, sealed, dest, work / "trial")


def run_case(work: Path) -> list[str]:
    """The contract and upstream's tests are two results. Neither hides the other."""
    repo = work / "upstream"
    base, fix = upstream(repo)
    right, wording = {"lib/limit.js": limit("<", "rejected")}, {"lib/limit.js": limit("<", "refused")}
    note = {"docs/notes.md": "Not a fix.\n"}
    for task_id, files in (("S1", right), ("S2", wording), ("S3", note), ("S4", note)):
        trial_fix(work, repo, base, task_id, **files)
    sealed = {task_id: {"fix": fix, "heldout_tests": TEST_FILES} for task_id in ("S1", "S2", "S3", "S4")}
    return compare(
        [task(repo, base, "S1", [REPRO, SUITE]), task(repo, base, "S2", [REPRO, SUITE]),
         task(repo, base, "S3", [DOUBLE], base_mutations=[M]), task(repo, base, "S4", [REPRO, SUITE])], sealed, work / "1", 0,
        "S1 repro | trial fix: pass",
        "S1 suite | trial fix: pass",
        "S1 upstream's tests | trial fix: pass",
        "S2 repro | trial fix: pass",
        "S2 suite | trial fix: pass",
        "S2 upstream's tests | trial fix: fail (only recorded output differs)",
        "S3 suite | trial fix: pass",
        "S3 upstream's tests | trial fix: fail (test failure)",
        "S4 repro | trial fix: fail (test failure)",
        "S4 suite | trial fix: pass",
        "S4 upstream's tests | trial fix: fail (test failure)",
        "3 of 4 trial fixes pass the contract",
        "1 of 4 trial fixes pass the contract and upstream's tests", check=trials(work))


def refused_case(work: Path) -> list[str]:
    """A trial fix that does not apply, or a fix that does not belong to the task, is a set-up error, not a result."""
    repo = work / "upstream"
    base, fix = upstream(repo)
    trial_fix(work, repo, base, "S1", **{"lib/limit.js": limit("<", "rejected")})
    other_base = (work / "trial/S1.patch").read_text(encoding="utf-8").replace("count <= limit", "count == limit")
    write_text(work / "trial/S2.patch", other_base)
    entry = {"fix": fix, "heldout_tests": TEST_FILES}
    problems = []
    for number, (task_id, sealed, stopped) in enumerate((
            ("S2", entry, "applying the trial fix"),
            ("S3", entry, "applying the trial fix"),  # there is none
            ("S1", {**entry, "fix": base}, "fetching the fix"),  # a commit, but not the child of the base
            ("S1", {**entry, "heldout_tests": ["tests/old.test.js"]}, "comparing the test files with the sealed list"))):
        problems += compare([task(repo, base, task_id, [REPRO])], {task_id: sealed}, work / str(number), 1,
                            f"{task_id} stopped while {stopped}",
                            f"{task_id} repro | trial fix: fail (set-up error)",
                            f"{task_id} upstream's tests | trial fix: fail (set-up error)",
                            "0 of 1 trial fixes pass the contract",
                            "0 of 1 trial fixes pass the contract and upstream's tests", check=trials(work))
    return problems


def rehearsal_case(work: Path) -> list[str]:
    """Without the seal, known tests take the place of upstream's: they fail on the base, and M is not in the way."""
    repo = work / "upstream"
    base, _ = upstream(repo)
    right = {"lib/limit.js": limit("<", "rejected")}
    trial_fix(work, repo, base, "S1", **right)
    trial_fix(work, repo, base, "S6", **right, **{"recorded/limit.txt": "rejected"})
    repro = {name: text for name, text in FILES.items() if "repro" in name}
    double = {name: text for name, text in FILES.items() if "double" in name}
    suite = node_test("suite", *RECORDED)

    def spec(task_id: str, check: dict, inputs: list[str], files: dict, **other):
        nodes = [{"id": task_id, "inputs": inputs, "required_checks": [REPRO, check]}]
        return task(repo, base, task_id, [], files=files, plan={"tasks": nodes}, **other)

    return [
        *compare([spec("S1", DOUBLE, ["docs", "tests/limit.test.js"], {**repro, **double}, base_mutations=[M]),
                  spec("S6", suite, ["lib/limit.js", "recorded/limit.txt"], {**repro, **RECORDED})], None, work / "1", 0,
                 "S1 repro | base: fail (test failure) | trial fix: pass",
                 "S1 suite | base: pass | trial fix: pass",
                 "S1 known tests | base: fail (test failure) | trial fix: pass",
                 "S6 repro | base: fail (test failure) | trial fix: pass",
                 "S6 suite | base: pass | trial fix: pass",
                 "S6 known tests | base: fail (test failure) | trial fix: fail (only recorded output differs)",
                 "2 of 2 trial fixes pass the contract", check=trials(work)),
        # Here the base already passes the reproduction test, so the rehearsal shows nothing.
        *compare([spec("S1", DOUBLE, ["docs"], {**double, **dict.fromkeys(repro, double["tests/study/double.test.js"])})],
                 None, work / "2", 1,
                 "S1 repro | base: pass | trial fix: pass",
                 "S1 suite | base: pass | trial fix: pass",
                 "S1 known tests | base: pass | trial fix: pass",
                 "1 of 1 trial fixes pass the contract", check=trials(work)),
    ]


def end_of_output_case(work: Path) -> list[str]:
    """The oracle keeps the end of the output only. The words have to come out right from that."""
    problems = []
    for expected, outcome in (
        (PASS, {"exit": 0, "stdout": "ok 1 - test/a.js\n1..1\n"}),
        (TEST_FAILURE, {"exit": 1, "stdout": "    ok 9 - more\nok 2 - test/b.js # time=9ms\n\n1..2\n# failed 1 of 2 tests\n"}),
        (TEST_FAILURE, {"exit": 1, "stdout": "not ok 1 - test/a.js\n\n1..1\n# failed 1 test\n",
                        "only_recorded_output_differs": False}),
        (ONLY_RECORDED_OUTPUT, {"exit": 1, "stdout": "1..2\n# failed 1 of 2 tests\n", "only_recorded_output_differs": True}),
        (TEST_FAILURE, {"exit": 1, "stdout": "FAILED tests/test_a.py::test_b - assert 1 == 2\n1 failed, 3 passed in 0.10s\n"}),
        (MISSING_FILE, {"exit": 1, "stdout": "  code: MODULE_NOT_FOUND\n1..1\n# failed 1 test\n"}),
        (SET_UP_ERROR, {"exit": 1, "stdout": "Killed\n"}),
        (SET_UP_ERROR, {"exit": None, "stdout": "ok 1 - test/a.js\n"}),
    ):
        observed = heldout_verdict({"command": ["runner", "{files}"]}, {"stderr": "", **outcome}, work)
        if observed != expected:
            problems.append(f"{outcome}: expected {expected}, observed {observed}")
    return problems


CASES = {
    "trial fixes: the contract and upstream's tests are two results": run_case,
    "trial fixes: a patch that does not apply or a foreign fix is a set-up error": refused_case,
    "trial fixes: the rehearsal without the seal": rehearsal_case,
    "trial fixes: the end of a test runner's output": end_of_output_case,
}
