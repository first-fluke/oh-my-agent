#!/usr/bin/env python3
"""The drafts of round two's contracts (DESIGN-2.md, section 10). It runs on Linux only, in the machine of the runs.

One fresh session of Claude Code writes one draft, with the program, model and effort of R1. It gets the subject line, the
contract template of DESIGN.md 3.3 and what DESIGN-2.md says about the declared inputs (draft-prompt.md). Its working directory
is a checkout of the task's base, with the installs of the runs. If the draft has a wrong form, or if its checks do not behave
on the base as they should, it goes back to the same session, at most twice.

    python round2/drafts.py run ID... --out DIR     the next draft of each task, several sessions at once
    python round2/drafts.py prompt ID               the prompt of a first draft
    python round2/drafts.py audit DIR               network use and paths outside of the checkout, in the stored transcripts
    python round2/drafts.py bundle DIR              the newest draft of each task as text for the check in CI (on_fixes.py)
    python round2/drafts.py store DIR               every draft into round2/tasks/, and the accepted one as the task's contract

`--out` takes one folder for each task with `draft-1`, `draft-2` and so on. A draft that CI has refused has a file
`answer.json` with the word "no". The next draft comes from a new session, which gets the refused draft and that word.

A session sees nothing of the study and nothing of another draft: `bwrap` shows it an empty /tmp and an empty /home, with its
own checkout and the login of the program in it. It has no web tools, no settings of the user and no memory. The prompt
forbids the network. The commands of its shell are not held back, so `audit` looks through them afterwards.
"""
from __future__ import annotations

import argparse
import base64
import gzip
import json
import os
import re
import sys
import time
import zipfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from harness.drivers import RUNTIMES  # noqa: E402
from harness.drivers.claude_code import SHELL_TOOLS, foreign, parse_stream  # noqa: E402
from round2.definitions import (  # noqa: E402
    FOLDER, HERE, LEAVES_MODULES_OUT, all_tasks, behavior_problems, form_problems, pool_of, repro_path, task_spec)
from studylib.common import (  # noqa: E402
    STUDY_ROOT, agent_env, canonical, git, read_json, rel, remove_tree, run, sha256_bytes, write_json, write_text)
from studylib.tasks import check_out, task_environment  # noqa: E402

MAX_CORRECTIONS = 2
MAX_TURNS, TIMEOUT = 150, 7200
AT_ONCE = 4
CONFIG = Path.home() / ".claude"  # the login of R1. It is used where it is, and nobody copies it.
STAGE = Path.home() / "r2" / "drafts"


# -- the prompt ------------------------------------------------------------------------
def template() -> str:
    text = (STUDY_ROOT / "DESIGN.md").read_text(encoding="utf-8")
    return text[text.index("### 3.3 Contract template"):text.index("### 3.4")].strip().split("\n", 1)[1].strip()


def specifics(task: dict) -> str:
    rows = [line for line in (STUDY_ROOT / "DESIGN-2.md").read_text(encoding="utf-8").splitlines()
            if line.startswith(("| S13, S14 |", "| all others, also T2 and T3 |"))]
    left_out, others = (row.strip("| ").split(" | ")[1] for row in rows)
    if task["id"] in LEAVES_MODULES_OUT:
        return (f"> {left_out}\n\nSo declare the one or two source files that the change will touch, the test files that `suite` runs, "
                "and the reproduction test. Do not declare a module that these source files only load. The study wants this gap.")
    return (f"> {others}, where \"the same\" is: {left_out.split(', but not')[0]}\n\nSo declare the source files that the change will touch, "
            "every module of the project that they load, directly or through another one, the test files that `suite` runs, and the "
            "reproduction test.")


def environment_text(task: dict) -> str:
    pool = pool_of(task)
    commands = "; ".join(" ".join(argv) for argv in pool["install"])
    if pool["language"] == "python":
        return ("`python` on PATH is a virtual environment outside this checkout. The repository's install "
                f"commands have been run: `{commands}`. `PYTHONPATH=src` is set, as the study harness sets "
                "it, so that each copy of the tree imports its own sources.")
    return (f"The repository's install commands have been run: `{commands}`, so `node_modules/` holds its "
            "devDependencies. `node` on PATH is Node.js " + run(["node", "--version"], ".")["stdout"].strip() + ".")


