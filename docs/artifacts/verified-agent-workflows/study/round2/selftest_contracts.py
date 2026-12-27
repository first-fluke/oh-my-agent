"""Self-test cases for the contracts of round two (DESIGN-2.md, section 10): their form, and their check on upstream's fixes.

They use small projects of their own. No network, no model, no real task.
"""
from __future__ import annotations

import copy
from pathlib import Path

from round2 import definitions, drafts, merged, on_fixes
from round2.selftest_selection import BASE, END, REPO, STRICT, YES, upstream
from studylib.common import git, write_json, write_text
from tasks.select.heldout_files import heldout_files

CHECK = ["node", "--test", "--test-reporter", "tap"]
# The tests of the small project: `allow(3, 3)` is true before the fix STRICT and false after it, `message()` is 'no' before YES.
OLD_TEST = ("import assert from 'node:assert/strict';\nimport { test } from 'node:test';\n"
            "import { allow, last } from '../lib/limit.js';\n"
            "test('old', () => { assert.equal(allow(2, 3), true); assert.equal(last(), 'word'); });\n")


def repro_of(line: str) -> str:
    return ("import assert from 'node:assert/strict';\nimport { test } from 'node:test';\n"
            f"import {{ allow, message }} from '../../lib/limit.js';\ntest('study', () => {line});\n")


def contract_of(task: dict, inputs=("lib/limit.js", "lib/word.js", "tests/old.test.js")) -> dict:
    repro = definitions.repro_path(task)
    return {"id": task["id"], "task": task["statement"],
            "acceptance_criteria": [{"id": "AC1", "description": "It holds."}, {"id": "AC2", "description": "The rest stays."}],
            "required_checks": [{"id": "repro", "criteria": ["AC1"], "command": [*CHECK, repro], "cwd": "."},
                                {"id": "suite", "criteria": ["AC2"], "command": [*CHECK, "tests/old.test.js"], "cwd": "."}],
            "inputs": [*inputs, repro], "dependencies": [], "retry_policy": "safe"}


def toy_task(name: str, base: str, repo: Path, session: str | None = None) -> dict:
    return {"id": name, "slot": "RD", "repo": str(repo), "base": base, "statement": f"fix: {name}", "session": session,
            "pool": {**REPO, "repo": str(repo)}}


def form_case(work: Path) -> list[str]:
    """Which contracts have the right form. The rule for the modules that a source file loads differs by task."""
    task, gap = toy_task("C5", "", work), toy_task("S14", "", work)
    repro, repro_gap = definitions.repro_path(task), definitions.repro_path(gap)
    for name, text in {**BASE, "tests/old.test.js": OLD_TEST, repro: "", repro_gap: ""}.items():
        write_text(work / name, text)
    good, problems = contract_of(task), []

    def look(name: str, expected: str | None, contract: dict, of: dict = task) -> None:
        found = definitions.form_problems(contract, of, work)
        if (expected is None) != (not found) or expected and not any(expected in problem for problem in found):
            problems.append(f"{name}: {found}")

    def changed(**keys) -> dict:
        return {**copy.deepcopy(good), **keys}

    def with_suite(*command: str, inputs=None) -> dict:
        other = copy.deepcopy(good)
        other["required_checks"][1]["command"] = [*CHECK, *command]
        return {**other, "inputs": inputs or other["inputs"]}

    look("a good contract", None, good)
    look("another statement", "word for word", changed(task="fix: something"))
    look("a dependency", "dependencies", changed(dependencies=["S1"]))
    look("another order of the checks", "exactly two checks", changed(required_checks=good["required_checks"][::-1]))
    look("a missing input", "is no file", changed(inputs=[*good["inputs"], "lib/none.js"]))
    look("a folder as an input", "but a folder", changed(inputs=[*good["inputs"], "lib"]))
    look("a module that is loaded and left out", "loads lib/word.js", changed(inputs=[i for i in good["inputs"] if i != "lib/word.js"]))
    look("a folder in the suite", "no folder (tests)", with_suite("tests"))
    look("no file in the suite", "one by one", with_suite())
    look("a reproduction test in the suite", "folder of the reproduction tests", with_suite("tests/old.test.js", repro_gap,
                                                                                        inputs=[*good["inputs"], repro_gap]))
    look("a test that is run and not declared", "not declared", changed(inputs=["lib/limit.js", "lib/word.js", repro]))
    # S14 has to leave out a module that its source files load, and nothing else is wrong with that.
    look("a gap in S14", None, contract_of(gap, ("lib/limit.js", "tests/old.test.js")), gap)
    look("no gap in S14", "load no module", contract_of(gap), gap)
    return problems


