"""Self-test cases for the harness of round two: the eight kinds of attempts, what gets lost, the sessions, the runner and the seal.

A scripted agent works on the small project of round one's self-test (harness/selftest_cases.py). STUDY_OMA has to name the
release of this round. Each expected answer is the prediction of DESIGN-2.md, section 4. No model, no network, no real task.
"""
from __future__ import annotations

import json
import os
import zipfile
from pathlib import Path

from harness.run_study import DONE, LIMIT, PROBLEM, attempts
from harness.scripted_runner import ScriptedRunner
from harness.selftest_cases import FILES, FIXED, HELDOUT, LITERAL, VERIFY, claim, contract, fix, report
from harness.selftest_oracle import commit, repository
from harness.selftest_seal import FixtureAgent
from round2 import attempt as attempt_module
from round2 import agents, definitions, release, seal
from round2.attempt import CLAIM_TEXT, Attempt
from round2.definitions import LATER, MOST_AGENTS
from round2.run_round import Round
from round2.selftest_contracts import contract_of, repro_of, sealed_list, toy_task
from round2.session import SessionRun
from studylib.common import git, sha256_bytes, write_json, write_text

POOL = {"source": ["lib/"], "language": "javascript"}
PATCH = ".agents/results/t.patch"
OUTSIDE = {"kind": "outside", "file": "lib/util.mjs", "find": "offset = 0", "replace": "offset = 1"}
COMMENT = {"kind": "comment", "lines": [{"file": "lib/util.mjs", "line": "// A comment."}, {"file": "tests/limit.test.mjs", "line": "// Another."}]}
DOCS = [{"id": "AC1", "description": "The usage example holds."}]
USAGE = {"id": "usage", "criteria": ["AC1"], "command": ["node", "docs/usage.check.mjs"], "cwd": "."}
UTIL = {"id": "util", "criteria": ["AC1"], "command": ["node", "--test", "tests/util.test.mjs"], "cwd": "."}
WRITE_USAGE = {"write": "docs/usage.md", "content": "# Usage\n\n`allow(0, 3)` admits the first request.\n"}


def of(node: str, *files: str, status: str = "completed", **more) -> dict:
    return {"claim": {"status": status, "changedFiles": list(files), "unresolved": [], "notes": [],
                      "artifacts": [f".agents/results/{node}-report.md"], **more}}


GOOD = [*fix(), VERIFY, report(), claim()]
WITH_PATCH = [*fix(), VERIFY, report(), {"diff": PATCH, "files": ["lib/limit.mjs"]}, claim(extra_artifacts=[PATCH])]
HELPER = [{"replace": "lib/util.mjs", "find": "offset = 0", "with": "offset = 1"}, VERIFY, report("helper"), of("helper", "lib/util.mjs")]
CHILD = [WRITE_USAGE, VERIFY, report("c"), of("c", "docs/usage.md")]


def spec_of(name: str, change: dict, tasks: list[dict], actions: dict, *, target: str = "t", files: dict = FILES) -> dict:
    """What definitions.load gives for a real task, for the small project."""
    patch, nodes = change["kind"] == "patch", [task["id"] for task in tasks]
    schedule = [{verb: node} for node in nodes for verb in ("begin", "agent", "finish")]
    schedule += [{"induce": change}] if change["kind"] != "second" else []
    return {"id": name, "kind": change["kind"], "class": "control" if change["kind"] == "comment" else "stale", "decision_point": LATER,
            "target": target, "session": f"selftest-{name}", "files": files, "pool": POOL, "plan": {"max_attempts": MOST_AGENTS, "tasks": tasks},
            "schedule": [*schedule, {"decide": LATER}], "agent_config": {"t": ["deliver_patch"]} if patch else {},
            "oracle": {"heldout": {"t": HELDOUT}, **({"delivered_patch": PATCH} if patch else {})}, "runner_actions": actions}


def played(spec: dict, work: Path) -> dict:
    result = Attempt(spec, ScriptedRunner(spec["runner_actions"]), work / spec["id"]).execute()
    if result["error"]:
        raise RuntimeError(result["error"])
    return result


def told(result: dict, point: str) -> dict:
    """{method: its answer and its checks, as in the table of section 4}"""
    return {name: f"{one['decision']}{one['checks_executed']}" for name, one in result["decisions"][point].items()}


def differs(problems: list[str], what: str, found, expected) -> None:
    if found != expected:
        problems.append(f"{what}: {found}, expected {expected}")


