#!/usr/bin/env python3
"""Which upstream commits become the tasks of round two (DESIGN-2.md, section 9 and Amendment 1).

  list    the 24 newest commits of each project that fit, by round one's rule and from metadata only, without those that
          round one has used
  confirm upstream's tests as the oracle runs them: they fail on the base, and they pass with the fix's source files
  assign  the two sessions choose three commits each, then every other task takes the newest free commit that fits
  replace one commit is dropped after its third draft; its task or session chooses again, and nothing else moves

Between `list` and `assign`, round one's own check (tasks/select/verify_candidates.py) runs unchanged. A commit is confirmed
if both checks say yes.

This runs in CI only (`study-round-2.yml`). It prints the base and the subject line of the chosen commits, and for all others
the base and pass or fail. Diffs, names of upstream's tests and their output are never printed. What names a fix goes into
manifest.sealed.json, which stays an artifact of the run until the contracts are merged. Only its hash is committed.
"""
from __future__ import annotations

import argparse
import ast
import posixpath
import re
import sys
from datetime import datetime
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from oracle import oracle  # noqa: E402
from round2 import merged  # noqa: E402
from studylib.common import git, read_json, remove_tree, sha256_file, write_json  # noqa: E402
from studylib.tasks import PIP_AS_OF_BASE, TASKS, check_out, pool_entry  # noqa: E402
from tasks.select.heldout_files import (  # noqa: E402
    Stopped, changed_files, check_task, heldout_files, result_line, step, write_changes)
from tasks.select.select import classify, commits, qualifies  # noqa: E402

HERE = Path(__file__).resolve().parent
POOL = TASKS / "select" / "pool.json"
LOT = HERE / "lot.json"
NEWEST = 24
PACKAGING, HUMANIZE, SEMVER, PICOMATCH = "RA", "RB", "RC", "RD"
# The tasks in the order of DESIGN-2.md, section 3, and the projects that can give their commit. If the first one has none
# left, the other one in the same language takes the task (section 9.2 and Amendment 2).
TASK_SLOTS = {"S13": [HUMANIZE, PACKAGING], "S14": [PICOMATCH, SEMVER], "S15": [PACKAGING, HUMANIZE], "S16": [SEMVER, PICOMATCH],
              "S17": [PACKAGING, HUMANIZE], "S18": [PICOMATCH, SEMVER], "C5": [SEMVER, PICOMATCH], "C6": [HUMANIZE, PACKAGING]}
FIRST_OF_SESSION = {PICOMATCH: "S18", PACKAGING: "S17", HUMANIZE: "C6"}
EVERY_COMMIT_FITS = {"S15", "S16"}


# -- the lot (section 9.3) ----------------------------------------------------------
def drawn_project(lot: Path = LOT) -> str:
    digit = read_json(lot)["pulse"]["outputValue"][0].upper()
    return PACKAGING if digit in "01234567" else HUMANIZE


def session_projects(drawn: str) -> dict:
    """{session: its projects, the first choice first}."""
    other = PACKAGING if drawn == HUMANIZE else HUMANIZE
    return {"Q1": [PICOMATCH, other], "Q2": [drawn, other]}


# -- list -----------------------------------------------------------------------------
def used_in_round_one() -> set[str]:
    return {entry["fix"] for entry in read_json(TASKS / "manifest.sealed.json")["tasks"]}


def exists(clone: Path, commit: str, path: str) -> bool:
    return git(clone, "cat-file", "-e", f"{commit}:{path}", check=False)["exit"] == 0


def candidates_of(clone: Path, repo: dict, cutoff: str, used: set[str]) -> tuple[list[dict], str]:
    """The project's candidates, the newest first, and the line for the log."""
    fitting = [c for c in commits(clone, cutoff) if qualifies(c, repo)][:NEWEST]
    found, lost_a_test = [], 0
    for commit in fitting:
        if commit["sha"] in used:
            continue
        named = {kind: [f["path"] for f in commit["files"] if classify(f["path"], repo) == kind] for kind in ("source", "test")}
        # Round one's check copies the test files from the fix. It has no answer for a commit that renames or deletes one.
        if not all(exists(clone, commit["sha"], path) for path in named["test"]):
            lost_a_test += 1
            continue
        found.append({"slot": repo["slot"], "repo": repo["repo"], "sha": commit["sha"], "base": commit["parents"][0],
                      "date": commit["date"], "subject": commit["subject"], "source_files": named["source"],
                      "test_files": named["test"], "upstream_windows_ci": None})
    return found, (f"{repo['slot']}: {len(fitting)} commits fit, {sum(c['sha'] in used for c in fitting)} used in round one, "
                   f"{lost_a_test} renamed or deleted a test file, {len(found)} candidates")


