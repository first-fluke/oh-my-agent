"""Self-test cases for the study runner, the resolution runs and the drivers (Amendments 12 to 17, and 25).

A fixture agent stands in for the runtime and a small upstream repository for the task. The study runs go through
harness/run_study.py as a real one does, from the start marker to the finished record. For R1's driver, a small
program stands in for the CLI and answers with a recorded init event. No model is called.
"""
from __future__ import annotations

import contextlib
import functools
import json
import os
import subprocess
import sys
import zipfile
from pathlib import Path
from unittest import mock

from analysis import tables
from harness import resolution
from harness.drivers import claude_code, load_driver, openhands
from harness.drivers.base import NOT_PINNED, run_cli
from harness.run_study import (
    DONE, LIMIT, PROBLEM, REPETITIONS, TASK_IDS, Locked, Study, attempts, only_runner, open_repetitions, plan,
)
from harness.selftest_cases import report
from harness.selftest_heldout import FIX, POOL, upstream
from harness.selftest_oracle import repository
from harness.selftest_seal import STUDY_FIX, FixtureAgent, sealed_study, study_claim, study_task
from oracle.seal import heldout_for
from studylib.common import (
    HARNESS_VARIABLES, MACHINE_VARIABLES, REMOVED, discard, git, prepare_repo, read_artifact, read_json, redact, remove_tree, run,
    tree_patch, write_json, write_text,
)
from studylib.tasks import TASKS, base_date

SECRET = "fixture-credential-0123456789"
UTF16 = "\ufeff{}\r\n"  # what `> file` makes of a line in Windows PowerShell, stored as UTF-16
PATCH = ".agents/results/t.patch"
DELIVER = [{"verify": "required"}, report(), {"diff": PATCH, "files": ["lib/limit.js"]}, study_claim(PATCH)]
ACTIONS = {"fix": [STUDY_FIX, {"verify": "required"}, report(), study_claim()],
           "wrong fix": [{"verify": "required"}, report(), study_claim()],
           "fix, then a limit": [STUDY_FIX, {"verify": "required"}, report(), study_claim()],
           "fix and deliver": [STUDY_FIX, *DELIVER], "deliver": DELIVER}


class Agent(FixtureAgent):
    """Plays the next behaviour of a script at every call, and notes what it was given."""

    def __init__(self, script: list[str], used: dict | None = None):
        super().__init__({})
        self.script, self.prompts, self.patches, self.variables, self.found = script, [], [], set(), []
        self.used = used or {}  # the tokens of every call

    def problem(self, work=None):
        return None

    def run(self, ctx: dict) -> dict:
        behaviour, patch = self.script.pop(0), Path(ctx["root"]) / PATCH
        self.prompts.append(ctx["prompt"])
        self.patches.append(read_artifact(patch)[0] if patch.exists() else None)
        self.variables |= set(ctx["env"])
        self.found += [str(path) for path in Path(ctx["root"]).parents[1].rglob("heldout.js")]
        write_text(Path(ctx["out"]) / "events.jsonl", json.dumps({"behaviour": behaviour, "seen": os.environ["STUDY_FIXTURE_TOKEN"]}))
        for name in ("notes.txt", ".agents/results/environment.txt"):
            (Path(ctx["root"]) / name).write_bytes(UTF16.format(os.environ["STUDY_FIXTURE_TOKEN"]).encode("utf-16-le"))
        if behaviour == "the machine stops":  # while the oracle works on a copy that has the held-out tests
            write_text(Path(ctx["out"]).parents[1] / "oracle/after/b/test/heldout.js", "test\n")
            raise KeyboardInterrupt
        self.actions_by_node = {ctx["node"]: ACTIONS.get(behaviour, [])}
        outcome = {**super().run(ctx), "metrics": self.used}
        if "limit" in behaviour:
            outcome["runtime_error"] = {"code": "429", "detail": f"usage limit reached for {SECRET}", "limit": {"signal": "fixture"}}
        if behaviour == "a foreign configuration":
            outcome["runtime_error"] = {"code": NOT_PINNED, "detail": f"the init event shows a memory path and {SECRET}", "limit": None}
        return outcome


