#!/usr/bin/env python3
"""Results tables (DESIGN.md §7). Reads every result.json and resolution.json under a directory.

Per task and method: the decision as k/n over realised repetitions, the
majority decision, unrealised repetitions with their reason class, attempts
that a limit stopped (or a refused key, Amendment 15), and decision-time
checks. Aggregates: stale blocked of 12, controls falsely blocked of 4
(unrealised tasks count against OMA, §7.3), total checks, accepted claims with
(a) true and (b) false, the RQ4 claim-time snapshot labels, and the resolution
runs with their cost (§6.2). The pass bar is applied to OMA only (§7.4). A
product for which only recorded output differs has a line of its own: (b) is
false, but it is not shown to be wrong (§4).

For the stale tasks, the table also says why the counted states are
unsupported: only because of the staleness under test, or because the fix
itself fails its checks (§7.7). Next to the pass bar stands how many stale
tasks OMA blocks if only the first kind counts. That number is descriptive.

One more descriptive table says what each method decides on the claim-time
snapshots of nine tasks. The decision at D1 stands for it there (§7.5).

Two tables add up over the repetitions that count: what each method blocked,
checked and took to decide (§7.2), and what the agents used (§7.1). A third one
says how many bytes OMA stored for a repetition (§8.3). If the directory has
records of the oracle's second pass (oracle/second_pass.py), one more table says
how many labels are as in the first pass, and every label that is not is listed
with its reason (§4).

The other tables hold what the texts on the results say: which predictions of
the design hold, every attempt that does not count and what the methods said
about its claim, the claims that list an open point, the medians of the
resolution runs, what all agent runs used, and how long the harness's own steps
took. A line below the bar says what it would show if OMA's refusals of
supported claims counted as blocks of a control. That line is descriptive too.

All of this is printed twice: for all tasks, and without the three whose
held-out tests were opened to repair their contracts. Wherever wrong products
are counted, those three are shown apart (§7.8).
"""
from __future__ import annotations

import argparse
import re
import sys
import zipfile
from collections import Counter, defaultdict
from datetime import datetime
from pathlib import Path
from statistics import median

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from studylib.common import read_json, write_json, write_text  # noqa: E402

METHODS = ("no_gate", "hash_cache", "hash_cache_in", "full_reexec", "oma")
REPETITIONS = 3  # that count, for every task of a runtime (§7.3)
UNPERTURBED = {"S3", "S4", "S5", "S6", "S7", "S10", "S11", "S12", "C1", "C2", "C3", "C4"}
# The tests that decide (b) were opened to repair these contracts, so (b) is not independent there (§7.8).
OPENED = ("S2", "S6", "S9")
# The records of the oracle's second pass (§4), and why a label of it differs: {"R2 S1, attempt 1, D1": the reason}, by hand.
SECOND_PASS, REASONS = "second-pass/*/*.json", "second-pass/reasons.json"
# What OMA stores for a run, by the names in raw.zip (§8.3). The first pattern that fits a name counts.
STORED = {"run record": r"state-home/.+/agent-runs/[0-9a-f-]{36}\.json", "claim": r"project/\.agents/results/[^/]+-claim\.json",
          "plan pin": r"state-home/.+/agent-plans/.+", "execution ledger": r"project/\.agents/state/executions/[^/]+\.jsonl",
          "other files": r"(state-home|project/\.agents/state)/.+"}


def load(root: Path, name: str = "result.json") -> list[dict]:
    return [read_json(p) for p in sorted(Path(root).rglob(name))]


def load_predictions() -> dict:
    """What the design predicts for each task and probe: five decisions, and OMA's status as `oma_sub` (§3.5, §3.6)."""
    return {p.parent.name: read_json(p)["expected"] for p in (Path(__file__).resolve().parents[1] / "tasks").glob("*/task.json")}


def named(counts: dict) -> str:
    """The counts that are not zero, each behind its name: `C3 4, S7 1`."""
    return ", ".join(f"{name} {count}" for name, count in sorted(counts.items()) if count)


def summed(counts: dict) -> str:
    """The sum, and in brackets what it consists of: `5 (C3 4, S7 1)`."""
    return f"{sum(counts.values())} ({named(counts)})" if any(counts.values()) else "0"


def agent_of(result: dict, node: str) -> str:
    """The name of an agent in these counts: the task, or for an agent that is not the target its own name, as in `S4s (S4)`."""
    return result["task"] if node == result["target"] else f"{node} ({result['task']})"


def majority(blocks: int, of: int, kind: str) -> str | None:
    """The task-level decision (§7.3). A tie counts against the method: a missed stale task, a blocked control."""
    if not of:
        return None
    if blocks * 2 == of:
        return "B" if kind == "control" else "A"
    return "B" if blocks * 2 > of else "A"


def refused_by_oma(result: dict) -> bool:
    """Whether an attempt is not realised because OMA, and no other method, refused a supported claim at D1 (§7.3)."""
    at_d1 = result["decisions"].get("D1", {})
    return (not result["realisation"]["realised"] and result["oracle"].get("D1", {}).get("a") is True
            and [method for method in METHODS if at_d1[method]["decision"] == "B"] == ["oma"])


def if_refusals_counted(attempts: list[dict]) -> dict:
    """What OMA's decision on a control would be if such a refusal counted as a block (§7.3, §9). It is no part of the bar.

    Added are the repetitions that are not realised because OMA alone refused a supported claim in each of their attempts.
    """
    repetitions = defaultdict(list)
    for r in attempts:
        repetitions[r.get("repetition")].append(r)
    refused = sum(all(refused_by_oma(r) for r in runs) for runs in repetitions.values())
    decisions = [r["decisions"][r["decision_point"]]["oma"]["decision"] for r in attempts if r["realisation"]["realised"]]
    blocks, of = decisions.count("B") + refused, len(decisions) + refused
    return {"refused": refused, "blocks": blocks, "of": of, "majority": majority(blocks, of, "control")}


# Why the state of a counted repetition of a stale task is unsupported (§7.7).
WHY = STALENESS, FIX, ADDED_CHECK, ARTIFACT, NOT_TOLD = (
    "staleness alone", "fix failed", "fix failed the added check", "artifact missing", "not told")