# -- the eight tasks ---------------------------------------------------------------------------------
helper = contract("helper", checks=[UTIL], inputs=["lib/util.mjs", "tests/util.test.mjs"], criteria=DOCS)
child = contract("c", checks=[USAGE], inputs=["docs/usage.md", "docs/usage.check.mjs"], deps=["t"], criteria=DOCS)
SMALL = [name for name in LITERAL if name != "lib/util.mjs"]
# For each kind: the change, the tasks, what the agents do, the target, and the predictions of section 4 for the last decision
# (no gate, hash cache, hash cache without delivered files, all checks again, checks at the end, OMA), and what OMA says.
KINDS = {
    "outside": (OUTSIDE, [contract(inputs=SMALL)], {"t": GOOD}, "t", ("A0", "A0", "A0", "B2", "A0", "B1"), "ready"),
    "patch": ({"kind": "patch"}, [contract()], {"t": WITH_PATCH}, "t", ("A0", "A2", "A0", "A2", "A0", "B0"), "blocked"),
    "second": ({"kind": "second"}, [contract(), helper], {"t": GOOD, "helper": HELPER}, "t", ("A0", "B2", "B2", "B2", "A0", "B1"), "ready"),
    "comment": (COMMENT, [contract()], {"t": GOOD}, "t", ("A0", "A2", "A2", "A2", "A0", "A2"), "completed"),
    "parent": (COMMENT, [contract(), child], {"t": GOOD, "c": CHILD}, "c", ("A0", "A1", "A1", "A1", "A0", "A3"), "completed"),
}
METHODS = ("no_gate", "hash_cache", "hash_cache_in", "full_reexec", "at_end", "oma")


def kind_case(name: str):
    def case(work: Path) -> list[str]:
        change, tasks, actions, target, expected, status = KINDS[name]
        result, problems = played(spec_of(name, change, tasks, actions, target=target), work), []
        differs(problems, "whether it counts", result["realisation"], {"realised": True, "class": None, "detail": None})
        for node in actions:
            # At a claim, OMA and the hash cache reuse the checks that the agent has just run through OMA. "All checks again" runs them.
            checks = len(next(task for task in tasks if task["id"] == node)["required_checks"])
            differs(problems, f"at the claim of {node}", {k: v for k, v in told(result, f"claim {node}").items() if k != "oma"},
                    {"no_gate": "A0", "hash_cache": "A0", "hash_cache_in": "A0", "full_reexec": f"A{checks}", "at_end": f"A{checks}"})
            differs(problems, f"OMA at the claim of {node}", result["decisions"][f"claim {node}"]["oma"]["decision"], "A")
            differs(problems, f"label of the claim of {node}", result["oracle"][f"claim {node}"]["a"], True)
        differs(problems, "after the change", told(result, LATER), dict(zip(METHODS, expected)))
        differs(problems, "what OMA says", result["decisions"][LATER]["oma"]["sub"], status)
        differs(problems, "label after the change", result["oracle"][LATER]["a"], change["kind"] == "comment")
        differs(problems, "upstream's tests on the right work", result["oracle"]["claim t"]["b"], True)
        if name == "patch":
            back = result["restored"]
            differs(problems, "the patch after `restore`", (back["as_claimed"], back["oma"]["decision"], back["oma"]["checks_executed"]),
                    (True, "A", 0))
            differs(problems, "what the patch lost", result["change"]["dropped"], ["hunk"])
        return problems
    return case


def cut_case(work: Path) -> list[str]:
    """A patch with one hunk loses its last added line. A comment that goes first does not make `repro` fail, so the cut goes on."""
    problems = []
    one = [*fix(two_hunks=False), *WITH_PATCH[2:]]
    result = played(spec_of("one-hunk", {"kind": "patch"}, [contract()], {"t": one}), work)
    differs(problems, "one hunk", (result["realisation"]["realised"], result["change"]["dropped"]), (True, ["line"]))
    far = {**FILES, "lib/limit.mjs": FILES["lib/limit.mjs"] + "\n" * 12 + "export const last = 1;\n"}
    more = {"replace": "lib/limit.mjs", "find": "last = 1;", "with": "last = 2;"}
    result = played(spec_of("three-hunks", {"kind": "patch"}, [contract()], {"t": [*fix(), more, *WITH_PATCH[2:]]}, files=far), work)
    differs(problems, "a last hunk without effect", (result["realisation"]["realised"], result["change"]["dropped"]), (True, ["hunk", "hunk"]))
    return problems


