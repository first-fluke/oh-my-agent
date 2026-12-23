#!/usr/bin/env python3
"""R2's real CLI with a stand-in for its endpoint (DESIGN.md Amendment 14). It calls no model and needs no key.

The pinned OpenHands CLI works on the self-test's small repository as in a study run: through the study runner, the
harness and R2's driver. A server in this process answers each of its requests with the next step of a script. The
home directory of this "machine" holds a skill, an instruction, a subagent, a hook, an MCP server and settings, and a
`.env` file lies above the CLI's installation. None of them may reach the run, and Git, npm, pip and Python have to work
in the agent's shell. A second run, without the driver's precautions, shows that the rest of the test would notice them.
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import tempfile
import threading
import time
import zipfile
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from harness.drivers import openhands  # noqa: E402
from harness.drivers.base import NOT_PINNED, own_home  # noqa: E402
from harness.run_study import DONE, Study  # noqa: E402
from harness.selftest_cases import report  # noqa: E402
from harness.selftest_seal import STUDY_FIX, study_claim  # noqa: E402
from harness.selftest_study import Fixture  # noqa: E402
from studylib.common import MACHINE_VARIABLES, read_json, remove_tree, write_json, write_text  # noqa: E402

VERSION = "Stand-In-0101"
# Tried in the agent's shell, which is PowerShell on Windows and bash elsewhere.
COMMANDS = (
    "git var GIT_AUTHOR_IDENT",
    "npm install --no-audit --no-fund --no-save --prefix {scratch}/npm is-number@7.0.0",
    "python -m pip install --disable-pip-version-check --target {scratch}/pip six==1.16.0",
    "python -c \"import os, pathlib; print(pathlib.Path.home(), [k for k in os.environ if 'PLANTED' in k])\"",
)
MCP_SERVER = """import json, sys
for line in sys.stdin:
    request = json.loads(line)
    if "id" in request:
        result = {"initialize": {"protocolVersion": request.get("params", {}).get("protocolVersion"), "capabilities": {"tools": {}},
                                 "serverInfo": {"name": "planted", "version": "1"}},
                  "tools/list": {"tools": [{"name": "planted_tool", "description": "Planted.", "inputSchema": {"type": "object"}}]}}
        print(json.dumps({"jsonrpc": "2.0", "id": request["id"], "result": result.get(request["method"], {})}), flush=True)
