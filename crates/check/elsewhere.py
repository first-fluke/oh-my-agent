"""What breaks in other files when a declaration changes? Python 3.9 or newer, nothing else is needed for this script. Linux, macOS and Windows.

    python elsewhere.py prepare [--trees DIR] [project ...]      fetch the projects, install what they need, and ask their compilers about every change
    python elsewhere.py run --binary PATH [options]              ask `oma-code` about every change: found, missed, wrong, time, memory
        --trees DIR          where the projects lie (default: trees/elsewhere beside this file)
        --lang ts,py,dart    --only <project or beginning of a commit>,...
        --also JSON          more fields for the question, as long as their names are not settled: --also '{"elsewhere": true}'
        --direct             ask about the broken files themselves, before and after the change: what the program can find when it knows where to look
        --limit 60           seconds for one question
        --out FILE           every answer as a line of JSON (default: results/elsewhere.jsonl)
    python elsewhere.py selftest                                 no `oma-code` and no network: is the measure right?

elsewhere.json has commits of public projects. Of each only the file with the declaration is put on top of the commit before, so whoever uses it is broken, as after
the first edit of a larger change. The truth is what the compiler of the project then reports in other files and did not report before.
"""
import argparse
import collections
import contextlib
import json
import os
import pathlib
import shutil
import statistics
import subprocess
import sys

import elsewhere_compilers as compilers
import elsewhere_measure as measure
import trees
import wire
from changed import LANGUAGES

HERE = pathlib.Path(__file__).resolve().parent
HOOK_S = 3  # So long a hook waits for its answer.
GRADES = ("right", "open", "silent", "wrong", "refused", "form")
# What has changed. Nobody can see the last two: only the body of a function is new, or there is one thing more than before.
SEEN, UNSEEN = ("parameter", "type", "field", "renamed", "moved"), ("body", "added")


def load():
    return json.loads((HERE / "elsewhere.json").read_text(encoding="utf-8"))


def key(change):
    return " ".join([change["commit"], *change["files"]])


