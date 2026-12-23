"""Shared helpers for the study harness, baselines, oracle and probes.

Standard library only, so the same code runs on Linux and Windows runners.
Nothing here imports OMA source or reads OMA records; the OMA CLI is only
invoked as a subprocess by the harness and the shim.
"""
from __future__ import annotations

import hashlib
import json
import os
import re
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


BYTE_ORDER_MARKS = ((b"\xff\xfe", "utf-16-le"), (b"\xfe\xff", "utf-16-be"), (b"\xef\xbb\xbf", "utf-8"))


def read_artifact(path: Path) -> tuple[str, dict]:
    """The text of an agent's artifact, and the form it was stored in (DESIGN.md §3.4, Amendment 12).

    PowerShell's `>` re-encodes the output of a command: Windows PowerShell writes UTF-16 with a byte order mark,
    and every version may end lines with CRLF. Two steps undo that and nothing else. The byte order mark gives the
    encoding. If the first line ends with CRLF, every CRLF becomes LF: Git ends its header lines with LF on every
    platform, so in a patch such a first line can only come from the redirection.
    """
    data = Path(path).read_bytes()
    mark, encoding = next((m for m in BYTE_ORDER_MARKS if data.startswith(m[0])), (b"", "utf-8"))
    # Bytes that are no UTF-8 pass through unchanged. UTF-16 that is broken cannot be a usable patch either way.
    text = data[len(mark):].decode(encoding, "surrogateescape" if encoding == "utf-8" else "replace")
    crlf = text.split("\n", 1)[0].endswith("\r")
    return text.replace("\r\n", "\n") if crlf else text, {"byte_order_mark": bool(mark), "encoding": encoding, "crlf": crlf}


def write_artifact(path: Path, text: str, form: dict) -> None:
    """Store a text in the form that `read_artifact` found."""
    mark = next(m for m, encoding in BYTE_ORDER_MARKS if encoding == form["encoding"]) if form["byte_order_mark"] else b""
    text = text.replace("\n", "\r\n") if form["crlf"] else text
    Path(path).write_bytes(mark + text.encode(form["encoding"], "surrogateescape" if form["encoding"] == "utf-8" else "replace"))


CREDENTIAL = re.compile(r"KEY|TOKEN|SECRET|PASSWORD", re.IGNORECASE)
REMOVED = "[credential removed]"


def redact(data: bytes) -> bytes:
    """`data` without the values of environment variables that look like credentials.

    An agent can print its environment, and on Windows a redirection stores the output as UTF-16, so both forms of
    a value are replaced (DESIGN.md Amendments 12 and 13). OpenAI quotes a key that it refuses with asterisks in place
    of its middle, which a terminal can wrap. That form is replaced as well (Amendment 15).
    """
    for name, value in os.environ.items():
        if CREDENTIAL.search(name) and len(value) >= 8:
            for encoding in ("utf-8", "utf-16-le", "utf-16-be"):
                data = data.replace(value.encode(encoding), REMOVED.encode(encoding))
            start, end = re.escape(value[:4].encode()), re.escape(value[-4:].encode())
            data = re.sub(start + rb"[^\s*]{0,12}\*[*\s]{2,}[^\s*]{0,12}?" + end, REMOVED.encode(), data)
    return data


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


def new_repository(root: Path) -> None:
    """A Git repository for an agent's project, with settings that do not depend on the machine.

    An editor on Windows can give a whole file CRLF line endings. With `core.autocrlf=input`, Git still shows the lines
    that changed and no others, and `core.safecrlf=false` keeps it from warning about the endings (DESIGN.md Amendment
    16). Nothing is converted at checkout, and a file that has CRLF in its last commit keeps it. OMA, the other methods,
    the oracle and the archive read the files themselves, so nothing changes for them.
    """
    git(root, "init", "-q")
    for key, value in (("core.autocrlf", "input"), ("core.safecrlf", "false"), ("core.filemode", "true" if os.name != "nt" else "false"),
                       ("user.email", "study@example.invalid"), ("user.name", "study harness"), ("commit.gpgsign", "false")):
        git(root, "config", key, value)


def init_repo(root: Path) -> str:
    """Initialise a deterministic Git repository and commit the current tree as base."""
    new_repository(root)
    git(root, "checkout", "-q", "-b", "main")
    write_text(root / ".gitignore", ".agents/\nnode_modules/\n")
    return commit_all(root, "base")


def prepare_repo(root: Path, repo: str, base: str, files: dict, source: str | None = None) -> None:
    """Fetch only `base` (and its ancestors) into a new repository at `root`, then write `files`.

    The fix commit is a descendant of `base`, so it is never fetched (DESIGN.md §3.2).
    `source` may name a local repository that already holds `base`, to avoid the network.
    """
    root.mkdir(parents=True, exist_ok=True)
    new_repository(root)
    git(root, "fetch", "-q", "--no-tags", source or repo, base)
    git(root, "checkout", "-q", "-b", "study", base)
    exclude = root / ".git" / "info" / "exclude"
    exclude.parent.mkdir(parents=True, exist_ok=True)
    with open(exclude, "a", encoding="utf-8", newline="\n") as handle:
        handle.write(".agents/\nnode_modules/\n")
    for name, content in files.items():
        write_text(root / name, content)


def commit_all(root: Path, message: str) -> str:
    """Commit the whole tree. The commit gets the bytes of the files, not what `core.autocrlf` makes of them."""
    git(root, "-c", "core.autocrlf=false", "add", "-A")
    if git(root, "status", "--porcelain")["stdout"].strip():
        git(root, "commit", "-q", "-m", message)
    return git(root, "rev-parse", "HEAD")["stdout"].strip()


