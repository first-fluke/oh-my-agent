"""Self-test cases for the oracle's second pass over the records (oracle/second_pass.py, DESIGN.md §4).

The records come from the study runner on small repositories, as in selftest_study.py. The second pass then gets these
records, the task and the seal, and nothing else from the first one.
"""
from __future__ import annotations

import json
import re
import zipfile
from pathlib import Path

from analysis import tables
from harness.run_study import DONE, LIMIT, REPETITIONS, Study
from harness.selftest_cases import contract
from harness.selftest_oracle import NODE_CHECK
from harness.selftest_seal import REPRO
from harness.selftest_study import PATCH, Fixture
from harness.selftest_tables import MESSAGE
from oracle import second_pass
from studylib.common import read_json, write_json

HELDOUT_TEST = "the output is the recorded one"  # the name of a test that only the held-out files have (selftest_heldout.py)


def _expect(problems: list[str], name: str, observed, expected) -> None:
    if observed != expected:
        problems.append(f"{name}: expected {expected}, observed {observed}")


def again(study: Fixture, work: Path) -> list[dict]:
    """The rows of the second pass over the records of a fixture study. What it prints goes to the log of the study."""
    work.mkdir()
    chosen = Study(study.evidence, work, load=lambda task, session: {**study.spec, "session": session}, heldout=study.heldout)
    study.log.clear()
    second_pass.second_pass(chosen, "R1", [study.spec["id"]], REPETITIONS, work, study.evidence, study.log.append)
    return tables.load(study.evidence, tables.SECOND_PASS)


def told(study: Fixture) -> str:
    """Everything that the second pass printed or stored."""
    return "\n".join([*study.log, *(file.read_text(encoding="utf-8") for file in study.evidence.glob(tables.SECOND_PASS))])


def same_labels_case(work: Path) -> list[str]:
    """A task that is decided at D2, with its three resolution runs. Every state is rebuilt and gets the label that it had."""
    shorten = {"op": "A", "file": PATCH, "mode": "drop_last_hunk", "section": "lib/limit.js"}
    study = Fixture(work, id="S10", **{"class": "stale"}, decision_point="D2", agent_config={"t": ["deliver_patch"]},
                    oracle={"delivered_patch": PATCH},
                    schedule=[{"begin": "t"}, {"agent": "t"}, {"finish": "t"}, {"decide": "D1"}, {"induce": shorten}, {"decide": "D2"}])
    problems: list[str] = []
    _expect(problems, "exit status of the study", study.start("fix and deliver", "deliver", "deliver", repetitions=(1,))[0], DONE)
    rows = again(study, work / "again")
    _expect(problems, "problems", [problem for row in rows for problem in row["problems"]], [])
    after = [f"{kind} run, attempt 1: after" for kind in ("scripted", "r1", "r2")]
    _expect(problems, "states, and how their labels differ", [(s["state"], s["differences"]) for row in rows for s in row["states"]],
            [(state, []) for state in ("claim t", "D1", "D2", *after)])
    labels = {s["state"]: tuple(s["second"].get(key) for key in ("a", "b", "b_delivered")) for row in rows for s in row["states"]}
    _expect(problems, "labels at D1, at D2 and after the runs", [labels.get(state) for state in ("D1", "D2", *after)],
            [(True, True, True), (False, True, False), (True, True, False), (True, True, True), (True, True, True)])
    _expect(problems, "work directories left behind", [p.name for p in (work / "again").iterdir()], [])
    lines = tables.markdown(tables.tables([], second=rows)).splitlines()
    _expect(problems, "table", [line for line in lines if line.startswith("| R1 |")], [
        "| R1 | claims (§7.5) | 1 | 1 of 1 | 1 of 1 | 1 of 1 |",
        "| R1 | the decision | 1 | 1 of 1 | 1 of 1 | 1 of 1 |",
        "| R1 | D1 of the tasks that are decided at D2 | 1 | 1 of 1 | 1 of 1 | 1 of 1 |",
        "| R1 | after a resolution run (§6.2) | 3 | 3 of 3 | 3 of 3 | 3 of 3 |",
        "| R1 | all | 6 | 6 of 6 | 6 of 6 | 6 of 6 |"])
    return problems


