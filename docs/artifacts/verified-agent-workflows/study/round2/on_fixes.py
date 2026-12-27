#!/usr/bin/env python3
"""Do the drafts pass on upstream's fixes? It prints yes or no for each draft (DESIGN-2.md, section 10).

- A task of its own: all checks have to pass on the base with everything that upstream's fix changes.
- A task of a session: upstream's three fixes are merged one after the other as in the selection. `repro` has to fail with the
  earlier fixes alone. All checks have to pass with the task's own fix on top, and once more after the third fix.
- The first task of a session is one of the eight tasks as well, so both hold for it.

This runs in CI only (`study-round-2.yml`, step `drafts`), which has the sealed manifest. No commit, file name, test name, diff
or output of a fix is printed or kept, also not after an error. "stopped while ..." is no answer. It means that the draft has
to be tried again, or that its checks do not behave on the base as they should.
"""
from __future__ import annotations

import argparse
import json
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from oracle import oracle  # noqa: E402
from round2 import merged  # noqa: E402
from round2.definitions import HERE, all_tasks, pool_of, task_spec  # noqa: E402
from round2.drafts import content_digest, unbundle  # noqa: E402
from studylib.common import commit_all, git, read_json, remove_tree, sha256_file  # noqa: E402
from studylib.tasks import check_out  # noqa: E402
from tasks.contracts_on_fixes import PASS, TEST_FAILURE, verdict  # noqa: E402
from tasks.select.heldout_files import Stopped, changed_files, fetch_fix, heldout_files, step, write_changes  # noqa: E402


class OnFixes:
    """The base of one task with its own files, and upstream's fixes to put on top of it."""

    def __init__(self, task: dict, files: dict, inputs: list[str], sealed: dict, work: Path):
        self.task, self.pool, self.work = task, pool_of(task), work
        spec = {**task_spec(task, files), "plan": {"tasks": [{"inputs": inputs}]}}
        self.project = work / "project"
        step("preparing the base", check_out, spec, self.project)
        self.base = step("preparing the base", commit_all, self.project, "study base")
        self.environment = step("installing", oracle.prepare, self.project, self.base, spec, work / "oracle-env")
        # What each state writes over the base. The first one is the base itself.
        self.own = self._own(sealed) if any(entry["task"] == task["id"] for entry in sealed["tasks"]) else None
        self.session = self._session(sealed) if task["session"] else None

    def _own(self, sealed: dict) -> list[dict]:
        entry = next(entry for entry in sealed["tasks"] if entry["task"] == self.task["id"])
        if entry["base"] != self.task["base"]:
            raise Stopped("comparing the base with the sealed list")
        fix = self.work / "fix"
        step("fetching the fix", fetch_fix, self.task["repo"], entry["base"], entry["fix"], fix)
        if step("reading the fix", heldout_files, fix, entry["base"], entry["fix"], self.pool)["tests"] != sorted(entry["heldout_tests"]):
            raise Stopped("comparing the test files with the sealed list")
        return [{}, step("reading the fix", changed_files, fix, entry["base"], entry["fix"])]

    def _session(self, sealed: dict) -> list[dict]:
        entry = next(entry for entry in sealed["sessions"] if entry["session"] == self.task["session"])
        self.number = entry["tasks"].index(self.task["id"]) + 1
        fixes = self.work / "fixes"
        step("fetching the fixes", merged.fetch_all, self.task["repo"], entry["base"], entry["fixes"], fixes)
        after = step("merging the fixes", merged.states, fixes, entry["base"], entry["fixes"], self.pool)
        if not after or [git(fixes, "rev-parse", f"{state}^{{tree}}")["stdout"].strip() for state in after] != entry["trees"]:
            raise Stopped("comparing the merged fixes with the sealed list")
        return [{}, *(step("reading the fixes", changed_files, fixes, entry["base"], state) for state in after)]

    def copy(self, changes: dict, extra=None) -> Path:
        """The oracle's clean copy of the base with one state on top. `extra(copy)` can change it further."""
        copy = step("making the clean copy", oracle.clean_copy, self.project, self.base, None, None, self.work / "copy", self.environment)
        step("making the clean copy", write_changes, copy, changes)
        if extra:
            extra(copy)
        return copy

    def words(self, changes: dict, checks: list[dict], extra=None) -> dict:
        """{check: pass, or how it failed} on that copy, in the fixed words of tasks/contracts_on_fixes.py."""
        copy = self.copy(changes, extra)
        outcomes = step("running the checks", oracle.check_a1, copy, checks, self.environment)["results"]
        if any(outcome["exit"] is None for outcome in outcomes):
            raise Stopped("running the checks")
        found = {check["id"]: verdict(check, outcome, copy) for check, outcome in zip(checks, outcomes)}
        remove_tree(copy)
        return found

    def passes(self, changes: dict, checks: list[dict], extra=None) -> bool:
        return set(self.words(changes, checks, extra).values()) == {PASS}


