"""Self-test cases for the selection of round two (DESIGN-2.md, section 9 and Amendment 1).

They use small repositories of their own. No network, no OMA, no real task.
"""
from __future__ import annotations

import contextlib
import io
import json
from pathlib import Path

from harness.selftest_oracle import NODE_FILES, commit, repository
from round2 import merged, selection
from studylib.common import git, write_json, write_text
from tasks.select.heldout_files import heldout_files

# As in pool.json. `node tools/install.js` stands for `npm install`.
REPO = {"slot": "RD", "package": "fixture", "language": "javascript", "source": ["lib/"], "tests": ["tests/"],
        "expected_output": ["recorded/"], "install": [["node", "tools/install.js"]],
        "heldout_argv": ["node", "--test", "{files}"]}


def lib(limit: str = "count <= limit", text: str = "'no'", extra: str = "") -> str:
    return (f"import {{ word }} from './word.js';\nexport const allow = (count, limit) => {limit};\n\n\n\n\n"
            f"export const message = () => {text};\n\n\n\n\nexport const last = () => word;\n{extra}")


def test(name: str, *lines: str) -> str:
    return ("import assert from 'node:assert/strict';\nimport { test } from 'node:test';\n"
            "import { allow, last, message } from '../lib/limit.js';\n" +
            "".join(f"test('{name} {number}', () => {line});\n" for number, line in enumerate(lines)))


BASE = {**NODE_FILES, "lib/limit.js": lib(), "lib/word.js": "export const word = 'word';\n", "CHANGES.md": "# Changes\n",
        "recorded/message.txt": "no\n"}
STRICT = {"lib/limit.js": lib("count < limit"), "tests/strict.test.js": test("strict", "assert.equal(allow(3, 3), false)"),
          "CHANGES.md": "# Changes\n\n- strict\n"}
YES = {"lib/limit.js": lib(text="'yes'"), "tests/yes.test.js": test("yes", "assert.equal(message(), 'yes')"),
       "recorded/message.txt": "yes\n", "CHANGES.md": "# Changes\n\n- yes\n"}
END = {"lib/limit.js": lib(extra="export const end = 'end';\n"), "CHANGES.md": "# Changes\n\n- end\n",
       "tests/end.test.js": "import { end } from '../lib/limit.js';\nif (end !== 'end') process.exit(1);\n"}
# The same lines as in STRICT, so the two do not merge.
LOOSE = {"lib/limit.js": lib("count <= limit + 1"), "tests/loose.test.js": test("loose", "assert.equal(allow(4, 3), true)")}
OTHER = {"lib/word.js": "export const word = 'other';\n", "tests/other.test.js": test("other", "assert.equal(last(), 'other')")}
# It merges after OTHER, and then the test of OTHER fails.
SHOUT = {"lib/limit.js": lib().replace("() => word;", "() => word.toUpperCase();"),
         "tests/shout.test.js": test("shout", "assert.equal(last(), last().toUpperCase())")}


def upstream(root: Path, *fixes: dict, base: dict = BASE) -> tuple[str, list[str]]:
    """An upstream whose fixes all start from the same base, each on a branch of its own."""
    base = repository(root, base)
    git(root, "branch", "base")
    found = []
    for number, files in enumerate(fixes):
        git(root, "checkout", "-q", "-b", f"fix-{number}", base)
        for name, content in files.items():
            write_text(root / name, content)
        found.append(commit(root, f"fix: number {number}"))
    return base, found


def candidate(base: str, fix: str, number: int = 0) -> dict:
    return {"slot": "RD", "repo": "", "sha": fix, "base": base, "subject": f"fix: number {number}",
            "date": f"2026-01-0{number + 1}T00:00:00+00:00", "source_files": ["lib/limit.js"], "test_files": []}


def merge_case(work: Path) -> list[str]:
    """Source files, tests and recorded output are merged. The changelog stays out, so it cannot be a conflict."""
    base, (strict, yes, end, loose) = upstream(work / "upstream", STRICT, YES, END, LOOSE)
    repo, problems = work / "fixes", []
    merged.fetch_all(str(work / "upstream"), base, [strict, yes, end, loose], repo)
    after = merged.states(repo, base, [strict, yes, end], REPO)
    if after != merged.states(repo, base, [strict, yes, end], REPO):
        problems.append("a second merge gives other commits")
    last = git(repo, "show", f"{after[2]}:lib/limit.js")["stdout"]
    if last != lib("count < limit", "'yes'", "export const end = 'end';\n"):
        problems.append(f"merged: {last}")
    if git(repo, "show", f"{after[2]}:CHANGES.md")["stdout"] != BASE["CHANGES.md"]:
        problems.append("the changelog was merged")
    heldout = heldout_files(repo, after[0], after[1], REPO)
    if sorted(heldout["files"]) != ["recorded/message.txt", "tests/yes.test.js"] or heldout["tests"] != ["tests/yes.test.js"]:
        problems.append(f"held-out files of the second fix: {sorted(heldout['files'])}")
    if merged.states(repo, base, [strict, loose], REPO) is not None:
        problems.append("a conflict was merged")
    if merged.states(repo, base, [strict, strict], REPO) is not None:
        problems.append("a fix that changes nothing any more was merged")
    return problems