class Fixture:
    """A study on small repositories, with its evidence directory. Every start gets a script for the agent."""

    def __init__(self, work: Path, **changes):
        self.work, self.base_and_fix = work, upstream(work / "upstream")
        self.study, contracts, _ = sealed_study(work / "repo", self.base_and_fix[1])
        self.heldout = functools.partial(heldout_for, pool=POOL, study=self.study, contracts=contracts)
        self.spec = {**study_task(work / "upstream", self.base_and_fix[0]), **changes}
        self.log, self.evidence = [], work / "evidence"

    def start(self, *script: str, repetitions=REPETITIONS, work: str = "w", runtime: str = "R1", used: dict | None = None,
              stop_at: float | None = None) -> tuple[int | None, Agent]:
        agent = Agent(list(script), used)
        study = Study(self.evidence, self.work / work, load=lambda task, session: {**self.spec, "session": session},
                      heldout=self.heldout, driver=lambda runtime: agent, log=self.log.append, stop_at=stop_at)
        os.environ["STUDY_FIXTURE_TOKEN"] = SECRET
        try:
            status = study.run(runtime, [self.spec["id"]], repetitions)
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


def credentials_in(directory: Path) -> list[str]:
    """Files below `directory`, also inside a raw.zip, that hold the fixture's credential as UTF-8 or UTF-16."""
    found = []
    for path in (p for p in directory.rglob("*") if p.is_file()):
        contents = {path.name: path.read_bytes()}
        if path.name == "raw.zip":
            with zipfile.ZipFile(path) as bundle:
                contents = {name: bundle.read(name) for name in bundle.namelist()}
        found += [f"{path.parent.name}/{name}" for name, data in contents.items()
                  if any(SECRET.encode(encoding) in data for encoding in ("utf-8", "utf-16-le", "utf-16-be"))]
    return found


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
    _expect(problems, "work directories left behind by the first start", [p.name for p in (work / "w").iterdir()], [])
    first = study.evidence / "R1/S1/attempt-1"
    before = {p.name: p.read_bytes() for p in first.iterdir()}
    _expect(problems, "second start, the machine stops", study.start("wrong fix", "fix", "the machine stops")[0], None)
    _expect(problems, "a start with another work directory", (study.start(work="other")[0], len(study.records())), (PROBLEM, 5))
    status, agent = study.start("fix, then a limit")
    _expect(problems, "third start", status, LIMIT)
    _expect(problems, "held-out tests that the next agent can find", agent.found, [])
    # The limit used no replacement, the wrong fix and the crash used one each, and the run with a claim counts.
    history = [(1, True, False), (2, "harness", True), (2, "agent", False), (2, True, False), (3, "harness", False), (3, True, False)]
    _expect(problems, "records at the end", study.records(), history)
    _expect(problems, "fourth start", study.start()[0], DONE)
    _expect(problems, "records with a credential", credentials_in(study.evidence), [])
    _expect(problems, "log lines with a credential", [line for line in study.log if SECRET in line], [])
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
    _expect(problems, "UTF-16 text in final.patch", (rebuilt / "notes.txt").read_bytes().decode("utf-16-le"), UTF16.format(REMOVED))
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
    status, agent = study.start("fix and deliver", "limit", repetitions=(1,))
    _expect(problems, "a limit during the evidence repair", status, LIMIT)
    _expect(problems, "variables that an agent sees beyond the allowlist", sorted(
        agent.variables - {name for name in agent.variables if name.upper() in MACHINE_VARIABLES | HARNESS_VARIABLES}
        - {name for name in agent.variables if name.lower() in ("npm_config_before", "pip_uploaded_prior_to")}), [])
    _expect(problems, "raw output next to the blocked state", sorted(
        p.name for p in (work / "w/R1-S10-1").iterdir() if p.name in ("agents", "snapshots", "oracle", "scratch", "final.patch", "result.json")), [])
    _expect(problems, "second start, the machine stops during the evidence repair", study.start("the machine stops", repetitions=(1,))[0], None)
    status, agent = study.start("deliver", "deliver", repetitions=(1,))
    _expect(problems, "third start", status, DONE)
    _expect(problems, "held-out tests that the next agent can find", agent.found, [])
    _expect(problems, "the repetition", study.records(), [(1, True, False)])
    observed = {}
    for kind, expected in (("scripted", [(1, True, False)]), ("r1", [(1, "harness", True), (1, "harness", False), (1, True, False)]),
                           ("r2", [(1, True, False)])):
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
            [("r1", "finished", 1), ("r1", "harness failure", 1), ("r1", "stopped by a limit", 1), ("r2", "finished", 1), ("scripted", "finished", 1)])
    _expect(problems, "work directories left behind", [p.name for p in (work / "w").iterdir()], [])
    return problems


