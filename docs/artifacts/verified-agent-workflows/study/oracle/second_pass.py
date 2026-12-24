#!/usr/bin/env python3
"""The oracle's second pass over the records of one runtime, for audit (DESIGN.md §4).

    python oracle/second_pass.py --runtime R2 --work DIR --out DIR                             all of its records
    python oracle/second_pass.py --runtime R2 --slot RA --repetition 1 --work DIR --out DIR    a part, for one CI job

The first pass labelled every state during the run, on the machine of the agents. This one runs later and on another
system. It needs no agent, no OMA and nothing from that machine but the record. For every run it takes three steps:

1. The harness's own set-up (`Harness.setup`): the task's base, the install commands, the oracle's own environment.
2. The recorded state on top of that base. The record keeps it as a patch that holds the bytes of the files.
3. `Harness.label`, as in the first pass. It asks for the seal and calls the oracle (oracle/oracle.py).

Labelled again is every state that has a label in the first pass:

- the claim of each agent (§7.5);
- the state at the decision, and the same without the mutation M (§7.7);
- D1 in a task that is decided at D2. The record has no patch of this state, so it is made again: from the claims, and
  with the inductions of the schedule. What follows after D1 then has to lead to the recorded end;
- the state after each resolution run (§6.2).

A state counts as rebuilt only if Git gives every changed file the same id as in the record. A patch has the whole id of a
binary file and the first digits of that of a text file. The base has to give the recorded commit. If a state cannot be
rebuilt, the script says so and gives no label for it.

The labels of the first pass are read only when the run has all its new ones. The comparison goes to
`--out/second-pass/<runtime>/<task>-attempt-<n>.json`, which `analysis/tables.py` reads.

Neither the output nor a file has a name or any output of the held-out tests, only whether they passed and their exit
status. The exit status of this script is 1 if a state has no second label. Two labels that differ are a result, not an
error.
"""
from __future__ import annotations

import argparse
import contextlib
import hashlib
import os
import re
import sys
import zipfile
from datetime import datetime
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from harness import induce, resolution  # noqa: E402
from harness.run_study import REPETITIONS, TASK_IDS, Study, machine  # noqa: E402
from harness.run_task import EVIDENCE, Harness  # noqa: E402
from oracle.seal import SealError  # noqa: E402
from studylib.common import (  # noqa: E402
    STUDY_ROOT, git, project_files, read_json, rel, remove_tree, tree_patch, write_json,
)
from studylib.plan import load_plan, save_plan  # noqa: E402
from studylib.tasks import TASKS  # noqa: E402
from tasks.select.heldout_files import changed_files, write_changes  # noqa: E402

# What the first pass had before it labelled a state. Everything else in a record stays closed until the comparison.
INPUTS = ("task", "class", "runtime", "repetition", "attempt", "resolution", "started", "base_sha", "claims", "error")
WITHOUT_M = "without_mutation"  # its key in a record
HEADERS = (b"diff --git ", b"index ", b"new file mode ", b"deleted file mode ", b"old mode ", b"new mode ")


class NotRebuilt(RuntimeError):
    """The record does not lead to the state that the first pass labelled. The message is safe to print."""


# -- the record -------------------------------------------------------------------------------
def inputs(directory: Path, name: str) -> dict:
    """The inputs of the first pass in one record, without its labels."""
    record = read_json(directory / name)
    return {**{key: record.get(key) for key in INPUTS}, "directory": directory,
            "files": {node: snapshot["files"] for node, snapshot in record["snapshots"].items()}}


def finished(series: Path, name: str) -> list[dict]:
    """The inputs of every finished attempt of a series, oldest first."""
    found = sorted(series.glob(f"attempt-*/{name}"), key=lambda file: int(file.parent.name.removeprefix("attempt-")))
    return [inputs(file.parent, name) for file in found]


def first_labels(directory: Path, name: str) -> dict:
    """The labels of the first pass, by state."""
    record = read_json(directory / name)
    return {**{f"claim {node}": snapshot["oracle"] for node, snapshot in record["snapshots"].items() if "oracle" in snapshot},
            **record["oracle"]}


