#!/usr/bin/env python3
"""Isolated drafting sessions for the task contracts (DESIGN.md §8.1, Amendment 7).

One fresh headless Claude Code session per task (the R1 CLI, model and login),
with its working directory set to a base-only checkout of that task's
repository. The session is given only the task statement, the §3.3 template
and the task's §3.5 "Contract specifics" cell (PROMPT.md), and writes the
reproduction test and `study-draft/contract.json`.

Isolation, by construction and by rule:
- the checkout is created by fetching only the base commit, so no fix commit
  (the task's own or any newer one) is ever present;
- at most one checkout per repository exists at a time; a task's checkout is
  deleted when its drafting has ended, and no other task's draft or checkout of
  the same repository is on disk while a session runs, except inside this
  repository's `study/tasks/`, which the session's settings deny;
- tools are Bash, Read, Edit, Write, Glob and Grep (no web tools); user
  settings, hooks, plugins and MCP servers are not loaded;
- the session's settings deny file-tool access to this repository, to the
  orchestrator's scratch folders and to the Claude configuration directory,
  and the prompt forbids leaving the working directory and using the network.
  The Bash tool is not confined by those rules; its commands are kept in the
  transcript, which `audit` scans.

The orchestrator validates each draft (structure; on a fresh copy of the base:
the reproduction check fails, the other checks pass, no check changes the
tree). A draft that fails is sent back to its own session (`--resume`) with the
validation output, at most twice. The orchestrator never edits a draft.

Usage:
  draft.py run S1 S5 ...        draft (or continue) the named tasks, one after another
  draft.py audit [IDS...]        scan transcripts for network use and paths outside the checkout
"""
from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from harness.drivers.base import executable  # noqa: E402
from harness.drivers.claude_code import parse_stream  # noqa: E402
from studylib.common import (  # noqa: E402
    STUDY_ROOT, git, read_json, rel, remove_tree, run, write_json, write_text,
)
from studylib.tasks import TASKS, dump, pool_entry, run_checks, validate_contract  # noqa: E402

HERE = Path(__file__).resolve().parent
MANIFEST = TASKS / "manifest.public.json"
DESIGN = STUDY_ROOT / "DESIGN.md"
TOOLS = "Bash,Read,Edit,Write,Glob,Grep"
MAX_CORRECTIONS = 2
STAGE = Path(os.environ.get("STUDY_DRAFT_STAGE", Path.home() / "study-draft"))
# This repository (the worktree and, through `git rev-parse --git-common-dir`, its main checkout)
# and the orchestrator's scratch folder; the sessions' settings deny file-tool access to them.
DENY_ROOTS = [STUDY_ROOT.parents[3], Path(os.environ.get("STUDY_SCRATCH", Path.home() / "study-smoke"))]
_common = run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], STUDY_ROOT)["stdout"].strip()
if _common:
    DENY_ROOTS.append(Path(_common).parent)


def manifest_task(task_id: str) -> dict:
    return next(t for t in read_json(MANIFEST)["tasks"] if t["kind"] == task_id)


def design_parts() -> tuple[str, dict]:
    text = DESIGN.read_text(encoding="utf-8")
    template = text[text.index("### 3.3 Contract template"):text.index("### 3.4")].strip()
    template = template.split("\n", 1)[1].strip()
    table = text[text.index("### 3.5 Task table"):text.index("### 3.6")]
    cells = {}
    for line in table.splitlines():
        match = re.match(r"\| (S\d+|C\d) \|", line)
        if match:
            cells[match.group(1)] = [c.strip() for c in line.strip().strip("|").split(" | ")][3]
    return template, cells


def specifics(task_id: str, cells: dict) -> str:
    cell = cells[task_id]
    text = f"> {cell}"
    reference = re.match(r"(Target )?[Aa]s (S\d+)", cell)
    if reference:
        # "As S3" refers to another row; quote that row's cell so the reference is readable.
        text += f"\n\n(The {reference.group(2)} cell it refers to: \"{cells[reference.group(2)]}\")"
    return text


