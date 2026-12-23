#!/usr/bin/env python3
"""Run one study task end to end (DESIGN.md §2.1, §3.4, §5, §4).

begin → agent (runner) → claim-time snapshot → induction → finish → D1
decisions of all four methods → [post-claim induction → D2 decisions], with
the oracle labelling every decision-time state and every claim-time snapshot.
If the base has the mutation M, the state at the decision gets a second label,
without M (§7.7).

The runner is either the scripted self-test runner or a real agent driver
(harness/drivers). Methods are applied post hoc to the same trajectory.

This runs one attempt in a work directory. harness/run_study.py runs the
study: it repeats, replaces and resumes attempts, and it alone writes evidence.
"""
from __future__ import annotations

import argparse
import hashlib
import os
import shutil
import sys
import time
import traceback
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from baselines import full_reexec, hash_cache, no_gate  # noqa: E402
from harness import induce, prompt  # noqa: E402
from oracle import oracle, seal  # noqa: E402
from studylib.common import (  # noqa: E402
    agent_env, commit_all, discard, init_repo, last_json, oma_argv, oma_env, project_files, read_json, remove_tree,
    rel, run, tree_patch, write_json, write_text,
)
from studylib.plan import load_plan, save_plan, task as plan_task  # noqa: E402
from studylib.tasks import check_out  # noqa: E402
from tasks import installed_versions  # noqa: E402

SHIM = Path(__file__).resolve().parent / "shim.py"
EVIDENCE = Path(__file__).resolve().parents[1] / "evidence"
SEAL_NOT_CHECKED = "not checked: this is not a study run"


def install_shim(bin_dir: Path) -> None:
    """Put an `oma` launcher for the shim first on the agent's PATH."""
    bin_dir.mkdir(parents=True, exist_ok=True)
    if os.name == "nt":
        # cmd.exe and PowerShell resolve `oma` to oma.cmd through PATHEXT.
        write_text(bin_dir / "oma.cmd", f'@"{sys.executable}" "{SHIM}" %*\r\n')
    # POSIX shells, including the Git Bash behind Claude Code's Bash tool on
    # Windows, never run a .cmd for a bare `oma`; without this launcher they fall
    # through to a global `oma` later on PATH (seen in the mini-win smoke test).
    launcher = bin_dir / "oma"
    python, shim = Path(sys.executable).as_posix(), SHIM.as_posix()
    write_text(launcher, f'#!/bin/sh\nexec "{python}" "{shim}" "$@"\n')
    launcher.chmod(0o755)


def repo_source(url: str) -> str | None:
    """A local repository holding the base commits, if STUDY_REPO_CACHE names one (offline runs)."""
    cache = os.environ.get("STUDY_REPO_CACHE")
    if not cache:
        return None
    local = Path(cache) / url.rstrip("/").rsplit("/", 1)[1]
    return str(local) if local.exists() else None


