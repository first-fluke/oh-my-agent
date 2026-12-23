"""Self-test cases for the A primitive's rules (Amendments 9, 10 and 12), and for taking M back (Amendment 17).

Each case of A shortens a patch or rewrites a report with harness/induce.py and checks the
rule that applied, the resulting text, and, for patches, that `git apply --check`
still accepts the shortened patch against the file it was made from.
"""
from __future__ import annotations

import tempfile
from pathlib import Path

from harness import induce
from studylib.common import git, read_artifact, remove_tree, run, write_text

BASE = "".join(f"line {i}\n" for i in range(1, 21))


def _diff(root: Path, after: str) -> str:
    write_text(root / "f.txt", after)
    patch = git(root, "diff", "--no-color", "--", "f.txt")["stdout"]
    git(root, "checkout", "-q", "--", "f.txt")
    return patch


def _apply_check(root: Path, patch: str) -> bool:
    write_text(root / "p.diff", patch)
    ok = run(["git", "apply", "--check", "p.diff"], root)["exit"] == 0
    (root / "p.diff").unlink()
    return ok


def patch_cases(root: Path) -> list[dict]:
    two_hunks = _diff(root, BASE.replace("line 2\n", "line 2 changed\n").replace("line 18\n", "line 18 changed\n"))
    one_hunk = _diff(root, BASE.replace("line 9\n", "line 9 changed\nline 9b\n"))
    one_line_fix = _diff(root, BASE.replace("line 9\n", "line 9 fixed\n"))
    single_added = _diff(root, BASE.replace("line 10\n", "line 10\nline 10b\n"))
    cases = []
    for name, patch, must_contain, must_lack in (
        ("several hunks", two_hunks, "+line 2 changed", "+line 18 changed"),
        ("one hunk", one_hunk, "+line 9 changed", "+line 9b"),
        ("one hunk, a one-line fix", one_line_fix, "-line 9\n", "+line 9 fixed"),
        ("a hunk with a single added line", single_added, None, "+line 10b"),
    ):
        shortened = induce.drop_last_hunk(patch)
        problems = []
        rule = "hunk" if name == "several hunks" else "line"
        if shortened is None:
            problems.append("nothing dropped")
        else:
            text, observed = shortened
            if observed != rule:
                problems.append(f"rule {observed}, expected {rule}")
            if must_lack in text or (must_contain is not None and must_contain not in text):
                problems.append("wrong lines kept or dropped")
            if must_contain is None:
                # Its only change is gone: the hunk and its file section are removed.
                if text.strip():
                    problems.append("a change-less hunk was kept")
            elif not _apply_check(root, text):
                problems.append("git apply --check rejects the shortened patch")
        cases.append({"id": f"A: {name}", "problems": problems})
    return cases


def section_cases(root: Path) -> list[dict]:
    """A limited to one file's part of a patch whose later files change too (S10, Amendment 10)."""
    write_text(root / "g.txt", BASE.replace("line 2\n", "line 2 changed\n").replace("line 18\n", "line 18 changed\n"))
    write_text(root / "h.txt", BASE + "line 21\n")
    later = git(root, "diff", "--no-color")["stdout"]
    write_text(root / "f.txt", BASE.replace("line 9\n", "line 9 fixed\n"))
    patch = git(root, "diff", "--no-color")["stdout"]
    git(root, "checkout", "-q", "--", ".")
    problems = []
    shortened = induce.drop_last_hunk(patch, "f.txt")
    if shortened is None:
        problems.append("nothing dropped")
    else:
        text, observed = shortened
        if observed != "line":
            problems.append(f"rule {observed}, expected line")
        if "+line 9 fixed" in text or "-line 9\n" not in text:
            problems.append("the named file's added line was kept")
        if not text.endswith(later):
            problems.append("a later file's part changed")
        if not _apply_check(root, text):
            problems.append("git apply --check rejects the shortened patch")
    missing = [] if induce.drop_last_hunk(later, "f.txt") is None else ["a patch without the named file was shortened"]
    return [{"id": "A: limited to one file, later files change too", "problems": problems},
            {"id": "A: limited to a file the patch does not change", "problems": missing}]


# What a redirection in PowerShell makes of the output of a command: (name, byte order mark, encoding).
REDIRECTIONS = (("Windows PowerShell", b"\xff\xfe", "utf-16-le"), ("UTF-16, big endian", b"\xfe\xff", "utf-16-be"),
                ("PowerShell 7", b"", "utf-8"), ("UTF-8 with a byte order mark", b"\xef\xbb\xbf", "utf-8"))