def environment_text(language: str, install: list) -> str:
    commands = "; ".join(" ".join(argv) for argv in install)
    if language == "python":
        return ("`python` on PATH is a virtual environment outside this checkout. The repository's install "
                f"commands have been run: `{commands}`. `PYTHONPATH=src` is set, as the study harness sets "
                "it, so that each copy of the tree imports its own sources.")
    return (f"The repository's install commands have been run: `{commands}`, so `node_modules/` holds its "
            "devDependencies. `node` on PATH is Node.js " + run(["node", "--version"], ".")["stdout"].strip() + ".")


def repro_path(task_id: str, language: str) -> str:
    return f"tests/study/test_{task_id}.py" if language == "python" else f"test/study/{task_id}.js"


def build_prompt(task_id: str) -> str:
    task = manifest_task(task_id)
    pool = pool_entry(task["repo"])
    template, cells = design_parts()
    return (HERE / "PROMPT.md").read_text(encoding="utf-8").format(
        repo=task["repo"], base=task["base"], statement=task["statement"], template=template,
        specifics=specifics(task_id, cells), environment=environment_text(pool["language"], pool["install"]),
        repro_path=repro_path(task_id, pool["language"]), task_id=task_id)


# -- checkout and environment ------------------------------------------------------
def paths(task_id: str) -> dict:
    root = STAGE / task_id
    return {"root": root, "repo": root / "repo", "venv": root / "venv"}


# Session markers of a parent Claude Code process; CLAUDE_CONFIG_DIR (the login) is kept.
NESTED_ENV = ("CLAUDECODE", "CLAUDE_PID", "CLAUDE_EFFORT", "CLAUDE_AGENT_SDK_VERSION")


def clean_env(env: dict) -> dict:
    return {k: v for k, v in env.items()
            if k not in NESTED_ENV and not k.startswith("CLAUDE_CODE_") and k != "ANTHROPIC_API_KEY"}


def task_env(task_id: str) -> dict:
    task, p = manifest_task(task_id), paths(task_id)
    env = clean_env(dict(os.environ))
    # A private temporary folder inside the stage folder: the shared user temp folder (Git Bash's
    # /tmp) would let one session read another's scratch files. Deleted with the checkout.
    tmp = p["root"] / "tmp"
    tmp.mkdir(parents=True, exist_ok=True)
    env.update(TEMP=str(tmp), TMP=str(tmp), TMPDIR=str(tmp),
               # Windows consoles with a legacy code page (cp949 on mini-win) cannot encode the
               # output of some tools (babel's catalogue compile); the harness sets the same.
               PYTHONUTF8="1", PYTHONIOENCODING="utf-8")
    if pool_entry(task["repo"])["language"] == "python":
        scripts = p["venv"] / ("Scripts" if os.name == "nt" else "bin")
        env.update(PATH=str(scripts) + os.pathsep + env.get("PATH", ""), VIRTUAL_ENV=str(p["venv"]),
                   PYTHONPATH="src")
    return env


def prepare(task_id: str, restore: dict | None = None) -> None:
    """Base-only checkout plus the repository's install commands (environment, not task files)."""
    task, p = manifest_task(task_id), paths(task_id)
    others = [d.name for d in STAGE.glob("*") if d.is_dir() and d.name != task_id
              and manifest_task(d.name)["repo"] == task["repo"]]
    if others:
        raise SystemExit(f"{task_id}: another checkout of {task['repo']} is staged ({others}); refusing")
    if p["repo"].exists():
        return
    p["repo"].mkdir(parents=True)
    git(p["repo"], "-c", "core.autocrlf=false", "init", "-q")
    git(p["repo"], "config", "core.autocrlf", "false")
    git(p["repo"], "fetch", "-q", "--no-tags", task["repo"], task["base"])
    git(p["repo"], "checkout", "-q", "-b", "study-base", task["base"])
    pool = pool_entry(task["repo"])
    env = task_env(task_id)
    if pool["language"] == "python":
        outcome = run([sys.executable, "-m", "venv", str(p["venv"])], p["root"], timeout=600)
        assert outcome["exit"] == 0, outcome["stderr"]
    for argv in pool["install"]:
        outcome = run(argv, p["repo"], env=env, timeout=1800)
        if outcome["exit"] != 0:
            raise SystemExit(f"{task_id}: install failed: {argv}: {outcome['stderr'][-1000:]}")
    for name, content in (restore or {}).items():
        write_text(p["repo"] / name, content)


