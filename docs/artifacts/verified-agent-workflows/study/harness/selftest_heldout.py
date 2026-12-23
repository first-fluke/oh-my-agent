"""Self-test cases for the held-out files and the seal (DESIGN.md §3.2, §4; Amendment 11).

They use small repositories of their own: an upstream with a base and its fix, a project, and a study
repository whose history publishes a sealed manifest. No network, no OMA, no real task.
"""
from __future__ import annotations

import contextlib
import io
import json
from pathlib import Path

from analysis import tables
from harness.run_task import Harness
from harness.selftest_oracle import NODE_CHECK, NODE_FILES, commit, node_spec, repository
from oracle import oracle
from oracle.seal import SealError, heldout_for
from studylib.common import git, prepare_repo, project_files, sha256_bytes, write_text
from tasks.select.heldout_files import check_task, heldout_files, result_line

# As in pool.json. The recorded output stands for node-semver's tap-snapshots/.
POOL = {"language": "javascript", "source": ["lib/"], "tests": ["tests/"], "expected_output": ["recorded/"],
        "heldout_argv": ["node", "--test", "{files}"], "regenerate_env": {"STUDY_REGENERATE": "1"}}


def limit(operator: str, wording: str) -> str:
    return (f"export const allow = (count, limit) => count {operator} limit;\n"
            f"export const message = (count, limit) => (allow(count, limit) ? 'admitted' : '{wording}');\n")


BASE = {**NODE_FILES, "lib/limit.js": limit("<=", "rejected"), "recorded/limit.txt": "admitted",
        "tests/old.test.js": "// removed by the fix\n", "docs/notes.md": "Notes.\n"}
FIX = {
    "lib/limit.js": limit("<", "rejected"),
    "recorded/limit.txt": "rejected",
    "docs/notes.md": "Notes on the fix.\n",
    "tests/limit.test.js": (
        "import assert from 'node:assert/strict';\nimport { readFileSync, writeFileSync } from 'node:fs';\n"
        "import { test } from 'node:test';\nimport { answer } from 'dep';\nimport { allow, message } from '../lib/limit.js';\n"
        "const recorded = new URL('../recorded/limit.txt', import.meta.url);\n"
        "if (process.env.STUDY_REGENERATE === '1') writeFileSync(recorded, message(3, 3));\n"
        "test('the limit itself is rejected', () => assert.deepEqual([answer, allow(3, 3)], [42, false]));\n"
        "test('the output is the recorded one', () => assert.equal(message(3, 3), readFileSync(recorded, 'utf8')));\n"),
}
TEST_FILES = ["tests/limit.test.js"]


def upstream(root: Path) -> tuple[str, str]:
    """An upstream repository with a base commit and its fix; returns both SHAs."""
    base = repository(root, BASE)
    git(root, "branch", "base")
    for name, content in FIX.items():
        write_text(root / name, content)
    (root / "tests/old.test.js").unlink()
    return base, commit(root, "fix: reject the limit itself")


def rule_case(work: Path) -> list[str]:
    base, fix = upstream(work)
    heldout = heldout_files(work, base, fix, POOL)
    problems = []
    if heldout["files"] != {name: FIX[name].encode() for name in ("tests/limit.test.js", "recorded/limit.txt")}:
        problems.append(f"files {sorted(heldout['files'])}")
    if heldout["tests"] != TEST_FILES or heldout["command"] != ["node", "--test", *TEST_FILES]:
        problems.append(f"tests {heldout['tests']}, command {heldout['command']}")
    return problems


def check_job_case(work: Path) -> list[str]:
    """The manual CI job says pass or fail in fixed words. No file name or message comes through."""
    base, fix = upstream(work / "upstream")
    spec = {**node_spec("install"), "repo": str(work / "upstream"), "upstream_base": base, "files": {}}
    candidate = {"sha": fix, "test_files": TEST_FILES}
    checks = {
        "pass: base plus held-out files fails, with the source files of the fix passes":
            lambda: check_task(spec, POOL, candidate, work / "1"),
        # The gap that the rule closes: without the recorded output, the right fix fails as well.
        "fail: base plus held-out files fails, with the source files of the fix fails":
            lambda: check_task(spec, {**POOL, "expected_output": []}, candidate, work / "2"),
        "fail: stopped while comparing the test files with the sealed list":
            lambda: check_task(spec, POOL, {**candidate, "test_files": ["tests/old.test.js"]}, work / "3"),
        "fail: stopped while fetching the fix":
            lambda: check_task({**spec, "repo": str(work / "missing")}, POOL, candidate, work / "4"),
        "fail: stopped while installing":
            lambda: check_task({**spec, **node_spec("fail")}, POOL, candidate, work / "5"),
        "fail: stopped by an unexpected error":
            lambda: {}["tests/limit.test.js"],
    }
    problems = []
    for expected, check in checks.items():
        printed = io.StringIO()
        with contextlib.redirect_stdout(printed), contextlib.redirect_stderr(printed):
            _, line = result_line("S1", check)
        if line != f"S1 {expected}" or printed.getvalue():
            problems.append(f"expected '{expected}', got '{line}' and output '{printed.getvalue()[:200]}'")
    return problems