def stage_list(pool: dict, cutoff: str, work: Path, out: Path) -> None:
    used = used_in_round_one()
    for repo in pool["repos"]:
        clone = work / repo["slot"]
        remove_tree(clone)
        git(work, "clone", "-q", "--single-branch", repo["repo"], str(clone))
        found, line = candidates_of(clone, repo, cutoff, used)
        print(line)
        # One file for each project, in the form of round one, so that its script can take them one by one.
        write_json(out / f"candidates-{repo['slot']}.json", {"cutoff": cutoff, "candidates": found})


# -- confirm ----------------------------------------------------------------------------
def bare_spec(repo: dict, base: str) -> dict:
    """What the oracle needs to set up a commit that is no task yet. The installs are those of the runs (Amendment 12)."""
    python = repo["language"] == "python"
    return {"id": "candidate", "repo": repo["repo"], "package": repo["package"], "language": repo["language"],
            "upstream_base": base, "files": {}, "env": {"PYTHONPATH": "src"} if python else {},
            "environment": [*(PIP_AS_OF_BASE if python else []), *repo["install"]], "plan": {"tasks": [{"inputs": []}]}}


def stage_confirm(repo: dict, candidates: list[dict], work: Path, out: Path) -> None:
    results = []
    for candidate in candidates:
        for _ in range(2):  # once more after a stop, which can be a download that failed
            remove_tree(work / "commit")
            ok, line = result_line(f"{repo['slot']} base {candidate['base'][:12]}", lambda: check_task(
                bare_spec(repo, candidate["base"]), repo, candidate, work / "commit"))
            if " stopped " not in line:
                break
        print(line, flush=True)
        results.append({"sha": candidate["sha"], "ok": ok, "stopped": " stopped " in line})
    remove_tree(work / "commit")
    write_json(out / f"confirmed-{repo['slot']}.json", {"results": results})


# -- what fits which task (section 9.2, Amendment 1) -----------------------------------
def _type_checking(node: ast.AST) -> bool:
    return isinstance(node, ast.If) and "TYPE_CHECKING" in ast.unparse(node.test)


def _statements(tree: ast.AST):
    """Every node that runs, without what only a type checker reads."""
    waiting = [tree]
    while waiting:
        node = waiting.pop()
        yield node
        children = node.orelse if _type_checking(node) else ast.iter_child_nodes(node)
        waiting.extend(children)


def python_loads(text: str, path: str, package_dir: str, there) -> set[str]:
    """The project's own modules that the source file at `path` imports. `there(path)` says whether a file exists."""
    root, package = posixpath.split(package_dir.rstrip("/"))
    named = []
    for node in _statements(ast.parse(text)):
        if isinstance(node, ast.ImportFrom):
            if node.level:
                folder = path
                for _ in range(node.level):
                    folder = posixpath.dirname(folder)
            elif (node.module or "").split(".")[0] == package:
                folder = root
            else:
                continue
            module = posixpath.join(folder, *(node.module or "").split(".")) if node.module else folder
            named += [module, *(posixpath.join(module, alias.name) for alias in node.names)]
        elif isinstance(node, ast.Import):
            named += [posixpath.join(root, *alias.name.split(".")) for alias in node.names if alias.name.split(".")[0] == package]
    found = {file for module in named for file in (f"{module}.py", f"{module}/__init__.py") if there(file)}
    return found - {path, f"{package_dir.rstrip('/')}/__init__.py"}


JS_LOAD = re.compile(r"""(?:\brequire\(\s*|\bfrom\s+|\bimport\s+|\bimport\(\s*)['"](\.{1,2}(?:/[^'"]*)?)['"]""")


def javascript_loads(text: str, path: str, there) -> set[str]:
    """The project's own modules that the source file at `path` loads."""
    found = set()
    for name in JS_LOAD.findall(text):
        name = posixpath.normpath(posixpath.join(posixpath.dirname(path), name))
        files = [posixpath.normpath(file) for file in (name, f"{name}.js", f"{name}/index.js")]
        found.add(next((file for file in files if file.endswith(".js") and there(file)), None))
    return found - {path, None}


def public_function(text: str) -> bool:
    return any(isinstance(node, ast.FunctionDef) and not node.name.startswith("_") for node in ast.parse(text).body)