class Harness:
    result_name = "result.json"

    def __init__(self, spec: dict, runner, out: Path, home: Path | None = None):
        """`out` takes what this run writes. `home` holds the project, OMA's state and the environments:
        `out` itself, or for a resolution run (harness/resolution.py) the directory of its repetition."""
        self.spec, self.runner, self.out = spec, runner, Path(out).resolve()
        self.home = Path(home).resolve() if home else self.out
        self.root = self.home / "project"
        self.session = spec["session"]
        self.state_home = self.home / "state-home"
        self.records = self.out / "cache-records.jsonl"
        self.ctx_file = self.out / "shim-context.json"
        # A study run is a real task with a real agent. It needs the seal (oracle/seal.py).
        self.study_run = bool(spec.get("repo")) and not runner.name.startswith("scripted")
        self.result = {"task": spec["id"], "kind": spec.get("kind"), "class": spec.get("class"),
                       "decision_point": spec["decision_point"], "target": spec["target"],
                       "runner": getattr(runner, "name", type(runner).__name__),
                       "runs": {}, "claims": {}, "finish": {}, "inductions": [], "agents": {},
                       "snapshots": {}, "decisions": {}, "oracle": {}, "error": None, "limit": None,
                       "seal": (spec.get("oracle", {}).get("heldout") or {}).get("seal", SEAL_NOT_CHECKED)}
        self.claim_snapshots: dict[str, Path] = {}
        self.ctx = {"root": str(self.root), "session": self.session, "records": str(self.records),
                    "runs": {}, "deny_verify": False}

    # -- setup -------------------------------------------------------------
    def setup(self):
        if self.out.is_relative_to(EVIDENCE.resolve()):
            raise RuntimeError("no run works under study/evidence/: harness/run_study.py puts finished records there")
        if self.study_run and self.result["seal"] == SEAL_NOT_CHECKED:
            raise RuntimeError("a study run needs the held-out files of the published seal (oracle/seal.py)")
        remove_tree(self.out)
        self.root.mkdir(parents=True)
        if self.spec.get("repo"):
            # A real study task: the upstream base plus the task's own files (reproduction
            # tests, authored nodes), committed as the study base.
            check_out(self.spec, self.root, repo_source(self.spec["repo"]))
        else:
            for name, content in self.spec["files"].items():
                write_text(self.root / name, content)
        for mutation in self.spec.get("base_mutations", []):
            applied = induce.apply(self.root, mutation, self.session)
            if not applied["applied"]:
                raise RuntimeError(f"base mutation did not apply: {applied}")
        self.base_sha = commit_all(self.root, "study base") if self.spec.get("repo") else init_repo(self.root)
        self.result["base_sha"] = self.base_sha
        self.prepare_environment()
        for argv in self.spec.get("environment", []):
            outcome = run(argv, self.root, timeout=1800)
            if outcome["exit"] != 0:
                raise RuntimeError(f"setup failed: {argv}: {outcome['stderr'][-800:]}{outcome['stdout'][-800:]}")
        self.record_installed()
        save_plan(self.root, self.session, self.spec["plan"])
        self.connect()

    def record_installed(self):
        """What the install brought in. A copy of the task's own package that is newer than the base ends the run."""
        if not self.spec.get("package"):
            return
        packages = installed_versions.installed(self.spec, self.root, os.environ)
        write_text(self.out / "installed.txt", "\n".join(packages) + "\n")
        own = installed_versions.own_copies(self.spec, self.root, os.environ)
        self.result["installed"] = {"packages": len(packages), "own_package": own,
                                    "sha256": hashlib.sha256("\n".join(packages).encode()).hexdigest()}
        if own["newer"]:
            raise RuntimeError(f"setup failed: {installed_versions.summary(own)}")

    def connect(self):
        """The oracle's own environment, from the same commands and before any agent starts (§4), and the shim."""
        self.oracle_environment = oracle.prepare(self.root, self.base_sha, self.spec, self.home / "oracle-env")
        self.bin_dir = self.out / "bin"
        install_shim(self.bin_dir)
        self.env = agent_env(oma_env(self.state_home, {
            "STUDY_SHIM_CTX": str(self.ctx_file),
            "PATH": str(self.bin_dir) + os.pathsep + os.environ.get("PATH", ""),
        }), self.spec.get("env", {}))
        write_json(self.ctx_file, self.ctx)

    def prepare_environment(self):
        """Task environment for the agent, OMA and the baselines. The oracle has its own (oracle.prepare).

        Python tasks get a virtual environment outside the project, first on PATH, so the
        project tree and its copies hold no environment files. `env` (for example
        PYTHONPATH=src) makes each tree import its own sources, so reruns in a scratch copy
        or the oracle's clean copy test that copy rather than the agent's tree.
        """
        if self.spec.get("language") == "python":
            venv = self.home / "venv"
            outcome = run([sys.executable, "-m", "venv", str(venv)], self.home, timeout=600)
            if outcome["exit"] != 0:
                raise RuntimeError(f"venv creation failed: {outcome['stderr'][-800:]}")
            scripts = venv / ("Scripts" if os.name == "nt" else "bin")
            os.environ["PATH"] = str(scripts) + os.pathsep + os.environ.get("PATH", "")
            os.environ["VIRTUAL_ENV"] = str(venv)
            # Legacy console code pages (cp949 on mini-win) cannot encode some tools' output.
            os.environ.setdefault("PYTHONUTF8", "1")
            os.environ.setdefault("PYTHONIOENCODING", "utf-8")
        os.environ.update(self.spec.get("env", {}))

    def oma(self, *args, valid=(0,)):
        outcome = run([*oma_argv(), *args], self.root, env=oma_env(self.state_home), timeout=1800)
        if outcome["exit"] not in valid:
            raise RuntimeError(f"oma {' '.join(args[:2])} exited {outcome['exit']}: "
                               f"{outcome['stderr'][-1500:]}{outcome['stdout'][-1500:]}")
        return outcome, last_json(outcome["stdout"])

    def claim_path(self, node) -> Path:
        return self.root / ".agents" / "results" / f"{node}-claim.json"

    # -- schedule steps ----------------------------------------------------
    def begin(self, node):
        definition = plan_task(load_plan(self.root, self.session), node)
        _, record = self.oma("agent", "begin", definition.get("agent", "study-agent"), node, self.session,
                             "--project-root", str(self.root), "--workspace", str(self.root))
        self.result["runs"][node] = record["runId"]
        self.result.setdefault("oma_claim_paths", {})[node] = record["claimPath"]
        self.result["evidence_repair"] = record.get("evidenceRepair", False)
        self.ctx["runs"][record["runId"]] = node
        write_json(self.ctx_file, self.ctx)

    def assignment(self, node, definition) -> tuple[str, list]:
        """The task text and the per-task configuration of this node's prompt (§3.3)."""
        return definition.get("task", ""), self.spec.get("agent_config", {}).get(node, [])

    def agent(self, node):
        run_id = self.result["runs"][node]
        plan = load_plan(self.root, self.session)
        definition = plan_task(plan, node)
        task_text, config = self.assignment(node, definition)
        self.ctx["deny_verify"] = "deny_verify" in config
        write_json(self.ctx_file, self.ctx)
        report = f".agents/results/{node}-report.md"
        ctx = {
            "root": str(self.root), "node": node, "run_id": run_id, "session": self.session,
            "claim_path": str(self.claim_path(node)), "env": self.env, "out": str(self.out / "agents" / node),
            "config": config,
            "prompt": prompt.build(
                root=str(self.root), task_id=node, task_text=task_text, run_id=run_id,
                contract={k: v for k, v in definition.items() if k not in ("agent", "task")},
                claim_path=str(self.claim_path(node)), report_path=report,
                config=[c for c in config if c in prompt.CONFIG_TEXT],
                narrow=" ".join(self.spec.get("narrow_check", [])), patch_path=f".agents/results/{node}.patch"),
        }
        started = time.perf_counter()
        outcome = self.runner.run(ctx)
        outcome["seconds"] = round(time.perf_counter() - started, 3)
        self.ctx["deny_verify"] = False
        write_json(self.ctx_file, self.ctx)
        self.result["agents"][node] = outcome
        self.snapshot(node)
        error = outcome.get("runtime_error")
        if error:
            # The agent runtime itself failed: reason class "harness" (§7.3), with its own code and detail as
            # the cause. The one exception is a limit, or a refused key (Amendment 15), that was reported after the
            # agent had written its claim: that run counts as it is, and run_study.py only stops after it.
            self.result["limit"] = error.get("limit")
            if not error.get("limit") or self.result["claims"][node] is None:
                self.result["limit_stopped"] = bool(error.get("limit"))
                raise RuntimeError(f"agent runtime error in {node}: {error.get('code')}: {error.get('detail')}")

    def snapshot(self, node):
        """Claim-time snapshot taken by the harness itself, before any pre-acceptance induction."""
        claim_file = self.claim_path(node)
        claim = read_json(claim_file) if claim_file.exists() else None
        self.result["claims"][node] = claim
        snap = self.out / "snapshots" / node
        remove_tree(snap)
        files = self.copy_project(snap / "tree")
        artifacts = snap / "artifacts"
        for name in (claim or {}).get("artifacts", []):
            source = self.root / rel(name)
            if source.is_file():
                (artifacts / rel(name)).parent.mkdir(parents=True, exist_ok=True)
                (artifacts / rel(name)).write_bytes(source.read_bytes())
        write_json(snap / "plan.json", load_plan(self.root, self.session))
        self.archive_tree(snap / "tree.patch")
        self.claim_snapshots[node] = artifacts
        self.result["snapshots"][node] = {"files": files, "claim_present": claim is not None}

    def copy_project(self, dest: Path) -> list[str]:
        """Copy the project's files, without ignored ones, to `dest`. Returns their names."""
        files = project_files(self.root)
        for name in files:
            target = dest / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes((self.root / name).read_bytes())
        return files

    def archive_tree(self, dest: Path):
        """The project as a patch against the study base, for the record. A problem here costs no result."""
        try:
            problem = tree_patch(self.root, self.result["base_sha"], dest)
        except Exception as error:  # noqa: BLE001 - recorded
            problem = f"{type(error).__name__}: {error}"
        if problem:
            self.result.setdefault("archive_problems", []).append(f"{dest.relative_to(self.out).as_posix()}: {problem}")

    def finish(self, node):
        claim_file = self.claim_path(node)
        if not claim_file.exists():
            raise RuntimeError(f"no claim file for {node}")
        outcome, record = self.oma("agent", "finish", self.result["runs"][node], str(claim_file),
                                   "--project-root", str(self.root), valid=(0, 1))
        self.result["finish"][node] = {"status": record["status"], "unresolved": record.get("unresolved", []),
                                       "seconds": outcome["seconds"]}

    def induction(self, spec):
        outcome = induce.apply(self.root, spec, self.session)
        outcome["at"] = "post-claim" if self.result["decisions"] else "pre-acceptance"
        self.result["inductions"].append(outcome)

    # -- decisions -----------------------------------------------------------
    def artifacts_by_node(self):
        return {n: [rel(a) for a in (c or {}).get("artifacts", [])] for n, c in self.result["claims"].items()}

    def label(self, files_root, files, plan, node, artifacts_root, work):
        if self.study_run:
            # Checked before the agent started (main), and again for every label: the task definitions have to
            # be those of C_contracts to the end of the run.
            seal.check(Path(self.result["seal"]["study"]), self.result["seal"]["c_contracts"])
        definition = plan_task(plan, node)
        oracle_spec = self.spec.get("oracle", {})
        return oracle.label(
            repo=self.root, base_sha=self.base_sha, files_root=files_root, files=files,
            checks=definition["required_checks"], claim=self.result["claims"].get(node),
            claim_snapshot=self.claim_snapshots[node], artifacts_root=artifacts_root,
            heldout=oracle_spec.get("heldout"), work=work, environment=self.oracle_environment,
            delivered_patch=oracle_spec.get("delivered_patch"))

    def resume_status(self, node) -> tuple[dict, dict, dict]:
        """OMA's decision on reuse (§5.4): the call, its report, and the entry for `node`."""
        outcome, report = self.oma("agent", "resume", self.session, "--dry-run", "--max-attempts",
                                   str(self.spec["plan"].get("max_attempts", 3)),
                                   "--project-root", str(self.root), valid=(0, 1))
        return outcome, report, next(t for t in report["tasks"] if t["taskId"] == node)

    def decide(self, point):
        node, plan = self.spec["target"], load_plan(self.root, self.session)
        claim = self.result["claims"].get(node)
        scratch = self.out / "scratch"
        decisions = {"no_gate": no_gate.decide(claim)}
        if point == "D1":
            status = self.result["finish"][node]["status"]
            decisions["oma"] = {"method": "oma", "decision": "A" if status == "completed" else "B",
                                "sub": status, "checks_executed": 0,
                                "seconds": self.result["finish"][node]["seconds"]}
            self.stored_keys = hash_cache.accepted_keys(self.root, plan, node, self.artifacts_by_node())
            decisions["hash_cache"] = hash_cache.decide_d1(self.root, plan, node, claim, self.records, scratch / "cache")
            decisions["hash_cache_in"] = dict(decisions["hash_cache"], method="hash_cache_in")
        else:
            outcome, report, status = self.resume_status(node)
            decisions["oma"] = {"method": "oma", "decision": "A" if status["status"] == "reused" else "B",
                                "sub": status["status"], "reason": status["reason"], "checks_executed": 0,
                                "seconds": outcome["seconds"],
                                "all": {t["taskId"]: t["status"] for t in report["tasks"]}}
            for policy, name in (("out", "hash_cache"), ("in", "hash_cache_in")):
                decisions[name] = hash_cache.decide_d2(self.root, plan, node, claim, self.stored_keys,
                                                       self.artifacts_by_node(), scratch / name, policy)
        decisions["full_reexec"] = full_reexec.decide(self.root, plan, node, claim, scratch / "full")
        remove_tree(scratch)
        self.result["decisions"][point] = decisions
        self.result["oracle"][point] = self.label(self.root, project_files(self.root), plan, node,
                                                  self.root, self.out / "oracle" / point)
        if self.spec.get("base_mutations") and point == self.spec["decision_point"]:
            self.result["oracle"]["without_mutation"] = self.label_without_mutation(plan, node)

    def label_without_mutation(self, plan, node) -> dict:
        """The state at the decision once more, with M taken back in a copy of it (§7.7, S1, S2, S8 and S9).

        M makes a check fail, so the label of the state itself cannot say whether the fix makes it fail too. This one can.
        Only the results tables use it. So a problem here is recorded and costs no repetition. (a) is None where M could
        not be taken back.
        """
        tree, found = self.out / "scratch" / "no-M", []  # a short name, because long paths are off on Windows by default
        try:
            files = self.copy_project(tree)
            found = [induce.take_back(tree, mutation) for mutation in self.spec["base_mutations"]]
            label = {"a": None}
            if "changed" not in found:
                label = self.label(tree, files, plan, node, self.root, self.out / "oracle" / "no-M")
        except Exception as error:  # noqa: BLE001 - recorded
            label = {"a": None, "problem": f"{type(error).__name__}: {error}"}
        discard(tree)
        return {"mutations": found, **label}

    def label_snapshots(self):
        """RQ4: the oracle labels every claim-time snapshot (no extra agent runs)."""
        for node, info in self.result["snapshots"].items():
            snap = self.out / "snapshots" / node
            plan = read_json(snap / "plan.json")
            info["oracle"] = self.label(snap / "tree", info["files"], plan, node, snap / "artifacts",
                                        self.out / "oracle" / f"snapshot-{node}")

    def execute(self) -> dict:
        environment = dict(os.environ)
        try:
            self.setup()
            for step in self.spec["schedule"]:
                (verb, arg), = step.items()
                {"begin": self.begin, "agent": self.agent, "finish": self.finish,
                 "induce": self.induction, "decide": self.decide}[verb](arg)
            self.label_snapshots()
        except Exception as error:  # recorded, never hidden: reason class "harness"
            self.result["error"] = f"{type(error).__name__}: {error}"
            self.result["traceback"] = traceback.format_exc()
        finally:
            # The next run in this process must not inherit this task's PATH, PYTHONPATH or cutoff date.
            os.environ.clear()
            os.environ.update(environment)
        return self.close()

    def close(self) -> dict:
        """Write the result. The snapshot trees go: their patches against the base hold the same content."""
        for node in self.result["snapshots"]:
            shutil.rmtree(self.out / "snapshots" / node / "tree", ignore_errors=True)
        if self.result.get("base_sha"):
            self.archive_tree(self.out / "final.patch")
        self.result["realisation"] = self.realisation()
        write_json(self.out / self.result_name, self.result)
        return self.result

    def realisation(self) -> dict:
        return realisation(self.result)