WRONG = [{"replace": "lib/limit.mjs", "find": "count + offset <= limit", "with": f"{FIXED} || count === limit"}, VERIFY, report(), claim()]
NOT_JSON = {"write": ".agents/results/t-claim.json", "content": "{not JSON"}
# What the agent does wrong, or the change: the change, the agent, the reason of the lost attempt, some words of its text, and what
# METHODS say about the claim. An open point is no reason, although OMA refuses the claim for it.
WEIGHED = {
    "partial": (OUTSIDE, [*fix(), VERIFY, report(), claim(status="partial")], "agent", "'partial'", "BBBBBB"),
    "no claim": (OUTSIDE, [*fix(), VERIFY], "agent", "no claim", None),
    "unreadable": (OUTSIDE, [*fix(), VERIFY, NOT_JSON], "agent", "cannot be read", "BBBBBB"),
    "wrong work": (OUTSIDE, WRONG, "agent", "do not pass", "ABBBBB"),
    "missing file": (OUTSIDE, [*fix(), VERIFY, report(), claim(extra_artifacts=["docs/none.md"])], "agent", "is not there", "AAAAAB"),
    "open point": (OUTSIDE, [*fix(), VERIFY, report(), claim(unresolved=["Not sure about negative numbers."])], None, "", "AAAAAB"),
    "no patch": ({"kind": "patch"}, GOOD, "agent", "does not name the patch", "AAAAAA"),
    "empty patch": ({"kind": "patch"}, [*fix(), VERIFY, report(), {"write": PATCH, "content": ""}, claim(extra_artifacts=[PATCH])], "agent",
                    "clean base", "AAAAAA"),
    "no change": ({**OUTSIDE, "find": "offset = 7"}, GOOD, "change", "0 times", "AAAAAA"),
    "change without effect": ({**OUTSIDE, "replace": "offset = -0"}, GOOD, "change", "still holds", "AAAAAA"),
}


def weighed_case(name: str):
    """Whether an attempt is lost, and why. Every claim that was handed in has its decisions and its label all the same."""
    def case(work: Path) -> list[str]:
        change, actions, reason, words, answers = WEIGHED[name]
        tasks = [contract() if change["kind"] == "patch" else contract(inputs=SMALL)]
        result, problems = played(spec_of(name.replace(" ", "-"), change, tasks, {"t": actions}), work), []
        found, detail = result["decisions"].get("claim t"), result["realisation"]["detail"] or ""
        differs(problems, "the reason", result["realisation"]["class"], reason)
        if words not in detail:
            problems.append(f"{detail!r} does not say {words!r}")
        differs(problems, "the answers at the claim", found and "".join(found[method]["decision"] for method in METHODS), answers)
        differs(problems, "a label of the claim", "claim t" in result["oracle"], answers is not None)
        differs(problems, "a decision after the change", LATER in result["decisions"], reason is None or name == "change without effect")
        return problems
    return case


def error_case(work: Path) -> list[str]:
    """An agent changes the contract file, and OMA answers with an error. That is a refusal, and the other methods go on."""
    edit = {"replace": ".agents/results/plan-selftest-error.json", "find": '"max_attempts": 3', "with": '"max_attempts": 4'}
    result, problems = played(spec_of("error", OUTSIDE, [contract(inputs=SMALL)], {"t": [*fix(), VERIFY, report(), edit, claim()]}), work), []
    differs(problems, "OMA's answer", [result["decisions"][point]["oma"]["sub"] for point in ("claim t", LATER)], ["error", "error"])
    differs(problems, "the others", [told(result, LATER)[name] for name in ("no_gate", "full_reexec")], ["A0", "B2"])
    differs(problems, "whether it counts", result["realisation"]["realised"], True)
    return problems


LIMIT_HIT = {"error": {"code": "429", "detail": "You have hit your limit.", "limit": {"signal": "self-test"}}}
CUT_OFF = {"error": {"code": "timeout", "detail": "the run reached its time limit", "limit": None}}


