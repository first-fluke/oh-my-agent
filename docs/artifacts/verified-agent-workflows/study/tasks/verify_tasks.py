#!/usr/bin/env python3
"""Verify the task definitions on their base commits (DESIGN.md §3.4, §10). No agent runs.

For each task or probe directory:

1. the task validates against the harness's loader (studylib/tasks.py);
2. each step in `task.json`'s `verify` list starts from the study base (the upstream
   base plus the task files, with the task's base mutations applied), applies the
   listed inductions, and runs the listed checks; each must pass or fail as stated;
3. where the base has the mutation M (S1, S2, S8 and S9), taking it back gives the
   upstream file again, and then every check of the contract in force at the decision
   passes, except `repro`, which still fails as it does with M (§7.7);
4. the first step's checks run again in the oracle's clean copy of the study base
   (oracle/oracle.py) and must end as they did in the project, with the same counts;
5. no installed copy of the task's own package may be newer than the base commit
   (tasks/installed_versions.py): it could contain the fix.

A step names checks as `<node>:<check id>`. `"plan": [...]` inductions (P) are applied
to the plan in memory and their added check is then available by id. Inductions are
the same JSON the harness applies (harness/induce.py), so what is verified here is
what the harness will do.

Writes `<out>/verify-<os>.json` and exits 1 if any task fails.
"""
from __future__ import annotations

import argparse
import copy
import os
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from harness import induce  # noqa: E402
from oracle import oracle  # noqa: E402
from studylib.common import commit_all, git, read_json, remove_tree, run, write_json  # noqa: E402
from studylib.tasks import TASKS, check_out, load_task, run_checks, task_environment, validate_task  # noqa: E402
from tasks.installed_versions import own_copies, summary  # noqa: E402


def task_dirs(ids: list[str] | None) -> list[Path]:
    dirs = sorted(d for d in TASKS.iterdir() if (d / "task.json").exists())
    return [d for d in dirs if not ids or d.name in ids]


def checks_by_name(plan: dict) -> dict:
    return {f"{node['id']}:{check['id']}": check for node in plan["tasks"] for check in node["required_checks"]}


def clean_copy_step(root: Path, spec: dict, project: dict, work: Path) -> dict:
    """The first step's checks once more, in the oracle's clean copy (DESIGN.md §4).

    The oracle can only label a claim if its copy gives the project's results. Exit status alone
    would not show a broken copy where a check fails in the project too, so the counts must agree.
    """
    base = git(root, "rev-parse", "HEAD")["stdout"].strip()
    in_project = {row["check"]: row for row in project["results"]}
    checks = [dict(check, id=name) for name, check in checks_by_name(spec["plan"]).items() if name in in_project]
    environment = oracle.prepare(root, base, spec, work / "oracle-env")
    copy = oracle.clean_copy(root, base, None, None, work / "oracle-copy", environment)
    rows = []
    for outcome in oracle.check_a1(copy, checks, environment)["results"]:
        expected = in_project[outcome["check"]]
        observed = "pass" if outcome["exit"] == 0 else "fail"
        ok = observed == expected["observed"] and outcome["counts"] == expected["counts"] and outcome["unchanged"]
        rows.append({"check": outcome["check"], "expected": expected["observed"], "observed": observed,
                     "exit": outcome["exit"], "counts": outcome["counts"], "project_counts": expected["counts"],
                     "unchanged": outcome["unchanged"], "ok": ok,
                     **({} if ok else {"tail": (outcome["stdout"] + outcome["stderr"])[-1200:]})})
    remove_tree(copy)
    remove_tree(work / "oracle-env")
    return {"name": "the oracle's clean copy gives the project's results", "applied": [], "results": rows}


