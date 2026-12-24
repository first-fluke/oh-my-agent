#!/usr/bin/env python3
"""Runtime overhead probe (DESIGN.md §8.2, §8.3). It calls no model and needs no credential.

    python overhead/probe.py --out DIR                          a small matrix on made-up repositories (CI self-test)
    python overhead/probe.py --planned --work DIR --out DIR     the planned matrix on the real repositories

For each repository, check and input scope it measures the wall time of the bare check, and of `oma agent begin`,
`verify --required`, `finish` and `resume --dry-run` around the same check. It also measures the bytes that OMA stores for
one run, and how they grow with the receipts of a run. Every run starts without a record of an earlier one.

The planned matrix (DESIGN.md, "Deviations", 25 December 2026):

- Four task repositories, each as the study sets up its control task: the base with the task's own files, and the packages
  installed. A medium and a large repository: the source code of CPython and Node.js, the two runtimes that the study runs on,
  in the versions of the computer on which the agents work.
- Two checks. One does nothing. The other one, for the task repositories only, is the check `suite` of the control.
- Three input scopes: a few files, one directory, and no declared inputs. Without them OMA hashes every tracked file.
- Ten repetitions. Each goes through all scopes before the next one starts, so a slow phase of the machine meets all alike.

The planned matrix writes `overhead-<system>.json`, with every single time, and the same as tables in `overhead-<system>.md`.
Output is study evidence only under study/evidence/overhead/.
"""
from __future__ import annotations

import argparse
import json
import os
import platform
import statistics
import sys
import tempfile
import time
from dataclasses import dataclass, field
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from harness.run_study import machine  # noqa: E402
from studylib.common import (  # noqa: E402
    STUDY_ROOT, commit_all, discard, git, init_repo, last_json, new_repository, oma_argv, oma_env, rel, run, write_json, write_text,
)
from studylib.plan import plan_path, save_plan  # noqa: E402
from studylib.tasks import TASKS, check_out, load_task, pool_entry, task_environment  # noqa: E402

NOTHING = ["node", "-e", "0"]
COMMANDS = ("bare", "begin", "verify", "finish", "resume_dry_run")
CONTROLS = {"packaging": "C2", "humanize": "C1", "semver": "C3", "picomatch": "C4"}
SOURCES = {
    "cpython": {"repo": "https://github.com/python/cpython", "commit": "64e080d38154391ff2d2caa1161c298bb7cd8f30", "version": "v3.13.17",
                "files": ["Lib/json/__init__.py", "Lib/json/decoder.py", "Lib/json/encoder.py"], "directory": "Lib"},
    "node": {"repo": "https://github.com/nodejs/node", "commit": "941629326e97614302fbb7094fc4881da338ca26", "version": "v26.15.1",
             "files": ["src/node.cc", "src/env.cc", "src/util.cc"], "directory": "src"},
}
RECEIPTS = (1, 2, 5, 10, 20, 50)  # of one run, for the growth of the records


@dataclass
class Repository:
    """A repository to measure in. `scopes` maps a name to the declared inputs, and `env` has what its check needs."""
    name: str
    root: Path
    scopes: dict[str, list[str] | None]
    checks: dict[str, list[str]]
    env: dict[str, str] = field(default_factory=dict)
    about: dict = field(default_factory=dict)


def clear(path: Path) -> None:
    """Delete `path`. On Windows, a virus scanner can hold a file for a moment, and that must not end the probe."""
    for _ in range(60):
        if not discard(path):
            return
        time.sleep(1)
    raise RuntimeError(f"{path} cannot be deleted")


def tracked(root: Path) -> dict[str, int]:
    """{tracked file: its bytes}"""
    names = [name for name in git(root, "ls-files", "-z")["stdout"].split("\0") if name]
    return {name: (root / name).lstat().st_size for name in names}


def hashed(root: Path, inputs: list[str]) -> dict[str, int]:
    """{file: its bytes} for what OMA hashes for declared inputs. Below a directory this is every file, also one that Git ignores."""
    found = {}
    for path in (root / entry for entry in inputs):
        for file in [path] if path.is_file() else path.rglob("*"):
            if file.is_file():
                found[rel(str(file.relative_to(root)))] = file.stat().st_size
    return found