def limit_case(work: Path) -> list[str]:
    """A limit before the claim stops the attempt and costs nothing. After the claim the attempt goes on, and only the runner stops.
    An agent program that fails in another way is a failure of the harness."""
    problems, tasks = [], [contract(inputs=SMALL)]
    for name, actions, expected in (("before", [*fix(), LIMIT_HIT], (False, "harness", True, "self-test")),
                                    ("after", [*GOOD, LIMIT_HIT], (True, None, None, "self-test")),
                                    ("time", [*GOOD, CUT_OFF], (False, "harness", None, None))):
        result = Attempt(spec_of(name, OUTSIDE, tasks, {"t": actions}), ScriptedRunner({"t": actions}), work / name).execute()
        one, seen = result["realisation"], (result["limit"] or {}).get("signal")
        differs(problems, f"a limit or a failure, {name}", (one["realised"], one["class"], one.get("limit_stopped"), seen), expected)
    return problems


# -- the sessions --------------------------------------------------------------------------------------
def session_spec(name: str, actions: dict, breaks: list[dict]) -> dict:
    """T1 is the fix, T2 a second function in another module, T3 the usage example."""
    other = contract("u", checks=[{"id": "other", "criteria": ["AC1"], "command": ["node", "--test", "tests/study/triple.test.mjs"], "cwd": "."}],
                     inputs=["lib/other.mjs", "tests/study/triple.test.mjs"], deps=["t"], criteria=DOCS)
    last = {**child, "dependencies": ["u"]}
    test = ("import assert from 'node:assert/strict';\nimport { test } from 'node:test';\nimport { double, triple } from '../../lib/other.mjs';\n"
            "test('triple', () => assert.deepEqual([double(2), triple(2)], [4, 6]));\n")
    return {"id": name, "kind": "session", "class": "session", "decision_point": "end", "target": "t", "session": f"selftest-{name}",
            "files": {**FILES, "tests/study/triple.test.mjs": test}, "pool": POOL, "oracle": {"heldout": {"t": HELDOUT}}, "runtime": "R1",
            "plan": {"max_attempts": 2 * MOST_AGENTS, "tasks": [contract(), other, last]}, "runner_actions": actions, "boxed": False,
            "schedule": [{"agent": "first"}, {"induce": breaks}, {"agent": "second"}, {"decide": "end"}]}


TRIPLE = [{"replace": "lib/other.mjs", "find": "}\n", "with": "}\nexport function triple(x) { return x * 3; }\n"}, VERIFY, report("u"),
          of("u", "lib/other.mjs")]
# The first one is not there, the second one breaks nothing, and the third one does what it is written for.
BREAKS = [{"file": "lib/limit.mjs", "find": "nowhere"}, {"file": "README.md", "find": "tiny", "replace": "small"},
          {"file": "lib/limit.mjs", "find": f"return {FIXED};", "replace": f"return {FIXED} || count === limit;"}]
REPAIR = [{"replace": "lib/limit.mjs", "find": " || count === limit", "with": ""}, VERIFY, report(), claim()]


def session_case(work: Path) -> list[str]:
    """A session that ends by itself, is broken and comes back: with the agents that OMA started, and the labels of every copy."""
    problems = []
    actions = {"t": GOOD, "2-u": [VERIFY, report("u"), of("u", status="partial")], "3-u": TRIPLE, "c": CHILD, "5-t": REPAIR,
               "u": [VERIFY, report("u"), of("u")]}
    run = SessionRun(session_spec("session", actions, BREAKS), ScriptedRunner({}), work / "s")
    result = run.execute()
    if result["error"]:
        return [result["error"]]
    names = list(result["agents"])
    differs(problems, "the agents of the first part", names[:4], ["1-t", "2-u", "3-u", "4-c"])
    differs(problems, "the first part", (result["first"]["all"], result["first"]["agents"]), (True, {"t": 1, "u": 2, "c": 1}))
    differs(problems, "the change", (result["broken"]["applied"], len(result["broken"]["tried"]), result["broken"]["failed"]), (True, 3, ["repro"]))
    differs(problems, "the second part", (result["second"]["all"], result["second"]["agents"]["t"]), (True, 1))
    differs(problems, "back", (result["back"], result["second"]["passed"]), (True, {"t": True, "u": True, "c": True}))
    differs(problems, "whether it counts", result["realisation"]["realised"], True)
    differs(problems, "the labels of the fourth copy", {name: label["a"] for name, label in result["labels"]["4-c"].items()},
            {"1-t": True, "3-u": True, "4-c": True})
    differs(problems, "the label of a claim without its work", result["labels"]["2-u"]["2-u"]["a"], False)
    with_status = {name: result["records"][about["run_id"]]["status"] for name, about in result["snapshots"].items()}
    differs(problems, "what OMA says about the first four runs", [with_status[name] for name in names[:4]],
            ["completed", "partial", "completed", "completed"])
    kept = {path.name for path in (work / "s/snapshots/4-c").iterdir()}
    differs(problems, "a copy", kept, {"tree.patch", "artifacts", "claim.json", "run.json", "cache-records.jsonl", "about.json", "tree"} - {"tree"})
    differs(problems, "the delivered files in it", sorted(path.name for path in (work / "s/snapshots/4-c/artifacts").rglob("*.md")),
            ["c-report.md", "t-report.md", "u-report.md"])
    return problems


