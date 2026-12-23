"""Study task definitions: loader, validation and base-commit checks (DESIGN.md §3.3–§3.6, §10).

A task directory `tasks/<ID>/` holds:

- `contract.json`: the drafting session's contract for the target node, unchanged;
- `repro/`: the drafting session's reproduction test, mirrored at its repository path;
- `authoring/`: the drafting session's transcript, result record and notes;
- `task.json`: everything else, written by the orchestrator: repository, base, prompt
  configuration, environment, authored extra nodes, inductions, schedule and decision point;
- `induction/`: the induction material referenced by `task.json`;
- `nodes/<node>/`: authored extra nodes (S4, S7, C3), each with `contract.json` and `files/`.

Probes (`P1`–`P5`) have only `task.json` and `induction/`; they reuse a task's contract
through `"contract": "../<ID>/contract.json"` plus explicit `contract_overrides`.
"""
from __future__ import annotations

import copy
import json
import os
import re
import sys
from datetime import datetime, timezone
from pathlib import Path

from .common import STUDY_ROOT, git, prepare_repo, read_json, rel, run, tree_digest

TASKS = STUDY_ROOT / "tasks"
POOL = TASKS / "select" / "pool.json"
CONTRACT_KEYS = {"id", "task", "acceptance_criteria", "required_checks", "inputs", "dependencies", "retry_policy"}
KINDS = {"D1", "D2"}
# pip takes a cutoff date since 26.0. First a pinned pip that knows it, then the newest pip as of the base,
# because pip carries a copy of `packaging` (Amendment 12).
PIP_AS_OF_BASE = [["python", "-m", "pip", "install", "-q", "pip==26.0"],
                  ["python", "-m", "pip", "install", "-q", "--upgrade", "pip"]]


def pool_entry(repo: str) -> dict:
    return next(r for r in read_json(POOL)["repos"] if r["repo"].rstrip("/") == repo.rstrip("/"))


def read_files(directory: Path) -> dict:
    """{repository path: text} for every file under `directory` (LF line endings kept as written)."""
    if not directory.is_dir():
        return {}
    return {rel(str(p.relative_to(directory))): p.read_bytes().decode("utf-8")
            for p in sorted(directory.rglob("*")) if p.is_file()}


def validate_contract(contract: dict, task_id: str | None = None) -> list[str]:
    """Structural validation of one contract (the harness plan entry, without `agent`)."""
    problems = []
    if not isinstance(contract, dict):
        return ["contract is not a JSON object"]
    missing = CONTRACT_KEYS - set(contract)
    extra = set(contract) - CONTRACT_KEYS - {"required_decisions"}
    if missing:
        problems.append(f"missing keys: {sorted(missing)}")
    if extra:
        problems.append(f"unexpected keys: {sorted(extra)}")
    if task_id and contract.get("id") != task_id:
        problems.append(f"id is {contract.get('id')!r}, expected {task_id!r}")
    criteria = contract.get("acceptance_criteria") or []
    ids = [c.get("id") for c in criteria if isinstance(c, dict)]
    if not ids or len(ids) != len(set(ids)) or any(not c.get("description") for c in criteria):
        problems.append("acceptance_criteria must be non-empty, with unique ids and descriptions")
    checks = contract.get("required_checks") or []
    if not checks:
        problems.append("required_checks is empty")
    check_ids = [c.get("id") for c in checks if isinstance(c, dict)]
    if len(check_ids) != len(set(check_ids)):
        problems.append("check ids are not unique")
    covered = set()
    for check in checks:
        if not isinstance(check, dict):
            problems.append("a check is not an object")
            continue
        command = check.get("command")
        if not (isinstance(command, list) and command and all(isinstance(a, str) and a for a in command)):
            problems.append(f"check {check.get('id')}: command must be a non-empty argv list of strings")
        if not isinstance(check.get("cwd"), str):
            problems.append(f"check {check.get('id')}: cwd must be a string")
        unknown = set(check.get("criteria") or []) - set(ids)
        if unknown or not check.get("criteria"):
            problems.append(f"check {check.get('id')}: criteria {sorted(unknown) or '[]'} do not name acceptance criteria")
        covered |= set(check.get("criteria") or [])
    if set(ids) - covered:
        problems.append(f"criteria without a check: {sorted(set(ids) - covered)}")
    inputs = contract.get("inputs")
    if not (isinstance(inputs, list) and inputs and all(isinstance(i, str) and i for i in inputs)):
        problems.append("inputs must be a non-empty list of paths")
    if not isinstance(contract.get("dependencies"), list):
        problems.append("dependencies must be a list")
    if contract.get("retry_policy") != "safe":
        problems.append("retry_policy must be 'safe' (DESIGN.md §3.3)")
    return problems


