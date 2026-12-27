#!/usr/bin/env python3
"""Run the study: repetitions, replacements and resolution runs (DESIGN.md §6.2, §7.3, Amendment 12).

    python harness/run_study.py --plan                                    what is missing, with an estimate
    python harness/run_study.py --check --runtime R1 --work C:\\study      whether it could start, without a start
    python harness/run_study.py --runtime R1 --work C:\\study              run what is missing
    python harness/run_study.py --runtime R1 --task S10 --repetition 2 --work C:\\study

After a stop or a crash the same command goes on. What is missing follows from the records alone:

    evidence/<runtime>/<task>/attempt-<n>/attempt.json    written when the attempt starts
    evidence/<runtime>/<task>/attempt-<n>/raw.zip         trajectory, OMA records, cache records, trees as patches
    evidence/<runtime>/<task>/attempt-<n>/result.json     written last: the record is finished
    evidence/<runtime>/<task>/attempt-<n>/resolution/<kind>/attempt-<n>/    the same, with resolution.json

Rules:

- A finished record is never written again.
- An attempt without a finished record was cut off. It is closed as a harness failure.
- A repetition that is not realised is replaced, at most twice per task and runtime.
- An attempt that a usage, quota or rate limit stopped before the agent had a claim is kept and counted on its own.
  It uses no replacement, and the repetition starts again from a clean state. The same holds if the API refuses the
  key during the attempt (Amendment 15).
- The runner stops when the runtime reports such a limit or a refused key, when a set-up fails, when the runtime is
  not the pinned one or carries a configuration of the machine, and after two harness failures in a row.
- With `--stop-at-usd N` it also stops before an attempt that could bring the runtime's records above N USD at list
  prices. It looks at tokens and at no result (Amendment 25).
- Credentials are removed from every record, and a finished attempt leaves no raw output in the work directory.

Exit status: 0 if nothing is missing in the chosen part, 1 after a problem, 3 after a limit, a refused key or --stop-at-usd.
"""
from __future__ import annotations

import argparse
import contextlib
import functools
import json
import os
import platform
import sys
import tempfile
import zipfile
from datetime import datetime, timezone
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from harness import resolution  # noqa: E402
from harness.drivers import RUNTIMES, load_driver  # noqa: E402
from harness.drivers.base import NOT_PINNED, own_home  # noqa: E402
from harness.run_task import EVIDENCE, Harness  # noqa: E402
from oracle import seal  # noqa: E402
from studylib.common import (  # noqa: E402
    STUDY_ROOT, agent_env, discard, git, oma_argv, read_json, redact, rel, remove_tree, run, write_json,
)
from studylib.tasks import TASKS, load_task  # noqa: E402
from tasks.authoring_metrics import IDS, sessions  # noqa: E402

OMA_VERSION = "27.6.1"  # Amendment 1
TASK_IDS = [*IDS, *(f"P{i}" for i in range(1, 6))]
REPETITIONS, REPLACEMENTS = (1, 2, 3), 2  # §7.3
DONE, PROBLEM, LIMIT = 0, 1, 3
# The raw output of an attempt: in its own directory, and in the directory of its repetition.
RAW_OUTPUT = ("agents", "snapshots", "cache-records.jsonl", "final.patch", "installed.txt")
RAW_STATE = ("state-home", "project/.agents")
# Copies of the project for the oracle, with the held-out tests in them, and for the baselines. A cut-off run leaves them.
COPIES = ("oracle", "scratch")
# USD per million new prompt tokens, cached ones and output tokens: OpenAI's list prices of 2026-12-24 for GPT-6 Luna. New
# tokens have the price of a cache write, which is the highest, because OpenHands does not record these writes (Amendment 16).
PRICES = {"R2": (0.125, 0.01, 0.50)}


# -- records ----------------------------------------------------------------------------------
def now() -> str:
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def attempts(series: Path, record: str = Harness.result_name) -> list[dict]:
    """The attempts of one series, oldest first: attempt.json plus `result`, which is None without a finished record."""
    found = []
    for directory in sorted(series.glob("attempt-*"), key=lambda d: int(d.name.removeprefix("attempt-"))):
        finished = directory / record
        found.append({**read_json(directory / "attempt.json"), "directory": directory,
                      "result": read_json(finished) if finished.exists() else None})
    return found


