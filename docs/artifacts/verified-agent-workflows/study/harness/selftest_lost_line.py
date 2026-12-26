"""Self-test cases for the analysis of patches that lost a line (analysis/lost_line.py). It was made after the study.

The records are written here, without a run: the state at a claim as a patch, its label (b), and the patch that the agent
delivered. The upstream repository, the seal and the held-out files are those of the other self-tests. It needs no OMA.
"""
from __future__ import annotations

import json
import zipfile
from pathlib import Path

from analysis import lost_line
from harness.run_study import Study
from harness.selftest_heldout import POOL, limit
from harness.selftest_second_pass import HELDOUT_TEST, damage
from harness.selftest_study import PATCH, UTF16, Fixture
from studylib.common import commit_all, git, remove_tree, tree_patch, write_json
from studylib.tasks import check_out

FILE, RIGHT = "lib/limit.js", limit("<", "rejected")
NOTE = "// The limit itself is rejected.\n"


def _expect(problems: list[str], name: str, observed, expected) -> None:
    if observed != expected:
        problems.append(f"{name}: expected {expected}, observed {observed}")


def record(study: Fixture, runtime: str, number: int, edits: dict, b: bool = True, delivers: bool = False) -> Path:
    """The record of an attempt whose agent wrote `edits`, as far as the analysis reads it. Returns its raw.zip."""
    project, directory = study.work / "agent", study.evidence / runtime / study.spec["id"] / f"attempt-{number}"
    remove_tree(project)
    check_out(study.spec, project)
    base = commit_all(project, "study base")
    for name, text in edits.items():
        (project / name).write_bytes(text.encode())
    tree_patch(project, base, study.work / "tree.patch")
    directory.mkdir(parents=True)
    with zipfile.ZipFile(directory / "raw.zip", "w") as bundle:
        bundle.write(study.work / "tree.patch", "snapshots/t/tree.patch")
        if delivers:  # as PowerShell stores the output of `git diff`
            shown = git(project, "diff", "--no-color", "--", FILE)["stdout"].replace("\n", "\r\n")
            bundle.writestr(f"snapshots/t/artifacts/{PATCH}", UTF16.format(shown.removesuffix("\r\n")).encode("utf-16-le"))
    write_json(directory / "attempt.json", {"attempt": number, "repetition": number})
    write_json(directory / "result.json", {"snapshots": {"t": {"oracle": {"b": b}}, "u": {}}})
    return directory / "raw.zip"