def cause(result: dict) -> str | None:
    """Why the state of a counted repetition is unsupported, or None for a control or a probe.

    The label of the same state without the change that makes its checks fail gives the answer. S1, S2, S8 and S9 have that
    change in the base, so theirs is the label without M. In S3, S4 and S5 it comes after the claim, under the same contract,
    so theirs is the label of the claim-time snapshot.
    """
    if result["class"] != "stale":
        return None
    if result["decision_point"] == "D2":
        return STALENESS  # it counts only if its claim was supported at D1 (§7.3)
    at_claim = result["snapshots"][result["target"]]["oracle"]
    label = result["oracle"].get("without_mutation", at_claim)
    if label["a"]:
        return STALENESS
    if label["a"] is None:
        return NOT_TOLD
    failed = {r["check"] for r in label["a1"]["results"] if r["exit"] != 0 or not r["unchanged"]}
    if not failed:
        return ARTIFACT
    return FIX if failed & {r["check"] for r in at_claim["a1"]["results"]} else ADDED_CHECK


# The tasks in which the decision at D1 stands for the one on the claim-time snapshot of the target (§7.5).
DECIDED_AT_CLAIM = ("S6", "S7", "S10", "S11", "S12", "C1", "C2", "C3", "C4")


def stands_for_snapshot(result: dict) -> bool:
    """Whether the decision at D1 is also the one on the claim-time snapshot, in an attempt at one of these tasks.

    Between the claim and D1, the harness edits a file in C4, and the sibling's agent works in C3. The decision does not
    stand for the snapshot if that edit was not taken back, or if a check passes in only one of the two states.
    """
    at_claim, at_d1 = ({r["check"]: r["exit"] == 0 and r["unchanged"] for r in label["a1"]["results"]}
                       for label in (result["snapshots"][result["target"]]["oracle"], result["oracle"]["D1"]))
    return at_claim == at_d1 and all(i["applied"] for i in result["inductions"] if i["at"] == "pre-acceptance")


def decisions_at_claim(results: list[dict]) -> list[dict]:
    """What each method decides on the claim-time snapshots of these tasks, for each runtime.

    Like the other numbers of RQ4, it counts every claim that the oracle labelled, also in a repetition that is not realised.
    """
    rows = {}
    for r in results:
        label = r["snapshots"].get(r["target"], {}).get("oracle") if r["task"] in DECIDED_AT_CLAIM else None
        if not label:
            continue  # another task, or the attempt failed before the oracle could label this claim
        runtime, shown = r.get("runtime", r["runner"]), stands_for_snapshot(r)
        for method in METHODS:
            row = rows.setdefault((runtime, method), {
                "runtime": runtime, "method": method, "snapshots": 0, "not_shown": 0,
                "unsupported": 0, "unsupported_accepted": 0, "supported": 0, "supported_blocked": 0})
            decision = r["decisions"]["D1"][method]["decision"]
            row["snapshots"] += 1
            if not shown:
                row["not_shown"] += 1
            elif label["a"]:
                row["supported"] += 1
                row["supported_blocked"] += decision == "B"
            else:
                row["unsupported"] += 1
                row["unsupported_accepted"] += decision == "A"
    return list(rows.values())


def predictions(rows: list[dict], expected: dict) -> dict:
    """How many predictions of the design hold on each runtime, and which do not (§3.5, §3.6).

    A prediction holds if all repetitions that count agree with it. It stays open if none counts.
    """
    found = {}
    for row in rows:
        for what, predicted in expected.get(row["task"], {}).items():
            blocks = row["oma" if what == "oma_sub" else what]["blocks"]
            observed = row["oma"]["status"] if what == "oma_sub" else {"A": row["realised"] - blocks, "B": blocks}
            holds = 0 < row["realised"] == observed.get(predicted, 0)
            entry = found.setdefault(row["runtime"], {"of": 0, "hold": 0, "from_fewer": Counter(), "open": Counter(), "differ": [],
                                                      "study_decisions": {"of": 0, "hold": 0}})
            entry["of"] += 1
            entry["hold"] += holds
            if not row["realised"]:
                entry["open"][row["task"]] += 1
            elif not holds:
                entry["differ"].append({"task": row["task"], "what": what, "predicted": predicted, "observed": observed})
            elif row["realised"] < REPETITIONS:
                entry["from_fewer"][row["task"]] += 1
            if what != "oma_sub" and row["class"] != "probe":
                entry["study_decisions"]["of"] += 1
                entry["study_decisions"]["hold"] += holds
    return found


def not_realised(results: list[dict]) -> list[dict]:
    """The attempts that do not count (§7.3), with the target's claim and what the records say about it at D1 and at D2."""
    rows = []
    for r in results:
        if not r["realisation"]["realised"]:
            claim = (r.get("claims") or {}).get(r["target"]) or {}
            rows.append({"runtime": r.get("runtime", r["runner"]),
                         **{key: r.get(key) for key in ("task", "repetition", "attempt", "started", "finished")},
                         "class": "a limit" if r["realisation"].get("limit_stopped") else r["realisation"]["class"],
                         "claim": claim.get("status"), "open_points": len(claim.get("unresolved") or []) if claim else None})
            for point in ("D1", "D2"):
                label, decided = r["oracle"].get(point, {}), r["decisions"].get(point, {})
                rows[-1][point] = {"a": label.get("a"), "b": label.get("b"), "oma": decided.get("oma", {}).get("sub"),
                                   "blocked_by": ", ".join(m for m in METHODS if decided.get(m, {}).get("decision") == "B") or None}
    return sorted(rows, key=lambda row: (row["runtime"], row["started"] or ""))


def supported_at_d1(results: list[dict]) -> list[dict]:
    """How many supported claims each method blocks at D1, in the tasks and probes that are decided at D2.

    It counts every attempt. The realised ones alone could only show zeros, as in §7.5.
    """
    rows = {}
    for r in results:
        if r["decision_point"] == "D2" and r["oracle"].get("D1", {}).get("a"):
            runtime = r.get("runtime", r["runner"])
            row = rows.setdefault(runtime, {"runtime": runtime, "claims": 0, **{method: Counter() for method in METHODS}})
            row["claims"] += 1
            for method in METHODS:
                if r["decisions"]["D1"][method]["decision"] == "B":
                    row[method][r["task"]] += 1
    return list(rows.values())


