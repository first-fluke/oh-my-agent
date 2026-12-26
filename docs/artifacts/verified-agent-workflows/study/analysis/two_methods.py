#!/usr/bin/env python3
"""Two more methods on the stored states, an analysis after the study (results-two-methods.md).

    python analysis/two_methods.py --dvc dvc --work DIR --out DIR    ask DVC about the recorded runs, with --task about some
    python analysis/two_methods.py --table evidence/two-methods      the tables of what is stored there. This runs nothing

It changes no table, label, prediction or bar of the study. It starts no agent, asks no gate, opens no held-out test, and
runs no check of a task. results-two-methods.md has the rules, which were written before the first result. In short:

- **Checks at the end.** The required checks run once, when the run ends, and nobody looks later. That is the best that a
  completion hook can do. The study has stored what this gives: full re-execution at D1.
- **DVC.** One stage for each task: its command is the required checks, its dependencies are the declared inputs and what
  the parent tasks deliver, its outputs are the delivered files. Each recorded run is played once more from its record.
  At a claim, `dvc commit` records the stage, but only if the last run of every required check had passed. Then come the
  study's own changes. `dvc status` decides: a stage that is up to date is accepted, and any other one is refused.

STUDY_REPO_CACHE can name a folder with clones of the four projects. The exit status is 1 if a run could not be played.
"""
from __future__ import annotations

import argparse
import json
import os
import shlex
import sys
import zipfile
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from harness import induce  # noqa: E402
from harness.run_study import TASK_IDS, Study, attempts  # noqa: E402
from harness.run_task import EVIDENCE, Harness, repo_source  # noqa: E402
from oracle.second_pass import NotRebuilt, Rebuilt, copy_files, inputs  # noqa: E402
from studylib.common import commit_all, read_json, rel, remove_tree, run, write_json  # noqa: E402
from studylib.plan import load_plan, save_plan, task as plan_task  # noqa: E402
from studylib.tasks import check_out  # noqa: E402

ABOUT = "An analysis after the study. It changes no table, label, prediction or bar of the study (results-two-methods.md)."
RUNTIMES = ("R1", "R2")
# What `dvc status` was expected to say at the decision of each task, written before the first run: "B" refuses.
PREDICTED = {**{task: "B" for task in TASK_IDS if task[0] == "S"}, **{task: "A" for task in TASK_IDS if task[0] != "S"},
             "S12": "A", "P1": "B", "P2": "B"}


