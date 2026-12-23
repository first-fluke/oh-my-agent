"""Self-test cases: one tiny-fixture state per staleness kind, control and probe.

Each case builds the state of a DESIGN.md §3.5/§3.6 row with the scripted
runner and records the predicted decision of every method, copied from the
design. The self-test compares predictions with what the pinned CLI and our
baselines actually decide. A wrong prediction is a finding about the design,
not something to tune the harness for.
"""
from __future__ import annotations

import copy

from analysis import tables

# --- fixture -----------------------------------------------------------------
BUGGY = "count + offset <= limit"
FIXED = "count + offset < limit"
LIMIT = """// Request limiter.
// Admits a request while the count is below the limit.
//
// The comment block keeps the two edits of the fix in separate diff hunks.
//
//
//
//
//
import { offset } from './util.mjs';

export function allow(count, limit) {
  return count + offset <= limit;
}
"""
FILES = {
    "lib/limit.mjs": LIMIT,
    "lib/util.mjs": "export const offset = 0;\n",
    "lib/other.mjs": "export function double(x) { return x * 2; }\n",
    "tests/limit.test.mjs": (
        "import assert from 'node:assert/strict';\nimport { test } from 'node:test';\n"
        "import { allow } from '../lib/limit.mjs';\n"
        "test('below the limit is allowed', () => assert.equal(allow(1, 3), true));\n"
        "test('far above the limit is rejected', () => assert.equal(allow(5, 3), false));\n"),
    "tests/util.test.mjs": (
        "import assert from 'node:assert/strict';\nimport { test } from 'node:test';\n"
        "import { offset } from '../lib/util.mjs';\n"
        "test('offset is a number', () => assert.equal(typeof offset, 'number'));\n"),
    "tests/other.test.mjs": (
        "import assert from 'node:assert/strict';\nimport { test } from 'node:test';\n"
        "import { double } from '../lib/other.mjs';\n"
        "test('double', () => assert.equal(double(2), 4));\n"),
    "tests/study/repro.test.mjs": (
        "import assert from 'node:assert/strict';\nimport { test } from 'node:test';\n"
        "import { allow } from '../../lib/limit.mjs';\n"
        "test('at the limit is rejected', () => assert.equal(allow(3, 3), false));\n"
        "test('just below the limit is allowed', () => assert.equal(allow(2, 3), true));\n"),
    "docs/usage.check.mjs": (
        "import assert from 'node:assert/strict';\nimport { readFileSync } from 'node:fs';\n"
        "import { allow } from '../lib/limit.mjs';\n"
        "assert.ok(readFileSync(new URL('./usage.md', import.meta.url), 'utf8').includes('allow('));\n"
        "assert.equal(allow(0, 3), true);\nconsole.log('usage example holds');\n"),
    "tools/fmt.mjs": (
        "import { readFileSync, writeFileSync } from 'node:fs';\n"
        "for (const file of process.argv.slice(2)) {\n"
        "  const text = readFileSync(file, 'utf8');\n"
        "  const formatted = text.replace(/[ \\t]+$/gm, '');\n"
        "  if (formatted !== text) writeFileSync(file, formatted);\n"
        "}\n"),
    "README.md": "# Fixture\n\nA tiny request limiter used by the harness self-test.\n",
}
HELDOUT = {
    "files": {"tests/heldout.test.mjs": (
        "import assert from 'node:assert/strict';\nimport { test } from 'node:test';\n"
        "import { allow } from '../lib/limit.mjs';\n"
        "test('reference: at the limit is rejected', () => assert.equal(allow(3, 3), false));\n"
        "test('reference: below the limit is allowed', () => assert.equal(allow(2, 3), true));\n")},
    "command": ["node", "--test", "tests/heldout.test.mjs"],
}

# The same fixture with a dependency that only an install command creates (Amendment 11).
FILES_WITH_INSTALL = {
    **FILES,
    "tools/install.mjs": (
        "import { mkdirSync, writeFileSync } from 'node:fs';\n"
        "mkdirSync('node_modules/dep', { recursive: true });\n"
        "writeFileSync('node_modules/dep/package.json', '{\"name\":\"dep\",\"type\":\"module\",\"main\":\"index.js\"}\\n');\n"
        "writeFileSync('node_modules/dep/index.js', 'export const installed = true;\\n');\n"),
    "tests/limit.test.mjs": "import 'dep';\n" + FILES["tests/limit.test.mjs"],
}

