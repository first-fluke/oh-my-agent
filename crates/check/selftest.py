"""Does the check itself work on this computer? No binary is needed.

Every question gets answers in the form of `oma-code` whose grade is known: the truth, the truth with everything neutral, one line too few with and without a
word about it, one line too many. The changes on disk are done as in a real run, so this also shows that the repositories are the ones the questions were
written for: every line and column is looked up in the text. A small program stands in for the binary, links are mended as after a cache, the examples of
oma-code-core are read, and the rules of expected.json and of what a change needs are tried.
"""
import collections
import json
import os
import pathlib
import sys
import tempfile

import changed
import expected
import grade
import trees
import wire

PROGRAM = """
import json, sys
question = json.load(sys.stdin)
if sys.argv[1:] != ["ask"]: sys.exit(2)
what = question.get("name") or question["operation"]
if what == "crash": sys.exit(3)
if what == "words": print("no JSON"); sys.exit(0)
if what == "definitions":
    asked = question["places"]
    print(json.dumps({"status": "incomplete", "partial": [[{**place, "text": None}] if n else [] for n, place in enumerate(asked)], "omitted": 0,
                      "open": [{**asked[0], "why": "missing", "message": "é is not installed"}]}))
else: print(json.dumps({"status": "refused", "reason": "noSymbol", "message": "no \\u00e9 in " + question["path"]}))
"""


def complete(items):
    return {"status": "complete", "result": items}


def incomplete(items, path):
    left = [{"path": path, "line": 1, "column": 1, "why": "untyped", "message": "the type is not known"}]
    return {"status": "incomplete", "partial": items, "open": left, "omitted": 0}


def item(path, line, **more):
    return {"path": path, "line": line, "column": 1, **more}


def use(tree, question, path, line):
    """A use with the column of the name, if the name stands in the line."""
    text, word = tree.text(path).split("\n")[line - 1].rstrip("\r"), question["name"].split("/")[-1].strip("\"'")
    return {"path": path, "line": line, "column": max(text.find(word), len(text) - len(text.lstrip())) + 1, "kind": "use", "text": text}


def free_line(question):
    """A line that no list of the question names."""
    taken = {(place[0], place[1]) for place in [*question["must"], *question["may"]]}
    return next(line for line in range(1, 100000) if (question["path"], line) not in taken)


def cases(question, tree):
    """(what is wrong with the answer, the answer, the grade it deserves)"""
    kind, path = question["kind"], question["path"]
    if kind == "references":
        must, may = ([use(tree, question, *place[:2]) for place in question[part]] for part in ("must", "may"))
        yield "the truth", complete(must), "right"
        yield "everything neutral", complete(must + may), "right"
        yield "a line too many", complete([*must, item(path, free_line(question))]), "wrong"
        if must:
            yield "a line too few", complete(must[1:]), "silent"
            yield "a line too few, and says so", incomplete(must[1:], path), "open"
            yield "the text of another line", complete([{**must[0], "text": must[0]["text"] + " "}, *must[1:]]), "form"
        yield "with a backslash", complete([*must, item(path.replace("/", "\\") + "\\x.ts", 1)]), "form"
    elif kind == "definition":
        place = question["any"][0]
        yield "the truth", complete([item(*place[:2])]), "right"
        yield "nothing", complete([]), "silent"
        yield "nothing, and says so", incomplete([], path), "open"
        yield "the wrong place", complete([item(path, question["line"] if [path, question["line"]] not in question["any"] else 1)]), "wrong"
    elif kind == "outline":
        found = [item(path, places[0][1], name=name) for name, places in question["must"].items()]
        yield "the truth", complete(found), "right"
        if found:
            yield "a name too few", complete(found[1:]), "silent"
        yield "a name that the file does not have", complete([*found, item(path, 1, name="notInThisFile_")]), "wrong"
    else:
        found = [item(path, line, severity="error", message="x") for line in question["must"]]
        yield "the truth", complete(found), "right"
        yield "a warning is no error", complete([*found, item(path, 1, severity="warning", message="x")]), "right"
        if found:
            yield "clean", complete([]), "wrong"
            yield "not looked at, and says so", {**complete([]), "excluded": [path]}, "open"
        else:
            yield "an error too many", complete([item(path, 1, severity="error", message="x")]), "wrong"
    yield "refused", {"status": "refused", "reason": "noSymbol", "message": "x"}, "refused"