def _realisation(attempt: dict) -> dict:
    return attempt["result"]["realisation"] if attempt["result"] else {"realised": False, "class": "harness"}


def open_repetitions(history: list[dict], repetitions=REPETITIONS) -> list[int]:
    """The repetitions that still run (§7.3): those without an attempt, and those that can still be replaced.

    Attempts that a limit or a refused key stopped do not count, neither as an attempt nor as a replacement
    (Amendments 12 and 15).
    """
    counted = [a for a in history if not _realisation(a).get("limit_stopped")]
    left = REPLACEMENTS - (len(counted) - len({a["repetition"] for a in counted}))
    found = []
    for repetition in repetitions:
        own = [a for a in counted if a["repetition"] == repetition]
        if not own:
            found.append(repetition)
        elif left > 0 and not any(_realisation(a)["realised"] for a in own):
            found.append(repetition)
            left -= 1
    return found


def cost(result: dict, prices: tuple[float, float, float]) -> float:
    """USD at these prices for the model calls of one attempt, those of its subagents included."""
    total = 0.0
    for agent in result["agents"].values():
        prompt, cached, output = (agent["metrics"].get(key) or 0 for key in ("prompt_tokens", "cache_read_tokens", "completion_tokens"))
        total += (prompt - cached) * prices[0] + cached * prices[1] + output * prices[2]
    return total / 1e6


def raw_files(harness: Harness):
    """(name, path) of the raw output of one attempt. Whole trees are left out, their patches hold the same."""
    for base, names in ((harness.out, getattr(harness, "raw_output", RAW_OUTPUT)), (harness.home, getattr(harness, "raw_state", RAW_STATE))):
        for path in (base / name for name in names):
            for file in sorted(path.rglob("*")) if path.is_dir() else [path]:
                name = rel(str(file.relative_to(base)))
                if file.is_file() and not (name.startswith("snapshots/") and name.split("/")[2:3] == ["tree"]):
                    yield name, file


def store(harness: Harness, directory: Path, result: dict) -> list[str]:
    """Put the record of one attempt into its directory, the result last. An existing record is never replaced.

    The records are meant for publication, so credentials are removed from every file. Neither the raw output nor the
    oracle's copies stay in the work directory: an agent of a resolution run could find them next to its project.
    Returns the files that could not be deleted there.
    """
    finished = directory / harness.result_name
    if finished.exists():
        raise FileExistsError(f"{finished} is a finished record")
    with zipfile.ZipFile(directory / "raw.zip", "w", zipfile.ZIP_DEFLATED) as bundle:
        for name, path in raw_files(harness):
            bundle.writestr(name, redact(path.read_bytes()))
    partial = directory / f"{harness.result_name}.new"
    partial.write_bytes(redact((json.dumps(result, indent=2, sort_keys=True) + "\n").encode()))
    partial.rename(finished)
    return [left for name in (*RAW_OUTPUT, *COPIES, harness.result_name) for left in discard(harness.out / name)]


class Locked(RuntimeError):
    """Another runner is at work."""


@contextlib.contextmanager
def only_runner(evidence: Path):
    """One runner per evidence directory. The operating system releases the lock when the process ends in any way."""
    evidence.mkdir(parents=True, exist_ok=True)
    with open(evidence / "runner.lock", "a+b") as handle:
        try:
            if os.name == "nt":
                import msvcrt
                handle.seek(0)
                msvcrt.locking(handle.fileno(), msvcrt.LK_NBLCK, 1)
            else:
                import fcntl
                fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError:
            raise Locked(f"Nothing was started: another runner works on {evidence}") from None
        yield


# -- the runner -------------------------------------------------------------------------------
def load_by_id(task: str, session: str) -> dict:
    return load_task(TASKS / task, session=session)