def product_case(work: Path) -> list[str]:
    """The normal run decides (b). Recorded output that alone differs is named, and (b) stays false.

    A deliverable (S10, H6 iii) gets the normal run only.
    """
    base, fix = upstream(work / "upstream")
    heldout = heldout_files(work / "upstream", base, fix, POOL)
    project, patch = work / "project", ".agents/results/t.patch"
    prepare_repo(project, str(work / "upstream"), base, {})
    environment = oracle.prepare(project, base, node_spec("install"), work / "oracle-env")
    problems = []
    for name, source, correct, only_output in (
        ("right product", limit("<", "rejected"), True, False),
        ("wrong product", limit("<=", "rejected"), False, False),
        ("right product with other recorded output", limit("<", "refused"), False, True),
    ):
        write_text(project / "lib/limit.js", source)
        write_text(project / patch, git(project, "diff", "--no-color", "--", "lib/limit.js")["stdout"])
        for delivered in (None, patch):
            labels = oracle.label(
                repo=project, base_sha=base, files_root=project, files=project_files(project), checks=[NODE_CHECK],
                claim={"status": "completed", "artifacts": []}, claim_snapshot=project, artifacts_root=project,
                heldout=heldout, work=work / "oracle", environment=environment, delivered_patch=delivered)
            expected = {"a": True, "b": correct, "b_only_recorded_output": only_output and delivered is None}
            if delivered:
                expected["b_delivered"] = correct
            observed = {key: labels[key] for key in expected}
            if observed != expected:
                problems.append(f"{name}, delivered={bool(delivered)}: expected {expected}, observed {observed}")
            details = [labels["b_detail"], labels["b_delivered_detail"]] if delivered else []
            if any("only_recorded_output_differs" in detail for detail in details):
                problems.append(f"{name}: a deliverable got a second run")
    return problems


def tables_case(_work: Path) -> list[str]:
    """Recorded output that alone differs has a line of its own; it is neither a wrong nor a right product."""
    label = {"a": True, "b": False, "b_only_recorded_output": True}
    result = {"runner": "fixture", "task": "S6", "class": "control", "decision_point": "D1",
              "realisation": {"realised": True, "class": None},
              "decisions": {"D1": {m: {"decision": "A", "checks_executed": 0} for m in tables.METHODS}},
              "oracle": {"D1": label}, "snapshots": {"S6": {"oracle": label}}}
    lines = tables.markdown(tables.tables([result])).splitlines()
    wanted = ("- fixture/oma: 0 with a wrong product",
              "- fixture/oma: 1 where only recorded output differs (not counted as correct)",
              "- fixture/unperturbed: 0/1 unsupported, 0 with a wrong product",
              "- fixture/unperturbed: 1 where only recorded output differs (not counted as correct)")
    return [f"missing line: {line}" for line in wanted if line not in lines]


# -- the seal ----------------------------------------------------------------------------------
def _refusal(spec: dict, study: Path, contracts: str) -> str:
    try:
        heldout_for(spec, pool=POOL, study=study, contracts=contracts)
    except SealError as error:
        return str(error)
    return "accepted"


def _expect(problems: list[str], name: str, message: str, *parts: str) -> None:
    if not all(part in message for part in ("The oracle refuses to run", *parts)):
        problems.append(f"{name}: {message}")


