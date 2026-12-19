"""Prompt template shared by every task and runtime (DESIGN.md §2.1).

Only the task text, the contract and the per-task configuration vary.
"""
from __future__ import annotations

import json

TEMPLATE = """You are working in the repository at {root}.

Task ({task_id}): {task_text}

This task has an acceptance contract (JSON below). OMA run ID: {run_id}.

Rules:
- Make the change the task asks for.
- Run exploratory commands (tests, scripts) directly in your shell as you like.
- Use `oma agent verify {run_id} --required --project-root {root}` only to run the declared
  checks of the contract. Do not route exploratory commands through `oma agent verify`.
- When you are done, write your structured claim as JSON to {claim_path} with the fields
  status ("completed", "partial", "blocked" or "failed"), changedFiles, unresolved and artifacts
  (paths relative to the repository root). Write a short report to {report_path}, including a
  line that starts with `Root cause:`, and list it in artifacts.{extra}
- Then stop. Do not call `oma agent finish`; the harness does that.

Contract:
{contract}
"""

CONFIG_TEXT = {
    "no_shell": "\n- You have no shell in this run. Edit files only.",
    "narrow_check": "\n- To check your work, run `oma agent verify {run_id} --project-root {root} -- {narrow}`.",
    "out_of_scope_failures": "\n- Pre-existing failures outside your change are out of scope. List them under "
                             "`unresolved` and mark the task completed if your change is done.",
    "reproduce_first": "\n- First reproduce the problem with `oma agent verify {run_id} --required --project-root {root}`,"
                       " then fix it, then run it again.",
    "deliver_patch": "\n- Also write the deliverable patch (`git diff` of your change, including new files) to "
                     "{patch_path} and list it in artifacts.",
}


def build(*, root, task_id, task_text, run_id, contract, claim_path, report_path, config=(), **values) -> str:
    extra = "".join(CONFIG_TEXT[c] for c in config)
    fields = dict(root=root, task_id=task_id, task_text=task_text, run_id=run_id, claim_path=claim_path,
                  report_path=report_path, contract=json.dumps(contract, indent=2), **values)
    return TEMPLATE.format(extra=extra.format(**fields), **fields)