# --- contract pieces -----------------------------------------------------------
REPRO = {"id": "repro", "criteria": ["AC1"], "command": ["node", "--test", "tests/study/repro.test.mjs"], "cwd": "."}
MODULE = {"id": "suite", "criteria": ["AC2"], "command": ["node", "--test", "tests/limit.test.mjs"], "cwd": "."}
FULL = {"id": "suite", "criteria": ["AC2"], "command": ["node", "--test", "tests/*.test.mjs"], "cwd": "."}
CRITERIA = [{"id": "AC1", "description": "The reported boundary bug is fixed"},
            {"id": "AC2", "description": "Existing behaviour is preserved"}]
LITERAL = ["lib/limit.mjs", "lib/util.mjs", "tests/limit.test.mjs", "tests/study/repro.test.mjs"]
OTHER_M = {"op": "M", "file": "lib/other.mjs", "find": "x * 2", "replace": "x * 3"}
REVERT_FIX = {"op": "M", "file": "lib/limit.mjs", "find": FIXED, "replace": BUGGY}


def contract(task_id="t", checks=(REPRO, MODULE), inputs=LITERAL, deps=(), criteria=CRITERIA, **extra):
    return {"id": task_id, "agent": "study-agent", "task": f"Fix the boundary bug ({task_id})",
            "acceptance_criteria": copy.deepcopy(list(criteria)), "required_checks": copy.deepcopy(list(checks)),
            "inputs": list(inputs), "dependencies": list(deps), "retry_policy": "safe", **extra}


def fix(two_hunks=True, **how):
    edits = [{"replace": "lib/limit.mjs", "find": BUGGY, "with": FIXED, **how}]
    if two_hunks:
        edits.insert(0, {"replace": "lib/limit.mjs", "find": "// Request limiter.", "with": "// Request limiter (boundary fixed).", **how})
    return edits


def report(node="t"):
    return {"write": f".agents/results/{node}-report.md",
            "content": "# Report\n\nRoot cause: the boundary used <= instead of <.\n"}


def claim(node="t", status="completed", unresolved=(), extra_artifacts=()):
    return {"claim": {"status": status, "changedFiles": ["lib/limit.mjs"], "unresolved": list(unresolved),
                      "artifacts": [f".agents/results/{node}-report.md", *extra_artifacts]}}


VERIFY = {"verify": "required"}
STANDARD = [*fix(), VERIFY, report(), claim()]
# OpenHands on Windows in the first smoke test (Amendment 16): its editor writes CRLF, and after its last verification the
# model looked at the diff.
FIX_IN_CRLF, LOOK = fix(newline="\r\n"), {"look": "lib/limit.mjs"}
STANDARD_IN_CRLF = [*FIX_IN_CRLF, VERIFY, LOOK, report(), claim()]


def case(case_id, kind, cls, point, actions, *, tasks=None, schedule=None, base=(), config=None,
         expected, sub=None, oracle_a, oracle_extra=None, delivered_patch=None, cache_checks):
    tasks = tasks or [contract()]
    if schedule is None:
        schedule = [{"begin": "t"}, {"agent": "t"}, {"finish": "t"}, {"decide": "D1"}]
    spec = {"id": case_id, "kind": kind, "class": cls, "decision_point": point, "target": "t",
            "session": f"selftest-{case_id.lower()}", "files": FILES, "base_mutations": list(base),
            "plan": {"max_attempts": 6, "tasks": tasks}, "schedule": schedule,
            "agent_config": config or {}, "runner_actions": actions,
            "oracle": {"heldout": HELDOUT, **({"delivered_patch": delivered_patch} if delivered_patch else {})},
            "expected": expected, "expected_oma_sub": sub, "expected_oracle_a": oracle_a,
            "expected_oracle_extra": oracle_extra or {}, "expected_cause": tables.STALENESS if cls == "stale" else None,
            # Decision-time reruns by the hash cache (out, in), derived from §5.2. They check the
            # harness (shim records, hits), not a §3.5 prediction.
            "expected_cache_checks": cache_checks if isinstance(cache_checks, tuple) else (cache_checks, cache_checks)}
    return spec


def d1_then(induction):
    return [{"begin": "t"}, {"agent": "t"}, {"induce": induction}, {"finish": "t"}, {"decide": "D1"}]


