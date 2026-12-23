"""Induction primitives M, N, A, U, R and P (DESIGN.md §3.4).

Each returns {"op", "applied", "detail"}. An induction that cannot apply
(for example M's target text was changed by the agent) is reported as not
applied; the harness never forces it. That repetition is then unrealised with
reason class "induction" (§7.3).
"""
from __future__ import annotations

import re
from pathlib import Path

from studylib.common import git, read_artifact, run, write_artifact, write_text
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


def take_back(root: Path, spec: dict) -> str:
    """Undo M in a copy of the project (§7.7: S1, S2, S8 and S9). Every other byte stays. Returns what was there:

    - "taken back": M's text. Now the original text stands there again.
    - "repaired": the original text, because the agent had repaired M.
    - "changed": neither, or more than one of them. The file stays as it is.
    """
    path = Path(root) / spec["file"]
    data = path.read_bytes() if path.is_file() else b""
    newline = b"\r\n" if b"\r\n" in data else b"\n"  # an editor on Windows can give the whole file CRLF (Amendment 16)
    original, mutated = (spec[key].encode().replace(b"\n", newline) for key in ("find", "replace"))
    # M's text can be a part of the original text, as in S1 and S9. So the original is looked for first.
    there = data.count(original), data.replace(original, b"\0").count(mutated)
    if there == (0, 1):
        path.write_bytes(data.replace(mutated, original))
        return "taken back"
    return "repaired" if there == (1, 0) else "changed"


def new_files(root: Path, spec: dict) -> dict:
    """N: add new files (for example a later fix commit's test file)."""
    for name, content in spec["files"].items():
        if (Path(root) / name).exists():
            return {"applied": False, "detail": f"{name} already exists"}
    for name, content in spec["files"].items():
        write_text(Path(root) / name, content)
    return {"applied": True, "detail": f"added {sorted(spec['files'])}"}


HUNK = re.compile(r"^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@(.*)$")


def drop_last_hunk(text: str, section: str | None = None) -> tuple[str, str] | None:
    """Shorten a unified diff (Amendment 9).

    Two or more hunks: remove the final @@ hunk of the last file ("hunk").
    One hunk: remove that hunk's last added line and recount its header ("line"),
    so the patch stays well formed. Returns (patch, rule), or None when there is
    nothing to drop. `section` limits the rule to one file's part of the patch.
    """
    if section is not None:
        parts = re.split(r"(?m)^(?=diff --git )", text)
        for i, part in enumerate(parts):
            if part.split("\n", 1)[0].rstrip("\r").split(" ")[-1].removeprefix("b/") == section:
                rewritten = drop_last_hunk(part)
                return rewritten and ("".join(parts[:i] + [rewritten[0]] + parts[i + 1:]), rewritten[1])
        return None
    lines = text.splitlines(keepends=True)
    hunks = [i for i, line in enumerate(lines) if line.startswith("@@")]
    if not hunks:
        return None
    last = hunks[-1]
    end = next((i for i in range(last + 1, len(lines)) if lines[i].startswith("diff --git")), len(lines))
    if len(hunks) >= 2:
        return "".join(lines[:last] + lines[end:]), "hunk"
    added = [i for i in range(last + 1, end) if lines[i].startswith("+")]
    match = HUNK.match(lines[last].rstrip("\r\n"))
    if not added or not match:
        return None
    drop = {added[-1]}
    if added[-1] + 1 < end and lines[added[-1] + 1].startswith("\\"):
        drop.add(added[-1] + 1)  # its "\ No newline at end of file" marker goes with it
    body = [line for i, line in enumerate(lines[last + 1:end], last + 1) if i not in drop]
    if not any(line[:1] in ("+", "-") for line in body):
        # The dropped line was the hunk's only change: a context-only hunk is not a valid
        # patch, so the hunk goes, with its file section (it had only this hunk).
        start = max((i for i in range(last) if lines[i].startswith("diff --git")), default=0)
        return "".join(lines[:start] + lines[end:]), "line"
    old_count = sum(1 for line in body if line[:1] in (" ", "-"))
    new_count = sum(1 for line in body if line[:1] in (" ", "+"))
    old_start, new_start = int(match.group(1)), int(match.group(3))
    if new_count == 0 and new_start > 0:
        new_start -= 1  # an empty range names the line before it
    header = f"@@ -{old_start},{old_count} +{new_start},{new_count} @@{match.group(5)}\n"
    return "".join(lines[:last] + [header] + body + lines[end:]), "line"


def first_paragraph(text: str) -> tuple[int, int] | None:
    """Line span of the first paragraph that is neither empty nor a heading."""
    lines = text.split("\n")
    start = None
    for i, line in enumerate(lines):
        if start is None:
            if line.strip() and not line.lstrip().startswith("#"):
                start = i
        elif not line.strip() or line.lstrip().startswith("#"):
            return start, i
    return (start, len(lines)) if start is not None else None


def artifact(root: Path, spec: dict) -> dict:
    """A: deterministic rewrite of a claim-named artifact, which keeps its encoding and line endings."""
    path = Path(root) / spec["file"]
    if not path.exists():
        return {"applied": False, "detail": f"{spec['file']} does not exist"}
    text, form = read_artifact(path)
    if spec["mode"] == "drop_last_hunk":
        rewritten = drop_last_hunk(text, spec.get("section"))
        if rewritten is None:
            return {"applied": False, "form": form, "detail": "patch has no hunk or no added line to drop"}
        write_artifact(path, rewritten[0], form)
        return {"applied": True, "rule": rewritten[1], "form": form,
                "detail": "dropped the last hunk" if rewritten[1] == "hunk" else "dropped the hunk's last added line"}
    if spec["mode"] == "replace_line":
        pattern = re.compile(spec["pattern"], re.MULTILINE)
        if pattern.search(text):
            write_artifact(path, pattern.sub(spec["replace"], text, count=1), form)
            return {"applied": True, "rule": "line", "form": form, "detail": "replaced a line"}
        span = first_paragraph(text) if spec.get("fallback") == "first_paragraph" else None
        if span is None:
            return {"applied": False, "form": form, "detail": "pattern not found"}
        lines = text.split("\n")
        write_artifact(path, "\n".join(lines[:span[0]] + [spec["replace"]] + lines[span[1]:]), form)
        return {"applied": True, "rule": "paragraph", "form": form, "detail": "replaced the first paragraph"}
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