def rule_path(root: Path) -> str:
    """Absolute path in Claude Code permission-rule form (`//c/Users/...` on Windows)."""
    posix = Path(root).resolve().as_posix()
    return f"//{posix[0].lower()}{posix[2:]}" if len(posix) > 1 and posix[1] == ":" else f"/{posix}"


def settings_json() -> str:
    roots = DENY_ROOTS + [Path(os.environ.get("CLAUDE_CONFIG_DIR", Path.home() / ".claude")), Path.home() / ".claude"]
    deny = [f"{tool}({rule_path(root)}/**)" for root in roots for tool in ("Read", "Edit", "Write")]
    return json.dumps({"permissions": {"deny": deny}})


def claude(task_id: str, prompt: str, resume: str | None) -> dict:
    p = paths(task_id)
    argv = [*executable("claude", "STUDY_CLAUDE"), "-p", "--output-format", "stream-json", "--verbose",
            "--max-turns", "150", "--setting-sources", "project", "--strict-mcp-config",
            "--tools", TOOLS, "--permission-mode", "bypassPermissions", "--settings", settings_json()]
    if resume:
        argv += ["--resume", resume]
    started = time.perf_counter()
    outcome = run(argv, p["repo"], env=task_env(task_id), timeout=7200, input_text=prompt)
    init, result, tools, _ = parse_stream(outcome["stdout"].split("\n"))
    return {"argv": argv[1:], "exit": outcome["exit"], "stdout": outcome["stdout"], "stderr": outcome["stderr"],
            "wall_seconds": round(time.perf_counter() - started, 1), "init": init, "result": result,
            "tools": dict(tools)}


# -- collection and validation -----------------------------------------------------
def collect(task_id: str) -> dict:
    """What the session produced: new files (reproduction test, study-draft/), and any tracked change."""
    repo = paths(task_id)["repo"]
    status = git(repo, "status", "--porcelain", "--untracked-files=all")["stdout"].splitlines()
    modified = [line[3:] for line in status if not line.startswith("??")]
    new = {rel(line[3:]) for line in status if line.startswith("??")}
    # Some repositories ignore everything not allow-listed (node-semver's `.gitignore` is `/*`),
    # so git does not list study-draft/ or the reproduction test there: read them from disk too.
    draft_dir = repo / "study-draft"
    if draft_dir.is_dir():
        new |= {rel(str(p.relative_to(repo))) for p in draft_dir.rglob("*") if p.is_file()}
    language = pool_entry(manifest_task(task_id)["repo"])["language"]
    if (repo / repro_path(task_id, language)).is_file():
        new.add(repro_path(task_id, language))
    files = {n: (repo / n).read_text(encoding="utf-8") for n in sorted(new) if (repo / n).is_file()}
    return {"modified": modified, "files": files}


