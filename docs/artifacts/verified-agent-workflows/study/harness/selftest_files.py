"""Self-test cases for line endings and for the versions that the runner asks for (DESIGN.md Amendment 16).

The scripted cases (selftest_cases.py) show the decisions on what an agent leaves whose editor writes CRLF. The cases here
show what lies below them: what the agent's Git says, what the archive keeps, and which tools the runner finds.
"""
from __future__ import annotations

import os
import shutil
import sys
from pathlib import Path

from harness.selftest_oracle import repository
from oracle.oracle import clean_copy
from studylib.common import STUDY_ROOT, commit_all, git, git_blob, prepare_repo, run, tree_patch, write_text

LF = "".join(f"line {number}\n" for number in range(1, 21)).encode()
CRLF = LF.replace(b"\n", b"\r\n")
EDITED = CRLF.replace(b"line 9\r\n", b"line 9 fixed\r\n")  # one changed line, written by an editor that ends every line with CRLF


def _expect(problems: list[str], name: str, observed, expected) -> None:
    if observed != expected:
        problems.append(f"{name}: expected {expected}, observed {observed}")


def agents_git_case(work: Path) -> list[str]:
    """The agent's Git shows the lines that changed and no others. A file that is CRLF upstream stays one.

    What Git stores from the project has LF endings. So a file comes back from `git stash` with other bytes (DESIGN.md §9).
    """
    base = repository(work / "upstream", {"unix.txt": LF.decode(), "windows.txt": CRLF.decode()})
    project = work / "project"
    prepare_repo(project, str(work / "upstream"), base, {"tests/study/windows.txt": CRLF.decode()})
    commit_all(project, "study base")
    problems: list[str] = []
    for name, content in (("unix.txt", LF), ("windows.txt", CRLF), ("tests/study/windows.txt", CRLF)):
        _expect(problems, f"{name} in the project and in the study base", ((project / name).read_bytes(), git_blob(project, f"HEAD:{name}")),
                (content, content))
    _expect(problems, "changes before the agent starts", git(project, "status", "--porcelain")["stdout"], "")
    for name in ("unix.txt", "windows.txt"):
        (project / name).write_bytes(EDITED)
    shown = git(project, "diff", "--numstat")
    _expect(problems, "lines added and removed after one edit in each file", shown["stdout"].split(), ["1", "1", "unix.txt", "1", "1", "windows.txt"])
    _expect(problems, "what Git says about line endings", shown["stderr"], "")
    git(project, "stash", "-q")
    git(project, "stash", "pop", "-q")
    _expect(problems, "both files after git stash and git stash pop", [(project / name).read_bytes() for name in ("unix.txt", "windows.txt")],
            [EDITED.replace(b"\r\n", b"\n"), EDITED])
    return problems


def exact_patch_case(work: Path) -> list[str]:
    """The archived patch holds the bytes of the project, whatever Git makes of line endings there.

    The second set of attributes is that of picomatch (S4, S8, S11, C4).
    """
    tree = {"unix.txt": EDITED, "new.txt": b"new\r\n", "mixed.txt": b"one\r\ntwo\n", "binary.dat": b"\0\r\n\r\n"}
    problems: list[str] = []
    for upstream, attributes in (("no attributes", {}), ("picomatch's attributes", {".gitattributes": "* text eol=lf\n"})):
        patches = []
        for setting in ("false", "input", "true"):
            name = f"{upstream}, core.autocrlf={setting}"
            project = work / str(len(attributes)) / setting
            base = repository(project, {"unix.txt": LF.decode(), "same.txt": LF.decode(), **attributes})
            git(project, "config", "core.autocrlf", setting)
            for file, content in tree.items():
                (project / file).write_bytes(content)
            patch = project.with_suffix(".patch")
            _expect(problems, f"{name}, files that Git could not read", tree_patch(project, base, patch), None)
            patches.append(patch.read_bytes())
            rebuilt = clean_copy(project, base, None, None, work / "rebuilt")
            git(rebuilt, "apply", "--whitespace=nowarn", str(patch))
            _expect(problems, f"{name}, the project rebuilt from the patch", {file: (rebuilt / file).read_bytes() for file in tree}, tree)
        _expect(problems, f"{upstream}, different patches", len(set(patches)), 1)
    return problems