def fits(task: str, commit: dict, clone: Path, repo: dict) -> bool:
    """Whether the commit can become this task, from its source files as they are on its base."""
    if task in EVERY_COMMIT_FITS:
        return True
    for path in commit["source_files"]:
        if not exists(clone, commit["base"], path):
            continue
        text = git(clone, "show", f"{commit['base']}:{path}")["stdout"]

        def there(name: str) -> bool:
            return exists(clone, commit["base"], name)

        if repo["language"] == "python":
            loaded = python_loads(text, path, repo["source"][0], there)
        else:
            loaded = javascript_loads(text, path, there)
        # A module that the fix changes itself is no other module: the contract names the files to be changed.
        if loaded - set(commit["source_files"]) and (task != "C6" or public_function(text)):
            return True
    return False


# -- whether three fixes go together (section 9.2, step 1) ------------------------------
def go_together(repo: dict, three: list[dict], work: Path) -> dict | None:
    """`three` has the oldest commit first. The states after each fix, or None if the three do not go together."""
    base, fixes = three[0]["base"], [commit["sha"] for commit in three]
    upstream = work / "fixes"
    step("fetching the fixes", merged.fetch_all, repo["repo"], base, fixes, upstream)
    after = step("merging the fixes", merged.states, upstream, base, fixes, repo)
    if after is None:
        return None
    heldout = [heldout_files(upstream, before, state, repo) for before, state in zip([base, *after], after)]
    if not all(files["tests"] for files in heldout):
        return None
    spec, project = bare_spec(repo, base), work / "project"
    step("preparing the base", check_out, spec, project)
    environment = step("installing", oracle.prepare, project, base, spec, work / "oracle-env")

    def passes(state: str | None, tests: dict) -> bool:
        """One fix's tests on a clean copy of the base with the source files of `state`."""
        copy = oracle.clean_copy(project, base, None, None, work / "copy", environment)
        if state:
            write_changes(copy, changed_files(upstream, base, state))
        outcome = oracle.check_b(copy, tests, environment, regenerate=False)
        remove_tree(copy)
        if outcome["exit"] is None:
            raise Stopped("running the tests")
        return outcome["ok"]

    for number, (before, state) in enumerate(zip([None, *after], after)):
        # The fix's own tests, first without its source files, then with them. Then those of the fixes before it.
        if passes(before, heldout[number]) or not all(passes(state, tests) for tests in heldout[number::-1]):
            return None
    return {"base": base, "fixes": fixes, "heldout_tests": [files["tests"] for files in heldout],
            "trees": [git(upstream, "rev-parse", f"{state}^{{tree}}")["stdout"].strip() for state in after]}


def choose_three(repo: dict, free: list[dict], clone: Path, work: Path) -> dict | None:
    """The newest three commits in a row that go together, as {"commits": the oldest first, "sealed": ...}."""
    for start in range(len(free) - 2):
        three = free[start:start + 3][::-1]
        name = f"{repo['slot']} three commits from base {three[0]['base'][:12]}"
        sealed = None
        if fits(FIRST_OF_SESSION[repo["slot"]], three[0], clone, repo):
            sealed = _tried_twice(name, repo, three, work / "three")
        print(f"{name}: {'pass' if sealed else 'fail'}", flush=True)
        if sealed:
            return {"commits": three, "sealed": sealed}
    return None


def _tried_twice(name: str, repo: dict, three: list[dict], work: Path) -> dict | None:
    """A stop, for example a download that failed, decides nothing. After the second one, somebody has to look into it."""
    for last in (False, True):
        remove_tree(work)
        try:
            return go_together(repo, three, work)
        except Stopped as stopped:
            if last:
                raise SystemExit(f"{name}: stopped while {stopped}") from None
        finally:
            remove_tree(work)


# -- assign -----------------------------------------------------------------------------
def moment(commit: dict) -> datetime:
    return datetime.fromisoformat(commit["date"])