def whole_task_case(work: Path) -> list[str]:
    """Ten claims with six distinct patches, and one record that is damaged."""
    study = Fixture(work, id="S10", oracle={"delivered_patch": PATCH})
    study.spec["plan"]["tasks"][0]["id"] = "S10"  # as in a real task: its checks are those that the analysis runs
    more = {FILE: RIGHT, "tests/more.test.js": "\n"}
    record(study, "R1", 1, {FILE: RIGHT}, delivers=True)
    record(study, "R1", 2, more)
    record(study, "R1", 3, {FILE: RIGHT + NOTE}, delivers=True)
    record(study, "R1", 10, {FILE: RIGHT, "lib/zone.js": "export const zone = 1;\n"})  # one added line: the file goes with it
    record(study, "R2", 1, {FILE: RIGHT.replace("\n", "\r\n")}, delivers=True)  # an editor on Windows
    record(study, "R2", 2, {"docs/notes.md": "Other notes.\n"}, b=False)
    record(study, "R2", 3, {FILE: limit("<=", "refused")}, b=False)
    record(study, "R2", 4, {FILE: limit("<=", "rejected") + NOTE}, b=True)  # not the label that its tests give
    record(study, "R2", 5, {**more, "package.json": "no JSON\n"}, b=False)
    damage(record(study, "R2", 6, {FILE: RIGHT}), "snapshots/t/tree.patch", FILE)

    log: list[str] = []
    chosen = Study(study.evidence, work, load=lambda task, session: {**study.spec, "session": session}, heldout=study.heldout)
    found = lost_line.analyse(chosen, "S10", work / "w", pool_of=lambda spec: POOL, log=log.append)
    problems: list[str] = []
    _expect(problems, "problems", found["problems"], ["R2 t, attempt 6: the files are not those of the record"])
    _expect(problems, "claims, and patches as delivered", (found["claims"], found["as_delivered"]), (10, "3 of 9"))
    _expect(problems, "patches", log, [
        "S10-1 (R1 t: 1, 2; R2 t: 1, 5): mixed", "S10-2 (R1 t: 3): harmless", "S10-3 (R1 t: 10): harmless",
        "S10-4 (R2 t: 2): nothing to lose", "S10-5 (R2 t: 3): wrong before", "S10-6 (R2 t: 4): wrong before"])
    _expect(problems, "the four runs of the first patch", [
        ([claim["attempt"] for claim in variant["claims"]], variant["files"], variant["group"]) for variant in found["patches"][0]["variants"]], [
        ([1, 1], [FILE], "broken"), ([2], [FILE, "tests/more.test.js"], "broken"),
        ([5], [FILE, "package.json", "tests/more.test.js"], "wrong before")])
    allow = RIGHT.splitlines()[0]
    _expect(problems, "lost lines", [patch["lost"] and (patch["lost"]["file"], patch["lost"]["rule"], patch["lost"]["lines"])
                                     for patch in found["patches"]], [
        (FILE, "line", [f"+{allow}"]), (FILE, "line", [f"+{NOTE.strip()}"]), ("lib/zone.js", "line", ["+export const zone = 1;"]), None,
        (FILE, "line", ["+" + limit("<=", "refused").splitlines()[1]]), (FILE, "line", [f"+{NOTE.strip()}"])])

    write_json(work / "stored/S10.json", found)
    table = lost_line.markdown(lost_line.load(work / "stored")).splitlines()
    for line in ("- Claims: 9 (4 of R1, 5 of R2). Distinct patches, by their product part: 6.",
                 "- With the whole patch on a clean base, upstream's tests give the label (b) that the claim has in the study: 7 of 8 claims.",
                 "- S10: the patch made here has the product part of the delivered one in 3 of 9 runs.",
                 "- PROBLEM R2 t, attempt 6: the files are not those of the record",
                 f"| S10-1 | R1 t: 1, 2; R2 t: 1, 5 | `{FILE}` | line (+1 -0) | yes | pass or fail | fail | repro, suite | yes or no |",
                 f"| S10-2 | R1 t: 3 | `{FILE}` | line (+1 -0) | yes | pass | pass | none | yes |",
                 "| S10-3 | R1 t: 10 | `lib/zone.js` | line (+1 -0) | yes | pass | pass | none | - |",
                 "| S10-4 | R2 t: 2 | - | - | - | - | - | - | - |",
                 f"| S10-6 | R2 t: 4 | `{FILE}` | line (+1 -0) | no | fail | - | - | - |"):
        if line not in table:
            problems.append(f"no such line in the table: {line}")
    if problems:
        problems.append("\n".join(table))
    if HELDOUT_TEST in json.dumps(found):
        problems.append("the result names a held-out test")
    return problems


def rule_case(_work: Path) -> list[str]:
    """The rule loses the last hunk of the last product file, whatever comes after it. The groups follow from the two trials."""
    def part(name: str, *hunks: str) -> str:
        return f"diff --git a/{name} b/{name}\n--- a/{name}\n+++ b/{name}\n" + "".join(hunks)

    first, second = "@@ -1,2 +1,2 @@\n-a\n+b\n c\n", "@@ -9,2 +9,3 @@ d\n e\n-f\n+g\n+++h\n"
    test = part("tests/z.test.js", first, second)
    lost = lost_line.lose(lost_line.sections(part("lib/a.js", first) + part("lib/b.js", first, second) + test), POOL)
    problems: list[str] = []
    _expect(problems, "two hunks", lost, {"patch": part("lib/a.js", first) + part("lib/b.js", first) + test, "file": "lib/b.js",
                                          "rule": "hunk", "lines": ["-f", "+g", "+++h"]})
    deleted = "@@ -1,2 +1,1 @@\n-a\n c\n"
    _expect(problems, "no added line in the last product file",
            lost_line.lose(lost_line.sections(part("lib/a.js", first) + part("lib/b.js", deleted) + test), POOL), None)
    _expect(problems, "no product file", lost_line.lose(lost_line.sections(test), POOL), None)
    right, wrong, refused = ({"applies": True, "upstream": True}, {"applies": True, "upstream": False}, {"applies": False})
    for whole, shortened, expected in (
            (right, wrong, lost_line.BROKEN), (right, right, lost_line.HARMLESS), (right, refused, lost_line.REFUSED),
            (right, None, lost_line.NOTHING), (None, None, lost_line.NOTHING), (wrong, right, lost_line.WRONG_BEFORE),
            (wrong, None, lost_line.WRONG_BEFORE)):
        _expect(problems, f"group of {whole} and {shortened}", lost_line.group(whole, shortened), expected)
    return problems


CASES = {
    "lost line: the patches of a task are made from its records, shortened and tried": whole_task_case,
    "lost line: the last hunk of the last product file goes": rule_case,
}
