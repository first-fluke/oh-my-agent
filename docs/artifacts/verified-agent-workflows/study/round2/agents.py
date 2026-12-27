"""The two agent programs of round two: round one's drivers in a box of their own (DESIGN-2.md, section 2.3).

`bwrap` gives every run an empty /tmp and an empty /home. In it are only the folders of this run: the project, OMA's state, the
environment of the project, the `oma` command with the code behind it, and the folder with the prompt, the output and the home
of this one run. R1 sees its login as well. So no run finds the study, another attempt or a file of the other agent.

Processes are not hidden, because OMA asks whether the process that has written a record is still alive.
"""
from __future__ import annotations

import os
import shutil
import sys
from pathlib import Path

from harness.drivers import RUNTIMES
from harness.drivers.claude_code import ClaudeCodeDriver
from harness.drivers.openhands import OpenHandsDriver
from studylib.common import STUDY_ROOT, discard, run, write_text

# What the `oma` command of the agents needs from the study. A copy lies in the box.
SHIM_PARTS = ("harness/__init__.py", "harness/shim.py", "baselines", "studylib")


def put_oma(folder: Path) -> None:
    """`bin/oma` for the agents, with a copy of the code that notes their checks for the hash cache (harness/shim.py)."""
    for part in SHIM_PARTS:
        source, target = STUDY_ROOT / part, folder / "lib" / part
        target.parent.mkdir(parents=True, exist_ok=True)
        if source.is_dir():
            shutil.copytree(source, target, ignore=shutil.ignore_patterns("__pycache__"))
        else:
            shutil.copyfile(source, target)
    write_text(folder / "bin" / "oma", f'#!/bin/sh\nexec "{sys.executable}" -B "{folder / "lib/harness/shim.py"}" "$@"\n')
    (folder / "bin" / "oma").chmod(0o755)


def box(ctx: dict, *more: str) -> list[str]:
    """The start of the command line. The self-test runs without a box where there is no `bwrap`, and says so in `ctx`."""
    if not ctx.get("box"):
        return []
    shown = [part for folder in (*ctx["box"], ctx["out"], *more) for part in ("--bind", str(folder), str(folder))]
    return ["bwrap", "--dev-bind", "/", "/", "--perms", "1777", "--tmpfs", "/tmp", "--tmpfs", "/var/tmp", "--tmpfs", "/home", *shown,
            "--chdir", str(ctx["root"]), "--die-with-parent", "--"]


def box_problem(work: Path) -> str | None:
    """Why the box does not work here, or None. Its /home has to be empty but for the folder that it shows."""
    outcome = run([*box({"box": [work], "out": work, "root": work}), "sh", "-c", 'ls -A /tmp /var/tmp; ls -A "$0" >/dev/null', str(work)], work)
    left = [line for line in outcome["stdout"].split() if not line.endswith(":")]
    return None if outcome["exit"] == 0 and not left else f"bwrap does not give an empty /tmp: {outcome['stderr'].strip()[:300] or left}"


class ClaudeCode(ClaudeCodeDriver):
    """R1. Its home is new and empty for every run, and its login is where CLAUDE_CONFIG_DIR says."""

    def problem(self, work: Path | None = None) -> str | None:
        login = Path(os.environ.get("CLAUDE_CONFIG_DIR", ""), ".credentials.json")
        if not (login.is_absolute() and login.is_file()):
            return "CLAUDE_CONFIG_DIR has to name the full path of the folder with the login of R1. Every run has a home of its own"
        return super().problem(work)

    def argv(self, ctx: dict) -> list[str]:
        return [*box(ctx, os.environ["CLAUDE_CONFIG_DIR"]), *super().argv(ctx)]

    def run(self, ctx: dict) -> dict:
        home = Path(ctx["out"]) / "home"
        home.mkdir(parents=True)
        outcome = super().run({**ctx, "env": {**ctx["env"], "HOME": str(home)}})
        discard(home)
        return outcome


class OpenHands(OpenHandsDriver):
    """R2. The driver itself gives every run a home of its own."""

    boxed: list[str] = []

    def argv(self, prompt_file: Path) -> list[str]:
        return [*self.boxed, *super().argv(prompt_file)]

    def run(self, ctx: dict) -> dict:
        self.boxed = box(ctx)
        return super().run(ctx)


def load_driver(runtime: str):
    pins = dict(RUNTIMES[runtime])
    return {"claude_code": ClaudeCode, "openhands": OpenHands}[pins.pop("driver")](**pins)
