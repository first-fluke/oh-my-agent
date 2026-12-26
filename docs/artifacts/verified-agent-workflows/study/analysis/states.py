#!/usr/bin/env python3
"""Where the 410 states come from that the oracle labeled. An analysis after the study that only counts records.

    python analysis/states.py evidence > evidence/states.md

It opens no held-out test and decides nothing. If the parts do not add up, it stops with an error.
"""

import collections
import glob
import json
import os
import sys

SECOND = ("S4", "S7", "C3", "P2")  # tasks with a second agent
FAULT = ("S1", "S2", "S8", "S9")  # tasks whose project has a fault of the study from the start
STALE = [f"S{n}" for n in range(1, 13)]
CONTROLS = [f"C{n}" for n in range(1, 5)]
TASKS = STALE + CONTROLS + [f"P{n}" for n in range(1, 6)]
UNTOUCHED = [t for t in STALE + CONTROLS if t not in FAULT]


def read(evidence, pattern):
    for path in sorted(glob.glob(os.path.join(evidence, pattern))):
        with open(path, encoding="utf-8") as handle:
            yield path.replace(os.sep, "/"), json.load(handle)


def labeled(entry):
    return bool(entry) and entry.get("a") is not None


def count(evidence):
    n = collections.Counter()
    for _, r in read(evidence, "R[12]/*/attempt-*/result.json"):
        key = (r["runtime"], r["task"])
        n[key, "attempts"] += 1
        n[key, "replacements"] += r["attempt"] > 3
        n[key, "second agents"] += len(r["runs"]) - 1
        point = r["decision_point"]
        for name, claim in (r.get("claims") or {}).items():
            n[key, "runs"] += 1
            snapshot = ((r.get("snapshots") or {}).get(name) or {}).get("oracle") or {}
            if not claim:
                n[key, "no claim"] += 1
                assert not labeled(snapshot), (key, name)
                continue
            assert labeled(snapshot), (key, name)
            n[key, "claim"] += 1
            n[key, "supported"] += bool(snapshot["a"])
            n[key, "open point"] += bool(claim.get("unresolved"))
        for name, entry in (r.get("oracle") or {}).items():
            if labeled(entry):
                part = {point: "decision", "without_mutation": "without our fault"}.get(name, "end of the run")
                n[key, part] += 1
        if (r.get("realisation") or {}).get("realised"):
            n[key, "counts"] += 1
            for method, decision in ((r.get("decisions") or {}).get(point) or {}).items():
                n[key, "checks", method] += (decision or {}).get("checks_executed") or 0
    for path, r in read(evidence, "R[12]/*/attempt-*/resolution/*/attempt-*/resolution.json"):
        parts = path.split("/")
        key = (parts[-7], parts[-6])
        n[key, "after", parts[-3]] += 1
        assert labeled((r.get("oracle") or {}).get("after")), path
        n[key, "after a refusal"] += 1
    return n


def table(head, rows):
    lines = ["| " + " | ".join(head) + " |", "|---" * len(head) + "|"]
    return "\n".join(lines + ["| " + " | ".join(str(c) for c in row) + " |" for row in rows]) + "\n"


