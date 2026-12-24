#!/usr/bin/env python3
"""R2's real CLI with a stand-in for its endpoint (DESIGN.md Amendments 14 and 15). It calls no model and needs no key.

The pinned OpenHands CLI works on the self-test's small repository as in a study run: through the study runner, the
harness and R2's driver, with the study's pins. A server in this process answers each of its requests with the next step
of a script. It refuses what the pinned model does not take, by OpenAI's documentation.

- The home directory of this "machine" holds a skill, an instruction, a subagent, a hook, an MCP server and settings,
  and a `.env` file lies above the CLI's installation. None of them may reach the run, and Git, npm, pip and Python have
  to work in the agent's shell. A run without the driver's precautions shows that the rest of the test would notice them.
- The agent looks at its diff after the last verification, as GPT-6 Luna did in the first smoke test (Amendment 16). On
  Windows OpenHands' editor has written CRLF by then. The agent must see no reason to change the file again.
- Temporary files and OpenHands' copies of the edited files go into the home directory of the run and disappear with it.
- On Windows the agent's shell is Windows PowerShell, the only PowerShell on mini-win, where it wrote its cache into the
  project. CI also has PowerShell 7, which OpenHands would prefer, so the test hides it.
- A run without one of the driver's settings for the model fails, so each of them is needed.
- Used-up credits and a refused key stop the study runner, and neither uses a replacement.

Before all that it asks the study runner whether the real study could start here, for both runtimes and with the published
seal (Amendment 25). This needs the full history of the study's repository and the network. R1 has a stand-in for its CLI.
"""
from __future__ import annotations

import argparse
import json
import os
import re
import sys
import tempfile
import threading
import time
import zipfile
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from harness.drivers import RUNTIMES, openhands  # noqa: E402
from harness.drivers.base import NOT_PINNED, own_home, own_variables  # noqa: E402
from harness.run_study import DONE, LIMIT, PROBLEM, TASK_IDS, Study, attempts, problems  # noqa: E402
from harness.selftest_cases import report  # noqa: E402
from harness.selftest_seal import STUDY_FIX, study_claim  # noqa: E402
from harness.selftest_study import Fixture, stand_in_claude  # noqa: E402
from studylib.common import MACHINE_VARIABLES, REMOVED, read_json, remove_tree, run, write_json, write_text  # noqa: E402

KEY = "stand-in-key-of-the-self-test"
MODEL = RUNTIMES["R2"]["model"].removeprefix("openai/")  # the name that the API gets
RESPONSES, CHAT = "/v1/responses", "/v1/chat/completions"
# Tried in the agent's shell, which is PowerShell on Windows and bash elsewhere.
COMMANDS = (
    "git var GIT_AUTHOR_IDENT",
    "npm install --no-audit --no-fund --no-save --prefix {scratch}/npm is-number@7.0.0",
    "python -m pip install --disable-pip-version-check --target {scratch}/pip six==1.16.0",
    "python -c \"import os, pathlib; print(pathlib.Path.home(), [k for k in os.environ if 'PLANTED' in k])\"",
)
# Where the shell puts temporary files and, on Windows, where PowerShell puts its cache and which PowerShell it is. This is the
# agent's first command, so that no other one can have created these folders.
CACHE = "[Environment]::GetFolderPath('LocalApplicationData')"
FOLDERS = 'python -c "import tempfile; print(tempfile.gettempdir())"' + (f"; {CACHE}; $PSVersionTable.PSEdition" if os.name == "nt" else "")
MCP_SERVER = """import json, sys
for line in sys.stdin:
    request = json.loads(line)
    if "id" in request:
        result = {"initialize": {"protocolVersion": request.get("params", {}).get("protocolVersion"), "capabilities": {"tools": {}},
                                 "serverInfo": {"name": "planted", "version": "1"}},
                  "tools/list": {"tools": [{"name": "planted_tool", "description": "Planted.", "inputSchema": {"type": "object"}}]}}
        print(json.dumps({"jsonrpc": "2.0", "id": request["id"], "result": result.get(request["method"], {})}), flush=True)
"""


def api_error(status: int, message: str, code: str | None = None, kind: str = "invalid_request_error") -> tuple[int, dict]:
    return status, {"error": {"message": message, "type": kind, "param": None, "code": code}}


