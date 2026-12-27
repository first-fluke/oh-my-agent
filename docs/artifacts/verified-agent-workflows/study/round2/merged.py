"""Upstream's fixes of one session, one after the other on the base of the oldest (DESIGN-2.md, section 9.2, Amendment 1).

Only the parts that matter here are merged: source files, tests and recorded output, by the paths in pool.json. A fix also
changes other files, for example a changelog, and these stay out. The merge is Git's own three-way merge, without a working
tree. A fix that does not merge without a conflict ends it.

The states are commits in a repository of their own, which holds nothing but the fixes and their parents. No agent sees it.
"""
from __future__ import annotations

import os
from pathlib import Path

from studylib.common import git, run
from tasks.select.select import classify

IDENTITY = {f"GIT_{who}_{what}": value for who in ("AUTHOR", "COMMITTER") for what, value in
            (("NAME", "study harness"), ("EMAIL", "study@example.invalid"), ("DATE", "2026-12-27T00:00:00Z"))}


def fetch_all(repo: str, base: str, fixes: list[str], dest: Path) -> None:
    """The base and each fix with its parent, in one repository."""
    dest.mkdir(parents=True, exist_ok=True)
    git(dest, "init", "-q")
    git(dest, "fetch", "-q", "--no-tags", "--depth", "2", repo, base, *fixes)


def matters(path: str, pool: dict) -> bool:
    return classify(path, pool) != "other" or path.startswith(tuple(pool["expected_output"]))


def _commit(repo: Path, tree: str, parent: str) -> str:
    """The same content always gives the same commit, on every computer."""
    outcome = run(["git", "commit-tree", tree, "-p", parent, "-m", "study"], repo, env={**os.environ, **IDENTITY})
    if outcome["exit"] != 0:
        raise RuntimeError("git commit-tree failed")
    return outcome["stdout"].strip()


def own_part(repo: Path, fix: str, pool: dict) -> str:
    """A commit on the fix's parent with the part of the fix that matters."""
    env = {**os.environ, "GIT_INDEX_FILE": str(repo / ".git" / "study-part-index")}

    def index(*args) -> str:
        outcome = run(["git", *args], repo, env=env)
        if outcome["exit"] != 0:
            raise RuntimeError(f"git {args[0]} failed")
        return outcome["stdout"]

    index("read-tree", f"{fix}^")
    # Two records for each file: `:<old mode> <new mode> <old blob> <new blob> <status>` and its path.
    fields = git(repo, "diff-tree", "-r", "-z", "--no-renames", "--full-index", f"{fix}^", fix)["stdout"].split("\0")
    for record, path in zip(fields[::2], fields[1::2]):
        _, mode, _, blob, status = record.split()
        if not matters(path, pool):
            continue
        if status == "D":
            index("update-index", "--force-remove", "--", path)
        else:
            index("update-index", "--add", "--cacheinfo", f"{mode},{blob},{path}")
    return _commit(repo, index("write-tree").strip(), git(repo, "rev-parse", f"{fix}^")["stdout"].strip())


def states(repo: Path, base: str, fixes: list[str], pool: dict) -> list[str] | None:
    """The commit after each fix, or None if one of them does not merge or changes nothing any more.

    The first state's parent is `base`, and every other state's parent is the state before it. So the difference between two
    neighbors is what one fix has brought.
    """
    current, found = base, []
    for fix in fixes:
        part = own_part(repo, fix, pool)
        merged = run(["git", "merge-tree", "--write-tree", "--no-messages", f"--merge-base={fix}^", current, part], repo)
        if merged["exit"] not in (0, 1):
            raise RuntimeError("git merge-tree failed")
        tree = merged["stdout"].split("\n", 1)[0].strip()
        if merged["exit"] == 1 or tree == git(repo, "rev-parse", f"{current}^{{tree}}")["stdout"].strip():
            return None
        current = _commit(repo, tree, current)
        found.append(current)
    return found