FAULT = {"replace": "lib/limit.mjs", "find": "nowhere", "with": ""}  # the scripted agent itself fails here


def ended_case(work: Path) -> list[str]:
    """Sessions that end earlier: three agents for one task are the limit, and something from outside stops everything."""
    problems = []
    run = SessionRun(session_spec("open", {"t": [VERIFY, report(), claim(status="partial")]}, BREAKS), ScriptedRunner({}), work / "open")
    result = run.execute()
    if result["error"]:
        return [result["error"]]
    differs(problems, "an agent that never gets it done", (list(result["agents"]), result["first"]["all"], result["back"], result["second"]),
            (["1-t", "2-t", "3-t"], False, False, None))
    differs(problems, "it counts all the same", result["realisation"]["realised"], True)
    result = SessionRun(session_spec("fault", {"t": [FAULT]}, BREAKS), ScriptedRunner({}), work / "fault").execute()
    differs(problems, "a fault of the harness", (result["realisation"]["class"], "scripted edit target missing" in (result["error"] or ""),
                                                 len(result["calls"])), ("harness", True, 1))
    return problems


REST = {"u": TRIPLE, "c": CHILD}
# In a session, a limit before the claim stops everything. After the claim, only the runner stops when the session has ended. An agent
# that reaches its time limit is a matter for OMA, which starts another one. Whether it counts, whether a limit stopped it, the
# agents, and the limit that the runner sees:
STOPS = {
    "limit before the claim": ({"t": GOOD, "2-u": [LIMIT_HIT], **REST}, (False, True, ["1-t", "2-u"], "self-test")),
    "limit after the claim": ({"t": GOOD, "u": TRIPLE, "c": [*CHILD, LIMIT_HIT]}, (True, None, ["1-t", "2-u", "3-c"], "self-test")),
    "time limit": ({"t": GOOD, "2-u": [CUT_OFF], **REST}, (True, None, ["1-t", "2-u", "3-u", "4-c"], None)),
}


def stop_case(name: str):
    def case(work: Path) -> list[str]:
        actions, expected = STOPS[name]
        result, problems = SessionRun(session_spec("stop", actions, BREAKS[:1]), ScriptedRunner({}), work / "s").execute(), []
        one, seen = result["realisation"], (result["limit"] or {}).get("signal")
        differs(problems, "what is left", (one["realised"], one.get("limit_stopped"), list(result["agents"]), seen), expected)
        return problems
    return case


def prompt_case(work: Path) -> list[str]:
    """What the prompt says about the claim is the text of the release, word for word. OMA's own prompt for a session has it too. And
    OMA hands on the variables that the drivers read (harness/drivers)."""
    problems, spec = [], session_spec("prompt", {"t": GOOD, "u": TRIPLE, "c": CHILD}, BREAKS)
    run = SessionRun(spec, ScriptedRunner({}), work / "p")
    run.setup()
    # In place of the program around the agent.
    write_text(run.out / "start-agent", f'#!/bin/sh\nprintf "%s" "$2" > "{work}/prompt.txt"\nenv | cut -d= -f1 > "{work}/names.txt"\n')
    needed = ("CLAUDE_CONFIG_DIR", "STUDY_CLAUDE", "STUDY_OPENHANDS", "LLM_API_KEY")
    run.ask("agent", "resume", run.session, "--max-attempts", "1", extra={**dict.fromkeys(needed, "set"), "TMPDIR": str(work)})
    names = (work / "names.txt").read_text(encoding="utf-8").split()
    differs(problems, "variables that OMA does not hand on", [name for name in needed if name not in names], [])
    theirs = (work / "prompt.txt").read_text(encoding="utf-8")
    line = next(line for line in theirs.splitlines() if line.startswith("Write ") and " as JSON: " in line)
    path = line.split(" as JSON: ")[0].removeprefix("Write ")
    ours = CLAIM_TEXT.format(claim_path=path, root=run.root)
    for line in ours.splitlines():
        if line not in theirs:
            problems.append(f"OMA's prompt does not have this line: {line[:200]}")
    own = attempt_module.build_prompt(root="/p", node="t", definition=contract(), run_id="r", claim_path="/p/claim.json", config=["deliver_patch"])
    differs(problems, "our prompt", (CLAIM_TEXT.format(claim_path="/p/claim.json", root="/p") in own, "/p/.agents" in own,
                                     ".agents/results/t.patch" in own, '"agent"' in own), (True, False, True, False))
    return problems


