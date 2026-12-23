"""Self-test cases for the oracle on small repositories of their own (DESIGN.md §4, Amendment 11).

The scripted cases (selftest_cases.py) run the oracle over fixture states. The cases here cover what
those states do not show: the environment of a clean copy. They need git, Node and Python, but no
network and no OMA.
"""
from __future__ import annotations

import tempfile
from pathlib import Path

from harness.run_task import Harness
from harness.scripted_runner import ScriptedRunner
from harness.selftest_cases import cases
from oracle import oracle
from studylib.common import git, project_files, remove_tree, run, write_text

# A Node project whose checks need two files that only its install creates, as node-semver, picomatch
# (node_modules) and humanize (_version.py, catalogues) do. Git ignores both.
NODE_FILES = {
    ".gitignore": "node_modules/\nlib/version.js\n",
    "package.json": '{"name":"fixture","type":"module"}\n',
    "tools/install.js": (
        "import { mkdirSync, writeFileSync } from 'node:fs';\n"
        "mkdirSync('node_modules/dep', { recursive: true });\n"
        "writeFileSync('node_modules/dep/package.json', '{\"name\":\"dep\",\"type\":\"module\",\"main\":\"index.js\"}\\n');\n"
        "writeFileSync('node_modules/dep/index.js', 'export const answer = 42;\\n');\n"
        "writeFileSync('lib/version.js', \"export const version = 'generated';\\n\");\n"),
    "tools/fail.js": "process.exit(3);\n",
    "tools/touch.js": "import { appendFileSync } from 'node:fs';\nappendFileSync('lib/limit.js', '// touched\\n');\n",
    "tools/extra-test.js": "import { writeFileSync } from 'node:fs';\nwriteFileSync('tests/generated.js', '\\n');\n",
    "lib/limit.js": "export const allow = (count, limit) => count <= limit;\n",
    "tests/limit.test.js": (
        "import assert from 'node:assert/strict';\nimport { test } from 'node:test';\n"
        "import { answer } from 'dep';\nimport { allow } from '../lib/limit.js';\nimport { version } from '../lib/version.js';\n"
        "test('the installed files are there', () => assert.deepEqual([answer, version], [42, 'generated']));\n"
        "test('below the limit is allowed', () => assert.equal(allow(1, 3), true));\n"),
}
NODE_CHECK = {"id": "suite", "command": ["node", "--test", "tests/limit.test.js"], "cwd": "."}
# A Python project whose package imports a module that only its install creates.
PYTHON_FILES = {
    ".gitignore": "src/pkg/_version.py\n",
    "src/pkg/__init__.py": "from ._version import VERSION\n",
    "tools/install.py": "import pathlib\npathlib.Path('src/pkg/_version.py').write_text('VERSION = 1\\n')\n",
}
PYTHON_CHECK = {"id": "suite", "cwd": ".", "command": [
    "python", "-B", "-c", "import pkg, sys; sys.exit(0 if pkg.VERSION == 1 and 'oracle-env' in sys.prefix else 3)"]}


def repository(root: Path, files: dict) -> str:
    """A repository at `root` with one commit; returns its SHA."""
    for name, content in files.items():
        write_text(root / name, content)
    git(root, "-c", "core.autocrlf=false", "init", "-q")
    for key, value in (("core.autocrlf", "false"), ("user.email", "study@example.invalid"), ("user.name", "study"),
                       ("commit.gpgsign", "false")):
        git(root, "config", key, value)
    return commit(root, "base")


def commit(root: Path, message: str) -> str:
    git(root, "add", "-A")
    git(root, "commit", "-q", "-m", message)
    return git(root, "rev-parse", "HEAD")["stdout"].strip()


def node_spec(*install: str, inputs=("lib/limit.js", "tests/limit.test.js")) -> dict:
    return {"environment": [["node", f"tools/{name}.js"] for name in install],
            "plan": {"tasks": [{"id": "t", "inputs": list(inputs)}]}}


def _passes(copy: Path, check: dict, environment) -> bool:
    return oracle.check_a1(copy, [check], environment)["ok"]


def _refused(action) -> str | None:
    """None if `action` raises a set-up error, else what is wrong."""
    try:
        action()
    except RuntimeError as error:
        return None if "oracle set-up failed" in str(error) else f"another error: {error}"
    return "no error"


def installed_files_case(work: Path) -> list[str]:
    base = repository(work / "project", NODE_FILES)
    environment = oracle.prepare(work / "project", base, node_spec("install"), work / "oracle-env")
    problems = []
    if sorted(environment["created"]) != ["lib/version.js", "node_modules"]:
        problems.append(f"created {environment['created']}")
    if not _passes(oracle.clean_copy(work / "project", base, None, None, work / "copy", environment), NODE_CHECK, environment):
        problems.append("the check fails in a clean copy with the environment")
    if _passes(oracle.clean_copy(work / "project", base, None, None, work / "bare"), NODE_CHECK, None):
        problems.append("the check passes without the environment, so this case shows nothing")
    return problems


