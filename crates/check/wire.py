"""How `oma-code` is asked and how its answer is read. The only file that knows the form of both.

The form is that of `crates/oma-code-core` (question.rs, reply.rs, tests/json): `oma-code ask` reads one question as JSON from stdin, in the folder of the
project, and writes one reply to stdout. Exit code 0 says that there is a reply, whatever its status.

    {"operation": "references", "path": "src/cart.ts", "name": "Cart/total"}              and "line", when several in the file have this name
    {"operation": "definition", "path": "src/checkout.ts", "line": 4, "column": 15}
    {"operation": "definitions", "places": [{"path", "line", "column"}, ...]}             a list for each place, in the same order
    {"operation": "symbols", "path": "src/cart.ts"}
    {"operation": "diagnostics", "paths": ["src/checkout.ts"]}

    {"status": "complete", "result": [...]}
    {"status": "incomplete", "partial": [...], "open": [{"path", "line", "column", "why", "message"}], "omitted": 0}
    {"status": "refused", "reason": "noSymbol", "message": "...", "places": [...]}

A complete or incomplete reply about diagnostics can name files in `excluded` that the settings of the project leave out: nobody looked at them.

Every item has `path`, `line` and `column`: relative to the root with `/`, counted from 1, a column is one character. Only a declaration outside of the project
has an absolute path. A symbol has `name` with everything that encloses it (`Cart/total`), a diagnostic has `severity` and `message`. `text`, where there is one,
is the line of the item.
"""
import dataclasses
import json
import re
import subprocess
import time


@dataclasses.dataclass
class Item:
    path: str
    line: int
    column: int = None
    name: str = ""
    text: str = None


@dataclasses.dataclass
class Answer:
    status: str  # ok, refused, form
    items: list = dataclasses.field(default_factory=list)
    open: list = dataclasses.field(default_factory=list)  # places the answer calls undecided, as they came
    why: str = ""
    ms: int = 0


class Form(ValueError):
    """The answer is not in the form above."""


def place(question, tree):
    """Where the name of a definition question stands."""
    text = tree.text(question["path"]).split("\n")[question["line"] - 1]
    return {"path": question["path"], "line": question["line"], "column": text.index(question["use"]) + question["use"].index(question["ident"]) + 1}


def form(question, tree):
    """A question of the check as `oma-code` wants it."""
    kind, path = question["kind"], question["path"]
    if kind == "references":
        return {"operation": "references", "path": path, "name": question["name"], **({"line": question["line"]} if question.get("line") else {})}
    if kind == "definition":
        return {"operation": "definition", **place(question, tree)}
    if kind == "outline":
        return {"operation": "symbols", "path": path}
    return {"operation": "diagnostics", "paths": [path]}


def outside(path):
    return path.startswith("/") or re.match(r"[A-Za-z]:", path) is not None


def item(value, name=""):
    path, line, column = value["path"], value["line"], value["column"]
    if "\\" in path or outside(path) or path.startswith(("../", "./")):
        raise Form(f"the path {path!r} is not relative to the root with `/`")
    for number in (line, column):
        if type(number) is not int or number < 1:
            raise Form(f"line {line!r} and column {column!r} do not count from 1")
    return Item(path, line, column, name, value.get("text"))


def declarations(found):
    return [Item(one["path"], 0) if outside(one["path"]) else item(one) for one in found]


def taken_apart(data):
    """(found, open places) of a reply that is no refusal"""
    status = data["status"]
    if status not in ("complete", "incomplete"):
        raise Form(f"the status {status!r}")
    unseen = [{"path": path, "why": "excluded", "message": "the settings of the project leave this file out"} for path in data.get("excluded", ())]
    if status == "complete":
        return data["result"], unseen
    left = list(data["open"]) + ([{"path": "", "why": "omitted", "message": f"{data['omitted']} left out"}] if data["omitted"] else [])
    if not left:
        raise Form("incomplete, but nothing is open or left out")
    for one in left:
        one["path"], one["why"], one["message"]  # an open place without one of these cannot be read
    return data["partial"], left + unseen


def read(kind, data):
    if data["status"] == "refused":
        return Answer("refused", why=f"{data['reason']}: {data['message']}")
    found, left = taken_apart(data)
    if kind == "outline":
        items = [item(one, one["name"]) for one in found]
    elif kind == "diagnostics":
        items = [item(one, one["message"]) for one in found if one["severity"] == "error"]
    elif kind == "definition":
        items = declarations(found)
    else:
        items = [item(one) for one in found]
    return Answer("ok", items, left)


def read_many(places, data):
    """An answer for each place of a `definitions` question. What is open belongs to the place that it names."""
    if data["status"] == "refused":
        return [Answer("refused", why=f"{data['reason']}: {data['message']}") for _ in places]
    found, left = taken_apart(data)
    if len(found) != len(places):
        raise Form(f"{len(found)} lists for {len(places)} places")
    return [Answer("ok", declarations(items), [one for one in left if (one["path"], one.get("line") or asked["line"]) == (asked["path"], asked["line"])])
            for asked, items in zip(places, found)]


def reply(binary, question, root, limit, reader, failed):
    """What `reader` makes of the reply. A crash, a limit and unreadable output are results as well, not the end of the run: `failed` makes an answer of them."""
    begin = time.monotonic()
    try:
        done = subprocess.run([*binary, "ask"], input=json.dumps(question).encode(), capture_output=True, timeout=limit, cwd=root)
        try:
            if done.returncode:
                raise Form("no reply")
            answer = reader(json.loads(done.stdout.decode("utf-8")))
        except (ValueError, KeyError, TypeError, AttributeError) as error:
            answer = failed("form", f"exit {done.returncode}, {type(error).__name__}: {error}; stdout {done.stdout[:120]!r}; stderr {done.stderr[-300:]!r}")
    except subprocess.TimeoutExpired:
        answer = failed("refused", f"no answer after {limit:g} s")
    return answer, round((time.monotonic() - begin) * 1000)


def ask(binary, question, tree, limit):
    answer, answer_ms = reply(binary, form(question, tree), tree.root, limit, lambda data: read(question["kind"], data), lambda status, why: Answer(status, why=why))
    answer.ms = answer_ms
    return answer


def ask_many(binary, questions, tree, limit):
    """Many definition questions in one: their answers in the same order, each with its share of the time."""
    places = [place(question, tree) for question in questions]
    answers, ms = reply(binary, {"operation": "definitions", "places": places}, tree.root, limit, lambda data: read_many(places, data),
                        lambda status, why: [Answer(status, why=why) for _ in places])
    for answer in answers:
        answer.ms = round(ms / len(places))
    return answers