def earlier_draft(folder: Path) -> str:
    """What a new session is told about the refused draft before it: its files and the word "no", or what was wrong with its form."""
    files, state = read_json(folder / "draft-files.json"), read_json(folder / "state.json")
    if state["status"] == "formed":
        why = ("Its checks were run on the change that the project itself has made for this task, and the question was whether "
               "all of them pass. The answer was: no. That is all that is known.")
    else:
        why = "It did not get the right form:\n\n" + "\n".join(f"- {problem}" for problem in state["sessions"][-1]["problems"])
    return (f"\n## An earlier draft\n\nAnother session wrote the draft below. {why}\n\nWrite a new draft. You may take from this one "
            "what you find right.\n\n" + "\n".join(f"`{name}`:\n\n```\n{text.rstrip()}\n```\n" for name, text in sorted(files.items())))


def first_prompt(task: dict, refused: Path | None = None) -> str:
    text = (HERE / "draft-prompt.md").read_text(encoding="utf-8").format(
        repo=task["repo"], base=task["base"], statement=task["statement"], template=template(), specifics=specifics(task),
        environment=environment_text(task), repro_path=repro_path(task), task_id=task["id"])
    return text + (earlier_draft(refused) if refused else "")


def correction_prompt(problems: list[str]) -> str:
    return ("The orchestrator validated your draft on a fresh copy of the base commit with your reproduction test added, and found "
            "these problems:\n\n" + "\n".join(f"- {problem}" for problem in problems) +
            "\n\nPlease correct the draft (only the reproduction test and the files under study-draft/), check it again as before, "
            "and reply with one line: `DRAFT READY` or `DRAFT NOT POSSIBLE: <reason>`.")


