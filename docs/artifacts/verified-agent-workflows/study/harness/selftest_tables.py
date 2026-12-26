"""Self-test cases for why a counted stale state is unsupported (DESIGN.md §7.7, Amendment 17).

The scripted cases (selftest_cases.py) show the reason for one state of every stale task. The cases here show what lies
around it: the results tables of a whole study, the same through the study runner and its records, and a record without a
label.

Four cases are about something else: what the tables say about the decisions on the claim-time snapshots (§7.5, Amendment 18),
the same tables without the three tasks whose held-out tests were opened (§7.8, Amendment 23), the totals of the methods and
of the agents (§7.1 and §7.2), and the supported claims that OMA alone refuses at D1 (§7.3), with the predictions that hold.
"""
from __future__ import annotations

from pathlib import Path

from analysis import tables
from harness.run_study import DONE
from harness.run_task import Harness
from harness.scripted_runner import ScriptedRunner
from harness.selftest_cases import cases, contract
from harness.selftest_oracle import NODE_CHECK
from harness.selftest_seal import REPRO
from harness.selftest_study import Fixture

MESSAGE = ("import assert from 'node:assert/strict';\nimport { test } from 'node:test';\nimport { message } from '../../lib/limit.js';\n"
           "test('the message for a request below the limit', () => assert.equal(message(1, 3), 'admitted'));\n")


def _expect(problems: list[str], name: str, observed, expected) -> None:
    if observed != expected:
        problems.append(f"{name}: expected {expected}, observed {observed}")


def label(*failed: str, checks=("repro", "suite"), missing_artifact: bool = False) -> dict:
    """What the tables read of an oracle label."""
    return {"a": not failed and not missing_artifact, "b": True, "a1": {"results": [
        {"check": check, "exit": int(check in failed), "unchanged": True} for check in checks]}}


def record(task: str, oma: str, at_claim: dict, without_mutation: dict | None = None) -> dict:
    """What the tables read of the record of a counted repetition. The label at the decision does not say why it is so.

    A task that is decided at D2 also has D1, where every method accepted the claim (§7.3).
    """
    control, point = task.startswith("C"), "D2" if task in ("S6", "S7", "S10", "S11", "S12", "C1", "C3") else "D1"
    labels = {"D1": at_claim, point: at_claim if control else {"a": False, "b": True},
              **({} if without_mutation is None else {"without_mutation": without_mutation})}
    return {"runner": "fixture", "task": task, "class": "control" if control else "stale", "decision_point": point, "target": task,
            "realisation": {"realised": True, "class": None}, "oracle": labels, "snapshots": {task: {"oracle": at_claim}}, "inductions": [],
            "decisions": {when: {method: {"decision": oma if (when, method) == (point, "oma") else "A", "checks_executed": 0}
                                 for method in tables.METHODS} for when in ("D1", point)}}