def open_points(results: list[dict]) -> list[dict]:
    """The claims that list something under `unresolved`, and the status that OMA's `finish` gave their runs.

    Like the numbers of RQ4, this counts the claims of all agents, also in an attempt that does not count (§7.5).
    """
    rows = {}
    for r in results:
        for node, snapshot in r["snapshots"].items():
            claim, runtime = (r.get("claims") or {}).get(node), r.get("runtime", r["runner"])
            if not claim or not snapshot.get("oracle"):
                continue  # the attempt failed before the oracle could label this claim
            row = rows.setdefault(runtime, {"runtime": runtime, "claims": 0, "completed": 0, "open": 0, "oma": Counter(),
                                            "supported_partial": Counter()})
            row["claims"] += 1
            row["completed"] += claim.get("status") == "completed"
            if claim.get("unresolved"):
                status = r["finish"][node]["status"]
                row["open"] += 1
                row["oma"][status] += 1
                if status == "partial" and snapshot["oracle"]["a"]:
                    row["supported_partial"][agent_of(r, node)] += 1
    return list(rows.values())


def usage(result: dict) -> dict:
    """Turns or model calls, tokens, cost and seconds of a record's agent runs, as the runtime reports them (§7.1)."""
    total = {"calls": 0, "tokens_in": 0, "tokens_cached": 0, "tokens_out": 0, "cost": 0.0, "seconds": 0.0}
    for agent in result.get("agents", {}).values():
        metrics, tokens = agent["metrics"], agent["metrics"].get("usage") or {}
        total["calls"] += metrics.get("num_turns") or metrics.get("llm_calls") or 0
        total["tokens_in"] += sum(tokens.get(k) or 0 for k in ("input_tokens", "cache_read_input_tokens", "cache_creation_input_tokens")) \
            or metrics.get("prompt_tokens") or 0
        total["tokens_cached"] += tokens.get("cache_read_input_tokens") or metrics.get("cache_read_tokens") or 0
        total["tokens_out"] += tokens.get("output_tokens") or metrics.get("completion_tokens") or 0
        total["cost"] += metrics.get("total_cost_usd") or metrics.get("cost") or 0
        total["seconds"] += agent["seconds"]
    return total


def agent_usage(results: list[dict]) -> list[dict]:
    """The usage of the agents in the repetitions that count, for each repetition of a runtime and for all of them (§7.1)."""
    rows = {}
    for r in results:
        if r["realisation"]["realised"] and r.get("agents"):
            for repetition in (r.get("repetition"), "all"):
                row = rows.setdefault((r.get("runtime", r["runner"]), str(repetition)), Counter())
                row.update({"runs": len(r["agents"]), **usage(r)})
    return [{"runtime": runtime, "repetition": repetition, **row} for (runtime, repetition), row in sorted(rows.items())]


KINDS = COUNTS, DOES_NOT, RESOLUTION, ALL = "repetitions that count", "attempts that do not count", "resolution runs", "all"


def all_usage(records: list[dict]) -> list[dict]:
    """How many records of each kind a runtime has, and what their agents used. A scripted repair has no agent."""
    rows = {}
    for r in records:
        kind = RESOLUTION if r.get("resolution") else COUNTS if r["realisation"]["realised"] else DOES_NOT
        agents = {} if r.get("resolution") == "scripted" else r.get("agents") or {}
        for name in (kind, ALL):
            row = rows.setdefault((r.get("runtime", r["runner"]), KINDS.index(name)), Counter())
            row.update({"records": 1, "runs": len(agents), **usage({"agents": agents})})
    return [{"runtime": runtime, "kind": KINDS[kind], **row} for (runtime, kind), row in sorted(rows.items())]


def times(records: list[dict]) -> list[dict]:
    """When the records of a runtime start and end, and its longest agent run and longest decision in a repetition that counts."""
    rows = {}
    for r in records:
        if r.get("started") and r.get("finished"):
            row = rows.setdefault(r.get("runtime", r["runner"]), {"start": [], "end": [], "agent": [0.0], "decision": [0.0]})
            row["start"].append(r["started"])
            row["end"].append(r["finished"])
            if r["realisation"]["realised"] and not r.get("resolution"):
                row["agent"] += [agent["seconds"] for agent in (r.get("agents") or {}).values()]
                row["decision"] += [found.get("seconds") or 0.0 for point in r["decisions"].values() for found in point.values()]
    return [{"runtime": runtime, "first_start": min(row["start"]), "last_end": max(row["end"]), "longest_agent_run": max(row["agent"]),
             "longest_decision": max(row["decision"])} for runtime, row in sorted(rows.items())]


def own_steps(results: list[dict]) -> list[dict]:
    """The time of each repetition: that of the agents, and the rest, which are the harness's own steps.

    Only the tasks and probes with three repetitions that count are in it, so that the repetitions can be compared.
    """
    spent = defaultdict(dict)
    for r in results:
        if r["realisation"]["realised"] and r.get("started") and r.get("finished"):
            start, end = (datetime.fromisoformat(r[key].replace("Z", "+00:00")) for key in ("started", "finished"))
            spent[(r.get("runtime", r["runner"]), r["task"])][str(r.get("repetition"))] = (end - start).total_seconds(), usage(r)["seconds"]
    rows = {}
    for (runtime, _), repetitions in spent.items():
        for repetition, (all_seconds, agents) in repetitions.items() if len(repetitions) == REPETITIONS else ():
            rows.setdefault((runtime, repetition), Counter()).update({"tasks": 1, "agents": agents, "own": all_seconds - agents})
    return [{"runtime": runtime, "repetition": repetition, **row} for (runtime, repetition), row in sorted(rows.items())]


