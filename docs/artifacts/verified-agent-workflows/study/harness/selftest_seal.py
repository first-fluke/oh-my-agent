"""Self-test cases for the seal, and for a whole study run on small repositories (DESIGN.md §3.2, Amendment 11).

A study repository of its own publishes a sealed manifest, so nothing here depends on the real seal. The
study run goes through the harness as a real one does (upstream base, install, seal, claim, labels), with a
fixture agent instead of a runtime. It needs the OMA CLI, but no network and no real task.
"""
from __future__ import annotations

import json
from pathlib import Path

from harness.run_task import SEAL_NOT_CHECKED, Harness
from harness.scripted_runner import ScriptedRunner
from harness.selftest_cases import contract, report
from harness.selftest_heldout import POOL, TEST_FILES, upstream
from harness.selftest_oracle import commit, repository
from oracle.seal import SealError, changed_definitions, heldout_for
from studylib.common import git, sha256_bytes, write_text

CONTRACT = "tasks/S1/contract.json"
REPRO = ("import assert from 'node:assert/strict';\nimport { test } from 'node:test';\nimport { allow } from '../../lib/limit.js';\n"
         "test('the limit itself is rejected', () => assert.equal(allow(3, 3), false));\n")


def sealed_study(root: Path, fix: str) -> tuple[Path, str, str]:
    """A study repository with the seal's hash, then the contracts, then the published manifest."""
    study = root / "study"  # as in this repository, the study is a subdirectory
    manifest = json.dumps({"tasks": [{"kind": "S1", "fix": fix, "heldout_tests": TEST_FILES}]}) + "\n"
    repository(root, {"study/tasks/manifest.sealed.sha256": sha256_bytes(manifest.encode()) + "\n", ".gitignore": "*.tmp\n"})
    for name, content in {CONTRACT: '{"id": "S1"}\n', "tasks/S1/task.json": "{}\n", "tasks/S1/authoring/notes.md": "Notes.\n",
                          "tasks/S1/repro/tests/study/test_S1.py": "def test():\n    pass\n"}.items():
        write_text(study / name, content)
    contracts = commit(root, "contracts")
    write_text(study / "tasks/manifest.sealed.json", manifest)
    return study, contracts, commit(root, "publish the seal")


def _refusal(study: Path, contracts: str, spec: dict | None = None) -> str:
    try:
        heldout_for(spec or {"sealed_task": "S1"}, pool=POOL, study=study, contracts=contracts)
    except SealError as error:
        return str(error)
    return "accepted"


def _expect(problems: list[str], name: str, message: str, *parts: str) -> None:
    if not all(part in message for part in ("The oracle refuses to run", *parts)):
        problems.append(f"{name}: {message}")


def order_case(work: Path) -> list[str]:
    """The seal counts only if C_contracts is an ancestor of the commit that publishes it."""
    base, fix = upstream(work / "upstream")
    repo = work / "repo"
    study, contracts, published = sealed_study(repo, fix)
    spec = {"repo": str(work / "upstream"), "upstream_base": base, "sealed_task": "S1"}
    problems: list[str] = []
    heldout = heldout_for(spec, pool=POOL, study=study, contracts=contracts)
    if heldout["seal"] != {"study": str(study), "c_contracts": contracts, "published_by": published} \
            or heldout["tests"] != TEST_FILES:
        problems.append(f"contracts first: seal {heldout['seal']}, tests {heldout['tests']}")

    git(repo, "checkout", "-q", contracts)
    _expect(problems, "not published", _refusal(study, contracts), "no commit publishes")
    git(repo, "checkout", "-q", "-B", "late", published)
    write_text(study / CONTRACT, '{"id": "S1", "late": true}\n')
    late = commit(repo, "contracts after the seal")
    _expect(problems, "contracts after the seal", _refusal(study, late), "is not an ancestor of")
    _expect(problems, "contracts in the publishing commit", _refusal(study, published), "is not an ancestor of")

    git(work, "clone", "-q", "--depth", "1", repo.as_uri(), str(work / "shallow"))
    _expect(problems, "shallow checkout", _refusal(work / "shallow/study", contracts),
            "this checkout is shallow", "git fetch --unshallow", "fetch-depth: 0")
    (work / "plain").mkdir()
    _expect(problems, "no checkout", _refusal(work / "plain", contracts), "Git cannot read", "not a git repository")

    git(repo, "checkout", "-q", "-B", "changed", published)
    write_text(study / "tasks/manifest.sealed.json", "{}\n")
    commit(repo, "change the published seal")
    _expect(problems, "changed manifest", _refusal(study, contracts), "does not have the SHA-256")
    return problems


