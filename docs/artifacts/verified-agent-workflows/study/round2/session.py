"""One session of three tasks that build on each other (DESIGN-2.md, section 8).

`oma agent resume` starts every agent, with OMA's own prompt. What it starts is agent_program.py, a small program around the agent
of this round. It gives the agent its settings and its box, and it copies the project when the agent has ended.

- First part: `resume` with a limit of three agents for each task. One call starts at most one agent for a task. So the harness
  calls again as long as a task is open and the last call has started an agent.
- Then, if OMA accepts all three tasks, one line of a product file changes, so that a check of the first task fails.
- Second part: `resume` may start up to three more agents for each task.
- The oracle labels every copy, for the task of that agent and for all tasks before it, and the files at the end.

The other methods decide later, on the copies (replay.py). The names of the copies are `<number>-<task>`, in the order of the agents.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

from oracle import oracle
from round2 import change
from round2.attempt import ACCEPTED, RoundTwo, keep, plain, read_claim
from studylib.common import project_files, read_json, remove_tree, write_text
from studylib.plan import load_plan, task as plan_task

PER_PART = 3  # agents for each task
VENDOR = "study-agent"
ENTRY = f"""vendors:
  {VENDOR}:
    command: "%s"
    prompt_flag: "--task"
"""
# For a task that has never run, OMA takes the program of this setting. A preset with a name that OMA does not know leaves it at
# that: with `auto`, it takes no program but those that it has an entry for itself.
DEFAULT = f"model_preset: study\nagents:\n  default: {{cli: {VENDOR}}}\n"
PROGRAM = Path(__file__).resolve().parent / "agent_program.py"


class SessionRun(RoundTwo):
    def __init__(self, spec: dict, runner, out: Path):
        super().__init__(spec, runner, out)
        self.program = self.out / "program.json"
        self.result.update(calls=[], labels={}, records={}, first=None, broken=None, second=None, back=None)

    def connect(self) -> None:
        """OMA gets one entry in its configuration, the same for both agents: which program it starts."""
        super().connect()
        start = self.out / "start-agent"
        write_text(start, f'#!/bin/sh\nexec "{sys.executable}" -B "{PROGRAM}" "$@"\n')
        start.chmod(0o755)
        write_text(self.root / ".agents/skills/oma-orchestration/config/cli-config.yaml", ENTRY % start)
        write_text(self.root / ".agents/oma-config.yaml", DEFAULT)

    # -- what the small program has left ------------------------------------------------------------
    def copies(self) -> list[Path]:
        return sorted((self.out / "snapshots").glob("*-*"), key=lambda folder: int(folder.name.split("-")[0]))

    def started(self, part: str | None = None) -> dict:
        """How many agents each task has had, in all or in one part."""
        found = dict.fromkeys(self.nodes, 0)
        for folder in self.copies():
            about = read_json(folder / "about.json")
            found[about["node"]] += part in (None, about["part"])
        return found

    def gather(self) -> None:
        """The new copies: their claims, the outcome of their agents, and what OMA had decided when the next one started."""
        for folder in self.copies():
            about = read_json(folder / "about.json")
            records = about.pop("records")
            if folder.name not in self.result["agents"]:
                self.result["agents"][folder.name] = about.pop("outcome")
                self.result["snapshots"][folder.name] = {"files": about.pop("files"), **about}
                self.result["claims"][folder.name] = read_claim(folder / "claim.json")
                failure = self.result["agents"][folder.name].get("runtime_error") or {}
                self.result["limit"] = self.result["limit"] or failure.get("limit")  # the runner stops after this session
            for run_id, record in records.items():
                self.result["records"].setdefault(run_id, record)
        for file in sorted(self.state_home.rglob("agent-runs/*.json")):
            record = read_json(file)
            if isinstance(record, dict) and "taskId" in record:
                self.result["records"].setdefault(record["runId"], short(record, self.home))

    # -- the parts --------------------------------------------------------------------------------------
    def agent(self, part: str) -> None:
        """All agents of one part. OMA starts them."""
        if part == "second" and not self.result["broken"]["applied"]:
            return
        used = self.started()
        limit = PER_PART if part == "first" else max(used.values()) + PER_PART
        # The order of the keys stays, because a scripted agent goes by it.
        write_text(self.program, json.dumps({
            "part": part, "limit": PER_PART, "root": str(self.root), "out": str(self.out), "session": self.session,
            "runtime": self.spec["runtime"], "actions": self.spec.get("runner_actions"), "env": self.env, "box": self.shown(),
            "shim": str(self.ctx_file), "base": self.base_sha, "state": str(self.state_home)}))
        temp = self.out / "tmp"  # OMA keeps the output of its agents there while they work
        temp.mkdir(exist_ok=True)
        while True:
            before = len(self.copies())
            asked = self.tasks_of(self.ask("agent", "resume", self.session, "--max-attempts", str(limit), timeout=5 * 3600,
                                           extra={"STUDY_SESSION": str(self.program), "TMPDIR": str(temp)}))
            self.gather()
            self.result["calls"].append({"part": part, "limit": limit, "agents": [folder.name for folder in self.copies()[before:]], **asked})
            stopped = self.out / "stopped.json"
            if stopped.exists():
                self.stop(read_json(stopped))
            accepted = [name for name, entry in asked.get("tasks", {}).items() if entry["status"] in ACCEPTED]
            if "error" in asked or len(accepted) == len(self.nodes) or len(self.copies()) == before:
                self.result[part] = {"accepted": accepted, "all": len(accepted) == len(self.nodes), "agents": self.started(part),
                                     "error": asked.get("error")}
                return

    def stop(self, why: dict) -> None:
        """Something from outside has ended the session: a limit, a refused key, or a fault of the harness."""
        self.result["limit"], self.result["limit_stopped"] = why.get("limit"), bool(why.get("limit"))
        raise RuntimeError(f"the session was stopped in {why['agent']}: {why['detail']}")

    def induction(self, breaks: list[dict]) -> None:
        """The first of the prepared changes that applies and makes a check of the first task fail."""
        first, tried = plan_task(load_plan(self.root, self.session), self.nodes[0])["required_checks"], []
        self.result["broken"] = {"applied": False, "tried": tried, "detail": "OMA has not accepted all three tasks"}
        if not self.result["first"]["all"]:
            return
        work = self.out / "oracle" / "broken"
        for spec in breaks:
            copy = oracle.clean_copy(self.root, self.base_sha, self.root, project_files(self.root), work, self.oracle_environment)
            found = change.one_line(copy, spec)
            if found["applied"]:
                found["failed"] = [one["check"] for one in oracle.check_a1(copy, first, self.oracle_environment)["results"]
                                   if one["exit"] not in (0, None)]
            tried.append(found)
            remove_tree(work)
            if found.get("failed"):
                self.result["broken"] = {**change.one_line(self.root, spec), "tried": tried, "failed": found["failed"]}
                return
        self.result["broken"]["detail"] = "none of the prepared changes makes a check of the first task fail"

    def decide(self, point: str) -> None:
        """The labels of all copies, and whether the session is back at its end."""
        claims = [(folder, read_json(folder / "about.json")["node"]) for folder in self.copies()]
        for index, (folder, node) in enumerate(claims):
            files, found = self.result["snapshots"][folder.name]["files"], {}
            for name in self.nodes[:self.nodes.index(node) + 1]:
                own = [earlier for earlier, task in claims[:index + 1] if task == name and self.result["claims"][earlier.name] is not None]
                if own:  # the task's newest claim
                    found[own[-1].name] = self.label_state(name, self.result["claims"][own[-1].name], own[-1] / "artifacts", folder / "tree",
                                                           files, folder / "artifacts", self.out / "oracle" / folder.name)
            self.result["labels"][folder.name] = found
        keep(self.root, self.base_sha, self.out / "snapshots" / point, self.delivered())
        if self.result["second"]:
            copy = oracle.clean_copy(self.root, self.base_sha, self.root, project_files(self.root), self.out / "oracle" / point,
                                     self.oracle_environment)
            plan = load_plan(self.root, self.session)
            passed = {name: oracle.check_a1(copy, plan_task(plan, name)["required_checks"], self.oracle_environment)["ok"] for name in self.nodes}
            remove_tree(copy)
            self.result["second"]["passed"] = passed
        self.result["back"] = bool(self.result["second"]) and self.result["second"]["all"] and all(self.result["second"]["passed"].values())

    def realisation(self) -> dict:
        """Every session counts that has ended by itself (section 8.3)."""
        if self.result.get("error"):
            failure = {"realised": False, "class": "harness", "detail": self.result["error"]}
            return {**failure, "limit_stopped": True} if self.result.get("limit_stopped") else failure
        return {"realised": True, "class": None, "detail": None}


def short(record: dict, home: Path) -> dict:
    """What OMA has decided about a run, without its receipts."""
    return {"task": record["taskId"], "status": record["status"], "why": [plain(one, home) for one in record.get("unresolved", [])],
            "exit": record.get("exitCode"), "resumed_from": record.get("resumedFrom")}