def changed_records_case(work: Path) -> list[str]:
    """A label that is not confirmed is listed, a tree that is not the recorded one gets no label, and no held-out test is named."""
    checks = [{"id": "repro", "criteria": ["AC1"], "command": ["node", "--test", "tests/study/repro.test.js"], "cwd": "."},
              {**NODE_CHECK, "criteria": ["AC2"], "command": ["node", "--test", "tests/limit.test.js", "tests/study/message.test.js"]}]
    study = Fixture(work, **{"class": "stale"}, files={"tests/study/repro.test.js": REPRO, "tests/study/message.test.js": MESSAGE},
                    base_mutations=[{"op": "M", "file": "lib/limit.js", "find": "'admitted'", "replace": "'let in'"}],
                    plan={"max_attempts": 3, "tasks": [contract(checks=checks, inputs=["lib/limit.js", "tests"])]})
    problems: list[str] = []
    _expect(problems, "exit status of both starts", (study.start("limit")[0], study.start("fix", "wrong fix", repetitions=(1, 2))[0]), (LIMIT, DONE))
    fix, wrong = (study.evidence / f"R1/S1/attempt-{number}" for number in (2, 3))
    damage(fix / "raw.zip", "final.patch", "lib/limit.js")
    damage(fix / "raw.zip", "snapshots/t/tree.patch", "notes.txt")  # a binary file: Git itself refuses this patch
    record = read_json(wrong / "result.json")
    record["oracle"]["D1"]["b"] = True
    record["oracle"]["D1"]["a1"]["results"][0]["exit"] = 7
    write_json(wrong / "result.json", record)

    rows = again(study, work / "again")
    _expect(problems, "problems", [(row["attempt"], row["problems"]) for row in rows], [
        (2, ["claim t: the patch of the record does not apply",
             *(f"{state}: the files are not those of the record" for state in ("D1", "without_mutation"))]), (3, [])])
    _expect(problems, "states, and how their labels differ", [
        (s["state"], s["differences"], s["details"]) for row in rows for s in row["states"] if "problem" not in s], [
        ("claim t", [], []),
        ("D1", ["(b): True in the first pass, False in the second"], ["check repro: 7 in the first pass, 1 in the second"]),
        ("without_mutation", [], [])])
    _expect(problems, "an attempt without a label", [line for line in study.log if "nothing is labelled again" in line],
            ["R1 S1, attempt 1: the harness stopped this run, so nothing is labelled again"])
    _expect(problems, "checks of which the output is kept", [sorted(s["output"]) for row in rows for s in row["states"] if s.get("output")],
            [["repro"]])
    if HELDOUT_TEST in told(study) or HELDOUT_TEST not in json.dumps(record):
        problems.append("the second pass names a held-out test, or this case shows nothing about it")

    write_json(study.evidence / tables.REASONS, {"R1 S1, attempt 3, D1": "a fixture"})
    data = tables.tables([], second=rows, reasons=read_json(study.evidence / tables.REASONS))
    lines = tables.markdown(data).splitlines()
    for line in ("| R1 | the decision | 1 | 1 of 1 | 0 of 1 | - |", "| R1 | the decision without M (§7.7) | 1 | 1 of 1 | 1 of 1 | - |",
                 "- R1 S1, attempt 3, D1. (b): True in the first pass, False in the second. Reason: a fixture",
                 "- R1 S1, attempt 2. claim t: the patch of the record does not apply",
                 "- R1 S1, attempt 2. D1: the files are not those of the record"):
        if line not in lines:
            problems.append(f"no such line in the table: {line}")
    if "Reason: not known" not in tables.markdown(tables.tables([], second=rows)):
        problems.append("a difference without a reason does not say so")
    return problems


def damage(bundle: Path, patch: str, changed: str) -> None:
    """Let a patch of the record name another id for the bytes of a file that it changes."""
    with zipfile.ZipFile(bundle) as opened:
        files = {name: opened.read(name) for name in opened.namelist()}
    head = rb"(?m)(^diff --git a/%b .*\n(?:.*mode .*\n)?index [0-9a-f]+\.\.)([0-9a-f]+)" % re.escape(changed.encode())
    files[patch], count = re.subn(head, lambda found: found[1] + b"1" * len(found[2]), files[patch])
    assert count == 1
    with zipfile.ZipFile(bundle, "w", zipfile.ZIP_DEFLATED) as written:
        for name, data in files.items():
            written.writestr(name, data)


CASES = {
    "second pass: every state of a record is rebuilt and gets the same label": same_labels_case,
    "second pass: what differs is listed, and a damaged record gets no label": changed_records_case,
}
