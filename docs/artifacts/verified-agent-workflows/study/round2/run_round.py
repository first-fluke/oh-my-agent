#!/usr/bin/env python3
"""Run round two: eight tasks and two sessions, three times with each agent (DESIGN-2.md, sections 5, 6, 8 and 11).

    python round2/run_round.py --plan                                   what is missing
    python round2/run_round.py --check --runtime R1 --work DIR          whether it could start. It starts nothing
    python round2/run_round.py --runtime R1 --work DIR --minutes 100    run what is missing. After 100 minutes nothing new starts
    python round2/run_round.py --smoke --runtime R1 --work DIR          the smoke run, on a commit of round one. It counts nowhere

This is the runner of round one (harness/run_study.py) with the tasks of this round. It keeps its rules: an attempt that has a
record is never run again, one that was cut off is closed as a failure of the harness, and a limit or a refused key stops
everything and costs nothing. After a stop, the same command goes on. What differs:

- The records are under `evidence/round2/<runtime>/<task>/attempt-<n>/`, and those of the smoke run under `evidence/round2/smoke/`.
- A lost attempt is repeated at most twice for each task and agent, as in round one, and a session is started again at most twice
  for each of its three repetitions (section 8.3). There are no resolution runs.
- Before each attempt it asks whether OMA is the release of this round, with the integrity that npm noted (round2/release.py), and
  whether the box of the agents works (round2/agents.py).

Both agents run at the same time, each as a user of its own with a clone and a --work of its own.
Exit status: 0 if nothing is missing in the chosen part, 1 after a problem, 3 if it has stopped before the end without one.
"""
from __future__ import annotations

import argparse
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from harness.drivers import RUNTIMES  # noqa: E402
from harness.run_study import (  # noqa: E402
    DONE, PRICES, PROBLEM, REPETITIONS, Locked, Study, _realisation, attempts, machine, only_runner, open_repetitions)
from harness.run_task import EVIDENCE  # noqa: E402
from oracle import seal as round_one  # noqa: E402
from round2 import agents, release, seal  # noqa: E402
from round2.attempt import Attempt  # noqa: E402
from round2.definitions import EIGHT, SESSIONS, SMOKE, load, load_smoke  # noqa: E402
from round2.session import SessionRun  # noqa: E402
from studylib.common import STUDY_ROOT, git, run  # noqa: E402
from studylib.tasks import TASKS, load_task  # noqa: E402

RECORDS = EVIDENCE / "round2"


def smoke_heldout(spec: dict) -> dict:
    """The smoke run with upstream's tests for S10, from the list of round one, which has been public since its runs."""
    return {**spec, "oracle": {**spec["oracle"], "heldout": {"S10": round_one.heldout_for(load_task(TASKS / "S10"))}}}


class Round(Study):
    """What is missing under `evidence`, and how to run it. The self-test passes its own tasks and agents."""

    def __init__(self, evidence: Path, work: Path | None, *, load=load, heldout=seal.with_heldout, driver=agents.load_driver, ready=None,
                 minutes: float | None = None, **more):
        super().__init__(evidence, work, load=load, heldout=heldout, driver=driver, **more)
        self.ready = ready or (lambda runtime: release.problem(self.work) or agents.box_problem(self.work) or driver(runtime).problem(self.work))
        self.until = minutes and time.monotonic() + 60 * minutes

    def spec(self, runtime: str, task: str, number: int) -> dict:
        return {**self.heldout(self.load(task, f"study-{runtime}-{task}-{number}".lower())), "runtime": runtime}

    def repetition(self, runtime: str, task: str, number: int) -> Attempt | SessionRun:
        spec = self.spec(runtime, task, number)
        return (SessionRun if spec["class"] == "session" else Attempt)(spec, self.driver(runtime), self.home(runtime, task, number))

    def kinds(self, result: dict) -> list[str]:
        return []

    def open(self, task: str, history: list[dict], repetitions) -> list[int]:
        """A session has two more starts for each repetition, a task two for all three."""
        if not task.startswith("Q"):
            return open_repetitions(history, repetitions)
        return [one for one in repetitions if open_repetitions([a for a in history if a["repetition"] == one], (one,))]

    def problem(self, runtime: str) -> str | None:
        return self.ready(runtime)

    def enough(self, runtime: str) -> str | None:
        return "the time of --minutes is over" if self.until and time.monotonic() >= self.until else super().enough(runtime)