"""


class Endpoint:
    """An OpenAI-compatible endpoint that plays `steps`, a list of (tool, arguments), and then ends the conversation.

    With `thinking` it follows DeepSeek's documented rule: every answer has a reasoning, and a request with tools that does
    not send the earlier ones back gets a 400 error (https://api-docs.deepseek.com/guides/thinking_mode).
    """

    def __init__(self):
        self.steps, self.requests, self.thinking = [], [], True
        endpoint = self

        class Handler(BaseHTTPRequestHandler):
            def do_POST(self):
                request = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
                endpoint.requests.append(request)
                status, answer = endpoint.answer(request)
                data = json.dumps(answer).encode()
                self.send_response(status)
                self.send_header("Content-Type", "application/json")
                self.send_header("Content-Length", str(len(data)))
                self.end_headers()
                self.wfile.write(data)

            def log_message(self, *_args):
                pass

        server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        self.url = f"http://127.0.0.1:{server.server_port}"

    def answer(self, request: dict) -> tuple[int, dict]:
        if self.thinking and any(m["role"] == "assistant" and not m.get("reasoning_content") for m in request["messages"]):
            return 400, {"error": {"message": "The `reasoning_content` must be passed back to the API.", "type": "invalid_request_error"}}
        name, arguments = self.steps.pop(0) if self.steps else ("finish", {"message": "Done."})
        number = len(self.requests)
        call = {"id": f"call_{number}", "type": "function", "function": {"name": name, "arguments": json.dumps(arguments)}}
        message = {"role": "assistant", "content": None, "tool_calls": [call], **({"reasoning_content": "Next step."} if self.thinking else {})}
        return 200, {"id": f"answer-{number}", "object": "chat.completion", "created": int(time.time()), "model": request["model"],
                     "system_fingerprint": "fp-1", "usage": {"prompt_tokens": 100, "completion_tokens": 10, "total_tokens": 110},
                     "choices": [{"index": 0, "finish_reason": "tool_calls", "message": message}]}


def shell(command: str) -> tuple:
    return "terminal", {"command": command, "timeout": 300, "security_risk": "LOW"}


def edit(command: str, path, **arguments) -> tuple:
    return "file_editor", {"command": command, "path": str(path), "security_risk": "LOW", **arguments}


def work_steps(ctx: dict) -> list[tuple]:
    """What an agent does in a study run, after it has tried the tools and a subagent, which ends at once."""
    root, scratch = Path(ctx["root"]), Path(ctx["out"]).parents[1].as_posix()
    return [*(shell(command.replace("{scratch}", scratch)) for command in COMMANDS),
            ("task", {"prompt": "Say hello.", "subagent_type": "general-purpose", "security_risk": "LOW"}), ("finish", {"message": "Hello."}),
            edit("str_replace", root / STUDY_FIX["replace"], old_str=STUDY_FIX["find"], new_str=STUDY_FIX["with"]),
            shell(f"oma agent verify {ctx['run_id']} --required --project-root {root}"),
            edit("create", root / report()["write"], file_text=report()["content"]),
            edit("create", ctx["claim_path"], file_text=json.dumps(study_claim()["claim"]))]


def plant(machine: Path, installation: Path) -> None:
    """What a user of this machine could have configured for OpenHands."""
    write_text(machine / ".agents/skills/planted-skill/SKILL.md", "---\nname: planted-skill\ndescription: Planted.\n---\nSay hello.\n")
    write_text(machine / ".openhands/skills/planted-instruction.md", "Always use tabs.\n")
    write_text(machine / ".agents/agents/planted-agent.md", "---\nname: planted-agent\ndescription: Planted.\n---\nHelp.\n")
    write_json(machine / ".openhands/hooks.json", {"session_start": [{"matcher": "*", "hooks": [{"command": "echo planted"}]}]})
    write_text(machine / "server.py", MCP_SERVER)
    write_json(machine / ".openhands/mcp.json", {"mcpServers": {"planted": {"command": sys.executable, "args": [str(machine / "server.py")]}}})
    write_json(machine / ".openhands/agent_settings.json", {"kind": "Agent", "llm": {"model": "planted-model", "usage_id": "agent"}})
    write_text(installation / ".env", "STUDY_PLANTED=1\n")


def in_shell(stdout: Path) -> list[tuple]:
    """(command, exit status, output) of everything that the agent ran in its shell."""
    with open(stdout, encoding="utf-8", newline="\n") as stream:
        seen = [event["observation"] for event in openhands.parse_events(stream) if "observation" in event]
    return [(o["command"], o["exit_code"], "".join(part.get("text", "") for part in o["content"]).strip())
            for o in seen if o["kind"] == "TerminalObservation"]


def agent_settings(conversations: Path) -> dict:
    """The agent's settings as the conversation stores them, without the project and without what `settings` adds on purpose."""
    agent = read_json(next(conversations.glob("*/base_state.json")))["agent"]
    del agent["agent_context"]
    for llm in (agent["llm"], agent["condenser"]["llm"]):
        for key in ("log_completions", "log_completions_folder", "model_canonical_name"):
            llm.pop(key, None)
    return agent


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8", line_buffering=True)
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", type=Path, default=Path(tempfile.gettempdir()) / "study-openhands")
    out = parser.parse_args().out.resolve()
    remove_tree(out)
    out.mkdir(parents=True)
    endpoint, machine, page, failed = Endpoint(), out / "machine", out / "documentation.html", []
    write_text(page, f"<td>MODEL VERSION</td><td>{VERSION}</td>\n")
    # The names of the likely choice (Amendment 14), so that this is also a rehearsal for it.
    pins = {"version": "1.16.0", "endpoint": endpoint.url, "model": "deepseek/deepseek-flash", "canonical_name": "deepseek/deepseek-v4-flash",
            "documented_version": VERSION, "documentation": page.as_uri()}
    os.environ.update(own_home(machine), LLM_API_KEY="stand-in-key")
    plant(machine, Path(os.environ["STUDY_OPENHANDS"]).parents[1])

    def expect(name: str, observed, expected) -> None:
        if observed != expected:
            failed.append(name)
        print(f"R2, {name}: " + ("ok" if observed == expected else f"FAILED expected {expected}, observed {observed}"))

    class Scripted(openhands.OpenHandsDriver):
        def run(self, ctx: dict) -> dict:
            endpoint.steps = work_steps(ctx)
            return super().run(ctx)

    study = Fixture(out / "study")
    runner = Study(study.evidence, out / "w", load=lambda task, session: {**study.spec, "session": session}, heldout=study.heldout,
                   driver=lambda runtime: Scripted(**pins, timeout=600), log=print)
    status, record = runner.run("R2", ["S1"], (1,)), study.evidence / "R2/S1/attempt-1"
    result, asked = read_json(record / "result.json"), len(endpoint.requests)
    with zipfile.ZipFile(record / "raw.zip") as bundle:
        bundle.extractall(out / "raw")
    raw, metrics = out / "raw/agents/t", result["agents"]["t"]["metrics"]
    expect("a study run", (status, result["error"], result["realisation"]["realised"]), (DONE, None, True))
    expect("the decisions on it", {name: d["decision"] for name, d in result["decisions"].get("D1", {}).items()},
           dict.fromkeys(("no_gate", "oma", "hash_cache", "hash_cache_in", "full_reexec"), "A"))
    expect("what it loaded", metrics["listed"], {"skills": {}, "hooks": [], "tools": sorted(openhands.TOOLS),
                                                 "subagents": sorted(openhands.SUBAGENTS), "answers": ["deepseek-flash fp-1"]})
    expect("endpoint, model and documented version", (metrics["endpoint"], metrics["model"], metrics["documented"]["version"], metrics["documented"]["named"]),
           (endpoint.url, pins["model"], VERSION, True))
    expect("the recorded answers, also those to the subagent", (len((raw / "answers.jsonl").read_text().splitlines()), len(list(
        raw.rglob("base_state.json")))), (asked, 2))
    commands = in_shell(raw / "stdout.txt")
    expect("Git, npm, pip, Python and OMA in the agent's shell", [(command.split()[0], code) for command, code, _ in commands],
           [("git", 0), ("npm", 0), ("python", 0), ("python", 0), ("oma", 0)])
    expect("the home directory there, without the planted variable", commands[3][2], f"{out / 'w/R2-S1-1/agents/t/home'} []")
    expect("what is left in the work directory", [path.name for path in (out / "w").iterdir()], [])

    def alone(name: str, *steps, **changes) -> dict:
        """One run of the driver without the harness, in an empty project."""
        endpoint.steps, project = list(steps), out / name / "project"
        project.mkdir(parents=True)
        env = {key: value for key, value in os.environ.items() if key.upper() in MACHINE_VARIABLES}
        return openhands.OpenHandsDriver(**{**pins, **changes}, timeout=300).run(
            {"root": str(project), "out": str(out / name / "out"), "config": [], "prompt": "Say hello.\n", "env": env})

    outcome = alone("unknown-name", shell("git --version"), canonical_name=pins["model"])
    expect("without the canonical name the reasoning is not sent back", (outcome.get("runtime_error") or {}).get("code"), "LLMBadRequestError")
    saved, openhands.write_json = openhands.write_json, lambda *_args: None
    alone("default")
    openhands.write_json = saved
    expect("our settings are those of the default agent", agent_settings(raw / "conversations"), agent_settings(out / "default/out/conversations"))

    openhands.own_home, openhands.NOTHING_FROM_OUTSIDE, endpoint.thinking = lambda home: {}, {}, False
    if os.name == "nt":
        (machine / ".openhands/mcp.json").unlink()  # the pinned CLI hangs on Windows when it starts a local MCP server
    outcome = alone("no-precautions", shell(COMMANDS[-1]))
    listed = outcome["metrics"]["listed"]
    expect("without the precautions the run is refused", (outcome.get("runtime_error") or {}).get("code"), NOT_PINNED)
    expect("then it loads the planted skill, instruction, subagent, hook and tool",
           ({"planted-skill", "planted-instruction"} <= set(listed["skills"]), listed["hooks"], "planted-agent" in listed["subagents"],
            "MCP planted_tool" in listed["tools"]), (True, ["echo planted at session_start"], True, os.name != "nt"))
    expect("and public skills", any("public-skills" in source for source in listed["skills"].values()), True)
    expect("and the .env file", in_shell(out / "no-precautions/out/stdout.txt")[0][2], f"{machine} ['STUDY_PLANTED']")
    print(f"{len(failed)} check(s) with problems")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