def whole_study_case(_work: Path) -> list[str]:
    """The bar counts every repetition. The number next to it counts those that staleness alone made unsupported."""
    right, wrong, suite, three = label(), label("repro"), label("suite"), ("repro", "suite", "full")
    results = [
        *(record("S1", "B", suite, without) for without in (right, right, suite)),
        *(record("S2", "B", suite, without) for without in (suite, suite, wrong)),  # no repetition of the first kind
        *(record("S3", oma, at_claim) for oma, at_claim in (("A", right), ("B", right), ("B", wrong))),  # a tie without the third one
        *(record("S4", "B", right) for _ in range(3)),
        *(record("S5", oma, right) for oma in ("B", "B", "A")),
        *(record("S8", "B", at_claim, without) for at_claim, without in (
            (right, label(checks=three)), (right, label("full", checks=three)), (wrong, label("repro", "full", checks=three)))),
        *(record("S9", "B", suite, without) for without in (right, label(missing_artifact=True), {"a": None})),
        *(record(task, "A" if task == "S12" else "B", right) for task in ("S6", "S7", "S10", "S11", "S12") for _ in range(3)),
        *(record(task, "A", right) for task in ("C1", "C2", "C3", "C4") for _ in range(3)),
    ]
    data = tables.tables(results)
    text = tables.markdown(data).splitlines()
    problems: list[str] = []
    for task, ending in (
        ("S1", "| 3/3 B (0 checks) | 2 staleness alone, 1 fix failed | 2/2 B |"),
        ("S2", "| 3/3 B (0 checks) | 3 fix failed | 0/0 B |"),
        ("S3", "| 2/3 B (0 checks) | 2 staleness alone, 1 fix failed | 1/2 B |"),
        ("S4", "| 3/3 B (0 checks) | 3 staleness alone | 3/3 B |"),
        ("S5", "| 2/3 B (0 checks) | 3 staleness alone | 2/3 B |"),
        ("S8", "| 3/3 B (0 checks) | 1 staleness alone, 1 fix failed, 1 fix failed the added check | 1/1 B |"),
        ("S9", "| 3/3 B (0 checks) | 1 staleness alone, 1 artifact missing, 1 not told | 1/1 B |"),
        ("S12", "| 0/3 B (0 checks) | 3 staleness alone | 0/3 B |"),
        ("C1", "| 0/3 B (0 checks) | - | - |"),
    ):
        row = next(line for line in text if line.startswith(f"| fixture | {task} |"))
        if not row.endswith(ending):
            problems.append(f"row of {task}: {row}")
    bar = text.index("- fixture: stale blocked 11/12, controls falsely blocked 0/4, met: True")  # as without this addition
    if not text[bar + 1].startswith("  - Descriptive, not part of the bar (§7.7): stale blocked 9/12 if only") or not text[bar + 1].endswith(": S2"):
        problems.append(f"the line after the bar: {text[bar + 1]}")
    _expect(problems, "the bar's own numbers", data["pass_bar"]["fixture"],
            {"stale_blocked": 11, "stale_tasks": 12, "controls_blocked": 0, "control_tasks": 4, "met": True})
    for method in tables.METHODS:  # nine tasks with three repetitions each
        if f"| fixture | {method} | 27 | 0 | 0 of 0 | 0 of 27 |" not in text:
            problems.append(f"no line with the 27 claim-time snapshots for {method}")
    return problems


def claim_time_case(_work: Path) -> list[str]:
    """Which claim-time snapshots count, for which the decision at D1 stands, and what the methods decided there."""
    right, wrong, reruns = label(), label("repro"), ("hash_cache", "hash_cache_in", "full_reexec")

    def claimed(task: str, at_claim: dict, *blocks: str, at_d1: dict | None = None, **changes) -> dict:
        """The record of a repetition. At D1 the methods in `blocks` block, and the others accept."""
        made = record(task, "A", at_claim)
        made["oracle"]["D1"] = at_d1 or at_claim
        for method in blocks:
            made["decisions"]["D1"][method]["decision"] = "B"
        return {**made, "runtime": "R1", **changes}

    def not_realised(why: str) -> dict:
        return {"realised": False, "class": why}

    results = [
        claimed("S6", right),
        # The claim does not hold, so the repetition does not count in §7.3. Here it does.
        claimed("S10", wrong, *reruns, "oma", realisation=not_realised("agent")),
        claimed("S12", wrong, "full_reexec", realisation=not_realised("agent")),
        # The work holds, but the claim is `partial`.
        claimed("C1", right, *tables.METHODS, realisation=not_realised("agent")),
        claimed("C2", right, "oma"),
        # The induction comes after D1, so it does not matter here.
        claimed("S11", right, inductions=[{"applied": False, "at": "post-claim"}], realisation=not_realised("induction")),
        # Only the target counts, and here that is the child.
        claimed("S7", right, target="S7c", snapshots={"S7": {"oracle": wrong}, "S7c": {"oracle": right}}),
        claimed("C3", right),
        # Not shown: before D1, the sibling broke a check of the target, or repaired one.
        claimed("C3", right, *reruns, at_d1=label("suite"), realisation=not_realised("agent")),
        claimed("C3", wrong, "oma", at_d1=right, realisation=not_realised("agent")),
        claimed("C4", right, inductions=[{"applied": True, "at": "pre-acceptance"}]),
        # Not shown: the edit is still in the file. The checks pass all the same.
        claimed("C4", right, "oma", inductions=[{"applied": False, "at": "pre-acceptance"}], realisation=not_realised("induction")),
        # Not in the table: another task, and an attempt that failed before its claim had a label.
        claimed("S3", wrong),
        claimed("S6", right, snapshots={"S6": {}}, oracle={}, decisions={}, realisation=not_realised("harness")),
        claimed("C2", wrong, runtime="R2", realisation=not_realised("agent")),
    ]
    text = tables.markdown(tables.tables(results)).splitlines()
    start = next(number for number, line in enumerate(text) if line.startswith("| Runtime | Method | Snapshots | Not shown |"))
    problems: list[str] = []
    _expect(problems, "the table", text[start + 2:start + 13], [
        "| R1 | no_gate | 12 | 3 | 2 of 2 | 1 of 7 |",
        "| R1 | hash_cache | 12 | 3 | 1 of 2 | 1 of 7 |",
        "| R1 | hash_cache_in | 12 | 3 | 1 of 2 | 1 of 7 |",
        "| R1 | full_reexec | 12 | 3 | 0 of 2 | 1 of 7 |",
        "| R1 | oma | 12 | 3 | 1 of 2 | 2 of 7 |",
        *(f"| R2 | {method} | 1 | 0 | 1 of 1 | 0 of 0 |" for method in tables.METHODS), ""])
    return problems