def confirmed_lists(pool: dict, folder: Path) -> dict:
    """{slot: its confirmed commits, the newest first}, from the files of `list` and of both checks."""
    lists = {}
    for slot in (repo["slot"] for repo in pool["repos"]):
        candidates = read_json(folder / f"candidates-{slot}.json")["candidates"]
        # Round one's script writes one file for each run, and one for each project comes from here.
        verified = {r["sha"]: r["qualified"] for r in read_json(folder / f"verified-{slot}.json")["results"]}
        as_oracle = {r["sha"]: r["ok"] for r in read_json(folder / f"confirmed-{slot}.json")["results"]}
        missing = [c for c in candidates if c["sha"] not in verified or c["sha"] not in as_oracle]
        if missing:
            raise SystemExit(f"{slot}: {len(missing)} candidates have no result")
        # `sorted` keeps the order of `git log` for commits of the same second.
        lists[slot] = sorted((c for c in candidates if verified[c["sha"]] and as_oracle[c["sha"]]), key=moment, reverse=True)
        print(f"{slot}: {len(lists[slot])} of {len(candidates)} candidates confirmed")
    return lists


class Assignment:
    """Who has which commit. `held` maps a task to its commit, `sessions` a session to its three."""

    def __init__(self, pool: dict, lists: dict, clones: Path, work: Path, *, together=choose_three, fitting=fits):
        """`together` and `fitting` are the two rules of section 9.2. The self-test gives its own."""
        self.repos = {repo["slot"]: repo for repo in pool["repos"]}
        self.lists, self.clones, self.work, self.together, self.fitting = lists, clones, work, together, fitting
        self.held, self.sessions, self.dropped = {}, {}, []

    def free(self, slot: str) -> list[dict]:
        taken = {commit["sha"] for commit in [*self.held.values(), *self.dropped]}
        return [commit for commit in self.lists[slot] if commit["sha"] not in taken]

    def session(self, name: str, slots: list[str]) -> None:
        for slot in slots:
            if any(session["slot"] == slot for session in self.sessions.values()):
                continue
            found = self.together(self.repos[slot], self.free(slot), self.clones / slot, self.work)
            if found:
                tasks = [FIRST_OF_SESSION[slot], f"{name}T2", f"{name}T3"]
                self.held.update(zip(tasks, found["commits"]))
                self.sessions[name] = {"slot": slot, "tasks": tasks, **found["sealed"]}
                return

    def single(self, task: str) -> None:
        for slot in TASK_SLOTS[task]:
            found = next((c for c in self.free(slot) if self.fitting(task, c, self.clones / slot, self.repos[slot])), None)
            if found:
                self.held[task] = found
                return

    def all(self, drawn: str) -> None:
        for name, slots in session_projects(drawn).items():
            self.session(name, slots)
        for task in TASK_SLOTS:
            if task not in self.held:
                self.single(task)

    def replace(self, task: str, drawn: str) -> None:
        """The task's commit is dropped. Its session chooses three again, or the task takes the next commit."""
        self.dropped.append({**self.held[task], "task": task})
        name = next((name for name, session in self.sessions.items() if task in session["tasks"]), None)
        if name is None:
            del self.held[task]
            self.single(task)
            return
        for member in self.sessions.pop(name)["tasks"]:
            del self.held[member]
        self.session(name, session_projects(drawn)[name])
        for left in TASK_SLOTS:  # only if the session has moved to another project, or if no three commits are left
            if left not in self.held:
                self.single(left)


def public_manifest(assignment: Assignment, cutoff: str, lot: Path) -> dict:
    def entry(task: str) -> dict:
        commit = assignment.held.get(task)
        return {"task": task, "status": "unfilled"} if commit is None else {
            "task": task, "slot": commit["slot"], "repo": commit["repo"], "base": commit["base"], "statement": commit["subject"]}

    pulse = read_json(lot)["pulse"]
    return {
        "cutoff": cutoff,
        "lot": {"pulse": pulse["uri"], "output_value": pulse["outputValue"], "q2_drawn": drawn_project(lot)},
        "tasks": [entry(task) for task in TASK_SLOTS],
        # Every task of a session starts from the base of the first one. `own_parent` is where upstream made the fix.
        "sessions": [{"session": name, "slot": session["slot"], "base": session["base"],
                      "tasks": [{"task": task, "statement": assignment.held[task]["subject"],
                                 "own_parent": assignment.held[task]["base"]} for task in session["tasks"]]}
                     for name, session in sorted(assignment.sessions.items())],
        "confirmed": {slot: len(commits_) for slot, commits_ in assignment.lists.items()},
        "dropped": [{"task": c["task"], "slot": c["slot"], "base": c["base"], "statement": c["subject"]}
                    for c in assignment.dropped]}


