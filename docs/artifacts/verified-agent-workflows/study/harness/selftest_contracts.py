"""Self-test cases for the check of the contracts on the upstream fixes (DESIGN.md Amendment 19).

The upstream is that of selftest_heldout.py. Its fix changes the product, a note, an existing test and recorded output, and
deletes a test file. No network, no OMA, no real task.
"""
from __future__ import annotations

import contextlib
import io
from pathlib import Path

from harness.selftest_heldout import POOL, TEST_FILES, upstream
from harness.selftest_seal import sealed_study
from oracle.seal import SealError, sealed_tasks
from studylib.tasks import counts
from tasks.contracts_on_fixes import MISSING_FILE, PASS, SET_UP_ERROR, TEST_FAILURE, check_contracts, verdict

START = "import assert from 'node:assert/strict';\nimport { test } from 'node:test';\n"
FILES = {
    "tests/study/repro.test.js": (
        START + "import { allow } from '../../lib/limit.js';\n"
        "test('the limit itself is rejected', () => assert.equal(allow(3, 3), false));\n"),
    "tests/study/more.test.js": (
        START + "import { message } from '../../lib/limit.js';\n"
        "test('the fix does not do this', () => assert.equal(message(3, 3), 'refused'));\n"),
    # The base passes, and so does the whole fix, which changes the recorded output with the product.
    "tests/study/recorded.test.js": (
        START + "import { readFileSync } from 'node:fs';\nimport { message } from '../../lib/limit.js';\n"
        "const recorded = readFileSync(new URL('../../recorded/limit.txt', import.meta.url), 'utf8');\n"
        "test('the output is the recorded one', () => assert.equal(message(3, 3), recorded));\n"),
    "tests/study/module.test.js": "import '../../lib/none.js';\n",
    "lib/double.js": "export const double = (x) => x * 2;\n",
    "tests/study/double.test.js": (
        START + "import { double } from '../../lib/double.js';\n"
        "test('double', () => assert.equal(double(2), 4));\n"),
}
M = {"op": "M", "file": "lib/double.js", "find": "x * 2", "replace": "x * 3"}


def command(check_id: str, *argv: str) -> dict:
    return {"id": check_id, "command": list(argv), "cwd": "."}


def node_test(check_id: str, file: str) -> dict:
    return command(check_id, "node", "--test", "--test-reporter=tap", file)


REPRO, SUITE = node_test("repro", "tests/study/repro.test.js"), node_test("suite", *TEST_FILES)


def task(repo: Path, base: str, task_id: str, checks: list[dict], **other) -> tuple[dict, dict]:
    """The spec of a task on the fixture upstream, as studylib/tasks.py `load_task` makes it, and its pool entry."""
    nodes = [{"id": task_id, "inputs": ["lib/limit.js"], "required_checks": checks}]
    return {"id": task_id, "session": "selftest-contracts", "repo": str(repo), "upstream_base": base, "files": FILES,
            "base_mutations": [], "environment": [["node", "tools/install.js"]], "plan": {"tasks": nodes}, "schedule": [],
            **other}, POOL


def compare(tasks: list[tuple[dict, dict]], sealed: dict | None, work: Path, status: int, *lines: str,
            check=check_contracts) -> list[str]:
    """What the job prints has to be `lines` and nothing else."""
    printed = io.StringIO()
    with contextlib.redirect_stdout(printed), contextlib.redirect_stderr(printed):
        observed = check(tasks, sealed, work)
    problems = [] if observed == status else [f"exit status {observed}, expected {status}"]
    if printed.getvalue().splitlines() != list(lines):
        problems.append(f"expected {list(lines)}, printed {printed.getvalue().splitlines()}")
    return problems


