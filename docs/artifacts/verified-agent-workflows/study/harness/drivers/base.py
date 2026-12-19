"""Helpers shared by the real agent drivers."""
from __future__ import annotations

import os
import shutil
from pathlib import Path

from studylib.common import write_text


def executable(name: str, override_env: str) -> list[str]:
    """Resolve a CLI. On Windows an npm shim is a .cmd file, which needs cmd.exe to start."""
    explicit = os.environ.get(override_env)
    path = explicit or shutil.which(name)
    if not path:
        raise FileNotFoundError(f"{name} not found on PATH (set {override_env})")
    if os.name == "nt" and path.lower().endswith((".cmd", ".bat")):
        return ["cmd.exe", "/d", "/s", "/c", path]
    return [path]


def write_prompt(ctx: dict) -> Path:
    """The full prompt goes to a file; the command line only points at it (no multi-line argv)."""
    path = Path(ctx["out"]) / "prompt.md"
    write_text(path, ctx["prompt"])
    return path


def pointer(prompt_file: Path) -> str:
    return f"Read the task instructions in the file {prompt_file} and follow them exactly."