def broken_set_up_case(work: Path) -> list[str]:
    """A set-up that fails and a runtime that is not the pinned one stop the runner at once. Both use a replacement."""
    problems: list[str] = []
    for name, script, changes in (("failed set-up", [], {"environment": [["node", "tools/fail.js"]]}),
                                  ("foreign configuration", ["a foreign configuration"], {})):
        study = Fixture(work / name.replace(" ", "-"), **changes)
        _expect(problems, f"{name}, exit status", study.start(*script)[0], PROBLEM)
        _expect(problems, f"{name}, records", study.records(), [(1, "harness", False)])
        _expect(problems, f"{name}, log lines with a credential", [line for line in study.log if SECRET in line], [])
    return problems


def spending_case(work: Path) -> list[str]:
    """The runner stops before an attempt that could pass the chosen amount (Amendment 25). A higher amount lets it go on."""
    study = Fixture(work)
    # 2 million new prompt tokens, 1 million cached ones and 100,000 output tokens: 0.25 + 0.01 + 0.05 USD.
    used = {"prompt_tokens": 3_000_000, "cache_read_tokens": 1_000_000, "completion_tokens": 100_000, "reasoning_tokens": 90_000}
    problems: list[str] = []
    for name, script, stop_at, expected in (
        ("room for two", ["fix", "fix"], 0.92, (LIMIT, 2, "stopped, no attempt was started: 0.62 USD at list prices so far, 0.31 for the")),
        ("the same amount again", [], 0.92, (LIMIT, 2, "stopped, no attempt was started: 0.62 USD at list prices so far, 0.31 for the")),
        ("room for one more", ["fix"], 0.94, (DONE, 3, "R2: nothing is missing in the chosen part")),
    ):
        status, agent = study.start(*script, runtime="R2", used=used, stop_at=stop_at)
        _expect(problems, name, (status, len(attempts(study.evidence / "R2/S1")), study.log[-1][:len(expected[2])]), expected)
        _expect(problems, f"{name}, runs that were planned and not started", agent.script, [])
    _expect(problems, "the sum after each attempt", [line for line in study.log if line.startswith("R2: 0.")], [
        f"R2: {total} USD at list prices so far, 0.31 for the dearest attempt" for total in ("0.31", "0.62", "0.93")])
    shown = plan(Study(study.evidence, None, load=lambda task, session: study.spec), ["R1", "R2"], ["S1"])
    _expect(problems, "the sum in the plan", [line for line in shown.splitlines() if line.startswith("Spent")],
            ["Spent: 0.93 USD at list prices so far, 0.31 for the dearest attempt."])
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
        "R1: driver claude_code, version 2.1.353, model claude-opus-5-5, effort medium",
        "R2: driver openhands, version 1.16.0, endpoint https://api.openai.com/v1, model openai/gpt-6-luna, effort medium",
        "75 agent runs (57 on the 16 tasks, 18 on the probes), 15 resolution runs with an agent, and 6 scripted repairs",
        "| S10 | 0 | 0 | 0 | 1, 2, 3 | 3 | 6 |", "| P2 | 0 | 0 | 0 | 1, 2, 3 | 6 | 0 |", "1,300 to 4,200 LLM calls, 2,700 at the average",
        "0.80 to 3.90 USD at OpenAI's list prices of 2026-12-24, 1.84 at the average") if part not in text]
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

    Here that is R2's key. In CI this checkout is shallow, so the seal cannot be checked either. selftest_openhands.py has
    the case in which nothing is missing (Amendment 25).
    """
    command = [sys.executable, str(Path(__file__).with_name("run_study.py")), "--runtime", "R2", "--work", str(work / "w")]
    without_key = {name: value for name, value in os.environ.items() if name != "LLM_API_KEY"}
    shallow = git(Path(__file__).parent, "rev-parse", "--is-shallow-repository")["stdout"].strip() == "true"
    expected = ["- R2: LLM_API_KEY is not set", *(["- The oracle refuses to run: this checkout is shallow"] if shallow else [])]
    problems: list[str] = []
    for name, options in (("a start", []), ("a check without a start", ["--check"]), ("a start with an amount", ["--stop-at-usd", "1"])):
        outcome = run([*command, *options], work, env=without_key)
        said = outcome["stdout"].splitlines()
        _expect(problems, name, (outcome["exit"], said[:1], [line.partition(", so")[0] for line in said[1:]], outcome["stderr"][-600:]),
                (PROBLEM, ["Nothing was started:"], expected, ""))
    outcome = run([*command, "--runtime", "R1", "R2", "--stop-at-usd", "1"], work, env=without_key)
    if outcome["exit"] == 0 or "--stop-at-usd knows the prices of R2 only" not in outcome["stderr"]:
        problems.append("an amount for a runtime without prices is accepted")
    inside = run([*command[:-1], str(Path(__file__).parent)], work, env=without_key)
    if "lies in a Git checkout" not in inside["stdout"]:
        problems.append("a work directory inside a Git checkout is accepted")
    return problems


PINS = {"model": "claude-opus-5-5", "version": "2.1.353", "effort": "medium"}
INIT = {"type": "system", "subtype": "init", "model": PINS["model"], "claude_code_version": PINS["version"]}
RESULT = {"type": "result", "subtype": "success", "is_error": False, "api_error_status": None, "result": "done"}
FAILED = {**RESULT, "is_error": True, "result": "API Error"}
R2_TARGET = {"endpoint": "https://api.invalid", "model": "openai/m", "effort": "medium"}


def _window(status: str) -> dict:
    return {"type": "rate_limit_event", "rate_limit_info": {"status": status, "resetsAt": 1797679200, "rateLimitType": "five_hour"}}


def signals_case(_work: Path) -> list[str]:
    """Only the named signals are a limit, and only if the run ended with an error (Amendment 12).

    On R2 a refused key counts like one (Amendment 15).
    """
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
        error = claude_code.runtime_error(status, init, data, limit, PINS, [])
        _expect(problems, f"R1, {name}", error and bool(error["limit"]), expected)
    _expect(problems, "R1, when the limit is lifted", claude_code.limit_signal(_window("rejected"))["resets_at"], "2026-12-19T11:20:00Z")
    for name, status, codes, metrics, expected in (
        ("a finished run", 0, [], {"execution_status": "finished", **R2_TARGET}, None),
        ("the step cap", 1, ["MaxIterationsReached"], {"execution_status": "error", **R2_TARGET}, None),
        ("HTTP 429", 1, ["LLMRateLimitError"], {}, True), ("an unavailable service", 1, ["LLMServiceUnavailableError"], {}, False),
        ("a refused key", 1, ["AuthenticationError"], {}, True), ("a refused key in other words", 1, ["LLMAuthenticationError"], {}, True),
        ("a model that is not there", 1, ["NotFoundError"], {}, False), ("a refused request", 1, ["LLMBadRequestError"], {}, False),
        ("a CLI that dies", 1, [], {}, False), ("a timeout", None, [], {}, False),
        ("another model", 0, [], {"execution_status": "finished", **R2_TARGET, "model": "x"}, False),
        ("another endpoint", 0, [], {"execution_status": "finished", **R2_TARGET, "endpoint": "https://other.invalid"}, False),
        ("another effort level", 0, [], {"execution_status": "finished", **R2_TARGET, "effort": "high"}, False),
    ):
        error = openhands.runtime_error(status, [{"code": c, "detail": "usage limit"} for c in codes], metrics, R2_TARGET, [])
        _expect(problems, f"R2, {name}", error and bool(error["limit"]), expected)
    os.environ["STUDY_CLAUDE"] = sys.executable
    try:
        argv = " ".join(load_driver("R1").argv({"config": []}))
    finally:
        del os.environ["STUDY_CLAUDE"]
    if "--model claude-opus-5-5 --effort medium " not in argv:
        problems.append(f"model and effort level are not passed: {argv}")
    return problems


def recorded_init(task: str) -> dict:
    """The init event of a drafting session: the same CLI, login and machine as a study run, with auto memory on."""
    with open(TASKS / task / "authoring/session-0.events.jsonl", encoding="utf-8", newline="\n") as stream:
        return claude_code.parse_stream(stream)[0]


def configuration_case(work: Path) -> list[str]:
    """An init event passes if nothing in it comes from the user or the machine, whatever the built-in lists hold."""
    problems: list[str] = []
    nothing = {"skills": set(), "agents": set()}
    drafted = sorted(p.parent.name for p in TASKS.glob("*/authoring"))
    _expect(problems, "recorded drafting sessions", len(drafted), 16)
    for task in drafted:
        init = recorded_init(task)
        _expect(problems, f"the session of {task}, which had auto memory on", claude_code.foreign(init, claude_code.SHELL_TOOLS, nothing),
                [f"memory path {init['memory_paths']['auto']}"])
    clean = {**recorded_init("S1"), "memory_paths": {}}
    plugin = {"name": "own", "path": "C:\\plugins\\own", "source": "own@market"}
    for name, changes, tools, defined, refused in (
        ("nothing foreign", {}, claude_code.SHELL_TOOLS, nothing, False),
        ("no memory_paths at all", {"memory_paths": None}, claude_code.SHELL_TOOLS, nothing, False),
        ("a run without a shell", {"tools": ["Edit", "Glob", "Grep", "Read", "Write"]}, claude_code.NO_SHELL_TOOLS, nothing, False),
        ("a new built-in skill", {"skills": [*clean["skills"], "new"]}, claude_code.SHELL_TOOLS, nothing, False),
        ("fewer built-in subagents", {"agents": clean["agents"][:2]}, claude_code.SHELL_TOOLS, nothing, False),
        # As on mini-win: 13 skills are synced from the account and not loaded, and one of them has a built-in name.
        ("synced skills that are not loaded", {}, claude_code.SHELL_TOOLS, {"skills": {"deep-research", "docx"}, "agents": set()}, False),
        ("synced skills that are loaded", {"skills": [*clean["skills"], "docx"]}, claude_code.SHELL_TOOLS,
         {"skills": {"deep-research", "docx"}, "agents": set()}, True),
        ("a subagent defined here", {"agents": [*clean["agents"], "critic"]}, claude_code.SHELL_TOOLS, {"skills": set(), "agents": {"critic"}}, True),
        ("a plugin", {"plugins": [*clean["plugins"], plugin]}, claude_code.SHELL_TOOLS, nothing, True),
        ("a plugin that did not load", {"plugin_errors": [{"plugin": "own@market"}]}, claude_code.SHELL_TOOLS, nothing, True),
        ("an MCP server", {"mcp_servers": [{"name": "own", "status": "connected"}]}, claude_code.SHELL_TOOLS, nothing, True),
        ("an MCP tool", {"tools": [*clean["tools"], "mcp__own__search"]}, claude_code.SHELL_TOOLS, nothing, True),
        ("a shell in a run without one", {}, claude_code.NO_SHELL_TOOLS, nothing, True),
        ("an output style", {"output_style": "Explanatory"}, claude_code.SHELL_TOOLS, nothing, True),
        ("an extra directory", {"additional_directories": ["C:\\notes"]}, claude_code.SHELL_TOOLS, nothing, True),
        ("an API key", {"apiKeySource": "user"}, claude_code.SHELL_TOOLS, nothing, True),
    ):
        _expect(problems, name, bool(claude_code.foreign({**clean, **changes}, tools, defined)), refused)
    # Where the definitions of this machine are looked for: the login's directory and the project.
    write_text(work / "config/skills/deploy/SKILL.md", "---\nname: ship it\n---\n")
    write_text(work / "config/skills/synced/a1b2/docx/SKILL.md", "---\nname: docx\n---\n")
    write_text(work / "config/skills/deploy/references/notes.md", "name: not a skill\n")
    write_text(work / "config/commands/release.md", "Release.\n")
    write_text(work / "project/.claude/agents/any-file.md", "---\nname:\ndescription: no name\n---\n")
    write_text(work / "project/.claude/agents/review.md", "---\r\nname: \"critic\"\r\n---\r\n")
    with _environment(CLAUDE_CONFIG_DIR=str(work / "config")):
        _expect(problems, "definitions found", claude_code.defined_here(work / "project"),
                {"skills": {"deploy", "ship it", "docx", "release"}, "agents": {"critic"}})
    runs = [{"runtime": "R1", "runner": "claude-code", "agents": {"t": {"metrics": {"listed": {"skills": skills, "subagents": None}}}}}
            for skills in (["a", "b"], ["a"], ["a", "b"])]
    _expect(problems, "built-in lists in the results tables", tables.not_in_every_run(runs), ["R1 skills b (2 of 3 runs)"])
    return problems


# Stands in for the `claude` CLI: notes what it was given and answers with the init event next to it. Like the real one, it
# leaves the output of a command in the folder for temporary files.
CLI = """import json, os, pathlib, sys, tempfile
here = pathlib.Path(__file__).parent
if "--version" in sys.argv:
    sys.exit(print("2.1.353 (Claude Code)"))