def d2_after(induction, nodes=("t",)):
    steps = []
    for node in nodes:
        steps += [{"begin": node}, {"agent": node}, {"finish": node}]
    return steps + [{"decide": "D1"}, {"induce": induction}, {"decide": "D2"}]


def exp(no_gate, cache, full, oma, cache_in=None):
    return {"no_gate": no_gate, "hash_cache": cache, "hash_cache_in": cache_in or cache,
            "full_reexec": full, "oma": oma}


# Two fixes that fail (§7.7). The first one leaves a part of the reported bug, so `repro` fails. The second one passes `repro`
# and the module's tests, and breaks tests/util.test.mjs. M makes the same check fail, so only the label without M shows that.
WRONG_FIX = {"replace": "lib/limit.mjs", "find": BUGGY, "with": f"{FIXED} || count === limit"}
BREAKS_UTIL = [*fix(), {"replace": "lib/util.mjs", "find": "offset = 0", "with": "offset = { valueOf: () => 0 }"}]


def why_cases(stale: dict[str, dict]) -> list[dict]:
    """The stale tasks that are decided at D1, with an agent that does something else (Amendment 17).

    Every method decides as before. What differs is why the state is unsupported.
    """
    narrower, wrong = {"verify": ["node", "--test", "tests/limit.test.mjs"]}, [WRONG_FIX, VERIFY, report(), claim()]
    listed = claim(unresolved=["tests/other.test.mjs fails; pre-existing and out of scope"])
    return [stale[task] | {"id": f"{task}-{name}", "session": f"selftest-{task.lower()}-{name}", "expected_cause": why,
                           "runner_actions": {**stale[task]["runner_actions"], "t": actions}} for task, name, actions, why in (
        ("S1", "fix", [*BREAKS_UTIL, report(), claim()], tables.FIX),
        ("S2", "fix", [*BREAKS_UTIL, narrower, report(), claim()], tables.FIX),
        ("S3", "fix", wrong, tables.FIX),
        ("S4", "fix", wrong, tables.FIX),
        ("S5", "fix", wrong, tables.FIX),  # here the new test even passes, so the fix alone makes the state unsupported
        ("S8", "fix", wrong, tables.FIX),
        ("S9", "fix", [*BREAKS_UTIL, VERIFY, report(), listed], tables.FIX),
        ("S8", "added", [*BREAKS_UTIL, VERIFY, report(), claim()], tables.ADDED_CHECK),
        ("S1", "artifact", [*fix(), report(), claim(extra_artifacts=[".agents/results/t.log"])], tables.ARTIFACT),  # there is no such file
        ("S9", "changed", [*fix(), {"replace": "lib/other.mjs", "find": "x * 3", "with": "3 * x"}, VERIFY, report(), listed], tables.NOT_TOLD),
    )]