def side_branch_case(work: Path) -> list[str]:
    """C_contracts in the history of HEAD is not enough: here the seal was published on a branch without it."""
    study = work / "study"
    repository(work, {"study/tasks/manifest.sealed.sha256": sha256_bytes(b"{}\n") + "\n"})
    git(work, "branch", "side")
    write_text(study / CONTRACT, "{}\n")
    contracts = commit(work, "contracts")
    git(work, "checkout", "-q", "side")
    write_text(study / "tasks/manifest.sealed.json", "{}\n")
    commit(work, "publish the seal on a side branch")
    git(work, "merge", "-q", "--no-ff", "-m", "merge the contracts", contracts)
    problems: list[str] = []
    if git(work, "merge-base", "--is-ancestor", contracts, "HEAD", check=False)["exit"] != 0:
        problems.append("C_contracts is not in the history of HEAD, so this case shows nothing")
    _expect(problems, "side branch", _refusal(study, contracts), "is not an ancestor of")
    return problems


def definitions_case(work: Path) -> list[str]:
    """Every difference on disk counts, tracked or not. CRLF line endings and other files do not."""
    study, contracts, published = sealed_study(work, "0" * 40)
    repro = "tasks/S1/repro/tests/study"
    problems = []

    def observe(name: str, expected: list[str]) -> None:
        observed = changed_definitions(study, contracts)
        if observed != expected:
            problems.append(f"{name}: expected {expected}, observed {observed}")
        git(work, "reset", "-q", "--hard", published)
        git(work, "clean", "-q", "-fdx")

    observe("nothing changed", [])
    for name in (CONTRACT, "tasks/S1/task.json", f"{repro}/test_S1.py"):
        (study / name).write_bytes((study / name).read_bytes().replace(b"\n", b"\r\n"))
    observe("CRLF line endings", [])
    write_text(study / "tasks/S1/authoring/notes.md", "Other notes.\n")
    write_text(study / "DESIGN.md", "Other text.\n")
    observe("a drafting note and the design", [])
    write_text(study / CONTRACT, '{"id": "S1", "edited": true}\n')
    observe("an uncommitted edit", [CONTRACT])
    write_text(study / f"{repro}/test_more.py", "\n")
    write_text(study / f"{repro}/ignored.tmp", "\n")
    observe("untracked and ignored files", [f"{repro}/ignored.tmp", f"{repro}/test_more.py"])
    (study / "tasks/S1/task.json").unlink()
    observe("a missing file", ["tasks/S1/task.json"])
    write_text(study / CONTRACT, '{"id": "S1", "edited": true}\n')
    write_text(study / "tasks/P1/task.json", "{}\n")
    commit(work, "change the definitions later")
    if changed_definitions(study, contracts) != ["tasks/P1/task.json", CONTRACT]:
        problems.append("committed changes: not both reported")
    _expect(problems, "refusal", _refusal(study, contracts), "2 file(s) of the task definitions differ", "tasks/P1/task.json")
    return problems


class FixtureAgent(ScriptedRunner):
    """Scripted, but not by name, so the harness treats its run on a task with a repository as a study run."""

    name = "fixture-agent"


