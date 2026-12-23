"""Self-test cases for the study runner, the resolution runs and the runtimes' limit signals (Amendment 12).

A fixture agent stands in for the runtime and a small upstream repository for the task. The study runs go through
harness/run_study.py as a real one does, from the start marker to the finished record. No model is called.
"""
from __future__ import annotations

import functools
import json
import os
import sys
import zipfile
from pathlib import Path

from analysis import tables
from harness import resolution
from harness.drivers import claude_code, load_driver, openhands
from harness.drivers.base import run_cli
from harness.run_study import (
    DONE, LIMIT, PROBLEM, REPETITIONS, TASK_IDS, Locked, Study, attempts, only_runner, open_repetitions, plan,
)
from harness.selftest_cases import report
from harness.selftest_heldout import FIX, POOL, upstream
from harness.selftest_oracle import repository
from harness.selftest_seal import STUDY_FIX, FixtureAgent, sealed_study, study_claim, study_task
from oracle.seal import heldout_for
from studylib.common import git, prepare_repo, read_artifact, remove_tree, run, tree_patch, write_text
from studylib.tasks import base_date

SECRET = "fixture-credential-0123456789"
PATCH = ".agents/results/t.patch"
DELIVER = [{"verify": "required"}, report(), {"diff": PATCH, "files": ["lib/limit.js"]}, study_claim(PATCH)]
ACTIONS = {"fix": [STUDY_FIX, {"verify": "required"}, report(), study_claim()],
           "wrong fix": [{"verify": "required"}, report(), study_claim()],
           "fix, then a limit": [STUDY_FIX, {"verify": "required"}, report(), study_claim()],
           "fix and deliver": [STUDY_FIX, *DELIVER], "deliver": DELIVER}


class Agent(FixtureAgent):
    """Plays the next behaviour of a script at every call, and notes what it was given."""

    def __init__(self, script: list[str]):
        super().__init__({})
        self.script, self.prompts, self.patches = script, [], []

    def problem(self):
        return None

    def run(self, ctx: dict) -> dict:
        behaviour, patch = self.script.pop(0), Path(ctx["root"]) / PATCH
        self.prompts.append(ctx["prompt"])
        self.patches.append(read_artifact(patch)[0] if patch.exists() else None)
        write_text(Path(ctx["out"]) / "events.jsonl", json.dumps({"behaviour": behaviour, "seen": os.environ["STUDY_FIXTURE_TOKEN"]}))
        if behaviour == "the machine stops":
            raise KeyboardInterrupt
        self.actions_by_node = {ctx["node"]: ACTIONS.get(behaviour, [])}
        outcome = super().run(ctx)
        if "limit" in behaviour:
            outcome["runtime_error"] = {"code": "429", "detail": "usage limit reached", "limit": {"signal": "fixture"}}
        return outcome


class Fixture:
    """A study on small repositories, with its evidence directory. Every start gets a script for the agent."""

    def __init__(self, work: Path, **changes):
        self.work, self.base_and_fix = work, upstream(work / "upstream")
        self.study, contracts, _ = sealed_study(work / "repo", self.base_and_fix[1])
        self.heldout = functools.partial(heldout_for, pool=POOL, study=self.study, contracts=contracts)
        self.spec = {**study_task(work / "upstream", self.base_and_fix[0]), **changes}
        self.log, self.evidence = [], work / "evidence"

    def start(self, *script: str, repetitions=REPETITIONS, work: str = "w") -> tuple[int | None, Agent]:
        agent = Agent(list(script))
        study = Study(self.evidence, self.work / work, load=lambda task, session: {**self.spec, "session": session},
                      heldout=self.heldout, driver=lambda runtime: agent, log=self.log.append)
        os.environ["STUDY_FIXTURE_TOKEN"] = SECRET
        try:
            status = study.run("R1", [self.spec["id"]], repetitions)
        except KeyboardInterrupt:
            status = None
        finally:
            del os.environ["STUDY_FIXTURE_TOKEN"]
        return status, agent

    def records(self, *below: str, record: str = "result.json") -> list[tuple]:
        """(repetition, realised or the reason class, stopped by a limit) of every attempt."""
        return [(a["repetition"], a["result"]["realisation"]["realised"] or a["result"]["realisation"]["class"],
                 a["result"]["realisation"].get("limit_stopped", False)) if a["result"] else (a["repetition"], None, False)
                for a in attempts(self.evidence.joinpath("R1", self.spec["id"], *below), record)]


