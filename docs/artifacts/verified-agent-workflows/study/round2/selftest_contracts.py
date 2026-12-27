"""Self-test cases for the contracts of round two (DESIGN-2.md, section 10): their form, and their check on upstream's fixes.

They use small projects of their own. No network, no model, no real task.
"""
from __future__ import annotations

import copy
import zipfile
from pathlib import Path

from round2 import changes_on_fixes, definitions, drafts, merged, on_fixes
from round2.selftest_selection import BASE, END, REPO, STRICT, YES, upstream
from studylib.common import git, read_json, write_json, write_text
from studylib.tasks import validate_contract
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


def sealed_list(work: Path) -> tuple[Path, str, dict]:
    """An upstream with three fixes, and the sealed list that the selection would have made: S18 and C5, and the session Q1."""
    root, repo = work / "upstream", work / "fixes"
    base, fixes = upstream(root, STRICT, YES, END, base={**BASE, "tests/old.test.js": OLD_TEST})
    merged.fetch_all(str(root), base, fixes, repo)
    after = merged.states(repo, base, fixes, REPO)
    tests = [heldout_files(repo, before, state, REPO)["tests"] for before, state in zip([base, *after], after)]
    return root, base, {
        "tasks": [{"task": "S18", "base": base, "fix": fixes[0], "heldout_tests": tests[0]},
                  {"task": "C5", "base": base, "fix": fixes[1], "heldout_tests": tests[1]}],
        "sessions": [{"session": "Q1", "slot": "RD", "tasks": ["S18", "Q1T2", "Q1T3"], "base": base, "fixes": fixes, "heldout_tests": tests,
                      "trees": [git(repo, "rev-parse", f"{state}^{{tree}}")["stdout"].strip() for state in after]}]}


def fixes_case(work: Path) -> list[str]:
    """Yes only if the checks pass with upstream's fix. In a session, `repro` has to fail with the fixes before it alone."""
    root, base, sealed = sealed_list(work)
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


def changes_case(work: Path) -> list[str]:
    """Each kind of change once as it should be, and once so that it does not do what it was written for."""
    root, base, sealed = sealed_list(work)
    problems, first = [], toy_task("S18", base, root)
    contract, repro = contract_of(first), {definitions.repro_path(first): repro_of("assert.equal(allow(3, 3), false)")}
    second = {"id": "S18b", "required_checks": [{"id": "own", "command": [*CHECK, "tests/study/second.test.js"], "cwd": "."}],
              "inputs": ["lib/word.js"]}
    other = {"tests/study/second.test.js": OLD_TEST.replace("'../lib", "'../../lib").replace("'word'", "'other'")}
    word = {"file": "lib/word.js", "find": "export const word = 'word';", "replace": "export const word = 'other';"}
    harmless = [{"file": "lib/word.js", "line": "// A word."}, {"file": "lib/limit.js", "line": "// Limits."}]
    harmful = [harmless[0], {"file": "lib/limit.js", "line": "throw new Error('no comment');"}]
    # A second task that goes together with the first one: its answer is a new file.
    fits = {"file": "docs/own.js", "content": "export const own = 'other';\n"}
    reads = {"tests/study/second.test.js": "import { own } from '../../docs/own.js';\nif (own !== 'other') process.exit(1);\n"}

    def asked(kind: str, expected: str, planned=None, sample=None, files=None) -> None:
        nodes = [contract, second] if files else [contract]
        spec = {"plan": {"tasks": nodes}, "kind": kind, "pool": REPO, "schedule": [{"induce": planned}] if planned else []}

        def one(place: Path) -> bool:
            state = on_fixes.OnFixes(first, {**repro, **(files or {})}, contract["inputs"], sealed, place)
            return changes_on_fixes.good(spec, state, sample)

        answer, _ = on_fixes.tried_twice("S18", one, work / "try")
        if not answer.startswith(expected):
            problems.append(f"{kind} with {planned or sample}: {answer}, expected {expected}")

    asked("outside", "yes", word)
    asked("outside", "no", {**word, "replace": "export const word = 'wo' + 'rd';"})
    asked("outside", "stopped while changing the line", {**word, "find": "export const nothing"})
    asked("patch", "yes", {"kind": "patch"})
    asked("comment", "yes", {"lines": harmless})
    asked("comment", "no", {"lines": harmful})
    asked("second", "yes", sample=word, files=other)
    asked("second", "no", sample=fits, files=reads)  # it breaks nothing
    asked("second", "no", sample={**word, "replace": "export const word = 'third';"}, files=other)  # the answer is wrong
    asked("comment", "yes", {"lines": harmless}, sample=fits, files=reads)
    asked("comment", "no", {"lines": harmful}, sample=fits, files=reads)

    loose = {"file": "lib/limit.js", "find": "count < limit", "replace": "count <= limit"}
    for name, last, expected in (("three lines that break it", {**word, "replace": "export const word = '';"}, "yes"),
                                 ("one that does not", {**word, "replace": "export const word = 'wo' + 'rd';"}, "no")):
        spec = {"plan": {"tasks": [contract]}, "schedule": [{"induce": [word, loose, last]}]}
        answer, _ = on_fixes.tried_twice("Q1", lambda place, spec=spec: changes_on_fixes.broken(
            spec, on_fixes.OnFixes({**first, "session": "Q1"}, repro, contract["inputs"], sealed, place)), work / "try")
        if answer != expected:
            problems.append(f"{name}: {answer}, expected {expected}")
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