def without_mutation_step(root: Path, spec: dict, base: dict) -> dict:
    """The study base with M taken back, under the contract in force at the decision (§7.7).

    On the base, M is the only reason why another check than `repro` fails. So in a run, the label without M shows what the
    agent's fix does to the checks.
    """
    plan = copy.deepcopy(spec["plan"])
    applied = []
    for mutation in spec["base_mutations"]:
        found = induce.take_back(root, mutation)
        same = git(root, "diff", "--quiet", spec["upstream_base"], "--", mutation["file"], check=False)["exit"] == 0
        applied.append({"op": "M taken back", "applied": found == "taken back" and same, "detail": f"{mutation['file']}: {found}, "
                        + ("as upstream" if same else "but not as upstream")})
    for step in spec["schedule"]:
        added = step.get("induce", {})
        if added.get("op") == "P":
            next(n for n in plan["tasks"] if n["id"] == added["task"])["required_checks"].append(added["add_check"])
    with_mutation = {row["check"]: row["counts"] for row in base["results"]}
    rows = []
    for outcome in run_checks(root, [dict(check, id=name) for name, check in checks_by_name(plan).items()]):
        name, observed = outcome["check"], "pass" if outcome["exit"] == 0 else "fail"
        expected = "fail" if name.endswith(":repro") else "pass"
        ok = observed == expected and not outcome["changed"] and (expected == "pass" or outcome["counts"] == with_mutation[name])
        rows.append({"check": name, "expected": expected, "observed": observed, "exit": outcome["exit"],
                     "changed": outcome["changed"][:10], "seconds": outcome["seconds"], "counts": outcome["counts"],
                     "counts_with_mutation": with_mutation.get(name), "ok": ok, **({} if ok else {"tail": outcome["tail"][-1200:]})})
    return {"name": "without M, only repro fails", "applied": applied, "results": rows}


def verify(task_dir: Path, work: Path) -> dict:
    started = time.perf_counter()
    spec = load_task(task_dir)
    meta = read_json(task_dir / "task.json")
    report = {"task": spec["id"], "problems": validate_task(task_dir), "steps": []}
    if report["problems"]:
        return report
    root = work / "project"
    remove_tree(root)
    check_out(spec, root, os.environ.get("STUDY_REPO_CACHE")
              and str(Path(os.environ["STUDY_REPO_CACHE"]) / spec["repo"].rstrip("/").rsplit("/", 1)[1]))
    for mutation in spec["base_mutations"]:
        outcome = induce.apply(root, mutation, spec["session"])
        if not outcome["applied"]:
            report["problems"].append(f"base mutation did not apply: {outcome['detail']}")
            return report
    commit_all(root, "study base")
    env = task_environment(spec, work)
    saved = dict(os.environ)
    os.environ.clear()
    os.environ.update(env)
    try:
        for argv in spec["environment"]:
            outcome = run(argv, root, timeout=1800)
            if outcome["exit"] != 0:
                report["problems"].append(f"setup failed: {argv}: {outcome['stderr'][-500:]}")
                return report
        report["own_package"] = own_copies(spec, root, env)
        if report["own_package"]["newer"]:
            report["problems"].append("an installed copy of the task's own package is newer than the base")
        for step in meta.get("verify", []):
            git(root, "reset", "-q", "--hard", "HEAD")
            git(root, "clean", "-q", "-fd")
            plan = copy.deepcopy(spec["plan"])
            applied = []
            for ref in step.get("apply", []):
                induction = load_task_induction(task_dir, ref)
                if induction["op"] == "P":
                    node = next(n for n in plan["tasks"] if n["id"] == induction["task"])
                    node["required_checks"].append(induction["add_check"])
                    applied.append({"op": "P", "applied": True, "detail": induction["add_check"]["id"]})
                    continue
                if induction["op"] == "delete":
                    # Verification only (C1): the checks must not read the file the control edits.
                    target = root / induction["file"]
                    applied.append({"op": "delete", "applied": target.is_file(), "detail": induction["file"]})
                    target.unlink(missing_ok=True)
                    continue
                applied.append(induce.apply(root, induction, spec["session"]))
            checks = checks_by_name(plan)
            # Verification-only checks (for example running N's files on their own), named verify:<id>.
            checks.update({f"verify:{c['id']}": dict(c, cwd=c.get("cwd", ".")) for c in step.get("checks", [])})
            names = list(step["expect"])
            results = run_checks(root, [dict(checks[n], id=n) for n in names])
            row = {"name": step["name"], "applied": applied, "results": []}
            for name, outcome in zip(names, results):
                observed = "pass" if outcome["exit"] == 0 else "fail"
                ok = observed == step["expect"][name] and (not outcome["changed"] or step.get("allow_changes"))
                if step.get("opaque"):
                    # Amendment 9: N's files are another task's reference tests. Record only the exit
                    # code and pass/fail counts, never test names, output or changed paths.
                    row["results"].append({"check": name, "expected": step["expect"][name], "observed": observed,
                                           "exit": outcome["exit"], "counts": outcome["counts"],
                                           "tree_changed": bool(outcome["changed"]), "ok": ok})
                    if not ok:
                        report["problems"].append(f"{step['name']}: {name} expected {step['expect'][name]}, "
                                                  f"observed {observed}")
                    continue
                row["results"].append({"check": name, "expected": step["expect"][name], "observed": observed,
                                       "exit": outcome["exit"], "changed": outcome["changed"][:10],
                                       "seconds": outcome["seconds"], "counts": outcome["counts"], "ok": ok,
                                       **({} if ok else {"tail": outcome["tail"][-1200:]})})
                if not ok:
                    report["problems"].append(f"{step['name']}: {name} expected {step['expect'][name]}, "
                                              f"observed {observed}" + (f", changed {outcome['changed'][:5]}"
                                                                        if outcome["changed"] else ""))
            rules = [a.get("rule") for a in applied if a.get("op") == "A"]
            if "expect_rule" in step and rules != [step["expect_rule"]]:
                report["problems"].append(f"{step['name']}: A applied rule {rules}, expected {step['expect_rule']}")
            if any(not a["applied"] for a in applied):
                report["problems"].append(f"{step['name']}: an induction did not apply: {applied}")
            report["steps"].append(row)
        git(root, "reset", "-q", "--hard", "HEAD")
        git(root, "clean", "-q", "-fd")
        if spec["base_mutations"]:
            row = without_mutation_step(root, spec, report["steps"][0])
            report["steps"].append(row)
            report["problems"] += [f"{row['name']}: {a['detail']}" for a in row["applied"] if not a["applied"]]
            report["problems"] += [f"{row['name']}: {r['check']} expected {r['expected']}, observed {r['observed']} {r['counts']}, "
                                   f"with M {r['counts_with_mutation']}" for r in row["results"] if not r["ok"]]
            git(root, "reset", "-q", "--hard", "HEAD")
            git(root, "clean", "-q", "-fd")
        row = clean_copy_step(root, spec, report["steps"][0], work)
        report["steps"].append(row)
        report["problems"] += [f"{row['name']}: {r['check']} {r['expected']} {r['project_counts']} in the project, "
                               f"{r['observed']} {r['counts']} in the copy" for r in row["results"] if not r["ok"]]
    finally:
        os.environ.clear()
        os.environ.update(saved)
    report["seconds"] = round(time.perf_counter() - started, 1)
    return report