def together_case(work: Path) -> list[str]:
    """Three fixes go together only if each one's tests fail before it, pass after it, and still pass after the later ones."""
    base, fixes = upstream(work / "upstream", STRICT, YES, END, LOOSE, OTHER, SHOUT)
    strict, yes, end, loose, other, shout = (candidate(base, fix, number) for number, fix in enumerate(fixes))
    repo, problems = {**REPO, "repo": str(work / "upstream")}, []
    for name, three, expected in (("three that go together", [strict, yes, end], True),
                                  ("a conflict", [strict, yes, loose], False),
                                  ("two that go together and a third", [strict, other, end], True),
                                  ("a later fix breaks an earlier test", [strict, other, shout], False)):
        found = selection.go_together(repo, three, work / name.replace(" ", "-"))
        if bool(found) != expected:
            problems.append(f"{name}: {'yes' if found else 'no'}")
        if found and (found["base"], found["fixes"], len(found["trees"])) != (base, [c["sha"] for c in three], 3):
            problems.append(f"{name}: {found}")
    # Its tests pass before its source files are added.
    late = {"lib/word.js": "export const word = 'late';\n", "tests/late.test.js": STRICT["tests/strict.test.js"]}
    base, fixes = upstream(work / "second", STRICT, late, END)
    three = [candidate(base, fix, number) for number, fix in enumerate(fixes)]
    if selection.go_together({**REPO, "repo": str(work / "second")}, three, work / "late"):
        problems.append("a fix whose tests pass before it was taken")
    return problems


def list_case(work: Path) -> list[str]:
    """Used commits count among the newest that fit. A commit that renames a test file cannot be confirmed."""
    repository(work, BASE)
    fixes = []
    for number in range(4):
        write_text(work / "lib/word.js", f"export const word = '{number}';\n")
        write_text(work / f"tests/{number}.test.js", "\n")
        if number == 2:
            git(work, "mv", "tests/1.test.js", "tests/renamed.test.js")
        fixes.append(commit(work, f"fix: number {number}"))
    write_text(work / "lib/word.js", "export const word = 'no fix';\n")
    write_text(work / "tests/5.test.js", "\n")
    commit(work, "feat: another word")
    newest, selection.NEWEST = selection.NEWEST, 3
    try:
        found, line = selection.candidates_of(work, {**REPO, "repo": "x"}, "2099-01-01", {fixes[3]})
    finally:
        selection.NEWEST = newest
    expected = "RD: 3 commits fit, 1 used in round one, 1 renamed or deleted a test file, 1 candidates"
    problems = [] if line == expected else [line]
    if [c["sha"] for c in found] != [fixes[1]] or found[0]["base"] != fixes[0]:
        problems.append(f"candidates: {[c['subject'] for c in found]}")
    return problems


def loads_case(_work: Path) -> list[str]:
    """What counts as another module of the project that a source file loads."""
    there = {"src/pkg/__init__.py", "src/pkg/a.py", "src/pkg/b.py", "src/pkg/c.py", "src/pkg/sub/__init__.py",
             "src/pkg/sub/d.py", "lib/a.js", "lib/b.js", "lib/sub/index.js", "index.js", "package.json"}.__contains__
    problems = []
    for text, expected in (
        ("import os\nfrom collections.abc import Iterable\nfrom . import nothing\n", set()),
        ("from .b import x\nfrom . import c\n", {"src/pkg/b.py", "src/pkg/c.py"}),
        ("import pkg.sub.d\nfrom pkg.sub import d as e\n", {"src/pkg/sub/d.py", "src/pkg/sub/__init__.py"}),
        ("if TYPE_CHECKING:\n    from .b import x\nelse:\n    from .c import y\n", {"src/pkg/c.py"}),
        ("def f():\n    from .sub.d import x\n", {"src/pkg/sub/d.py"}),
        ("from .a import own\n", set()),
    ):
        found = selection.python_loads(text, "src/pkg/a.py", "src/pkg/", there)
        if found != expected:
            problems.append(f"{text!r}: {sorted(found)}")
    for text, expected in (
        ("const fs = require('fs')\nconst { version } = require('../package.json')\n", set()),
        ("a = require('./b')\nb = require(\"./sub\")\nown = require('./a.js')\n", {"lib/b.js", "lib/sub/index.js"}),
        ("import x from './b.js';\nimport './sub/index.js';\nexport { y } from '..';\n",
         {"lib/b.js", "lib/sub/index.js", "index.js"}),
    ):
        found = selection.javascript_loads(text, "lib/a.js", there)
        if found != expected:
            problems.append(f"{text!r}: {sorted(found)}")
    for text, expected in (("def f():\n    pass\n", True),
                           ("def _f():\n    pass\nclass A:\n    def g(self):\n        pass\n", False)):
        if selection.public_function(text) != expected:
            problems.append(f"public function in {text!r}")
    return problems