def store_case(work: Path) -> list[str]:
    """Every draft goes into the study, and only the accepted one becomes the contract."""
    contract, problems = '{"id": "S16", "note": "as it was written"}\n', []
    for number, answer in ((1, "no"), (2, "yes")):
        folder = work / "drafts/S16" / f"draft-{number}"
        write_json(folder / "draft-files.json", {"study-draft/contract.json": contract if answer == "yes" else "{}",
                                                 "test/study/S16.js": f"// {answer}\n"})
        write_json(folder / "state.json", {"status": "formed", "sha256": "0", "sessions": [{"index": 0, "problems": []}]})
        write_json(folder / "session-0.result.json", {"num_turns": number})
        write_text(folder / "session-0.events.jsonl", "{}\n")
        write_json(folder / "answer.json", {"answer": answer, "run": 1})
    drafts.store(work / "drafts", work / "tasks")
    found = {file.relative_to(work / "tasks").as_posix(): file for file in (work / "tasks").rglob("*") if file.is_file()}
    expected = {"S16/contract.json", "S16/repro/test/study/S16.js",
                *(f"S16/authoring/draft-{number}/{name}" for number in (1, 2) for name in ("draft.json", "raw.zip"))}
    if set(found) != expected:
        return [f"stored: {sorted(found)}"]
    if found["S16/contract.json"].read_text() != contract or found["S16/repro/test/study/S16.js"].read_text() != "// yes\n":
        problems.append("the contract is not the accepted draft as it was written")
    first = read_json(found["S16/authoring/draft-1/draft.json"])
    if (first["answer"], first["run"], first["sessions"][0]["record"]) != ("no", 1, {"num_turns": 1}):
        problems.append(f"the refused draft: {first}")
    with zipfile.ZipFile(found["S16/authoring/draft-1/raw.zip"]) as bundled:
        if sorted(bundled.namelist()) != ["session-0.events.jsonl", "session-0.result.json"]:
            problems.append(f"raw.zip: {bundled.namelist()}")
    return problems


def merged_case(_: Path) -> list[str]:
    """What is merged for the runs loads, and it has the parts that DESIGN-2.md names."""
    problems = []
    for name in definitions.EIGHT:
        spec = definitions.load(name, "x")
        planned = [entry["induce"] for entry in spec["schedule"] if "induce" in entry]
        two = name in ("S17", "S18", "C6")
        if len(spec["plan"]["tasks"]) != 1 + two or len(planned) != (name not in ("S17", "S18")):
            problems.append(f"{name}: {len(spec['plan']['tasks'])} contract(s) and {len(planned)} change(s)")
        for node in spec["plan"]["tasks"]:
            problems += [f"{node['id']}: {problem}" for problem in
                         validate_contract({key: value for key, value in node.items() if key != "agent"}, node["id"])]
        declared = {path for node in spec["plan"]["tasks"] for path in node["inputs"]}
        if spec["kind"] == "outside" and planned[0]["file"] in declared:
            problems.append(f"{name}: the outside file is declared")
        if spec["kind"] == "comment" and not {line["file"] for line in planned[0]["lines"]} <= declared:
            problems.append(f"{name}: a file for the comment is not declared")
    for name in definitions.SESSIONS:
        spec = definitions.load_session(name, "x")
        ids = [node["id"] for node in spec["plan"]["tasks"]]
        if [node["dependencies"] for node in spec["plan"]["tasks"]] != [[], ids[:1], ids[1:2]] or len(spec["schedule"][1]["induce"]) != 3:
            problems.append(f"{name}: the order of its tasks or its broken results")
    return problems


CASES = {
    "contracts: the form, and which modules have to be declared": form_case,
    "contracts: what the checks do on the base": base_case,
    "contracts: the drafts on upstream's fixes": fixes_case,
    "contracts: the changes on upstream's fixes": changes_case,
    "contracts: what goes to CI and to the next session": bundle_case,
    "contracts: what is stored of the drafts": store_case,
    "contracts: what is merged for the runs": merged_case,
}
