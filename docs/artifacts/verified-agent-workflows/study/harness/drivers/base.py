"""Helpers shared by the real agent drivers."""
from __future__ import annotations

import contextlib
import os
import re
import shutil
import signal
import subprocess
from pathlib import Path

from studylib.common import resolve_argv, run, write_text


def executable(name: str, override_env: str) -> list[str]:
    """Resolve a CLI. On Windows an npm shim is a .cmd file, which needs cmd.exe to start."""
    explicit = os.environ.get(override_env)
    path = explicit or shutil.which(name)
    if not path:
        raise FileNotFoundError(f"{name} not found on PATH (set {override_env})")
    if os.name == "nt" and path.lower().endswith((".cmd", ".bat")):
        return ["cmd.exe", "/d", "/s", "/c", path]
    return [path]


NOT_PINNED = "not the pinned runtime"  # the machine has to be put right first, so the study runner stops at once


def refused(runner: str, detail: str) -> dict:
    """The result of a run that was not started, because the runtime is not as the study pins it."""
    return {"exit": 1, "runner": runner, "metrics": {}, "process_exit": None,
            "runtime_error": {"code": NOT_PINNED, "detail": detail, "limit": None}}


def own_variables(*names: str) -> dict:
    """Variables of the machine that only this runtime needs, such as its login. ctx["env"] has none of them."""
    return {name: os.environ[name] for name in names if name in os.environ}


def own_temp(folder: Path) -> dict:
    """Variables that make a new, empty directory the place for the temporary files of a process and of everything that it
    starts. The driver deletes it after the run. In the folder of the machine, the agent of a later run could read them
    (DESIGN.md Amendment 16)."""
    folder.mkdir(parents=True)
    return dict.fromkeys(("TMPDIR", "TEMP", "TMP"), str(folder))


def own_home(home: Path) -> dict:
    """Variables that make a new directory the home of a process and of everything that it starts.

    It is empty but for the folders that programs expect there: one for temporary files, and on Windows those for
    application data. Without AppData/Local, Windows PowerShell writes its cache into the project (Amendment 16).
    """
    own = {"HOME": str(home), **own_temp(home / "tmp")}  # a short name, because long paths are off on Windows by default
    if os.name != "nt":
        return own
    for name in ("Local", "Roaming"):
        (home / "AppData" / name).mkdir(parents=True)
    drive, path = os.path.splitdrive(home)
    return {**own, "USERPROFILE": str(home), "HOMEDRIVE": drive, "HOMEPATH": path}


def files_above(project: Path, names) -> list[str]:
    """Files and directories with one of these names in the directories above the project."""
    return [str(directory / name) for directory in Path(project).resolve().parents for name in names
            if (directory / name).exists()]


def write_prompt(ctx: dict) -> Path:
    """The full prompt goes to a file; the command line only points at it (no multi-line argv)."""
    path = Path(ctx["out"]) / "prompt.md"
    write_text(path, ctx["prompt"])
    return path


def kill_tree(process: subprocess.Popen) -> None:
    """End a CLI together with the commands it started."""
    if os.name == "nt":
        subprocess.run(["taskkill", "/T", "/F", "/PID", str(process.pid)], capture_output=True, check=False)
    else:
        with contextlib.suppress(ProcessLookupError):
            os.killpg(process.pid, signal.SIGKILL)
    process.wait()


def run_cli(argv: list[str], ctx: dict, env: dict, timeout: int, stdout: Path, stderr: Path, input_text: str = "") -> int | None:
    """Run an agent CLI in the project. Returns its exit status, or None after a timeout.

    The output goes straight to files, so a run that is cut off keeps the trajectory up to that point.
    """
    with open(stdout, "wb") as out, open(stderr, "wb") as err:
        process = subprocess.Popen(resolve_argv(argv, env), cwd=ctx["root"], env=env, stdin=subprocess.PIPE,
                                   stdout=out, stderr=err, start_new_session=os.name != "nt")
        try:
            process.communicate(input_text.encode("utf-8"), timeout=timeout)
        except subprocess.TimeoutExpired:
            kill_tree(process)
            return None
        except BaseException:
            kill_tree(process)
            raise
        return process.returncode


def lines(path: Path):
    """The lines of a recorded output. Only LF ends a line: JSON strings may hold other line separators."""
    with open(path, encoding="utf-8", errors="replace", newline="\n") as handle:
        yield from handle


def version_problem(name: str, override_env: str, pinned: str, work: Path | None) -> str | None:
    """None if the CLI is there in the pinned version, else what is wrong. It is asked in `work`, where the agents work:
    in the study's clone, a version manager can choose another version or refuse to start it (Amendment 16)."""
    try:
        outcome = run([*executable(name, override_env), "--version"], work or Path.cwd())
    except FileNotFoundError as error:
        return str(error)
    reported = (outcome["stdout"] + outcome["stderr"]).strip()
    if outcome["exit"] == 0 and re.search(rf"(?<![\d.]){re.escape(pinned)}(?![\d.])", reported):
        return None
    return f"{name} --version reports {reported[:200]!r}, but the study pins {pinned}"