def assignment_case(work: Path) -> list[str]:
    """The sessions choose first, then the tasks in their order. A dropped commit moves nothing else."""
    pool = {"repos": [{"slot": slot, "repo": slot} for slot in ("RA", "RB", "RC", "RD")]}

    def commits(slot: str, number: int) -> list[dict]:
        return [{"slot": slot, "repo": slot, "sha": f"{slot}{n}", "base": f"base-{slot}{n}", "subject": f"fix {slot}{n}",
                 "test_files": []} for n in range(1, number + 1)]

    refused = {"RD3"}  # as the oldest of three, it does not go with the two after it

    def together(repo: dict, free: list[dict], _clone, _work) -> dict | None:
        three = next((free[i:i + 3][::-1] for i in range(len(free) - 2) if free[i + 2]["sha"] not in refused), None)
        return three and {"commits": three, "sealed": {"base": three[0]["base"], "fixes": [c["sha"] for c in three],
                                                       "heldout_tests": [[], [], []], "trees": ["", "", ""]}}

    def fitting(task: str, commit_: dict, _clone, _repo) -> bool:
        return (task, commit_["sha"]) not in {("S14", "RD1")}

    def new(**sizes) -> selection.Assignment:
        return selection.Assignment(pool, {slot: commits(slot, sizes[slot]) for slot in ("RA", "RB", "RC", "RD")}, work, work,
                                    together=together, fitting=fitting)

    def holds(assignment) -> dict:
        return {task: commit_["sha"] for task, commit_ in assignment.held.items()}

    problems = []
    usual = new(RA=4, RB=8, RC=1, RD=8)
    usual.all("RB")
    expected = {"S18": "RD4", "Q1T2": "RD3", "Q1T3": "RD2", "C6": "RB3", "Q2T2": "RB2", "Q2T3": "RB1", "S13": "RB4", "S14": "RD5",
                "S15": "RA1", "S16": "RC1", "S17": "RA2", "C5": "RD1"}
    if holds(usual) != expected:
        problems.append(f"assigned {holds(usual)}")
    write_json(work / "lot.json", {"pulse": {"uri": "u", "outputValue": "E0"}})
    printed = io.StringIO()
    with contextlib.redirect_stdout(printed):
        selection.write_manifests(usual, "2026-12-27", work / "lot.json", work / "out")
    public = (work / "out" / "manifest.public.json").read_text(encoding="utf-8")
    if any(f'"{sha}"' in public for sha in expected.values()) or json.loads(public)["lot"]["q2_drawn"] != "RB":
        problems.append("the public manifest names a fix or another lot")

    def again() -> selection.Assignment:
        assignment = new(RA=4, RB=8, RC=1, RD=8)
        selection.restore(assignment, work / "out" / "manifest.sealed.json", work / "out" / "manifest.sealed.sha256")
        return assignment

    if holds(again()) != expected:
        problems.append("the manifest does not give the assignment back")
    for task, moved in (("S15", {"S15": "RA3"}), ("S14", {"S14": "RD6"}),
                        # Without RD3: RD2, RD4 and RD6 are the first three that are free. RD5 stays with S14, RD1 with C5.
                        ("Q1T2", {"S18": "RD6", "Q1T2": "RD4", "Q1T3": "RD2"})):
        assignment = again()
        assignment.replace(task, "RB")
        if holds(assignment) != {**expected, **moved}:
            problems.append(f"after dropping {task}: {holds(assignment)}")
    few = new(RA=6, RB=3, RC=0, RD=8)
    refused.add("RB3")
    few.all("RB")
    # No three commits hold in humanize, and node-semver has none.
    expected = {"S17": "RA3", "C6": "RB2", "S16": "RD1", "C5": "RD6"}
    if few.sessions["Q2"]["slot"] != "RA" or not expected.items() <= holds(few).items():
        problems.append(f"with too few commits: {holds(few)}")
    # S13 has RB1 and gets RB3 first. After that humanize has none left, and packaging gives its newest free one.
    for moved in ("RB3", "RA5"):
        few.replace("S13", "RB")
        if holds(few)["S13"] != moved:
            problems.append(f"S13 moved to {holds(few)['S13']} and not to {moved}")
    return problems


def lot_case(work: Path) -> list[str]:
    problems = []
    for value, project in (("0A", "RA"), ("7F", "RA"), ("8a", "RB"), ("E1", "RB")):
        write_json(work / "lot.json", {"pulse": {"outputValue": value}})
        if selection.drawn_project(work / "lot.json") != project:
            problems.append(f"{value} gives {selection.drawn_project(work / 'lot.json')}")
    if selection.session_projects("RB") != {"Q1": ["RD", "RA"], "Q2": ["RB", "RA"]}:
        problems.append(f"projects {selection.session_projects('RB')}")
    return problems


CASES = {
    "selection: the lot gives the project of the second session": lot_case,
    "selection: used commits count, a renamed test file cannot be confirmed": list_case,
    "selection: which modules a source file loads": loads_case,
    "selection: fixes are merged without what does not matter": merge_case,
    "selection: three fixes go together only if all their tests agree": together_case,
    "selection: the sessions choose first, and a dropped commit moves nothing else": assignment_case,
}
