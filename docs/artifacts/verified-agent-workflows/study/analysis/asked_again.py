#!/usr/bin/env python3
"""Ask a newer release of OMA about the stored states, an analysis after the study (results-asked-again.md).

    python analysis/asked_again.py --cli OLD/bin/cli.js --cli NEW/bin/cli.js --work DIR --out DIR     --task and --runtime choose a part
    python analysis/asked_again.py --table evidence/asked-again                                       the tables of what is stored there

It changes no table, label, prediction or bar of the study. It starts no agent and opens no held-out test. It needs the network,
because it installs the projects as the study did. results-asked-again.md has the rules, which were written before the newer
release saw a recorded state. In short:

- Each of the 344 states at which somebody can ask whether a claim holds is made again from the record: the 160 claims, and
  the 184 states at which the study asked OMA.
- The receipts of the agents know nothing of what a newer release writes into them. So OMA makes new ones: `oma agent verify`
  runs the checks that the agent had run, on the files as they were at its claim. In the records, the last receipt of every
  check is about these files.
- `oma agent finish` gets the recorded claim as a new file. Then come the study's own changes.
- `oma agent resume --no-agents` decides. `reused` and `completed` are accepted, and any other status is refused.
- Release 27.6.1 is asked as in the study: `finish` decides at D1, and `resume --dry-run` at D2. It has to give its old
  answers, and its receipts the recorded hashes. Otherwise this script does not show what the study has seen.

STUDY_REPO_CACHE can name a folder with clones of the four projects. The exit status is 1 if a state could not be made again,
or if 27.6.1 gives another answer than in the study.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import sys
import zipfile
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from harness import induce  # noqa: E402
from harness.run_study import TASK_IDS, Study, attempts  # noqa: E402
from harness.run_task import EVIDENCE, Harness  # noqa: E402
from oracle.second_pass import NotRebuilt, Rebuilt, copy_files, inputs, own_environment  # noqa: E402
from studylib.common import git, last_json, oma_argv, oma_env, read_json, rel, remove_tree, run, write_json  # noqa: E402
from studylib.plan import load_plan, save_plan, task as plan_task  # noqa: E402

ABOUT = "An analysis after the study. It changes no table, label, prediction or bar of the study (results-asked-again.md)."
RUNTIMES = ("R1", "R2")
STUDIED = "27.6.1"
ACCEPTED = ("reused", "completed")
WINDOWS = {"file": 0o100666, "folder": 0o040666}  # the modes that Node.js reports there, where R2 ran
CONTRACT_CHANGED = "Plan is immutable after dispatch"


# -- one recorded run ----------------------------------------------------------------------------
class Asked(Rebuilt):
    """One recorded run, installed as in the study. Its states come from the record, and OMA is asked about each."""

    def __init__(self, spec: dict, recorded: dict, work: Path):
        super().__init__(spec, recorded, work)
        self.study_run = False  # no agent starts and no label is given, so the set-up needs no seal
        self.receipts = receipts(recorded["directory"])

    def connect(self) -> None:
        """No agent and no oracle, so neither the shim nor the oracle's own environment."""

    def fresh(self, name: str) -> None:
        """The project as the agent got it, and an OMA that has never seen it. So no question changes the answer to another."""
        self.state_home = self.home / "oma" / name
        remove_tree(self.root / ".agents")
        git(self.root, "reset", "-q", "--hard", self.base_sha)
        git(self.root, "clean", "-fdq")
        save_plan(self.root, self.session, self.spec["plan"])

    def agent(self, node: str) -> dict:
        """The recorded work of an agent: its files, its checks, its claim. Returns what its checks give now and gave then."""
        plan, made = self.put_claim(node), {}
        save_plan(self.root, self.session, plan)
        inputs_now = inputs_hash(self.root, plan_task(plan, node)["inputs"], WINDOWS if self.recorded["runtime"] == "R2" else None)
        for check, then in self.receipts.get(node, {}).items():
            _, receipt = self.oma("agent", "verify", self.result["runs"][node], "--project-root", str(self.root), "--", *then["command"],
                                  valid=(0, 1))
            made[check] = {"exit": receipt["exitCode"], "exit_then": then["exitCode"],
                           "inputs_as_then": then["before"] == then["after"] == inputs_now}
        copy_files(self.claim_snapshots[node] / ".agents", self.root / ".agents")
        if not self.claim_path(node).is_file() or read_json(self.claim_path(node)) != self.recorded["claims"][node]:
            write_json(self.claim_path(node), self.recorded["claims"][node])
        return made

    def hand_in(self, node: str) -> dict:
        _, record = self.oma("agent", "finish", self.result["runs"][node], str(self.claim_path(node)),
                             "--project-root", str(self.root), valid=(0, 1))
        return {"status": record["status"], "why": [self.plain(point) for point in record.get("unresolved", [])],
                "checks": record.get("checksRun", 0), "changed": record.get("changed", [])}

    def decide_all(self, how: str) -> dict:
        outcome = run([*oma_argv(), "agent", "resume", self.session, how, "--max-attempts", str(self.spec["plan"].get("max_attempts", 3)),
                       "--project-root", str(self.root)], self.root, env=oma_env(self.state_home), timeout=1800)
        if outcome["exit"] == 1 and CONTRACT_CHANGED in outcome["stderr"]:  # S8: `resume` stops with this error and has no report
            return {entry["id"]: {"status": "error", "due": None, "why": CONTRACT_CHANGED, "checks": 0, "changed": []}
                    for entry in load_plan(self.root, self.session)["tasks"]}
        if outcome["exit"] not in (0, 1):
            raise RuntimeError(f"oma agent resume exited {outcome['exit']}: {outcome['stderr'][-1500:]}")
        report = last_json(outcome["stdout"])
        return {entry["taskId"]: {"status": entry["status"], "due": entry.get("due"), "why": self.plain(entry["reason"]),
                                  "checks": entry.get("checksRun", 0), "changed": entry.get("changed", [])} for entry in report["tasks"]}

    def plain(self, text: str) -> str:
        """A reason without what differs from call to call: folders, IDs and times."""
        text = text.replace(str(self.home), "<work>")
        text = re.sub(r"[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}", "<run>", text)
        return re.sub(r"\d{4}-\d\d-\d\dT[\d:.]+Z", "<time>", text)

    def ask(self, state: str, how: str) -> dict:
        """The schedule of the task up to a state, with the recorded claims in place of the agents. Then OMA decides."""
        self.fresh(state.replace(" ", "-"))
        node, finished, verified = self.spec["target"], {}, {}
        for step in self.spec["schedule"]:
            (verb, arg), = step.items()
            if verb == "begin":
                self.begin(arg)
            elif verb == "agent":
                verified[arg] = self.agent(arg)
                if state == f"claim {arg}":
                    node, finished[arg] = arg, self.hand_in(arg)
                    break
            elif verb == "finish":
                finished[arg] = self.hand_in(arg)
            elif verb == "induce" and not induce.apply(self.root, arg, self.session)["applied"]:
                raise NotRebuilt("an induction does not apply again")
            elif verb == "decide" and arg == state:
                break
        tasks = self.decide_all(how)
        if state == self.spec["decision_point"]:
            self.same_end()
        elif state.startswith("claim "):
            self.same_files(self.record / "snapshots" / node / "tree.patch")
        return {"node": node, "finish": finished[node], "resume": tasks[node], "others": {n: t for n, t in tasks.items() if n != node},
                "checks": sum(one["checks"] for one in finished.values()) + sum(one["checks"] for one in tasks.values()), "receipts": verified}