# -- repositories -----------------------------------------------------------------------------
def made_up(work: Path, files: int) -> Repository:
    root = work / f"repo-{files}"
    clear(root)
    for i in range(files):
        write_text(root / "src" / f"d{i // 500:03d}" / f"f{i:06d}.txt", f"file {i}\n")
    init_repo(root)
    literal = [f"src/d000/f{i:06d}.txt" for i in range(3)]
    return Repository(f"repo-{files}", root, {"files": literal, "directory": ["src"], "none": None}, {"nothing": NOTHING})


def control(work: Path, name: str) -> Repository:
    """The study base of the repository's control task with its packages installed, as an agent of the study gets it."""
    home, spec = work / name, load_task(TASKS / CONTROLS[name], session="overhead")
    clear(home)
    root = home / "project"
    check_out(spec, root)
    base = commit_all(root, "study base")
    env = task_environment(spec, home)
    for argv in spec["environment"]:
        outcome = run(argv, root, env=env, timeout=1800)
        if outcome["exit"] != 0:
            raise RuntimeError(f"{name}: {argv} failed: {outcome['stderr'][-800:]}{outcome['stdout'][-800:]}")
    contract = spec["plan"]["tasks"][0]
    sources = [entry.strip("/") for entry in pool_entry(spec["repo"])["source"] if entry.endswith("/")]
    directory = max(sources, key=lambda entry: len(hashed(root, [entry])))  # semver has five, the others have one
    suite = next(check["command"] for check in contract["required_checks"] if check["id"] == "suite")
    return Repository(name, root, {"files": contract["inputs"][:5], "directory": [directory], "none": None},
                      {"nothing": NOTHING, "suite": suite}, {key: value for key, value in env.items() if os.environ.get(key) != value},
                      {"repo": spec["repo"], "base": spec["upstream_base"], "study_base": base, "task": CONTROLS[name]})


def source_code(work: Path, name: str) -> Repository:
    """One commit of a repository, without its history."""
    source, root = SOURCES[name], work / name
    clear(root)
    root.mkdir(parents=True)
    new_repository(root)
    for argv in (["fetch", "-q", "--no-tags", "--depth", "1", source["repo"], source["commit"]],
                 ["checkout", "-q", "-b", "study", source["commit"]]):
        outcome = run(["git", *argv], root, timeout=3600)
        if outcome["exit"] != 0:
            raise RuntimeError(f"{name}: git {argv[0]} failed: {outcome['stderr'][-800:]}")
    write_text(root / ".git/info/exclude", ".agents/\n")
    return Repository(name, root, {"files": source["files"], "directory": [source["directory"]], "none": None}, {"nothing": NOTHING},
                      about={key: source[key] for key in ("repo", "commit", "version")})


# -- measuring --------------------------------------------------------------------------------
def one_run(repository: Repository, scope: str, check: str, session: str, state_home: Path, receipts: int = 1) -> tuple[dict, dict]:
    """The seconds of every command around one run of the check, and the bytes that OMA stored for this run."""
    root, argv = repository.root, repository.checks[check]
    clear(state_home)
    clear(root / ".agents")
    env = oma_env(state_home, repository.env)
    task = {"id": "t", "agent": "study-agent", "task": "overhead probe",
            "acceptance_criteria": [{"id": "AC1", "description": "the check passes"}],
            "required_checks": [{"id": check, "criteria": ["AC1"], "command": argv, "cwd": "."}],
            "dependencies": [], "retry_policy": "safe"}
    if repository.scopes[scope] is not None:
        task["inputs"] = repository.scopes[scope]
    save_plan(root, session, {"max_attempts": 3, "tasks": [task]})
    seconds = {}

    def step(name: str, command: list[str], valid=(0,)) -> str:
        outcome = run(command, root, env=env, timeout=3600)
        if outcome["exit"] not in valid:
            raise RuntimeError(f"{repository.name}, {scope}, {check}: {name} ended with {outcome['exit']}: "
                               f"{outcome['stderr'][-800:]}{outcome['stdout'][-800:]}")
        seconds[name] = outcome["seconds"]
        return outcome["stdout"]

    oma, project = [*oma_argv(), "agent"], ["--project-root", str(root)]
    step("bare", argv)
    run_id = last_json(step("begin", [*oma, "begin", "study-agent", "t", session, *project, "--workspace", str(root)]))["runId"]
    for _ in range(receipts):
        step("verify", [*oma, "verify", run_id, "--required", *project])
    claim = root / ".agents/results" / f"{session}-claim.json"
    write_text(claim, json.dumps({"status": "completed", "changedFiles": [], "unresolved": [], "artifacts": []}))
    status = last_json(step("finish", [*oma, "finish", run_id, str(claim), *project], valid=(0, 1))).get("status")
    if status != "completed":
        raise RuntimeError(f"{repository.name}, {scope}, {check}: the run ended {status}")
    report = step("resume_dry_run", [*oma, "resume", session, "--dry-run", *project], valid=(0, 1))
    if (entry := last_json(report)["tasks"][0])["status"] != "reused":  # otherwise it would not have compared everything
        raise RuntimeError(f"{repository.name}, {scope}, {check}: resume reports {entry['status']}: {entry['reason']}")
    return seconds, {**stored_bytes(root, state_home, session, run_id, claim), "resume_report": len(report.encode())}