def contracts_case(work: Path) -> list[str]:
    """A contract that passes, one that fails and one with a set-up error."""
    repo = work / "upstream"
    base, fix = upstream(repo)
    sealed = {task_id: {"fix": fix, "heldout_tests": TEST_FILES} for task_id in ("S1", "S2", "S3")}
    asks_for_more = [node_test("repro", "tests/study/more.test.js"), node_test("suite", "tests/study/recorded.test.js")]
    return [
        *compare([task(repo, base, "S1", [REPRO, SUITE]), task(repo, base, "S2", asks_for_more)], sealed, work / "1", 0,
                 "S1 repro | product files: pass | whole fix: pass",
                 "S1 suite | product files: pass | whole fix: pass",
                 "S2 repro | product files: fail (test failure) | whole fix: fail (test failure)",
                 "S2 suite | product files: fail (test failure) | whole fix: pass",
                 "1 of 2 contracts pass | product files",
                 "1 of 2 contracts pass | whole fix"),
        *compare([task(repo, base, "S3", [REPRO, SUITE], environment=[["node", "tools/fail.js"]])], sealed, work / "2", 1,
                 "S3 stopped while installing",
                 "S3 repro | product files: fail (set-up error) | whole fix: fail (set-up error)",
                 "S3 suite | product files: fail (set-up error) | whole fix: fail (set-up error)",
                 "0 of 1 contracts pass | product files",
                 "0 of 1 contracts pass | whole fix"),
    ]


def reasons_case(work: Path) -> list[str]:
    """Why a check fails. A test file that the fix deletes is missing only with the whole fix."""
    base, fix = upstream(work / "upstream")
    checks = [node_test("deleted", "tests/old.test.js"), node_test("module", "tests/study/module.test.js"),
              command("no-program", "study-no-such-program"), command("no-result", "node", "tools/fail.js"),
              command("writes", "node", "tools/touch.js")]
    return compare([task(work / "upstream", base, "S1", checks)], {"S1": {"fix": fix, "heldout_tests": TEST_FILES}}, work / "1", 1,
                   "S1 deleted | product files: pass | whole fix: fail (missing file)",
                   "S1 module | product files: fail (missing file) | whole fix: fail (missing file)",
                   "S1 no-program | product files: fail (set-up error) | whole fix: fail (set-up error)",
                   "S1 no-result | product files: fail (set-up error) | whole fix: fail (set-up error)",
                   "S1 writes | product files: fail (changes a file) | whole fix: fail (changes a file)",
                   "0 of 1 contracts pass | product files",
                   "0 of 1 contracts pass | whole fix")


def study_base_case(work: Path) -> list[str]:
    """Only the fixed node's checks run, with the one that the plan gets later, and M is not in the way."""
    repo = work / "upstream"
    base, fix = upstream(repo)
    full, fails = node_test("full", "tests/study/double.test.js"), node_test("suite", "tests/study/more.test.js")
    nodes = [{"id": "S7", "inputs": ["lib/limit.js"], "required_checks": [REPRO]},
             {"id": "S7c", "inputs": ["docs/notes.md"], "required_checks": [fails]}]
    other = {"target": "S7c", "plan": {"tasks": nodes}, "schedule": [
        {"begin": "S7"}, *({"induce": {"op": "P", "task": node, "add_check": check}} for node, check in (("S7", full), ("S7c", fails)))]}
    sealed = {"S7": {"fix": fix, "heldout_tests": TEST_FILES}}
    mutated = {**FILES, M["file"]: FILES[M["file"]].replace(M["find"], M["replace"])}
    return [
        *compare([task(repo, base, "S7", [], base_mutations=[M], **other)], sealed, work / "1", 0,
                 "S7 repro | product files: pass | whole fix: pass",
                 "S7 full | product files: pass | whole fix: pass",
                 "1 of 1 contracts pass | product files",
                 "1 of 1 contracts pass | whole fix"),
        # The same text in the task's own files is not taken back, so the case above shows something.
        *compare([task(repo, base, "S7", [], files=mutated, **other)], sealed, work / "2", 0,
                 "S7 repro | product files: pass | whole fix: pass",
                 "S7 full | product files: fail (test failure) | whole fix: fail (test failure)",
                 "0 of 1 contracts pass | product files",
                 "0 of 1 contracts pass | whole fix"),
    ]


