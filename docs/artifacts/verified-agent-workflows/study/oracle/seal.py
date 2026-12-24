"""The seal: contracts before reference fixes, and the held-out files of a real task (DESIGN.md §3.2, §4).

The contracts were written before anyone saw a reference fix, and a study run has to show it. `check`
refuses unless

- the sealed manifest (the fix commits) is published only by commits that have C_contracts as an
  ancestor, and
- the task definitions on disk are those of C_contracts.

The harness calls it before an agent starts, through `heldout_for`, and again whenever the oracle
labels a state. `heldout_for` then takes the held-out files of one task from its fix commit, by the
rule of tasks/select/heldout_files.py. They stay in memory, so no file of a fix is on disk while an
agent works.

As a script this checks the task definitions only. CI runs it on every pull request.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from studylib.common import STUDY_ROOT, git, git_blob, rel, remove_tree, sha256_bytes  # noqa: E402
from studylib.tasks import pool_entry  # noqa: E402
from tasks.select.heldout_files import fetch_fix, heldout_files  # noqa: E402

# The only place that names C_contracts for the code. DESIGN.md Amendment 24 records it. Amendment 10 has the one before
# the repair of S2, S6 and S9.
C_CONTRACTS = "30a85df89da57d40e72c9d610799f5f3f13e9c9c"
MANIFEST = "tasks/manifest.sealed.json"
MANIFEST_HASH = "tasks/manifest.sealed.sha256"
# What defines a task or probe. The rest of its directory (`authoring*/`) records how it was drafted.
DEFINITION = re.compile(r"tasks/[SCP]\d+/(contract\.json|task\.json|(repro|induction|nodes)/.+)")


class SealError(RuntimeError):
    """The oracle refuses to run."""

    def __init__(self, reason: str):
        super().__init__(f"The oracle refuses to run: {reason} (DESIGN.md section 3.2 and Amendment 11)")


def publishing_commit(study: Path = STUDY_ROOT, contracts: str = C_CONTRACTS) -> str:
    """The first commit that publishes the sealed manifest. Refuses unless C_contracts is its ancestor."""
    shallow = git(study, "rev-parse", "--is-shallow-repository", check=False)
    if shallow["exit"] != 0:
        raise SealError("Git cannot read the study checkout, so the order of commits cannot be checked: "
                        + shallow["stderr"].strip())
    if shallow["stdout"].strip() == "true":
        raise SealError("this checkout is shallow, so the order of commits cannot be checked. Fetch the full "
                        "history first: `git fetch --unshallow`, or `fetch-depth: 0` for actions/checkout")
    # Every commit in the history of HEAD that adds the file, on any branch, newest first.
    published = git(study, "log", "--full-history", "--diff-filter=A", "--format=%H", "HEAD", "--", MANIFEST)["stdout"].split()
    if not published:
        raise SealError(f"no commit publishes {MANIFEST} yet")
    for commit in published:
        # `--is-ancestor` also holds for the commit itself, but the manifest has to come later.
        if commit == contracts or git(study, "merge-base", "--is-ancestor", contracts, commit, check=False)["exit"] != 0:
            raise SealError(f"C_contracts {contracts[:12]} is not an ancestor of {commit[:12]}, "
                            f"which publishes {MANIFEST}")
    return published[-1]


def _blob_id(data: bytes) -> str:
    return hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest()


def changed_definitions(study: Path = STUDY_ROOT, contracts: str = C_CONTRACTS) -> list[str]:
    """Files of task definitions that are not as in C_contracts: edited, missing or added, committed or not.

    The files on disk are compared, because the harness reads those. A file that Git does not track, or
    ignores, is therefore a difference too; the harness itself creates none there. CRLF line endings, as a
    Windows checkout may have, are not a difference.
    """
    listed = git(study, "ls-tree", "-r", "-z", contracts, "tasks/", check=False)
    if listed["exit"] != 0:
        raise SealError(f"C_contracts {contracts[:12]} is not in this repository")
    committed = {}
    for line in listed["stdout"].split("\0"):
        entry, _, name = line.partition("\t")
        if DEFINITION.fullmatch(name):
            committed[name] = entry.split()[2]
    on_disk = {}
    for path in (study / "tasks").rglob("*"):
        name = rel(str(path.relative_to(study)))
        if DEFINITION.fullmatch(name) and path.is_file():
            data = path.read_bytes()
            on_disk[name] = {_blob_id(data), _blob_id(data.replace(b"\r\n", b"\n"))}
    return sorted(name for name in committed.keys() | on_disk.keys() if committed.get(name) not in on_disk.get(name, ()))


def check(study: Path = STUDY_ROOT, contracts: str = C_CONTRACTS) -> dict:
    """Refuse unless C_contracts came before the published seal and defines the tasks in use. Returns the record."""
    published = publishing_commit(study, contracts)
    changed = changed_definitions(study, contracts)
    if changed:
        raise SealError(f"{len(changed)} file(s) of the task definitions differ from C_contracts {contracts[:12]}, "
                        f"first {changed[0]}")
    return {"study": str(study), "c_contracts": contracts, "published_by": published}


def sealed_tasks(manifest: bytes, study: Path = STUDY_ROOT, contracts: str = C_CONTRACTS) -> dict:
    """{task: its entry} of the sealed manifest, which must have the hash that was already recorded at C_contracts."""
    if sha256_bytes(manifest) != git_blob(study, f"{contracts}:./{MANIFEST_HASH}").decode("ascii").strip():
        raise SealError(f"{MANIFEST} does not have the SHA-256 that C_contracts records")
    return {entry["kind"]: entry for entry in json.loads(manifest)["tasks"]}


def heldout_for(spec: dict, *, pool: dict | None = None, study: Path = STUDY_ROOT, contracts: str = C_CONTRACTS) -> dict:
    """The held-out files of a real task (studylib/tasks.py `load_task`), with the record of `check`."""
    record = check(study, contracts)
    sealed = sealed_tasks(git_blob(study, f"HEAD:./{MANIFEST}"), study, contracts)[spec["sealed_task"]]
    work = Path(tempfile.mkdtemp(prefix="study-fix-"))
    try:
        fetch_fix(spec["repo"], spec["upstream_base"], sealed["fix"], work)
        heldout = heldout_files(work, spec["upstream_base"], sealed["fix"], pool or pool_entry(spec["repo"]))
    finally:
        remove_tree(work)
    if heldout["tests"] != sorted(sealed["heldout_tests"]):
        raise SealError("the held-out rule and the sealed manifest name different test files")
    return {**heldout, "seal": record}


def main() -> int:
    """Compare the task definitions of this checkout with C_contracts. Reads no seal and no held-out file."""
    parser = argparse.ArgumentParser(description=main.__doc__)
    parser.add_argument("--fetch", action="store_true", help="fetch C_contracts if it is missing (a shallow CI checkout)")
    args = parser.parse_args()
    if args.fetch and git(STUDY_ROOT, "cat-file", "-e", f"{C_CONTRACTS}^{{commit}}", check=False)["exit"] != 0:
        git(STUDY_ROOT, "fetch", "-q", "--no-tags", "--depth", "1", "origin", C_CONTRACTS)
    changed = changed_definitions()
    for name in changed:
        print(f"differs: {name}")
    print(f"{len(changed)} file(s) of the task definitions differ from C_contracts {C_CONTRACTS[:12]}")
    return 1 if changed else 0


if __name__ == "__main__":
    sys.exit(main())
