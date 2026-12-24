"""The repositories that the questions are about: fetch them at their commit, install what they need, change files for a question, put everything back."""
import contextlib
import json
import os
import pathlib
import shutil
import subprocess
import time

COMMENT = {"ts": "// moved down\n", "py": "# moved down\n", "dart": "// moved down\n"}
NOT_ENTERED = {".git", ".venv", "node_modules"}
# The same bytes on every system, and paths longer than 260 characters on Windows
GIT = ["git", "-c", "core.autocrlf=false", "-c", "core.longpaths=true", "-c", "advice.detachedHead=false"]


def pins(folder):
    return json.loads((pathlib.Path(folder) / "repositories.json").read_text(encoding="utf-8"))


def git(root, *args, check=True):
    done = subprocess.run([*GIT, "-C", str(root), *args], capture_output=True, text=True, encoding="utf-8", errors="replace")
    if check and done.returncode:
        raise RuntimeError(f"git {' '.join(args)} in {root}: {done.stderr.strip()}")
    return done.stdout


def fetch(root, address, commit):
    """Only this commit, without the history."""
    if subprocess.run([*GIT, "-C", str(root), "cat-file", "-e", commit + "^{commit}"], capture_output=True).returncode == 0:
        return
    for _ in range(3):
        done = subprocess.run([*GIT, "-C", str(root), "fetch", "--quiet", "--depth", "1", address, commit], capture_output=True, text=True)
        if done.returncode == 0:
            return
    raise RuntimeError(f"cannot fetch {commit} of {address}: {done.stderr.strip()}")


def entries(root):
    """The path of every file and of every link that lies there, and whether it is a link."""
    todo = [root]
    while todo:
        with os.scandir(todo.pop()) as found:
            for entry in found:
                if entry.is_symlink() or getattr(entry, "is_junction", bool)():
                    yield entry.path, True
                elif entry.is_dir():
                    if entry.name != ".git":
                        todo.append(entry.path)
                else:
                    yield entry.path, False


def contents(root):
    """How many files and links lie there. An archive can lose links on its way through a cache, above all on Windows."""
    links = [link for _, link in entries(root)]
    return {"files": links.count(False), "links": links.count(True)}


def mend(root):
    """Windows has one kind of link for files and another one for folders. Whoever unpacks an archive makes a link before its folder is there, so it
    becomes one for files, and nobody can follow it: neither node nor a compiler. Says how many are right now."""
    lost, mended = [path for path, link in entries(root) if link and not os.path.exists(path)], 0
    while True:  # one link can lead through another one
        found = [path for path in lost if os.path.isdir(os.path.join(os.path.dirname(path), os.readlink(path)))]
        if not found:
            return mended
        for path in found:
            target = os.readlink(path)
            os.unlink(path)
            os.symlink(target, path, target_is_directory=True)
        lost, mended = [path for path in lost if path not in found], mended + len(found)


def prepare(name, base, folder):
    """Make <base>/<name> as the questions need it. Does nothing when it is there."""
    pin, root, patches = pins(folder)[name], base / name, pathlib.Path(folder) / "patches"
    stamp = root / ".git" / "oma-check-ready"
    if stamp.is_file():
        if mended := mend(root):
            print(f"{name}: {mended} links lead to their folders again")
        done, now = json.loads(stamp.read_text(encoding="utf-8")), contents(root)
        if done == {"pin": pin, **now}:
            print(f"{name}: ready, {now['files']} files and {now['links']} links")
            return
        print(f"{name}: not as it was prepared, now {now}: once more", flush=True)
        stamp.unlink()
    root.mkdir(parents=True, exist_ok=True)
    if not (root / ".git").exists():
        subprocess.run([*GIT, "init", "--quiet", str(root)], check=True)
        git(root, "config", "core.autocrlf", "false")
        git(root, "config", "core.longpaths", "true")
    for commit in (*pin.get("other_commits", ()), pin["commit"]):
        fetch(root, pin["address"], commit)
    git(root, "checkout", "--quiet", "--force", "--detach", pin["commit"])
    for patch in pin.get("patches", ()):
        git(root, "apply", str((patches / patch).resolve()))
    for source, target in pin.get("files", {}).items():
        shutil.copyfile(patches / source, root / target)
    for step in pin["install"]:
        tool = shutil.which(step["run"][0])
        if not tool:
            raise SystemExit(f"{name} needs `{step['run'][0]}` on the PATH")
        print(f"{name}: {' '.join(step['run'])}", flush=True)
        subprocess.run([tool, *step["run"][1:]], cwd=root / step.get("in", "."), env={**os.environ, "CI": "true"}, stdin=subprocess.DEVNULL, check=True)
    now = contents(root)
    stamp.write_text(json.dumps({"pin": pin, **now}), encoding="utf-8")
    print(f"{name}: {now['files']} files and {now['links']} links")