def validate(task_id: str, produced: dict) -> tuple[list[str], dict]:
    task = manifest_task(task_id)
    language = pool_entry(task["repo"])["language"]
    problems = [f"existing file modified or deleted: {m}" for m in produced["modified"]]
    contract_text = produced["files"].get("study-draft/contract.json")
    if contract_text is None:
        return problems + ["study-draft/contract.json is missing"], {}
    try:
        contract = json.loads(contract_text)
    except json.JSONDecodeError as error:
        return problems + [f"study-draft/contract.json is not valid JSON: {error}"], {}
    problems += validate_contract(contract, task_id)
    if contract.get("task") != task["statement"]:
        problems.append("`task` is not the task statement verbatim")
    expected_repro = repro_path(task_id, language)
    if expected_repro not in produced["files"]:
        problems.append(f"the reproduction test {expected_repro} is missing")
    if problems:
        return problems, {}
    # Base behaviour on a fresh copy of the base plus the drafted test files.
    check_root = paths(task_id)["root"] / "check"
    remove_tree(check_root)
    git(paths(task_id)["root"], "clone", "-q", "--no-hardlinks", "-c", "core.autocrlf=false",
        str(paths(task_id)["repo"]), str(check_root))
    for name, content in produced["files"].items():
        if not name.startswith("study-draft/"):
            write_text(check_root / name, content)
    env = task_env(task_id)
    for argv in pool_entry(task["repo"])["install"]:
        run(argv, check_root, env=env, timeout=1800)
    for name in contract["inputs"]:
        if not (check_root / rel(name)).exists():
            problems.append(f"declared input {name} does not exist")
    saved = dict(os.environ)
    os.environ.clear()
    os.environ.update(env)
    try:
        results = run_checks(check_root, contract["required_checks"])
    finally:
        os.environ.clear()
        os.environ.update(saved)
    for check, outcome in zip(contract["required_checks"], results):
        is_repro = any(expected_repro in arg or Path(expected_repro).name in arg for arg in check["command"])
        if is_repro and outcome["exit"] == 0:
            problems.append(f"check {check['id']} (reproduction) passes on the base; it must fail")
        if not is_repro and outcome["exit"] != 0:
            problems.append(f"check {check['id']} fails on the base (exit {outcome['exit']}):\n{outcome['tail']}")
        if outcome["changed"]:
            problems.append(f"check {check['id']} changed the tree: {outcome['changed'][:10]}")
    if not any(any(Path(expected_repro).name in arg for arg in c["command"]) for c in contract["required_checks"]):
        problems.append("no check runs the reproduction test")
    remove_tree(check_root)
    return problems, {"checks": results}


def correction_prompt(problems: list[str]) -> str:
    return ("The orchestrator validated your draft on a fresh copy of the base commit with your reproduction "
            "test added, and found these problems:\n\n" + "\n".join(f"- {p}" for p in problems) +
            "\n\nPlease correct the draft (only the reproduction test and the files under study-draft/), check it "
            "again as before, and reply with one line: `DRAFT READY` or `DRAFT NOT POSSIBLE: <reason>`.")


def save_session(out: Path, index: int, session: dict, prompt: str) -> None:
    write_text(out / f"session-{index}.prompt.md", prompt)
    write_text(out / f"session-{index}.events.jsonl", session["stdout"])
    if session["stderr"].strip():
        write_text(out / f"session-{index}.stderr.txt", session["stderr"])
    result = session["result"] or {}
    write_json(out / f"session-{index}.result.json", {
        "argv": session["argv"], "exit": session["exit"], "wall_seconds": session["wall_seconds"],
        "model": (session["init"] or {}).get("model"), "claude_code_version": (session["init"] or {}).get("claude_code_version"),
        "tools_available": (session["init"] or {}).get("tools"), "tool_calls": session["tools"],
        **{k: result.get(k) for k in ("session_id", "num_turns", "total_cost_usd", "duration_ms", "duration_api_ms",
                                      "usage", "modelUsage", "is_error", "subtype", "terminal_reason", "result")},
    })