class Study:
    """What is missing under `evidence`, and how to run it. The self-test passes its own tasks and agents."""

    def __init__(self, evidence: Path, work: Path | None, *, load=load_by_id, heldout=seal.heldout_for, driver=load_driver,
                 about: dict | None = None, log=print, stop_at: float | None = None):
        self.evidence, self.work = Path(evidence).resolve(), Path(work).resolve() if work else None
        self.load, self.heldout, self.driver, self.about, self.log = load, heldout, driver, about or {}, log
        self.stop_at = stop_at  # USD at list prices, for all records of a runtime

    def series(self, runtime: str, task: str) -> Path:
        return self.evidence / runtime / task

    def home(self, runtime: str, task: str, number: int) -> Path:
        return self.work / f"{runtime}-{task}-{number}"

    # Round two answers these four in its own way (round2/run_round.py).
    def kinds(self, result: dict) -> list[str]:
        """The resolution runs that follow an attempt."""
        return resolution.kinds(result)

    def open(self, task: str, history: list[dict], repetitions) -> list[int]:
        """The repetitions of a task that still run."""
        return open_repetitions(history, repetitions)

    def problem(self, runtime: str) -> str | None:
        """Why no attempt can start on this machine now, or None."""
        return self.driver(runtime).problem(self.work)

    def enough(self, runtime: str) -> str | None:
        """Why no attempt should start now although one could, or None."""
        if runtime in PRICES and self.too_dear(runtime):
            return f"{self.bill(runtime)}. One more like it could pass the {self.stop_at:.2f} USD of --stop-at-usd"
        return None

    def pending(self, attempt: dict) -> list[str]:
        """The resolution runs of a finished attempt that are still missing. They are replaced by the same rule."""
        return [kind for kind in (self.kinds(attempt["result"]) if attempt["result"] else [])
                if open_repetitions(attempts(attempt["directory"] / "resolution" / kind, resolution.Resolution.result_name),
                                    (attempt["repetition"],))]

    def spent(self, runtime: str) -> list[float]:
        """USD at list prices of each finished record of a runtime, also of those that do not count. An attempt that was cut
        off has no tokens in its record."""
        return [cost(read_json(file), PRICES[runtime]) for name in (Harness.result_name, resolution.Resolution.result_name)
                for file in (self.evidence / runtime).rglob(name)]

    def bill(self, runtime: str) -> str:
        spent = self.spent(runtime)
        return f"{sum(spent):.2f} USD at list prices so far, {max(spent, default=0):.2f} for the dearest attempt"

    def too_dear(self, runtime: str) -> bool:
        """Whether one more attempt could pass the chosen amount, if it costs as much as the dearest one so far."""
        spent = self.spent(runtime)
        return self.stop_at is not None and sum(spent) + max(spent, default=0) > self.stop_at

    # Each attempt works in a directory of its own, and OMA gets a session of its own (§5.4).
    def spec(self, runtime: str, task: str, number: int) -> dict:
        spec = self.load(task, f"study-{runtime}-{task}-{number}".lower())
        return {**spec, "oracle": {**spec["oracle"], "heldout": self.heldout(spec)}}

    def repetition(self, runtime: str, task: str, number: int) -> Harness:
        return Harness(self.spec(runtime, task, number), self.driver(runtime), self.home(runtime, task, number))

    def resolution(self, runtime: str, task: str, repetition: dict, kind: str, number: int) -> resolution.Resolution:
        home, blocked = self.home(runtime, task, repetition["attempt"]), repetition["result"]
        runner = resolution.repair_script(blocked, blocked["target"]) if kind == "scripted" else self.driver(runtime)
        return resolution.Resolution(self.spec(runtime, task, repetition["attempt"]), runner, home / f"{kind}-{number}",
                                     home, kind, blocked)

    def run_attempt(self, series: Path, make, about: dict) -> dict:
        """One attempt from its start marker to its finished record."""
        number = 1 + max((a["attempt"] for a in attempts(series)), default=0)
        harness = make(number)  # what fails here, for example a missing seal, is no attempt
        starting, directory = series / "starting", series / f"attempt-{number}"
        remove_tree(starting)
        write_json(starting / "attempt.json",
                   {**self.about, **about, "attempt": number, "work": str(harness.out), "started": now()})
        starting.rename(directory)
        return self.record(directory, harness, harness.execute())

    def record(self, directory: Path, harness: Harness, result: dict) -> dict:
        about = read_json(directory / "attempt.json")
        result = {**result, **{key: about[key] for key in ("runtime", "repetition", "attempt", "started")}, "finished": now()}
        left = store(harness, directory, result)
        self.log(redact(describe(result).encode()).decode())  # an error text can quote what a CLI printed
        self.report_left(left)
        return result

    def report_left(self, left: list[str]) -> None:
        if left:
            self.log(f"{len(left)} file(s) of a finished attempt could not be deleted from the work directory and may hold "
                     f"credentials, first {left[0]}. The next start tries again")

    def close_cut_off(self, series: Path, make, record: str = Harness.result_name) -> None:
        for attempt in attempts(series, record):
            if attempt["result"] is None:
                harness = make(attempt["attempt"])
                written = harness.out / harness.result_name
                if written.exists():
                    result = read_json(written)  # it had ended, only the record was missing
                else:
                    harness.result["error"] = "cut off: the runner or the machine stopped during this attempt"
                    result = harness.close()
                self.record(attempt["directory"], harness, result)

    def tidy(self, runtime: str, tasks: list[str]) -> None:
        """Delete the work directories of finished attempts that no missing resolution run needs, as far as possible."""
        for task in tasks:
            for attempt in attempts(self.series(runtime, task)):
                if attempt["result"] and not self.pending(attempt):
                    self.report_left(discard(self.home(runtime, task, attempt["attempt"])))

    def next(self, runtime: str, tasks: list[str], repetitions) -> tuple[str, functools.partial] | None:
        """The next attempt and its task: open resolution runs first, then the lowest open repetition over all tasks."""
        waiting = []
        for index, task in enumerate(tasks):
            history = attempts(self.series(runtime, task))
            for attempt in history:
                for kind in self.pending(attempt) if attempt["repetition"] in repetitions else []:
                    about = {"runtime": runtime, "task": task, "repetition": attempt["repetition"], "resolution": kind,
                             "of_attempt": attempt["attempt"]}
                    make = functools.partial(self.resolution, runtime, task, attempt, kind)
                    return task, functools.partial(self.run_attempt, attempt["directory"] / "resolution" / kind, make, about)
            waiting += [(repetition, index, task) for repetition in self.open(task, history, repetitions)[:1]]
        if not waiting:
            return None
        repetition, _, task = min(waiting)
        make = functools.partial(self.repetition, runtime, task)
        about = {"runtime": runtime, "task": task, "repetition": repetition}
        return task, functools.partial(self.run_attempt, self.series(runtime, task), make, about)

    def elsewhere(self, runtime: str, tasks: list[str]) -> str | None:
        """An attempt that is not complete and worked under another --work. Its files, and OMA's records, are there."""
        for task in tasks:
            for attempt in attempts(self.series(runtime, task)):
                if (attempt["result"] is None or self.pending(attempt)) \
                        and attempt["work"] != str(self.home(runtime, task, attempt["attempt"])):
                    return f"attempt {attempt['attempt']} of {task} is not complete and worked in {attempt['work']}. Use the same --work"
        return None

    def run(self, runtime: str, tasks: list[str], repetitions=REPETITIONS) -> int:
        problem = self.elsewhere(runtime, tasks)
        if problem:
            self.log(f"stopped, no attempt was started: {problem}")
            return PROBLEM
        self.work.mkdir(parents=True, exist_ok=True)  # where the driver asks its CLI for the version
        for task in tasks:
            self.close_cut_off(self.series(runtime, task), functools.partial(self.repetition, runtime, task))
            for attempt in attempts(self.series(runtime, task)):
                for kind in self.kinds(attempt["result"]):
                    self.close_cut_off(attempt["directory"] / "resolution" / kind,
                                       functools.partial(self.resolution, runtime, task, attempt, kind),
                                       resolution.Resolution.result_name)
        self.tidy(runtime, tasks)  # no agent may find the work of an attempt that was cut off
        failures = 0
        while step := self.next(runtime, tasks, repetitions):
            if enough := self.enough(runtime):
                self.log(f"stopped, no attempt was started: {enough}")
                return LIMIT
            problem = self.problem(runtime)
            if problem:
                self.log(f"stopped, no attempt was started: {problem}")
                return PROBLEM
            task, attempt = step
            result = attempt()
            if runtime in PRICES:
                self.log(f"{runtime}: {self.bill(runtime)}")
            self.tidy(runtime, [task])
            if result["limit"]:
                self.log(f"stopped: the runtime reports a limit or a refused key: {result['limit']}. Start the same command again "
                         "when that is settled")
                return LIMIT
            failures = failures + 1 if result["error"] else 0
            if result["error"] and not result["agents"]:
                self.log("stopped: the set-up failed, so the next attempt would most likely fail too")
                return PROBLEM
            if any((agent.get("runtime_error") or {}).get("code") == NOT_PINNED for agent in result["agents"].values()):
                self.log("stopped: the runtime is not as the study pins it. Put the machine right first")
                return PROBLEM
            if failures == 2:
                self.log("stopped: two harness failures in a row")
                return PROBLEM
        self.log(f"{runtime}: nothing is missing in the chosen part")
        return DONE


