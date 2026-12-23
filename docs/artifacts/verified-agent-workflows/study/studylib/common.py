"""Shared helpers for the study harness, baselines, oracle and probes.

Standard library only, so the same code runs on Linux and Windows runners.
Nothing here imports OMA source or reads OMA records; the OMA CLI is only
invoked as a subprocess by the harness and the shim.
"""
from __future__ import annotations

import hashlib
import json
import os
import shutil
import stat
import subprocess
import time
from pathlib import Path

STUDY_ROOT = Path(__file__).resolve().parents[1]
GENERATED_PREFIXES = (".agents/state/", ".agents/results/", ".git/")


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha256_file(path: Path) -> str:
    return sha256_bytes(path.read_bytes())


def canonical(value) -> str:
    return json.dumps(value, sort_keys=True, separators=(",", ":"))


def read_json(path: Path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


def write_json(path: Path, value) -> None:
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def write_text(path: Path, text: str) -> None:
    """Write with LF line endings on every platform."""
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as handle:
        handle.write(text)


def rel(path: str) -> str:
    return path.replace("\\", "/").strip("/")


def resolve_argv(argv, env=None) -> list[str]:
    """On Windows, resolve a bare program name through PATH and PATHEXT.

    CreateProcess searches the directory of the running interpreter before PATH,
    so a bare `python` would start the harness's own interpreter instead of the
    task's virtual environment, and it cannot start an npm `.cmd` shim at all.
    POSIX exec already searches PATH, so argv is returned unchanged there.
    """
    argv = list(argv)
    if os.name != "nt" or not argv or os.path.dirname(argv[0]):
        return argv
    path = (env if env is not None else os.environ).get("PATH")
    found = shutil.which(argv[0], path=path)
    if not found:
        return argv
    if found.lower().endswith((".cmd", ".bat")):
        return ["cmd.exe", "/d", "/s", "/c", found, *argv[1:]]
    return [found, *argv[1:]]


def run(argv, cwd, env=None, timeout=600, input_text=None):
    """Run argv without a shell. Returns a dict with exit code, output and time."""
    started = time.perf_counter()
    try:
        proc = subprocess.run(
            resolve_argv(argv, env), cwd=str(cwd), env=env, text=True, capture_output=True,
            timeout=timeout, input=input_text, encoding="utf-8", errors="replace",
        )
        code, out, err = proc.returncode, proc.stdout, proc.stderr
    except FileNotFoundError as error:
        code, out, err = None, "", f"executable not found: {error}"
    except subprocess.TimeoutExpired as error:
        code = None
        out = error.stdout if isinstance(error.stdout, str) else ""
        err = f"timeout after {timeout}s"
    return {"argv": list(argv), "cwd": str(cwd), "exit": code, "stdout": out, "stderr": err,
            "seconds": round(time.perf_counter() - started, 4)}


def git(root, *args, check=True):
    result = run(["git", *args], root)
    if check and result["exit"] != 0:
        raise RuntimeError(f"git {' '.join(args)} failed in {root}: {result['stderr']}")
    return result


def git_blob(root, name: str) -> bytes:
    """The exact bytes of one file in the object store, for example `HEAD:./tasks/x.json`."""
    proc = subprocess.run(["git", "cat-file", "blob", name], cwd=str(root), capture_output=True, timeout=600)
    if proc.returncode != 0:
        raise RuntimeError(f"git cat-file blob {name} failed in {root}: {proc.stderr.decode('utf-8', 'replace')}")
    return proc.stdout


def init_repo(root: Path) -> str:
    """Initialise a deterministic Git repository and commit the current tree as base."""
    git(root, "-c", "core.autocrlf=false", "init", "-q")
    git(root, "config", "core.autocrlf", "false")
    git(root, "config", "core.filemode", "true" if os.name != "nt" else "false")
    git(root, "config", "user.email", "study@example.invalid")
    git(root, "config", "user.name", "study harness")
    git(root, "config", "commit.gpgsign", "false")
    git(root, "checkout", "-q", "-b", "main")
    write_text(root / ".gitignore", ".agents/\nnode_modules/\n")
    git(root, "add", "-A")
    git(root, "commit", "-q", "-m", "base")
    return git(root, "rev-parse", "HEAD")["stdout"].strip()


def prepare_repo(root: Path, repo: str, base: str, files: dict, source: str | None = None) -> None:
    """Fetch only `base` (and its ancestors) into a new repository at `root`, then write `files`.

    The fix commit is a descendant of `base`, so it is never fetched (DESIGN.md §3.2).
    `source` may name a local repository that already holds `base`, to avoid the network.
    """
    root.mkdir(parents=True, exist_ok=True)
    git(root, "-c", "core.autocrlf=false", "init", "-q")
    for key, value in (("core.autocrlf", "false"), ("core.filemode", "true" if os.name != "nt" else "false"),
                       ("user.email", "study@example.invalid"), ("user.name", "study harness"),
                       ("commit.gpgsign", "false")):
        git(root, "config", key, value)
    git(root, "fetch", "-q", "--no-tags", source or repo, base)
    git(root, "checkout", "-q", "-b", "study", base)
    exclude = root / ".git" / "info" / "exclude"
    exclude.parent.mkdir(parents=True, exist_ok=True)
    with open(exclude, "a", encoding="utf-8", newline="\n") as handle:
        handle.write(".agents/\nnode_modules/\n")
    for name, content in files.items():
        write_text(root / name, content)


def commit_all(root: Path, message: str) -> str:
    git(root, "add", "-A")
    if git(root, "status", "--porcelain")["stdout"].strip():
        git(root, "commit", "-q", "-m", message)
    return git(root, "rev-parse", "HEAD")["stdout"].strip()


def project_files(root: Path) -> list[str]:
    """Tracked and untracked non-ignored files, excluding OMA generated paths."""
    out = git(root, "ls-files", "-z", "--cached", "--others", "--exclude-standard")["stdout"]
    names = sorted({rel(n) for n in out.split("\0") if n})
    return [n for n in names if not n.startswith(GENERATED_PREFIXES) and (root / n).is_file()]


def tree_digest(root: Path, names=None) -> dict:
    """Content hash per file; used to detect whether a check changed a copy."""
    root = Path(root)
    if names is None:
        names = []
        for dirpath, dirnames, filenames in os.walk(root):
            dirnames[:] = sorted(d for d in dirnames if d not in (".git", "node_modules"))
            for filename in filenames:
                names.append(rel(os.path.relpath(os.path.join(dirpath, filename), root)))
    return {n: sha256_file(root / n) for n in sorted(names) if (root / n).is_file()}


def _onerror(func, path, _exc):
    os.chmod(path, stat.S_IWRITE)
    func(path)


def remove_tree(path: Path) -> None:
    if Path(path).exists():
        shutil.rmtree(path, onerror=_onerror)


def copy_tree(src: Path, dst: Path, include_git=False) -> None:
    ignore = None if include_git else shutil.ignore_patterns(".git")
    shutil.copytree(src, dst, ignore=ignore, symlinks=False)


def oma_argv() -> list[str]:
    """The real OMA CLI argv. STUDY_OMA is a JSON array, e.g. ["node", ".../bin/cli.js"]."""
    raw = os.environ.get("STUDY_OMA")
    return json.loads(raw) if raw else ["oma"]


def oma_env(state_home: Path, extra=None) -> dict:
    env = dict(os.environ)
    env.update({
        "OMA_STATE_HOME": str(state_home), "OMA_PROFILE": "0", "OMA_NO_AGENTMEMORY": "1",
        "NO_COLOR": "1", "OMA_SKIP_VERSION_CHECK": "1",
    })
    for key in [k for k in env if k.startswith("OMA_EXECUTION")]:
        del env[key]
    env.update(extra or {})
    return env


def last_json(text: str):
    """Parse the JSON document OMA prints last. Check output may precede it on stdout."""
    decoder = json.JSONDecoder()
    starts = [i + 1 for i, c in enumerate(text) if c == "\n" and text[i + 1:i + 2] in "[{"]
    if text[:1] in "[{":
        starts.insert(0, 0)
    for start in reversed(starts):
        try:
            value, end = decoder.raw_decode(text, start)
        except json.JSONDecodeError:
            continue
        if not text[end:].strip():
            return value
    raise ValueError("no trailing JSON document in OMA output")