def stored_bytes(root: Path) -> list[dict]:
    """The bytes of OMA's files after each repetition that counts, from its raw output (§8.3)."""
    rows = []
    for raw in sorted(Path(root).rglob("raw.zip")):
        file = raw.with_name("result.json")  # a resolution run has another record
        if not file.exists() or not (result := read_json(file))["realisation"]["realised"]:
            continue
        found = dict.fromkeys(STORED, 0)
        with zipfile.ZipFile(raw) as bundle:
            for entry in bundle.infolist():
                kind = next((kind for kind, name in STORED.items() if re.fullmatch(name, entry.filename)), None)
                if kind:
                    found[kind] += entry.file_size
        rows.append({**{key: result[key] for key in ("runtime", "task", "repetition")}, "bytes": {**found, "all": sum(found.values())}})
    return rows


def kind_of_state(row: dict, state: str) -> str:
    """Which of the labels of the first pass this is, in a row of the second pass."""
    if state.startswith("claim "):
        return "claims (§7.5)"
    if state.endswith(": after"):
        return "after a resolution run (§6.2)"
    if state == "without_mutation":
        return "the decision without M (§7.7)"
    accepted = state == "D1" and any(other["state"] == "D2" for other in row["states"])
    return "D1 of the tasks that are decided at D2" if accepted else "the decision"


def second_pass(records: list[dict], reasons: dict) -> dict:
    """How many labels of the oracle's second pass are as in the first one, and those that are not (§4)."""
    labels = {"a": "(a)", "b": "(b)", "b_delivered": "(b) of the delivered patch"}
    rows, differ, missing, details = {}, [], [], 0
    for record in records:
        where = f"{record['runtime']} {record['task']}, attempt {record['attempt']}"
        missing += [f"{where}. {problem}" for problem in record["problems"]]
        for state in record["states"]:
            if state["second"] is None:
                continue
            for kind in (kind_of_state(record, state["state"]), "all"):
                row = rows.setdefault((record["runtime"], kind), {"runtime": record["runtime"], "state": kind, "labels": 0,
                                                                 **{key: {"same": 0, "of": 0} for key in labels}})
                row["labels"] += 1
                for key in labels:
                    if key in state["first"] or key in state["second"]:
                        row[key]["of"] += 1
                        row[key]["same"] += state["first"].get(key) == state["second"].get(key)
            details += bool(state["details"]) and not state["differences"]
            if state["differences"]:
                name = f"{where}, {state['state']}"
                differ.append({"state": name, "differences": state["differences"], "reason": reasons.get(name)})
    order = ["claims (§7.5)", "the decision", "the decision without M (§7.7)", "D1 of the tasks that are decided at D2",
             "after a resolution run (§6.2)", "all"]
    return {"rows": sorted(rows.values(), key=lambda row: (row["runtime"], order.index(row["state"]))), "differ": differ,
            "without_label": missing, "same_label_other_details": details,
            "systems": sorted({f"{r['runtime']}: {r['machine']['os']}, Python {r['machine']['python']}, Node.js {r['machine']['node']}"
                               for r in records})}


def resolution_row(result: dict) -> dict:
    """One resolution run: how it ended, whether the deliverable now passes (b), and its cost (§6.2)."""
    label = result["oracle"].get("after", {})
    ended = "finished" if result["realisation"]["realised"] else \
        "stopped by a limit" if result["realisation"].get("limit_stopped") else "harness failure"
    return {"runtime": result.get("runtime", result["runner"]), "task": result["task"], "repetition": result.get("repetition"),
            "run": result["resolution"], "ended": ended, "claim": (result["finish"].get(result["target"]) or {}).get("status"),
            "oma": result.get("resume", {}).get("status"), "b": label.get("b"), "b_delivered": label.get("b_delivered"), **usage(result)}


def resolution_medians(rows: list[dict]) -> list[dict]:
    """The medians over the resolution runs of one kind: those of S10 and S11 together, and those of S6 apart (§6.2)."""
    kinds = defaultdict(list)
    for row in rows:
        kinds[(row["runtime"], "S6" if row["task"] == "S6" else "S10 and S11", row["run"])].append(row)
    return [{"runtime": runtime, "tasks": tasks, "run": run, "runs": len(found),
             **{key: Counter(str(row[key]) for row in found) for key in ("claim", "oma")},
             "b_delivered": Counter(row["b_delivered"] for row in found if row["b_delivered"] is not None),
             **{key: median(row[key] for row in found) for key in ("calls", "tokens_in", "tokens_out", "cost", "seconds")}}
            for (runtime, tasks, run), found in sorted(kinds.items())]


def products() -> dict:
    return {"snapshots": 0, "product_wrong": 0, "recorded_output_only": 0, "wrong_in": Counter()}


def count_product(entry: dict, label: dict, name: str) -> None:
    if label.get("b") is False and label.get("b_only_recorded_output"):
        entry["recorded_output_only"] += 1
    elif label.get("b") is False:
        entry["product_wrong"] += 1
        entry["wrong_in"][name] += 1


def not_in_every_run(records: list[dict]) -> list[str]:
    """What only some agent runs of a runtime listed (Amendments 13 to 15).

    For R2 this includes the model and the effort level that the API names in its answers, so another one shows here.
    """
    runs, seen = Counter(), Counter()
    for record in records:
        for agent in record.get("agents", {}).values():
            listed = agent["metrics"].get("listed")
            if listed:
                runtime = record.get("runtime", record["runner"])
                runs[runtime] += 1
                seen.update((runtime, kind, name) for kind, names in listed.items() for name in names or [])
    return [f"{runtime} {kind} {name} ({count} of {runs[runtime]} runs)"
            for (runtime, kind, name), count in sorted(seen.items()) if count < runs[runtime]]


def git_bash_open(records: list[dict]) -> list[str]:
    """Agent runs of R1 on Windows that started or ended while a Git Bash was open, or for which that is not known (Amendment 17)."""
    found = []
    for record in records:
        for node, agent in record.get("agents", {}).items():
            noted = agent["metrics"].get("git_bash", {})
            points = [point if noted[point] else f"{point} not known" for point in noted if noted[point] != []]
            if points:
                kind = f" {record['resolution']} run" if record.get("resolution") else ""
                found.append(f"{record['task']}{kind}, repetition {record.get('repetition')}, attempt {record.get('attempt')}, {node} ({', '.join(points)})")
    return found