def inputs_hash(root: Path, names: list[str], modes: dict | None = None) -> str:
    """The hash that 27.6.1 gives the declared inputs: names, modes and bytes. `modes` are those of another system."""
    found = hashlib.sha256()

    def visit(name: str) -> None:
        file = root / name
        kind = "folder" if file.is_dir() else "file" if file.is_file() else None
        found.update(f"{name}\0".encode())
        found.update(f"{modes[kind] if modes else file.lstat().st_mode}\0".encode() if kind else b"missing")
        if kind == "folder":
            for entry in sorted(os.listdir(file)):
                visit(f"{name}/{entry}")
        elif kind == "file":
            found.update(hashlib.sha256(file.read_bytes()).hexdigest().encode())
        found.update(b"\0")

    for name in sorted({rel(name) for name in names}):
        visit(name)
    return found.hexdigest()


def receipts(directory: Path) -> dict:
    """The last receipt of every check that an agent had run, by agent, in the order in which they ran."""
    runs, found = read_json(directory / Harness.result_name)["runs"], {}
    with zipfile.ZipFile(directory / "raw.zip") as bundle:
        for node, run_id in runs.items():
            for name in bundle.namelist():
                if name.endswith(f"/agent-runs/{run_id}.json"):
                    last = {}
                    for receipt in json.loads(bundle.read(name))["checks"]:
                        last.pop(receipt["checkId"], None)
                        last[receipt["checkId"]] = receipt
                    found[node] = last
    return found