def read(question, data):
    try:
        return wire.read(question["kind"], data)
    except wire.Form as error:
        return wire.Answer("form", why=str(error))


def program(base):
    """The way to a program and back"""
    bad = []
    with tempfile.TemporaryDirectory() as folder:
        file = pathlib.Path(folder) / "program.py"
        file.write_text(PROGRAM, encoding="utf-8")

        class Tree:
            root = base

            def text(self, _):
                return "let a = b;\nlet b = a;"

        def ask(name):
            return wire.ask([sys.executable, str(file)], {"kind": "references", "path": "é.ts", "name": name}, Tree(), 60)
        for name, status, why in (("a", "refused", "noSymbol: no é in é.ts"), ("crash", "form", "exit 3"), ("words", "form", "no JSON")):
            answer = ask(name)
            if answer.status != status or why not in answer.why:
                bad.append(f"the program, {name}: {answer}")
        places = [{"kind": "definition", "path": "a.ts", "line": line, "use": "= " + ident, "ident": ident} for line, ident in ((1, "b"), (2, "a"))]
        first, second = wire.ask_many([sys.executable, str(file)], places, Tree(), 60)
        if first.items or len(first.open) != 1 or second.open or [(i.path, i.line, i.column) for i in second.items] != [("a.ts", 2, 9)]:
            bad.append(f"the program, many definitions: {first} {second}")
    return bad


def links():
    """A repository out of an archive, which made the links before the folders"""
    with tempfile.TemporaryDirectory() as folder:
        root = pathlib.Path(folder)
        try:
            os.symlink("second", root / "first")
            os.symlink(os.path.join("store", "package"), root / "second")
        except OSError:
            return []  # Windows without the right to make links
        os.symlink("nowhere", root / "lost")
        (root / "store" / "package").mkdir(parents=True)
        (root / "store" / "package" / "index.d.ts").write_text("export {};", encoding="utf-8")
        trees.mend(root)
        found = {"first": (root / "first" / "index.d.ts").is_file(), "second": (root / "second" / "index.d.ts").is_file(), "lost": (root / "lost").is_symlink()}
        counted, again = trees.contents(root), trees.mend(root)
    if found != {"first": True, "second": True, "lost": True} or counted != {"files": 1, "links": 3} or again:
        return [f"the links out of an archive: {found}, {counted}, {again} mended once more"]
    return []


def examples():
    """The examples that hold `oma-code` to its form: does this check ask like them, and can it read their replies?"""
    bad = []
    for file in sorted((pathlib.Path(__file__).resolve().parents[1] / "oma-code-core" / "tests" / "json").glob("*.json")):
        example = json.loads(file.read_text(encoding="utf-8"))
        asked, data = example["question"], example["reply"]
        kind = {"symbols": "outline"}.get(asked["operation"], asked["operation"])
        try:
            if kind == "definitions":
                answers = wire.read_many(asked["places"], data)
                fine = [bool(answer.items) or bool(answer.open) for answer in answers] == [True] * len(asked["places"])
            elif kind in grade.KINDS:
                answer = wire.read(kind, data)
                whole = data["status"] == "complete" and "excluded" not in data
                fine = answer.status == ("refused" if data["status"] == "refused" else "ok") and (whole and not answer.open or not whole and bool(answer.open or answer.why))
                if fine and kind == "references" and "column" not in asked:
                    fine = wire.form({"kind": kind, **asked}, None) == asked
            else:
                continue  # search, files, body and status are not asked here
        except (wire.Form, KeyError, TypeError) as error:
            fine, answer = False, repr(error)
        if not fine:
            bad.append(f"the example {file.name} is read as {answer}")
    return bad