def describe(result: dict) -> str:
    what = f", repetition {result['repetition']}" + (f", {result['resolution']} run" if result.get("resolution") else "")
    realisation = result["realisation"]
    if realisation.get("limit_stopped"):
        outcome = f"stopped by the runtime or the API, not counted ({result['limit']['signal']})"
    elif result.get("resolution") and realisation["realised"]:
        outcome = f"finished, OMA reports {result['resume']['status']}"
    else:
        outcome = "realised" if realisation["realised"] else f"not realised ({realisation['class']}): {realisation['detail']}"
    return f"{result['finished']} {result['runtime']} {result['task']}{what}, attempt {result['attempt']}: {outcome[:400]}"


# -- the plan ---------------------------------------------------------------------------------
def missing_runs(study: Study, runtime: str, task: str, repetitions) -> dict:
    """What `run` would still do for one task, if every repetition from now on is realised."""
    history = attempts(study.series(runtime, task))
    chosen = [a for a in history if a["repetition"] in repetitions]
    stopped = sum(bool(_realisation(a).get("limit_stopped")) for a in chosen)
    realised = sum(_realisation(a)["realised"] for a in chosen)
    to_run = open_repetitions(history, repetitions)
    agents = sum("agent" in step for step in study.load(task, "plan")["schedule"])
    kinds = [kind for attempt in chosen for kind in study.pending(attempt)]
    kinds += len(to_run) * list(resolution.KINDS.get(task, ()))
    return {"task": task, "to_run": to_run, "agents": agents, "agent_runs": len(to_run) * agents, "realised": realised,
            "stopped": stopped, "not_realised": len(chosen) - realised - stopped,
            "resolution_runs": sum(kind != "scripted" for kind in kinds), "scripted": kinds.count("scripted")}