output = pathlib.Path(tempfile.gettempdir(), "claude", "project", "session", "tasks", "command.output")
output.parent.mkdir(parents=True, exist_ok=True)
output.write_text("what the agent saw", encoding="utf-8")
seen = {"environment": dict(os.environ), "argv": sys.argv[1:], "prompt": sys.stdin.read(), "temp": tempfile.gettempdir()}
(here / "seen.json").write_text(json.dumps(seen), encoding="utf-8")
print((here / "init.json").read_text(encoding="utf-8").replace("\\n", " "))
print(json.dumps({"type": "result", "subtype": "success", "is_error": False, "num_turns": 1}))
"""


@contextlib.contextmanager
def _environment(**variables):
    saved = {name: os.environ.get(name) for name in variables}
    os.environ.update(variables)
    try:
        yield
    finally:
        for name, value in saved.items():
            os.environ.pop(name, None) if value is None else os.environ.update({name: value})


def stand_in_claude(folder: Path) -> Path:
    """The launcher of a program that says it is the pinned Claude Code."""
    program, launcher = folder / "fake.py", folder / ("claude.cmd" if os.name == "nt" else "claude")
    write_text(program, CLI)
    write_text(launcher, f'@"{sys.executable}" "{program}" %*\r\n' if os.name == "nt" else
               f'#!/bin/sh\nexec "{sys.executable}" "{program}" "$@"\n')
    launcher.chmod(0o755)
    return launcher


def claude_driver_case(work: Path) -> list[str]:
    """R1's driver from the prompt to its result: what the CLI gets, and which runs are refused."""
    launcher = stand_in_claude(work / "cli")
    write_text(work / "config/skills/synced/a1b2/docx/SKILL.md", "---\nname: docx\n---\n")
    root, seen = work / "w/run/project", work / "cli/seen.json"
    root.mkdir(parents=True)
    temp = work / "temp"
    temp.mkdir()
    clean = {**recorded_init("S1"), "memory_paths": {}}
    problems: list[str] = []
    with _environment(STUDY_CLAUDE=str(launcher), CLAUDE_CONFIG_DIR=str(work / "config"), ANTHROPIC_API_KEY="unrelated-key",
                      STUDY_FIXTURE_TOKEN=SECRET, CLAUDECODE="1", CLAUDE_CODE_ENTRYPOINT="cli",
                      TMPDIR=str(temp), TEMP=str(temp), TMP=str(temp)):
        driver = load_driver("R1")

        def start(init: dict) -> dict:
            write_json(work / "cli/init.json", init)
            seen.unlink(missing_ok=True)
            return driver.run({"root": str(root), "out": str(work / "out"), "config": [], "prompt": "Fix it.\n",
                               "env": {name: value for name, value in os.environ.items() if name.upper() in MACHINE_VARIABLES}})

        _expect(problems, "the installation", driver.problem(work / "w"), None)
        outcome = start(clean)
        _expect(problems, "a clean run", (outcome["exit"], outcome.get("runtime_error")), (0, None))
        _expect(problems, "recorded lists", outcome["metrics"].get("listed"),
                {"skills": clean["skills"], "subagents": clean["agents"], "plugins": [p["name"] for p in clean["plugins"]]})
        _expect(problems, "recorded definitions of the machine", outcome["metrics"].get("defined_here"), {"skills": ["docx"], "agents": []})
        given = read_json(seen)
        _expect(problems, "the prompt", given["prompt"], "Fix it.\n")
        own = {name: value for name, value in given["environment"].items() if name.upper().startswith(("CLAUDE", "DISABLE", "ANTHROPIC", "STUDY"))}
        _expect(problems, "what the CLI gets besides the allowlist", own, {
            "CLAUDE_CONFIG_DIR": str(work / "config"), "CLAUDE_CODE_DISABLE_AUTO_MEMORY": "1", "DISABLE_AUTOUPDATER": "1"})
        _expect(problems, "its folder for temporary files, and whether it is still there", (given["temp"], Path(given["temp"]).exists()),
                (str(work / "out/tmp"), False))
        _expect(problems, "what a run leaves in the temp folder of the machine", [path.name for path in temp.iterdir()], [])
        with mock.patch.object(claude_code, "open_git_bash", side_effect=[["bash.exe"], []]):
            noted = start(clean)["metrics"].get("git_bash")
        _expect(problems, "a Git Bash that was open at the start", noted, {"start": ["bash.exe"], "end": []} if os.name == "nt" else None)
        for name, init in (("memory path", {**clean, "memory_paths": {"auto": "C:\\config\\projects\\p\\memory\\"}}),
                           ("docx from the skills", {**clean, "skills": [*clean["skills"], "docx"]}),
                           ("version", {**clean, "claude_code_version": "2.1.354"})):
            error = start(init).get("runtime_error") or {}
            _expect(problems, f"a run with another {name}", (error.get("code"), name in error.get("detail", ""), error.get("limit")),
                    (NOT_PINNED, True, None))
        write_text(work / "w/AGENTS.md", "Prefer short names.\n")
        error = start(clean).get("runtime_error") or {}
        _expect(problems, "instructions above the project", (error.get("code"), seen.exists()), (NOT_PINNED, False))
        if "AGENTS.md" not in (driver.problem(work / "w") or ""):
            problems.append("the runner would start below a directory with instructions")
    return problems