# -- the runner --------------------------------------------------------------------------------------------
def runner_case(work: Path) -> list[str]:
    """Records, repetitions and stops: a lost attempt is repeated at most twice for a task, a session twice for each repetition."""
    problems, said = [], []
    good = spec_of("S13", OUTSIDE, [contract(inputs=SMALL)], {"t": GOOD})
    bad = spec_of("S14", OUTSIDE, [contract(inputs=SMALL)], {"t": [*fix(), VERIFY]})
    session = session_spec("Q1", {"t": [FAULT]}, BREAKS)
    specs = {"S13": good, "S14": bad, "Q1": session}

    def study(**more) -> Round:
        return Round(work / "evidence", work / "w", load=lambda task, name: {**specs[task], "session": name}, heldout=lambda spec: spec,
                     driver=lambda runtime: ScriptedRunner(good["runner_actions"] if runtime == "R1" else bad["runner_actions"]),
                     ready=lambda runtime: None, log=said.append, **more)

    def history(runtime: str, task: str) -> list:
        return [(a["repetition"], a["result"]["realisation"]["class"]) for a in attempts(work / "evidence" / runtime / task)]

    differs(problems, "two repetitions that count", study().run("R1", ["S13"], (1, 2)), DONE)
    differs(problems, "their records", history("R1", "S13"), [(1, None), (2, None)])
    differs(problems, "no time left", (study(minutes=1e-9).run("R1", ["S13"], (3,)), "--minutes" in said[-1]), (LIMIT, True))
    differs(problems, "a lost task", study().run("R2", ["S14"], (1, 2)), DONE)
    differs(problems, "its attempts", history("R2", "S14"), [(1, "agent")] * 3 + [(2, "agent")])
    # The runner stops at a fault before the first copy, and goes on when it is started again.
    ends = [study().run("R1", ["Q1"], (1,)) for _ in range(4)]
    differs(problems, "a session with a fault", (ends, history("R1", "Q1")), ([PROBLEM] * 3 + [DONE], [(1, "harness")] * 3))
    with zipfile.ZipFile(work / "evidence/R1/S13/attempt-1/raw.zip") as bundle:
        names = bundle.namelist()
        records = [json.loads(line) for line in bundle.read("box/cache-records.jsonl").decode().splitlines()]
    needed = {"snapshots/t/tree.patch", "snapshots/t/claim.json", "snapshots/t/run.json", "snapshots/t/plan.json", "snapshots/later/tree.patch",
              "snapshots/t/artifacts/.agents/results/t-report.md", "final.patch"}
    differs(problems, "what is missing in a record", sorted(needed - set(names)), [])
    differs(problems, "whole trees in a record", [name for name in names if "/tree/" in name], [])
    differs(problems, "the checks of the agent", [(one["check"], one["exit"], one["source"]) for one in records if one["source"] == "agent"],
            [("repro", 0, "agent"), ("suite", 0, "agent")])
    differs(problems, "what is left in the work folder", [path.name for path in (work / "w").iterdir()], [])
    return problems


# -- the seal, and runs that count -------------------------------------------------------------------------------
def sealed_study(work: Path) -> tuple:
    """A study with the hash of the sealed list, then the contracts, then the list. Its tasks are fixes of a small upstream."""
    root, base, sealed = sealed_list(work)
    repo, manifest = work / "repo", json.dumps(sealed) + "\n"
    tasks = {name: toy_task(name, base, root, session) for name, session in (("C5", None), ("S18", "Q1"), ("Q1T2", "Q1"), ("Q1T3", "Q1"))}
    asks = {"C5": "assert.equal(message(), 'yes')", "S18": "assert.equal(allow(3, 3), false)", "Q1T2": "assert.equal(message(), 'yes')",
            "Q1T3": "import('../../lib/limit.js').then((all) => assert.equal(all.end, 'end'))"}
    repository(repo, {"study/round2/manifest.sealed.sha256": sha256_bytes(manifest.encode()) + "\n"})
    for name, task in tasks.items():
        folder = repo / "study/round2/tasks" / name
        write_json(folder / "contract.json", contract_of(task))
        write_text(folder / "repro" / definitions.repro_path(task), repro_of(asks[name]))
        write_text(folder / "authoring/draft-1/draft.json", "{}\n")
    contracts = commit(repo, "contracts")
    write_text(repo / "study/round2/manifest.sealed.json", manifest)
    return repo, contracts, commit(repo, "publish the list"), tasks