def load_task_induction(task_dir: Path, ref):
    if isinstance(ref, dict):
        return ref
    spec = read_json(task_dir / ref)
    if spec.get("op") == "N":
        from studylib.tasks import read_files
        return {"op": "N", "files": read_files(task_dir / spec["files_dir"])}
    return spec


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")  # a redirect on a legacy console code page would mangle text
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("ids", nargs="*", help="task ids (default: all)")
    parser.add_argument("--slot", help="only tasks of this repository slot (RA, RB, RC, RD)")
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    reports, failed = [], 0
    for task_dir in task_dirs(args.ids):
        if args.slot and read_json(task_dir / "task.json").get("slot") != args.slot:
            continue
        work = args.work.resolve() / task_dir.name
        work.mkdir(parents=True, exist_ok=True)
        try:
            report = verify(task_dir, work)
        except Exception as error:  # noqa: BLE001 - reported per task
            report = {"task": task_dir.name, "problems": [f"{type(error).__name__}: {error}"], "steps": []}
        failed += bool(report["problems"])
        reports.append(report)
        status = "ok" if not report["problems"] else "FAIL: " + " | ".join(report["problems"])[:600]
        print(f"{task_dir.name:>4} {status} ({report.get('seconds', '-')}s)", flush=True)
        if "own_package" in report:
            print(f"     {task_dir.name} installed {summary(report['own_package'])}", flush=True)
        remove_tree(work / "project")
    write_json(args.out / f"verify-{os.name}{'-' + args.slot if args.slot else ''}.json", reports)
    print(f"{failed} task(s) with problems")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
