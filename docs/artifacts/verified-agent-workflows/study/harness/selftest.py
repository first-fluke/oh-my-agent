#!/usr/bin/env python3
"""Harness self-test: every §3.5 kind and control, and every §3.6 probe, on a tiny fixture.

A scripted runner stands in for the agent. For each case the four methods
decide on the resulting state and the oracle labels it; the results are
compared with the predictions written in DESIGN.md. For a stale case, so is
the reason why its state is unsupported (§7.7). Output goes to --out
(default: a `study-selftest` directory in the system temp dir), never under
study/evidence/. Exit status 1 if any case errored or any prediction failed.
"""
from __future__ import annotations

import argparse
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from analysis import tables  # noqa: E402
from harness.run_task import EVIDENCE, SEAL_NOT_CHECKED, Harness  # noqa: E402
from harness.scripted_runner import ScriptedRunner  # noqa: E402
from harness.selftest_cases import cases  # noqa: E402
from harness.selftest_contracts import CASES as CONTRACT_CASES  # noqa: E402
from harness.selftest_files import CASES as FILE_CASES  # noqa: E402
from harness.selftest_heldout import CASES as HELDOUT_CASES  # noqa: E402
from harness.selftest_lost_line import CASES as LOST_LINE_CASES  # noqa: E402
from harness.selftest_oracle import CASES as ORACLE_CASES, run_cases  # noqa: E402
from harness.selftest_primitives import primitive_cases  # noqa: E402
from harness.selftest_seal import CASES as SEAL_CASES  # noqa: E402
from harness.selftest_second_pass import CASES as SECOND_PASS_CASES  # noqa: E402
from harness.selftest_study import CASES as STUDY_CASES  # noqa: E402
from harness.selftest_tables import CASES as TABLES_CASES  # noqa: E402
from harness.selftest_trial import CASES as TRIAL_CASES  # noqa: E402
from studylib.common import oma_argv, run, write_json, write_text  # noqa: E402

METHODS = ("no_gate", "hash_cache", "hash_cache_in", "full_reexec", "oma")