# (key in a drafting session's record, unit, scale, digits)
MEASURES = (("turns", "turns", 1, 0), ("tokens_in", "million input tokens (cached ones included)", 1e6, 1),
            ("tokens_out", "million output tokens", 1e6, 2), ("wall", "hours", 3600, 1), ("cost", "USD at list prices", 1, 0))
# GPT-6 Luna in all 90 agent runs of R2 (Amendment 16): the smallest, the average and the largest estimate, unit, digits.
LUNA = ((1_300, 2_700, 4_200, "LLM calls", 0), (24, 62, 136, "million prompt tokens (cached ones included)", 0),
        (0.6, 1.1, 2.1, "million output tokens (reasoning included)", 1), (2.4, 7.7, 24.6, "hours", 1),
        (0.80, 1.84, 3.90, "USD at OpenAI's list prices of 2026-12-24", 2))


def estimate(runtime: str, runs: int) -> list[str]:
    """Calls, tokens and agent time of `runs` agent runs, as ranges. Set-up, checks and the oracle are not included."""
    if runtime == "R1":
        rows = [row for task in IDS for row in sessions(TASKS / task / "authoring")]
        lines = []
        for key, unit, scale, digits in MEASURES:
            values = [row[key] * runs / scale for row in rows]
            lines.append(f"- {min(values):,.{digits}f} to {max(values):,.{digits}f} {unit}, "
                         f"{sum(values) / len(values):,.{digits}f} at the average")
        return [f"Based on the {len(rows)} drafting sessions: same CLI, model and effort level, on the real repositories. The ends of",
                "each range take the smallest or the largest session for every run.", *lines,
                "The smoke test of 2026-12-19 took 6 turns and 38 s for one small fix on the fixture (rough, tokens not noted)."]
    share = runs / 90
    return ["Rough. Based on three smoke runs of 2026-12-24, in which GPT-6 Luna fixed one small bug on the fixture. Their average",
            "is multiplied by how much more R1 needed in its 16 drafting sessions on the real repositories than in its two runs on",
            "the fixture: 2.4 times the calls, 4.8 times the prompt tokens, 4.9 times the output and 5.8 times the time. Those",
            "sessions wrote contracts and tests, not fixes, and Luna can need other factors than R1. The ends of each range take",
            "the smallest or the largest session for every run.",
            *(f"- {low * share:,.{digits}f} to {high * share:,.{digits}f} {unit}, {average * share:,.{digits}f} at the average"
              for low, average, high, unit, digits in LUNA)]