def unknown_key(key: str) -> tuple[int, dict]:
    """What OpenAI answered to an invented key on 2026-12-24. It quotes the first eight and the last four characters."""
    status, answer = api_error(401, f"Incorrect API key provided: {key[:8]}{'*' * (len(key) - 12)}{key[-4:]}. You can find your API key "
                                    "at https://platform.openai.com/account/api-keys.", "invalid_api_key")
    return status, {**answer, "status": status}


# OpenAI's guide to error codes: the code says what is wrong, and the type can still be the broader `insufficient_quota`.
NO_CREDIT = api_error(429, "The balance for this request is depleted.", "credit_balance_exhausted", "insufficient_quota")


def not_taken(path: str, request: dict) -> str | None:
    """Why GPT-6 Luna does not take this request, by OpenAI's documentation (read on 2026-12-24, Amendment 15), or None."""
    effort = request.get("reasoning_effort") if path == CHAT else (request.get("reasoning") or {}).get("effort")
    if effort != "none":  # the model reasons, also if the request says nothing about it
        if path == CHAT and request.get("tools"):
            return "Chat Completions supports function calling only with `reasoning_effort` set to `none`."
        for name in ("temperature", "top_p", "top_logprobs"):
            if request.get(name) is not None:
                return f"Unsupported parameter: '{name}' is not supported with this model."
    returned = {item["id"] for item in request.get("input") or [] if item.get("type") == "reasoning" and item.get("encrypted_content")}
    for item in request.get("input") or []:
        if item.get("type") == "function_call" and (needed := f"rs_{item['call_id'].split('_')[1]}") not in returned:
            return f"Item '{item['id']}' of type 'function_call' was provided without its required 'reasoning' item: '{needed}'."
    return None


class Endpoint:
    """Stands in for OpenAI's API. It plays `steps`, a list of (tool, arguments), and then ends the conversation.

    A step can also be a function. It gets the output of the last tool and returns such a pair, or None for no step.
    `requests` has the path and the body of every request for an answer. Without `strict` the model takes every request,
    as many others do. `refusal` is the answer to every request in its place, for example the error for used-up credits.
    """

    def __init__(self):
        self.steps, self.requests, self.strict, self.refusal = [], [], True, None
        endpoint = self

        class Handler(BaseHTTPRequestHandler):
            def do_GET(self):
                found = 200, {"id": MODEL, "object": "model", "created": int(time.time()), "owned_by": "system"}
                missing = api_error(404, "The model does not exist or you do not have access to it.", "model_not_found")
                self.reply(self.wrong_key() or (found if self.path == f"/v1/models/{MODEL}" else missing))

            def do_POST(self):
                request = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
                endpoint.requests.append((self.path, request))
                self.reply(endpoint.refusal or self.wrong_key() or endpoint.answer(self.path, request))

            def wrong_key(self) -> tuple[int, dict] | None:
                key = (self.headers["Authorization"] or "").removeprefix("Bearer ")
                return None if key == KEY else unknown_key(key)

            def reply(self, answer: tuple[int, dict]):
                data = json.dumps(answer[1]).encode()
                self.send_response(answer[0])
                self.send_header("Content-Type", "application/json")
                self.send_header("Content-Length", str(len(data)))
                self.end_headers()
                self.wfile.write(data)

            def log_message(self, *_args):
                pass

        server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        self.url = f"http://127.0.0.1:{server.server_port}/v1"

    def step(self, request: dict) -> tuple:
        while self.steps:
            step = self.steps.pop(0)
            if callable(step):
                step = step([item["output"] for item in request["input"] if item.get("type") == "function_call_output"][-1])
            if step:
                return step
        return "finish", {"message": "Done."}

    def answer(self, path: str, request: dict) -> tuple[int, dict]:
        refused = not_taken(path, request) if self.strict else None
        if refused or request["model"] != MODEL:
            return api_error(400, refused or f"unknown model {request['model']}")
        number, about = len(self.requests), {"model": request["model"]}
        if path == CHAT:
            message = {"role": "assistant", "content": "The agent took some steps."}  # to the condenser, which sends no tools
            if request.get("tools"):
                name, arguments = self.step(request)
                call = {"id": f"call_{number}", "type": "function", "function": {"name": name, "arguments": json.dumps(arguments)}}
                message = {"role": "assistant", "content": None, "tool_calls": [call]}
            return 200, {**about, "id": f"chatcmpl-{number}", "object": "chat.completion", "created": int(time.time()),
                         "usage": {"prompt_tokens": 100, "completion_tokens": 10, "total_tokens": 110},
                         "choices": [{"index": 0, "finish_reason": "tool_calls" if request.get("tools") else "stop", "message": message}]}
        # Unless the request forbids it, a model can call more than one tool at once.
        steps = [self.step(request), *([] if request.get("parallel_tool_calls") is False else [("think", {"thought": "At the same time."})])]
        calls = [{"type": "function_call", "id": f"fc_{number}_{index}", "call_id": f"call_{number}_{index}", "status": "completed",
                  "name": name, "arguments": json.dumps(arguments)} for index, (name, arguments) in enumerate(steps)]
        return 200, {**about, "id": f"resp_{number}", "object": "response", "created_at": int(time.time()), "status": "completed",
                     "reasoning": {"effort": request["reasoning"]["effort"], "summary": None},
                     "output": [{"type": "reasoning", "id": f"rs_{number}", "summary": [], "encrypted_content": f"sealed {number}"}, *calls],
                     "usage": {"input_tokens": 100, "input_tokens_details": {"cached_tokens": 0}, "output_tokens": 10,
                               "output_tokens_details": {"reasoning_tokens": 5}, "total_tokens": 110}}

    def asked(self) -> set[tuple]:
        """(API, effort level, with tools) of the requests so far."""
        return {(path, request.get("reasoning_effort") or (request.get("reasoning") or {}).get("effort"), bool(request.get("tools")))
                for path, request in self.requests}

    def fields(self, api: str) -> list[str]:
        """The names of everything that the requests to one API had in them."""
        return sorted({name for path, request in self.requests if path == api for name in request})