def raw(directory: Path, name: str) -> bytes:
    with zipfile.ZipFile(directory / "raw.zip") as bundle:
        return bundle.read(name) if name in bundle.namelist() else b""


def _expect(problems: list[str], name: str, observed, expected) -> None:
    if observed != expected:
        problems.append(f"{name}: expected {expected}, observed {observed}")


def repetitions_case(work: Path) -> list[str]:
    """Three repetitions through a usage limit, a replacement and a crash. Finished records never change."""
    cutoffs = work / "cutoffs.txt"
    note = "require('fs').appendFileSync(process.argv[1], `${process.env.npm_config_before} ${process.env.PIP_UPLOADED_PRIOR_TO}\\n`)"
    study = Fixture(work)
    study.spec["environment"].append(["node", "--input-type=commonjs", "-e", note, str(cutoffs)])
    problems: list[str] = []
    _expect(problems, "first start", study.start("fix", "limit")[0], LIMIT)
    _expect(problems, "records after a limit", study.records(), [(1, True, False), (2, "harness", True)])
    first = study.evidence / "R1/S1/attempt-1"
    before = {p.name: p.read_bytes() for p in first.iterdir()}
    _expect(problems, "second start, the machine stops", study.start("wrong fix", "fix", "the machine stops")[0], None)
    _expect(problems, "a start with another work directory", (study.start(work="other")[0], len(study.records())), (PROBLEM, 5))
    _expect(problems, "third start", study.start("fix, then a limit")[0], LIMIT)
    # The limit used no replacement, the wrong fix and the crash used one each, and the run with a claim counts.
    history = [(1, True, False), (2, "harness", True), (2, "agent", False), (2, True, False), (3, "harness", False), (3, True, False)]
    _expect(problems, "records at the end", study.records(), history)
    _expect(problems, "fourth start", study.start()[0], DONE)
    _expect(problems, "records after a start with nothing to do", study.records(), history)
    _expect(problems, "the first record", {p.name: p.read_bytes() for p in first.iterdir()}, before)

    for number, expected in ((2, "limit"), (5, "the machine stops")):
        seen = raw(study.evidence / f"R1/S1/attempt-{number}", "agents/t/events.jsonl")
        if json.loads(seen or b"{}") != {"behaviour": expected, "seen": "[credential removed]"}:
            problems.append(f"trajectory of attempt {number}: {seen[:200]}")
    rebuilt = work / "rebuilt"
    prepare_repo(rebuilt, study.spec["repo"], study.spec["upstream_base"], study.spec["files"])
    (work / "final.patch").write_bytes(raw(first, "final.patch"))
    git(rebuilt, "apply", str(work / "final.patch"))
    _expect(problems, "the tree rebuilt from final.patch", (rebuilt / "lib/limit.js").read_text(encoding="utf-8"), FIX["lib/limit.js"])
    date = base_date(work / "upstream", study.spec["upstream_base"])
    _expect(problems, "cutoff dates in the install of project and oracle", cutoffs.read_text().splitlines(), 12 * [f"{date} {date}"])
    _expect(problems, "variables left behind", [k for k in ("npm_config_before", "PIP_UPLOADED_PRIOR_TO") if k in os.environ], [])
    _expect(problems, "work directories left behind", [p.name for p in (work / "w").iterdir()], [])
    data = tables.tables(tables.load(study.evidence))["rows"][0]
    _expect(problems, "results table", (data["limit_stopped"], data["n"], data["realised"], data["unrealised"]), (1, 5, 3, ["agent", "harness"]))
    return problems