def rules():
    """expected.json: what fails, what goes, what may be added"""
    rows = [{"id": one, "repo": "r", "grade": mark} for one, mark in (("ts-a", "right"), ("ts-b", "open"), ("py-a", "wrong"), ("py-b", "right"), ("dart-a", "refused"))]
    every, group = [row["id"] for row in rows], {"ts-*": "any", "py-*": "any", "dart-*": "any"}
    failed = lambda wanted: [line.split(" ")[0] for lines in expected.compare(rows, wanted).values() for line in lines]  # noqa: E731
    grown = lambda new, ids=every: [line.split(":")[0] for lines in expected.grown(group, every, new, ids).values() for line in lines]  # noqa: E731
    tests = {
        "groups accept everything": (failed(group), []),
        "without a group the rest fails": (failed({}), ["dart-a", "py-a", "ts-b"]),
        "a line for what is right has to go": (failed({**group, "py-b": "open"}), ["py-b"]),
        "a line for something worse": (failed({"py-*": "any", "ts-b": "refused", "dart-a": "open"}), ["dart-a", "ts-b"]),
        "a finished group goes, one with a wrong answer or without a right one stays": (expected.update(rows, group, every), {"py-*": "any", "dart-*": "any", "ts-b": "open"}),
        "lines out of a group are no growth": (grown({"ts-b": "open", "py-*": "any"}), []),
        "a new question may be open": (grown({"ts-new": "open"}, [*every, "ts-new"]), []),
        "a line without a question": (grown({"ts-x": "open"}), ["ts-x"]),
        "a line for an old question that was right": ([line.split(":")[0] for line in expected.grown({"ts-b": "open"}, every, {"ts-b": "refused", "ts-a": "open"}, every)["expected.json may only get shorter"]], ["ts-a", "ts-b"]),
    }
    return [f"expected.json, {name}: {found} instead of {wanted}" for name, (found, wanted) in tests.items() if found != wanted]


def needs():
    """What a change needs: one language, or all"""
    python, dart = "crates/oma-code-python/src/ty.rs", "crates/oma-code-dart/Cargo.toml"
    tests = {
        "one crate": ([python, "crates/oma-code-python/src/ty/tests.rs"], ["py"]),
        "both crates of one language": ([python, "crates/oma-code-ty/Cargo.toml"], ["py"]),
        "two crates": ([dart, python], ["py", "dart"]),
        "a text for people, and something outside": ([python, "crates/README.md", "apps/cli/cli.ts"], ["py"]),
        "what all of them share": ([python, "crates/Cargo.lock"], ["ts", "py", "dart"]),
        "the questions": (["crates/check/expected.json"], ["ts", "py", "dart"]),
        "one crate, and the measure of what breaks elsewhere": ([python, "crates/check/elsewhere.json", "crates/check/elsewhere_test.py"], ["py"]),
        "the workflow": ([dart, changed.WORKFLOW], ["ts", "py", "dart"]),
        "nobody knows": ([], ["ts", "py", "dart"]),
    }
    return [f"what a change needs, {name}: {changed.languages(files)} instead of {wanted}" for name, (files, wanted) in tests.items() if changed.languages(files) != wanted]


def selftest(by, base, folder):
    count, bad = collections.Counter(), program(pathlib.Path(folder)) + links() + examples() + rules() + needs()

    def look(question, tree, name):
        wire.form(question, tree)  # finds the column of a definition question
        for what, data, deserved in cases(question, tree):
            mark, detail = grade.grade(question, read(question, data), tree)
            count[deserved] += 1
            if mark != deserved:
                bad.append(f"{name}, {what}: {mark} instead of {deserved} {json.dumps(detail, ensure_ascii=False)[:300]}")

    for repo, questions in by.items():
        with trees.Tree(repo, base, trees.pins(folder)) as tree:
            broken = [q for q in questions if q["kind"] == "diagnostics"]
            for question in questions:
                if question["kind"] in ("references", "definition", "outline"):
                    look(question, tree, question["id"])
            with tree.changed():
                tree.plant(broken)
                for question in broken:
                    look(question, tree, question["id"])
            for question in questions:
                if question["kind"] == "live":
                    with tree.changed():
                        for n, step in enumerate(question["steps"]):
                            for action in step["do"]:
                                tree.do(action, question["lang"])
                            look(step["ask"], tree, f"{question['id']}/{n} {step['name']}")
            left = tree.changed_files()
            if left != tree.before:
                bad.append(f"{repo}: not everything was put back: {sorted(set(left) ^ set(tree.before))[:5]}")
        print(f"{repo}: {len(questions)} questions", flush=True)
    print(f"{sum(count.values())} answers graded, {len(bad)} things are not as they should be; {dict(count)}")
    print("\n".join(bad[:40]))
    return 1 if bad else 0
