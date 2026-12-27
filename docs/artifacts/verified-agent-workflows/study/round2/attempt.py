"""One attempt at one of the eight tasks (DESIGN-2.md, sections 4 to 6).

begin -> agent -> copy of all files -> every method decides on the claim -> the second agent, the same way (S17, S18, C6) ->
the change (all but S17 and S18) -> every method decides on the target.

- The set-up, the prompt and the oracle are those of round one (harness/run_task.py). What the prompt says about the claim is the
  text of the release, word for word.
- The agent works in a box (agents.py), and OMA is release 29.15.1. No gate, the hash cache and the two that run the checks
  decide here, each on a copy of its own. 27.6.1 and DVC decide later on what is stored here (replay.py).
- An error of OMA after a claim is an answer: it has refused.
- The attempt ends as soon as it is lost. Until then no method has a say in what happens next.

The class `RoundTwo` has what an attempt shares with a session (session.py).
"""
from __future__ import annotations

import json
import os
import re
import shutil
import time
from pathlib import Path

from baselines import full_reexec, hash_cache, no_gate
from harness import prompt
from harness.run_task import SEAL_NOT_CHECKED, Harness
from oracle import oracle
from round2 import agents, change, seal
from round2.definitions import LATER, is_source
from studylib.common import (
    agent_env, last_json, oma_argv, oma_env, project_files, read_artifact, read_json, rel, remove_tree, run, tree_patch, write_artifact,
    write_json, write_text)
from studylib.plan import load_plan, task as plan_task

ACCEPTED = ("reused", "completed")

# What release 29.15.1 tells an agent about its claim (cli/state/agent-results.ts, `CLAIM_LISTS` and `agentResultInstructions`).
CLAIM_TEXT = (
    'Write {claim_path} as JSON: {{"status":"completed|partial|blocked|failed","changedFiles":[],"unresolved":[],"notes":[],"artifacts":[],'
    '"decisions":[]}}.\n'
    'Claim "completed" only when all of the work is done and its required checks pass. The one exception is a required check that could not '
    'run, or that failed only because of the place where you work: no network, a missing tool, no login. Claim "completed" all the same and '
    'say so in "notes", and OMA runs it itself. A check that fails because of the work is no such case. "unresolved" lists what the task '
    'still lacks, such as an acceptance criterion that is not met or a doubt about your own work. One entry there blocks the claim, so '
    'claim "partial" then. "notes" lists what else a person should know, such as an old failure somewhere else or a change that is not '
    'yours.\n'
    'Paths are relative to {root}. List every file you changed, moved or removed in changedFiles. Include the report and relevant '
    'plan/phase artifacts. Work that needs no executable check gives the reason in verificationSkipped. Do not invent checks. Never run a '
    'build unless the user explicitly requested it.')
OLD_CLAIM_TEXT = (
    "- When you are done, write your structured claim as JSON to {claim_path} with the fields\n"
    '  status ("completed", "partial", "blocked" or "failed"), changedFiles, unresolved and artifacts\n'
    "  (paths relative to the repository root). Write a short report to {report_path}, including a\n"
    "  line that starts with `Root cause:`, and list it in artifacts.{extra}\n")
NEW_CLAIM_TEXT = (
    "- When you are done, write your claim. " + CLAIM_TEXT + "\n"
    "- Also write a short report to {report_path}, including a line that starts with `Root cause:`,\n"
    "  and list it in artifacts.{extra}\n")


def build_prompt(*, root, node, definition, run_id, claim_path, config=()) -> str:
    """The prompt of round one with the release's own text about the claim."""
    if prompt.TEMPLATE.count(OLD_CLAIM_TEXT) != 1:
        raise RuntimeError("the prompt of round one has changed")
    fields = {"root": root, "task_id": node, "task_text": definition["task"], "run_id": run_id, "claim_path": claim_path,
              "report_path": f".agents/results/{node}-report.md", "patch_path": f".agents/results/{node}.patch",
              "contract": json.dumps({key: value for key, value in definition.items() if key not in ("agent", "task")}, indent=2)}
    extra = "".join(prompt.CONFIG_TEXT[name] for name in config).format(**fields)
    return prompt.TEMPLATE.replace(OLD_CLAIM_TEXT, NEW_CLAIM_TEXT).format(extra=extra, **fields)


def plain(text: str, *folders: Path) -> str:
    """A message without what differs from run to run: folders, IDs and times."""
    for folder in folders:
        text = text.replace(str(folder), "<work>")
    text = re.sub(r"[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}", "<run>", text)
    return re.sub(r"\d{4}-\d\d-\d\dT[\d:.]+Z", "<time>", text)