# -- what the study has stored ---------------------------------------------------------------------
def states(result: dict) -> dict:
    """Every state of an attempt at which somebody can ask whether a claim holds, with its labels and the answer of the study."""
    def entry(label: dict, then: str | None) -> dict:
        return {"supported": label.get("a"), "upstream": label.get("b"), "then": then}

    found = {}
    for node, claim in result["claims"].items():
        if claim:
            follows = result["finish"].get(node, {}).get("status") if untouched(result, node) else None
            found[f"claim {node}"] = {**entry(result["snapshots"][node].get("oracle") or {}, follows), "status": claim["status"],
                                      "open_points": len(claim.get("unresolved") or [])}
    for point, methods in result["decisions"].items():
        found[point] = entry(result["oracle"].get(point) or {}, methods["oma"]["sub"])
    return found


def untouched(result: dict, node: str) -> bool:
    """Whether the study asked OMA about a claim before anything else had happened in the project."""
    return result["task"] not in ("S3", "S5", "S8", "C4") and not (result["task"] == "S4" and node == "S4")


def answer(told: dict, state: str, version: str) -> str:
    """The decision of a release on a state. 27.6.1 decides as in the study, a newer one with `resume --no-agents`."""
    if version == STUDIED:
        return "A" if told["finish"]["status"] == "completed" and (state != "D2" or told["resume"]["status"] == "reused") else "B"
    return "A" if told["resume"]["status"] in ACCEPTED else "B"


def same_as_then(told: dict, state: str, then: str | None) -> bool | None:
    """Whether 27.6.1 gives the answer of the study. None if the study did not ask about this state."""
    return None if then is None else then == (told["resume"] if state == "D2" else told["finish"])["status"]


# -- asking -----------------------------------------------------------------------------------------
def version_of(cli: Path, work: Path) -> str:
    return run(["node", str(cli), "--version"], work)["stdout"].strip().split()[-1]


def how_to_ask(cli: Path, work: Path) -> str:
    return "--no-agents" if "--no-agents" in run(["node", str(cli), "agent", "resume", "--help"], work)["stdout"] else "--dry-run"


def ask_about(study: Study, runtime: str, task: str, attempt: dict, clis: list[tuple], work: Path, log=print) -> dict:
    """What each release says about every state of an attempt, by version."""
    result, about = attempt["result"], {"runtime": runtime, "task": task, "attempt": attempt["attempt"], "repetition": attempt["repetition"]}
    stored, told = states(result), {}
    common = {**about, "counts": result["realisation"]["realised"], "point": result["decision_point"], "target": result["target"]}
    if not stored:
        return {version: {**common, "states": {}} for version, _, _ in clis}
    with own_environment():
        made = Asked(study.spec(runtime, task, attempt["attempt"]), inputs(attempt["directory"], Harness.result_name), work)
        made.setup()
        for version, cli, how in clis:
            os.environ["STUDY_OMA"] = json.dumps(["node", str(cli)])
            entries = {}
            for state, label in stored.items():
                try:
                    given = made.ask(state, how)
                    entries[state] = {**label, "decision": answer(given, state, version), **given}
                    if version == STUDIED:
                        entries[state]["as_then"] = same_as_then(given, state, label["then"])
                    said = f"{given['finish']['status']}, {given['resume']['status']}, {given['checks']} check(s)"
                except NotRebuilt as error:
                    entries[state], said = {**label, "problem": str(error)}, f"PROBLEM {error}"
                log(f"{version} {runtime} {task}, attempt {attempt['attempt']}, {state}: {said}")
            told[version] = {**common, "states": entries}
    remove_tree(work)
    return told


# -- the tables -------------------------------------------------------------------------------------
def order(task: str) -> tuple:
    return "SCP".index(task[0]), int(task[1:])


def load(directory: Path) -> dict:
    """The stored answers, by version: a list of attempts."""
    found = {}
    for file in sorted(directory.glob("*/*.json")):
        stored = read_json(file)
        found.setdefault(stored["oma"], []).extend(stored["attempts"])
    return found


def decided(entry: dict) -> str | None:
    return entry["states"].get(entry["point"], {}).get("decision")


def share(entries: list[dict]) -> str:
    given = [decided(entry) for entry in entries]
    return f"{given.count('B')}/{len(given)}" if entries and None not in given else "-"


def majority(entries: list[dict]) -> bool:
    return 2 * [decided(entry) for entry in entries].count("B") > len(entries)


def of(entries: list[dict], runtime: str, task: str, counting: bool = True) -> list[dict]:
    return [e for e in entries if e["runtime"] == runtime and e["task"] == task and (e["counts"] or not counting) and e["states"]]