def stored_bytes(root: Path, state_home: Path, session: str, run_id: str, claim: Path) -> dict:
    """The bytes of the records that §8.3 names, and of all other files that OMA wrote for this run."""
    kinds = dict.fromkeys(("run_record", "claim", "plan_pin", "execution_ledger", "other"), 0)
    for file in (file for home in (state_home, root / ".agents") for file in home.rglob("*") if file.is_file()):
        if file == plan_path(root, session):  # what OMA gets, not what it stores
            continue
        if file.parent.name == "agent-runs" and file.name == f"{run_id}.json":
            kind = "run_record"
        elif file == claim:
            kind = "claim"
        elif "agent-plans" in file.parts:
            kind = "plan_pin"
        elif file.name == f"{session}.jsonl":
            kind = "execution_ledger"
        else:
            kind = "other"
        kinds[kind] += file.stat().st_size
    return kinds


def spread(values: list[float]) -> dict:
    q1, median, q3 = statistics.quantiles(values, n=4, method="inclusive") if len(values) > 1 else values * 3
    return {"median": round(median, 4), "q1": round(q1, 4), "q3": round(q3, 4)}


def measure(repository: Repository, reps: int, state: Path) -> list[dict]:
    """A row for every check and scope."""
    files, rows = tracked(repository.root), []
    for check, argv in repository.checks.items():
        times, stored = {scope: [] for scope in repository.scopes}, {}
        for rep in range(reps):
            for scope in repository.scopes:
                seconds, stored[scope] = one_run(repository, scope, check, f"overhead-{check}-{scope}-{rep}", state)
                times[scope].append(seconds)
        for scope, inputs in repository.scopes.items():
            seconds = {name: [t[name] for t in times[scope]] for name in COMMANDS}
            seconds["verify_minus_bare"] = [round(t["verify"] - t["bare"], 4) for t in times[scope]]
            read = files if inputs is None else hashed(repository.root, inputs)
            rows.append({"repository": repository.name, **repository.about,
                         "tracked_files": len(files), "tracked_bytes": sum(files.values()), "check": check, "command": argv,
                         "scope": scope, "inputs": inputs, "input_files": len(read), "input_bytes": sum(read.values()),
                         "seconds": seconds, "spread": {name: spread(values) for name, values in seconds.items()},
                         "stored_bytes": stored[scope]})
            print(line_of(rows[-1]), flush=True)
    return rows


def growth(repository: Repository, state: Path, receipts=RECEIPTS) -> list[dict]:
    """The bytes of one run with more and more receipts of the check that does nothing (§8.3)."""
    return [{"receipts": count, "stored_bytes": one_run(repository, "files", "nothing", f"growth-{count}", state, count)[1]}
            for count in receipts]


# -- output -----------------------------------------------------------------------------------
def shown(row: dict, name: str) -> str:
    values = row["spread"][name]
    return f"{values['median']:.3f} ({values['q1']:.3f} to {values['q3']:.3f})"


def line_of(row: dict) -> str:
    cells = [row["repository"], f"{row['tracked_files']:,}", row["check"], row["scope"],
             f"{row['input_files']:,}", f"{row['input_bytes'] / 1e6:.1f}",
             *(shown(row, name) for name in ("bare", "verify_minus_bare", "begin", "finish", "resume_dry_run"))]
    return f"| {' | '.join(cells)} |"