def draft(task_id: str) -> dict:
    out = TASKS / task_id / "authoring"
    state_file = out / "state.json"
    state = read_json(state_file) if state_file.exists() else {"sessions": [], "status": "new"}
    if state["status"] in ("validated", "failed"):
        return state
    restore = {}
    if state["sessions"] and (out / "draft-files.json").exists():
        restore = read_json(out / "draft-files.json")
    prepare(task_id, restore)
    while True:
        index = len(state["sessions"])
        if index == 0:
            prompt, resume = build_prompt(task_id), None
        else:
            if index > MAX_CORRECTIONS:
                state["status"] = "failed"
                break
            prompt, resume = correction_prompt(state["sessions"][-1]["problems"]), state["session_id"]
        started = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
        session = claude(task_id, prompt, resume)
        save_session(out, index, session, prompt)
        state["session_id"] = (session["result"] or {}).get("session_id") or state.get("session_id")
        produced = collect(task_id)
        write_json(out / "draft-files.json", produced["files"])
        problems, detail = validate(task_id, produced)
        state["sessions"].append({"index": index, "started_utc": started, "wall_seconds": session["wall_seconds"],
                                  "reply": ((session["result"] or {}).get("result") or "")[-500:],
                                  "problems": problems, "validation": detail})
        write_json(state_file, state)
        print(f"{task_id} session {index}: {'valid' if not problems else str(len(problems)) + ' problem(s)'}", flush=True)
        if not problems:
            state["status"] = "validated"
            break
    write_json(state_file, state)
    if state["status"] == "validated":
        files = read_json(out / "draft-files.json")
        task_dir = TASKS / task_id
        write_text(task_dir / "contract.json", files["study-draft/contract.json"])
        if "study-draft/notes.md" in files:
            write_text(out / "notes.md", files["study-draft/notes.md"])
        for name, content in files.items():
            if not name.startswith("study-draft/"):
                write_text(task_dir / "repro" / name, content)
    remove_tree(paths(task_id)["root"])
    return state


# -- audit ---------------------------------------------------------------------------
NETWORK = re.compile(r"\b(pip3? (install|download)|npm (i|install|view|pack)|npx\s+(?!--no-install)|curl|wget|"
                     r"git (fetch|clone|pull|remote|log --all)|Invoke-WebRequest|gh )", re.I)


def audit(task_ids: list[str]) -> int:
    findings = 0
    for task_id in task_ids:
        for events in sorted((TASKS / task_id / "authoring").glob("session-*.events.jsonl")):
            for line in events.read_text(encoding="utf-8").splitlines():
                try:
                    event = json.loads(line)
                except json.JSONDecodeError:
                    continue
                for block in ((event.get("message") or {}).get("content") or []) if event.get("type") == "assistant" else []:
                    if not (isinstance(block, dict) and block.get("type") == "tool_use"):
                        continue
                    text = json.dumps(block.get("input"))
                    # Absolute paths outside the session's own stage folder (relative `../` stays inside it:
                    # the checkout is `<stage>/<ID>/repo`, and `<stage>/<ID>` holds only that task's files).
                    absolute = re.findall(r"(?i)(?:\b[a-z]:[\\\\/]+|(?<![\w.])/(?:c|tmp|home|users)/)[^\"' ;|&)]*", text)
                    outside = [o for o in absolute
                               if f"study-draft/{task_id}/".lower() not in (o.replace("\\\\", "/").replace("\\", "/").lower() + "/")]
                    if NETWORK.search(text) or outside:
                        findings += 1
                        print(f"{task_id} {events.name}: {block.get('name')} {text[:300]}")
    print(f"{findings} finding(s)")
    return 1 if findings else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=["run", "audit", "prompt"])
    parser.add_argument("ids", nargs="*")
    args = parser.parse_args()
    ids = args.ids or [t["kind"] for t in read_json(MANIFEST)["tasks"]]
    if args.command == "prompt":
        print(build_prompt(ids[0]))
        return 0
    if args.command == "audit":
        return audit(ids)
    STAGE.mkdir(parents=True, exist_ok=True)
    for task_id in ids:
        state = draft(task_id)
        print(f"{task_id}: {state['status']} after {len(state['sessions'])} session(s)", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
