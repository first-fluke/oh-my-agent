#!/usr/bin/env python3
"""What `oma agent resume` starts as the agent of a session: a small program around the agent (DESIGN-2.md, section 8.1).

OMA hands over its prompt after `--task`. This program starts the agent with the settings and the box of round two, waits for its
end, copies the project, and ends with the status of the agent. OMA then decides about the claim.

STUDY_SESSION names the file that session.py has written for it. A usage limit, a refused key and a fault of the harness go to
`stopped.json`. After that, this program starts no agent any more, and session.py ends the session.
"""
from __future__ import annotations

import json
import os
import re
import sys
import traceback
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from harness.drivers.base import NOT_PINNED  # noqa: E402
from harness.scripted_runner import ScriptedRunner  # noqa: E402
from round2.agents import load_driver  # noqa: E402
from round2.attempt import keep, named, read_claim, run_record  # noqa: E402
from round2.session import short  # noqa: E402
from studylib.common import read_json, write_json  # noqa: E402

# How OMA's prompt names the task, the run and the place of the claim (cli/state/agent-results.ts, `agentResultInstructions`).
NAMED = {"node": r"^Task: (\S+)$", "run_id": r"^Run: (\S+)$", "claim_path": r"^Write (.*\.claim\.json) as JSON: "}


def records(state: Path) -> dict:
    """What OMA has decided about every run so far."""
    found = (read_json(file) for file in sorted(state.rglob("agent-runs/*.json")))
    return {record["runId"]: short(record, state.parent) for record in found
            if isinstance(record, dict) and "taskId" in record and record["status"] != "running"}


def one_agent(given: dict, prompt: str) -> int:
    out, state = Path(given["out"]), Path(given["state"])
    said = {key: re.search(pattern, prompt, re.M) for key, pattern in NAMED.items()}
    if not all(said.values()):
        raise RuntimeError("OMA's prompt does not name the task, the run and the claim as expected")
    said = {key: match[1] for key, match in said.items()}
    earlier = [read_json(file) for file in (out / "snapshots").glob("*/about.json")]
    if sum(one["node"] == said["node"] and one["part"] == given["part"] for one in earlier) >= given["limit"]:
        print(f"{said['node']} has had {given['limit']} agents in this part of the session")
        return 1
    name = f"{len(earlier) + 1}-{said['node']}"
    before = records(state)
    shim = read_json(Path(given["shim"]))
    write_json(Path(given["shim"]), {**shim, "runs": {**shim["runs"], said["run_id"]: said["node"]}})
    runner = ScriptedRunner(given["actions"]) if given.get("actions") else load_driver(given["runtime"])
    # What OMA itself gives to its agents: the time limit of the session, if it has one.
    env = {**given["env"], **{key: value for key, value in os.environ.items() if key.startswith("OMA_EXECUTION")}}
    acts = name if name in (given.get("actions") or {}) else said["node"]  # the self-test can give each agent its own script
    outcome = runner.run({"root": given["root"], **said, "node": acts, "session": given["session"], "config": [], "prompt": prompt,
                          "env": env, "out": str(out / "agents" / name), "box": given["box"]})
    claim, dest = read_claim(Path(said["claim_path"])), out / "snapshots" / name
    root, claims = Path(given["root"]), [claim, *(read_claim(file) for file in (out / "snapshots").glob("*/claim.json"))]
    files = keep(root, given["base"], dest, [one for text in claims for one in named(text, root)], tree=True)
    if claim is not None:
        (dest / "claim.json").write_bytes(Path(said["claim_path"]).read_bytes())
    write_json(dest / "run.json", run_record(state, said["run_id"]))
    (dest / "cache-records.jsonl").write_bytes(Path(shim["records"]).read_bytes())
    # Last, because it says that this copy is complete.
    write_json(dest / "about.json", {"node": said["node"], "run_id": said["run_id"], "part": given["part"], "outcome": outcome,
                                     "files": files, "claim_present": claim is not None, "records": before})
    for stream in ("events.jsonl", "stdout.txt"):  # what OMA would have seen without this program
        if (file := out / "agents" / name / stream).exists():
            sys.stdout.write(file.read_text(encoding="utf-8", errors="replace"))
    error = outcome.get("runtime_error") or {}
    if error.get("code") == NOT_PINNED or error.get("limit") and claim is None:  # as in round one, a limit after the claim costs nothing
        write_json(out / "stopped.json", {"agent": name, "limit": error.get("limit"), "detail": f"{error['code']}: {error['detail']}"})
    status = outcome.get("process_exit", outcome["exit"])
    return 124 if status is None else status


def main() -> int:
    given = read_json(Path(os.environ["STUDY_SESSION"]))
    stopped = Path(given["out"]) / "stopped.json"
    if stopped.exists():
        return 75
    try:
        return one_agent(given, sys.argv[sys.argv.index("--task") + 1])
    except Exception as error:  # noqa: BLE001 - a fault of the harness, which must not look like one of the agent
        write_json(stopped, {"agent": "the program around it", "limit": None, "detail": f"{type(error).__name__}: {error}",
                             "traceback": traceback.format_exc()})
        print(json.dumps({"fault": str(error)}))
        return 1


if __name__ == "__main__":
    sys.exit(main())