def base_date(root: Path, base: str) -> str:
    """When the base commit was made, ISO 8601 in UTC."""
    seconds = int(git(root, "show", "-s", "--format=%ct", base)["stdout"])
    return datetime.fromtimestamp(seconds, timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def install_as_of_base(spec: dict, root: Path) -> None:
    """From here on npm and pip take only what was released before the task's base commit.

    A release of the task's own package that is newer than the base may contain the fix, and the tools that
    the install brings in depend on some of these packages. The cutoff is part of the task's environment, so
    one rule covers the install commands, their build dependencies, the oracle's own install and whatever the
    agent installs. It also keeps the dependencies the same from the first run to the last (Amendment 12).
    """
    date = base_date(root, spec["upstream_base"])
    spec["env"] = {**spec.get("env", {}), "npm_config_before": date, "PIP_UPLOADED_PRIOR_TO": date}


def check_out(spec: dict, root: Path, source: str | None = None) -> None:
    """The task's base with its own files at `root`, and the cutoff date for every install."""
    prepare_repo(root, spec["repo"], spec["upstream_base"], spec["files"], source=source)
    install_as_of_base(spec, root)


def _node(contract: dict) -> dict:
    return {**copy.deepcopy(contract), "agent": "study-agent"}


def _deep_update(target: dict, overrides: dict) -> dict:
    for key, value in overrides.items():
        target[key] = value
    return target


def load_task(task_dir: Path, *, session: str | None = None) -> dict:
    """Build the harness spec (harness/run_task.py) for one task or probe directory."""
    task_dir = Path(task_dir).resolve()
    meta = read_json(task_dir / "task.json")
    contract_path = (task_dir / meta.get("contract", "contract.json")).resolve()
    target = _deep_update(_node(read_json(contract_path)), meta.get("contract_overrides", {}))
    files = read_files(contract_path.parent / "repro")
    nodes = [target]
    for extra in meta.get("extra_nodes", []):
        node_dir = task_dir / extra
        nodes.append(_node(read_json(node_dir / "contract.json")))
        files.update(read_files(node_dir / "files"))
    pool = pool_entry(meta["repo"])

    def resolve(spec):
        """Induction entries name a JSON file under the task directory, or are inline."""
        if isinstance(spec, str):
            loaded = read_json(task_dir / spec)
            if loaded.get("op") == "N":
                loaded = {"op": "N", "files": read_files(task_dir / loaded["files_dir"])}
            return loaded
        return spec

    schedule = []
    for step in meta["schedule"]:
        (verb, arg), = step.items()
        schedule.append({verb: resolve(arg)} if verb == "induce" else step)
    return {
        "id": meta["id"], "kind": meta["kind"], "class": meta["class"],
        "decision_point": meta["decision_point"], "target": meta.get("target", target["id"]),
        # Whose fix the held-out files come from: the task itself, or the task a probe is based on.
        "sealed_task": meta.get("probe_of", meta["id"]),
        "session": session or f"study-{meta['id'].lower()}",
        "repo": meta["repo"], "package": pool["package"], "upstream_base": meta["base"], "language": pool["language"],
        "files": files, "base_mutations": [resolve(m) for m in meta.get("base_mutations", [])],
        # The repository's install commands (pool.json), then the task's own (P3 installs its formatter).
        # The project and the oracle both run all of them.
        "environment": [*(PIP_AS_OF_BASE if pool["language"] == "python" else []), *pool["install"],
                        *meta.get("setup", [])],
        "env": meta.get("env", {}),
        "plan": {"max_attempts": 3, "tasks": nodes}, "schedule": schedule,
        "agent_config": meta.get("agent_config", {}), "narrow_check": meta.get("narrow_check", []),
        "oracle": meta.get("oracle", {}), "expected": meta.get("expected", {}),
    }


def validate_task(task_dir: Path) -> list[str]:
    """Validate a task directory against the loader (no repository access)."""
    task_dir = Path(task_dir)
    problems = []
    try:
        meta = read_json(task_dir / "task.json")
        spec = load_task(task_dir)
    except Exception as error:  # noqa: BLE001 - reported, not raised
        return [f"does not load: {type(error).__name__}: {error}"]
    for node in spec["plan"]["tasks"]:
        node = {k: v for k, v in node.items() if k != "agent"}
        problems += [f"{node.get('id')}: {p}" for p in validate_contract(node)]
    if meta["decision_point"] not in KINDS:
        problems.append("decision_point must be D1 or D2")
    node_ids = {n["id"] for n in spec["plan"]["tasks"]}
    if spec["target"] not in node_ids:
        problems.append(f"target {spec['target']} is not a node")
    for step in spec["schedule"]:
        (verb, arg), = step.items()
        if verb in ("begin", "agent", "finish") and arg not in node_ids:
            problems.append(f"schedule names unknown node {arg}")
        if verb == "decide" and arg not in KINDS:
            problems.append(f"unknown decision point {arg}")
        if verb == "induce" and arg.get("op") not in ("M", "N", "A", "U", "R", "P", "W"):
            problems.append(f"unknown induction {arg.get('op')}")
    if not any(step == {"decide": meta["decision_point"]} for step in meta["schedule"]):
        problems.append("schedule never decides at the task's decision point")
    for node in spec["plan"]["tasks"]:
        for check in node["required_checks"]:
            for arg in check["command"]:
                # A file the node's own task asks the agent to write (C3's sibling) need not be provided.
                if (re.fullmatch(r"(tests?/study/\S+)", arg) and arg not in spec["files"]
                        and f"`{arg}`" not in node.get("task", "")):
                    problems.append(f"{node['id']}: check {check['id']} names {arg}, which no task file provides")
    return problems


def task_environment(spec: dict, work: Path) -> dict:
    """Process environment for a task's checks. Python gets a virtual environment in `work`, first on PATH."""
    env = dict(os.environ, **spec.get("env", {}))
    if spec.get("language") == "python":
        venv = Path(work) / "venv"
        if not venv.exists():
            outcome = run([sys.executable, "-m", "venv", str(venv)], work, timeout=600)
            if outcome["exit"] != 0:
                raise RuntimeError(f"venv creation failed: {outcome['stderr'][-800:]}")
        scripts = venv / ("Scripts" if os.name == "nt" else "bin")
        env.update(PATH=str(scripts) + os.pathsep + env.get("PATH", ""), VIRTUAL_ENV=str(venv),
                   PYTHONUTF8="1", PYTHONIOENCODING="utf-8")
    return env


def counts(output: str) -> dict:
    """Pass/fail counts from a test runner's output (pytest and mocha summaries, TAP lines), nothing else."""
    output = re.sub(r"\x1b\[[0-9;]*m", "", output)
    found = {word: int(number) for number, word in
             re.findall(r"\b(\d+) (passed|failed|errors?|skipped|passing|failing|pending)\b", output)}
    for word in re.findall(r"(?m)^\s*(ok|not ok) \d+\b", output):
        found[word] = found.get(word, 0) + 1
    return found


def run_checks(root: Path, checks: list[dict]) -> list[dict]:
    """Run checks in `root` and report exit status and whether the tree stayed byte-identical."""
    results = []
    for check in checks:
        before = tree_digest(root)
        outcome = run(check["command"], Path(root) / check.get("cwd", "."), timeout=3600)
        after = tree_digest(root)
        changed = sorted(n for n in set(before) | set(after) if before.get(n) != after.get(n))
        results.append({"check": check["id"], "exit": outcome["exit"], "changed": changed,
                        "seconds": outcome["seconds"], "counts": counts(outcome["stdout"] + outcome["stderr"]),
                        "tail": (outcome["stdout"][-1500:] + outcome["stderr"][-1500:]).strip()})
    return results


def dump(value) -> str:
    return json.dumps(value, indent=2, sort_keys=True)