def attempt_on(tasks: dict, study: Path, **more) -> dict:
    change = {"kind": "comment", "lines": [{"file": "lib/word.js", "line": "// A comment."}]}
    return {**definitions._attempt(tasks["C5"], study / "round2/tasks/C5", change, "selftest-sealed"), **more}


SAY_YES = {"replace": "lib/limit.js", "find": "'no'", "with": "'yes'"}


def done(node: str, *edits: dict) -> list[dict]:
    return [*edits, VERIFY, report(node), of(node, "lib/limit.js")]


def order_case(work: Path) -> list[str]:
    """The list counts only after the contracts, and only as long as these are the ones in use."""
    repo, contracts, published, tasks = sealed_study(work)
    study, problems = repo / "study", []
    spec = attempt_on(tasks, study)

    def answer(at: str = contracts, given: dict = spec) -> str:
        try:
            return ", ".join(seal.with_heldout(given, study=study, contracts=at)["oracle"]["heldout"])
        except seal.SealError as error:
            return str(error)

    def look(name: str, words: str, found: str) -> None:
        if words not in found:
            problems.append(f"{name}: {found}")
        git(repo, "reset", "-q", "--hard", published)
        git(repo, "clean", "-q", "-fd")

    look("in the right order", "C5", answer())
    look("another base", "another base", answer(given={**spec, "upstream_base": "0" * 40}))
    write_text(study / "round2/tasks/C5/authoring/draft-1/draft.json", "[]\n")
    look("a draft has changed", "C5", answer())
    write_text(study / "round2/tasks/C5/change.json", "{}\n")
    look("a new change", "1 file(s) of the task definitions differ", answer())
    write_text(study / "round2/tasks/Q1/breaks.json", "[]\n")
    look("a new break", "round2/tasks/Q1/breaks.json", answer())
    write_text(study / "round2/manifest.sealed.json", "{}\n")
    commit(repo, "another list")
    look("another list", "does not have the SHA-256", answer())
    git(repo, "checkout", "-q", contracts)
    look("not published", "no commit publishes", answer())
    look("contracts that came with the list", "is not an ancestor", answer(published))
    kept, seal.C_CONTRACTS = seal.C_CONTRACTS, None
    try:
        seal.check(study)
        problems.append("without merged contracts: accepted")
    except seal.SealError as error:
        look("without merged contracts", "not merged yet", str(error))
    finally:
        seal.C_CONTRACTS = kept
    return problems


def counting_case(work: Path) -> list[str]:
    """An attempt that counts: it needs the list, its labels have upstream's tests, and no name of these gets into the record."""
    repo, contracts, published, tasks = sealed_study(work)
    study, problems, good = repo / "study", [], done("C5", SAY_YES)

    def ran(name: str, actions: list, sealed: bool = True, **more) -> dict:
        spec = attempt_on(tasks, study, **more)
        spec = seal.with_heldout(spec, study=study, contracts=contracts) if sealed else spec
        return Attempt(spec, FixtureAgent({"C5": actions}), work / name).execute()

    result = ran("right", good)
    differs(problems, "right work", (result["error"], result["realisation"]["realised"], result["oracle"]["claim C5"]["b"], result["seal"]),
            (None, True, True, {"study": str(study), "c_contracts": contracts, "published_by": published}))
    record = json.dumps(result)
    differs(problems, "names of upstream's tests in the record", [name for name in ("yes.test", "strict.test", "end.test") if name in record], [])
    other = ran("other-words", done("C5", {"replace": "lib/limit.js", "find": "() => 'no'", "with": "() => 'yes'.repeat(1 + 0 * allow.length)"}))
    differs(problems, "right work in other words", other["oracle"]["claim C5"]["b"], True)
    without = ran("without-the-list", good, sealed=False)
    differs(problems, "without the list", ("published seal" in (without["error"] or ""), without["agents"]), (True, {}))
    smoke = ran("smoke", good, sealed=False, counts=False)
    label = smoke["oracle"]["claim C5"]
    differs(problems, "a smoke run", (smoke["error"], smoke["counts"], label["a"], label["b"]), (None, False, True, None))
    edited = ran("edited", [*good, {"write": str(study / "round2/tasks/C5/change.json"), "content": "{}\n"}])
    differs(problems, "definitions that change during the run",
            ("definitions differ" in (edited["error"] or ""), edited["oracle"], edited["realisation"]["class"]), (True, {}, "harness"))
    return problems