def unpack(directory: Path, claims: dict, target: Path) -> Path:
    """The parts of raw.zip that the oracle may read: trees, contracts, claims and their artifacts (§4). OMA's own records and
    the output of the agent stay packed."""
    remove_tree(target)
    named = {f"project/{rel(name)}" for claim in claims.values() if isinstance(claim, dict) for name in claim.get("artifacts", [])}
    with zipfile.ZipFile(directory / "raw.zip") as bundle:
        for name in bundle.namelist():
            if name in ("final.patch", "installed.txt", *named) or name.startswith(("snapshots/", "project/.agents/results/")):
                bundle.extract(name, target)
    return target


def header_lines(patch: Path) -> list[bytes]:
    """What a patch says about its files: names, modes, and Git's ids of their bytes before and after it."""
    return [line for line in patch.read_bytes().split(b"\n") if line.startswith(HEADERS)]


def same_commit(root: Path, own: str, recorded: str, started: str) -> bool:
    """Whether the recorded commit of the base has the files of ours. A commit's id is the hash of its files, its parent, its
    author, its message and the time. So one second after the start of the run has to give the recorded id, in some time zone."""
    before, between, after = re.split(r"\d+ [+-]\d{4}(?=\n)", git(root, "cat-file", "commit", own)["stdout"])
    begin = int(datetime.fromisoformat(started.replace("Z", "+00:00")).timestamp())
    for zone in (f"{sign}{hour:02d}{minute}" for sign in "+-" for hour in range(15) for minute in ("00", "15", "30", "45")):
        for second in range(begin - 5, begin + 1800):
            text = f"{before}{second} {zone}{between}{second} {zone}{after}".encode()
            if hashlib.sha1(b"commit %d\0" % len(text) + text).hexdigest() == recorded:
                return True
    return False


def copy_files(source: Path, target: Path) -> None:
    """Every file below `source` to the same place below `target`. Nothing happens if there is no `source`."""
    for file in source.rglob("*"):
        if file.is_file():
            copy = target / file.relative_to(source)
            copy.parent.mkdir(parents=True, exist_ok=True)
            copy.write_bytes(file.read_bytes())


# -- one run, set up again ----------------------------------------------------------------------
class NoAgent:
    """No agent runs. The harness asks for the seal all the same, because this is no scripted runner."""

    name = "second-pass"