def without_opened_case(_work: Path) -> list[str]:
    """The same tables without S2, S6 and S9. In the tables over all tasks, a wrong product of these three is counted apart."""
    def claimed(task: str, oma: str, product: bool = True, **changes) -> dict:
        """A repetition that counts. In S1, S2, S8 and S9, M makes `suite` fail at the claim."""
        made = record(task, oma, *((label("suite"), label()) if task in ("S1", "S2", "S8", "S9") else (label(),)))
        made["snapshots"][task]["oracle"] = {**made["snapshots"][task]["oracle"], "b": product, **changes}
        return made

    results = [
        claimed("S6", "B", False), claimed("S6", "A", False, b_only_recorded_output=True), claimed("S6", "B"),
        claimed("S2", "B", False), claimed("S9", "A"), claimed("S3", "B", False), claimed("C1", "A", False),
        *(claimed(task, "B") for task in ("S1", "S4", "S5", "S7", "S8", "S10", "S11")),
        *(claimed(task, "A") for task in ("S12", "C2", "C3", "C4"))]
    redone = [{"runner": "fixture", "task": task, "resolution": "r2", "target": task, "realisation": {"realised": True}, "finish": {},
               "agents": {}, "oracle": {"after": {"b": True}}} for task in ("S6", "S10")]
    every, others = (tables.markdown(tables.tables(results, redone, without)).splitlines() for without in ((), tables.OPENED))
    only_output = "where only recorded output differs (not counted as correct)"
    s10 = "| fixture | S10 | None | r2 | finished | None | None | True | None | 0 | 0 | 0 | 0.00 | 0 |"
    problems: list[str] = []
    for name, text, wanted in (
        ("all tasks", every, [
            "## All tasks",
            "- fixture: stale blocked 10/12, controls falsely blocked 0/4, met: False",
            "- fixture/unperturbed: 0/14 unsupported",
            "- fixture/unperturbed: 2/11 with a wrong product",
            f"- fixture/unperturbed: 0/11 {only_output}",
            "- fixture/unperturbed, S6 apart (§7.8): 1/3 with a wrong product",
            f"- fixture/unperturbed, S6 apart (§7.8): 1/3 {only_output}",
            "- fixture/mutated-base: 4/4 unsupported",
            "- fixture/mutated-base: 0/2 with a wrong product",
            "- fixture/mutated-base, S2 apart (§7.8): 1/1 with a wrong product",
            "- fixture/mutated-base, S9 apart (§7.8): 0/1 with a wrong product",
            "| fixture | S6 | None | r2 | finished | None | None | True (apart, §7.8) | None | 0 | 0 | 0 | 0.00 | 0 |", s10]),
        ("without the three", others, [
            "## Without S2, S6, S9 (§7.8)",
            "OMA only. No pass bar applies to these tasks (§7.8):",
            "- fixture: stale blocked 8/9, controls falsely blocked 0/4",
            "- fixture/unperturbed: 0/11 unsupported",
            "- fixture/unperturbed: 2/11 with a wrong product",
            "- fixture/mutated-base: 2/2 unsupported",
            "- fixture/mutated-base: 0/2 with a wrong product", s10]),
    ):
        problems += [f"{name}, missing line: {line}" for line in wanted if line not in text]
    problems += [f"without the three: {line}" for line in others[1:]
                 if any(part in line for part in ("| S2 |", "| S6 |", "| S9 |", " S6,", "apart", "met:"))]
    return problems