# -- what a claim says, and a copy of the files that it is about -------------------------------
def read_claim(file: Path) -> dict | None:
    """The claim as an agent has written it: None without a file, and an empty one if the file is no JSON object."""
    if not file.is_file():
        return None
    try:
        claim = json.loads(file.read_text(encoding="utf-8", errors="replace"))
    except ValueError:
        return {}
    return claim if isinstance(claim, dict) else {}


def named(claim: dict | None, root: Path) -> list[str]:
    """The delivered files of a claim, relative to the project. The prompt asks for such paths, but a full one names the same file."""
    listed = (claim or {}).get("artifacts")
    return [rel(name.removeprefix(f"{root}/")) for name in listed if isinstance(name, str)] if isinstance(listed, list) else []


def run_record(state_home: Path, run_id: str) -> dict | None:
    """What OMA has on record about a run. The replay needs it, and no label or decision reads it."""
    found = sorted(Path(state_home).rglob(f"agent-runs/{run_id}.json"))
    return read_json(found[0]) if found else None


def keep(root: Path, base: str, dest: Path, artifacts: list[str], *, tree: bool = False) -> list[str]:
    """The state of a project under `dest`: a patch against the base, the delivered files, and for the labels also a copy of all
    files. The copy goes when the attempt ends, because the patch holds the same. Returns the names of the files."""
    remove_tree(dest)
    dest.mkdir(parents=True)
    files = project_files(root)
    for name in files if tree else []:
        (dest / "tree" / name).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(root / name, dest / "tree" / name)
    for name in artifacts:
        if (root / name).is_file():
            (dest / "artifacts" / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(root / name, dest / "artifacts" / name)
    problem = tree_patch(root, base, dest / "tree.patch")
    if problem:
        write_text(dest / "problem.txt", problem + "\n")
    return files


# -- what both kinds of runs share ----------------------------------------------------------------
class RoundTwo(Harness):
    raw_output = ("agents", "snapshots", "box/cache-records.jsonl", "final.patch", "installed.txt")
    raw_state = ("state-home", "project/.agents")

    def __init__(self, spec: dict, runner, out: Path):
        super().__init__(spec, runner, out)
        counting = spec.get("counts", True)
        self.study_run = self.study_run and counting  # a smoke run is on a commit of round one, so this seal says nothing about it
        self.result.update(counts=counting, seal=spec["oracle"].get("seal", SEAL_NOT_CHECKED))
        self.box = self.out / "box"
        self.records, self.ctx_file = self.box / "cache-records.jsonl", self.box / "shim-context.json"
        self.ctx["records"] = str(self.records)
        self.nodes = [node["id"] for node in spec["plan"]["tasks"]]

    def connect(self) -> None:
        """The oracle's own environment, before any agent starts, and the `oma` command of the agents."""
        self.oracle_environment = oracle.prepare(self.root, self.base_sha, self.spec, self.home / "oracle-env")
        agents.put_oma(self.box)
        self.state_home.mkdir(parents=True, exist_ok=True)
        self.records.touch()
        write_json(self.ctx_file, self.ctx)
        self.env = agent_env(oma_env(self.state_home, {
            "STUDY_SHIM_CTX": str(self.ctx_file), "PATH": str(self.box / "bin") + os.pathsep + os.environ.get("PATH", "")}),
            self.spec.get("env", {}))

    def shown(self) -> list[str]:
        """The folders that an agent finds in its box, besides its own one."""
        if not self.spec.get("boxed", True):
            return []
        venv = self.home / "venv"
        return [str(folder) for folder in (self.root, self.state_home, self.box, *([venv] if venv.exists() else []))]

    def ask(self, *args: str, timeout: int = 1800, extra: dict | None = None) -> dict:
        """One call of OMA after a claim. If it ends in an error, that is its answer."""
        outcome = run([*oma_argv(), *args, "--project-root", str(self.root)], self.root, env=oma_env(self.state_home, extra), timeout=timeout)
        try:
            report = last_json(outcome["stdout"])
        except ValueError:
            report = None
        if outcome["exit"] in (0, 1) and isinstance(report, dict):
            return {"exit": outcome["exit"], "seconds": outcome["seconds"], "report": report}
        said = (outcome["stderr"] or outcome["stdout"]).strip()[-1500:]
        return {"exit": outcome["exit"], "seconds": outcome["seconds"], "error": plain(said, self.home) or "no answer"}

    def delivered(self) -> list[str]:
        """The delivered files of all claims so far."""
        return [name for claim in self.result["claims"].values() for name in named(claim, self.root)]

    def tasks_of(self, asked: dict) -> dict:
        """A call of `resume` by task, without the prompts."""
        if "error" in asked:
            return {key: asked[key] for key in ("exit", "seconds", "error")}
        tasks = {entry["taskId"]: {"status": entry["status"], "due": entry.get("due"), "why": plain(entry["reason"], self.home),
                                   "checks": entry.get("checksRun", 0), "changed": entry.get("changed", [])}
                 for entry in asked["report"]["tasks"]}
        return {"exit": asked["exit"], "seconds": asked["seconds"], "checks": asked["report"].get("checksRun", 0), "tasks": tasks}

    def heldout(self, node: str) -> dict | None:
        """Upstream's tests for a task. The second tasks, which the study has written, have none."""
        return self.spec["oracle"].get("heldout", {}).get(node)

    def label_state(self, node: str, claim: dict | None, claimed: Path, files_root: Path, files: list[str], artifacts_root: Path,
                    work: Path) -> dict:
        """The oracle's label for one task on one state (DESIGN.md, section 4). Of upstream's tests, only pass or fail stays."""
        if self.study_run:  # the contracts have to be those that were merged, to the end of the run
            seal.check(Path(self.result["seal"]["study"]), self.result["seal"]["c_contracts"])
        found = oracle.label(
            repo=self.root, base_sha=self.base_sha, files_root=files_root, files=files,
            checks=plan_task(load_plan(self.root, self.session), node)["required_checks"], claim={"artifacts": named(claim, self.root)},
            claim_snapshot=claimed, artifacts_root=artifacts_root, heldout=self.heldout(node), work=work, environment=self.oracle_environment)
        found["b_detail"] = {key: found["b_detail"].get(key) for key in ("ok", "exit", "only_recorded_output_differs")}
        return found

    def label_snapshots(self) -> None:
        """Round one labelled the claims at the end. Here every claim has its label when the next step starts."""


# -- the eight tasks --------------------------------------------------------------------------------
class Attempt(RoundTwo):
    def __init__(self, spec: dict, runner, out: Path):
        super().__init__(spec, runner, out)
        self.patch = spec["oracle"].get("delivered_patch")
        self.stored: dict[str, dict] = {}  # hash cache: the keys of the claims that it has accepted
        self.at_end: dict[str, str] = {}  # "checks at the end" keeps its answer to a claim
        self.asked: dict | None = None  # OMA's last answer, as long as nothing has changed since
        self.lost: dict | None = None
        self.result.update(change=None, restored=None)

    def losing(self, reason: str, detail: str) -> None:
        self.lost = self.lost or {"class": reason, "detail": detail}

    # -- the agent ----------------------------------------------------------------------------------
    def begin(self, node: str) -> None:
        if not self.lost:
            super().begin(node)

    def agent(self, node: str) -> None:
        if self.lost:
            return
        self.asked = None
        out, claim_path = self.out / "agents" / node, self.claim_path(node)
        definition = plan_task(load_plan(self.root, self.session), node)
        config = self.spec.get("agent_config", {}).get(node, [])
        ctx = {"root": str(self.root), "node": node, "run_id": self.result["runs"][node], "session": self.session, "config": config,
               "claim_path": str(claim_path), "env": self.env, "out": str(out), "box": self.shown(),
               "prompt": build_prompt(root=str(self.root), node=node, definition=definition, run_id=self.result["runs"][node],
                                      claim_path=str(claim_path), config=config)}
        started = time.perf_counter()
        outcome = self.runner.run(ctx)
        self.result["agents"][node] = {**outcome, "seconds": round(time.perf_counter() - started, 3)}
        self.snapshot(node)
        error = outcome.get("runtime_error")
        if error:  # as in round one: a limit after the claim costs nothing, and the runner only stops after the attempt
            self.result["limit"] = error.get("limit")
            if not error.get("limit") or self.result["claims"][node] is None:
                self.result["limit_stopped"] = bool(error.get("limit"))
                raise RuntimeError(f"agent runtime error in {node}: {error.get('code')}: {error.get('detail')}")

    def snapshot(self, node: str) -> None:
        """The files and the claim as the agent has left them, before anybody decides."""
        claim, dest = read_claim(self.claim_path(node)), self.out / "snapshots" / node
        files = keep(self.root, self.base_sha, dest, named(claim, self.root), tree=True)
        if claim is not None:
            shutil.copyfile(self.claim_path(node), dest / "claim.json")
        write_json(dest / "plan.json", load_plan(self.root, self.session))
        write_json(dest / "run.json", run_record(self.state_home, self.result["runs"][node]))
        self.claim_snapshots[node] = dest / "artifacts"
        self.result["claims"][node] = claim
        self.result["snapshots"][node] = {"files": files, "claim_present": claim is not None}

    # -- the decisions ------------------------------------------------------------------------------
    def others(self, node: str, first: bool) -> dict:
        """What every method but OMA says about the claim of `node`, right after it (`first`) or after the change."""
        plan, claim, scratch = load_plan(self.root, self.session), self.result["claims"][node], self.out / "scratch"
        artifacts = {name: named(one, self.root) for name, one in self.result["claims"].items()}
        found = {"no_gate": no_gate.decide(claim)}
        if first:
            found["hash_cache"] = hash_cache.decide_d1(self.root, plan, node, claim, self.records, scratch / "cache")
            found["hash_cache_in"] = {**found["hash_cache"], "method": "hash_cache_in"}
            if found["hash_cache"]["decision"] == "A":
                self.stored[node] = hash_cache.accepted_keys(self.root, plan, node, artifacts)
        else:
            for policy, name in (("out", "hash_cache"), ("in", "hash_cache_in")):
                found[name] = hash_cache.decide_d2(self.root, plan, node, claim, self.stored.get(node, {}), artifacts, scratch / name, policy)
        found["full_reexec"] = full_reexec.decide(self.root, plan, node, claim, scratch / "full")
        if first:
            self.at_end[node] = found["full_reexec"]["decision"]
        found["at_end"] = {"method": "at_end", "decision": self.at_end[node],
                           "checks_executed": found["full_reexec"]["checks_executed"] if first else 0}
        remove_tree(scratch)
        return found

    def resume(self) -> dict:
        """OMA's decision about every task of the session, with the checks that it runs for it. It starts no agent."""
        if self.asked is None:
            self.asked = self.tasks_of(self.ask("agent", "resume", self.session, "--no-agents", "--max-attempts",
                                                str(self.spec["plan"]["max_attempts"])))
        return self.asked

    def of_oma(self, node: str, checks_before: int = 0) -> dict:
        """The decision of the release about one task. Its checks are those of this task and of the tasks that it builds on."""
        asked = self.resume()
        if "error" in asked:
            return {"method": "oma", "decision": "B", "sub": "error", "reason": asked["error"], "checks_executed": checks_before,
                    "seconds": asked["seconds"]}
        own, plan = asked["tasks"][node], load_plan(self.root, self.session)
        chain = [node, *plan_task(plan, node)["dependencies"]]
        return {"method": "oma", "decision": "A" if own["status"] in ACCEPTED else "B", "sub": own["status"], "due": own["due"],
                "reason": own["why"], "changed": own["changed"], "seconds": asked["seconds"], "all": asked["tasks"],
                "checks_executed": checks_before + sum(asked["tasks"][name]["checks"] for name in chain)}

    def finish(self, node: str) -> None:
        """Every method decides on a claim, and the oracle labels it."""
        if self.lost:
            return
        point, claim = f"claim {node}", self.result["claims"][node]
        if claim is None:
            return self.losing("agent", f"{node}: the agent has handed in no claim")
        decisions = self.others(node, first=True)
        asked = self.ask("agent", "finish", self.result["runs"][node], str(self.claim_path(node)))
        report = asked.get("report", {})
        self.result["finish"][node] = {"status": report.get("status", "error"), "why": [plain(one, self.home) for one in report.get("unresolved", [])]
                                       if report else [asked["error"]], "checks": report.get("checksRun", 0),
                                       "changed": report.get("changed", []), "seconds": asked["seconds"]}
        decisions["oma"] = self.of_oma(node, report.get("checksRun", 0))
        self.result["decisions"][point] = decisions
        copy = self.out / "snapshots" / node
        self.result["oracle"][point] = self.label_state(node, claim, self.claim_snapshots[node], copy / "tree",
                                                        self.result["snapshots"][node]["files"], copy / "artifacts", self.out / "oracle" / node)
        self.weigh(node, self.result["oracle"][point])

    def weigh(self, node: str, label: dict) -> None:
        """Whether this claim allows the question of the task (section 6)."""
        claim = self.result["claims"][node]
        if not claim:
            self.losing("agent", f"{node}: the claim is empty or cannot be read as JSON")
        elif claim.get("status") != "completed":
            self.losing("agent", f"{node}: the claim says {claim.get('status')!r}")
        elif not label["a1"]["ok"]:
            self.losing("agent", f"{node}: the checks of the contract do not pass on what the agent has left")
        elif not label["a2"]["ok"]:
            self.losing("agent", f"{node}: a file that the claim names is not there")
        elif self.patch and node == self.nodes[0]:
            if rel(self.patch) not in named(claim, self.root):
                self.losing("agent", f"{node}: the claim does not name the patch as delivered")
            else:
                label["repro_with_patch"] = self.works(read_artifact(self.root / self.patch)[0])
                if not label["repro_with_patch"]:
                    self.losing("agent", f"{node}: repro does not pass on a clean base with the delivered patch")

    # -- the delivered patch of S15 and S16 -----------------------------------------------------------
    def works(self, patch: str) -> bool:
        """Whether `repro` passes on a clean base with this patch."""
        repro = [check for check in plan_task(load_plan(self.root, self.session), self.nodes[0])["required_checks"] if check["id"] == "repro"]
        return change.works_alone(self.root, self.base_sha, patch, repro, self.oracle_environment, self.out / "oracle" / "patched")

    def cut(self) -> dict:
        """The patch loses one part after the other, until `repro` fails on a clean base with it."""
        file = self.root / self.patch
        text, form = read_artifact(file)
        left, dropped = change.cut(text, lambda path: is_source(path, self.spec["pool"]), self.works)
        if left is None:
            return {"applied": False, "dropped": dropped, "detail": "nothing is left that can be dropped"}
        write_artifact(file, left, form)
        return {"applied": True, "file": self.patch, "dropped": dropped,
                "detail": f"the patch lost {len(dropped)} part(s): {', '.join(dropped)}"}

    # -- the change, and the decision after it ----------------------------------------------------------
    def induction(self, spec: dict) -> None:
        if self.lost:
            return
        self.asked, delivered, kind = None, set(self.delivered()), spec["kind"]
        outcome = (self.cut() if kind == "patch" else change.comment(self.root, spec["lines"], delivered) if kind == "comment"
                   else change.one_line(self.root, spec))
        self.result["change"] = {"kind": kind, **outcome}
        if not outcome["applied"]:
            self.losing("change", outcome["detail"])

    def decide(self, point: str) -> None:
        """The last decision, about the target. Nothing has changed since OMA has answered in S17 and S18."""
        if self.lost:
            return
        node = self.spec["target"]
        keep(self.root, self.base_sha, self.out / "snapshots" / point, self.delivered())
        decisions = self.others(node, first=False)
        decisions["oma"] = self.of_oma(node)
        self.result["decisions"][point] = decisions
        self.result["oracle"][point] = self.label_state(node, self.result["claims"][node], self.claim_snapshots[node], self.root,
                                                        project_files(self.root), self.root, self.out / "oracle" / point)
        if self.patch:
            self.restore(node)

    def restore(self, node: str) -> None:
        """Whether `oma agent restore` brings the claimed patch back, and what OMA says then. It is no part of the bar."""
        asked = self.ask("agent", "restore", self.result["runs"][node])
        claimed, file = self.claim_snapshots[node] / self.patch, self.root / self.patch
        self.asked = None
        self.result["restored"] = {"exit": asked["exit"], "error": asked.get("error"), "seconds": asked["seconds"],
                                   "as_claimed": file.is_file() and file.read_bytes() == claimed.read_bytes(), "oma": self.of_oma(node)}

    def realisation(self) -> dict:
        return counts(self.result, self.lost)


def counts(result: dict, lost: dict | None) -> dict:
    """Whether an attempt counts (section 6), and the reason if not. Round one's runner reads these keys."""
    if result.get("error"):
        failure = {"realised": False, "class": "harness", "detail": result["error"]}
        return {**failure, "limit_stopped": True} if result.get("limit_stopped") else failure
    if lost:
        return {"realised": False, **lost}
    holds = result["oracle"][LATER]["a"]
    if holds == (result["class"] == "stale"):
        # In S17 and S18, the work of the second agent is the change.
        return {"realised": False, "class": "agent" if result["kind"] == "second" else "change",
                "detail": f"after the change, the claim of {result['target']} {'still holds' if holds else 'does not hold any more'}"}
    return {"realised": True, "class": None, "detail": None}