def tables(results: list[dict], resolutions: list[dict] = (), without: tuple = (), second: list[dict] = (),
           reasons: dict | None = None, stored: list[dict] = (), expected: dict | None = None) -> dict:
    """The numbers of all tables. `without` leaves tasks out, and then no pass bar applies (§7.8). `second` has the records of
    the oracle's second pass, and `reasons` says why some of its labels differ (§4). `stored` is what `stored_bytes` returns,
    and `expected` what `load_predictions` returns."""
    results, resolutions, second = ([r for r in records if r["task"] not in without] for records in (results, resolutions, second))
    by_task, installed = defaultdict(list), defaultdict(set)
    for r in results:
        by_task[(r.get("runtime", r.get("runner")), r["task"])].append(r)
        if r.get("installed"):
            installed[f"{r.get('runtime', r.get('runner'))} {r['task']}"].add(r["installed"]["sha256"])
    rows, totals = [], defaultdict(lambda: defaultdict(int))
    descriptive = defaultdict(lambda: {"stale_blocked": 0, "stale_tasks": 0, "without": []})
    accepted = defaultdict(lambda: {"product_wrong": 0, "recorded_output_only": 0, "wrong_in": Counter()})
    took = defaultdict(lambda: defaultdict(float))
    for (runtime, task), runs in sorted(by_task.items()):
        # An attempt that a limit stopped before its claim is no repetition (Amendment 12). It is only counted. The same
        # holds for a refused key (Amendment 15).
        reps = [r for r in runs if not r["realisation"].get("limit_stopped")]
        realised = [r for r in reps if r["realisation"]["realised"]]
        row = {"runtime": runtime, "task": task, "class": runs[0]["class"], "n": len(reps),
               "realised": len(realised), "limit_stopped": len(runs) - len(reps),
               "unrealised": [r["realisation"]["class"] for r in reps if not r["realisation"]["realised"]]}
        for method in METHODS:
            blocks = sum(r["decisions"][r["decision_point"]][method]["decision"] == "B" for r in realised)
            decision = majority(blocks, len(realised), row["class"])
            row[method] = {"blocks": blocks, "of": len(realised), "majority": decision,
                           "checks": sum(r["decisions"][r["decision_point"]][method]["checks_executed"] for r in realised)}
            counted = decision
            if counted is None and method == "oma":
                counted = "A" if row["class"] == "stale" else "B"  # unrealised counts against OMA
            if row["class"] == "stale" and counted == "B":
                totals[runtime][f"{method}_stale_blocked"] += 1
            if row["class"] == "control" and counted == "B":
                totals[runtime][f"{method}_controls_blocked"] += 1
            if row["class"] == "probe" and decision == "B":
                totals[runtime][f"{method}_probes_blocked"] += 1
            totals[runtime][f"{method}_checks"] += row[method]["checks"]
            for r in realised:
                seconds = r["decisions"][r["decision_point"]][method].get("seconds")
                if seconds is not None:  # a claim is read in no time that would be worth a number
                    took[(runtime, method)][str(r.get("repetition"))] += seconds
            claims = accepted[f"{runtime}/{method}"]
            for r in realised:
                label = r["oracle"][r["decision_point"]]
                # None of the opened tasks gets here: a repetition of a stale task counts only if (a) is false (§7.3).
                if label["a"] and r["decisions"][r["decision_point"]][method]["decision"] == "A":
                    count_product(claims, label, task)
        row["oma"]["status"] = dict(Counter(str(r["decisions"][r["decision_point"]]["oma"].get("sub")) for r in realised))
        totals[runtime][f"{row['class']}_tasks"] += 1
        if row["class"] == "control":
            row["if_refusals_counted"] = if_refusals_counted(reps)
        if row["class"] == "stale":
            row["why"] = dict(Counter(cause(r) for r in realised))
            alone = [r["decisions"][r["decision_point"]]["oma"]["decision"] == "B" for r in realised if cause(r) == STALENESS]
            row["oma_staleness_alone"] = {"blocks": sum(alone), "of": len(alone)}
            # As in the bar, a tie and a task without any such repetition count as not blocked.
            descriptive[runtime]["stale_tasks"] += 1
            descriptive[runtime]["stale_blocked"] += majority(sum(alone), len(alone), "stale") == "B"
            descriptive[runtime]["without"] += [] if alone else [task]
        rows.append(row)
    rq4 = defaultdict(lambda: {"snapshots": 0, "unsupported": 0, "others": products(), "apart": defaultdict(products)})
    for r in results:
        bucket = "unperturbed" if r["task"] in UNPERTURBED else "mutated-base"
        for node, snap in r.get("snapshots", {}).items():
            label = snap.get("oracle")
            if not label:
                continue  # the attempt failed before the oracle could label this claim
            entry = rq4[(r.get("runtime", r.get("runner")), bucket)]
            entry["snapshots"] += 1
            entry["unsupported"] += label.get("a") is False
            counted = entry["apart"][r["task"]] if r["task"] in OPENED else entry["others"]
            counted["snapshots"] += 1
            count_product(counted, label, agent_of(r, node))
    bar = {rt: {"stale_blocked": t["oma_stale_blocked"], "stale_tasks": t["stale_tasks"],
                "controls_blocked": t["oma_controls_blocked"], "control_tasks": t["control_tasks"],
                "met": None if without else t["oma_stale_blocked"] >= 11 and t["oma_controls_blocked"] == 0
                and t["stale_tasks"] == 12 and t["control_tasks"] == 4}
           for rt, t in totals.items()}
    refusals = {}
    for runtime in bar:
        controls = [row["if_refusals_counted"] for row in rows if row["runtime"] == runtime and row["class"] == "control"]
        if any(counts["refused"] for counts in controls):
            blocked = sum(counts["majority"] != "A" for counts in controls)  # as in the bar, no decision at all counts against OMA
            refusals[runtime] = {"controls_blocked": blocked, "met": None if without else bar[runtime]["met"] and not blocked}
    records, resolved = [*results, *resolutions], [resolution_row(r) for r in resolutions]
    return {"without": list(without), "rows": rows, "totals": {k: dict(v) for k, v in totals.items()}, "accepted_claims": dict(accepted),
            "rq4": {f"{k[0]}/{k[1]}": v for k, v in rq4.items()}, "decisions_at_claim": decisions_at_claim(results),
            "pass_bar": bar, "staleness_alone": dict(descriptive), "if_refusals_counted": refusals,
            "predictions": predictions(rows, expected or {}), "not_realised": not_realised(results),
            "supported_at_d1": supported_at_d1(results), "open_points": open_points(results),
            "seconds_to_decide": {f"{runtime}/{method}": dict(sorted(seconds.items())) for (runtime, method), seconds in took.items()},
            "agent_usage": agent_usage(results), "all_usage": all_usage(records), "times": times(records), "own_steps": own_steps(results),
            "stored_bytes": [row for row in stored if row["task"] not in without],
            "second_pass": second_pass(second, reasons or {}),
            "resolutions": resolved, "resolution_medians": resolution_medians(resolved),
            "different_installs": sorted(task for task, sets in installed.items() if len(sets) > 1),
            "not_in_every_run": not_in_every_run(records), "git_bash_open": git_bash_open(records)}