class Rebuilt(Harness):
    """One recorded run. The set-up and the labels are the harness's own. The states come from the record."""

    def __init__(self, spec: dict, recorded: dict, work: Path):
        """`recorded` is what `inputs` returns. The files of the record go to `record`, outside of what the set-up deletes."""
        super().__init__(spec, NoAgent(), work / "run")
        self.recorded, self.states = recorded, {}
        if recorded["resolution"] == "r2":  # a redo has a session of its own (harness/resolution.py)
            self.session = f"{self.session}-redo"
        self.record = unpack(recorded["directory"], recorded["claims"], work / "record")
        self.result["claims"] = recorded["claims"]
        self.claim_snapshots = {node: self.record / "snapshots" / node / "artifacts" for node in recorded["claims"]}

    def put(self, patch: Path) -> None:
        """The recorded files in the project: those of the base, with the patch on top, byte for byte."""
        git(self.root, "reset", "-q", "--hard", self.base_sha)
        git(self.root, "clean", "-fdq")  # what the install or the state before left. Ignored files stay, as for an agent
        if patch.stat().st_size:  # `git apply` refuses an empty patch
            if git(self.root, "apply", "--cached", "--binary", "--whitespace=nowarn", str(patch), check=False)["exit"] != 0:
                raise NotRebuilt("the patch of the record does not apply")
            tree = git(self.root, "write-tree")["stdout"].strip()
            git(self.root, "reset", "-q")
            write_changes(self.root, changed_files(self.root, self.base_sha, tree))
        self.same_files(patch)

    def same_files(self, patch: Path) -> None:
        own = self.out / "own.patch"
        if tree_patch(self.root, self.base_sha, own) or header_lines(own) != header_lines(patch):
            raise NotRebuilt("the files are not those of the record")

    def label_project(self, plan: dict, node: str, artifacts: Path, name: str) -> dict:
        return self.label(self.root, project_files(self.root), plan, node, artifacts, self.out / "oracle" / name)

    def put_claim(self, node: str) -> dict:
        """The project's files at the claim of one agent. Returns the contract that was in force."""
        self.put(self.record / "snapshots" / node / "tree.patch")
        if project_files(self.root) != self.recorded["files"][node]:
            raise NotRebuilt("the names of the files are not those of the record")
        return read_json(self.record / "snapshots" / node / "plan.json")

    def claim_state(self, node: str) -> dict:
        plan = self.put_claim(node)
        return self.label_project(plan, node, self.claim_snapshots[node], f"claim-{node}")

    def put_end(self) -> dict:
        """The project at the end of the run, with what the agents wrote to `.agents`. Returns the contract that was in force."""
        self.put(self.record / "final.patch")
        remove_tree(self.root / ".agents")
        copy_files(self.record / "project/.agents", self.root / ".agents")
        return load_plan(self.root, self.session)

    def end_state(self, point: str) -> dict:
        plan = self.put_end()
        return self.label_project(plan, self.spec["target"], self.root, point)

    def end_without_mutation(self) -> dict:
        plan = self.put_end()
        label = self.label_without_mutation(plan, self.spec["target"])
        if "problem" in label:
            raise NotRebuilt(f"the label without M stopped with a {label['problem'].partition(':')[0]}")
        return label

    def accepted_state(self) -> dict:
        """D1 of a task that is decided at D2: the schedule once more, with the recorded claims in place of the agents."""
        label = None
        remove_tree(self.root / ".agents")
        for step in self.spec["schedule"]:
            (verb, arg), = step.items()
            if verb == "agent":
                save_plan(self.root, self.session, self.put_claim(arg))
                copy_files(self.claim_snapshots[arg] / ".agents", self.root / ".agents")
            elif verb == "induce" and not induce.apply(self.root, arg, self.session)["applied"]:
                raise NotRebuilt("an induction does not apply again")
            elif verb == "decide" and arg == "D1":
                label = self.label_project(load_plan(self.root, self.session), self.spec["target"], self.root, arg)
        self.same_end()
        return label

    def same_end(self) -> None:
        """Whether the schedule led to the recorded end: the same files, the same contract, the same artifacts of the claim."""
        self.same_files(self.record / "final.patch")
        artifacts = [rel(name) for name in (self.recorded["claims"][self.spec["target"]] or {}).get("artifacts", [])]
        pairs = [(self.root / name, self.record / "project" / name) for name in artifacts if name.startswith(".agents/")]
        if load_plan(self.root, self.session) != load_plan(self.record / "project", self.session) \
                or any(file.read_bytes() != end.read_bytes() for file, end in pairs if end.is_file()):
            raise NotRebuilt("the schedule does not lead to the recorded contract and artifacts")

    def label_all(self) -> None:
        """A second label for every state of this run, or why there is none."""
        point = self.spec["decision_point"]
        if self.recorded["resolution"]:
            wanted = {"after": lambda: self.end_state("after")}
        else:
            wanted = {**{f"claim {node}": (lambda node=node: self.claim_state(node)) for node in self.recorded["claims"]},
                      **({"D1": self.accepted_state} if point == "D2" else {}), point: lambda: self.end_state(point),
                      **({WITHOUT_M: self.end_without_mutation} if self.spec.get("base_mutations") else {})}
        self.states = {state: attempt_at(label) for state, label in wanted.items()}


def attempt_at(step) -> dict:
    """`{"label": ...}`, or `{"problem": ...}` without the text of an unexpected error, which could quote a held-out test."""
    try:
        return {"label": step()}
    except NotRebuilt as error:
        return {"problem": str(error)}
    except Exception as error:  # noqa: BLE001 - only its type is told
        return {"problem": f"stopped by a {type(error).__name__}"}


# -- the comparison -----------------------------------------------------------------------------
def short(label: dict) -> dict:
    """What a label says, without the output of any test."""
    b, delivered = label.get("b_detail", {}), label.get("b_delivered_detail", {})
    found = {"a": label.get("a"), "a1": label.get("a1", {}).get("ok"), "a2": label.get("a2", {}).get("ok"), "b": label.get("b"),
             "b_only_recorded_output": label.get("b_only_recorded_output", False), "b_exit": b.get("exit"),
             "checks": {r["check"]: {key: r[key] for key in ("exit", "unchanged", "counts")} for r in label.get("a1", {}).get("results", [])},
             "artifacts": {r["artifact"]: r["identical"] for r in label.get("a2", {}).get("results", [])}}
    if "b_delivered" in label:
        found |= {"b_delivered": label["b_delivered"], "b_delivered_exit": delivered.get("exit")}
    if "mutations" in label:
        found |= {"mutations": label["mutations"], "no_label": "problem" in label}
    return found