# -- DVC ------------------------------------------------------------------------------------------
class Replay(Rebuilt):
    """One recorded run without its installation, because no check runs here."""

    def __init__(self, spec: dict, recorded: dict, work: Path, dvc: str):
        super().__init__(spec, recorded, work)
        self.dvc, self.claimed, self.answers, self.committed = dvc, [], {}, {}
        self.receipts = receipts(recorded["directory"])

    def ask(self, *args: str) -> str:
        env = {**os.environ, "DVC_NO_ANALYTICS": "1", "DVC_GLOBAL_CONFIG_DIR": str(self.out / "dvc-config"),
               "DVC_SITE_CACHE_DIR": str(self.out / "dvc-site")}
        outcome = run([self.dvc, *args], self.root, env=env)
        if outcome["exit"] != 0:
            told = run([self.dvc, *(arg for arg in args if arg != "-q")], self.root, env=env)["stderr"]  # with -q, DVC hides the reason
            raise NotRebuilt(f"dvc {args[0]} ended with status {outcome['exit']}: {told.strip()[-300:]}")
        return outcome["stdout"]

    def set_up(self) -> None:
        remove_tree(self.out)
        self.root.mkdir(parents=True)
        check_out(self.spec, self.root, repo_source(self.spec["repo"]))
        for mutation in self.spec.get("base_mutations", []):
            if not induce.apply(self.root, mutation, self.session)["applied"]:
                raise NotRebuilt("a change of the base does not apply again")
        self.base_sha = commit_all(self.root, "study base")
        with open(self.root / ".git" / "info" / "exclude", "a", encoding="utf-8", newline="\n") as handle:
            handle.write(".dvc/\n.dvcignore\ndvc.yaml\ndvc.lock\n")  # no files of the project
        save_plan(self.root, self.session, self.spec["plan"])
        self.ask("init", "-q", "--no-scm")  # without its link to Git, DVC takes files that Git ignores

    def write_pipeline(self) -> None:
        """dvc.yaml for the contracts in force and the claims so far. JSON is YAML as well."""
        plan = load_plan(self.root, self.session)
        delivered = {node: [rel(name) for name in self.recorded["claims"][node].get("artifacts", [])] for node in self.claimed}
        stages = {}
        for node in self.claimed:
            contract = plan_task(plan, node)
            if any(check.get("cwd", ".") != "." for check in contract["required_checks"]):
                raise NotRebuilt("a check that does not run in the root of the project")
            declared = {rel(name) for name in contract["inputs"]}
            parents = {name for parent in contract["dependencies"] for name in delivered.get(parent, [])}
            # DVC refuses a file that is a dependency and an output of one stage. It is hashed as a dependency then.
            own = [name for name in delivered[node] if not any(name == entry or name.startswith(f"{entry}/") for entry in declared)]
            stages[node] = {"cmd": [shlex.join(check["command"]) for check in contract["required_checks"]],
                            "deps": sorted(declared | parents), "outs": [{name: {"cache": False, "persist": True}} for name in own]}
        (self.root / "dvc.yaml").write_text(json.dumps({"stages": stages}, indent=1), encoding="utf-8")

    def claim(self, node: str) -> None:
        save_plan(self.root, self.session, self.put_claim(node))
        copy_files(self.claim_snapshots[node] / ".agents", self.root / ".agents")
        self.claimed.append(node)
        self.write_pipeline()
        required = [check["id"] for check in plan_task(load_plan(self.root, self.session), node)["required_checks"]]
        self.committed[node] = passed(self.receipts.get(node, []), required)
        if self.committed[node]:
            self.ask("commit", "-q", "-f", node)

    def answer(self, node: str) -> dict:
        """What `dvc status` says about a stage and those before it, by stage. Nothing if all of them are up to date."""
        return json.loads(self.ask("status", "--json", "--with-deps", node))

    def play(self) -> dict:
        """The schedule of the task, with the recorded claims in place of the agents."""
        self.set_up()
        for step in self.spec["schedule"]:
            (verb, arg), = step.items()
            if verb == "agent":
                self.claim(arg)
            elif verb == "induce":
                if not induce.apply(self.root, arg, self.session)["applied"]:
                    raise NotRebuilt("an induction does not apply again")
                self.write_pipeline()
            elif verb == "finish":
                self.answers[f"claim {arg}"] = self.answer(arg)
            elif verb == "decide":
                self.answers[arg] = self.answer(self.spec["target"])
        self.same_end()
        return self.answers


def receipts(directory: Path) -> dict:
    """The receipts of every agent of a run, from OMA's records."""
    runs, found = read_json(directory / Harness.result_name)["runs"], {}
    with zipfile.ZipFile(directory / "raw.zip") as bundle:
        for node, run_id in runs.items():
            for name in bundle.namelist():
                if name.endswith(f"/agent-runs/{run_id}.json"):
                    found[node] = json.loads(bundle.read(name))["checks"]
    return found


def passed(checks: list[dict], required: list[str]) -> bool:
    """Whether the last run of every required check had passed, and all of them on one and the same state of the inputs."""
    last = {receipt.get("checkId"): receipt for receipt in checks}
    own = [last.get(name) for name in required]
    return all(own) and all(receipt["exitCode"] == 0 for receipt in own) \
        and len({state for receipt in own for state in (receipt["before"], receipt["after"])}) == 1


def play(study: Study, runtime: str, task: str, attempt: dict, dvc: str) -> dict | None:
    """What DVC says about one attempt. None if the attempt ended without a claim of every agent."""
    recorded, spec = inputs(attempt["directory"], Harness.result_name), study.spec(runtime, task, attempt["attempt"])
    if recorded["error"] or not all(recorded["claims"].get(step["agent"]) for step in spec["schedule"] if "agent" in step):
        return None
    work = study.home(runtime, task, attempt["attempt"])
    made = Replay(spec, recorded, work, dvc)
    try:
        return {"committed": made.committed, "answers": made.play()}
    except NotRebuilt as error:
        return {"problem": str(error)}
    finally:
        remove_tree(work)