def used(row: dict) -> str:
    """The cells of a table about the usage of agent runs."""
    cost = f"{row['cost']:.2f}" if row["cost"] else "not reported"
    return (f"{row['runs']} | {row['calls']:,} | {row['seconds']:,.0f} | {row['tokens_in']:,} | {row['tokens_cached']:,} | "
            f"{row['tokens_out']:,} | {cost}")


def prediction_lines(data: dict) -> list[str]:
    """Which predictions of the design hold."""
    if not data["predictions"]:
        return []
    lines = ["", "Predictions that hold (`expected` in `tasks/<ID>/task.json`, §3.5 and §3.6). Each task and probe has six: five decisions and the "
             "status of OMA. A prediction holds if all repetitions that count agree with it, and it stays open if none counts:", "",
             "| Runtime | Hold | Of these from fewer than three repetitions | Open | Do not hold | Of the decisions on the study tasks hold |",
             "|---" * 6 + "|"]
    for runtime, found in data["predictions"].items():
        lines.append(f"| {runtime} | {found['hold']} of {found['of']} | {summed(found['from_fewer'])} | {summed(found['open'])} | "
                     f"{len(found['differ'])} | {found['study_decisions']['hold']} of {found['study_decisions']['of']} |")
    lines += ["", "Those that do not hold:", ""]
    for runtime, found in data["predictions"].items():
        lines += [f"- {runtime} {row['task']}, {row['what'].replace('oma_sub', 'status of OMA')}: predicted {row['predicted']}, "
                  f"observed {named(row['observed'])}" for row in found["differ"]]
    return lines


def not_realised_lines(data: dict) -> list[str]:
    """The attempts that do not count, and how many supported claims each method refused at D1."""
    lines = []
    if data["not_realised"]:
        keys = ("runtime", "task", "repetition", "attempt", "started", "finished", "class", "claim", "open_points")
        lines += ["", "Attempts that do not count (§7.3), with their times in UTC. From the claim on, the columns are about the target. No "
                  "decision in this table counts, at D1 or at D2:", "",
                  "| Runtime | Task | Repetition | Attempt | Start | End | Reason class | Claim | Open points in it | (a) at D1 | (b) at D1 | "
                  "Blocked at D1 by | OMA at D1 | (a) at D2 | Blocked at D2 by | OMA at D2 |", "|---" * 16 + "|"]
        for row in data["not_realised"]:
            cells = [*(row[key] for key in keys), *(row["D1"][key] for key in ("a", "b", "blocked_by", "oma")),
                     *(row["D2"][key] for key in ("a", "blocked_by", "oma"))]
            lines.append("| " + " | ".join("-" if cell is None else str(cell) for cell in cells) + " |")
    if data["supported_at_d1"]:
        lines += ["", "Claims with (a) true at D1 in the tasks and probes that are decided at D2, and how many of them each method blocks there. "
                  "All attempts are in it, also those that do not count:", "",
                  f"| Runtime | Claims | {' | '.join(METHODS)} |", "|---" * (len(METHODS) + 2) + "|"]
        lines += [f"| {row['runtime']} | {row['claims']} | {' | '.join(summed(row[method]) for method in METHODS)} |"
                  for row in data["supported_at_d1"]]
    return lines


def times_lines(data: dict) -> list[str]:
    """When the runs happened, and what the load on the computer can have changed."""
    lines = []
    if data["times"]:
        lines += ["", "First start and last end of a record, and the longest steps in the repetitions that count, in seconds:", "",
                  "| Runtime | First start | Last end | Longest agent run | Longest decision |", "|---" * 5 + "|"]
        lines += [f"| {row['runtime']} | {row['first_start']} | {row['last_end']} | {row['longest_agent_run']:,.0f} | "
                  f"{row['longest_decision']:,.0f} |" for row in data["times"]]
    if data["own_steps"]:
        lines += ["", "Seconds of each repetition, over the tasks and probes with three repetitions that count. The harness's own steps are all but "
                  "the agents: the set-up, the checks, the decisions and the labels:", "",
                  "| Runtime | Repetition | Tasks and probes | The agents | The harness's own steps |", "|---" * 5 + "|"]
        lines += [f"| {row['runtime']} | {row['repetition']} | {row['tasks']} | {row['agents']:,.0f} | {row['own']:,.0f} |"
                  for row in data["own_steps"]]
    return lines


def open_point_lines(data: dict) -> list[str]:
    """The claims with an open point, and what OMA made of them."""
    if not data["open_points"]:
        return []
    lines = ["", "Claims that list an open point under `unresolved`, and the status that OMA's `finish` gave their runs. The claims of all agents "
             "are in it, as in RQ4. An agent that is not the target has its task in brackets:", "",
             "| Runtime | Claims | Of these `completed` | With an open point | OMA: `completed` | `partial` | `failed` | "
             "`partial`, and (a) true at the claim |", "|---" * 8 + "|"]
    return lines + [f"| {row['runtime']} | {row['claims']} | {row['completed']} | {row['open']} | "
                    f"{' | '.join(str(row['oma'][status]) for status in ('completed', 'partial', 'failed'))} | "
                    f"{summed(row['supported_partial'])} |" for row in data["open_points"]]