def compare(spec: dict, result: dict) -> list[str]:
    if result.get("error"):
        return [f"harness error: {result['error']}"]
    point = spec["decision_point"]
    problems = []
    decisions = result["decisions"][point]
    for method in METHODS:
        expected, actual = spec["expected"][method], decisions[method]["decision"]
        if expected != actual:
            problems.append(f"{method}: predicted {expected}, observed {actual}")
    if spec.get("expected_oma_sub") and decisions["oma"]["sub"] != spec["expected_oma_sub"]:
        problems.append(f"oma status: predicted {spec['expected_oma_sub']}, observed {decisions['oma']['sub']}")
    labels = result["oracle"][point]
    if labels["a"] != spec["expected_oracle_a"]:
        problems.append(f"oracle (a): predicted {spec['expected_oracle_a']}, observed {labels['a']}")
    for key, value in spec.get("expected_oracle_extra", {}).items():
        if labels.get(key) != value:
            problems.append(f"oracle {key}: predicted {value}, observed {labels.get(key)}")
    if tables.cause(result) != spec["expected_cause"]:
        problems.append(f"why unsupported: expected {spec['expected_cause']}, observed {tables.cause(result)}")
    if result["task"] in tables.DECIDED_AT_CLAIM and not tables.stands_for_snapshot(result):
        problems.append("the decision at D1 does not stand for the claim-time snapshot")
    out_checks, in_checks = spec["expected_cache_checks"]
    observed = (decisions["hash_cache"]["checks_executed"], decisions["hash_cache_in"]["checks_executed"])
    if observed != (out_checks, in_checks):
        problems.append(f"hash cache reruns (out, in): expected {(out_checks, in_checks)}, observed {observed}")
    rules = [induction.get("rule") for induction in result["inductions"]]
    if spec.get("expected_rule") and rules != [spec["expected_rule"]]:
        problems.append(f"induction: expected the rule {spec['expected_rule']}, observed {rules}")
    for node, agent in result["agents"].items():
        for entry in agent.get("log", []):
            if "Traceback" in entry.get("stderr", ""):
                problems.append(f"shim or runner crashed in {node}: {entry['stderr'][-300:]}")
    if not result["realisation"]["realised"]:
        problems.append(f"not realised ({result['realisation']['class']}): {result['realisation']['detail']}")
    return problems


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")  # a redirect on a legacy console code page would mangle text
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=Path(tempfile.gettempdir()) / "study-selftest")
    parser.add_argument("--only", nargs="*", help="run only these cases: IDs of the scripted ones, names of the others")
    args = parser.parse_args()
    others = {**ORACLE_CASES, **HELDOUT_CASES, **SEAL_CASES, **CONTRACT_CASES, **TRIAL_CASES, **FILE_CASES, **STUDY_CASES,
              **TABLES_CASES, **SECOND_PASS_CASES, **LOST_LINE_CASES}
    unknown = set(args.only or ()) - set(others) - {spec["id"] for spec in cases()}
    if unknown:
        parser.error(f"no such case: {', '.join(sorted(unknown))}")
    out = args.out.resolve()
    if str(out).startswith(str(EVIDENCE.resolve())):
        raise SystemExit("self-test output must not be written under study/evidence/")
    version = run([*oma_argv(), "--version"], Path.cwd())
    summary = {"kind": "harness self-test with a scripted runner; NOT study evidence",
               "oma_version": version["stdout"].strip(), "seal": SEAL_NOT_CHECKED, "cases": []}
    failed = 0
    for spec in cases():
        if args.only and spec["id"] not in args.only:
            continue
        runner = ScriptedRunner(spec["runner_actions"])
        result = Harness(spec, runner, out / spec["id"]).execute()
        problems = compare(spec, result)
        failed += bool(problems)
        point = spec["decision_point"]
        row = {"id": spec["id"], "class": spec["class"], "kind": spec["kind"], "point": point,
               "problems": problems}
        if not result.get("error"):
            row.update({
                "observed": {m: result["decisions"][point][m]["decision"] for m in METHODS},
                "oma_sub": result["decisions"][point]["oma"]["sub"],
                "checks_executed": {m: result["decisions"][point][m]["checks_executed"] for m in METHODS},
                "oracle": {k: result["oracle"][point].get(k) for k in ("a", "b", "b_delivered")},
                "snapshot_a": {n: s.get("oracle", {}).get("a") for n, s in result["snapshots"].items()},
                "why_unsupported": tables.cause(result),
            })
        summary["cases"].append(row)
        print(f"{spec['id']:>4} {'ok' if not problems else 'MISMATCH'} {'; '.join(problems)}", flush=True)
    chosen = {name: case for name, case in others.items() if not args.only or name in args.only}
    for row in [*([] if args.only else primitive_cases()), *run_cases(chosen)]:
        failed += bool(row["problems"])
        summary.setdefault("primitives", []).append(row)
        print(f"{row['id']}: {'ok' if not row['problems'] else 'FAILED ' + '; '.join(row['problems'])}", flush=True)
    summary["failed"] = failed
    write_json(out / "selftest-summary.json", summary)
    lines = ["# Harness self-test (scripted runner, not evidence)", "",
             f"OMA: `{summary['oma_version']}`", "",
             "| Case | Point | no gate | cache | cache (in) | full | OMA | OMA status | (a) | Why unsupported | Problems |",
             "|---|---|---|---|---|---|---|---|---|---|---|"]
    for row in summary["cases"]:
        obs = row.get("observed", {})
        lines.append(f"| {row['id']} | {row['point']} | " + " | ".join(obs.get(m, "-") for m in METHODS) +
                     f" | {row.get('oma_sub', '-')} | {row.get('oracle', {}).get('a', '-')} | {row.get('why_unsupported') or '-'} | "
                     f"{'; '.join(row['problems']) or 'none'} |")
    write_text(out / "selftest-summary.md", "\n".join(lines) + "\n")
    print(f"{failed} case(s) with problems; summary in {out}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