def said(entries: list[dict]) -> str:
    """The status that `resume` gives at the decision, and in how many attempts."""
    found = Counter(e["states"][e["point"]]["resume"]["status"] for e in entries if "resume" in e["states"].get(e["point"], {}))
    return ", ".join(f"{status} {count}" for status, count in sorted(found.items())) or "-"


def checks(state: dict) -> tuple[int, int]:
    """The checks that OMA ran itself before it answered: of the task in question, and of others in its session."""
    if "problem" in state:
        return 0, 0
    own = state["finish"]["checks"] + state["resume"]["checks"]
    return own, state["checks"] - own


def ran(entries: list[dict]) -> tuple[int, int]:
    """The same at the decision, for several attempts together."""
    found = [checks(entry["states"][entry["point"]]) for entry in entries]
    return sum(own for own, _ in found), sum(others for _, others in found)


def claims(entries: list[dict]) -> list[dict]:
    return [{**state, "runtime": e["runtime"], "task": e["task"]} for e in entries for name, state in e["states"].items() if name.startswith("claim ")]


def by_task(entries: list[dict], versions: list[str], told: dict) -> list[str]:
    names = sorted({e["task"] for e in entries}, key=order)
    head = " | ".join(f"{version}, R1 | R2" for version in versions)
    lines = [f"| Task | {head} | What `resume` of {versions[-1]} says | Checks of the task that it ran | "
             "Checks of another task in the session |", "|---" * (2 * len(versions) + 4) + "|"]
    for name in names:
        cells = [share(of(told[version], runtime, name)) for version in versions for runtime in RUNTIMES]
        newest = of(told[versions[-1]], "R1", name) + of(told[versions[-1]], "R2", name)
        lines.append(f"| {name} | {' | '.join(cells)} | {said(newest)} | {' | '.join(map(str, ran(newest)))} |")
    return lines


def sums(told: dict, versions: list[str]) -> list[str]:
    def refused(version: str, first: str, runtime: str, counting: bool) -> int:
        names = {e["task"] for e in told[version] if e["task"][0] == first}
        return sum(majority(entries) for name in names if (entries := of(told[version], runtime, name, counting)))

    def row(what: str, cell) -> str:
        return f"| {what} | " + " | ".join(" / ".join(str(cell(version, runtime)) for runtime in RUNTIMES) for version in versions) + " |"

    def made(version: str, runtime: str) -> int:
        return sum(sum(ran(of(told[version], runtime, name))) for name in {e["task"] for e in told[version] if e["task"][0] in "SC"})

    return [f"| By the majority of the attempts that count, R1 / R2 | {' | '.join(versions)} |", "|---" * (len(versions) + 1) + "|",
            row("Stale tasks refused, of 12", lambda v, r: refused(v, "S", r, True)),
            row("Controls refused, of 4", lambda v, r: refused(v, "C", r, True)),
            row("Controls refused if the lost repetitions count", lambda v, r: refused(v, "C", r, False)),
            row("Checks that OMA ran itself, the 16 tasks, all of the session", made)]


def about_claims(told: dict, versions: list[str]) -> list[str]:
    def count(version: str, runtime: str, fits) -> str:
        found = [c for c in claims(told[version]) if c["runtime"] == runtime and "decision" in c]
        chosen = [c for c in found if fits(c)]
        return f"{sum(c['decision'] == 'B' for c in chosen)} of {len(chosen)}"

    kinds = {"Supported claims refused": lambda c: c["supported"],
             "of them, with an open point": lambda c: c["supported"] and c["open_points"],
             "of them, without one, and the agent says `completed`": lambda c: c["supported"] and not c["open_points"] and c["status"] == "completed",
             "Right claims refused: supported, and upstream's tests pass": lambda c: c["supported"] and c["upstream"],
             "of them, without an open point, and the agent says `completed`":
                 lambda c: c["supported"] and c["upstream"] and not c["open_points"] and c["status"] == "completed",
             "Unsupported claims refused": lambda c: not c["supported"]}
    lines = [f"| At the claim, R1 / R2 | {' | '.join(versions)} |", "|---" * (len(versions) + 1) + "|"]
    return lines + [f"| {what} | " + " | ".join(" / ".join(count(version, runtime, fits) for runtime in RUNTIMES) for version in versions) + " |"
                    for what, fits in kinds.items()]