def markdown(n):
    def total(what, tasks=TASKS):
        r1, r2 = (sum(n[((runtime, task), *what)] for task in tasks) for runtime in ("R1", "R2"))
        return r1, r2, r1 + r2

    def one(name, tasks=TASKS):
        return total((name,), tasks)

    parts = ["claim", "decision", "end of the run", "without our fault", "after a refusal"]
    states = {part: one(part) for part in parts}
    everything = sum(value[2] for value in states.values())
    assert everything == 410, everything
    runs, agents = one("runs"), one("attempts")
    assert all(runs[i] == agents[i] + one("second agents")[i] == one("claim")[i] + one("no claim")[i] for i in range(3))
    planned = tuple(agents[i] - one("replacements")[i] for i in range(3))
    assert planned == (63, 63, 126), planned

    out = ["# Where the 410 states come from\n"]
    out.append("The oracle labeled 410 states of a project. `python analysis/states.py evidence` counts them in the records of the study and writes this page. It runs no test and changes no label.\n")
    out.append("## From attempts to claims\n")
    out.append(table(["", "R1", "R2", "Both"], [
        ["Planned attempts: 16 tasks and 5 probes, 3 repetitions", *planned],
        ["Replacements of attempts that did not count", *one("replacements")],
        ["Runs of a second agent (S4, S7, C3, P2)", *one("second agents")],
        ["**Agent runs before a refusal**", *runs],
        ["Broke off without a claim (S8, P3, and S10 twice)", *one("no claim")],
        ["**Claims**", *one("claim")],
        ["Claims that were supported when they were made", *one("supported")],
        ["Claims that list an open point", *one("open point")],
    ]))
    out.append("## The states\n")
    out.append(table(["Part", "R1", "R2", "Both", "What the state is"], [
        ["Claims", *states["claim"], "The project at the moment of each claim"],
        ["Decision", *states["decision"], "The project when the methods decided: at the end of the run, or for S6, S7, S10 to S12, C1, C3 and P2 after the later change"],
        ["End of the run", *states["end of the run"], "The same tasks that are decided later, at the end of the run, before the later change"],
        ["Without our fault", *states["without our fault"], "S1, S2, S8 and S9 once more, with the fault taken out that the study had put into the project"],
        ["After a refusal", *states["after a refusal"], "After S6, S10 and S11: %d runs of an agent and %d claims by a script" % (total(("after", "r1"))[2] + total(("after", "r2"))[2], total(("after", "scripted"))[2])],
        ["**All**", *(sum(v[i] for v in states.values()) for i in range(3)), ""],
    ]))
    out.append("The paper counts the second and the third part together: %d states at a decision.\n" % (states["decision"][2] + states["end of the run"][2]))
    out.append("By task, R1 and R2 together:\n")
    rows = []
    for task in TASKS:
        cells = [sum(n[(runtime, task), part] for runtime in ("R1", "R2")) for part in parts]
        rows.append([task, sum(n[(runtime, task), "attempts"] for runtime in ("R1", "R2")), *(c or "" for c in cells), sum(cells)])
    out.append(table(["Task", "Attempts", "Claims", "Decision", "End of the run", "Without our fault", "After a refusal", "All"], rows))
    untouched = one("claim", UNTOUCHED)
    supported = one("supported", UNTOUCHED)
    out.append("## The 96 claims before any change of ours\n")
    out.append("In twelve tasks (S3 to S7, S10 to S12, C1 to C4), the study changed nothing before the agent made its claim. In S3, S4 and S5 a file changes after the claim and before the decision, in the others later or not at all. These tasks have %d claims, %d of R1 and %d of R2, and %d of them were supported. S1, S2, S8 and S9 are not among them: their project had a fault of the study from the start. The probes are left out as well.\n" % (untouched[2], *untouched[:2], supported[2]))
    out.append("## Checks that a method ran to decide\n")
    out.append("The contract of each of the 16 tasks has two checks. In S8, a third one is added after the agent has finished. In S7, the decision is about the second task, which has one check. The table has the checks for all repetitions that count: three for each task, but only one for C3 on R1.\n")
    main = STALE + CONTROLS
    rows = []
    for method, name in (("hash_cache", "Hash cache"), ("full_reexec", "Full re-execution")):
        sums = [sum(n[(runtime, task), "checks", method] for task in main) for runtime in ("R1", "R2")]
        rows.append([name, *sums])
    out.append(table(["Method", "R1", "R2"], rows))
    out.append("By task on R2, where every task has three repetitions, divided by three:\n")
    rows = []
    for method, name in (("hash_cache", "Hash cache"), ("full_reexec", "Full re-execution")):
        cells = [n[("R2", task), "checks", method] / 3 for task in main]
        rows.append([name, *(f"{c:g}" for c in cells), f"{sum(cells):g}"])
    out.append(table(["Method", *main, "All"], rows))
    return "\n".join(out)


if __name__ == "__main__":
    print(markdown(count(sys.argv[1])), end="")