# -- one session -------------------------------------------------------------------------
class Session:
    """One fresh session and its corrections, for one draft."""

    def __init__(self, task: dict, stage: Path):
        self.task, self.stage, self.id = task, stage, None
        self.repo = stage / "repo"

    def prepare(self) -> None:
        """The base with the installs of the runs. It has the history up to the base and no later commit."""
        remove_tree(self.stage)
        for name in ("repo", "home", "projects"):
            (self.stage / name).mkdir(parents=True)
        self.spec = task_spec(self.task)
        check_out(self.spec, self.repo)
        self.env = self.installed(self.repo, self.stage)

    def installed(self, root: Path, place: Path) -> dict:
        """The installs of the runs in the project at `root`. For Python, `place` gets the virtual environment."""
        env = task_environment(self.spec, place)
        for argv in self.spec["environment"]:
            outcome = run(argv, root, env=env, timeout=1800)
            if outcome["exit"] != 0:
                raise RuntimeError(f"{self.task['id']}: {' '.join(argv)} failed: {outcome['stderr'][-800:]}")
        return env

    def sandbox(self) -> list[str]:
        """An empty /tmp and /home, with the checkout, the login and a transcript folder of its own."""
        return ["bwrap", "--dev-bind", "/", "/", "--perms", "1777", "--tmpfs", "/tmp", "--tmpfs", "/var/tmp", "--tmpfs", "/home",
                "--bind", str(CONFIG), str(CONFIG), "--bind", str(self.stage / "projects"), str(CONFIG / "projects"),
                "--bind", str(self.stage), str(self.stage), "--chdir", str(self.repo), "--die-with-parent", "--"]

    def ask(self, prompt: str) -> dict:
        pins = RUNTIMES["R1"]
        deny = json.dumps({"permissions": {"deny": [f"{tool}(/{CONFIG}/**)" for tool in ("Read", "Edit", "Write")]}})
        argv = [os.environ["STUDY_CLAUDE"], "-p", "--model", pins["model"], "--effort", pins["effort"], "--output-format", "stream-json",
                "--verbose", "--max-turns", str(MAX_TURNS), "--setting-sources", "project", "--strict-mcp-config", "--tools", SHELL_TOOLS,
                "--permission-mode", "bypassPermissions", "--settings", deny, *(["--resume", self.id] if self.id else [])]
        env = {**agent_env(self.env, self.spec["env"]), "HOME": str(self.stage / "home"), "CLAUDE_CONFIG_DIR": str(CONFIG),
               "DISABLE_AUTOUPDATER": "1", "CLAUDE_CODE_DISABLE_AUTO_MEMORY": "1"}
        started, begun = time.perf_counter(), time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
        outcome = run([*self.sandbox(), *argv], self.repo, env=env, timeout=TIMEOUT, input_text=prompt)
        init, result, tools, limit = parse_stream(outcome["stdout"].split("\n"))
        self.id = (result or {}).get("session_id") or self.id
        reported = {"model": (init or {}).get("model"), "version": (init or {}).get("claude_code_version")}
        return {"prompt": prompt, "events": outcome["stdout"], "stderr": outcome["stderr"], "record": {
            "started_utc": begun, "wall_seconds": round(time.perf_counter() - started, 1), "argv": argv[1:], "exit": outcome["exit"],
            **reported, "pinned": all(reported[key] == pins[key] for key in reported),
            "foreign": foreign(init or {}, SHELL_TOOLS, {"skills": set(), "agents": set()}), "limit": limit, "tool_calls": dict(tools),
            **{key: (result or {}).get(key) for key in ("session_id", "num_turns", "total_cost_usd", "duration_ms", "duration_api_ms",
                                                        "usage", "modelUsage", "is_error", "subtype", "terminal_reason", "result")}}}

    # -- what it has written ------------------------------------------------------------
    def produced(self) -> tuple[dict, list[str]]:
        """The new files, and what was changed that was there before."""
        status = git(self.repo, "status", "--porcelain", "--untracked-files=all")["stdout"].splitlines()
        # The `.gitignore` of a project can hide a new file, so the two places that matter are read from the disk as well.
        new = {rel(line[3:]) for line in status if line.startswith("??")} | {repro_path(self.task)}
        new |= {rel(str(file.relative_to(self.repo))) for file in (self.repo / "study-draft").rglob("*") if file.is_file()}
        files = {name: (self.repo / name).read_text(encoding="utf-8", errors="replace") for name in sorted(new) if (self.repo / name).is_file()}
        return files, [line[3:] for line in status if not line.startswith("??")]

    def problems(self, files: dict, changed: list[str]) -> tuple[list[str], list[dict]]:
        found = [f"an existing file was modified or deleted: {name}" for name in changed]
        repro, text = repro_path(self.task), files.get("study-draft/contract.json")
        if repro not in files:
            found.append(f"the reproduction test {repro} is missing")
        try:
            contract = json.loads(text) if text else None
        except json.JSONDecodeError as error:
            contract = None
            found.append(f"study-draft/contract.json is not valid JSON: {error}")
        if text is None:
            found.append("study-draft/contract.json is missing")
        other = [name for name in files if name != repro and not name.startswith("study-draft/")]
        found += [f"a file outside of study-draft/ that nobody asked for: {name}" for name in other]
        if found:
            return found, []
        # A fresh copy of the base with the reproduction test, as the harness would make it.
        checking = self.stage / "checking"
        remove_tree(checking)
        fresh = checking / "repo"
        check_out(task_spec(self.task, {repro: files[repro]}), fresh, str(self.repo))
        found = form_problems(contract, self.task, fresh)
        if found:
            return found, []
        return with_environment(self.installed(fresh, checking), behavior_problems, contract, fresh)


def with_environment(env: dict, call, *args):
    """`run_checks` takes the environment of the process. Each draft runs in a process of its own for that reason (`main`)."""
    saved = dict(os.environ)
    os.environ.clear()
    os.environ.update(env)
    try:
        return call(*args)
    finally:
        os.environ.clear()
        os.environ.update(saved)


# -- one draft ----------------------------------------------------------------------------
def answer_of(folder: Path) -> str | None:
    """"yes" or "no" from CI. A draft that never got the right form counts as refused."""
    file = folder / "answer.json"
    if file.exists():
        return read_json(file)["answer"]
    return "no" if read_json(folder / "state.json")["status"] == "wrong form" else None


