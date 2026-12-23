#!/usr/bin/env python3
"""Run one study task end to end (DESIGN.md §2.1, §3.4, §5, §4).

begin → agent (runner) → claim-time snapshot → induction → finish → D1
decisions of all four methods → [post-claim induction → D2 decisions], with
the oracle labelling every decision-time state and every claim-time snapshot.

The runner is either the scripted self-test runner or a real agent driver
(harness/drivers). Methods are applied post hoc to the same trajectory.
"""
from __future__ import annotations

import argparse
import os
import sys
import time
import traceback
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from baselines import full_reexec, hash_cache, no_gate  # noqa: E402
from harness import induce, prompt  # noqa: E402
from oracle import oracle, seal  # noqa: E402
from studylib.common import (  # noqa: E402
    commit_all, init_repo, last_json, oma_argv, oma_env, prepare_repo, project_files, read_json, remove_tree,
    rel, run, write_json, write_text,
)
from studylib.plan import load_plan, save_plan, task as plan_task  # noqa: E402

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
    def __init__(self, spec: dict, runner, out: Path):
        self.spec, self.runner, self.out = spec, runner, Path(out).resolve()
        self.root = self.out / "project"
        self.session = spec["session"]
        self.state_home = self.out / "state-home"
        self.records = self.out / "cache-records.jsonl"
        self.ctx_file = self.out / "shim-context.json"
        # A study run is a real task with a real agent. It needs the seal (oracle/seal.py).
        self.study_run = bool(spec.get("repo")) and not runner.name.startswith("scripted")
        self.result = {"task": spec["id"], "kind": spec.get("kind"), "class": spec.get("class"),
                       "decision_point": spec["decision_point"], "target": spec["target"],
                       "runner": getattr(runner, "name", type(runner).__name__),
                       "runs": {}, "claims": {}, "finish": {}, "inductions": [], "agents": {},
                       "snapshots": {}, "decisions": {}, "oracle": {}, "error": None,
                       "seal": (spec.get("oracle", {}).get("heldout") or {}).get("seal", SEAL_NOT_CHECKED)}
        self.claim_snapshots: dict[str, Path] = {}
        self.ctx = {"root": str(self.root), "session": self.session, "records": str(self.records),
                    "runs": {}, "deny_verify": False}

    # -- setup -------------------------------------------------------------
    def setup(self):
        if str(self.out).startswith(str(EVIDENCE.resolve())) and self.runner.name.startswith("scripted"):
            raise RuntimeError("scripted self-test output must never be written under study/evidence/")
        if self.study_run and self.result["seal"] == SEAL_NOT_CHECKED:
            raise RuntimeError("a study run needs the held-out files of the published seal (oracle/seal.py)")
        remove_tree(self.out)
        self.root.mkdir(parents=True)
        if self.spec.get("repo"):
            # A real study task: the upstream base plus the task's own files (reproduction
            # tests, authored nodes), committed as the study base.
            prepare_repo(self.root, self.spec["repo"], self.spec["upstream_base"], self.spec["files"],
                         source=repo_source(self.spec["repo"]))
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
        # The oracle's own environment, from the same commands and before any agent starts (§4).
        self.oracle_environment = oracle.prepare(self.root, self.base_sha, self.spec, self.out / "oracle-env")
        save_plan(self.root, self.session, self.spec["plan"])
        self.bin_dir = self.out / "bin"
        install_shim(self.bin_dir)
        self.env = oma_env(self.state_home, {
            "STUDY_SHIM_CTX": str(self.ctx_file),
            "PATH": str(self.bin_dir) + os.pathsep + os.environ.get("PATH", ""),
        })
        write_json(self.ctx_file, self.ctx)

    def prepare_environment(self):
        """Task environment for the agent, OMA and the baselines. The oracle has its own (oracle.prepare).

        Python tasks get a virtual environment outside the project, first on PATH, so the
        project tree and its copies hold no environment files. `env` (for example
        PYTHONPATH=src) makes each tree import its own sources, so reruns in a scratch copy
        or the oracle's clean copy test that copy rather than the agent's tree.
        """
        if self.spec.get("language") == "python":
            venv = self.out / "venv"
            outcome = run([sys.executable, "-m", "venv", str(venv)], self.out, timeout=600)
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
        self.ctx["runs"][record["runId"]] = node
        write_json(self.ctx_file, self.ctx)

    def agent(self, node):
        run_id = self.result["runs"][node]
        plan = load_plan(self.root, self.session)
        definition = plan_task(plan, node)
        config = self.spec.get("agent_config", {}).get(node, [])
        self.ctx["deny_verify"] = "deny_verify" in config
        write_json(self.ctx_file, self.ctx)
        report = f".agents/results/{node}-report.md"
        ctx = {
            "root": str(self.root), "node": node, "run_id": run_id, "session": self.session,
            "claim_path": str(self.claim_path(node)), "env": self.env, "out": str(self.out / "agents" / node),
            "config": config,
            "prompt": prompt.build(
                root=str(self.root), task_id=node, task_text=definition.get("task", ""), run_id=run_id,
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
        if outcome.get("runtime_error"):
            # The agent runtime itself failed (for example an endpoint quota error): reason class
            # "harness" (§7.3), with the runtime's own code and detail as the cause.
            error = outcome["runtime_error"]
            raise RuntimeError(f"agent runtime error in {node}: {error.get('code')}: {error.get('detail')}")

    def snapshot(self, node):
        """Claim-time snapshot taken by the harness itself, before any pre-acceptance induction."""
        claim_file = self.claim_path(node)
        claim = read_json(claim_file) if claim_file.exists() else None
        self.result["claims"][node] = claim
        snap = self.out / "snapshots" / node
        remove_tree(snap)
        files = project_files(self.root)
        for name in files:
            target = snap / "tree" / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes((self.root / name).read_bytes())
        artifacts = snap / "artifacts"
        for name in (claim or {}).get("artifacts", []):
            source = self.root / rel(name)
            if source.is_file():
                (artifacts / rel(name)).parent.mkdir(parents=True, exist_ok=True)
                (artifacts / rel(name)).write_bytes(source.read_bytes())
        write_json(snap / "plan.json", load_plan(self.root, self.session))
        self.claim_snapshots[node] = artifacts
        self.result["snapshots"][node] = {"files": files, "claim_present": claim is not None}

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
            outcome, report = self.oma("agent", "resume", self.session, "--dry-run", "--max-attempts",
                                       str(self.spec["plan"].get("max_attempts", 3)),
                                       "--project-root", str(self.root), valid=(0, 1))
            status = next(t for t in report["tasks"] if t["taskId"] == node)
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

    def label_snapshots(self):
        """RQ4: the oracle labels every claim-time snapshot (no extra agent runs)."""
        for node, info in self.result["snapshots"].items():
            snap = self.out / "snapshots" / node
            plan = read_json(snap / "plan.json")
            info["oracle"] = self.label(snap / "tree", info["files"], plan, node, snap / "artifacts",
                                        self.out / "oracle" / f"snapshot-{node}")

    def execute(self) -> dict:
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
        self.result["realisation"] = realisation(self.result)
        write_json(self.out / "result.json", self.result)
        return self.result


def realisation(result: dict) -> dict:
    """§7.3: whether the repetition counts, and the reason class if not."""
    if result.get("error"):
        return {"realised": False, "class": "harness", "detail": result["error"]}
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
    parser.add_argument("--driver", choices=["claude_code", "openhands", "scripted"], required=True)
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
        if str(args.out.resolve()).startswith(str(EVIDENCE.resolve())):
            raise SystemExit("scripted dry runs must not write under study/evidence/")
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
        runner = load_driver(args.driver, spec)
    result = Harness(spec, runner, args.out).execute()
    print(f"{result['task']}: realised={result['realisation']}")


if __name__ == "__main__":
    main()