# Stands in for a launcher of the version manager mise. It fails below a mise.toml, because mise does not trust a new clone.
LAUNCHER = """import pathlib, subprocess, sys
here = pathlib.Path.cwd()
if any((folder / "mise.toml").exists() for folder in (here, *here.parents)):
    sys.exit(f"mise ERROR error parsing config file in {here}: not trusted")
sys.exit(subprocess.run(sys.argv[1:]).returncode)
"""
# Stands in for npm on mini-win: a setting in the user's home chooses 11.9.0. In a new home the npm of Node answers.
NPM = """import pathlib
print("11.9.0" if (pathlib.Path.home() / "setting").exists() else "11.21.3")
"""


def launcher(directory: Path, tool: str, *command: str) -> None:
    """Put a launcher for `tool` into a directory for the start of the PATH."""
    quoted = " ".join(f'"{part}"' for part in command)
    path = directory / (f"{tool}.cmd" if os.name == "nt" else tool)
    write_text(path, f"@{quoted} %*\r\n" if os.name == "nt" else f'#!/bin/sh\nexec {quoted} "$@"\n')
    path.chmod(0o755)


def versions_case(work: Path) -> list[str]:
    """The runner starts in a clone that a version manager does not trust, and not if a tool does not say its version. The
    records name the npm of R2's agents too, who have a new home."""
    problems: list[str] = []
    if not any((folder / "mise.toml").exists() for folder in STUDY_ROOT.parents):
        problems.append("no mise.toml lies above the study, so this case shows nothing")
    write_text(work / "mise.py", LAUNCHER)
    for tool in ("node", "npm", "python"):
        launcher(work / "tools", tool, sys.executable, str(work / "mise.py"), shutil.which(tool))
    launcher(work / "tools", "claude", sys.executable, str(work / "mise.py"), sys.executable, "-c", "print('2.1.353 (Claude Code)')")
    launcher(work / "silent", "npm", sys.executable, "-c", "pass")
    command = [sys.executable, str(STUDY_ROOT / "harness/run_study.py"), "--runtime", "R1", "R2", "--work", str(work / "w")]
    for first, silent in (("tools", False), ("silent", True)):
        path = os.pathsep.join([str(work / first), str(work / "tools"), os.environ["PATH"]])
        environment = {**{name: value for name, value in os.environ.items() if name != "LLM_API_KEY"}, "PATH": path}
        said = run(command, STUDY_ROOT, env=environment)["stdout"].splitlines()
        # Without a key and a seal nothing starts in either case. What counts is what else the runner complains about.
        _expect(problems, "complaints about OMA and R1's CLI", [line for line in said if "OMA reports" in line or "claude" in line], [])
        _expect(problems, f"complaints about npm, silent={silent}", [line for line in said if "npm" in line],
                [f"- {npm} does not say its version in {work / 'w'}, so no record could name it"
                 for npm in ("npm", "npm (R2)") if silent])
        if "Nothing was started:" not in said:
            problems.append(f"the runner did not get to its checks: {said[-3:]}")
    write_text(work / "npm.py", NPM)
    write_text(work / "user/setting", "")
    launcher(work / "chosen", "npm", sys.executable, str(work / "npm.py"))
    ask = ("import pathlib, sys; from harness.run_study import machine; "
           "seen = machine(pathlib.Path(sys.argv[1])); print(seen['npm'], seen.get('npm (R2)'))")
    environment = {**os.environ, **dict.fromkeys(("HOME", "USERPROFILE"), str(work / "user")),
                   "PATH": os.pathsep.join([str(work / "chosen"), os.environ["PATH"]])}
    asked = run([sys.executable, "-c", ask, str(work / "w")], STUDY_ROOT, env=environment)
    _expect(problems, "npm of the harness and of R2's agents in a record", (asked["stdout"].split(), asked["stderr"]),
            (["11.9.0", "11.21.3"], ""))
    _expect(problems, "what is left in the work directory", [path.name for path in (work / "w").iterdir()], [])
    return problems


CASES = {
    "line endings: the agent's Git shows what changed, and upstream's CRLF stays": agents_git_case,
    "line endings: the archived patch is exact": exact_patch_case,
    "study: a version manager that does not trust the clone, and a tool without a version": versions_case,
}