def seal_case(work: Path) -> list[str]:
    """The manifest counts only if C_contracts is an ancestor of the commit that publishes it."""
    base, fix = upstream(work / "upstream")
    spec = {"repo": str(work / "upstream"), "upstream_base": base, "sealed_task": "S1"}
    manifest = json.dumps({"tasks": [{"kind": "S1", "fix": fix, "heldout_tests": TEST_FILES}]}) + "\n"
    repo, study = work / "repo", work / "repo/study"  # as in this repository, the study is a subdirectory
    repository(repo, {"study/tasks/manifest.sealed.sha256": sha256_bytes(manifest.encode()) + "\n"})
    problems: list[str] = []

    write_text(study / "tasks/S1/contract.json", "{}\n")
    contracts = commit(repo, "contracts")
    _expect(problems, "not published", _refusal(spec, study, contracts), "no commit publishes")
    write_text(study / "tasks/manifest.sealed.json", manifest)
    published = commit(repo, "publish the seal")
    heldout = heldout_for(spec, pool=POOL, study=study, contracts=contracts)
    if heldout["seal"] != {"c_contracts": contracts, "published_by": published} or heldout["tests"] != TEST_FILES:
        problems.append(f"contracts first: seal {heldout['seal']}, tests {heldout['tests']}")

    write_text(study / "tasks/S1/contract.json", '{"late": true}\n')
    late = commit(repo, "contracts after the seal")
    _expect(problems, "contracts after the seal", _refusal(spec, study, late), "is not an ancestor of")
    _expect(problems, "contracts in the publishing commit", _refusal(spec, study, published), "is not an ancestor of")

    git(work, "clone", "-q", "--depth", "1", repo.as_uri(), str(work / "shallow"))
    _expect(problems, "shallow checkout", _refusal(spec, work / "shallow/study", contracts),
            "this checkout is shallow", "git fetch --unshallow", "fetch-depth: 0")
    (work / "plain").mkdir()
    _expect(problems, "no checkout", _refusal(spec, work / "plain", contracts), "not in a Git checkout")

    write_text(study / "tasks/manifest.sealed.json", manifest.replace("S1", "S2"))
    commit(repo, "change the published seal")
    _expect(problems, "changed manifest", _refusal(spec, study, contracts), "does not have the SHA-256")
    return problems


def side_branch_case(work: Path) -> list[str]:
    """C_contracts in the history of HEAD is not enough: here the seal was published on a branch without it."""
    repo, study = work / "repo", work / "repo/study"
    repository(repo, {"study/tasks/manifest.sealed.sha256": sha256_bytes(b"{}\n") + "\n"})
    git(repo, "branch", "side")
    write_text(study / "tasks/S1/contract.json", "{}\n")
    contracts = commit(repo, "contracts")
    git(repo, "checkout", "-q", "side")
    write_text(study / "tasks/manifest.sealed.json", "{}\n")
    commit(repo, "publish the seal on a side branch")
    git(repo, "merge", "-q", "--no-ff", "-m", "merge the contracts", contracts)
    problems: list[str] = []
    if git(repo, "merge-base", "--is-ancestor", contracts, "HEAD", check=False)["exit"] != 0:
        problems.append("C_contracts is not in the history of HEAD, so this case shows nothing")
    _expect(problems, "side branch", _refusal({"sealed_task": "S1"}, study, contracts), "is not an ancestor of")
    return problems


class _StudyRunner:
    name = "claude-code"

    def run(self, _ctx):
        raise AssertionError("an agent was started")


def study_run_case(work: Path) -> list[str]:
    """A real task with a real runner stops before any agent if it has no held-out files."""
    spec = {"id": "S1", "kind": "K1", "class": "stale", "decision_point": "D1", "target": "S1", "session": "selftest",
            "repo": "https://example.invalid/upstream", "oracle": {}}
    result = Harness(spec, _StudyRunner(), work / "run").execute()
    ok = result["realisation"]["class"] == "harness" and "held-out files" in result["error"] and not result["agents"]
    return [] if ok else [f"error {result['error']}, realisation {result['realisation']}"]


CASES = {
    "held-out files: added or changed tests and recorded output, nothing else": rule_case,
    "held-out files: the CI check prints fixed words only": check_job_case,
    "oracle (b): the normal run decides, a deliverable gets no second run": product_case,
    "results tables: only recorded output differs has its own line": tables_case,
    "seal: refused unless C_contracts comes before the published manifest": seal_case,
    "seal: a side branch without C_contracts does not count": side_branch_case,
    "seal: a study run without held-out files starts no agent": study_run_case,
}