class Project:
    """One repository on disk that belongs to this script alone. Whatever a step left behind is thrown away before the next one."""

    def __init__(self, name, base, given=None):
        given = given or load()
        self.name, self.base, self.root = name, base, (base / name).resolve()
        self.pin, self.changes = given["projects"][name], [one for one in given["changes"] if one["project"] == name]
        self.lang, self.truth_file = self.pin["lang"], base / f"{name}.truth.json"

    def git(self, *args):
        return trees.git(self.root, *args)

    @contextlib.contextmanager
    def taken(self):
        """For one run at a time"""
        self.base.mkdir(parents=True, exist_ok=True)
        with open(self.base / f"{self.name}.lock", "a") as lock:
            try:
                trees.lock(lock)
            except OSError:
                raise SystemExit(f"{self.name} is in use by another run") from None
            (self.root / ".git" / "index.lock").unlink(missing_ok=True)  # of a run that was killed
            yield self

    # ---- once for each computer

    def prepare(self, compile_all=compilers.ask):
        if not (self.root / ".git").exists():
            self.root.mkdir(parents=True, exist_ok=True)
            self.git("init", "--quiet")
            self.git("config", "core.autocrlf", "false")
            self.git("config", "core.longpaths", "true")
        commits = [self.pin["commit"], *(change["commit"] for change in self.changes)]
        if missing := sorted({commit for commit in commits if not self.has(commit)}):
            print(f"{self.name}: {len(missing)} commits", flush=True)
            self.git("fetch", "--quiet", "--depth", "2", self.pin["address"], *missing)
        self.install()
        self.find_truth(compile_all)

    def has(self, commit):
        """Also the commit before it"""
        return subprocess.run([*trees.GIT, "-C", str(self.root), "cat-file", "-e", commit + "^^{commit}"], capture_output=True).returncode == 0

    def install(self):
        stamp, wanted = self.root / ".git" / "oma-check-ready", json.dumps({name: self.pin.get(name) for name in ("commit", "patches", "install")})
        if stamp.is_file() and stamp.read_text(encoding="utf-8") == wanted:
            return
        self.at(self.pin["commit"])
        for patch in self.pin.get("patches", ()):
            self.git("apply", str(HERE / "patches" / patch))
        for step in self.pin.get("install", ()):
            print(f"{self.name}: {' '.join(step)}", flush=True)
            subprocess.run([compilers.program(step[0]), *step[1:]], cwd=self.root, env=compilers.environment(CI="true"), stdin=subprocess.DEVNULL, check=True)
        stamp.write_text(wanted, encoding="utf-8")

    def find_truth(self, compile_all):
        known = self.truth()
        for change in self.changes:
            if key(change) not in known:
                self.at(change["commit"] + "^")
                before, _ = self.compile(compile_all, "known")
                self.apply(change)
                after, unseen = self.compile(compile_all, "after")
                others = [place for place in sorted(after) if place[0] not in change["files"]]
                known[key(change)] = {"errors": [[*place, after[place]] for place in others if place not in before],
                                      "reworded": [place for place in others if after[place] != before.get(place, after[place])], "unseen": unseen}
                self.truth_file.write_text(json.dumps(known, ensure_ascii=False, indent=1), encoding="utf-8")
            size = [len(known[key(change)]["errors"]), len({one[0] for one in known[key(change)]["errors"]})]
            other = "" if size == change["truth"] else f", but {change['truth'][0]} in {change['truth'][1]} where the set was made"
            print(f"{self.name} {change['commit'][:9]} {change['what']}: {size[0]} errors in {size[1]} files{other}", flush=True)

    def truth(self):
        """What the compilers have said so far"""
        return json.loads(self.truth_file.read_text(encoding="utf-8")) if self.truth_file.is_file() else {}

    def compile(self, compile_all, state):
        with self.learned(state):
            return compile_all(self.lang, self.root, self.pin, self.git("ls-files", "-z").split("\0"))

    @contextlib.contextmanager
    def learned(self, state, start=None):
        """Dart's analyzer keeps what it has learned, so a second run would be faster than the first. Here each run begins with what it knew before the changes."""
        if self.lang != "dart":
            yield
            return
        folder, named = self.base / f"{self.name}.learned", "ANALYZER_STATE_LOCATION_OVERRIDE"
        if start:
            shutil.rmtree(folder / state, ignore_errors=True)
            if (folder / start).is_dir():
                shutil.copytree(folder / start, folder / state)
        before = os.environ.get(named)
        os.environ[named] = str((folder / state).resolve())
        try:
            yield
        finally:
            os.environ.pop(named)
            if before is not None:
                os.environ[named] = before

    # ---- a change

    def at(self, commit):
        self.git("reset", "--quiet", "--hard", commit)

    def apply(self, change):
        """The files with the declaration as the commit left them, and nothing else. One that the commit took away is gone."""
        there = set(self.git("ls-tree", "-r", "-z", "--name-only", change["commit"], "--", *change["files"]).split("\0")) - {""}
        if there:
            self.git("checkout", "--quiet", change["commit"], "--", *sorted(there))
        for path in set(change["files"]) - there:
            (self.root / path).unlink()

    def texts(self, change):
        """What these files have now, without those that are not there"""
        return {path: (self.root / path).read_bytes().decode("utf-8", errors="replace") for path in change["files"] if (self.root / path).is_file()}


# ---- the answers