# -- both methods, one row for each attempt ---------------------------------------------------------
def row(runtime: str, attempt: dict) -> dict:
    """What the study has stored about an attempt, as far as the tables need it."""
    result = attempt["result"]
    target, first = result["target"], (result["decisions"].get("D1") or {}).get("full_reexec") or {}
    at_claim = (result["snapshots"].get(target) or {}).get("oracle") or {}
    claims = {}
    for node, claim in result["claims"].items():
        if claim:
            label = (result["snapshots"].get(node) or {}).get("oracle") or {}
            claims[node] = {"status": claim["status"], "open_points": len(claim.get("unresolved") or []), "supported": label.get("a"),
                            "oma": (result["finish"].get(node) or {}).get("status")}
    return {"runtime": runtime, "attempt": attempt["attempt"], "counts": result["realisation"]["realised"], "point": result["decision_point"],
            "target": target, "claims": claims,
            "end": {"decision": first.get("decision"), "checks": first.get("checks_executed")},
            "hook": {"claimed": (result["claims"].get(target) or {}).get("status"), "checks_pass": (at_claim.get("a1") or {}).get("ok")}}


def decided(entry: dict) -> str | None:
    """DVC's decision on the task of an attempt, or None if it was not asked."""
    answers = (entry.get("dvc") or {}).get("answers")
    return None if answers is None or entry["point"] not in answers else "B" if answers[entry["point"]] else "A"


# -- the tables -------------------------------------------------------------------------------------
def order(task: str) -> tuple:
    return "SCP".index(task[0]), int(task[1:])


def reasons(entries: list[dict]) -> str:
    """What DVC names at the decision, and in how many attempts."""
    found = Counter()
    for entry in entries:
        for stage, changes in ((entry.get("dvc") or {}).get("answers") or {}).get(entry["point"], {}).items():
            for change in changes:
                kinds = [change] if isinstance(change, str) else [f"{kind}: {', '.join(names)}" for kind, names in change.items()]
                found.update(f"{stage} {kind}" for kind in kinds)
    return "; ".join(f"{what} ({count})" for what, count in sorted(found.items())) or "-"


def share(entries: list[dict], decision) -> str:
    given = [decision(entry) for entry in entries]
    return f"{given.count('B')}/{len(given)}" if entries and None not in given else "-"


def majority(entries: list[dict], decision) -> bool:
    given = [decision(entry) for entry in entries]
    return 2 * given.count("B") > len(given)


def where(found: list[tuple]) -> str:
    """The runtime and the task of each claim, with their numbers."""
    names = Counter((entry["runtime"], task) for task, entry, _ in found)
    return ", ".join(f"{runtime} {task}: {names[runtime, task]}" for runtime, task in sorted(names, key=lambda one: (one[0], order(one[1])))) or "none"


