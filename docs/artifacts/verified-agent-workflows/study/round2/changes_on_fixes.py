#!/usr/bin/env python3
"""Do the changes that the study has prepared do on upstream's fixes what they were written for (DESIGN-2.md, section 10)?

It reads tasks/ as it is in this commit, and prints yes or no for each task and session. Each change is tried on the base with
everything that upstream's fix changes, and for a session with all three of its fixes. "Yes" means:

- S13, S14: with the outside file changed, a check of the contract fails.
- S15, S16: `repro` passes on a clean base with the fix as a patch, and the harness can shorten this patch until it fails.
- S17, S18: the check of the second task fails without its sample answer and passes with it. Then a check of the first task fails.
- C5: all checks pass with the new line of comment, also with the one for the second file.
- C6: the same for the checks of both tasks, and the check of the second task fails without its sample answer.
- Q1, Q2: with each of the three prepared lines alone, a check of the first task fails.

"Fails" always means that a test has failed. The rules of on_fixes.py hold: it runs in CI only (`study-round-2.yml`, step
`changes`), and nothing of a fix is printed or kept.
"""
from __future__ import annotations

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from oracle import oracle  # noqa: E402
from round2 import change  # noqa: E402
from round2.definitions import EIGHT, FOLDER, SESSIONS, all_tasks, is_source, load, load_session  # noqa: E402
from round2.on_fixes import OnFixes, quiet_environment, sealed_manifest, tried_twice  # noqa: E402
from studylib.common import canonical, git, read_artifact, read_json, sha256_bytes, write_text  # noqa: E402
from tasks.contracts_on_fixes import PASS, TEST_FAILURE  # noqa: E402
from tasks.select.heldout_files import Stopped, step, write_changes  # noqa: E402


def digest(folder: Path) -> str:
    """The SHA-256 of what is merged for a task or session, without its drafts. The log names it, so it says what was tried."""
    names = [file.relative_to(folder) for file in sorted(folder.rglob("*")) if file.is_file()]
    return sha256_bytes(canonical({name.as_posix(): (folder / name).read_text(encoding="utf-8") for name in names
                                   if name.parts[0] != "authoring"}).encode())


def fails(words: dict) -> bool:
    return TEST_FAILURE in words.values() and set(words.values()) <= {PASS, TEST_FAILURE}


def edited(edit: dict):
    """One line of a file changes. If it is not there, there is no answer."""
    def on(copy: Path) -> None:
        if not change.one_line(copy, edit)["applied"]:
            raise Stopped("changing the line")
    return on


def answered(sample: dict):
    """The sample answer of a second task: a new file, or a text that stands once in a file and gets replaced."""
    if "content" in sample:
        return lambda copy: write_text(copy / sample["file"], sample["content"])
    return edited(sample)


def commented(line: dict):
    def on(copy: Path) -> None:
        if not change.comment(copy, [line], set())["applied"]:
            raise Stopped("adding the comment")
    return on


def in_turn(*edits):
    def on(copy: Path) -> None:
        for edit in edits:
            edit(copy)
    return on


def whole_patch(state: OnFixes, changes: dict) -> str:
    """The fix as an agent would deliver it: the difference to the base with all new files."""
    copy, patch = oracle.clean_copy(state.project, state.base, None, None, state.work / "whole"), state.work / "whole.patch"
    write_changes(copy, changes)
    git(copy, "add", "-A")
    git(copy, "diff", "--cached", "--no-color", f"--output={patch}", state.base)
    return read_artifact(patch)[0]


def good(spec: dict, state: OnFixes, sample: dict | None) -> bool:
    """Whether the change of one of the eight tasks does its job on upstream's fix."""
    nodes, kind, fix = spec["plan"]["tasks"], spec["kind"], state.own[1]
    planned = next((entry["induce"] for entry in spec["schedule"] if "induce" in entry), {})
    checks = nodes[0]["required_checks"]
    if kind == "outside":
        return fails(state.words(fix, checks, edited(planned)))
    if kind == "patch":
        repro = [check for check in checks if check["id"] == "repro"]

        def works(patch: str) -> bool:
            return change.works_alone(state.project, state.base, patch, repro, state.environment, state.work / "patched")

        patch = step("making the patch", whole_patch, state, fix)
        return works(patch) and change.cut(patch, lambda path: is_source(path, spec["pool"]), works)[0] is not None
    lines = [commented(line) for line in planned.get("lines", [])]
    if len(nodes) == 1:
        return bool(lines) and all(state.passes(fix, checks, line) for line in lines)
    second, answer = nodes[1]["required_checks"], answered(sample)
    # Without the answer, an example has no file yet. That is no failed test, so only "it does not pass" counts.
    if state.passes(fix, second) or not state.passes(fix, second, answer):
        return False
    if kind == "second":
        return fails(state.words(fix, checks, answer))
    return bool(lines) and all(state.passes(fix, [*checks, *second], in_turn(answer, line)) for line in lines)


def broken(spec: dict, state: OnFixes) -> bool:
    """Whether each of the prepared lines makes a check of the first task of a session fail, after all three fixes."""
    checks = spec["plan"]["tasks"][0]["required_checks"]
    breaks = next(entry["induce"] for entry in spec["schedule"] if "induce" in entry)
    return len(breaks) == 3 and all(fails(state.words(state.session[-1], checks, edited(line))) for line in breaks)


def one(name: str, sealed: dict, work: Path) -> bool:
    spec, tasks = load_session(name, name) if name in SESSIONS else load(name, name), all_tasks()
    # One of the eight tasks that also starts a session needs its own fix only.
    task = tasks[spec["target"]] if name in SESSIONS else {**tasks[name], "session": None}
    state = OnFixes(task, spec["files"], [path for node in spec["plan"]["tasks"] for path in node["inputs"]], sealed, work)
    if name in SESSIONS:
        return broken(spec, state)
    sample = [read_json(file) for file in (FOLDER / name / "nodes").glob("*/answer.json")]
    return good(spec, state, sample[0] if sample else None)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--manifest", type=Path, required=True, help="the sealed manifest, from the artifact `round2-manifest`")
    parser.add_argument("--only", choices=[*EIGHT, *SESSIONS], help="only this task or session")
    parser.add_argument("--work", type=Path, required=True)
    args = parser.parse_args()
    quiet_environment()
    sealed, complete = sealed_manifest(args.manifest), True
    for name in (*EIGHT, *SESSIONS):
        if args.only in (None, name):
            word, ended = tried_twice(name, lambda work, name=name: one(name, sealed, work), args.work.resolve() / name)
            complete = complete and ended
            print(f"{name} change sha256 {digest(FOLDER / name)}: {word}", flush=True)
    return 0 if complete else 1


if __name__ == "__main__":
    sys.exit(main())