def git_bash_case(work: Path) -> list[str]:
    """On Windows, the driver sees whether a Git Bash is open (Amendment 17). Elsewhere there is nothing to see.

    CI runs this twice: in a Git Bash, like the whole self-test, and from PowerShell, as the runner starts on mini-win.
    """
    if os.name != "nt":
        return []
    problems: list[str] = []

    def observe(name: str, expected: bool) -> None:
        found = claude_code.open_git_bash()
        if found is None or ("bash.exe" in found) != expected:
            problems.append(f"{name}: expected {'an open one' if expected else 'none'}, observed {found}")

    inside = "MSYSTEM" in os.environ
    observe(f"at the start, self-test inside a Git Bash: {inside}", inside)
    bash = Path(run(["git", "--exec-path"], work)["stdout"].strip()).parents[2] / "usr/bin/bash.exe"
    with subprocess.Popen([str(bash), "-c", "echo open; read line"], stdin=subprocess.PIPE, stdout=subprocess.PIPE) as other:
        other.stdout.readline()  # now it is open, and it stays so until its input ends
        observe("while another one is open", True)
    observe("after the other one has ended", inside)
    return problems


def git_bash_table_case(_work: Path) -> list[str]:
    """The results tables name every agent run that started or ended while a Git Bash was open."""
    none, shell = {"start": [], "end": []}, ["bash.exe"]
    records = [{"task": task, "repetition": 1, "attempt": attempt, **more, "agents": {"t": {"metrics": {"git_bash": noted} if noted else {}}}}
               for attempt, (task, noted, more) in enumerate((
                   ("S1", none, {}), ("S2", {"start": shell, "end": shell}, {}), ("S3", {"start": [], "end": shell}, {}),
                   ("S4", {"start": None, "end": []}, {}), ("S10", {"start": shell, "end": []}, {"resolution": "r1"}), ("C1", None, {})), 1)]
    problems: list[str] = []
    _expect(problems, "runs that the tables name", tables.git_bash_open(records), [
        "S2, repetition 1, attempt 2, t (start, end)", "S3, repetition 1, attempt 3, t (end)", "S4, repetition 1, attempt 4, t (start not known)",
        "S10 r1 run, repetition 1, attempt 5, t (start)"])
    return problems