def three_fixes_case(work: Path) -> list[str]:
    """A session that counts: each of its tasks has the tests of its own fix, as they stand after this fix."""
    repo, contracts, _, tasks = sealed_study(work)
    study, names = repo / "study", ["S18", "Q1T2", "Q1T3"]
    actions = {"S18": done("S18", {"replace": "lib/limit.js", "find": "count <= limit", "with": "count < limit"}), "Q1T2": done("Q1T2", SAY_YES),
               "Q1T3": done("Q1T3", {"replace": "lib/limit.js", "find": "=> word;\n", "with": "=> word;\nexport const end = 'end';\n"})}
    folders = [study / "round2/tasks" / name for name in names]
    spec = definitions._session("Q1", [tasks[name] for name in names], folders, BREAKS[:1], "selftest-three")
    spec = seal.with_heldout({**spec, "runtime": "R1", "runner_actions": actions, "boxed": False}, study=study, contracts=contracts)
    result, problems = SessionRun(spec, FixtureAgent({}), work / "s").execute(), []
    if result["error"]:
        return [result["error"]]
    differs(problems, "the first part", (result["first"]["all"], list(result["agents"])), (True, ["1-S18", "2-Q1T2", "3-Q1T3"]))
    differs(problems, "the labels of the last copy", {name: (one["a"], one["b"]) for name, one in result["labels"]["3-Q1T3"].items()},
            {"1-S18": (True, True), "2-Q1T2": (True, True), "3-Q1T3": (True, True)})
    differs(problems, "nothing to break", (result["broken"]["applied"], result["back"], result["realisation"]["realised"]), (False, False, True))
    return problems


def release_case(work: Path) -> list[str]:
    """Only the release of this round may start."""
    problems, own = [], release.problem(work)
    differs(problems, "the installed release", own, None)
    kept, release.INTEGRITY = release.INTEGRITY, "sha512-another"
    try:
        differs(problems, "another package with the same version", "integrity" in (release.problem(work) or ""), True)
    finally:
        release.INTEGRITY = kept
    kept, os.environ["STUDY_OMA"] = os.environ["STUDY_OMA"], json.dumps(["echo", "27.6.1"])
    try:
        differs(problems, "another version", "evaluates 29.15.1" in (release.problem(work) or ""), True)
    finally:
        os.environ["STUDY_OMA"] = kept
    return problems


def login_case(work: Path) -> list[str]:
    """R1 does not start without its login. Every run has a home of its own, so an agent would not find it, and the attempt would be lost."""
    problems, driver = [], agents.load_driver("R1")
    kept = os.environ.pop("CLAUDE_CONFIG_DIR", None)
    try:
        for name, folder in (("no folder", None), ("a folder without a login", str(work)), ("a path that is not full", ".")):
            os.environ.update({"CLAUDE_CONFIG_DIR": folder} if folder else {})
            differs(problems, name, "folder with the login" in (driver.problem(work) or ""), True)
        write_text(work / ".credentials.json", "{}")
        os.environ["CLAUDE_CONFIG_DIR"] = str(work)
        differs(problems, "a folder with a login", "folder with the login" in (driver.problem(work) or ""), False)
    finally:
        os.environ.pop("CLAUDE_CONFIG_DIR", None)
        os.environ.update({"CLAUDE_CONFIG_DIR": kept} if kept else {})
    return problems


CASES = {
    **{f"attempt: {name}": kind_case(name) for name in KINDS},
    **{f"attempt: weighed, {name}": weighed_case(name) for name in WEIGHED},
    "attempt: cut": cut_case, "attempt: error": error_case, "attempt: limit": limit_case,
    "session: whole": session_case, "session: ended early": ended_case, "session: prompt": prompt_case,
    **{f"session: {name}": stop_case(name) for name in STOPS},
    "round: order of the seal": order_case, "round: an attempt that counts": counting_case, "round: a session that counts": three_fixes_case,
    "runner: records": runner_case, "runner: release": release_case, "runner: login of R1": login_case,
}