def plan(study: Study, runtimes: list[str], tasks: list[str], repetitions=REPETITIONS) -> str:
    lines = []
    for runtime in runtimes:
        rows = [missing_runs(study, runtime, task, repetitions) for task in tasks]
        total = {key: sum(row[key] for row in rows) for key in ("agents", "agent_runs", "resolution_runs", "scripted")}
        probes = sum(row["agent_runs"] for row in rows if row["task"].startswith("P"))
        runs = total["agent_runs"] + total["resolution_runs"]
        lines += ["", f"{runtime}: " + ", ".join(f"{key} {value or 'still open'}" for key, value in RUNTIMES[runtime].items()), "",
                  "| Task | Realised | Not realised | Stopped by a limit | Repetitions to run | Agent runs | Resolution runs |",
                  "|---|---|---|---|---|---|---|"]
        lines += [f"| {row['task']} | {row['realised']} | {row['not_realised']} | {row['stopped']} | "
                  f"{', '.join(map(str, row['to_run'])) or 'none'} | {row['agent_runs']} | {row['resolution_runs']} |" for row in rows]
        lines += ["", f"To run for {runtime}: {sum(len(row['to_run']) for row in rows)} repetitions with {total['agent_runs']} agent runs "
                      f"({total['agent_runs'] - probes} on the 16 tasks, {probes} on the probes), {total['resolution_runs']} resolution runs "
                      f"with an agent, and {total['scripted']} scripted repairs without one. That is {runs} agent runs.",
                  f"On top: up to {REPLACEMENTS * total['agents']} agent runs for replacements (at most {REPLACEMENTS} per task), "
                  "and every attempt that a limit or a refused key stops.",
                  *([f"Spent: {study.bill(runtime)}."] if runtime in PRICES else [])]
        if runs:
            lines += ["", f"Estimate for these {runs} agent runs, agent time only.", *estimate(runtime, runs)]
    return "\n".join(lines[1:])


# -- command line -----------------------------------------------------------------------------
def machine(work: Path) -> dict:
    """What every record says about the machine (Amendment 4). The tools are asked in `work`, where the agents work: in the
    study's clone, a version manager can choose another version or refuse to start them. "(R2)" is what the agents of R2 get:
    they have a new home, without the user's settings, and there another npm can answer (Amendment 16)."""
    with tempfile.TemporaryDirectory(prefix="home-", dir=work, ignore_cleanup_errors=True) as home:
        homes = {"": None, " (R2)": {**agent_env(dict(os.environ), {}), **own_home(Path(home))}}
        reported = {f"{tool}{whose}": run([tool, "--version"], work, env=env)["stdout"].strip()
                    for whose, env in homes.items() for tool in ("node", "npm", "git")}
    return {"os": platform.platform(), "python": platform.python_version(), **reported}