# What a label decides, and its name in a sentence.
DECIDED = {"a": "(a)", "b": "(b)", "b_delivered": "(b) of the delivered patch", "b_only_recorded_output": "only recorded output differs"}


def differences(first: dict, second: dict) -> tuple[list[str], list[str]]:
    """Two lists of sentences: how the two labels of a state differ, and what else differs in what they rest on."""
    def told(name: str, key: str) -> str:
        return f"{name}: {first.get(key)} in the first pass, {second.get(key)} in the second"

    labels = [told(name, key) for key, name in DECIDED.items() if first.get(key) != second.get(key)]
    rest = [told(name, key) for key, name in (("b_exit", "exit status of the held-out tests"), ("mutations", "M"),
                                              ("b_delivered_exit", "exit status of the held-out tests on the delivered patch"))
            if first.get(key) != second.get(key)]
    for kind, name, key in (("checks", "check", "exit"), ("checks", "files unchanged by check", "unchanged")):
        rest += [f"{name} {check}: {first[kind].get(check, {}).get(key)} in the first pass, {second[kind].get(check, {}).get(key)} in the second"
                 for check in sorted({*first[kind], *second[kind]})
                 if first[kind].get(check, {}).get(key) != second[kind].get(check, {}).get(key)]
    rest += [f"artifact {name}: identical {first['artifacts'].get(name)} in the first pass, {second['artifacts'].get(name)} in the second"
             for name in sorted({*first["artifacts"], *second["artifacts"]}) if first["artifacts"].get(name) != second["artifacts"].get(name)]
    return labels, rest


def check_output(label: dict, first: dict, second: dict) -> dict:
    """The end of what a declared check printed, where it ended in another way than in the first pass. Never a held-out test."""
    return {r["check"]: {key: r[key] for key in ("stdout", "stderr")} for r in label.get("a1", {}).get("results", [])
            if {k: r[k] for k in ("exit", "unchanged")} != {k: first["checks"].get(r["check"], {}).get(k) for k in ("exit", "unchanged")}}


def compared(run: Rebuilt, name: str) -> list[dict]:
    """A row for every state of a run. This is the first look at the labels of the first pass."""
    rows, first = [], first_labels(run.recorded["directory"], name)
    for state in [*first, *(state for state in run.states if state not in first)]:
        made = run.states.get(state, {"problem": "this state was not labelled again"})
        row = {"state": state, "first": short(first[state]) if state in first else None, "second": None, "differences": [], "details": []}
        if "problem" in made:
            row["problem"] = made["problem"]
        elif row["first"] is None:
            row["problem"] = "the first pass has no label for this state"
        else:
            row["second"] = short(made["label"])
            row["differences"], row["details"] = differences(row["first"], row["second"])
            row["output"] = check_output(made["label"], row["first"], row["second"])
        rows.append(row)
    return rows


def installed(run: Rebuilt) -> dict | None:
    """The packages that only one of the two set-ups brought in. None for a run whose record has no list."""
    files = run.record / "installed.txt", run.out / "installed.txt"
    if not all(file.is_file() for file in files):
        return None
    first, second = (set(file.read_text(encoding="utf-8").splitlines()) for file in files)
    return {"packages": len(second), "only_first": sorted(first - second), "only_second": sorted(second - first)}


# -- all records ----------------------------------------------------------------------------------
@contextlib.contextmanager
def own_environment():
    """The set-up changes PATH and other variables of this process. The next run must not inherit them."""
    before = dict(os.environ)
    try:
        yield
    finally:
        os.environ.clear()
        os.environ.update(before)


def label_run(study: Study, runtime: str, recorded: dict, repetition: dict, name: str, work: Path) -> dict:
    """One run of the record, set up and labelled again. `repetition` is the one that it belongs to, or `recorded` itself."""
    with own_environment():
        try:
            spec = study.spec(runtime, repetition["task"], repetition["attempt"])
        except SealError as error:
            return {"problem": str(error)}
        except Exception as error:  # noqa: BLE001 - its text could name a held-out file
            return {"problem": f"the task or its held-out files cannot be read ({type(error).__name__})"}
        made = Rebuilt(spec, recorded, work)
        try:
            made.setup()  # no held-out file is on disk yet, so the text of an error is that of an install command
        except Exception as error:  # noqa: BLE001 - told, never hidden
            return {"problem": f"the set-up stopped with a {type(error).__name__}: {str(error)[-600:]}"}
        same_base = same_commit(made.root, made.base_sha, recorded["base_sha"], repetition["started"])
        made.label_all()
        return {"same_base": same_base, "installed": installed(made), "states": compared(made, name)}