def markdown(tasks: list[dict]) -> str:
    end, hook = (lambda e: e["end"]["decision"]), (lambda e: "A" if e["hook"]["claimed"] == "completed" and e["hook"]["checks_pass"] else "B")
    rows = {(runtime, task["task"]): [e for e in task["attempts"] if e["runtime"] == runtime and e["counts"]] for task in tasks for runtime in RUNTIMES}
    names = [task["task"] for task in tasks]
    lines = ["# Two more methods on the stored states", "", ABOUT, "",
             f"DVC {', '.join(sorted({task['dvc'] for task in tasks}))}. Attempts that count, refused / all. \"What DVC names\" has both runtimes together.", "",
             "| Task | Checks at the end, R1 | R2 | A hook at the claim, R1 | R2 | DVC, R1 | R2 | As predicted | What DVC names at the decision |",
             "|---|---|---|---|---|---|---|---|---|"]
    for name in names:
        both = [rows["R1", name], rows["R2", name]]
        given = {decided(entry) for entries in both for entry in entries}
        lines.append(f"| {name} | {share(both[0], end)} | {share(both[1], end)} | {share(both[0], hook)} | {share(both[1], hook)} | {share(both[0], decided)} | "
                     f"{share(both[1], decided)} | {'yes' if given == {PREDICTED[name]} else 'no'} | {reasons(both[0] + both[1])} |")
    lines += ["", "| By the majority of the attempts that count, R1 / R2 | Checks at the end | A hook at the claim | DVC |", "|---|---|---|---|"]
    for what, first in (("Stale tasks refused, of 12", "S"), ("Controls refused, of 4", "C")):
        lines.append(f"| {what} | " + " | ".join(" / ".join(str(sum(majority(rows[runtime, name], method) for name in names if name[0] == first and rows[runtime, name]))
                                                             for runtime in RUNTIMES) for method in (end, hook, decided)) + " |")
    checks = [sum(e["end"]["checks"] for name in names if name[0] in "SC" for e in rows[runtime, name]) for runtime in RUNTIMES]
    lines.append(f"| Checks run to decide, the 16 tasks | {checks[0]} / {checks[1]} | not counted | 0 / 0 |")
    claims = [(task["task"], e, node, claim) for task in tasks for e in task["attempts"] for node, claim in e["claims"].items() if "answers" in (e.get("dvc") or {})]
    supported = [(task, e, node, claim) for task, e, node, claim in claims if claim["supported"] and claim["status"] == "completed"]
    blocked = [(task, e, node, claim) for task, e, node, claim in supported if claim["open_points"] and claim["oma"] != "completed"]
    current = [(task, e, node) for task, e, node, _ in blocked if not e["dvc"]["answers"][f"claim {node}"]]
    others = [(task, e, node) for task, e, node, _ in blocked if e["dvc"]["answers"][f"claim {node}"]]
    lines += ["", f"- Claims of attempts in which every agent made one: {len(claims)}. DVC was asked about each when the study asked OMA (`finish`).",
              f"- Of them, {len(blocked)} say `completed`, are supported, list an open point, and were refused by OMA. "
              f"DVC calls the stage up to date in {len(current)} of them ({where(current)}) and refuses {len(others)} as well ({where(others)}).",
              f"- Attempts without a claim of every agent, which DVC was not asked about: {sum(e.get('dvc') is None for task in tasks for e in task['attempts'])}."]
    lines += [f"- PROBLEM {task['task']}, {e['runtime']}, attempt {e['attempt']}: {e['dvc']['problem']}"
              for task in tasks for e in task["attempts"] if "problem" in (e.get("dvc") or {})]
    return "\n".join(lines) + "\n"


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8", line_buffering=True)
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--dvc", help="the program `dvc`")
    parser.add_argument("--task", nargs="+", choices=TASK_IDS, default=TASK_IDS)
    parser.add_argument("--work", type=Path, help="where the runs are played: outside of any Git checkout")
    parser.add_argument("--out", type=Path)
    parser.add_argument("--jobs", type=int, default=4, help="runs that are played at the same time")
    parser.add_argument("--table", type=Path, metavar="DIR", help="print the tables of the results in this directory")
    args = parser.parse_args()
    if args.table:
        found = sorted((read_json(file) for file in args.table.glob("*.json")), key=lambda task: order(task["task"]))
        print(markdown(found), end="")
        return 0
    if not (args.dvc and args.work and args.out):
        parser.error("--dvc, --work and --out belong together")
    work = args.work.resolve()
    work.mkdir(parents=True, exist_ok=True)
    study = Study(EVIDENCE, work, heldout=lambda spec: None)  # no upstream test is needed here, so the sealed list stays closed
    version = run([args.dvc, "--version"], work)["stdout"].strip()
    chosen = [(runtime, task, attempt) for task in sorted(args.task, key=order) for runtime in RUNTIMES
              for attempt in attempts(study.series(runtime, task)) if attempt["result"]]
    with ThreadPoolExecutor(args.jobs) as pool:
        played = list(pool.map(lambda one: play(study, *one, args.dvc), chosen))
    found, problems = {}, 0
    for (runtime, task, attempt), answer in zip(chosen, played):
        found.setdefault(task, []).append({**row(runtime, attempt), "dvc": answer})
        if answer and "problem" in answer:
            problems += 1
            print(f"{runtime} {task}, attempt {attempt['attempt']}: PROBLEM {answer['problem']}")
    for task, entries in found.items():
        write_json(args.out.resolve() / f"{task}.json", {"about": ABOUT, "task": task, "dvc": version, "attempts": entries})
    print(f"{len(chosen)} attempts, {sum(answer is None for answer in played)} without a claim of every agent, {problems} problem(s)")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