def seal_case(work: Path) -> list[str]:
    """The manifest counts only with its recorded hash, and a fix only if it fits the task. No message comes through."""
    repo = work / "upstream"
    base, fix = upstream(repo)
    study, contracts, _ = sealed_study(work / "repo", fix)
    manifest = (study / "tasks/manifest.sealed.json").read_bytes()
    entry = sealed_tasks(manifest, study, contracts)["S1"]
    problems = [] if (entry["fix"], entry["heldout_tests"]) == (fix, TEST_FILES) else [f"entry {entry}"]
    try:
        sealed_tasks(manifest + b"\n", study, contracts)
        problems.append("another manifest was accepted")
    except SealError as error:
        if "does not have the SHA-256" not in str(error):
            problems.append(str(error))
    for number, (sealed, stopped) in enumerate((
            ({"S1": {**entry, "fix": "0" * 40}}, "while fetching the fix"),
            ({"S1": {**entry, "fix": base}}, "while fetching the fix"),  # a commit, but not the child of the base
            ({"S1": {**entry, "heldout_tests": ["tests/old.test.js"]}}, "while comparing the test files with the sealed list"),
            ({}, "by an unexpected error"))):
        problems += compare([task(repo, base, "S1", [REPRO])], sealed, work / str(number), 1,
                            f"S1 stopped {stopped}",
                            "S1 repro | product files: fail (set-up error) | whole fix: fail (set-up error)",
                            "0 of 1 contracts pass | product files",
                            "0 of 1 contracts pass | whole fix")
    return problems


def messages_case(work: Path) -> list[str]:
    """What the test runners of the 16 tasks say when a check fails."""
    problems = []
    for expected, output in (
        (TEST_FAILURE, "E   AssertionError: assert 1 == 2\n1 failed, 3 passed in 0.10s\n"),
        (TEST_FAILURE, "E   FileNotFoundError: [Errno 2] No such file or directory: 'none'\n1 failed, 3 passed in 0.10s\n"),
        (TEST_FAILURE, "E   ImportError: cannot import name 'none' from 'pkg'\n1 error in 0.07s\n"),
        (MISSING_FILE, "E   ModuleNotFoundError: No module named 'pkg.none'\n1 error in 0.07s\n"),
        (MISSING_FILE, "ERROR: file or directory not found: tests/none\n\nno tests ran in 0.00s\n"),
        (TEST_FAILURE, "  3 passing (4ms)\n  1 failing\n"),
        (MISSING_FILE, "Error: No test files found: \"test/none.js\"\n"),
        (MISSING_FILE, "Error: Cannot find module '../lib/none'\n  code: 'MODULE_NOT_FOUND',\n"),
        (TEST_FAILURE, "not ok 1 - test/one.js # time=90ms\n"),
        (MISSING_FILE, "not ok 1 - Cannot find module '../lib/none'\n  ---\n  code: MODULE_NOT_FOUND\n"),
        (SET_UP_ERROR, "Killed\n"),
    ):
        outcome = {"exit": 1, "unchanged": True, "counts": counts(output), "stdout": "", "stderr": output}
        observed = verdict(command("suite", "runner", "tests"), outcome, work)
        if observed != expected:
            problems.append(f"{output!r}: expected {expected}, observed {observed}")
    passed = {"exit": 0, "unchanged": True, "counts": {}, "stdout": "", "stderr": "code: 'MODULE_NOT_FOUND'\n"}
    if verdict(command("suite", "runner", "tests/none.py"), passed, work) != PASS:
        problems.append("the exit status does not decide")
    return problems


CASES = {
    "contracts on the fixes: one passes, one fails, one has a set-up error": contracts_case,
    "contracts on the fixes: why a check fails": reasons_case,
    "contracts on the fixes: the fixed node's checks, also the later one, without M": study_base_case,
    "contracts on the fixes: refused without the sealed manifest or its fix": seal_case,
    "contracts on the fixes: the messages of the test runners": messages_case,
}