class Asked:
    """One question, its answer, and what it took"""

    def __init__(self, binary, question, folder, limit):
        done = measure.run([*binary, "ask"], json.dumps(question).encode(), folder, limit)
        self.ms, self.mb, self.found, self.left, self.why = done.ms, done.mb, [], [], ""
        try:
            data = json.loads(done.out.decode("utf-8"))
            if data["status"] == "refused":
                self.status, self.why = "refused", f"{data['reason']}: {data['message']}"
            else:
                self.status, (self.found, self.left) = "ok", wire.taken_apart(data)
        except (ValueError, KeyError, TypeError) as error:
            self.status = "form" if done.code is not None else "refused"
            self.why = f"exit {done.code}, {error!r}; {done.out[:120]!r} {done.err[-300:]!r}" if done.code is not None else f"no answer after {limit:g} s"


def places(found, change):
    """The errors that an answer names in other files"""
    return {(one["path"], one["line"], one["column"], str(one["code"])) for one in found if one["severity"] == "error" and one["path"] not in change["files"]}


def grade(truth, asked, change):
    """The answer beside the truth: right, open when something is missing and the answer says that it does not know everything, silent when it does not say so,
    wrong when it names an error where none is new, refused and form when there is no answer. The place counts, because the same mistake is 2345 in TypeScript 6
    and 2741 in 7. Not judged is an error in a file that no compiler has looked at, and one that was there before and only says something else now."""
    true = {tuple(error[:4]) for error in truth["errors"]}
    if asked.status != "ok":
        return {"grade": asked.status, "found": [], "missed": sorted(true), "wrong": [], "other code": 0, "not judged": 0, "why": asked.why}
    named, left = places(asked.found, change), [one for one in asked.left if one["path"] not in change["files"]]
    there, needed = {one[:3] for one in named}, {one[:3] for one in true}
    found, more = {one for one in true if one[:3] in there}, {one for one in named if one[:3] not in needed}
    wrong = sorted(one for one in more if one[0] not in truth["unseen"] and list(one[:3]) not in [place[:3] for place in truth["reworded"]])
    mark = "wrong" if wrong else "right" if found == true else "open" if left else "silent"
    return {"grade": mark, "found": sorted(found), "missed": sorted(true - found), "wrong": wrong, "other code": len(found - named),
            "not judged": len(more) - len(wrong), "why": dict(collections.Counter(one["why"] for one in left))}


class Run:
    def __init__(self, options):
        self.options, self.rows, self.also, self.known = options, [], json.loads(options.also), None
        binary = str(pathlib.Path(options.binary).resolve())
        self.binary = [sys.executable, binary] if binary.endswith(".py") else [binary]

    def ask(self, project, files, before=None, **more):
        question = {"operation": "diagnostics", "paths": list(files), "severity": "error", **more}
        if before:
            question["baseline"] = [{"path": path, "text": text} for path, text in before.items()]
        return Asked(self.binary, question, project.root, self.options.limit)

    def usual(self, project, change, truth):
        """As a hook asks: once, right after the change, in a project that somebody has asked about before"""
        before, state = project.texts(change), (project.name, change["commit"])
        if before and state != self.known:
            self.ask(project, before)
            self.known = state
        project.apply(change)
        return self.ask(project, change["files"], before, **self.also)

    def direct(self, project, change, truth):
        files = sorted({one[0] for one in truth["errors"]})
        old = places(self.ask(project, files).found, change)
        project.apply(change)
        asked = self.ask(project, files)
        asked.found = [one for one in asked.found if not places([one], change) & old]
        return asked

    def project(self, project, changes):
        truth = project.truth()
        for change in changes:
            one = truth[key(change)]
            if self.options.direct and not one["errors"]:
                continue
            project.at(change["commit"] + "^")
            asked = (self.direct if self.options.direct else self.usual)(project, change, one)
            row = {"project": project.name, "lang": project.lang, "commit": change["commit"], "what": change["what"], "ms": asked.ms, "mb": asked.mb,
                   **grade(one, asked, change)}
            self.rows.append(row)
            print(line(row), flush=True)