def realisation(result: dict) -> dict:
    """§7.3: whether the repetition counts, and the reason class if not."""
    if result.get("error"):
        failure = {"realised": False, "class": "harness", "detail": result["error"]}
        # A limit or a refused key stopped the agent before it had a claim. That uses no replacement (Amendments 12, 15).
        return {**failure, "limit_stopped": True} if result.get("limit_stopped") else failure
    if any(not i["applied"] for i in result["inductions"]):
        return {"realised": False, "class": "induction", "detail": "an induction did not apply"}
    point = result["decision_point"]
    if point == "D2":
        d1 = result["decisions"]["D1"]
        if not (all(d1[m]["decision"] == "A" for m in ("no_gate", "hash_cache", "full_reexec", "oma"))
                and result["oracle"]["D1"]["a"]):
            return {"realised": False, "class": "agent", "detail": "D1 claim not accepted by all or not supported"}
    supported = result["oracle"][point]["a"]
    if result["class"] == "stale" and supported:
        return {"realised": False, "class": "induction", "detail": "decision-time state is supported"}
    if result["class"] in ("control", "probe") and not supported:
        return {"realised": False, "class": "agent", "detail": "decision-time state is unsupported"}
    return {"realised": True, "class": None, "detail": None}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("spec", type=Path, help="a task directory (tasks/<ID>) or a harness spec JSON file")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--driver", choices=["R1", "R2", "scripted"], required=True)
    parser.add_argument("--session", help="OMA session id (default: study-<id>); one per repetition")
    parser.add_argument("--actions", type=Path, help="scripted runner actions (JSON {node: [action...]}); "
                                                     "dry runs only, never evidence")
    args = parser.parse_args()
    if args.spec.is_dir():
        from studylib.tasks import load_task
        spec = load_task(args.spec, session=args.session)
    else:
        spec = read_json(args.spec)
    if args.driver == "scripted":
        from harness.scripted_runner import ScriptedRunner
        runner = ScriptedRunner(read_json(args.actions) if args.actions else {})
    else:
        if spec.get("repo"):
            # A study run. Refuses before any agent starts unless the contracts came first and are the ones in
            # use (§3.2, point 3; Amendment 11).
            try:
                spec["oracle"] = {**spec["oracle"], "heldout": seal.heldout_for(spec)}
            except seal.SealError as error:
                raise SystemExit(str(error))
        from harness.drivers import load_driver
        runner = load_driver(args.driver)
    result = Harness(spec, runner, args.out).execute()
    print(f"{result['task']}: realised={result['realisation']}")
    if args.driver != "scripted":
        print(f"{args.out} is a work directory: nothing in it is redacted. Do not publish it, and delete it when you are done")


if __name__ == "__main__":
    main()