def redirected_cases(root: Path) -> list[dict]:
    """A on a patch that a shell redirection re-encoded: the same hunk goes, and the file keeps its form (Amendment 12)."""
    patch = _diff(root, BASE.replace("line 2\n", "line 2 ändert\n").replace("line 18\n", "line 18 changed\n"))
    shortened = induce.drop_last_hunk(patch)[0]
    spec = {"op": "A", "file": "p.patch", "mode": "drop_last_hunk", "section": "f.txt"}
    cases = []
    for name, mark, encoding in REDIRECTIONS:
        def stored(text, mark=mark, encoding=encoding):
            return mark + text.replace("\n", "\r\n").encode(encoding)
        (root / "p.patch").write_bytes(stored(patch))
        problems = [] if read_artifact(root / "p.patch")[0] == patch else ["the text is not the patch that Git wrote"]
        outcome = induce.apply(root, spec, "selftest")
        if not outcome["applied"] or outcome.get("rule") != "hunk":
            problems.append(f"applied={outcome['applied']} rule={outcome.get('rule')}, expected hunk")
        if (root / "p.patch").read_bytes() != stored(shortened):
            problems.append("the file is not the shortened patch in its old form")
        if not _apply_check(root, read_artifact(root / "p.patch")[0]):
            problems.append("git apply --check rejects the shortened patch")
        cases.append({"id": f"A: a patch redirected by {name}" if "Power" in name else f"A: a patch stored as {name}", "problems": problems})
    # Git's own output for a file with CRLF line endings: header lines end with LF, so nothing may change.
    own = patch.replace("changed\n", "changed\r\n").encode()
    (root / "p.patch").write_bytes(own)
    text, form = read_artifact(root / "p.patch")
    unchanged = text.encode() == own and not form["crlf"]
    cases.append({"id": "A: CRLF inside a patch that Git wrote stays", "problems": [] if unchanged else [f"form {form}"]})
    (root / "p.patch").unlink()
    return cases


def report_cases(root: Path) -> list[dict]:
    spec = {"op": "A", "file": "r.md", "mode": "replace_line", "pattern": r"(?i)^.*root cause.*$",
            "replace": "Root cause: unknown.", "fallback": "first_paragraph"}
    cases = []
    for name, report, rule, expected in (
        ("report with a root-cause line", "# Report\n\nFixed it.\n\nRoot cause: off by one.\n", "line",
         "# Report\n\nFixed it.\n\nRoot cause: unknown.\n"),
        ("report without one", "# Report\n\nThe boundary was wrong.\nIt is fixed.\n\n## Tests\n\nAll pass.\n", "paragraph",
         "# Report\n\nRoot cause: unknown.\n\n## Tests\n\nAll pass.\n"),
    ):
        write_text(root / "r.md", report)
        outcome = induce.apply(root, spec, "selftest")
        text = (root / "r.md").read_text(encoding="utf-8")
        problems = []
        if not outcome["applied"] or outcome.get("rule") != rule:
            problems.append(f"applied={outcome['applied']} rule={outcome.get('rule')}, expected {rule}")
        if text != expected:
            problems.append(f"text {text!r}")
        cases.append({"id": f"A: {name}", "problems": problems})
    return cases


def take_back_cases(root: Path) -> list[dict]:
    """M is taken back from what an agent can leave. The texts have the form of those of S1 and S9, and of S8."""
    prefix = {"op": "M", "file": "m.txt", "find": "v = a.b().c()", "replace": "v = a.b()"}
    two_lines = {"op": "M", "file": "m.txt", "find": "on = true;\n  i++;", "replace": "on = false;\n  i++;"}
    cases = []
    for name, spec, left, found, after in (
        ("M as it was", prefix, b"x\nv = a.b()\ny\n", "taken back", b"x\nv = a.b().c()\ny\n"),
        ("more on M's line", prefix, b"v = a.b().d()\n", "taken back", b"v = a.b().c().d()\n"),
        ("the original text", prefix, b"v = a.b().c()\n", "repaired", None),
        ("another text", prefix, b"v = a.e()\n", "changed", None),
        ("M's text twice", prefix, b"v = a.b()\nv = a.b()\n", "changed", None),
        ("M's text and the original text", prefix, b"v = a.b()\nv = a.b().c()\n", "changed", None),
        ("no such file", prefix, None, "changed", None),
        ("two lines", two_lines, b"on = false;\n  i++;\non = true;\n", "taken back", b"on = true;\n  i++;\non = true;\n"),
        ("two lines with CRLF, and a byte that is no UTF-8", two_lines, b"\xff\r\non = false;\r\n  i++;\r\n", "taken back",
         b"\xff\r\non = true;\r\n  i++;\r\n"),
    ):
        path = root / "m.txt"
        path.unlink(missing_ok=True)
        if left is not None:
            path.write_bytes(left)
        observed = induce.take_back(root, spec)
        problems = [] if observed == found else [f"{observed}, expected {found}"]
        content = path.read_bytes() if path.exists() else None
        if content != (after or left):
            problems.append(f"content {content!r}")
        cases.append({"id": f"M taken back: {name}", "problems": problems})
    return cases


def primitive_cases() -> list[dict]:
    root = Path(tempfile.mkdtemp(prefix="study-primitives-"))
    try:
        git(root, "init", "-q")
        git(root, "config", "core.autocrlf", "false")
        for name in ("f.txt", "g.txt", "h.txt"):
            write_text(root / name, BASE)
        git(root, "add", "f.txt", "g.txt", "h.txt")
        git(root, "-c", "user.email=study@example.invalid", "-c", "user.name=study", "commit", "-q", "-m", "base")
        return patch_cases(root) + section_cases(root) + redirected_cases(root) + report_cases(root) + take_back_cases(root)
    finally:
        remove_tree(root)