def project_files(root: Path) -> list[str]:
    """Tracked and untracked non-ignored files, excluding OMA generated paths."""
    out = git(root, "ls-files", "-z", "--cached", "--others", "--exclude-standard")["stdout"]
    names = sorted({rel(n) for n in out.split("\0") if n})
    return [n for n in names if not n.startswith(GENERATED_PREFIXES) and (root / n).is_file()]


EMPTY_TREE = "4b825dc642cb6eb9a060e54bf8d69288fbee4904"  # Git knows this object in every repository


def tree_patch(root: Path, base: str, dest: Path) -> str | None:
    """Write the working tree as a binary patch against `base`: tracked and untracked files, without ignored ones.

    It uses an index of its own, so neither the index nor any file of the project changes. The patch holds the bytes of
    the files. Neither the Git settings of the project nor its `.gitattributes`, which would win over them, can convert
    line endings here (Amendment 16). Credentials are removed from the files before the patch is made, because a binary
    patch would hide them from any later search. Returns what Git said about files that it could not read, or None if
    the patch is complete.
    """
    dest.parent.mkdir(parents=True, exist_ok=True)
    index = Path(root) / ".git" / "study-index"
    env = dict(os.environ, GIT_INDEX_FILE=str(index))
    unread = None

    def index_git(*args) -> str:
        nonlocal unread
        outcome = run(["git", "-c", "core.autocrlf=false", f"--attr-source={EMPTY_TREE}", *args], root, env=env)
        if outcome["exit"] != 0 and args[0] == "add":
            unread = outcome["stderr"].strip()
        elif outcome["exit"] != 0:
            raise RuntimeError(f"git {args[0]} failed in {root}: {outcome['stderr']}")
        return outcome["stdout"]

    index_git("read-tree", base)
    index_git("add", "-A", "--ignore-errors")
    for name in index_git("diff", "--cached", "--name-only", "-z", "--diff-filter=d", base).split("\0"):
        file = Path(root) / name
        if not name or file.is_symlink() or not file.is_file():
            continue
        data = file.read_bytes()
        cleaned = redact(data)
        if cleaned != data:
            copy = dest.with_name(f"{dest.name}.cleaned")
            copy.write_bytes(cleaned)
            blob = index_git("hash-object", "-w", "--no-filters", "--", str(copy)).strip()
            copy.unlink()
            mode = index_git("--literal-pathspecs", "ls-files", "--stage", "--", name).split()[0]
            index_git("update-index", "--cacheinfo", f"{mode},{blob},{name}")
    index_git("diff", "--cached", "--binary", "--no-color", "--no-ext-diff", "--no-textconv", f"--output={dest}", base)
    index.unlink()
    return unread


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
    if os.name == "nt" and os.path.isabs(path):
        # Without this prefix Windows takes a file named `nul` for the device. `2>nul` in Git Bash creates such a file.
        path = "\\\\?\\" + str(path)
    os.chmod(path, stat.S_IRWXU)
    func(path)


def remove_tree(path: Path) -> None:
    if Path(path).exists():
        shutil.rmtree(path, onerror=_onerror)


def discard(path: Path) -> list[str]:
    """Delete a file or directory as far as possible. Returns what is left, for example a file that a process still holds."""
    left = []

    def onerror(func, name, exc):
        try:
            _onerror(func, name, exc)
        except OSError:
            left.append(str(name))

    path = Path(path)
    if path.is_dir():
        shutil.rmtree(path, onerror=onerror)
    elif path.exists():
        try:
            path.unlink()
        except OSError as error:
            onerror(os.unlink, path, error)
    return left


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


# What an agent sees of the machine and of the harness, by name (DESIGN.md Amendment 13). It is an allowlist:
# whatever else the machine has in its environment, for example other tokens, never reaches an agent.
MACHINE_VARIABLES = frozenset("""
    PATH PATHEXT HOME USER LOGNAME SHELL LANG LC_ALL LC_CTYPE TZ TERM TMPDIR TEMP TMP LD_LIBRARY_PATH
    SYSTEMROOT SYSTEMDRIVE WINDIR COMSPEC OS USERPROFILE USERNAME HOMEDRIVE HOMEPATH APPDATA LOCALAPPDATA PROGRAMDATA
    PROGRAMFILES PROGRAMFILES(X86) PROGRAMW6432 COMMONPROGRAMFILES COMMONPROGRAMFILES(X86) COMMONPROGRAMW6432
    ALLUSERSPROFILE PUBLIC PSMODULEPATH NUMBER_OF_PROCESSORS PROCESSOR_ARCHITECTURE""".split())
HARNESS_VARIABLES = frozenset("""
    OMA_STATE_HOME OMA_PROFILE OMA_NO_AGENTMEMORY OMA_SKIP_VERSION_CHECK NO_COLOR STUDY_OMA STUDY_SHIM_CTX
    VIRTUAL_ENV PYTHONUTF8 PYTHONIOENCODING""".split())


def agent_env(env: dict, task: dict) -> dict:
    """The part of `env` that an agent gets. `task` is the task's own environment, for example its cutoff date."""
    allowed = MACHINE_VARIABLES | HARNESS_VARIABLES | {name.upper() for name in task}
    return {name: value for name, value in env.items() if name.upper() in allowed}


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