def sealed_manifest(assignment: Assignment) -> dict:
    kept = ("slot", "tasks", "base", "fixes", "heldout_tests", "trees")
    return {
        "tasks": [{"task": task, "slot": c["slot"], "base": c["base"], "fix": c["sha"],
                   "heldout_tests": sorted(c["test_files"])}
                  for task, c in sorted(assignment.held.items()) if task in TASK_SLOTS],
        "sessions": [{"session": name, **{key: session[key] for key in kept}}
                     for name, session in sorted(assignment.sessions.items())],
        "dropped": [{"task": c["task"], "fix": c["sha"]} for c in assignment.dropped]}


def write_manifests(assignment: Assignment, cutoff: str, lot: Path, out: Path) -> None:
    public = public_manifest(assignment, cutoff, lot)
    write_json(out / "manifest.public.json", public)
    write_json(out / "manifest.sealed.json", sealed_manifest(assignment))
    digest = sha256_file(out / "manifest.sealed.json")
    (out / "manifest.sealed.sha256").write_text(digest + "\n", encoding="utf-8")
    for entry in public["tasks"]:
        print(f"{entry['task']} {entry['slot']} base {entry['base']} | {entry['statement']}" if "base" in entry
              else f"{entry['task']} unfilled")
    for session in public["sessions"]:
        for entry in session["tasks"]:
            print(f"{session['session']} {session['slot']} base {session['base'][:12]} {entry['task']} | {entry['statement']}")
    print(f"sealed manifest: sha256 {digest}")


def clone_all(pool: dict, work: Path) -> Path:
    for repo in pool["repos"]:
        clone = work / "clones" / repo["slot"]
        if not clone.exists():
            clone.parent.mkdir(parents=True, exist_ok=True)
            git(work, "clone", "-q", "--single-branch", repo["repo"], str(clone))
    return work / "clones"


def restore(assignment: Assignment, manifest: Path, committed_hash: Path = HERE / "manifest.sealed.sha256") -> None:
    """The assignment as it was, from the sealed manifest whose hash is committed."""
    if sha256_file(manifest) != committed_hash.read_text(encoding="utf-8").strip():
        raise SystemExit("the sealed manifest does not have the hash that is committed")
    sealed = read_json(manifest)
    by_sha = {commit["sha"]: commit for commits_ in assignment.lists.values() for commit in commits_}
    assignment.held = {entry["task"]: by_sha[entry["fix"]] for entry in sealed["tasks"]}
    for session in sealed["sessions"]:
        name = session["session"]
        assignment.sessions[name] = {key: value for key, value in session.items() if key != "session"}
        assignment.held.update({task: by_sha[fix] for task, fix in zip(session["tasks"], session["fixes"])})
    assignment.dropped = [{**by_sha[entry["fix"]], "task": entry["task"]} for entry in sealed["dropped"]]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("stage", choices=["list", "confirm", "assign", "replace"])
    parser.add_argument("--cutoff", help="YYYY-MM-DD, the day of the run in UTC")
    parser.add_argument("--slot", help="confirm: the project (RA, RB, RC, RD)")
    parser.add_argument("--results", type=Path, help="the folder with the files of the stages before")
    parser.add_argument("--previous", type=Path, help="replace: the sealed manifest of the run before")
    parser.add_argument("--task", help="replace: the task whose commit is dropped")
    parser.add_argument("--lot", type=Path, default=LOT)
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    work, out, pool = args.work.resolve(), args.out.resolve(), read_json(POOL)
    work.mkdir(parents=True, exist_ok=True)
    out.mkdir(parents=True, exist_ok=True)
    if args.stage == "list":
        if not re.fullmatch(r"\d{4}-\d\d-\d\d", args.cutoff or ""):
            parser.error("list needs --cutoff YYYY-MM-DD")
        stage_list(pool, args.cutoff, work, out)
        return 0
    if args.stage == "confirm":
        repo = next(repo for repo in pool["repos"] if repo["slot"] == args.slot)
        stage_confirm(pool_entry(repo["repo"]), read_json(args.results / f"candidates-{args.slot}.json")["candidates"], work, out)
        return 0
    assignment = Assignment(pool, confirmed_lists(pool, args.results), clone_all(pool, work), work)
    if args.stage == "assign":
        assignment.all(drawn_project(args.lot))
    else:
        restore(assignment, args.previous)
        if args.task not in assignment.held:
            parser.error("replace needs --task with a task that has a commit")
        assignment.replace(args.task, drawn_project(args.lot))
    cutoff = read_json(args.results / f"candidates-{PACKAGING}.json")["cutoff"]
    write_manifests(assignment, cutoff, args.lot, out)
    return 0


if __name__ == "__main__":
    sys.exit(main())