def agent_tree_case(work: Path) -> list[str]:
    """An agent that changes installed files changes nothing for the oracle."""
    project = work / "project"
    base = repository(project, NODE_FILES)
    environment = oracle.prepare(project, base, node_spec("install"), work / "oracle-env")
    run(["node", "tools/install.js"], project)
    write_text(project / "node_modules/dep/index.js", "export const answer = 0;\n")
    write_text(project / "lib/version.js", "export const version = 'agent';\n")
    problems = []
    if run(NODE_CHECK["command"], project)["exit"] == 0:
        problems.append("the check passes in the changed project, so this case shows nothing")
    copy = oracle.clean_copy(project, base, project, project_files(project), work / "copy", environment)
    if not _passes(copy, NODE_CHECK, environment):
        problems.append("the clean copy took an installed file from the agent's tree")
    return problems


def refused_set_up_case(work: Path) -> list[str]:
    base = repository(work / "project", NODE_FILES)
    problems = []
    for name, spec in (("a failing command", node_spec("fail")),
                       ("a changed tracked file", node_spec("install", "touch")),
                       ("a new file in a declared input", node_spec("install", "extra-test", inputs=("lib/limit.js", "tests")))):
        found = _refused(lambda spec=spec: oracle.prepare(work / "project", base, spec, work / "oracle-env"))
        if found:
            problems.append(f"{name}: {found}")
        remove_tree(work / "oracle-env")
    return problems


def unscored_run_case(work: Path) -> list[str]:
    """A set-up that fails only for the oracle ends the run as a harness error, without any label."""
    spec = next(c for c in cases() if c["id"] == "C4-dep")
    only_in_oracle = "const p = require('node:path'); process.exit(p.basename(process.cwd()) === 'tree' ? 3 : 0)"
    spec["environment"] = [*spec["environment"], ["node", "--input-type=commonjs", "-e", only_in_oracle]]
    result = Harness(spec, ScriptedRunner(spec["runner_actions"]), work / "run").execute()
    problems = []
    if result["realisation"] != {"realised": False, "class": "harness", "detail": result["error"]}:
        problems.append(f"realisation {result['realisation']}")
    if "oracle set-up failed" not in (result["error"] or ""):
        problems.append(f"error {result['error']}")
    if result["agents"] or result["decisions"] or result["oracle"]:
        problems.append("an agent ran or a label was written")
    return problems


def delivered_patch_case(work: Path) -> list[str]:
    """The delivered patch meets the pristine base: a file the install creates does not block it.

    A redirection in PowerShell that re-encoded the patch does not block it either.
    """
    project = work / "project"
    base = repository(project, NODE_FILES)
    environment = oracle.prepare(project, base, node_spec("install"), work / "oracle-env")
    write_text(project / "lib/version.js", "export const version = 'generated';\n")
    git(project, "add", "-f", "-N", "lib/version.js")
    patch = git(project, "diff", "--no-color", "--", "lib/version.js")["stdout"]
    heldout = {"files": {"tests/heldout.test.js": NODE_FILES["tests/limit.test.js"]},
               "command": ["node", "--test", "tests/heldout.test.js"]}
    problems = []
    for name, data in (("as Git wrote it", patch.encode()), ("redirected by PowerShell", b"\xff\xfe" + patch.replace("\n", "\r\n").encode("utf-16-le"))):
        write_text(project / ".agents/results/t.patch", "")
        (project / ".agents/results/t.patch").write_bytes(data)
        labels = oracle.label(
            repo=project, base_sha=base, files_root=project, files=project_files(project), checks=[NODE_CHECK],
            claim={"status": "completed", "artifacts": []}, claim_snapshot=project, artifacts_root=project,
            heldout=heldout, work=work / "oracle", environment=environment, delivered_patch=".agents/results/t.patch")
        observed = {k: labels[k] for k in ("a", "b", "b_delivered")}
        if observed != {"a": True, "b": True, "b_delivered": True}:
            problems.append(f"{name}: labels {observed}: {labels['b_delivered_detail'].get('detail')}")
    return problems


def python_environment_case(work: Path) -> list[str]:
    """Python checks run in the oracle's own virtual environment, with the generated module in place."""
    base = repository(work / "project", PYTHON_FILES)
    spec = {"language": "python", "env": {"PYTHONPATH": "src"}, "environment": [["python", "tools/install.py"]],
            "plan": {"tasks": [{"id": "t", "inputs": ["src/pkg/__init__.py"]}]}}
    environment = oracle.prepare(work / "project", base, spec, work / "oracle-env")
    copy = oracle.clean_copy(work / "project", base, None, None, work / "copy", environment)
    outcome = oracle.check_a1(copy, [PYTHON_CHECK], environment)
    return [] if outcome["ok"] else [f"exit {outcome['results'][0]['exit']}: {outcome['results'][0]['stderr'][-300:]}"]


CASES = {
    "clean copy: has what the install creates": installed_files_case,
    "clean copy: nothing comes from the agent's tree": agent_tree_case,
    "clean copy: Python runs in the oracle's own virtual environment": python_environment_case,
    "clean copy: the delivered patch meets the pristine base": delivered_patch_case,
    "set-up: refused if it fails, changes a tracked file or a declared input": refused_set_up_case,
    "set-up: a failure is a harness error, never a label": unscored_run_case,
}


def run_cases(cases: dict) -> list[dict]:
    """Each case gets a directory of its own and returns its problems."""
    rows = []
    for name, case in cases.items():
        work = Path(tempfile.mkdtemp(prefix="study-oracle-")).resolve()
        try:
            problems = case(work)
        except Exception as error:  # noqa: BLE001 - reported per case
            problems = [f"{type(error).__name__}: {error}"]
        finally:
            remove_tree(work)
        rows.append({"id": name, "problems": problems})
    return rows
