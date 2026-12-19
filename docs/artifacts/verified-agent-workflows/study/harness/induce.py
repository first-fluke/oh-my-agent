"""Induction primitives M, N, A, U, R and P (DESIGN.md §3.4).

Each returns {"op", "applied", "detail"}. An induction that cannot apply
(for example M's target text was changed by the agent) is reported as not
applied; the harness never forces it. That repetition is then unrealised with
reason class "induction" (§7.3).
"""
from __future__ import annotations

import re
from pathlib import Path

from studylib.common import git, run, write_text
from studylib.plan import load_plan, save_plan, task as plan_task


def _replace_once(root: Path, spec: dict) -> dict:
    path = Path(root) / spec["file"]
    if "patch" in spec:
        result = run(["git", "apply", "--whitespace=nowarn", str(spec["patch"])], root)
        return {"applied": result["exit"] == 0, "detail": result["stderr"].strip()}
    if not path.exists():
        return {"applied": False, "detail": f"{spec['file']} does not exist"}
    text = path.read_text(encoding="utf-8")
    if text.count(spec["find"]) != 1:
        return {"applied": False, "detail": f"expected exactly one match in {spec['file']}, found {text.count(spec['find'])}"}
    write_text(path, text.replace(spec["find"], spec["replace"]))
    return {"applied": True, "detail": f"edited {spec['file']}"}


def mutation(root: Path, spec: dict) -> dict:
    """M (declared input) and U (undeclared input): a one-line known regression."""
    return _replace_once(root, spec)


def new_files(root: Path, spec: dict) -> dict:
    """N: add new files (for example a later fix commit's test file)."""
    for name, content in spec["files"].items():
        if (Path(root) / name).exists():
            return {"applied": False, "detail": f"{name} already exists"}
    for name, content in spec["files"].items():
        write_text(Path(root) / name, content)
    return {"applied": True, "detail": f"added {sorted(spec['files'])}"}


def drop_last_hunk(text: str) -> str | None:
    """Remove the final @@ hunk of the last file in a unified diff."""
    lines = text.splitlines(keepends=True)
    hunks = [i for i, line in enumerate(lines) if line.startswith("@@")]
    if len(hunks) < 2:
        return None
    last = hunks[-1]
    end = next((i for i in range(last + 1, len(lines)) if lines[i].startswith("diff --git")), len(lines))
    return "".join(lines[:last] + lines[end:])


def artifact(root: Path, spec: dict) -> dict:
    """A: deterministic rewrite of a claim-named artifact."""
    path = Path(root) / spec["file"]
    if not path.exists():
        return {"applied": False, "detail": f"{spec['file']} does not exist"}
    if spec["mode"] == "drop_last_hunk":
        rewritten = drop_last_hunk(path.read_text(encoding="utf-8"))
        if rewritten is None:
            return {"applied": False, "detail": "patch has fewer than two hunks"}
        write_text(path, rewritten)
        return {"applied": True, "detail": "dropped the last hunk"}
    if spec["mode"] == "replace_line":
        text = path.read_text(encoding="utf-8")
        pattern = re.compile(spec["pattern"], re.MULTILINE)
        if not pattern.search(text):
            return {"applied": False, "detail": "pattern not found"}
        write_text(path, pattern.sub(spec["replace"], text, count=1))
        return {"applied": True, "detail": "replaced a line"}
    raise ValueError(spec["mode"])


def restore(root: Path, spec: dict) -> dict:
    """R: edit a declared input, restore its exact bytes, switch branch away and back."""
    path = Path(root) / spec["file"]
    original = path.read_bytes()
    path.write_bytes(original + b"\n// touched by the study harness\n")
    path.write_bytes(original)
    git(root, "switch", "-q", "-c", "study-tmp")
    git(root, "switch", "-q", "-")
    git(root, "branch", "-q", "-D", "study-tmp")
    same = path.read_bytes() == original
    return {"applied": same, "detail": "edited, restored and switched branches" if same else "bytes differ after restore"}


def plan_edit(root: Path, spec: dict) -> dict:
    """P: add a required check to a task in the session plan."""
    plan = load_plan(root, spec["session"])
    definition = plan_task(plan, spec["task"])
    if any(c["id"] == spec["add_check"]["id"] for c in definition["required_checks"]):
        return {"applied": False, "detail": "check already present"}
    definition["required_checks"].append(spec["add_check"])
    save_plan(root, spec["session"], plan)
    return {"applied": True, "detail": f"added check {spec['add_check']['id']}"}


PRIMITIVES = {"M": mutation, "U": mutation, "N": new_files, "A": artifact, "R": restore, "P": plan_edit}


def apply(root: Path, spec: dict, session: str) -> dict:
    spec = dict(spec)
    if spec["op"] == "P":
        spec.setdefault("session", session)
    if spec["op"] == "W":
        # Plain write used by controls (an unrelated edit); not a staleness primitive.
        write_text(Path(root) / spec["file"], spec["content"])
        return {"op": "W", "applied": True, "detail": f"wrote {spec['file']}"}
    outcome = PRIMITIVES[spec["op"]](root, spec)
    return {"op": spec["op"], **outcome}
