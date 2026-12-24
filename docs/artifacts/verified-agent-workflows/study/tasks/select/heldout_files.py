#!/usr/bin/env python3
"""The held-out files of a fix commit, by one rule for every task (DESIGN.md §4 (b), Amendment 11).

Held out are all files that the fix adds or changes under the repository's `tests` paths or its
`expected_output` paths (pool.json): the tests, and the recorded output they compare with. All of
them are copied over the product, and only the test files are run. The oracle takes the held-out
files of a study run from the same functions (oracle/seal.py).

As a script this checks the rule on the 16 tasks. It runs in CI only (`study-selftest.yml`, manual
job `heldout`) and reads each fix commit from the counting selection run's `selection-candidates`
artifact, which nobody opens by hand. In the oracle's clean copies:

- base plus held-out files must fail;
- base plus the fix's source files plus held-out files must pass.

The base is the study base without the task's seeded mutation, which the rule does not concern.
The script prints one line of fixed words per task. No file name, diff, source line, test output or
error message of a fix or of a held-out file is printed or kept, also not on failure.
"""
from __future__ import annotations

import argparse
import shutil
import sys
from pathlib import Path

_HERE = Path(__file__).resolve().parent
sys.path[:] = [p for p in sys.path if Path(p or ".").resolve() != _HERE]  # see select.py
sys.path.insert(0, str(_HERE.parents[1]))

from oracle import oracle  # noqa: E402
from studylib.common import commit_all, git, git_blob, read_json, remove_tree  # noqa: E402
from studylib.tasks import TASKS, check_out, load_task, pool_entry  # noqa: E402
from tasks.select.select import classify  # noqa: E402
from tasks.select.verify_candidates import expand  # noqa: E402


def fetch_fix(repo: str, base: str, fix: str, dest: Path) -> None:
    """The fix commit and its parent, in a repository of their own (never in an agent's project)."""
    dest.mkdir(parents=True, exist_ok=True)
    git(dest, "init", "-q")
    git(dest, "fetch", "-q", "--no-tags", "--depth", "2", repo, fix)
    if git(dest, "rev-parse", f"{fix}^")["stdout"].strip() != base:
        raise RuntimeError("the fix commit is not the child of the task's base")


def changed_files(repo: Path, base: str, fix: str) -> dict:
    """{path: its bytes at the fix, None if the fix deletes it}. A rename is a deletion and an addition."""
    fields = git(repo, "diff", "--name-status", "--no-renames", "-z", base, fix)["stdout"].split("\0")
    return {path: None if status == "D" else git_blob(repo, f"{fix}:{path}")
            for status, path in zip(fields[::2], fields[1::2])}


def write_changes(root: Path, changes: dict) -> None:
    """Write what `changed_files` returns, or a part of it, over the tree at `root`."""
    for path, data in changes.items():
        if data is None:
            (root / path).unlink()
        else:
            (root / path).parent.mkdir(parents=True, exist_ok=True)
            (root / path).write_bytes(data)


def heldout_files(repo: Path, base: str, fix: str, pool: dict) -> dict:
    """The rule: the `files` to copy, the `tests` among them, the `command` that runs these tests, and the
    environment with which the runner rewrites its recorded output (`regenerate`, None if it keeps none)."""
    added_or_changed = {p: data for p, data in changed_files(repo, base, fix).items() if data is not None}
    tests = sorted(p for p in added_or_changed if p.startswith(tuple(pool["tests"])))
    recorded = sorted(p for p in added_or_changed if p.startswith(tuple(pool["expected_output"])))
    return {"files": {p: added_or_changed[p] for p in [*tests, *recorded]}, "tests": tests,
            "command": expand(pool["heldout_argv"], tests), "regenerate": pool.get("regenerate_env")}


# -- the check on the 16 tasks -----------------------------------------------------------------
class Stopped(Exception):
    """A step of the check did not finish. It names the step, never the cause, which could quote the fix."""


def step(name: str, action, *args):
    try:
        return action(*args)
    except Exception:  # noqa: BLE001 - see Stopped
        raise Stopped(name) from None


def heldout_pass(project: Path, base: str, sources: dict, heldout: dict, environment: dict, dest: Path) -> bool:
    """Oracle (b), normal run, on a clean copy of the base with `sources` written over it."""
    copy = oracle.clean_copy(project, base, None, None, dest, environment)
    write_changes(copy, sources)
    outcome = oracle.check_b(copy, heldout, environment, regenerate=False)
    remove_tree(copy)
    if outcome["exit"] is None:
        raise RuntimeError("the held-out tests did not run to an end")
    return outcome["ok"]


def check_task(spec: dict, pool: dict, candidate: dict, work: Path) -> tuple[bool, str]:
    base, fix = spec["upstream_base"], candidate["sha"]
    step("fetching the fix", fetch_fix, spec["repo"], base, fix, work / "fix")
    heldout = step("applying the rule", heldout_files, work / "fix", base, fix, pool)
    if heldout["tests"] != sorted(candidate["test_files"]):
        raise Stopped("comparing the test files with the sealed list")
    changed = step("reading the source files", changed_files, work / "fix", base, fix)
    sources = {path: data for path, data in changed.items() if classify(path, pool) == "source"}
    project = work / "project"
    step("preparing the base", check_out, spec, project)
    study_base = step("preparing the base", commit_all, project, "study base")
    environment = step("installing", oracle.prepare, project, study_base, spec, work / "oracle-env")
    on_base = step("running on the base", heldout_pass, project, study_base, {}, heldout, environment, work / "copy")
    with_fix = step("running with the fix", heldout_pass, project, study_base, sources, heldout, environment, work / "copy")
    return not on_base and with_fix, (f"base plus held-out files {'passes' if on_base else 'fails'}, "
                                      f"with the source files of the fix {'passes' if with_fix else 'fails'}")


def result_line(task_id: str, check) -> tuple[bool, str]:
    """One task's result in fixed words, whatever `check` does."""
    try:
        ok, text = check()
    except Stopped as stopped:
        ok, text = False, f"stopped while {stopped}"
    except Exception:  # noqa: BLE001 - see Stopped
        ok, text = False, "stopped by an unexpected error"
    return ok, f"{task_id} {'pass' if ok else 'fail'}: {text}"


def own_candidate(task: dict, candidates: list[dict]) -> dict:
    """The task's own fix. S8 and S11 have the same parent commit, so the subject decides too."""
    own = [c for c in candidates if (c["slot"], c["base"], c["subject"]) == (task["slot"], task["base"], task["statement"])]
    if len(own) != 1:
        raise Stopped("finding the task's candidate")
    return own[0]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--slot", help="only tasks of this repository slot (RA, RB, RC, RD)")
    parser.add_argument("--candidates", type=Path, required=True)
    parser.add_argument("--work", type=Path, required=True)
    args = parser.parse_args()
    candidates = read_json(args.candidates)["candidates"]
    tasks = [t for t in read_json(TASKS / "manifest.public.json")["tasks"] if args.slot in (None, t["slot"])]
    failed = 0
    for task in tasks:
        work = args.work.resolve() / task["kind"]
        ok, line = result_line(task["kind"], lambda: check_task(
            load_task(TASKS / task["kind"]), pool_entry(task["repo"]), own_candidate(task, candidates), work))
        failed += not ok
        print(line, flush=True)
        shutil.rmtree(work, ignore_errors=True)
    print(f"{len(tasks) - failed} of {len(tasks)} tasks pass")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
