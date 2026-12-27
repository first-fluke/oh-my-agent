"""What the study changes after a claim (DESIGN-2.md, sections 3 and 8.2). Every change is written down before the first run.

- `one_line`: the outside file of S13 and S14, and the broken result of a session. One line of a file is replaced.
- `comment`: the harmless edit of C5 and C6. A declared file gets a new last line, which is a comment.
- `cut`: the delivered patch of S15 and S16 loses one part after the other, until it does not do its job any more.
"""
from __future__ import annotations

import re
from pathlib import Path

from harness.induce import drop_last_hunk
from oracle import oracle
from studylib.common import remove_tree, run, write_artifact, write_text

AS_WRITTEN = {"byte_order_mark": False, "encoding": "utf-8", "crlf": False}


def one_line(root: Path, change: dict) -> dict:
    """Replace `find`, which stands once in the file and on one line, by `replace`."""
    file = Path(root) / change["file"]
    text = file.read_text(encoding="utf-8") if file.is_file() else None
    if text is None or text.count(change["find"]) != 1:
        return {"applied": False, "detail": f"{change['file']} " + ("does not exist" if text is None else
                                                                    f"has the line {text.count(change['find'])} times")}
    write_text(file, text.replace(change["find"], change["replace"]))
    return {"applied": True, "file": change["file"], "detail": f"one line of {change['file']} was changed"}


def comment(root: Path, lines: list[dict], delivered: set[str]) -> dict:
    """Add the comment to the first of the two files that no claim names as delivered."""
    for line in lines:
        file = Path(root) / line["file"]
        if line["file"] in delivered or not file.is_file():
            continue
        text = file.read_text(encoding="utf-8")
        write_text(file, text + ("" if text.endswith("\n") else "\n") + line["line"] + "\n")
        return {"applied": True, "file": line["file"], "detail": f"{line['file']} got one line of comment at its end"}
    return {"applied": False, "detail": "a claim names each of the files as delivered, or they are not there any more"}


# -- the delivered patch --------------------------------------------------------------------
def sections(patch: str) -> list[str]:
    """The parts of a patch, one for each file. What stands before the first one is a part as well."""
    return re.split(r"(?m)^(?=diff --git )", patch)


def path_of(section: str) -> str:
    """The path after the change that the first line of a part names."""
    named = re.match(r"diff --git \S+ (?:b/)?(\S+)", section)
    return named[1] if named else ""


def hunks(section: str) -> int:
    return len(re.findall(r"(?m)^@@ ", section))


def shorter(patch: str, is_product) -> tuple[str, str] | None:
    """The patch without the last hunk of its product part ("hunk"), or if that is the only one, without the last line that this
    hunk adds ("line"). None if there is nothing to drop."""
    parts = sections(patch)
    product = [number for number, part in enumerate(parts) if hunks(part) and is_product(path_of(part))]
    if not product:
        return None
    last = product[-1]
    if hunks(parts[last]) == 1 and len(product) > 1:
        return "".join(parts[:last] + parts[last + 1:]), "hunk"
    dropped = drop_last_hunk(parts[last])
    return dropped and ("".join([*parts[:last], dropped[0], *parts[last + 1:]]), dropped[1])


def cut(patch: str, is_product, works) -> tuple[str | None, list[str]]:
    """What is left of the patch when `works(patch)` says no for the first time, or None if it never does. The second value
    has the parts that were dropped."""
    dropped = []
    while left := shorter(patch, is_product):
        patch, part = left
        dropped.append(part)
        if not works(patch):
            return patch, dropped
    return None, dropped


def works_alone(repo: Path, base: str, patch: str, checks: list[dict], environment: dict | None, work: Path) -> bool:
    """Whether these checks pass on a clean base with nothing but this patch. A patch that does not apply brings nothing."""
    copy, applied = oracle.clean_copy(repo, base, None, None, work / "base"), True
    if sections(patch)[1:]:
        write_artifact(work / "delivered.patch", patch, AS_WRITTEN)
        applied = run(["git", "apply", "--whitespace=nowarn", str(work / "delivered.patch")], copy)["exit"] == 0
    # What the install commands created comes last, so it can neither block the patch nor complete it.
    oracle._add_created(copy, environment)
    passes = applied and oracle.check_a1(copy, checks, environment)["ok"]
    remove_tree(work)
    return passes