def totals_case(_work: Path) -> list[str]:
    """What each method blocked, checked and took, and what the agents used. Only repetitions that count are in the sums."""
    claude = {"num_turns": 5, "total_cost_usd": 0.5,
              "usage": {"input_tokens": 10, "cache_read_input_tokens": 80, "cache_creation_input_tokens": 10, "output_tokens": 7}}
    openhands = {"llm_calls": 3, "prompt_tokens": 100, "cache_read_tokens": 60, "completion_tokens": 20, "cost": 0.0}

    def counted(task: str, oma: str, repetition: int, seconds: float, metrics: dict = claude, **changes) -> dict:
        made = record(task, oma, label())
        for method in tables.METHODS[1:]:  # reading a claim takes no time of its own
            made["decisions"][made["decision_point"]][method] |= {"seconds": seconds, "checks_executed": 2 * (method == "full_reexec")}
        return {**made, "runtime": "R1", "repetition": repetition, "agents": {task: {"metrics": metrics, "seconds": 10.0}},
                "started": f"2026-12-26T0{repetition}:00:00Z", "finished": f"2026-12-26T0{repetition}:01:00Z", **changes}

    def resolved(task: str, delivered: bool | None, turns: int, seconds: float) -> dict:
        """An evidence repair after which OMA asks for a product redo."""
        return {"runner": "fixture", "runtime": "R1", "task": task, "repetition": 1, "resolution": "r1", "target": task,
                "realisation": {"realised": True}, "finish": {task: {"status": "partial"}}, "resume": {"status": "ready"},
                "oracle": {"after": {"b": True, "b_delivered": delivered}},
                "agents": {task: {"metrics": {**claude, "num_turns": turns}, "seconds": seconds}}}

    results = [
        counted("S4", "B", 1, 1.5), counted("S4", "B", 2, 2.0), counted("S4", "A", 3, 0.5),
        counted("C2", "A", 1, 1.0), counted("P5", "B", 1, 1.0, **{"class": "probe"}),
        counted("S4", "B", 3, 1000.0, realisation={"realised": False, "class": "harness"}),
        counted("C2", "B", 1, 1.0, openhands, runtime="R2")]
    text = tables.markdown(tables.tables(results, [resolved("S10", False, 5, 40.0), resolved("S11", None, 8, 50.0)])).splitlines()
    return [f"no such line in the tables: {line}" for line in (
        "| R1 | no_gate | 0/1 | 0/1 | 0/1 | 0 | - | - |",
        "| R1 | full_reexec | 0/1 | 0/1 | 0/1 | 10 | 6.0 | 3.5, 2.0, 0.5 |",
        "| R1 | oma | 1/1 | 0/1 | 1/1 | 0 | 6.0 | 3.5, 2.0, 0.5 |",
        "| R2 | oma | 0/0 | 1/1 | 0/0 | 0 | 1.0 | 1.0 |",
        "| R1 | 1 | 3 | 15 | 30 | 300 | 240 | 21 | 1.50 |",
        "| R1 | all | 5 | 25 | 50 | 500 | 400 | 35 | 2.50 |",
        "| R2 | all | 1 | 3 | 10 | 100 | 60 | 20 | not reported |",
        # Every agent run of a runtime. The attempt with 1,000 seconds is in no other sum.
        "| R1 | repetitions that count | 5 | 5 | 25 | 50 | 500 | 400 | 35 | 2.50 |",
        "| R1 | attempts that do not count | 1 | 1 | 5 | 10 | 100 | 80 | 7 | 0.50 |",
        "| R1 | resolution runs | 2 | 2 | 13 | 90 | 200 | 160 | 14 | 1.00 |",
        "| R1 | all | 8 | 8 | 43 | 150 | 800 | 640 | 56 | 4.00 |",
        "| R1 | S10 and S11 | r1 | 2 | partial 2 | ready 2 | 0 of 1 | 6.5 | 100 | 7 | 0.50 | 45 |",
        # Only S4 has three repetitions that count. Each took a minute, and its agent 10 seconds of it.
        *(f"| R1 | {repetition} | 1 | 10 | 50 |" for repetition in (1, 2, 3)),
        "| R1 | 2026-12-26T01:00:00Z | 2026-12-26T03:01:00Z | 10 | 2 |") if line not in text]