def shell(command: str) -> tuple:
    return "terminal", {"command": command, "timeout": 300, "security_risk": "LOW"}


def edit(command: str, path, **arguments) -> tuple:
    return "file_editor", {"command": command, "path": str(path), "security_risk": "LOW", **arguments}


def after_the_diff(output: str) -> tuple | None:
    """If Git shows the one changed line as more than one, the agent gives the file LF endings again."""
    changed = re.search(r"(\d+)\s+(\d+)\s+lib/limit\.js", output)
    if changed and changed.groups() == ("1", "1"):
        return None
    return shell("python -c \"import pathlib; file = pathlib.Path('lib/limit.js'); file.write_bytes(file.read_bytes().replace(b'\\r\\n', b'\\n'))\"")


def work_steps(ctx: dict) -> list:
    """What an agent does in a study run, after it has tried the tools and a subagent, which ends at once."""
    root, scratch = Path(ctx["root"]), Path(ctx["out"]).parents[1].as_posix()
    return [*(shell(command.replace("{scratch}", scratch)) for command in (FOLDERS, *COMMANDS)),
            ("task", {"prompt": "Say hello.", "subagent_type": "general-purpose", "security_risk": "LOW"}), ("finish", {"message": "Hello."}),
            edit("str_replace", root / STUDY_FIX["replace"], old_str=STUDY_FIX["find"], new_str=STUDY_FIX["with"]),
            shell(f"oma agent verify {ctx['run_id']} --required --project-root {root}"),
            shell("git --no-pager diff --numstat -- lib/limit.js"), after_the_diff,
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
    """The agent's settings as the conversation stores them, without the project: its LLM, the condenser's LLM, and the rest."""
    agent = read_json(next(conversations.glob("*/base_state.json")))["agent"]
    del agent["agent_context"]
    return {"llm": agent.pop("llm"), "condenser's llm": agent["condenser"].pop("llm"), "rest": agent}


def changed(ours: dict, default: dict) -> dict:
    """Every setting that is not the default one, with our value."""
    return {part: {name: ours[part].get(name) for name in ours[part].keys() | default[part].keys()
                   if ours[part].get(name) != default[part].get(name)} for part in ours}


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8", line_buffering=True)
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", type=Path, default=Path(tempfile.gettempdir()) / "study-openhands")
    out = parser.parse_args().out.resolve()
    remove_tree(out)
    out.mkdir(parents=True)
    endpoint, machine, page, failed, said = Endpoint(), out / "machine", out / "documentation.md", [], []
    pins = {**{name: value for name, value in RUNTIMES["R2"].items() if name != "driver"}, "endpoint": endpoint.url, "documentation": page.as_uri()}
    write_text(page, f"# GPT-6 Luna\n\n{pins['documented_version']}\n")
    with mock.patch.dict(RUNTIMES["R2"], endpoint=pins["endpoint"], documentation=pins["documentation"]), \
            mock.patch.dict(os.environ, LLM_API_KEY=KEY, STUDY_CLAUDE=str(stand_in_claude(out / "claude"))):
        stands_against = problems(list(RUNTIMES), out / "ready", TASK_IDS)
    os.environ.update(own_home(machine), LLM_API_KEY=KEY)  # it also has the folder for temporary files, machine/tmp
    os.environ["PATH"] = os.pathsep.join(folder for folder in os.environ["PATH"].split(os.pathsep) if not Path(folder, "pwsh.exe").exists())
    # GitHub's image has a prepared cache for Windows PowerShell, which this variable names. A run does not get the variable.
    # Without it this shell needs about 20 seconds to start there, and OpenHands gives it five (Amendment 16).
    prepared = own_variables("PSModuleAnalysisCachePath")
    openhands.NOTHING_FROM_OUTSIDE = {**openhands.NOTHING_FROM_OUTSIDE, **prepared}
    plant(machine, Path(os.environ["STUDY_OPENHANDS"]).parents[1])

    def expect(name: str, observed, expected) -> None:
        if observed != expected:
            failed.append(name)
        print(f"R2, {name}: " + ("ok" if observed == expected else f"FAILED expected {expected}, observed {observed}"))

    def log(line: str) -> None:
        said.append(line)
        print(line)

    class Scripted(openhands.OpenHandsDriver):
        def run(self, ctx: dict) -> dict:
            endpoint.steps = work_steps(ctx)
            return super().run(ctx)

    expect(f"and R1 with a stand-in for its CLI: the study could start, and the held-out files of {len(TASK_IDS)} tasks are there",
           stands_against, [])
    study = Fixture(out / "study")
    runner = Study(study.evidence, out / "w", load=lambda task, session: {**study.spec, "session": session}, heldout=study.heldout,
                   driver=lambda runtime: Scripted(**pins, timeout=600), log=log)
    series = study.evidence / "R2/S1"
    status, record = runner.run("R2", ["S1"], (1,)), series / "attempt-1"
    result, asked = read_json(record / "result.json"), len(endpoint.requests)
    with zipfile.ZipFile(record / "raw.zip") as bundle:
        bundle.extractall(out / "raw")
    raw, metrics = out / "raw/agents/t", result["agents"]["t"]["metrics"]
    expect("a study run", (status, result["error"], result["realisation"]["realised"]), (DONE, None, True))
    expect("the decisions on it", {name: d["decision"] for name, d in result["decisions"].get("D1", {}).items()},
           dict.fromkeys(("no_gate", "oma", "hash_cache", "hash_cache_in", "full_reexec"), "A"))
    expect("what it loaded, the model and the effort level of the answers", metrics["listed"], {
        "skills": {}, "hooks": [], "tools": sorted(openhands.TOOLS), "subagents": sorted(openhands.SUBAGENTS), "answers": [MODEL],
        "effort levels": [pins["effort"]]})
    expect("endpoint, model, effort level and documented version",
           (metrics["endpoint"], metrics["model"], metrics["effort"], metrics["documented"]["version"], metrics["documented"]["named"]),
           (endpoint.url, pins["model"], pins["effort"], pins["documented_version"], True))
    expect("the recorded answers, also those to the subagent", (len((raw / "answers.jsonl").read_text().splitlines()), len(list(
        raw.rglob("base_state.json")))), (asked, 2))
    expect("the tokens of all its requests, also those of the subagent", (metrics["prompt_tokens"], metrics["completion_tokens"]),
           (100 * asked, 10 * asked))
    expect("API, effort level and tools of its requests", endpoint.asked(), {(RESPONSES, "medium", True)})
    expect("the fields of its requests", endpoint.fields(RESPONSES), [
        "include", "input", "instructions", "max_output_tokens", "model", "parallel_tool_calls", "prompt_cache_key", "reasoning", "store",
        "temperature", "tool_choice", "tools"])
    commands = in_shell(raw / "stdout.txt")
    expect("Git, npm, pip, Python and OMA in the agent's shell, and no repair of the line endings",
           [(command.split()[0], code) for command, code, _ in commands],
           [("python", 0), ("git", 0), ("npm", 0), ("python", 0), ("python", 0), ("oma", 0), ("git", 0)])
    home, patch = out / "w/R2-S1-1/agents/t/home", (out / "raw/final.patch").read_bytes()
    expect("the home directory there, without the planted variable", commands[4][2], f"{home} []")
    expect("the folders for temporary files and for PowerShell's cache there, and that it is Windows PowerShell",
           [line.strip() for line in commands[0][2].splitlines()],
           [str(home / "tmp"), *([str(home / "AppData/Local"), "Desktop"] if os.name == "nt" else [])])
    if os.name == "nt":
        (out / "bare").mkdir()
        answer = run(["powershell.exe", "-NoProfile", "-Command", CACHE], out, env={**os.environ, "USERPROFILE": str(out / "bare")})
        expect("in an empty home it finds no folder for its cache, so it takes the project",
               (answer["exit"], answer["stdout"].strip(), answer["stderr"].strip()), (0, "", ""))
    expect("copies of the project's files in the temp folder of the machine",
           [str(path) for path in (machine / "tmp").rglob("*") if path.is_file() and b"count <" in path.read_bytes()], [])
    expect("the files in the archived patch", re.findall(rb"(?m)^diff --git a/(\S+)", patch), [b"lib/limit.js"])
    expect("CRLF in the archived patch, as the editor wrote it", b"\r\n" in patch, os.name == "nt")
    expect("what is left in the work directory", [path.name for path in (out / "w").iterdir()], [])

    def refused(refusal: tuple | None, key: str = KEY) -> tuple:
        """The runner starts repetition 2 while the API refuses. Returns its exit status, the requests, and the attempts that it made."""
        chosen, before = openhands.settings, len(attempts(series))

        def without_waits(*args) -> dict:  # after a 429 the SDK asks five times, with two minutes of waits in all
            agent = chosen(*args)
            agent["llm"].update(retry_multiplier=0, retry_min_wait=0, retry_max_wait=0)
            return agent

        endpoint.refusal, endpoint.requests, os.environ["LLM_API_KEY"], openhands.settings = refusal, [], key, without_waits
        status = runner.run("R2", ["S1"], (2,))
        endpoint.refusal, os.environ["LLM_API_KEY"], openhands.settings = None, KEY, chosen
        return status, len(endpoint.requests), [
            (a["result"]["realisation"].get("limit_stopped"), (a["result"]["limit"] or {}).get("signal")) for a in attempts(series)[before:]]

    expect("used-up credits stop the runner", refused(NO_CREDIT), (LIMIT, 5, [(True, "ConversationErrorEvent with code LLMRateLimitError")]))
    expect("a wrong key starts no attempt", refused(None, "another-key-of-the-self-test"), (PROBLEM, 0, []))
    expect("and is named without a part of it", said[-1], "stopped, no attempt was started: "
           f"{endpoint.url}/models/{MODEL} refuses the key or the model: HTTP 401, invalid_api_key")
    expect("a key that is refused during a run stops the runner", refused(unknown_key(KEY)),
           (LIMIT, 1, [(True, "ConversationErrorEvent with code AuthenticationError")]))
    expect("the attempts that count", [a["attempt"] for a in attempts(series) if not a["result"]["realisation"].get("limit_stopped")], [1])
    with zipfile.ZipFile(series / "attempt-3/raw.zip") as bundle:
        told = {name: bundle.read(name) for name in bundle.namelist()}
    told = {**told, "result.json": (series / "attempt-3/result.json").read_bytes(), "log": "\n".join(said).encode()}
    expect("the refused key as OpenAI quotes it is in no record", [name for name, data in told.items() if f"{KEY[:8]}*".encode() in data], [])
    expect("but the refusal is", f"Incorrect API key provided: {REMOVED}".encode() in told["result.json"], True)

    def alone(name: str, *steps, **changes) -> dict:
        """One run of the driver without the harness, in an empty project."""
        endpoint.steps, endpoint.requests, project = list(steps), [], out / name / "project"
        project.mkdir(parents=True)
        env = {key: value for key, value in os.environ.items() if key.upper() in MACHINE_VARIABLES}
        outcome = openhands.OpenHandsDriver(**{**pins, **changes}, timeout=300).run(
            {"root": str(project), "out": str(out / name / "out"), "config": [], "prompt": "Say hello.\n", "env": env})
        return {"runtime_error": None, **outcome}

    def why(outcome: dict, text: str) -> tuple:
        """The code of the error that ended a run, and whether the API said `text`."""
        error = outcome["runtime_error"] or {"code": None, "detail": ""}
        return error["code"], text in error["detail"]

    outcome = alone("unknown-name", shell("git --version"), canonical_name=pins["model"])
    expect("without the canonical name it uses the API on which the model takes no tools",
           (*why(outcome, "supports function calling only"), endpoint.asked()), ("LLMBadRequestError", True, {(CHAT, None, True)}))
    ours = openhands.WITH_TOOLS
    for field, text in (("temperature", "Unsupported parameter: 'temperature'"), ("parallel_tool_calls", "without its required 'reasoning' item")):
        openhands.WITH_TOOLS = {name: value for name, value in ours.items() if name != field}
        expect(f"without our value for {field} the model refuses", why(alone(f"without-{field}", shell("git --version")), text),
               ("LLMBadRequestError", True))
    openhands.WITH_TOOLS = ours
    # Each step is two events, and the condenser sums up a conversation of more than 80.
    outcome = alone("long", *(("think", {"thought": f"Step {number}."}) for number in range(45)))
    expect("a long run", (outcome["runtime_error"], outcome["metrics"]["listed"]["answers"], outcome["metrics"]["listed"]["effort levels"]),
           (None, [MODEL], [pins["effort"]]))
    expect("API, effort level and tools of its requests, also those of the condenser", endpoint.asked(),
           {(RESPONSES, "medium", True), (CHAT, "medium", False)})
    expect("the fields of the condenser's requests", endpoint.fields(CHAT),
           ["max_completion_tokens", "messages", "model", "reasoning_effort"])

    endpoint.strict = False  # from here on OpenHands runs without the driver's settings for the model
    saved, openhands.write_json = openhands.write_json, lambda *_args: None
    alone("default")
    openhands.write_json = saved
    # OpenHands takes both limits from litellm's entry for the canonical name. GPT-6 Luna has the same context window and output limit.
    own = {"model_canonical_name": pins["canonical_name"], "max_input_tokens": 1_050_000, "max_output_tokens": 128_000,
           "reasoning_effort": pins["effort"], "log_completions": True, "log_completions_folder": str(out / "w/R2-S1-1/agents/t/answers")}
    expect("our settings are those of the default agent, but for these",
           changed(agent_settings(raw / "conversations"), agent_settings(out / "default/out/conversations")),
           {"llm": {**own, "litellm_extra_body": ours}, "condenser's llm": {**own, "litellm_extra_body": {"reasoning_effort": pins["effort"]}},
            "rest": {}})

    openhands.own_home, openhands.NOTHING_FROM_OUTSIDE = lambda home: {}, prepared
    if os.name == "nt":
        (machine / ".openhands/mcp.json").unlink()  # the pinned CLI hangs on Windows when it starts a local MCP server
    outcome = alone("no-precautions", shell(COMMANDS[-1]))
    listed = outcome["metrics"]["listed"]
    expect("without the precautions the run is refused", (outcome["runtime_error"] or {}).get("code"), NOT_PINNED)
    expect("then it loads the planted skill, instruction, subagent, hook and tool",
           ({"planted-skill", "planted-instruction"} <= set(listed["skills"]), listed["hooks"], "planted-agent" in listed["subagents"],
            "MCP planted_tool" in listed["tools"]), (True, ["echo planted at session_start"], True, os.name != "nt"))
    expect("and public skills", any("public-skills" in source for source in listed["skills"].values()), True)
    expect("and the .env file", in_shell(out / "no-precautions/out/stdout.txt")[0][2], f"{machine} ['STUDY_PLANTED']")
    print(f"{len(failed)} check(s) with problems")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