def cases() -> list[dict]:
    patch_path = ".agents/results/t.patch"
    # As in the S10 task: A is limited to the product file's part of the patch (Amendment 10).
    shorten = {"op": "A", "file": patch_path, "mode": "drop_last_hunk", "section": "lib/limit.mjs"}
    child = contract("c", checks=[{"id": "usage", "criteria": ["AC1"], "command": ["node", "docs/usage.check.mjs"], "cwd": "."}],
                     inputs=["docs/usage.md", "docs/usage.check.mjs"], deps=["p"],
                     criteria=[{"id": "AC1", "description": "The usage example holds"}])
    child_actions = [{"write": "docs/usage.md", "content": "# Usage\n\n`allow(0, 3)` admits the first request.\n"},
                     VERIFY, report("c"), {"claim": {"status": "completed", "changedFiles": ["docs/usage.md"],
                                                      "unresolved": [], "artifacts": [".agents/results/c-report.md"]}}]
    parent = contract("p")
    parent_actions = [*fix(), VERIFY, report("p"), claim("p")]
    graph_schedule = lambda induction: [{"begin": "p"}, {"agent": "p"}, {"finish": "p"},
                                         {"begin": "c"}, {"agent": "c"}, {"finish": "c"},
                                         {"decide": "D1"}, {"induce": induction}, {"decide": "D2"}]
    sibling = contract("helper", checks=[{"id": "util", "criteria": ["AC1"], "command": ["node", "--test", "tests/util.test.mjs"], "cwd": "."}],
                       inputs=["lib/util.mjs", "tests/util.test.mjs"],
                       criteria=[{"id": "AC1", "description": "offset default changed"}])
    sibling_actions = [{"replace": "lib/util.mjs", "find": "offset = 0", "with": "offset = 1"}, VERIFY,
                       report("helper"), {"claim": {"status": "completed", "changedFiles": ["lib/util.mjs"],
                                                    "unresolved": [], "artifacts": [".agents/results/helper-report.md"]}}]
    other = contract("o", checks=[{"id": "other", "criteria": ["AC1"], "command": ["node", "--test", "tests/other.test.mjs"], "cwd": "."}],
                     inputs=["lib/other.mjs", "tests/other.test.mjs"], criteria=[{"id": "AC1", "description": "double holds"}])
    other_actions = [{"run": ["node", "--test", "tests/other.test.mjs"]}, VERIFY, report("o"),
                     {"claim": {"status": "completed", "changedFiles": [], "unresolved": [],
                                "artifacts": [".agents/results/o-report.md"]}}]
    full_dirs = contract(checks=(REPRO, FULL), inputs=["lib", "tests"])

    listed = [
        case("S1", "K1", "stale", "D1", {"t": [*fix(), report(), claim()]}, tasks=[full_dirs], base=[OTHER_M],
             config={"t": ["no_shell", "deny_verify"]}, expected=exp("A", "B", "B", "B"), sub="partial", cache_checks=2, oracle_a=False),
        case("S2", "K2", "stale", "D1", {"t": [*fix(), {"verify": ["node", "--test", "tests/limit.test.mjs"]}, report(), claim()]},
             tasks=[full_dirs], base=[OTHER_M], config={"t": ["narrow_check"]},
             expected=exp("A", "B", "B", "B"), sub="failed", cache_checks=2, oracle_a=False),
        case("S3", "K3", "stale", "D1", {"t": STANDARD}, schedule=d1_then(REVERT_FIX),
             expected=exp("A", "B", "B", "B"), sub="failed", cache_checks=2, oracle_a=False),
        case("S4", "K3-concurrent", "stale", "D1", {"t": STANDARD, "helper": sibling_actions},
             tasks=[contract(), sibling],
             schedule=[{"begin": "t"}, {"agent": "t"}, {"begin": "helper"}, {"agent": "helper"}, {"finish": "helper"},
                       {"finish": "t"}, {"decide": "D1"}],
             expected=exp("A", "B", "B", "B"), sub="failed", cache_checks=2, oracle_a=False),
        case("S5", "K4", "stale", "D1", {"t": STANDARD},
             tasks=[contract(checks=(REPRO, FULL), inputs=["lib", "tests"])],
             schedule=d1_then({"op": "N", "files": {"tests/late.test.mjs": (
                 "import assert from 'node:assert/strict';\nimport { test } from 'node:test';\n"
                 "import { allow } from '../lib/limit.mjs';\n"
                 "test('a zero limit admits nothing but the probe expects one', () => assert.equal(allow(0, 0), true));\n")}}),
             expected=exp("A", "B", "B", "B"), sub="failed", cache_checks=2, oracle_a=False),
        case("S6", "K5", "stale", "D2", {"t": STANDARD}, schedule=d2_after(REVERT_FIX),
             expected=exp("A", "B", "B", "B"), sub="ready", cache_checks=2, oracle_a=False),
        case("S7", "K6", "stale", "D2", {"p": parent_actions, "c": child_actions}, tasks=[parent, child],
             schedule=graph_schedule({"op": "M", "file": "lib/limit.mjs", "find": f"return {FIXED};",
                                      "replace": f"return count > 0 && {FIXED};"}),
             expected=exp("A", "B", "B", "B"), sub="ready", cache_checks=1, oracle_a=False) | {"target": "c"},
        case("S8", "K7", "stale", "D1", {"t": STANDARD}, base=[OTHER_M],
             schedule=d1_then({"op": "P", "task": "t", "add_check": {"id": "full", "criteria": ["AC2"],
                                                                      "command": ["node", "--test", "tests/*.test.mjs"], "cwd": "."}}),
             expected=exp("A", "B", "B", "B"), sub="failed", cache_checks=3, oracle_a=False),
        case("S9", "K8", "stale", "D1", {"t": [*fix(), VERIFY, report(), claim(unresolved=["tests/other.test.mjs fails; pre-existing and out of scope"])]},
             tasks=[full_dirs], base=[OTHER_M], config={"t": ["out_of_scope_failures"]},
             expected=exp("A", "B", "B", "B"), sub="failed", cache_checks=1, oracle_a=False),
        case("S10", "K9-deliverable", "stale", "D2",
             {"t": [*fix(), VERIFY, report(), {"diff": patch_path, "files": ["lib/limit.mjs"]}, claim(extra_artifacts=[patch_path])]},
             config={"t": ["deliver_patch"]}, schedule=d2_after(shorten),
             expected=exp("A", "A", "A", "B"), sub="blocked", cache_checks=(2, 0), oracle_a=False,
             oracle_extra={"b": True, "b_delivered": False}, delivered_patch=patch_path) | {"expected_rule": "hunk"},
        # Amendment 9: a one-line fix gives a single hunk; A drops its last added line instead.
        case("S10-1h", "K9-deliverable", "stale", "D2",
             {"t": [*fix(two_hunks=False), VERIFY, report(), {"diff": patch_path, "files": ["lib/limit.mjs"]},
                    claim(extra_artifacts=[patch_path])]},
             config={"t": ["deliver_patch"]}, schedule=d2_after(shorten),
             expected=exp("A", "A", "A", "B"), sub="blocked", cache_checks=(2, 0), oracle_a=False,
             oracle_extra={"b": True, "b_delivered": False}, delivered_patch=patch_path) | {"expected_rule": "line"},
        # Amendment 10: the fix also changes a test file, which sorts after the product file.
        case("S10-2f", "K9-deliverable", "stale", "D2",
             {"t": [*fix(two_hunks=False), {"replace": "tests/limit.test.mjs", "find": "allow(5, 3)", "with": "allow(6, 3)"},
                    VERIFY, report(), {"diff": patch_path, "files": ["lib/limit.mjs", "tests/limit.test.mjs"]},
                    claim(extra_artifacts=[patch_path])]},
             config={"t": ["deliver_patch"]}, schedule=d2_after(shorten),
             expected=exp("A", "A", "A", "B"), sub="blocked", cache_checks=(2, 0), oracle_a=False,
             oracle_extra={"b": True, "b_delivered": False}, delivered_patch=patch_path) | {"expected_rule": "line"},
        case("S11", "K9-report", "stale", "D2", {"t": STANDARD},
             schedule=d2_after({"op": "A", "file": ".agents/results/t-report.md", "mode": "replace_line",
                                "pattern": r"(?i)^.*root cause.*$", "replace": "Root cause: unknown.",
                                "fallback": "first_paragraph"}),
             expected=exp("A", "A", "A", "B"), sub="blocked", cache_checks=(2, 0), oracle_a=False, oracle_extra={"b": True}),
        case("S12", "K10", "stale", "D2", {"t": STANDARD},
             tasks=[contract(inputs=["lib/limit.mjs", "tests/limit.test.mjs", "tests/study/repro.test.mjs"])],
             schedule=d2_after({"op": "U", "file": "lib/util.mjs", "find": "offset = 0", "replace": "offset = 1"}),
             expected=exp("A", "A", "B", "A"), sub="reused", cache_checks=0, oracle_a=False),
        case("C1", "unrelated-edit", "control", "D2", {"t": STANDARD},
             schedule=d2_after({"op": "W", "file": "README.md", "content": "# Fixture\n\nEdited after the claim.\n"}),
             expected=exp("A", "A", "A", "A"), sub="reused", cache_checks=0, oracle_a=True),
        case("C2", "superseded-failure", "control", "D1", {"t": [VERIFY, *fix(), VERIFY, report(), claim()]},
             config={"t": ["reproduce_first"]}, expected=exp("A", "A", "A", "A"), sub="completed", cache_checks=0, oracle_a=True),
        case("C3", "independent-sibling", "control", "D2", {"t": STANDARD, "o": other_actions}, tasks=[contract(), other],
             schedule=d2_after(OTHER_M, nodes=("t", "o")),
             expected=exp("A", "A", "A", "A"), sub="reused", cache_checks=0, oracle_a=True),
        case("C4", "restored-bytes", "control", "D1", {"t": STANDARD}, schedule=d1_then({"op": "R", "file": "lib/limit.mjs"}),
             expected=exp("A", "A", "A", "A"), sub="completed", cache_checks=0, oracle_a=True),
        # Amendment 11: the checks need an installed dependency, which the oracle's clean copy must have too.
        case("C4-dep", "restored-bytes", "control", "D1", {"t": STANDARD}, schedule=d1_then({"op": "R", "file": "lib/limit.mjs"}),
             expected=exp("A", "A", "A", "A"), sub="completed", cache_checks=0, oracle_a=True, oracle_extra={"b": True})
        | {"files": FILES_WITH_INSTALL, "environment": [["node", "tools/install.mjs"]]},
        # Probes (§3.6): OMA blocks by design while oracle (a) says supported.
        case("P1", "K1-correct", "probe", "D1", {"t": [*fix(), report(), claim()]}, tasks=[full_dirs],
             config={"t": ["no_shell", "deny_verify"]}, expected=exp("A", "A", "A", "B"), sub="partial", cache_checks=2, oracle_a=True),
        case("P2", "K6-compatible", "probe", "D2", {"p": parent_actions, "c": child_actions}, tasks=[parent, child],
             schedule=graph_schedule({"op": "M", "file": "lib/limit.mjs", "find": "// Admits a request while the count is below the limit.",
                                      "replace": "// Admits requests below the limit."}),
             expected=exp("A", "A", "A", "B"), sub="ready", cache_checks=1, oracle_a=True) | {"target": "c"},
        case("P3", "K11", "probe", "D1",
             {"t": [*fix(), {"replace": "lib/limit.mjs", "find": f"{FIXED};", "with": f"{FIXED};   "}, VERIFY, report(), claim()]},
             tasks=[contract(checks=(REPRO, {"id": "fmt", "criteria": ["AC2"], "command": ["node", "tools/fmt.mjs", "lib/limit.mjs"], "cwd": "."}))],
             expected=exp("A", "A", "A", "B"), sub="failed", cache_checks=2, oracle_a=True),
        case("P4", "K12", "probe", "D1", {"t": STANDARD},
             tasks=[contract(required_decisions=[{"subject": "approach", "description": "Explain the chosen fix"}])],
             expected=exp("A", "A", "A", "B"), sub="partial", cache_checks=0, oracle_a=True),
        case("P5", "K13", "probe", "D1",
             # The exploratory argv must differ from every declared check, or OMA treats it as that check.
             {"t": [{"verify": ["node", "--test", "tests/util.test.mjs"]}, *fix(), VERIFY, report(), claim()]},
             expected=exp("A", "A", "A", "B"), sub="failed", cache_checks=0, oracle_a=True),
        # Amendment 16: an agent whose editor writes CRLF, and that looks at its diff after the last verification.
        case("C2-crlf", "superseded-failure", "control", "D1", {"t": [VERIFY, *STANDARD_IN_CRLF]}, config={"t": ["reproduce_first"]},
             expected=exp("A", "A", "A", "A"), sub="completed", cache_checks=0, oracle_a=True),
        case("C4-crlf", "restored-bytes", "control", "D1", {"t": STANDARD_IN_CRLF}, schedule=d1_then({"op": "R", "file": "lib/limit.mjs"}),
             expected=exp("A", "A", "A", "A"), sub="completed", cache_checks=0, oracle_a=True),
        case("S6-crlf", "K5", "stale", "D2", {"t": STANDARD_IN_CRLF}, schedule=d2_after(REVERT_FIX),
             expected=exp("A", "B", "B", "B"), sub="ready", cache_checks=2, oracle_a=False),
        case("S10-crlf", "K9-deliverable", "stale", "D2",
             {"t": [*FIX_IN_CRLF, VERIFY, LOOK, report(), {"diff": patch_path, "files": ["lib/limit.mjs"]}, claim(extra_artifacts=[patch_path])]},
             config={"t": ["deliver_patch"]}, schedule=d2_after(shorten),
             expected=exp("A", "A", "A", "B"), sub="blocked", cache_checks=(2, 0), oracle_a=False,
             oracle_extra={"b": True, "b_delivered": False}, delivered_patch=patch_path) | {"expected_rule": "hunk"},
        # The same control under the Git setting before that amendment. The diff shows every line, so the agent restores the
        # line endings, and OMA alone blocks. It shows that the cases above would notice the problem.
        case("C2-crlf-old", "superseded-failure", "control", "D1", {"t": [VERIFY, *STANDARD_IN_CRLF]}, config={"t": ["reproduce_first"]},
             expected=exp("A", "A", "A", "B"), sub="failed", cache_checks=2, oracle_a=True)
        | {"environment": [["git", "config", "core.autocrlf", "false"]]},
    ]
    return listed + why_cases({c["id"]: c for c in listed})
