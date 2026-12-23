"""Resolution runs after a blocked repetition (DESIGN.md §6.2, Amendment 12).

Every run starts from the same copy of the blocked state. It works in the place where the repetition ran, because
OMA finds its records by the path of the project. There are three kinds:

- `scripted`: no model. It runs the required checks again and claims the current bytes, whatever they are.
- `r1`: OMA's evidence repair, in the blocked session. The agent is told only what OMA's handoff message says.
- `r2`: a product redo, with the original prompt. It has a session of its own, because the next run of a session
  that is blocked for evidence repair (S10, S11) can only be that repair.

The new claim gets a path of its own, so the accepted claim stays where the blocked state has it.
"""
from __future__ import annotations

import shutil
from pathlib import Path

from harness.run_task import SEAL_NOT_CHECKED, Harness, realisation
from harness.scripted_runner import ScriptedRunner
from studylib.common import project_files, remove_tree
from studylib.plan import load_plan, save_plan
from studylib.tasks import install_as_of_base

STATE = ("project", "state-home")
# After which tasks each kind runs (§6.2, §7.2).
KINDS = {"S6": ("r2",), "S10": ("scripted", "r1", "r2"), "S11": ("scripted", "r1", "r2")}


def copy_state(source: Path, target: Path) -> None:
    # Windows cannot copy a file named `nul`, which `2>nul` in Git Bash creates.
    shutil.copytree(source, target, symlinks=True, ignore=shutil.ignore_patterns("nul"))


def kinds(result: dict) -> list[str]:
    """The resolution runs that follow a repetition: none unless it is realised."""
    if not result["realisation"]["realised"]:
        return []
    oma = result["decisions"][result["decision_point"]]["oma"]
    # Without a block for evidence repair there is no handoff message and no repair run.
    repair = oma["sub"] == "blocked" and oma["reason"].startswith("WORKFLOW_EVIDENCE_FAILURE")
    return [kind for kind in KINDS.get(result["task"], ()) if kind == "r2" or repair]


def repair_script(blocked: dict, node: str) -> ScriptedRunner:
    runner = ScriptedRunner({node: [{"verify": "required"}, {"claim": blocked["claims"][node]}]})
    runner.name = "scripted-repair"
    return runner


class Resolution(Harness):
    result_name = "resolution.json"

    def __init__(self, spec: dict, runner, out: Path, home: Path, kind: str, blocked: dict):
        """`home` is the work directory of the repetition, and `blocked` its record."""
        node = spec["target"]
        steps = [{"begin": node}, {"agent": node}, {"finish": node}, {"decide": "after"}]
        super().__init__({**spec, "schedule": steps}, runner, out, home)
        self.kind, self.blocked = kind, blocked
        self.study_run = self.result["seal"] != SEAL_NOT_CHECKED  # also for the scripted repair
        self.result["resolution"] = kind

    def setup(self):
        remove_tree(self.out)
        self.out.mkdir(parents=True)
        self.restore()
        self.base_sha = self.result["base_sha"] = self.blocked["base_sha"]
        if self.spec.get("repo"):
            install_as_of_base(self.spec, self.root)
        self.prepare_environment()
        node = self.spec["target"]
        if self.kind == "r2":
            plan = load_plan(self.root, self.session)
            self.session = self.ctx["session"] = f"{self.session}-redo"
            save_plan(self.root, self.session, plan)
        else:
            # The handoff message names OMA's own path for the claim, and `begin` had printed it. The harness keeps
            # claims in the project, so without this copy the message would name a file that does not exist.
            shutil.copyfile(super().claim_path(node), self.blocked["oma_claim_paths"][node])
        self.connect()

    def restore(self):
        kept = self.home / "blocked"
        if not kept.exists():
            # The first resolution run of this repetition: nothing has touched the blocked state yet.
            partial = self.home / "blocked.new"
            remove_tree(partial)
            for name in STATE:
                copy_state(self.home / name, partial / name)
            partial.rename(kept)
        for name in STATE:
            remove_tree(self.home / name)
            copy_state(kept / name, self.home / name)

    def claim_path(self, node) -> Path:
        return super().claim_path(f"{node}-2")

    def assignment(self, node, definition):
        if self.kind == "r2":
            return super().assignment(node, definition)
        return self.blocked["decisions"][self.blocked["decision_point"]]["oma"]["reason"], []

    def finish(self, node):
        """An agent that ends without a new claim has not resolved the block. That is an outcome, not a failure."""
        if self.result["claims"][node] is None:
            self.result["finish"][node] = {"status": "no claim", "unresolved": [], "seconds": 0}
        else:
            super().finish(node)

    def decide(self, point):
        """What OMA says about the state after the run, and the oracle's label for it."""
        node = self.spec["target"]
        _, _, status = self.resume_status(node)
        self.result["resume"] = {"status": status["status"], "reason": status["reason"]}
        self.result["oracle"][point] = self.label(self.root, project_files(self.root), load_plan(self.root, self.session),
                                                  node, self.root, self.out / "oracle")

    def label_snapshots(self):
        """RQ4 counts the claims of the repetitions only."""

    def realisation(self) -> dict:
        return realisation(self.result) if self.result["error"] else {"realised": True, "class": None, "detail": None}