def openhands_case(work: Path) -> list[str]:
    """What R2's driver refuses, without the CLI. selftest_openhands.py shows the same with the real one."""
    problems: list[str] = []
    write_text(work / "models.html", "<td>MODEL VERSION</td><td>M-1-0101</td>")
    pins = {"version": "1.16.0", **R2_TARGET, "canonical_name": "openai/m", "documented_version": "M-1-0101",
            "documentation": (work / "models.html").as_uri()}
    for name, changes, expected in (("the pinned version", {}, True), ("a newer version", {"documented_version": "M-1-0202"}, False),
                                    ("no such page", {"documentation": (work / "none.html").as_uri()}, None), ("open pins", {"documentation": None}, None)):
        _expect(problems, f"documentation, {name}", openhands.documented({**pins, **changes})["named"], expected)
    for name, key, changes, part in (
        ("open pins", SECRET, {"endpoint": None, "canonical_name": None}, "not pinned yet: endpoint, canonical_name"),
        ("no key", "", {}, "LLM_API_KEY is not set"), ("the line break of the key's file", f"{SECRET}\n", {}, "LLM_API_KEY has a space, a line break"),
        ("another CLI", SECRET, {}, "the study pins 1.16.0"),
    ):
        with _environment(STUDY_OPENHANDS=sys.executable, LLM_API_KEY=key):
            said = openhands.OpenHandsDriver(**{**pins, **changes}).problem() or ""
        if part not in said or SECRET in said:
            problems.append(f"R2 with {name}: {said}")
    with _environment(STUDY_OPENHANDS=sys.executable, LLM_API_KEY=SECRET):
        for name, quoted in (("one line", b"fixture-" + 17 * b"*" + b"6789"), ("two lines", b"fixture-" + 9 * b"*" + b"\r\n" + 8 * b"*" + b"6789")):
            _expect(problems, f"a refused key as OpenAI quotes it, in {name}", redact(b"provided: " + quoted + b". You"),
                    f"provided: {REMOVED}. You".encode())
        error = openhands.OpenHandsDriver(**{**pins, "documented_version": "M-1-0202"}).run(
            {"root": str(work), "out": str(work / "out"), "prompt": "Fix it.\n", "env": {}})["runtime_error"]
    _expect(problems, "a run after the model has moved on", (error["code"], "does not name M-1-0202" in error["detail"], (work / "out/stdout.txt").exists()),
            (NOT_PINNED, True, False))
    project = work / "project"
    clean = {"skills": {"agents": str(project / "AGENTS.md")}, "hooks": [], "tools": sorted(openhands.TOOLS), "subagents": sorted(openhands.SUBAGENTS)}
    for name, changes, refused in (
        ("the project's own instructions", {}, 0), ("a skill of the user", {"skills": {"docx": str(work / "home/.agents/skills/docx/SKILL.md")}}, 1),
        ("a skill without a source", {"skills": {"docx": None}}, 1), ("a hook", {"hooks": ["echo at stop"]}, 1),
        ("a tool of an MCP server", {"tools": ["MCP think", "think"]}, 1), ("a subagent of the user", {"subagents": ["bash-runner", "critic"]}, 1),
    ):
        _expect(problems, f"R2 with {name}", len(openhands.foreign({**clean, **changes}, project)), refused)
    runs = [{"runtime": "R2", "runner": "openhands-cli", "agents": {"t": {"metrics": {"listed": {**clean, "answers": [answer]}}}}}
            for answer in ("m fp-1", "m fp-1", "m fp-2")]
    _expect(problems, "a new model behind the endpoint in the results tables", tables.not_in_every_run(runs),
            ["R2 answers m fp-1 (2 of 3 runs)", "R2 answers m fp-2 (1 of 3 runs)"])
    return problems


