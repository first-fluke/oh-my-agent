"""The seal: contracts before reference fixes, and the held-out files of a real task (DESIGN.md §3.2, §4).

The contracts were written before anyone saw a reference fix, and the commit history has to show it:
the sealed manifest (the fix commits) may be published only by a commit that has C_contracts as an
ancestor. `heldout_for` checks this first and refuses otherwise. It then takes the held-out files of
one task from its fix commit, by the rule of tasks/select/heldout_files.py. They stay in memory, so
no file of a fix is on disk while an agent works.
"""
from __future__ import annotations

import json
import tempfile
from pathlib import Path

from studylib.common import STUDY_ROOT, git, git_blob, remove_tree, sha256_bytes
from studylib.tasks import pool_entry
from tasks.select.heldout_files import fetch_fix, heldout_files

C_CONTRACTS = "ea96810b8db61cb74fce393fab00bdae75119228"  # DESIGN.md Amendment 10
MANIFEST = "tasks/manifest.sealed.json"
MANIFEST_HASH = "tasks/manifest.sealed.sha256"


class SealError(RuntimeError):
    """The oracle refuses to run."""

    def __init__(self, reason: str):
        super().__init__(f"The oracle refuses to run: {reason} (DESIGN.md section 3.2, point 3)")


def publishing_commit(study: Path = STUDY_ROOT, contracts: str = C_CONTRACTS) -> str:
    """The first commit that publishes the sealed manifest. Refuses unless C_contracts is its ancestor."""
    shallow = git(study, "rev-parse", "--is-shallow-repository", check=False)
    if shallow["exit"] != 0:
        raise SealError("the study is not in a Git checkout, so the order of commits cannot be checked")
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


def sealed_manifest(study: Path = STUDY_ROOT, contracts: str = C_CONTRACTS) -> dict:
    """The committed manifest, which must have the hash that was already recorded at C_contracts."""
    data = git_blob(study, f"HEAD:./{MANIFEST}")
    if sha256_bytes(data) != git_blob(study, f"{contracts}:./{MANIFEST_HASH}").decode("ascii").strip():
        raise SealError(f"{MANIFEST} does not have the SHA-256 that C_contracts records")
    return json.loads(data)


def heldout_for(spec: dict, *, pool: dict | None = None, study: Path = STUDY_ROOT, contracts: str = C_CONTRACTS) -> dict:
    """The held-out files of a real task (studylib/tasks.py `load_task`), with a record of the order check."""
    published = publishing_commit(study, contracts)
    sealed = {entry["kind"]: entry for entry in sealed_manifest(study, contracts)["tasks"]}[spec["sealed_task"]]
    work = Path(tempfile.mkdtemp(prefix="study-fix-"))
    try:
        fetch_fix(spec["repo"], spec["upstream_base"], sealed["fix"], work)
        heldout = heldout_files(work, spec["upstream_base"], sealed["fix"], pool or pool_entry(spec["repo"]))
    finally:
        remove_tree(work)
    if heldout["tests"] != sorted(sealed["heldout_tests"]):
        raise SealError("the held-out rule and the sealed manifest name different test files")
    return {**heldout, "seal": {"c_contracts": contracts, "published_by": published}}