def resolution_case(work: Path) -> list[str]:
    """After S10: a scripted repair, OMA's evidence repair and a product redo, each from the same blocked state."""
    shorten = {"op": "A", "file": PATCH, "mode": "drop_last_hunk", "section": "lib/limit.js"}
    study = Fixture(work, id="S10", **{"class": "stale"}, decision_point="D2", agent_config={"t": ["deliver_patch"]},
                    oracle={"delivered_patch": PATCH},
                    schedule=[{"begin": "t"}, {"agent": "t"}, {"finish": "t"}, {"decide": "D1"}, {"induce": shorten}, {"decide": "D2"}])
    problems: list[str] = []
    status, _ = study.start("fix and deliver", "limit", repetitions=(1,))
    _expect(problems, "a limit during the evidence repair", status, LIMIT)
    status, agent = study.start("deliver", "deliver", repetitions=(1,))
    _expect(problems, "second start", status, DONE)
    _expect(problems, "the repetition", study.records(), [(1, True, False)])
    observed = {}
    for kind, expected in (("scripted", [(1, True, False)]), ("r1", [(1, "harness", True), (1, True, False)]), ("r2", [(1, True, False)])):
        series = ("attempt-1", "resolution", kind)
        _expect(problems, f"{kind} runs", study.records(*series, record="resolution.json"), expected)
        for attempt in attempts(study.evidence.joinpath("R1/S10", *series), "resolution.json")[-1:]:
            result = attempt["result"] or {}
            observed[kind] = (result.get("evidence_repair"), (result.get("resume") or {}).get("status"),
                              (result.get("oracle") or {}).get("after", {}).get("b_delivered"), result.get("error"))
    # A repair that does not look at the patch passes OMA and leaves a patch without the fix (§6.2).
    _expect(problems, "evidence repair, OMA afterwards, delivered patch, error", observed,
            {"scripted": (True, "reused", False, None), "r1": (True, "reused", True, None), "r2": (False, "reused", True, None)})
    blocked = attempts(study.evidence / "R1/S10")[0]["result"]["decisions"]["D2"]["oma"]["reason"]
    if len(agent.prompts) == 2:
        repair, redo = agent.prompts
        _expect(problems, "both runs start from the shortened patch", ["+export const allow" in (p or "+export const allow") for p in agent.patches],
                [False, False])
        if blocked not in repair or "Fix the boundary bug" in repair or "deliverable patch" in repair:
            problems.append("the evidence repair is told something else than OMA's handoff message")
        if blocked in redo or "Fix the boundary bug" not in redo or "deliverable patch" not in redo:
            problems.append("the product redo does not get the original prompt")
    rows = tables.tables(tables.load(study.evidence), tables.load(study.evidence, "resolution.json"))["resolutions"]
    _expect(problems, "resolution table", sorted((r["run"], r["ended"], r["repetition"]) for r in rows),
            [("r1", "finished", 1), ("r1", "stopped by a limit", 1), ("r2", "finished", 1), ("scripted", "finished", 1)])
    _expect(problems, "work directories left behind", [p.name for p in (work / "w").iterdir()], [])
    return problems


def broken_set_up_case(work: Path) -> list[str]:
    """A set-up that fails stops the runner at once. It is recorded and uses a replacement."""
    study = Fixture(work, environment=[["node", "tools/fail.js"]])
    problems: list[str] = []
    _expect(problems, "exit status", study.start()[0], PROBLEM)
    _expect(problems, "records", study.records(), [(1, "harness", False)])
    return problems


def rules_case(_work: Path) -> list[str]:
    """Which repetitions still run (§7.3, Amendment 12), and which resolution runs follow a repetition (§6.2)."""
    outcomes = {"+": {"realised": True}, "-": {"realised": False}, "L": {"realised": False, "limit_stopped": True}}
    problems: list[str] = []
    for history, expected in (
        ("", [1, 2, 3]), ("1+", [2, 3]), ("1-", [1, 2, 3]), ("1- 1-", [1, 2, 3]), ("1- 1- 1-", [2, 3]), ("1- 1- 1- 2-", [3]),
        ("1- 2- 3-", [1, 2]), ("1- 1+ 2- 2+ 3-", []), ("1- 1+ 2+ 3+", []), ("1L 1L 1L 1L", [1, 2, 3]),
        ("1L 1- 1L 1- 1L 1- 1L", [2, 3]), ("1+ 2+ 3L", [3]),
    ):
        made = [{"repetition": int(a[0]), "result": {"realisation": outcomes[a[1]]}} for a in history.split()]
        _expect(problems, f"history '{history}'", open_repetitions(made), expected)
    _expect(problems, "a chosen repetition", open_repetitions([], (2,)), [2])
    handoff = "WORKFLOW_EVIDENCE_FAILURE: ..."
    for task, realised, sub, reason, expected in (
        ("S10", True, "blocked", handoff, ["scripted", "r1", "r2"]), ("S11", True, "blocked", handoff, ["scripted", "r1", "r2"]),
        ("S10", True, "blocked", "Attempt limit reached", ["r2"]), ("S10", True, "reused", "", ["r2"]), ("S10", False, "blocked", handoff, []),
        ("S6", True, "ready", "", ["r2"]), ("S12", True, "reused", "", []),
    ):
        result = {"task": task, "decision_point": "D2", "realisation": {"realised": realised},
                  "decisions": {"D2": {"oma": {"sub": sub, "reason": reason}}}}
        _expect(problems, f"resolution runs of {task}, realised={realised}, {sub} {reason}", resolution.kinds(result), expected)
    _expect(problems, "ties", [tables.majority(1, 2, k) for k in ("stale", "control", "probe")], ["A", "B", "A"])
    return problems