def markdown(data: dict) -> str:
    about = data["machine"]
    lines = [f"# Overhead probe on {about['os']}", "",
             f"- **Machine:** {about['cpu']}, {about['cpus']} logical processors. OMA {data['oma']}, Node.js {about['node']}, Python {about['python']}, "
             f"{about['git']}.",
             f"- **Times:** seconds, the median and in brackets the first and the third quartile of {data['repetitions']} repetitions. "
             "\"verify, added\" is the time of `oma agent verify --required` minus that of the bare check right before it.",
             "- **Inputs:** `files` declares a few files, `directory` one directory, and `none` nothing, so that OMA hashes every tracked file.", "",
             "| Repository | Tracked files | Check | Inputs | Files in them | MB | Bare check | verify, added | begin | finish | resume --dry-run |",
             "|---" * 11 + "|", *(line_of(row) for row in data["rows"]), "",
             "Bytes that OMA stores for one run:", "",
             "| Repository | Check | Inputs | Run record | Claim | Plan pin | Execution ledger | Resume report | Other files |",
             "|---" * 9 + "|"]
    kinds = ("run_record", "claim", "plan_pin", "execution_ledger", "resume_report", "other")
    lines += [f"| {row['repository']} | {row['check']} | {row['scope']} | {' | '.join(str(row['stored_bytes'][kind]) for kind in kinds)} |"
              for row in data["rows"]]
    if data["growth"]:
        lines += ["", f"The same with more receipts in one run ({data['growth_in']}, `nothing`, `files`):", "",
                  "| Receipts | Run record | Claim | Plan pin | Execution ledger | Resume report | Other files |", "|---" * 7 + "|"]
        lines += [f"| {row['receipts']} | {' | '.join(str(row['stored_bytes'][kind]) for kind in kinds)} |" for row in data["growth"]]
    return "\n".join(lines) + "\n"


def processor() -> str:
    if os.name == "nt":
        import winreg
        with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, r"HARDWARE\DESCRIPTION\System\CentralProcessor\0") as key:
            return winreg.QueryValueEx(key, "ProcessorNameString")[0].strip()
    names = [line.partition(":")[2].strip() for line in open("/proc/cpuinfo", encoding="utf-8") if line.startswith("model name")] \
        if Path("/proc/cpuinfo").exists() else []
    return names[0] if names else platform.processor() or platform.machine()


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--planned", action="store_true", help="the planned matrix on the real repositories")
    parser.add_argument("--only", nargs="+", choices=[*CONTROLS, *SOURCES], default=[*CONTROLS, *SOURCES], help="with --planned: only these")
    parser.add_argument("--sizes", type=int, nargs="+", default=[100, 2000], help="files of each made-up repository")
    parser.add_argument("--reps", type=int, help="10 for the planned matrix, 3 for the small one")
    parser.add_argument("--work", type=Path, default=Path(tempfile.gettempdir()) / "study-overhead-work",
                        help="where the repositories go: outside of any Git checkout, with a short path on Windows")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    work, out, reps = args.work.resolve(), args.out.resolve(), args.reps or (10 if args.planned else 3)
    work.mkdir(parents=True, exist_ok=True)
    if args.planned:
        builders = [(control if name in CONTROLS else source_code, name) for name in (*CONTROLS, *SOURCES) if name in args.only]
    else:
        builders = [(made_up, files) for files in args.sizes]
    data = {"study_commit": git(STUDY_ROOT, "rev-parse", "HEAD")["stdout"].strip(), "github_run": os.environ.get("GITHUB_RUN_ID"),
            "oma": run([*oma_argv(), "--version"], work)["stdout"].strip(), "repetitions": reps,
            "machine": {**{tool: version for tool, version in machine(work).items() if "(" not in tool}, "cpu": processor(), "cpus": os.cpu_count()},
            "rows": [], "growth": [], "growth_in": None}
    name = f"overhead-{platform.system().lower()}" if args.planned else "overhead-summary"
    for build, subject in builders:
        repository = build(work, subject)
        state = work / f"state-{repository.name}"
        data["rows"] += measure(repository, reps, state)
        if not data["growth"]:
            data["growth"], data["growth_in"] = growth(repository, state, RECEIPTS if args.planned else (1, 2)), repository.name
        write_json(out / f"{name}.json", data)  # after every repository, so that a stop costs one of them only
        write_text(out / f"{name}.md", markdown(data))
        clear(state)
        clear(work / repository.name)
    print(f"{len(data['rows'])} rows in {out / name}.md")
    return 0


if __name__ == "__main__":
    sys.exit(main())