def line(row):
    found, wrong = len(row["found"]), len(row["wrong"])
    text = f"{row['grade']:7} {row['project']:10} {row['commit'][:9]} {row['what']:9} {found:4} of {found + len(row['missed']):3} found, {wrong:2} wrong"
    text += f" {row['ms'] / 1000:6.1f} s {row['mb']:5} MB"
    for name, said in (("other code", "with another code"), ("not judged", "not judged")):
        if row[name]:
            text += f"  {row[name]} {said}"
    return text + (f"  {row['why']}"[:200] if row["why"] else "")


def summary(rows):
    out = []
    for lang, language in LANGUAGES.items():
        part = [row for row in rows if row["lang"] == lang]
        if not part:
            continue
        out.append(f"\n{language}: {len(part)} changes")
        for label, kinds in (("break something", SEEN), ("break nothing", UNSEEN)):
            marks = collections.Counter(row["grade"] for row in part if row["what"] in kinds)
            if marks:
                out.append(f"  {sum(marks.values())} {label}: " + ", ".join(f"{marks[mark]} {mark}" for mark in GRADES if marks[mark]))
        found, missed, wrong = (sum(len(row[name]) for row in part) for name in ("found", "missed", "wrong"))
        out.append(f"  places: {found} of {found + missed} found, {missed} missed, {wrong} wrong")
        times, sizes = sorted(row["ms"] / 1000 for row in part), sorted(row["mb"] for row in part)
        out.append(f"  time: median {statistics.median(times):.1f} s, most {times[-1]:.1f} s, {sum(one <= HOOK_S for one in times)} within {HOOK_S} s")
        out.append(f"  memory: median {statistics.median(sizes):.0f} MB, most {sizes[-1]} MB")
    return "\n".join(out)


def run(options):
    job, base, given = Run(options), pathlib.Path(options.trees), load()
    langs, only = (value.split(",") if value else None for value in (options.lang, options.only))
    chosen = []
    for name, pin in given["projects"].items():
        project = Project(name, base, given)
        changes = [one for one in project.changes if not only or name in only or any(one["commit"].startswith(part) for part in only)]
        if changes and (not langs or pin["lang"] in langs):
            chosen.append((project, changes))
    if not chosen:
        raise SystemExit("no change fits --lang and --only")
    if late := [project.name for project, changes in chosen if not {key(one) for one in changes} <= project.truth().keys()]:
        raise SystemExit(f"This comes first: elsewhere.py prepare --trees {base} {' '.join(late)}")
    if any(project.lang == "dart" for project, _ in chosen):
        os.environ.setdefault("OMA_CODE_DART", compilers.program("dart"))
    for project, changes in chosen:
        with project.taken(), project.learned("run", start="known"):
            job.project(project, changes)
    out = pathlib.Path(options.out or HERE / "results" / "elsewhere.jsonl")
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("".join(json.dumps(row, ensure_ascii=False) + "\n" for row in job.rows), encoding="utf-8")
    print(summary(job.rows))


def main():
    for stream in (sys.stdout, sys.stderr):  # Windows writes its own code page into a pipe
        stream.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    command = {name: commands.add_parser(name) for name in ("prepare", "run", "selftest")}
    for name in ("prepare", "run"):
        command[name].add_argument("--trees", default=str(HERE / "trees" / "elsewhere"))
    command["prepare"].add_argument("projects", nargs="*")
    command["run"].add_argument("--binary", required=True)
    command["run"].add_argument("--also", default="{}")
    command["run"].add_argument("--direct", action="store_true")
    command["run"].add_argument("--limit", type=float, default=60)
    for option in ("lang", "only", "out"):
        command["run"].add_argument(f"--{option}")
    options = parser.parse_args()
    if options.command == "prepare":
        for name in options.projects or load()["projects"]:
            with Project(name, pathlib.Path(options.trees)).taken() as project:
                project.prepare()
    elif options.command == "run":
        run(options)
    else:
        import elsewhere_test
        return elsewhere_test.main()
    return 0


if __name__ == "__main__":
    sys.exit(main())