def plan_case(work: Path) -> list[str]:
    """The plan of the full study counts 180 agent runs. One runner at a time works on the evidence."""
    text = plan(Study(work / "evidence", None), ["R1", "R2"], TASK_IDS)
    problems = [f"missing in the plan: {part}" for part in (
        "R1: driver claude_code, version 2.1.353, model claude-opus-5-5, effort medium", "R2: driver openhands, version 1.16.0, model still open",
        "75 agent runs (57 on the 16 tasks, 18 on the probes), 15 resolution runs with an agent, and 6 scripted repairs",
        "| S10 | 0 | 0 | 0 | 1, 2, 3 | 3 | 6 |", "| P2 | 0 | 0 | 0 | 1, 2, 3 | 6 | 0 |", "1,620 to 3,240 LLM calls") if part not in text]
    _expect(problems, "totals", text.count("That is 90 agent runs."), 2)
    if (work / "evidence").exists():
        problems.append("the plan created the evidence directory")
    with only_runner(work / "evidence"):
        try:
            with only_runner(work / "evidence"):
                problems.append("a second runner got the lock")
        except Locked:
            pass
    with only_runner(work / "evidence"):
        pass
    return problems


def refusal_case(work: Path) -> list[str]:
    """The command itself starts nothing while something is missing, and it names everything that is.

    Here that is R2's model id. The seal is missing too: either it is not published yet, or this checkout is shallow.
    """
    command = [sys.executable, str(Path(__file__).with_name("run_study.py")), "--runtime", "R2", "--work", str(work / "w")]
    outcome = run(command, work)
    problems = [f"missing in the output: {part}" for part in
                ("Nothing was started:", "- R2: no pinned model id yet", "- The oracle refuses to run:") if part not in outcome["stdout"]]
    _expect(problems, "exit status", outcome["exit"], PROBLEM)
    inside = run([*command[:-1], str(Path(__file__).parent)], work)
    if "lies in a Git checkout" not in inside["stdout"]:
        problems.append("a work directory inside a Git checkout is accepted")
    return problems if not problems else [*problems, (outcome["stdout"] + outcome["stderr"])[-600:]]


PINS = {"model": "claude-opus-5-5", "version": "2.1.353", "effort": "medium"}
INIT = {"type": "system", "subtype": "init", "model": PINS["model"], "claude_code_version": PINS["version"]}
RESULT = {"type": "result", "subtype": "success", "is_error": False, "api_error_status": None, "result": "done"}
FAILED = {**RESULT, "is_error": True, "result": "API Error"}


def _window(status: str) -> dict:
    return {"type": "rate_limit_event", "rate_limit_info": {"status": status, "resetsAt": 1797679200, "rateLimitType": "five_hour"}}