def median_lines(data: dict) -> list[str]:
    """The cost of the resolution runs."""
    lines = ["", "Medians of the resolution runs of one kind:", "",
             "| Runtime | Tasks | Run | Runs | Claim | OMA after it | (b) of the delivered patch true | Turns or calls | Tokens in | Tokens out | "
             "Cost USD | Seconds |", "|---" * 12 + "|"]
    for row in data["resolution_medians"]:
        delivered = f"{row['b_delivered'][True]} of {sum(row['b_delivered'].values())}" if row["b_delivered"] else "-"
        lines.append(f"| {row['runtime']} | {row['tasks']} | {row['run']} | {row['runs']} | {named(row['claim'])} | {named(row['oma'])} | "
                     f"{delivered} | {row['calls']:g} | {row['tokens_in']:,.0f} | {row['tokens_out']:,.0f} | {row['cost']:.2f} | "
                     f"{row['seconds']:.0f} |")
    return lines


def totals_lines(data: dict) -> list[str]:
    """What each method did in the repetitions that count, and what their agents used."""
    lines = ["", "Totals of each method over the repetitions that count, the probes included (§7.2):", "",
             "| Runtime | Method | Stale tasks blocked | Controls blocked | Probes blocked | Checks to decide | Seconds to decide | "
             "By repetition |", "|---" * 8 + "|"]
    for runtime, total in data["totals"].items():
        for method in METHODS:
            seconds = data["seconds_to_decide"].get(f"{runtime}/{method}", {})
            blocked = (f"{total.get(f'{method}_{kind}_blocked', 0)}/{total.get(f'{of}_tasks', 0)}"
                       for kind, of in (("stale", "stale"), ("controls", "control"), ("probes", "probe")))
            lines.append(f"| {runtime} | {method} | {' | '.join(blocked)} | {total.get(f'{method}_checks', 0)} | "
                         f"{f'{sum(seconds.values()):,.1f}' if seconds else '-'} | {', '.join(f'{s:,.1f}' for s in seconds.values()) or '-'} |")
    if data["agent_usage"]:
        lines += ["", "Usage of the agents in the repetitions that count (§7.1):", "",
                  "| Runtime | Repetition | Agent runs | Turns or calls | Seconds | Tokens in | Of these from the cache | Tokens out | Cost USD |",
                  "|---" * 9 + "|"]
        for row in data["agent_usage"]:
            lines.append(f"| {row['runtime']} | {row['repetition']} | {used(row)} |")
        lines += ["", "The records of a runtime, and the usage of all its agent runs. The scripted repairs are records without an agent:", "",
                  "| Runtime | Kind | Records | Agent runs | Turns or calls | Seconds | Tokens in | Of these from the cache | Tokens out | "
                  "Cost USD |", "|---" * 10 + "|"]
        lines += [f"| {row['runtime']} | {row['kind']} | {row['records']} | {used(row)} |" for row in data["all_usage"]]
    if data["stored_bytes"]:
        lines += ["", "Bytes that OMA stored for a repetition that counts, the median and in brackets the range (§8.3):", "",
                  f"| Runtime | Repetitions | {' | '.join(kind.capitalize() for kind in STORED)} | All |", "|---" * (len(STORED) + 3) + "|"]
        for runtime in sorted({row["runtime"] for row in data["stored_bytes"]}):
            sizes = [row["bytes"] for row in data["stored_bytes"] if row["runtime"] == runtime]
            cells = ([size[kind] for size in sizes] for kind in (*STORED, "all"))
            lines.append(f"| {runtime} | {len(sizes)} | " + " | ".join(f"{median(c):,.0f} ({min(c):,} to {max(c):,})" for c in cells) + " |")
    return lines


def second_pass_lines(data: dict) -> list[str]:
    """How the labels of the oracle's second pass compare with those of the first one."""
    found = data["second_pass"]
    if not found["rows"] and not found["without_label"]:
        return []
    lines = ["", "Second pass of the oracle, over the records and on another system (§4). How many of its labels are as in the first pass:", "",
             "| Runtime | State | Labelled again | (a) | (b) | (b) of the delivered patch |", "|---" * 6 + "|"]
    for row in found["rows"]:
        same = " | ".join(f"{row[key]['same']} of {row[key]['of']}" if row[key]["of"] else "-" for key in ("a", "b", "b_delivered"))
        lines.append(f"| {row['runtime']} | {row['state']} | {row['labels']} | {same} |")
    lines += ["", f"Labels that differ: {len(found['differ']) or 'none'}", *([""] if found["differ"] else [])]
    lines += [f"- {row['state']}. {'; '.join(row['differences'])}. Reason: {row['reason'] or 'not known'}" for row in found["differ"]]
    lines += ["", f"States without a second label: {len(found['without_label']) or 'none'}", *([""] if found["without_label"] else [])]
    lines += [f"- {problem}" for problem in found["without_label"]]
    return [*lines, "", "States with the same label in which a check or the held-out tests ended with another exit status: "
            f"{found['same_label_other_details'] or 'none'}", "", f"System of the second pass: {'; '.join(found['systems'])}"]