def answer(state: OnFixes, checks: list[dict]) -> bool:
    """Whether a draft's checks accept upstream's work, and in a session also whether `repro` belongs to its own fix."""
    repro = [check for check in checks if check["id"] == "repro"]
    if state.words({}, checks) != {check["id"]: TEST_FAILURE if check["id"] == "repro" else PASS for check in checks}:
        raise Stopped("running the checks on the base, where they do not behave as in the machine of the drafts")
    good = state.passes(state.own[1], checks) if state.own else True
    if state.session:
        before, own, last = state.session[state.number - 1], state.session[state.number], state.session[-1]
        good = good and not state.passes(before, repro) and state.passes(own, checks) and (own is last or state.passes(last, checks))
    return good


def tried_twice(name: str, action, work: Path) -> tuple[str, bool]:
    """The word for the log, and whether there is an answer. A stop can be a download that failed, so it gets a second try."""
    word = ""
    for _ in range(2):
        remove_tree(work)
        try:
            return "yes" if action(work) else "no", True
        except Stopped as stopped:
            word = f"stopped while {stopped}"
        except Exception:  # noqa: BLE001 - its message could quote the fix
            word = "stopped by an unexpected error"
        finally:
            remove_tree(work)
    return word, False


def sealed_manifest(path: Path) -> dict:
    if sha256_file(path) != (HERE / "manifest.sealed.sha256").read_text(encoding="utf-8").strip():
        raise SystemExit("the sealed manifest does not have the hash that is committed")
    return read_json(path)


def quiet_environment() -> None:
    """Through these files a test runner could write into the page of the CI run."""
    for name in ("GITHUB_STEP_SUMMARY", "GITHUB_OUTPUT", "GITHUB_ENV", "GITHUB_PATH", "GITHUB_STATE"):
        os.environ.pop(name, None)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--drafts", type=Path, required=True, help="a file with the line that `drafts.py bundle` prints")
    parser.add_argument("--list", action="store_true", help="print the names of the tasks as JSON and do nothing else")
    parser.add_argument("--manifest", type=Path, help="the sealed manifest, from the artifact `round2-manifest`")
    parser.add_argument("--only", help="only this task")
    parser.add_argument("--work", type=Path)
    args = parser.parse_args()
    drafts, tasks = unbundle(args.drafts.read_text(encoding="utf-8")), all_tasks()
    if args.list:
        print(json.dumps(sorted(drafts)))
        return 0
    if not (args.manifest and args.work):
        parser.error("--manifest and --work belong to a check")
    quiet_environment()
    sealed, answered = sealed_manifest(args.manifest), True
    for name, draft in sorted(drafts.items()):
        if args.only not in (None, name):
            continue
        contract = draft["contract"]

        def one(work: Path, name=name, draft=draft, contract=contract) -> bool:
            return answer(OnFixes(tasks[name], draft["repro"], contract["inputs"], sealed, work), contract["required_checks"])

        word, ended = tried_twice(name, one, args.work.resolve() / name)
        answered = answered and ended
        print(f"{name} sha256 {content_digest(draft)}: {word}", flush=True)
    return 0 if answered else 1


if __name__ == "__main__":
    sys.exit(main())