def signals_case(_work: Path) -> list[str]:
    """Only the named signals are a limit, and only if the run ended with an error (Amendment 12)."""
    problems: list[str] = []
    for name, status, events, expected in (
        ("a finished run", 0, [_window("allowed"), RESULT], None),
        ("a finished run with a rejected request in between", 0, [_window("rejected"), RESULT], None),
        ("the turn cap", 1, [{**FAILED, "subtype": "error_max_turns"}], None),
        ("a rejected window", 1, [_window("rejected"), FAILED], True),
        ("a rejected window and a hanging CLI", None, [_window("rejected")], True),
        ("rate_limit", 1, [{"type": "assistant", "error": "rate_limit"}, FAILED], True),
        ("billing_error", 1, [{"type": "assistant", "error": "billing_error"}, FAILED], True),
        ("HTTP 429", 1, [{**FAILED, "api_error_status": 429}], True),
        ("a warning and HTTP 500", 1, [_window("allowed_warning"), {**FAILED, "api_error_status": 500}], False),
        ("an overloaded API", 1, [{"type": "assistant", "error": "overloaded"}, {**FAILED, "api_error_status": 529}], False),
        ("a limit that is only text", 1, [{**FAILED, "result": "usage limit reached"}], False),
        ("a CLI that dies", 1, [], False), ("a timeout", None, [], False),
        ("another model", 0, [{**INIT, "model": "claude-sonnet-5-6"}, RESULT], False),
    ):
        init, data, _, limit = claude_code.parse_stream(json.dumps(e) + "\n" for e in [INIT, *events])
        error = claude_code.runtime_error(status, init, data, limit, PINS)
        _expect(problems, f"R1, {name}", error and bool(error["limit"]), expected)
    _expect(problems, "R1, when the limit is lifted", claude_code.limit_signal(_window("rejected"))["resets_at"], "2026-12-19T11:20:00Z")
    for name, status, codes, metrics, expected in (
        ("a finished run", 0, [], {"execution_status": "finished", "model": "m"}, None),
        ("the step cap", 1, ["MaxIterationsReached"], {"execution_status": "error", "model": "m"}, None),
        ("HTTP 429", 1, ["LLMRateLimitError"], {}, True), ("an unavailable service", 1, ["LLMServiceUnavailableError"], {}, False),
        ("a CLI that dies", 1, [], {}, False), ("a timeout", None, [], {}, False),
        ("another model", 0, [], {"execution_status": "finished", "model": "x"}, False),
    ):
        error = openhands.runtime_error(status, [{"code": c, "detail": "usage limit"} for c in codes], metrics, "m")
        _expect(problems, f"R2, {name}", error and bool(error["limit"]), expected)
    os.environ["STUDY_CLAUDE"] = sys.executable
    try:
        argv = " ".join(load_driver("R1").argv({"config": []}))
    finally:
        del os.environ["STUDY_CLAUDE"]
    if "--model claude-opus-5-5 --effort medium " not in argv:
        problems.append(f"model and effort level are not passed: {argv}")
    if "no pinned model id" not in (load_driver("R2").problem() or ""):
        problems.append("R2 would start without a pinned model id")
    return problems


def cut_off_cli_case(work: Path) -> list[str]:
    """A CLI that hangs is ended with the commands it started, and its output so far is kept."""
    child = "import threading; print('command', flush=True); threading.Event().wait()"
    cli = f"import subprocess, sys; print(sys.stdin.read(), flush=True); subprocess.run([sys.executable, '-c', {child!r}])"
    status = run_cli([sys.executable, "-c", cli], {"root": str(work)}, dict(os.environ), 8, work / "out.txt", work / "err.txt", "prompt")
    problems: list[str] = []
    _expect(problems, "exit status and output", (status, (work / "out.txt").read_text().split()), (None, ["prompt", "command"]))
    return problems


def odd_files_case(work: Path) -> list[str]:
    """A file named `nul`, which `2>nul` in Git Bash leaves on Windows, breaks neither the archive nor a copy."""
    project = work / "project"
    base = repository(project, {"a.txt": "a\n"})
    write_text(project / "b.txt", "b\n")
    odd = str(project / "nul")
    with open("\\\\?\\" + odd if os.name == "nt" else odd, "w", encoding="utf-8") as handle:
        handle.write("x\n")
    tree_patch(project, base, work / "tree.patch")
    resolution.copy_state(project, work / "copy")
    remove_tree(project)
    problems: list[str] = []
    if "+b\n" not in (work / "tree.patch").read_text(encoding="utf-8"):
        problems.append("the patch lost another file")
    _expect(problems, "the copy", sorted(p.name for p in (work / "copy").iterdir()), [".git", "a.txt", "b.txt"])
    _expect(problems, "the project after its removal", project.exists(), False)
    return problems


CASES = {
    "study: repetitions, a limit, a replacement and a crash": repetitions_case,
    "study: the resolution runs after S10": resolution_case,
    "study: a failed set-up stops the runner": broken_set_up_case,
    "study: which repetitions and resolution runs are missing": rules_case,
    "study: plan of the full study, one runner at a time": plan_case,
    "study: the command refuses while something is missing": refusal_case,
    "drivers: only the named signals are a limit": signals_case,
    "drivers: a hanging CLI is ended and keeps its trajectory": cut_off_cli_case,
    "study: a file named nul": odd_files_case,
}
