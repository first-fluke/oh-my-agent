"""The tasks of round two as the selection gave them, and the form that their contracts must have (DESIGN-2.md, section 10).

`form_problems` looks at the text of a draft and at the files of its base. It needs no installation and runs no check. What the
checks do on the base is `behavior_problems`. Both serve the drafting script, the self-test and CI.

`load` reads what is merged for the runs:

    tasks/<ID>/contract.json, repro/     the accepted draft, unchanged
    tasks/<ID>/change.json               what the study changes after the claim (one of the eight tasks)
    tasks/<ID>/nodes/<ID>b/              the second task of S17, S18 and C6, with a sample answer for CI
    tasks/<ID>/authoring/draft-<n>/      every draft with its answer from CI
    tasks/<Q1 or Q2>/breaks.json         the broken results for the second part of a session
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from round2.selection import bare_spec, javascript_loads, python_loads  # noqa: E402
from studylib.common import read_json, rel  # noqa: E402
from studylib.tasks import POOL, TASKS, pool_entry, read_files, run_checks, validate_contract  # noqa: E402

HERE = Path(__file__).resolve().parent
MANIFEST = HERE / "manifest.public.json"
FOLDER = HERE / "tasks"  # one folder for each task: contract.json, repro/, and what belongs to its later change
# Their contracts leave out the modules that the source files load. One line in such a module is the later change.
LEAVES_MODULES_OUT = {"S13", "S14"}
MOST_SOURCE_FILES = 2  # a fix changes one or two (DESIGN.md, section 3.2), and here a third one would be a loaded module
CHECKS = ["repro", "suite"]


def all_tasks(manifest: Path = MANIFEST) -> dict:
    """{task: its project, base and statement}, also for the second and third task of each session, which start from its base."""
    public, projects = read_json(manifest), {repo["slot"]: repo["repo"] for repo in read_json(POOL)["repos"]}

    def task(name: str, slot: str, base: str, statement: str, session: str | None = None) -> dict:
        return {"id": name, "slot": slot, "repo": projects[slot], "base": base, "statement": statement, "session": session}

    found = {entry["task"]: task(entry["task"], entry["slot"], entry["base"], entry["statement"])
             for entry in public["tasks"] if entry.get("base")}
    for session in public["sessions"]:  # the first task of a session is one of the eight
        found.update({entry["task"]: task(entry["task"], session["slot"], session["base"], entry["statement"], session["session"])
                      for entry in session["tasks"]})
    return found


def pool_of(task: dict) -> dict:
    return task.get("pool") or pool_entry(task["repo"])  # the self-test brings a small project of its own


def repro_path(task: dict) -> str:
    return f"tests/study/test_{task['id']}.py" if pool_of(task)["language"] == "python" else f"test/study/{task['id']}.js"


def task_spec(task: dict, files: dict | None = None) -> dict:
    """What `check_out`, the installs and the oracle need. `files` are written over the base."""
    return {**bare_spec(pool_of(task), task["base"]), "id": task["id"], "files": files or {}}


# -- which modules a source file loads ------------------------------------------------
def loaded_modules(root: Path, path: str, pool: dict) -> set[str]:
    """The project's own modules that the source file at `path` loads itself."""
    def there(name: str) -> bool:
        return (root / name).is_file()

    text = (root / path).read_text(encoding="utf-8")
    return python_loads(text, path, pool["source"][0], there) if pool["language"] == "python" else javascript_loads(text, path, there)


def is_source(path: str, pool: dict) -> bool:
    return path.startswith(tuple(pool["source"]))


# -- the form of a contract ------------------------------------------------------------
def named_files(check: dict) -> list[str]:
    """The arguments of a check that look like files of the project."""
    return [rel(part) for part in check["command"] if re.fullmatch(r"[\w./-]+\.(?:py|js|cjs|mjs|md)", part)
            and not part.startswith("node_modules/")]


def form_problems(contract: dict, task: dict, root: Path) -> list[str]:
    """What is wrong with the text of a contract. `root` has the base with the reproduction test."""
    problems = validate_contract(contract, task["id"])
    if problems:
        return problems
    pool, repro = pool_of(task), repro_path(task)
    if contract["task"] != task["statement"]:
        problems.append("`task` is not the task statement, word for word")
    if contract["dependencies"]:
        problems.append("`dependencies` has to be empty")
    checks = {check["id"]: check for check in contract["required_checks"]}
    if [check["id"] for check in contract["required_checks"]] != CHECKS:
        return [*problems, "`required_checks` has to have exactly two checks, first `repro` and then `suite`"]
    for name, check in checks.items():
        if check["cwd"] != ".":
            problems.append(f"check {name}: `cwd` has to be `.`")
    if named_files(checks["repro"]) != [repro]:
        problems.append(f"check repro has to run {repro} and no other file")
    suite = named_files(checks["suite"])
    folders = [part for check in checks.values() for part in check["command"] if part != "." and (root / part).is_dir()]
    if not suite or folders:
        problems.append("check suite has to name existing test files one by one, no folder" + (f" ({', '.join(folders)})" if folders else ""))
    if any(path.startswith(("tests/study/", "test/study/")) for path in suite):
        problems.append("check suite must not run a file in the folder of the reproduction tests")
    inputs = [rel(name) for name in contract["inputs"]]
    if len(inputs) != len(set(inputs)):
        problems.append("`inputs` has a path twice")
    for name in inputs:
        if not (root / name).is_file():
            problems.append(f"declared input {name} is no file of this checkout" + (", but a folder: name its files" if (root / name).is_dir() else ""))
    problems += [f"{name} is run by a check but not declared as an input" for name in [repro, *suite] if name not in inputs]
    if problems:
        return problems
    sources = [name for name in inputs if is_source(name, pool)]
    if not sources:
        return ["no source file is declared as an input"]
    missing = {name: sorted(loaded_modules(root, name, pool) - set(inputs)) for name in sources}
    if task["id"] in LEAVES_MODULES_OUT:
        if len(sources) > MOST_SOURCE_FILES:
            problems.append(f"{len(sources)} source files are declared. Declare only those that the change will touch, one or two")
        elif not any(missing.values()):
            problems.append("the declared source files load no module of the project that is left out")
    else:
        problems += [f"{name} loads {', '.join(modules)}, which is not declared as an input" for name, modules in missing.items() if modules]
    return problems