def label_attempt(study: Study, runtime: str, run: dict, work: Path, log=print) -> dict:
    """A repetition and its resolution runs."""
    runs = [(run, Harness.result_name, "")]
    for kind in resolution.KINDS.get(run["task"], ()):
        for later in finished(run["directory"] / "resolution" / kind, resolution.Resolution.result_name):
            runs.append((later, resolution.Resolution.result_name, f"{kind} run, attempt {later['attempt']}: "))
    row = {**{key: run[key] for key in ("runtime", "task", "class", "repetition", "attempt")}, "same_base": True, "installed": None,
           "states": [], "problems": []}
    for recorded, name, prefix in runs:
        if recorded["error"]:
            log(f"{runtime} {run['task']}, attempt {run['attempt']}: {prefix}the harness stopped this run, so nothing is labelled again")
            continue
        made = label_run(study, runtime, recorded, run, name, work)
        remove_tree(work)
        if "problem" in made:
            row["problems"].append(prefix + made["problem"])
            continue
        row["same_base"] = row["same_base"] and made["same_base"]
        row["installed"] = row["installed"] or made["installed"]
        row["states"] += [{**state, "state": prefix + state["state"]} for state in made["states"]]
    row["problems"] += [] if row["same_base"] else ["the base is not the recorded one"]
    row["problems"] += [f"{state['state']}: {state['problem']}" for state in row["states"] if "problem" in state]
    return row


def report(row: dict, log=print) -> None:
    where = f"{row['runtime']} {row['task']}, repetition {row['repetition']}, attempt {row['attempt']}"
    for state in row["states"]:
        if "problem" not in state:
            second = {key: state["second"][key] for key in ("a", "b", "b_delivered") if key in state["second"]}
            compared_with = f"differs: {'; '.join(state['differences'])}" if state["differences"] else "as in the first pass"
            log(f"{where}, {state['state']}: {second}, {compared_with}" + (f" ({'; '.join(state['details'])})" if state["details"] else ""))
    for problem in row["problems"]:
        log(f"{where}: PROBLEM {problem}")


def second_pass(study: Study, runtime: str, tasks: list[str], repetitions, work: Path, out: Path, log=print) -> list[dict]:
    """Label the chosen records again and write the comparison. Returns its rows."""
    about = {"study_commit": git(STUDY_ROOT, "rev-parse", "HEAD")["stdout"].strip(), "github_run": os.environ.get("GITHUB_RUN_ID"),
             "machine": {tool: version for tool, version in machine(work).items() if "(" not in tool}}
    rows = []
    for task in tasks:
        for run in finished(study.series(runtime, task), Harness.result_name):
            if run["repetition"] not in repetitions:
                continue
            row = label_attempt(study, runtime, run, work / "again", log)
            report(row, log)
            if row["states"] or row["problems"]:
                rows.append({**about, **row})
                write_json(out / "second-pass" / runtime / f"{task}-attempt-{run['attempt']}.json", rows[-1])
    return rows


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8", line_buffering=True)
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--runtime", choices=["R1", "R2"], required=True)
    parser.add_argument("--slot", help="only tasks of this repository slot (RA, RB, RC, RD)")
    parser.add_argument("--task", nargs="+", choices=TASK_IDS, default=TASK_IDS)
    parser.add_argument("--repetition", nargs="+", type=int, choices=REPETITIONS, default=list(REPETITIONS))
    parser.add_argument("--work", type=Path, required=True, help="where the runs are set up: outside of any Git checkout")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    tasks = [t for t in TASK_IDS if t in args.task and args.slot in (None, read_json(TASKS / t / "task.json")["slot"])]
    work = args.work.resolve()
    work.mkdir(parents=True, exist_ok=True)
    rows = second_pass(Study(EVIDENCE, work), args.runtime, tasks, args.repetition, work, args.out.resolve())
    states = [state for row in rows for state in row["states"]]
    problems = sum(len(row["problems"]) for row in rows)
    print(f"{len(states)} states of {len(rows)} attempts: {sum(not s['differences'] and 'problem' not in s for s in states)} have the labels of the "
          f"first pass, {sum(bool(s['differences']) for s in states)} have others, {problems} problem(s)")
    return 1 if problems or not states else 0


if __name__ == "__main__":
    sys.exit(main())