def old_answers(entries: list[dict]) -> list[str]:
    """How well 27.6.1 repeats the study: its answers, the hashes of its receipts and the exit statuses of the checks."""
    found = [(e, name, state) for e in entries for name, state in e["states"].items() if "decision" in state]
    points = [state["as_then"] for _, name, state in found if not name.startswith("claim ")]
    made = {(e["runtime"], e["task"], e["attempt"], node, check): receipt for e, _, state in found
            for node, verified in state["receipts"].items() for check, receipt in verified.items()}
    exits = sum(receipt["exit"] == receipt["exit_then"] for receipt in made.values())
    same = Counter(key[0] for key, receipt in made.items() if receipt["inputs_as_then"])
    total = Counter(key[0] for key in made)
    return [f"- Release {STUDIED} gives its old answer in {sum(points)} of the {len(points)} states at which the study asked it, "
            f"and at {sum(s['as_then'] is True for _, n, s in found if n.startswith('claim '))} of "
            f"{sum(s['as_then'] is not None for _, n, s in found if n.startswith('claim '))} claims that nothing had touched before the question.",
            f"- The checks of the agents end as in the study in {exits} of {len(made)} cases. Their inputs have the recorded hashes in "
            f"{same['R1']} of {total['R1']} (R1) and {same['R2']} of {total['R2']} (R2)."]


def markdown(told: dict) -> str:
    versions = sorted(told, key=lambda version: [int(part) for part in version.split(".")])
    entries = [entry for version in versions for entry in told[version]]
    newest = told[versions[-1]]
    at_claim = [c for c in claims(newest) if c.get("decision") == "A"]
    lines = ["# The stored states, asked again", "", ABOUT, "",
             f"Releases {', '.join(versions[:-1])} and {versions[-1]} of OMA. Attempts that count in the study, refused / all.", "", *by_task(entries, versions, told), "",
             *sums(told, versions), "", *about_claims(told, versions), ""]
    if STUDIED in told:
        lines += old_answers(told[STUDIED])
    if len(versions) > 1:
        lines += [f"- Release {versions[-1]} accepts {len(at_claim)} claims, {sum(checks(c)[0] > 0 for c in at_claim)} of them after a new check of "
                  f"their own task. In {sum(checks(c)[1] > 0 for c in at_claim)} of these states it ran checks of another task in the session.",
                  f"- `finish` and `resume` of {versions[-1]} say the same at the claim in "
                  f"{sum((c['finish']['status'] == 'completed') == (c['decision'] == 'A') for c in claims(newest) if 'decision' in c)} of "
                  f"{sum('decision' in c for c in claims(newest))} cases."]
    lines += [f"- PROBLEM {version}, {e['runtime']} {e['task']}, attempt {e['attempt']}, {name}: {state['problem']}"
              for version in versions for e in told[version] for name, state in e["states"].items() if "problem" in state]
    return "\n".join(lines) + "\n"


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8", line_buffering=True)
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--cli", type=Path, action="append", default=[], help="bin/cli.js of an installed release of OMA. Repeat it for more")
    parser.add_argument("--runtime", nargs="+", choices=RUNTIMES, default=RUNTIMES)
    parser.add_argument("--task", nargs="+", choices=TASK_IDS, default=TASK_IDS)
    parser.add_argument("--attempt", nargs="+", type=int, help="only these attempts")
    parser.add_argument("--work", type=Path, help="where the runs are set up: outside of any Git checkout")
    parser.add_argument("--out", type=Path)
    parser.add_argument("--table", type=Path, metavar="DIR", help="print the tables of the answers in this directory")
    args = parser.parse_args()
    if args.table:
        print(markdown(load(args.table)), end="")
        return 0
    if not (args.cli and args.work and args.out):
        parser.error("--cli, --work and --out belong together")
    work = args.work.resolve()
    work.mkdir(parents=True, exist_ok=True)
    clis = [(version_of(cli.resolve(), work), cli.resolve(), how_to_ask(cli.resolve(), work)) for cli in args.cli]
    study = Study(EVIDENCE, work, heldout=lambda spec: None)  # no upstream test is needed here, so the sealed list stays closed
    wrong = 0
    for runtime in args.runtime:
        for task in sorted(args.task, key=order):
            told = {}
            for attempt in attempts(study.series(runtime, task)):
                if attempt["result"] and (not args.attempt or attempt["attempt"] in args.attempt):
                    for version, entry in ask_about(study, runtime, task, attempt, clis, work / f"{runtime}-{task}").items():
                        told.setdefault(version, []).append(entry)
                        wrong += sum("problem" in state or state.get("as_then") is False for state in entry["states"].values())
            for version, entries in told.items():
                write_json(args.out.resolve() / version / f"{runtime}-{task}.json", {"about": ABOUT, "oma": version, "attempts": entries})
    print(f"{wrong} state(s) that could not be made again, or on which {STUDIED} does not say what it said in the study")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