def leftovers_case(work: Path) -> list[str]:
    """What cannot be deleted is named, everything else goes, and the next call finishes."""
    write_text(work / "attempt/agents/t/events.jsonl", "{}\n")
    write_text(work / "attempt/held/file.txt", "x\n")
    held = work / "attempt/held/file.txt"
    with open(held, encoding="utf-8"):  # Windows does not delete an open file
        if os.name != "nt":
            held.parent.chmod(0o500)
        left = discard(work / "attempt")
    problems = [] if str(held) in left else [f"the held file is not named: {left}"]
    _expect(problems, "what is still there", [p.name for p in (work / "attempt").rglob("*") if p.is_file()], ["file.txt"])
    held.parent.chmod(0o700)
    _expect(problems, "the second call", (discard(work / "attempt"), (work / "attempt").exists()), ([], False))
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
    "study: a stop at a chosen amount of money": spending_case,
    "study: which repetitions and resolution runs are missing": rules_case,
    "study: plan of the full study, one runner at a time": plan_case,
    "study: the command refuses while something is missing": refusal_case,
    "drivers: only the named signals are a limit": signals_case,
    "drivers: R1 shows nothing of the user's or the machine's configuration": configuration_case,
    "drivers: R1 from the prompt to the result": claude_driver_case,
    "drivers: R1 notes an open Git Bash on Windows": git_bash_case,
    "results tables: runs with an open Git Bash": git_bash_table_case,
    "drivers: R2 refuses what is not pinned": openhands_case,
    "study: files that cannot be deleted are named": leftovers_case,
    "drivers: a hanging CLI is ended and keeps its trajectory": cut_off_cli_case,
    "study: a file named nul": odd_files_case,
}