def study_task(repo: Path, base: str) -> dict:
    """The spec of a real task, on the fixture upstream: a control that the right fix makes a supported claim."""
    checks = [{"id": "repro", "criteria": ["AC1"], "command": ["node", "--test", "tests/study/repro.test.js"], "cwd": "."},
              {"id": "suite", "criteria": ["AC2"], "command": ["node", "--test", *TEST_FILES], "cwd": "."}]
    return {
        "id": "S1", "kind": "study-run", "class": "control", "decision_point": "D1", "target": "t", "sealed_task": "S1",
        "session": "selftest-study-run", "repo": str(repo), "upstream_base": base, "language": "javascript",
        "files": {"tests/study/repro.test.js": REPRO}, "environment": [["node", "tools/install.js"]],
        "plan": {"max_attempts": 3, "tasks": [
            contract(checks=checks, inputs=["lib/limit.js", "tests/limit.test.js", "tests/study/repro.test.js"])]},
        "schedule": [{"begin": "t"}, {"agent": "t"}, {"finish": "t"}, {"decide": "D1"}], "oracle": {}}


def study_claim(*artifacts: str) -> dict:
    return {"claim": {"status": "completed", "changedFiles": ["lib/limit.js"], "unresolved": [],
                      "artifacts": [".agents/results/t-report.md", *artifacts]}}


STUDY_FIX = {"replace": "lib/limit.js", "find": "count <= limit", "with": "count < limit"}


def study_run_case(work: Path) -> list[str]:
    """A whole study run: it is labelled with the seal's held-out files, and only while the definitions hold."""
    base, fix = upstream(work / "upstream")
    study, contracts, published = sealed_study(work / "repo", fix)
    spec = study_task(work / "upstream", base)
    actions = [STUDY_FIX, {"verify": "required"}, report(), study_claim()]
    problems = []

    def run(name: str, runner, **oracle_spec) -> dict:
        return Harness({**spec, "oracle": oracle_spec}, runner, work / name).execute()

    dry = Harness(spec, ScriptedRunner({}), work / "dry").result
    if dry["seal"] != SEAL_NOT_CHECKED:
        problems.append(f"a scripted run does not say that the seal was not checked: {dry['seal']}")
    unsealed = run("unsealed", FixtureAgent({"t": actions}))
    if "held-out files" not in (unsealed["error"] or "") or unsealed["agents"]:
        problems.append(f"no held-out files: error {unsealed['error']}, agents {list(unsealed['agents'])}")

    heldout = heldout_for(spec, pool=POOL, study=study, contracts=contracts)
    result = run("sealed", FixtureAgent({"t": actions}), heldout=heldout)
    labels = result["oracle"].get("D1", {})
    if (result["error"], labels.get("a"), labels.get("b"), result["realisation"]["realised"]) != (None, True, True, True):
        problems.append(f"right fix: error {result['error']}, (a) {labels.get('a')}, (b) {labels.get('b')}, "
                        f"realisation {result['realisation']}")
    if result["seal"] != {"study": str(study), "c_contracts": contracts, "published_by": published}:
        problems.append(f"right fix: seal {result['seal']}")
    # A definition that changes while the agent works: checked before the start, and again for the label.
    edited = [*actions, {"write": str(study / CONTRACT), "content": '{"id": "S1", "edited": true}\n'}]
    late = run("edited", FixtureAgent({"t": edited}), heldout=heldout)
    if "task definitions differ" not in (late["error"] or "") or late["oracle"] or late["realisation"]["class"] != "harness":
        problems.append(f"edited during the run: error {late['error']}, labels {list(late['oracle'])}")
    return problems


CASES = {
    "seal: refused unless C_contracts comes before the published manifest": order_case,
    "seal: a side branch without C_contracts does not count": side_branch_case,
    "seal: refused if a task definition differs from C_contracts": definitions_case,
    "seal: a whole study run is labelled only with the seal and unchanged definitions": study_run_case,
}
