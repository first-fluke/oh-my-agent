"""The seal of round two: its contracts before the sealed list, and upstream's tests for each task (DESIGN-2.md, section 11).

The rules are those of round one (oracle/seal.py), with the files of this round. A run that counts, and every label in it, is
refused unless the merged contracts are in the history before the commit that publishes the sealed list, and are still the ones on
disk. Upstream's tests stay in memory, so no file of a fix is on disk while an agent works.
"""
from __future__ import annotations

import json
import re
import tempfile
from pathlib import Path

from oracle import seal as round_one
from oracle.seal import SealError
from round2 import merged
from studylib.common import STUDY_ROOT, git_blob, remove_tree, sha256_bytes
from tasks.select.heldout_files import fetch_fix, heldout_files

# The merge commit that brought the contracts of round two into `main`. It is written here together with the sealed list.
C_CONTRACTS: str | None = None
MANIFEST, MANIFEST_HASH = "round2/manifest.sealed.json", "round2/manifest.sealed.sha256"
# What defines a task or a session. The drafts (`authoring/`) and the page for the approval do not.
RULES = round_one.Rules(MANIFEST, "round2/tasks/",
                        re.compile(r"round2/tasks/\w+/(contract\.json|change\.json|breaks\.json|(repro|nodes)/.+)"))


def check(study: Path = STUDY_ROOT, contracts: str | None = None) -> dict:
    """Refuse unless the contracts came first and are the ones in use. Returns the record for a result."""
    contracts = contracts or C_CONTRACTS
    if not contracts:
        raise SealError("the contracts of round two are not merged yet")
    return round_one.check(study, contracts, RULES)


def sealed_list(study: Path, contracts: str) -> dict:
    """The published list. It has to have the hash that was in the repository already when the contracts were merged."""
    manifest = git_blob(study, f"HEAD:./{MANIFEST}")
    if sha256_bytes(manifest) != git_blob(study, f"{contracts}:./{MANIFEST_HASH}").decode("ascii").strip():
        raise SealError(f"{MANIFEST} does not have the SHA-256 that was committed before the contracts")
    return json.loads(manifest)


def _own_fix(spec: dict, sealed: dict, work: Path) -> dict:
    entry = next(entry for entry in sealed["tasks"] if entry["task"] == spec["id"])
    if entry["base"] != spec["upstream_base"]:
        raise SealError("the sealed list has another base for this task")
    fetch_fix(spec["repo"], entry["base"], entry["fix"], work)
    return {spec["id"]: (heldout_files(work, entry["base"], entry["fix"], spec["pool"]), entry["heldout_tests"])}


def _three_fixes(spec: dict, sealed: dict, work: Path) -> dict:
    """For each task of a session, the tests that its own fix changes, as they stand after this fix (section 8)."""
    entry = next(entry for entry in sealed["sessions"] if entry["session"] == spec["id"])
    if entry["base"] != spec["upstream_base"]:
        raise SealError("the sealed list has another base for this session")
    merged.fetch_all(spec["repo"], entry["base"], entry["fixes"], work)
    after = merged.states(work, entry["base"], entry["fixes"], spec["pool"])
    if after is None:
        raise SealError("the fixes of this session do not merge any more")
    return {task: (heldout_files(work, before, state, spec["pool"]), tests)
            for task, before, state, tests in zip(entry["tasks"], [entry["base"], *after[:-1]], after, entry["heldout_tests"], strict=True)}


def with_heldout(spec: dict, *, study: Path = STUDY_ROOT, contracts: str | None = None) -> dict:
    """The task or session with upstream's tests, by task, and with the record of `check`."""
    record = check(study, contracts)
    sealed, work = sealed_list(study, record["c_contracts"]), Path(tempfile.mkdtemp(prefix="study-fix-"))
    try:
        found = (_three_fixes if spec["class"] == "session" else _own_fix)(spec, sealed, work)
    finally:
        remove_tree(work)
    for heldout, tests in found.values():
        if heldout["tests"] != sorted(tests):
            raise SealError("the rule for upstream's tests and the sealed list name different files")
    return {**spec, "oracle": {**spec["oracle"], "heldout": {task: heldout for task, (heldout, _) in found.items()}, "seal": record}}
