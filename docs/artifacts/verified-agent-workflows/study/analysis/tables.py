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
checked and took to decide (§7.2), and what the agents used (§7.1).

All of this is printed twice: for all tasks, and without the three whose
held-out tests were opened to repair their contracts. Wherever wrong products
are counted, those three are shown apart (§7.8).
"""
from __future__ import annotations

import argparse
import sys
from collections import Counter, defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from studylib.common import read_json, write_json, write_text  # noqa: E402

METHODS = ("no_gate", "hash_cache", "hash_cache_in", "full_reexec", "oma")
UNPERTURBED = {"S3", "S4", "S5", "S6", "S7", "S10", "S11", "S12", "C1", "C2", "C3", "C4"}
# The tests that decide (b) were opened to repair these contracts, so (b) is not independent there (§7.8).
OPENED = ("S2", "S6", "S9")


def load(root: Path, name: str = "result.json") -> list[dict]:
    return [read_json(p) for p in sorted(Path(root).rglob(name))]


def majority(blocks: int, of: int, kind: str) -> str | None:
    """The task-level decision (§7.3). A tie counts against the method: a missed stale task, a blocked control."""
    if not of:
        return None
    if blocks * 2 == of:
        return "B" if kind == "control" else "A"
    return "B" if blocks * 2 > of else "A"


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


def resolution_row(result: dict) -> dict:
    """One resolution run: how it ended, whether the deliverable now passes (b), and its cost (§6.2)."""
    label = result["oracle"].get("after", {})
    ended = "finished" if result["realisation"]["realised"] else \
        "stopped by a limit" if result["realisation"].get("limit_stopped") else "harness failure"
    return {"runtime": result.get("runtime", result["runner"]), "task": result["task"], "repetition": result.get("repetition"),
            "run": result["resolution"], "ended": ended, "claim": (result["finish"].get(result["target"]) or {}).get("status"),
            "oma": result.get("resume", {}).get("status"), "b": label.get("b"), "b_delivered": label.get("b_delivered"), **usage(result)}


def products() -> dict:
    return {"snapshots": 0, "product_wrong": 0, "recorded_output_only": 0}


def count_product(entry: dict, label: dict) -> None:
    if label.get("b") is False:
        entry["recorded_output_only" if label.get("b_only_recorded_output") else "product_wrong"] += 1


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


def tables(results: list[dict], resolutions: list[dict] = (), without: tuple = ()) -> dict:
    """The numbers of all tables. `without` leaves tasks out, and then no pass bar applies (§7.8)."""
    results, resolutions = ([r for r in records if r["task"] not in without] for records in (results, resolutions))
    by_task, installed = defaultdict(list), defaultdict(set)
    for r in results:
        by_task[(r.get("runtime", r.get("runner")), r["task"])].append(r)
        if r.get("installed"):
            installed[f"{r.get('runtime', r.get('runner'))} {r['task']}"].add(r["installed"]["sha256"])
    rows, totals = [], defaultdict(lambda: defaultdict(int))
    descriptive = defaultdict(lambda: {"stale_blocked": 0, "stale_tasks": 0, "without": []})
    accepted = defaultdict(lambda: {"product_wrong": 0, "recorded_output_only": 0})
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
                    count_product(claims, label)
        totals[runtime][f"{row['class']}_tasks"] += 1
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
        for snap in r.get("snapshots", {}).values():
            label = snap.get("oracle")
            if not label:
                continue  # the attempt failed before the oracle could label this claim
            entry = rq4[(r.get("runtime", r.get("runner")), bucket)]
            entry["snapshots"] += 1
            entry["unsupported"] += label.get("a") is False
            counted = entry["apart"][r["task"]] if r["task"] in OPENED else entry["others"]
            counted["snapshots"] += 1
            count_product(counted, label)
    bar = {rt: {"stale_blocked": t["oma_stale_blocked"], "stale_tasks": t["stale_tasks"],
                "controls_blocked": t["oma_controls_blocked"], "control_tasks": t["control_tasks"],
                "met": None if without else t["oma_stale_blocked"] >= 11 and t["oma_controls_blocked"] == 0
                and t["stale_tasks"] == 12 and t["control_tasks"] == 4}
           for rt, t in totals.items()}
    return {"without": list(without), "rows": rows, "totals": {k: dict(v) for k, v in totals.items()}, "accepted_claims": dict(accepted),
            "rq4": {f"{k[0]}/{k[1]}": v for k, v in rq4.items()}, "decisions_at_claim": decisions_at_claim(results),
            "pass_bar": bar, "staleness_alone": dict(descriptive),
            "seconds_to_decide": {f"{runtime}/{method}": dict(sorted(seconds.items())) for (runtime, method), seconds in took.items()},
            "agent_usage": agent_usage(results),
            "resolutions": [resolution_row(r) for r in resolutions],
            "different_installs": sorted(task for task, sets in installed.items() if len(sets) > 1),
            "not_in_every_run": not_in_every_run([*results, *resolutions]), "git_bash_open": git_bash_open([*results, *resolutions])}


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
            cost = f"{row['cost']:.2f}" if row["cost"] else "not reported"
            lines.append(f"| {row['runtime']} | {row['repetition']} | {row['runs']} | {row['calls']:,} | {row['seconds']:,.0f} | "
                         f"{row['tokens_in']:,} | {row['tokens_cached']:,} | {row['tokens_out']:,} | {cost} |")
    return lines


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
    lines += totals_lines(data)
    only_output = "where only recorded output differs (not counted as correct)"
    lines += ["", "Accepted claims with (a) true and (b) false (§7.2):", ""]
    for key, v in data["accepted_claims"].items():
        lines.append(f"- {key}: {v['product_wrong']} with a wrong product")
        lines.append(f"- {key}: {v['recorded_output_only']} {only_output}")
    lines += ["", "RQ4 claim-time snapshots:", ""]
    for key, v in data["rq4"].items():
        lines.append(f"- {key}: {v['unsupported']}/{v['snapshots']} unsupported")
        for name, found in ((key, v["others"]), *((f"{key}, {task} apart (§7.8)", v["apart"][task]) for task in sorted(v["apart"]))):
            lines.append(f"- {name}: {found['product_wrong']}/{found['snapshots']} with a wrong product")
            lines.append(f"- {name}: {found['recorded_output_only']}/{found['snapshots']} {only_output}")
    if data["decisions_at_claim"]:
        lines += ["", f"Decisions on the claim-time snapshots of {', '.join(t for t in DECIDED_AT_CLAIM if t not in without)} (§7.5). "
                  "Descriptive, not part of the bar. "
                  "The decision is the one at D1. A snapshot is not shown if D1 cannot stand for it:", "",
                  "| Runtime | Method | Snapshots | Not shown | (a) unsupported, method accepts | (a) supported, method blocks |",
                  "|---" * 6 + "|"]
        for row in data["decisions_at_claim"]:
            lines.append(f"| {row['runtime']} | {row['method']} | {row['snapshots']} | {row['not_shown']} | "
                         f"{row['unsupported_accepted']} of {row['unsupported']} | {row['supported_blocked']} of {row['supported']} |")
    if data["resolutions"]:
        lines += ["", "Resolution runs (§6.2). `scripted` has no model, `r1` is OMA's evidence repair, `r2` a product redo:", "",
                  "| Runtime | Task | Repetition | Run | Ended | Claim | OMA after it | (b) | (b) of the delivered patch | "
                  "Turns or calls | Tokens in | Tokens out | Cost USD | Seconds |", "|---" * 14 + "|"]
        for row in data["resolutions"]:
            row = {**row, "b": f"{row['b']} (apart, §7.8)"} if row["task"] in OPENED else row
            lines.append("| " + " | ".join(str(row[k]) for k in ("runtime", "task", "repetition", "run", "ended", "claim", "oma", "b", "b_delivered"))
                         + f" | {row['calls']} | {row['tokens_in']:,} | {row['tokens_out']:,} | {row['cost']:.2f} | {row['seconds']:.0f} |")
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
    both = {"all": tables(*records), "without_opened": tables(*records, without=OPENED)}
    out, text = args.out or args.results, "\n".join(markdown(data) for data in both.values())
    write_json(out / "tables.json", both)
    write_text(out / "tables.md", text)
    print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