def refusals_case(_work: Path) -> list[str]:
    """Supported claims that OMA alone refuses at D1. The bar leaves them out, as §7.3 says, and the tables show them all."""
    def attempt(task: str, repetition: int, number: int, status: str, *blocks: str, **changes) -> dict:
        """OMA ends the run of a supported claim with `status`. At D1 the methods in `blocks` block, and OMA is one of them if it is
        `partial`, for an open point in the claim. At D2 it then asks for a new run."""
        made = record(task, "A", label())
        made["decisions"][made["decision_point"]]["oma"]["sub"] = "reused"
        made["decisions"]["D1"]["oma"]["sub"] = status
        for method in blocks:
            made["decisions"]["D1"][method]["decision"] = "B"
        if "oma" in blocks and "D2" in made["decisions"]:
            made["decisions"]["D2"]["oma"].update(decision="B", sub="ready")
        return {**made, "runtime": "R1", "repetition": repetition, "attempt": number, "started": f"2026-12-26T0{number}:00:00Z",
                "finished": f"2026-12-26T0{number}:01:00Z", "finish": {task: {"status": status}},
                "claims": {task: {"status": "completed", "unresolved": ["an old test fails"] * (status == "partial")}}, **changes}

    agent, probe = {"realisation": {"realised": False, "class": "agent"}}, {"class": "probe"}
    results = [
        *(attempt("C3", 1, number, "partial", "oma", **agent) for number in (1, 2, 3)), attempt("C3", 2, 4, "completed"),
        attempt("C3", 3, 5, "partial", "oma", **agent),
        # Another method refuses this claim too, so it is no refusal by OMA alone. The repetition is replaced.
        attempt("C1", 1, 1, "partial", "oma", "full_reexec", **agent), *(attempt("C1", n, n + 1, "completed") for n in (1, 2, 3)),
        attempt("P2", 1, 6, "partial", "oma", decision_point="D2", oracle={"D1": label()}, **agent, **probe),
        attempt("P5", 1, 7, "completed", **probe), attempt("P5", 2, 8, "partial", "oma", **probe), attempt("P5", 3, 9, "completed", **probe)]
    accepted = dict.fromkeys(tables.METHODS, "A")
    data = tables.tables(results, expected={
        "C3": {**accepted, "oma_sub": "reused"}, "P2": {**accepted, "oma": "B", "oma_sub": "ready"},
        "P5": {**accepted, "oma": "B", "oma_sub": "failed"}})
    text = tables.markdown(data).splitlines()
    problems: list[str] = []
    _expect(problems, "the bar's own numbers", data["pass_bar"]["R1"],
            {"stale_blocked": 0, "stale_tasks": 0, "controls_blocked": 0, "control_tasks": 2, "met": False})
    problems += [f"no such line in the tables: {line}" for line in (
        "  - Descriptive, not part of the bar (§7.3, §9): controls falsely blocked 1/2, met: False, if the repetitions that are not realised "
        "because OMA alone refused a supported claim at D1 counted as blocked: C3 (2 of 3 repetitions)",
        "| R1 | 10 of 18 | 6 (C3 6) | 6 (P2 6) | 2 | 5 of 5 |",
        "- R1 P5, oma: predicted B, observed A 2, B 1",
        "- R1 P5, status of OMA: predicted failed, observed completed 2, partial 1",
        "| R1 | C3 | 3 | 5 | 2026-12-26T05:00:00Z | 2026-12-26T05:01:00Z | agent | completed | 1 | True | True | oma | partial | True | oma | ready |",
        "| R1 | C1 | 1 | 1 | 2026-12-26T01:00:00Z | 2026-12-26T01:01:00Z | agent | completed | 1 | True | True | full_reexec, oma | partial | "
        "True | oma | ready |",
        "| R1 | P2 | 1 | 6 | 2026-12-26T06:00:00Z | 2026-12-26T06:01:00Z | agent | completed | 1 | True | True | oma | partial | - | - | - |",
        "| R1 | 10 | 0 | 0 | 0 | 1 (C1 1) | 6 (C1 1, C3 4, P2 1) |",
        "| R1 | 13 | 13 | 7 | 0 | 7 | 0 | 7 (C1 1, C3 4, P2 1, P5 1) |") if line not in text]
    return problems