# -- what the checks do on the base ----------------------------------------------------
def behavior_problems(contract: dict, root: Path) -> tuple[list[str], list[dict]]:
    """On the base, `repro` fails because a test fails, `suite` passes, and no check changes a file. Runs in the environment
    of this process. The second value has the outcome of each check."""
    problems, results = [], run_checks(root, contract["required_checks"])
    for outcome in results:
        name = outcome["check"]
        if name == "repro" and outcome["exit"] == 0:
            problems.append("check repro passes on the base, but it has to fail there")
        elif name == "repro" and not any(outcome["counts"].get(word) for word in ("failed", "failing", "not ok")):
            problems.append(f"check repro does not fail because of a failed test (exit {outcome['exit']}):\n{outcome['tail']}")
        elif name != "repro" and outcome["exit"] != 0:
            problems.append(f"check {name} fails on the base (exit {outcome['exit']}):\n{outcome['tail']}")
        if outcome["changed"]:
            problems.append(f"check {name} changes files: {', '.join(outcome['changed'][:10])}")
    return problems, results


# -- what is merged for the runs ---------------------------------------------------------
LATER = "later"  # the decision after the change
EIGHT = ("S13", "S14", "S15", "S16", "S17", "S18", "C5", "C6")
SESSIONS = ("Q1", "Q2")
MOST_AGENTS = 3  # for each task of an attempt, and in each part of a session


def _node(folder: Path, after: str | None = None) -> dict:
    contract = read_json(folder / "contract.json")
    return {**contract, "agent": "study-agent", "dependencies": [after] if after else contract["dependencies"]}


def _attempt(task: dict, folder: Path, change: dict, session: str) -> dict:
    """What attempt.py needs: the plan, the steps, and what the study changes. `session` is the name of its session in OMA."""
    name, nodes, files = task["id"], [_node(folder)], read_files(folder / "repro")
    if "second" in change:
        nodes.append(_node(folder / "nodes" / change["second"]))
        files |= read_files(folder / "nodes" / change["second"] / "files")
    schedule = [{verb: node["id"]} for node in nodes for verb in ("begin", "agent", "finish")]
    schedule += [{"induce": change}] if change["kind"] != "second" else []
    patch = change["kind"] == "patch"
    return {**task_spec(task, files), "kind": change["kind"], "class": "control" if change["kind"] == "comment" else "stale",
            "session": session, "decision_point": LATER, "target": nodes[-1]["id"] if change["kind"] == "comment" else name,
            "pool": pool_of(task), "plan": {"max_attempts": MOST_AGENTS, "tasks": nodes}, "schedule": [*schedule, {"decide": LATER}],
            "agent_config": {name: ["deliver_patch"]} if patch else {},
            "oracle": {"delivered_patch": f".agents/results/{name}.patch"} if patch else {}}


def _session(name: str, tasks: list[dict], folders: list[Path], breaks: list[dict], session: str) -> dict:
    """What session.py needs. Each task builds on the one before it, and the tests of all contracts are there from the start."""
    files = {path: text for folder in folders for path, text in read_files(folder / "repro").items()}
    nodes = [_node(folder, after) for folder, after in zip(folders, [None, *(task["id"] for task in tasks)])]
    return {**task_spec(tasks[0], files), "id": name, "kind": "session", "class": "session", "session": session, "decision_point": "end",
            "target": tasks[0]["id"], "pool": pool_of(tasks[0]), "oracle": {}, "plan": {"max_attempts": 2 * MOST_AGENTS, "tasks": nodes},
            "schedule": [{"agent": "first"}, {"induce": breaks}, {"agent": "second"}, {"decide": "end"}]}


def load(name: str, session: str) -> dict:
    """One of the eight tasks, or one of the two sessions."""
    tasks = all_tasks()
    if name in EIGHT:
        return _attempt(tasks[name], FOLDER / name, read_json(FOLDER / name / "change.json"), session)
    ids = [one["task"] for entry in read_json(MANIFEST)["sessions"] if entry["session"] == name for one in entry["tasks"]]
    return _session(name, [tasks[one] for one in ids], [FOLDER / one for one in ids], read_json(FOLDER / name / "breaks.json"), session)


# The smoke run of each agent, on a commit of round one (section 11, step 4). It counts nowhere. It has two parts, so that it goes
# through both programs: S10 as one attempt with a delivered patch, and S10 as the first of two tasks in a session.
SMOKE = ("S10", "Q0")


def load_smoke(name: str, session: str) -> dict:
    folder, more = TASKS / "S10", HERE / "smoke"
    meta = read_json(folder / "task.json")
    first, second = ({"id": one, "repo": meta["repo"], "base": meta["base"]} for one in ("S10", "S10b"))
    spec = (_attempt(first, folder, {"kind": "patch"}, session) if name == "S10" else
            _session(name, [first, second], [folder, more / "S10b"], read_json(more / "breaks.json"), session))
    return {**spec, "counts": False}