if os.name == "nt":
    import msvcrt

    def _lock(file):
        msvcrt.locking(file.fileno(), msvcrt.LK_NBLCK, 1)
else:
    import fcntl

    def _lock(file):
        fcntl.flock(file, fcntl.LOCK_EX | fcntl.LOCK_NB)


class Tree:
    """One repository on disk. Every change is written into a journal before it happens, so that a run that was killed can be put right by the next one."""

    def __init__(self, name, base, pins):
        self.name, self.root = name, (base / name).resolve()
        self.commit = pins[name]["commit"]
        self.journal = base / ".oma-check" / name
        self.kept, self.hidden, self.made, self.moved = {}, [], set(), False
        self._files, self._lock = None, None

    # ---- the state the questions need

    def open(self):
        """Take the repository for this run, undo what a killed run left behind, and compare it with its commit."""
        if not (self.root / ".git").exists():
            raise SystemExit(f"{self.root} is missing. First: python check.py prepare {self.name}")
        self.journal.mkdir(parents=True, exist_ok=True)
        self._lock = open(self.journal / "lock", "a")
        try:
            _lock(self._lock)
        except OSError:
            raise SystemExit(f"{self.name} is in use by another run") from None
        if (self.journal / "index.json").is_file():
            index = json.loads((self.journal / "index.json").read_text(encoding="utf-8"))
            self.kept = {path: None if n is None else (self.journal / str(n)).read_bytes() for path, n in index["kept"].items()}
            self.hidden, self.moved = [one for one in index["hidden"] if self._aside(one).exists()], index["moved"]
            self.undo()
            print(f"{self.name}: the changes of a run that was killed are undone")
        head = git(self.root, "rev-parse", "HEAD").strip()
        if head != self.commit:
            raise SystemExit(f"{self.name} is at {head[:9]}, the questions need {self.commit[:9]}")
        self.before = self.changed_files()
        sources = (".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs", ".py", ".pyi", ".dart")
        if changed := [path for path in self.before if path.endswith(sources)]:
            raise SystemExit(f"{self.name} has changed source files: {changed[:5]}")

    def close(self):
        if self._lock:
            self._lock.close()

    def __enter__(self):
        self.open()
        return self

    def __exit__(self, *_):
        self.close()

    def changed_files(self):
        """Everything that differs from the commit and is not ignored. Only patches and installations may have done that."""
        return [row[3:] for row in git(self.root, "status", "--porcelain", "-z").split("\0") if row]

    def files(self):
        """Tracked by Git and not in a hidden folder, and what a question has made."""
        if self._files is None:
            listed = git(self.root, "ls-files", "-z").split("\0")
            self._files = {path for path in listed if path and not any(part.startswith(".") for part in path.split("/")[:-1])}
        return self._files | self.made

    def text(self, path):
        with open(self.root / path, encoding="utf-8", errors="replace", newline="") as file:
            return file.read()

    # ---- changes

    def _note(self):
        rows = {}
        for n, (path, before) in enumerate(self.kept.items()):
            if before is not None and not (self.journal / str(n)).exists():
                (self.journal / str(n)).write_bytes(before)
            rows[path] = None if before is None else n
        state = {"kept": rows, "hidden": self.hidden, "moved": self.moved}
        (self.journal / "index.json").write_text(json.dumps(state), encoding="utf-8")

    def _aside(self, path):
        return self.journal / "hidden" / path.replace("/", "%")

    def _keep(self, path):
        file = self.root / path
        if path not in self.kept:
            self.kept[path] = file.read_bytes() if file.exists() else None
            self._note()
        return file

    def _put(self, path, text, old=False):
        file = self._keep(path)
        file.parent.mkdir(parents=True, exist_ok=True)
        fresh = file.with_name(file.name + ".oma-new")
        fresh.write_bytes(text.encode("utf-8"))
        if old:  # with the time of yesterday, as `mv` or an unpacked archive leaves it
            past = time.time() - 86400
            os.utime(fresh, (past, past))
        os.replace(fresh, file)
        self.made.add(path)

    def _everywhere(self, name):
        found = []
        for folder, below, _ in os.walk(self.root):
            if name in below:
                found.append((pathlib.Path(folder) / name).relative_to(self.root).as_posix())
            below[:] = [one for one in below if one != name and one not in NOT_ENTERED]
        return found

    def do(self, action, lang):
        what, path = action["do"], action.get("path")
        if what == "write":
            self._put(path, action["text"], action.get("old"))
        elif what == "append":
            self._put(path, self.text(path) + action["text"], action.get("old"))
        elif what == "shift":
            self._put(path, COMMENT[lang] * action["lines"] + self.text(path), action.get("old"))
        elif what == "replace":
            lines = self.text(path).split("\n")
            for line, before, after in action.get("lines") or [[action["line"], action["old_text"], action["new_text"]]]:
                if lines[line - 1] != before:
                    raise RuntimeError(f"{self.name}: {path}:{line} is {lines[line - 1]!r}, expected {before!r}")
                lines[line - 1] = after
            self._put(path, "\n".join(lines), action.get("old"))
        elif what == "package":  # one more package in a package_config.json, as `pub get` would add it
            config = json.loads(self.text(path))
            config["packages"].append(action["entry"])
            self._put(path, json.dumps(config, indent=2))
        elif what == "delete":
            self._keep(path).unlink()
        elif what == "rename":
            self._keep(path)
            self._keep(action["to"])
            os.rename(self.root / path, self.root / action["to"])
            self.made.add(action["to"])
        elif what == "hide":
            for one in action.get("paths") or self._everywhere(action["everywhere"]):
                if (self.root / one).exists():
                    self.hidden.append(one)
                    self._note()
                    self._aside(one).parent.mkdir(parents=True, exist_ok=True)
                    os.rename(self.root / one, self._aside(one))
        elif what == "show":
            self._show()
        elif what == "checkout":
            self.moved = True
            self._note()
            git(self.root, "checkout", "--quiet", "--detach", action["commit"] or self.commit)
            self._files = None
        else:
            raise ValueError(what)

    def plant(self, questions):
        """The deliberate errors of the diagnostics questions."""
        for question in questions:
            for edit in question["edits"]:
                if "append" in edit:
                    self.do({"do": "append", "path": edit["path"], "text": edit["append"]}, question["lang"])
                else:
                    self.do({"do": "replace", "path": edit["path"], "line": edit["line"], "old_text": edit["old"], "new_text": edit["new"]}, question["lang"])

    def _show(self):
        while self.hidden:
            one = self.hidden.pop()
            os.rename(self._aside(one), self.root / one)

    def undo(self):
        self._show()
        if self.moved:
            git(self.root, "checkout", "--quiet", "--detach", self.commit)
            self.moved, self._files = False, None
        for path, before in self.kept.items():
            file = self.root / path
            if before is not None:
                file.parent.mkdir(parents=True, exist_ok=True)
                file.write_bytes(before)
                continue
            file.unlink(missing_ok=True)
            folder = file.parent
            while folder != self.root and folder.exists() and not any(folder.iterdir()):
                folder.rmdir()
                folder = folder.parent
        self.kept, self.made = {}, set()
        for one in self.journal.iterdir():
            if one.name != "lock":
                shutil.rmtree(one) if one.is_dir() else one.unlink()

    @contextlib.contextmanager
    def changed(self):
        try:
            yield self
        finally:
            self.undo()


def main(names, base, folder):
    for name in names or pins(folder):
        prepare(name, base, folder)