def plan(study: Round, runtimes: list[str], tasks: list[str], repetitions) -> str:
    """What the records say, and what would run. If every open repetition counts at the next try, nothing more is needed."""
    lines = []
    for runtime in runtimes:
        lines += ["", f"{runtime}: " + ", ".join(f"{key} {value}" for key, value in RUNTIMES[runtime].items() if value), "",
                  "| Task | Counts | Lost | Stopped by a limit | Repetitions to run |", "|---|---|---|---|---|"]
        for task in tasks:
            history = attempts(study.series(runtime, task))
            counting, stopped = (sum(bool(_realisation(a).get(key)) for a in history) for key in ("realised", "limit_stopped"))
            to_run = ", ".join(map(str, study.open(task, history, repetitions))) or "none"
            lines.append(f"| {task} | {counting} | {len(history) - counting - stopped} | {stopped} | {to_run} |")
        lines += ["", f"Spent: {study.bill(runtime)}."] if runtime in PRICES else []
    return "\n".join(lines[1:])


def problems(study: Round, runtime: str, tasks=()) -> list[str]:
    """Why the runner cannot start on this machine now. For `tasks` it also loads what an attempt needs, with upstream's tests."""
    work, found = study.work, []
    work.mkdir(parents=True, exist_ok=True)
    found += [f"{tool} does not say its version in {work}, so no record could name it" for tool, said in machine(work).items() if not said]
    if run(["git", "rev-parse", "--show-toplevel"], work)["exit"] == 0:
        found.append(f"--work {work} lies in a Git checkout. Choose a folder outside of any")
    if problem := study.problem(runtime):
        found.append(problem)
    if git(STUDY_ROOT, "status", "--porcelain", "--untracked-files=no", "--", ".")["stdout"].strip():
        found.append("the study's files differ from the last commit, so a record could not name the code that made it")
    for task in tasks:
        try:
            study.spec(runtime, task, 1)
        except seal.SealError as error:
            return [*found, str(error)]
        except Exception as error:  # noqa: BLE001 - its text stays out, because it could quote the fix
            found.append(f"{task}: its definition or upstream's tests cannot be read ({type(error).__name__})")
    return found


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8", line_buffering=True)
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--plan", action="store_true", help="print what is missing; start nothing")
    parser.add_argument("--check", action="store_true", help="say whether the chosen part could start; start nothing")
    parser.add_argument("--smoke", action="store_true", help="the smoke run instead of the round")
    parser.add_argument("--runtime", choices=list(RUNTIMES))
    parser.add_argument("--task", nargs="+", choices=[*EIGHT, *SESSIONS, *SMOKE])
    parser.add_argument("--repetition", nargs="+", type=int, choices=REPETITIONS, default=list(REPETITIONS))
    parser.add_argument("--work", type=Path, help="where the agents work: outside of any Git checkout")
    parser.add_argument("--minutes", type=float, metavar="N", help="start no attempt after N minutes")
    parser.add_argument("--stop-at-usd", type=float, metavar="N", help="R2 only: stop before an attempt that could bring its records "
                                                                       "above N USD at list prices")
    args = parser.parse_args()
    names = SMOKE if args.smoke else (*EIGHT, *SESSIONS)
    tasks, repetitions = [name for name in names if name in (args.task or names)], [1] if args.smoke else sorted(set(args.repetition))
    records, more = (RECORDS / "smoke", {"load": load_smoke, "heldout": smoke_heldout}) if args.smoke else (RECORDS, {})
    if args.plan:
        print(plan(Round(records, args.work, **more), [args.runtime] if args.runtime else list(RUNTIMES), tasks, repetitions))
        return DONE
    if not (args.runtime and args.work and tasks):
        parser.error("--runtime and --work are needed, and --task has to fit --smoke")
    if args.stop_at_usd is not None and args.runtime not in PRICES:
        parser.error("--stop-at-usd knows the prices of R2 only")
    study = Round(records, args.work, minutes=args.minutes, stop_at=args.stop_at_usd, **more)
    found = problems(study, args.runtime, tasks if args.check else tasks[:1])
    if found:
        print("\n".join(["Nothing was started:", *(f"- {problem}" for problem in found)]))
        return PROBLEM
    if args.check:
        print(f"Ready: {args.runtime} could start here with {', '.join(tasks)}. Nothing was started")
        return DONE
    study.about = {"study_commit": git(STUDY_ROOT, "rev-parse", "HEAD")["stdout"].strip(), "oma": release.VERSION,
                   "oma_commit": release.COMMIT, "machine": machine(study.work), "pins": RUNTIMES[args.runtime]}
    try:
        with only_runner(records):
            return study.run(args.runtime, tasks, repetitions)
    except Locked as error:
        print(error)
        return PROBLEM


if __name__ == "__main__":
    sys.exit(main())