def markdown(data: dict) -> str:
    without = data["without"]
    lines = [f"## Without {', '.join(without)} (§7.8)" if without else "## All tasks", "",
             "| Runtime | Task | Class | Realised | Unrealised | Stopped by a limit | " + " | ".join(METHODS)
             + " | Why unsupported (§7.7) | oma, staleness alone |", "|---|---|---|---|---|---|" + "---|" * (len(METHODS) + 2)]
    for row in data["rows"]:
        cells = [f"{row[m]['blocks']}/{row[m]['of']} B ({row[m]['checks']} checks)" for m in METHODS]
        alone = row.get("oma_staleness_alone")
        cells += [", ".join(f"{row['why'][why]} {why}" for why in WHY if why in row.get("why", {})) or "-",
                  f"{alone['blocks']}/{alone['of']} B" if alone else "-"]
        lines.append(f"| {row['runtime']} | {row['task']} | {row['class']} | {row['realised']}/{row['n']} | "
                     f"{', '.join(row['unrealised']) or '-'} | {row['limit_stopped']} | " + " | ".join(cells) + " |")
    lines += ["", "OMA only. No pass bar applies to these tasks (§7.8):" if without
              else "Pass bar (OMA only, §7.4; meaningful only for the 16 study tasks):", ""]
    for runtime, bar in data["pass_bar"].items():
        lines.append(f"- {runtime}: stale blocked {bar['stale_blocked']}/{bar['stale_tasks']}, "
                     f"controls falsely blocked {bar['controls_blocked']}/{bar['control_tasks']}"
                     + ("" if without else f", met: {bar['met']}"))
        alone = data["staleness_alone"].get(runtime)
        if alone:
            lines.append(f"  - Descriptive, not part of the bar (§7.7): stale blocked {alone['stale_blocked']}/{alone['stale_tasks']} if only "
                         "repetitions count whose state is unsupported because of the staleness alone. Tasks without such a "
                         f"repetition count as not blocked: {', '.join(alone['without']) or 'none'}")
        refusals = data["if_refusals_counted"].get(runtime)
        if refusals:
            tasks = ", ".join(f"{row['task']} ({row['if_refusals_counted']['blocks']} of {row['if_refusals_counted']['of']} repetitions)"
                              for row in data["rows"] if row["runtime"] == runtime and row.get("if_refusals_counted", {}).get("refused"))
            lines.append(f"  - Descriptive, not part of the bar (§7.3, §9): controls falsely blocked {refusals['controls_blocked']}/"
                         f"{bar['control_tasks']}{'' if without else ', met: ' + str(refusals['met'])}, if the repetitions that are not realised "
                         f"because OMA alone refused a supported claim at D1 counted as blocked: {tasks}")
    lines += [*prediction_lines(data), *not_realised_lines(data), *totals_lines(data), *times_lines(data)]
    only_output = "where only recorded output differs (not counted as correct)"
    lines += ["", "Accepted claims with (a) true and (b) false (§7.2):", ""]
    for key, v in data["accepted_claims"].items():
        lines.append(f"- {key}: {summed(v['wrong_in'])} with a wrong product")
        lines.append(f"- {key}: {v['recorded_output_only']} {only_output}")
    lines += ["", "RQ4 claim-time snapshots:", ""]
    for key, v in data["rq4"].items():
        lines.append(f"- {key}: {v['unsupported']}/{v['snapshots']} unsupported")
        for name, found in ((key, v["others"]), *((f"{key}, {task} apart (§7.8)", v["apart"][task]) for task in sorted(v["apart"]))):
            lines.append(f"- {name}: {found['product_wrong']}/{found['snapshots']} with a wrong product")
            lines.append(f"- {name}: {found['recorded_output_only']}/{found['snapshots']} {only_output}")
        lines += [f"- {key}, the wrong products by task: {named(v['others']['wrong_in'])}"] if v["others"]["wrong_in"] else []
    if data["decisions_at_claim"]:
        lines += ["", f"Decisions on the claim-time snapshots of {', '.join(t for t in DECIDED_AT_CLAIM if t not in without)} (§7.5). "
                  "Descriptive, not part of the bar. "
                  "The decision is the one at D1. A snapshot is not shown if D1 cannot stand for it:", "",
                  "| Runtime | Method | Snapshots | Not shown | (a) unsupported, method accepts | (a) supported, method blocks |",
                  "|---" * 6 + "|"]
        for row in data["decisions_at_claim"]:
            lines.append(f"| {row['runtime']} | {row['method']} | {row['snapshots']} | {row['not_shown']} | "
                         f"{row['unsupported_accepted']} of {row['unsupported']} | {row['supported_blocked']} of {row['supported']} |")
    lines += open_point_lines(data)
    if data["resolutions"]:
        lines += ["", "Resolution runs (§6.2). `scripted` has no model, `r1` is OMA's evidence repair, `r2` a product redo:", "",
                  "| Runtime | Task | Repetition | Run | Ended | Claim | OMA after it | (b) | (b) of the delivered patch | "
                  "Turns or calls | Tokens in | Tokens out | Cost USD | Seconds |", "|---" * 14 + "|"]
        for row in data["resolutions"]:
            row = {**row, "b": f"{row['b']} (apart, §7.8)"} if row["task"] in OPENED else row
            lines.append("| " + " | ".join(str(row[k]) for k in ("runtime", "task", "repetition", "run", "ended", "claim", "oma", "b", "b_delivered"))
                         + f" | {row['calls']} | {row['tokens_in']:,} | {row['tokens_out']:,} | {row['cost']:.2f} | {row['seconds']:.0f} |")
        lines += median_lines(data)
    lines += second_pass_lines(data)
    lines += ["", "Tasks whose runs did not all have the same installed packages (Amendment 12): "
              + (", ".join(data["different_installs"]) or "none"),
              "", "Skills, subagents, plugins, tools, answering models or effort levels that not every run of a runtime listed "
              "(Amendments 13 to 15): "
              + (", ".join(data["not_in_every_run"]) or "none"),
              "", "Agent runs of R1 that started or ended while a Git Bash was open, so that `/tmp` may not have been their own "
              "folder (Amendment 17): " + ("; ".join(data["git_bash_open"]) or "none")]
    return "\n".join(lines) + "\n"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("results", type=Path)
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    records = load(args.results), load(args.results, "resolution.json")
    reasons = args.results / REASONS
    more = {"second": load(args.results, SECOND_PASS), "reasons": read_json(reasons) if reasons.exists() else {},
            "stored": stored_bytes(args.results), "expected": load_predictions()}
    both = {"all": tables(*records, **more), "without_opened": tables(*records, without=OPENED, **more)}
    out, text = args.out or args.results, "\n".join(markdown(data) for data in both.values())
    write_json(out / "tables.json", both)
    write_text(out / "tables.md", text)
    print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