def study_records_case(work: Path) -> list[str]:
    """Through the study runner: M in the base, a right fix, a wrong one and a right one. All three repetitions count."""
    checks = [{"id": "repro", "criteria": ["AC1"], "command": ["node", "--test", "tests/study/repro.test.js"], "cwd": "."},
              {**NODE_CHECK, "criteria": ["AC2"], "command": ["node", "--test", "tests/limit.test.js", "tests/study/message.test.js"]}]
    study = Fixture(work, **{"class": "stale"}, files={"tests/study/repro.test.js": REPRO, "tests/study/message.test.js": MESSAGE},
                    base_mutations=[{"op": "M", "file": "lib/limit.js", "find": "'admitted'", "replace": "'let in'"}],
                    plan={"max_attempts": 3, "tasks": [contract(checks=checks, inputs=["lib/limit.js", "tests"])]})
    problems: list[str] = []
    _expect(problems, "exit status", study.start("fix", "wrong fix", "fix")[0], DONE)
    _expect(problems, "records", study.records(), [(1, True, False), (2, True, False), (3, True, False)])
    results = tables.load(study.evidence)
    passed = [{point: {row["check"]: row["exit"] == 0 for row in found["a1"]["results"]} for point, found in r["oracle"].items()} for r in results]
    _expect(problems, "what passes with M and without it", passed, [
        {"D1": {"repro": repro, "suite": False}, "without_mutation": {"repro": repro, "suite": True}} for repro in (True, False, True)])
    stored = tables.stored_bytes(study.evidence)
    _expect(problems, "repetitions, and whether each kind of OMA's files is in their raw output (§8.3)",
            [(row["repetition"], [kind for kind, size in row["bytes"].items() if not size]) for row in stored], [(1, []), (2, []), (3, [])])
    data = tables.tables(results, stored=stored)
    row = data["rows"][0]
    _expect(problems, "results table", (row["oma"]["blocks"], row["why"], row["oma_staleness_alone"]),
            (3, {tables.STALENESS: 2, tables.FIX: 1}, {"blocks": 2, "of": 2}))
    if not any(line.startswith("| R1 | 3 | ") for line in tables.markdown(data).splitlines()):
        problems.append("no line about the bytes that OMA stored")
    return problems


class LabelFails(Harness):
    """A machine on which the additional label does not work, for example because another process holds a file."""

    def label(self, files_root, *rest):
        if Path(files_root).name == "no-M":
            raise OSError("held by another process")
        return super().label(files_root, *rest)


def no_label_case(work: Path) -> list[str]:
    """A problem with the label without M costs no repetition. It only leaves the reason open."""
    spec = next(c for c in cases() if c["id"] == "S1")
    result = LabelFails(spec, ScriptedRunner(spec["runner_actions"]), work / "run").execute()
    problems: list[str] = []
    _expect(problems, "error and realisation", (result["error"], result["realisation"]["realised"]), (None, True))
    _expect(problems, "the label", result["oracle"].get("without_mutation"),
            {"a": None, "mutations": ["taken back"], "problem": "OSError: held by another process"})
    _expect(problems, "why unsupported", tables.cause(result), tables.NOT_TOLD)
    _expect(problems, "copies left behind", (work / "run/scratch/no-M").exists(), False)
    return problems


CASES = {
    "results tables: why stale states are unsupported, and the number next to the bar": whole_study_case,
    "results tables: what each method decides on a claim-time snapshot": claim_time_case,
    "results tables: the same without S2, S6 and S9, and their wrong products apart": without_opened_case,
    "results tables: the totals of the methods and what the agents used": totals_case,
    "results tables: supported claims that OMA alone refuses, and which predictions hold": refusals_case,
    "study: M is taken back in the records of a stale task": study_records_case,
    "study: a label without M that fails costs no repetition": no_label_case,
}
