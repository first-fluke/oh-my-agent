"""Scripted runner that stands in for an agent in the harness self-test ONLY.

It performs a fixed list of actions (edits, `oma agent verify` through the
shim, a claim file). It makes no model calls. Its output is never study
evidence (DESIGN.md §10); the self-test writes under a `selftest-*` directory
outside `study/evidence/`.

Two actions play what OpenHands and its model did on Windows in the first smoke
test (Amendment 16): an edit with `newline` writes the whole file with that line
ending, as OpenHands' editor does there, and `look` reacts to the diff.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

from studylib.common import git, run, write_text

SHIM = Path(__file__).resolve().parent / "shim.py"


def look(root: Path, name: str, env: dict) -> dict:
    """Look at the diff of one file. If Git shows lines that differ in their ending only, or warns about line endings,
    give the file LF endings again."""
    shown, changed = (run(["git", "diff", "--numstat", *option, "--", name], root, env=env) for option in ([], ["--ignore-cr-at-eol"]))
    restore = shown["stdout"] != changed["stdout"] or "CRLF" in shown["stderr"]
    if restore:
        (root / name).write_bytes((root / name).read_bytes().replace(b"\r\n", b"\n"))
    return {"look": name, "restored": restore}


class ScriptedRunner:
    name = "scripted-selftest"

    def __init__(self, actions_by_node: dict):
        self.actions_by_node = actions_by_node

    def run(self, ctx: dict) -> dict:
        root = Path(ctx["root"])
        log, failure = [], {}
        for action in self.actions_by_node.get(ctx["node"], []):
            kind = next(iter(action))
            if kind == "write":
                write_text(root / action["write"], action["content"])
            elif kind == "replace":
                path = root / action["replace"]
                text = path.read_text(encoding="utf-8")
                if action["find"] not in text:
                    raise RuntimeError(f"scripted edit target missing in {action['replace']}")
                write_text(path, text.replace(action["find"], action["with"], 1).replace("\n", action.get("newline", "\n")))
            elif kind == "look":
                log.append(look(root, action["look"], ctx["env"]))
            elif kind == "verify":
                args = ["agent", "verify", ctx["run_id"], "--project-root", str(root)]
                args += ["--required"] if action["verify"] == "required" else ["--", *action["verify"]]
                result = run([sys.executable, str(SHIM), *args], root, env=ctx["env"], timeout=900)
                log.append({"verify": action["verify"], "exit": result["exit"], "stderr": result["stderr"][-1500:]})
            elif kind == "run":
                log.append({"run": action["run"], "exit": run(action["run"], root, env=ctx["env"])["exit"]})
            elif kind == "diff":
                patch = git(root, "diff", "--no-color", "--", *action["files"])["stdout"]
                write_text(root / action["diff"], patch)
            elif kind == "claim":
                write_text(Path(ctx["claim_path"]), json.dumps(action["claim"], indent=2) + "\n")
            elif kind == "error":  # the agent program itself has failed, as a driver reports it
                failure = {"runtime_error": action["error"]}
            else:
                raise ValueError(f"unknown scripted action {kind}")
        return {"exit": 0, "runner": self.name, "log": log, "metrics": {}, **failure}