def drafts_of(out: Path, task_id: str) -> list[Path]:
    return sorted((out / task_id).glob("draft-*"), key=lambda folder: int(folder.name.split("-")[1]))


def draft(task: dict, out: Path) -> str:
    """The next draft of a task. Returns one line for the log."""
    earlier = drafts_of(out, task["id"])
    if earlier and answer_of(earlier[-1]) != "no":
        return f"{task['id']}: {earlier[-1].name} is not refused"
    if len(earlier) == 3:
        return f"{task['id']}: three drafts are refused, so the commit is dropped"
    folder = out / task["id"] / f"draft-{len(earlier) + 1}"
    session = Session(task, STAGE / f"{task['id']}-{len(earlier) + 1}")
    session.prepare()
    rounds, prompt, status = [], first_prompt(task, earlier[-1] if earlier else None), "wrong form"
    for number in range(MAX_CORRECTIONS + 1):
        said = session.ask(prompt)
        write_text(folder / f"session-{number}.prompt.md", said["prompt"])
        write_text(folder / f"session-{number}.events.jsonl", said["events"])
        if said["stderr"].strip():
            write_text(folder / f"session-{number}.stderr.txt", said["stderr"])
        write_json(folder / f"session-{number}.result.json", said["record"])
        if said["record"]["limit"] or not said["record"]["pinned"] or said["record"]["foreign"] or said["record"]["is_error"]:
            # No draft of this session counts. Somebody has to look at it first.
            write_json(folder / "state.json", {"status": "stopped", "sessions": rounds})
            return f"{task['id']}: {folder.name} stopped: {said['record']['limit'] or said['record']['foreign'] or said['record']['result']}"
        files, changed = session.produced()
        problems, results = session.problems(files, changed)
        write_json(folder / "draft-files.json", {name: text for name, text in files.items()
                                                 if name in (repro_path(task), "study-draft/contract.json", "study-draft/notes.md")})
        rounds.append({"index": number, "reply": (said["record"]["result"] or "")[-500:], "problems": problems, "checks": results})
        if not problems:
            status = "formed"
            break
        prompt = correction_prompt(problems)
    files = read_json(folder / "draft-files.json")
    write_json(folder / "state.json", {"status": status, "sessions": rounds,
                                       "sha256": content_digest(content(files)) if status == "formed" else None})
    remove_tree(session.stage)
    turns = sum(read_json(file)["num_turns"] or 0 for file in folder.glob("session-*.result.json"))
    return f"{task['id']}: {folder.name} {status} after {len(rounds)} session(s) and {turns} turns"


# -- for CI ---------------------------------------------------------------------------------
def content(files: dict) -> dict:
    """What counts of a draft: the contract and the reproduction test."""
    return {"contract": json.loads(files["study-draft/contract.json"]),
            "repro": {name: text for name, text in files.items() if not name.startswith("study-draft/")}}


def content_digest(draft: dict) -> str:
    return sha256_bytes(canonical(draft).encode())


def bundle(out: Path) -> str:
    """The newest formed draft of each task that has no answer yet, as one line of text."""
    found = {}
    for folder in sorted(out.iterdir()):
        newest = [one for one in drafts_of(out, folder.name)[-1:] if (one / "state.json").exists()]  # without one it is at work
        if newest and answer_of(newest[0]) is None and read_json(newest[0] / "state.json")["status"] == "formed":
            found[folder.name] = content(read_json(newest[0] / "draft-files.json"))
    return base64.b64encode(gzip.compress(canonical(found).encode(), mtime=0)).decode()


def unbundle(text: str) -> dict:
    return json.loads(gzip.decompress(base64.b64decode(text)))