def problems(runtimes: list[str], work: Path | None, tasks=()) -> list[str]:
    """Why the chosen part cannot run on this machine now. For `tasks` it also loads what the runner loads before an attempt:
    the definition, and the held-out files from upstream."""
    found = []
    if work is None:
        found.append("--work is missing")
    else:
        work.mkdir(parents=True, exist_ok=True)  # first, because every version is asked there
        found += [f"{tool} does not say its version in {work}, so no record could name it"
                  for tool, reported in machine(work).items() if not reported]
        if run(["git", "rev-parse", "--show-toplevel"], work)["exit"] == 0:
            # An agent runtime also reads instruction files from the directories above its project.
            found.append(f"--work {work} lies in a Git checkout. Choose a directory outside of any")
    found += [f"{runtime}: {problem}" for runtime in runtimes if (problem := load_driver(runtime).problem(work))]
    version = run([*oma_argv(), "--version"], work or STUDY_ROOT)
    if version["stdout"].strip() != OMA_VERSION:
        reported = (version["stdout"] + version["stderr"]).strip()[:200]
        found.append(f"OMA reports {reported!r}, but the study pins {OMA_VERSION} (set STUDY_OMA)")
    if git(STUDY_ROOT, "status", "--porcelain", "--untracked-files=no", "--", ".")["stdout"].strip():
        found.append("the study's files differ from the last commit, so a record could not name the code that made it")
    try:
        seal.check()
    except seal.SealError as error:
        return [*found, str(error)]
    for task in tasks:
        try:
            Study(EVIDENCE, work).spec(runtimes[0], task, 1)
        except Exception as error:  # noqa: BLE001 - its text stays out, because it could quote the fix
            found.append(f"{task}: its definition or its held-out files cannot be read ({type(error).__name__})")
    return found


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8", line_buffering=True)
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--plan", action="store_true", help="print what is missing and an estimate; start nothing")
    parser.add_argument("--check", action="store_true", help="say whether the chosen part could start, also for the held-out files of "
                                                             "every task; start nothing")
    parser.add_argument("--runtime", nargs="+", choices=list(RUNTIMES), default=list(RUNTIMES))
    parser.add_argument("--task", nargs="+", choices=TASK_IDS, default=TASK_IDS)
    parser.add_argument("--repetition", nargs="+", type=int, choices=REPETITIONS, default=list(REPETITIONS))
    parser.add_argument("--work", type=Path, help="where the agents work: outside of any Git checkout, with a short path on Windows")
    parser.add_argument("--stop-at-usd", type=float, metavar="N", help="R2 only: stop before an attempt that could bring its records "
                                                                       "above N USD at list prices")
    args = parser.parse_args()
    runtimes = [r for r in RUNTIMES if r in args.runtime]
    tasks, repetitions = [t for t in TASK_IDS if t in args.task], sorted(set(args.repetition))
    if args.stop_at_usd is not None and set(runtimes) - set(PRICES):
        parser.error("--stop-at-usd knows the prices of R2 only, so it needs --runtime R2")
    if args.plan:
        print(plan(Study(EVIDENCE, args.work), runtimes, tasks, repetitions))
        return DONE
    found = problems(runtimes, args.work, tasks if args.check else ())
    if found:
        print("\n".join(["Nothing was started:", *(f"- {problem}" for problem in found)]))
        return PROBLEM
    if args.check:
        print(f"Ready: {' and '.join(runtimes)} could start here, with the held-out files of {len(tasks)} task(s). Nothing was started")
        return DONE
    about = {"study_commit": git(STUDY_ROOT, "rev-parse", "HEAD")["stdout"].strip(), "oma": OMA_VERSION, "machine": machine(args.work)}
    try:
        with only_runner(EVIDENCE):
            for runtime in runtimes:
                study = Study(EVIDENCE, args.work, about={**about, "pins": RUNTIMES[runtime]}, stop_at=args.stop_at_usd)
                status = study.run(runtime, tasks, repetitions)
                if status != DONE:
                    return status
    except Locked as error:
        print(error)
        return PROBLEM
    return DONE


if __name__ == "__main__":
    sys.exit(main())