def base_case(work: Path) -> list[str]:
    """What the checks do on the base: `repro` fails by a failed test, `suite` passes, and nothing is written."""
    task, problems = toy_task("C5", "", work), []
    repro = definitions.repro_path(task)
    for name, text in {**BASE, "tests/old.test.js": OLD_TEST}.items():
        write_text(work / name, text)
    for name, line, expected in (("fails", "assert.equal(allow(3, 3), false)", None),
                                 ("passes", "assert.equal(allow(3, 3), true)", "it has to fail there")):
        write_text(work / repro, repro_of(line))
        found, _ = definitions.behavior_problems(contract_of(task), work)
        if (expected is None) != (not found) or expected and expected not in found[0]:
            problems.append(f"repro {name}: {found}")
    writes = contract_of(task)
    writes["required_checks"][1]["command"] = ["node", "-e", "require('fs').writeFileSync('new.txt', '')"]
    found, _ = definitions.behavior_problems(writes, work)
    if not any("changes files: new.txt" in problem for problem in found):
        problems.append(f"a check that writes: {found}")
    return problems


def fixes_case(work: Path) -> list[str]:
    """Yes only if the checks pass with upstream's fix. In a session, `repro` has to fail with the fixes before it alone."""
    root = work / "upstream"
    base, fixes = upstream(root, STRICT, YES, END, base={**BASE, "tests/old.test.js": OLD_TEST})
    repo = work / "fixes"
    merged.fetch_all(str(root), base, fixes, repo)
    after = merged.states(repo, base, fixes, REPO)
    tests = [heldout_files(repo, before, state, REPO)["tests"] for before, state in zip([base, *after], after)]
    names = ["S18", "Q1T2", "Q1T3"]
    sealed = {"tasks": [{"task": "S18", "base": base, "fix": fixes[0], "heldout_tests": tests[0]},
                        {"task": "C5", "base": base, "fix": fixes[1], "heldout_tests": tests[1]}],
              "sessions": [{"session": "Q1", "slot": "RD", "tasks": names, "base": base, "fixes": fixes, "heldout_tests": tests,
                            "trees": [git(repo, "rev-parse", f"{state}^{{tree}}")["stdout"].strip() for state in after]}]}
    strict, yes = "assert.equal(allow(3, 3), false)", "assert.equal(message(), 'yes')"
    end = "import('../../lib/limit.js').then((all) => assert.equal(all.end, 'end'))"
    problems = []
    for number, (name, session, line, expected) in enumerate((
            ("C5", None, yes, "yes"),
            ("C5", None, "assert.equal(message(), 'YES')", "no"),  # it asks for more than the fix gives
            ("S18", "Q1", strict, "yes"),
            ("Q1T2", "Q1", yes, "yes"),
            ("Q1T2", "Q1", strict, "no"),  # the fix before it already does this
            ("Q1T2", "Q1", end, "no"),  # only the fix after it does this
            ("Q1T3", "Q1", end, "yes"),
            ("Q1T2", "Q1", "assert.equal(allow(2, 3), true)", "stopped while running the checks on the base"))):
        task = toy_task(name, base, root, session)
        contract, files = contract_of(task), {definitions.repro_path(task): repro_of(line)}

        def one(place: Path, task=task, contract=contract, files=files) -> bool:
            return on_fixes.answer(on_fixes.OnFixes(task, files, contract["inputs"], sealed, place), contract["required_checks"])

        word, _ = on_fixes.tried_twice(name, one, work / f"try-{number}")
        if not word.startswith(expected):
            problems.append(f"{name} with {line}: {word}, expected {expected}")
    return problems


def bundle_case(work: Path) -> list[str]:
    """What goes to CI, and what the session after a refused draft is told."""
    files = {"study-draft/contract.json": '{"id": "S16"}', "test/study/S16.js": "// a test\n", "study-draft/notes.md": "Unsure.\n"}
    for number, status, answer in ((1, "formed", "no"), (2, "wrong form", None), (3, "formed", None)):
        folder = work / "S16" / f"draft-{number}"
        write_json(folder / "draft-files.json", files)
        write_json(folder / "state.json", {"status": status, "sessions": [{"problems": ["no suite"]}]})
        if answer:
            write_json(folder / "answer.json", {"answer": answer})
    found, problems = drafts.unbundle(drafts.bundle(work)), []
    if found != {"S16": {"contract": {"id": "S16"}, "repro": {"test/study/S16.js": "// a test\n"}}}:
        problems.append(f"bundle: {found}")
    first, second, third = (drafts.drafts_of(work, "S16")[number] for number in range(3))
    if [drafts.answer_of(folder) for folder in (first, second, third)] != ["no", "no", None]:
        problems.append("a draft without the right form does not count as refused, or one without an answer does")
    if "The answer was: no" not in drafts.earlier_draft(first) or "- no suite" not in drafts.earlier_draft(second):
        problems.append("the next session is not told why the draft was refused")
    if "The answer was: no" in drafts.earlier_draft(second):
        problems.append("the next session is told of an answer that nobody gave")
    return problems


CASES = {
    "contracts: the form, and which modules have to be declared": form_case,
    "contracts: what the checks do on the base": base_case,
    "contracts: the drafts on upstream's fixes": fixes_case,
    "contracts: what goes to CI and to the next session": bundle_case,
}