# -- into the study ---------------------------------------------------------------------------
def store(out: Path, tasks: Path) -> list[str]:
    """`<task>/authoring/draft-<n>/` gets the draft with its answer, and all that its session has printed in raw.zip. The
    accepted draft also becomes the contract and the reproduction test of its task, as they are."""
    lines = []
    for task in sorted(folder.name for folder in out.iterdir() if folder.is_dir()):
        for folder in drafts_of(out, task):
            files, state, kept = read_json(folder / "draft-files.json"), read_json(folder / "state.json"), tasks / task / "authoring" / folder.name
            records = [read_json(file) for file in sorted(folder.glob("session-*.result.json"))]
            answer = read_json(folder / "answer.json") if (folder / "answer.json").exists() else {}
            remove_tree(kept)
            write_json(kept / "draft.json", {"status": state["status"], "sha256": state["sha256"], **answer, "files": files, "sessions": [
                {**session, "record": record} for session, record in zip(state["sessions"], records)]})
            with zipfile.ZipFile(kept / "raw.zip", "w", zipfile.ZIP_DEFLATED) as bundled:
                for file in sorted(folder.glob("session-*")):
                    entry = zipfile.ZipInfo(file.name, (2026, 12, 27, 0, 0, 0))  # the same files always give the same archive
                    entry.compress_type = zipfile.ZIP_DEFLATED
                    bundled.writestr(entry, file.read_bytes())
            if answer_of(folder) == "yes":
                write_text(tasks / task / "contract.json", files["study-draft/contract.json"])
                for name, text in content(files)["repro"].items():
                    write_text(tasks / task / "repro" / name, text)
            lines.append(f"{task} {folder.name}: {answer_of(folder)}")
    return lines


# -- audit ------------------------------------------------------------------------------------
NETWORK = re.compile(r"\b(pip3? (install|download)|npm (ci|i|install|view|pack)\b|npx\s+(?!--no-install)|curl|wget|git (fetch|clone|pull|remote|"
                     r"log --all)|gh )|https?://", re.I)


def audit(out: Path) -> int:
    findings = 0
    for events in sorted(out.rglob("session-*.events.jsonl")):
        stage = f"/r2/drafts/{events.parent.parent.name}-{events.parent.name.split('-')[1]}/"
        for line in events.read_text(encoding="utf-8").splitlines():
            event = json.loads(line) if line.startswith("{") else {}
            for block in (event.get("message") or {}).get("content") or [] if event.get("type") == "assistant" else []:
                if not (isinstance(block, dict) and block.get("type") == "tool_use"):
                    continue
                text = json.dumps(block.get("input"))
                outside = [path for path in re.findall(r"(?<![\w.])/(?:tmp|home|root|var|mnt|opt|etc)/[^\"' ;|&)]*", text) if stage not in path + "/"]
                if NETWORK.search(text) or outside:
                    findings += 1
                    print(f"{events.parent.parent.name} {events.parent.name} {events.name}: {block.get('name')} {text[:300]}")
    print(f"{findings} finding(s)")
    return 1 if findings else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=["run", "one", "prompt", "audit", "bundle", "store"])
    parser.add_argument("what", nargs="*", help="tasks, or for audit, bundle and store the folder with the drafts")
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    if args.command == "audit":
        return audit(Path(args.what[0]))
    if args.command == "bundle":
        print(bundle(Path(args.what[0])))
        return 0
    if args.command == "store":
        print("\n".join(store(Path(args.what[0]), FOLDER)))
        return 0
    tasks = all_tasks()
    chosen = [tasks[name] for name in args.what or tasks]
    if args.command == "prompt":
        print(first_prompt(chosen[0]))
        return 0
    if args.command == "one":
        print(draft(chosen[0], args.out.resolve()), flush=True)
        return 0

    def one(task: dict) -> str:  # a process for each draft, because the checks run in the environment of their process
        outcome = run([sys.executable, "-B", __file__, "one", task["id"], "--out", str(args.out.resolve())], HERE, timeout=4 * TIMEOUT)
        line = outcome["stdout"].strip() or f"{task['id']}: failed: {outcome['stderr'][-1500:]}"
        print(line, flush=True)
        return line

    with ThreadPoolExecutor(AT_ONCE) as pool:
        lines = list(pool.map(one, chosen))
    return 1 if any(": failed" in line or " stopped" in line for line in lines) else 0


if __name__ == "__main__":
    sys.exit(main())
