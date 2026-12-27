"""Is the measure of `elsewhere.py` right? No network and no `oma-code`: a small project of its own, and a compiler and a program that say what they are told."""
import contextlib
import json
import os
import pathlib
import re
import sys
import tempfile
import types

import elsewhere_compilers as compilers
import elsewhere
import elsewhere_measure as measure
import trees

HUNGRY = """
import subprocess, sys, time
data = bytearray(60 << 20)
for at in range(0, len(data), 4096):
    data[at] = 1
if len(sys.argv) > 1:
    subprocess.run([sys.executable, "-c", sys.argv[1]])
time.sleep(0.6)
"""

# Notes what it is asked and what lies on the disk then, and gives the answer that lies beside it.
PROGRAM = """
import json, pathlib, sys, time
beside, question = pathlib.Path(__file__).parent, json.load(sys.stdin)
files = {path.name: path.read_text() for path in sorted(pathlib.Path().glob("*.ts"))}
with open(beside / "asked.jsonl", "a") as asked:
    asked.write(json.dumps([question, files]) + "\\n")
answer = json.loads((beside / "answer.json").read_text())
time.sleep(answer.get("seconds", 0))
print(answer["text"])
"""


def expect(name, found, wanted):
    return [] if found == wanted else [f"{name}: {found!r} instead of {wanted!r}"]


def memory(name, least, most, *program):
    """A busy system looks too late, or has already taken away what nobody touches. So one of three tries has to be right."""
    seen = []
    while len(seen) < 3:
        seen.append(measure.run([sys.executable, "-c", *program], b"", ".", 60).mb)
        if least <= seen[-1] < most:
            return []
    return [f"{name}: {seen} MB instead of {least} to {most}"]


def measured():
    python = [sys.executable, "-c"]
    said = measure.run([*python, "import sys; print(sys.stdin.read()); print('no', file=sys.stderr); sys.exit(3)"], b"yes", ".", 60)
    late = measure.run([*python, "import time; time.sleep(60)"], b"", ".", 1)
    return [*memory("a program with 60 MB", 60, 100, HUNGRY), *memory("one that starts another", 120, 200, HUNGRY, HUNGRY),
            *expect("what it says", (said.code, said.out.split(), said.err.split()), (3, [b"yes"], [b"no"])),
            *expect("one that takes too long", (late.code, 900 < late.ms < 20_000), (None, True))]


def compiled():
    """What the compilers write"""
    tsc = "/shop/node_modules/typescript/lib/lib.d.ts\napp/(site)/page.tsx(31,18): error TS2339: No 'toFixed' (really)\n  on 'string'.\nerror TS18003: No inputs\n"
    ty = "shop\\page.py:16:5: error[missing-argument] No argument: `a`\r\nshop/page.py:17:5: warning[deprecated] old\nFound 2 diagnostics\n"
    place = {"file": str(pathlib.Path("shop/lib/page.dart").resolve()), "range": {"start": {"line": 4, "column": 9}}}
    dart = "Analyzing shop...\n" + json.dumps({"version": 1, "diagnostics": [
        {"code": "undefined_method", "severity": severity, "location": place, "problemMessage": "No"} for severity in ("ERROR", "WARNING")]}) + "\n"
    return [*expect("tsc", compilers.rows(compilers.TSC_ROW, tsc), {("app/(site)/page.tsx", 31, 18, "2339"): "No 'toFixed' (really)"}),
            *expect("ty", compilers.rows(compilers.TY_ROW, ty), {("shop/page.py", 16, 5, "missing-argument"): "No argument: `a`"}),
            *expect("dart", compilers.dart_rows(dart, pathlib.Path("shop").resolve()), {("lib/page.dart", 4, 9, "undefined_method"): "No"})]


USES, FITS = "import { total } from './cart';\ntotal().toFixed();\n", "import { total } from './cart';\ntotal();\n"
STEPS = {
    "first": {"cart.ts": "export const total = () => 1;\n", "page.ts": USES, "sum.ts": USES, "old.ts": "wrong;\n"},
    "type": {"cart.ts": "export const total = () => '1';\n", "page.ts": FITS, "sum.ts": FITS},
    "body": {"cart.ts": "export const total = () => '2';\n", "sum.ts": "import { total } from './cart';\n\ntotal();\n"},
    "moved": {"cart.ts": None, "basket.ts": "export const total = () => '2';\n", "page.ts": "import { total } from './basket';\ntotal();\n"},
}


def shop(base):
    """A repository with a commit for each step, and the set that belongs to it"""
    origin, commits = base / "origin", {}
    origin.mkdir()
    trees.git(origin, "init", "--quiet")
    trees.git(origin, "config", "uploadpack.allowAnySHA1InWant", "true")
    for step, files in STEPS.items():
        for path, text in files.items():
            (origin / path).unlink() if text is None else (origin / path).write_text(text, encoding="utf-8", newline="")
        trees.git(origin, "add", "--all")
        trees.git(origin, "-c", "user.name=shop", "-c", "user.email=shop@localhost", "commit", "--quiet", "--no-verify", "--no-gpg-sign", "--message", step)
        commits[step] = trees.git(origin, "rev-parse", "HEAD").strip()
    row = lambda step, *files, truth: {"project": "shop", "commit": commits[step], "files": list(files), "what": step, "truth": truth}  # noqa: E731
    return {"projects": {"shop": {"lang": "ts", "address": str(origin), "commit": commits["moved"]}},
            "changes": [row("type", "cart.ts", truth=[2, 2]), row("body", "cart.ts", truth=[0, 0]), row("moved", "cart.ts", "basket.ts", truth=[2, 2])]}


def shop_compiler(language, root, pin, tracked):
    """It knows two mistakes, complains about every import in the words of today, and never looks at `old.ts` after the change of the type."""
    texts = {path: (root / path).read_text(encoding="utf-8") for path in tracked if path and (root / path).is_file()}
    found = {("old.ts", 1, 1, "2304"): "No name 'wrong'"}
    for path, text in texts.items():
        for name in re.findall(r"from './(\w+)'", text):
            if f"{name}.ts" not in texts:
                found[path, 1, 23, "2307"] = f"No module '{name}'"
                continue
            found[path, 1, 10, "7016"] = "No type for " + texts[f"{name}.ts"]
            if "'1'" in texts[f"{name}.ts"] and "toFixed" in text:
                found[path, 2, 9, "2339"] = "No 'toFixed' on 'string'"
    return found, ["old.ts"]


def asked(base):
    given, bad = shop(base), []
    project = elsewhere.Project("shop", base, given)
    with project.taken():
        project.prepare(shop_compiler)
    truth = [[[[one[0], one[3]] for one in known[name]] for name in ("errors", "reworded")] for known in project.truth().values()]
    users = lambda code: [["page.ts", code], ["sum.ts", code]]  # noqa: E731
    bad += expect("the truth", truth, [[users("2339"), users("7016")], [[], users("7016")], [users("2307"), []]])

    (base / "program.py").write_text(PROGRAM, encoding="utf-8")
    error = lambda path, line=2, column=9, code="2339", severity="error": {  # noqa: E731
        "path": path, "line": line, "column": column, "code": code, "severity": severity, "message": "No"}
    both, one, place = [error("page.ts"), error("sum.ts")], [error("page.ts")], {"path": "sum.ts", "line": 0, "column": 0, "why": "time", "message": "later"}
    incomplete = lambda partial, left=(), omitted=0: {"status": "incomplete", "partial": partial, "open": list(left), "omitted": omitted}  # noqa: E731
    answers = {
        "right": ({"status": "complete", "result": both}, "right"),
        "with what does not count": ({"status": "complete", "result": [*both, error("cart.ts"), error("sum.ts", 1, severity="warning")]}, "right"),
        "one less": ({"status": "complete", "result": one}, "silent"),
        "one less, and it says how many are left out": (incomplete(one, omitted=1), "open"),
        "one less, and it says where it has not looked": (incomplete(one, [place]), "open"),
        "one less, and only the changed file is open": (incomplete(one, [{**place, "path": "cart.ts"}]), "silent"),
        "the right place with another code": ({"status": "complete", "result": [error("page.ts"), error("sum.ts", code="2322")]}, "right"),
        "the right line and another column": ({"status": "complete", "result": [error("page.ts"), error("sum.ts", column=1)]}, "wrong"),
        "one more": ({"status": "complete", "result": [*both, error("page.ts", 1)]}, "wrong"),
        "not judged: where no compiler has looked": ({"status": "complete", "result": [*both, error("old.ts")]}, "right"),
        "not judged: was there before, in other words": ({"status": "complete", "result": [*both, error("page.ts", 1, 10, "7016")]}, "right"),
        "refused": ({"status": "refused", "reason": "tooLarge", "message": "no"}, "refused"),
        "no answer": ({"status": "somehow"}, "form"),
    }
    options = types.SimpleNamespace(binary=str(base / "program.py"), also='{"others": true}', limit=60, direct=False,
                                    trees=str(base), lang=None, only=None, out=str(base / "out.jsonl"))
    for name, (answer, wanted) in answers.items():
        (base / "answer.json").write_text(json.dumps({"text": json.dumps(answer)}), encoding="utf-8")
        run = elsewhere.Run(options)
        run.project(project, given["changes"][:1])
        row = run.rows[0]
        bad += expect(name, (row["grade"], row["other code"], row["not judged"]), (wanted, int("another code" in name), int("not judged" in name)))

    (base / "answer.json").write_text(json.dumps({"seconds": 5, "text": ""}), encoding="utf-8")
    late = elsewhere.Asked([sys.executable, str(base / "program.py")], {}, project.root, 1)
    bad += expect("an answer that comes too late", (late.status, late.why), ("refused", "no answer after 1 s"))

    # The question: the state on the disk is the new one, and the old text of the file with the declaration goes along.
    (base / "asked.jsonl").unlink()
    (base / "answer.json").write_text(json.dumps({"text": json.dumps({"status": "complete", "result": []})}), encoding="utf-8")
    elsewhere.Run(options).project(project, given["changes"])
    rows = [json.loads(row) for row in (base / "asked.jsonl").read_text(encoding="utf-8").splitlines()]
    questions, disks = [row[0] for row in rows], [row[1] for row in rows]
    old, new = STEPS["first"], STEPS["type"]
    first = {"operation": "diagnostics", "paths": ["cart.ts"], "severity": "error"}
    bad += expect("a question before the change", (questions[0], disks[0]), (first, dict(sorted(old.items()))))
    bad += expect("the question after it", (questions[1], disks[1]), (
        {**first, "others": True, "baseline": [{"path": "cart.ts", "text": old["cart.ts"]}]},
        dict(sorted({**old, "cart.ts": new["cart.ts"]}.items()))))
    bad += expect("a file that is moved", (questions[5]["paths"], [one["path"] for one in questions[5]["baseline"]], sorted(disks[5])),
                  (["cart.ts", "basket.ts"], ["cart.ts"], ["basket.ts", "old.ts", "page.ts", "sum.ts"]))
    return bad + commanded(options, given, base)


def commanded(options, given, base):
    """The whole command: which changes it takes, and what it writes"""
    def run(**more):
        try:
            elsewhere.run(types.SimpleNamespace(**{**vars(options), **more}))
        except SystemExit as said:
            return str(said)
        return [json.loads(row)["what"] for row in pathlib.Path(options.out).read_text(encoding="utf-8").splitlines()]
    was, elsewhere.load, moved = elsewhere.load, lambda: given, given["changes"][2]
    try:
        bad = expect("everything", run(), ["type", "body", "moved"]) + expect("one commit", run(only="nothing," + moved["commit"][:9]), ["moved"])
        bad += expect("only what is broken", run(direct=True), ["type", "moved"])
        bad += expect("another language", run(lang="py,dart"), "no change fits --lang and --only")
        given["changes"].append({**moved, "files": ["page.ts"]})
        return bad + expect("a change that nobody has prepared", run(), f"This comes first: elsewhere.py prepare --trees {base} shop")
    finally:
        elsewhere.load = was


def learned(base):
    """What Dart's analyzer knows: a run begins with a copy, and leaves nothing behind for the next one."""
    project = elsewhere.Project("app", base, {"projects": {"app": {"lang": "dart"}}, "changes": []})
    named, seen = "ANALYZER_STATE_LOCATION_OVERRIDE", []
    was = os.environ.get(named)
    with project.learned("known"):
        folder = pathlib.Path(os.environ[named])
        folder.mkdir(parents=True)
        (folder / "before").touch()
    for _ in range(2):
        with project.learned("run", start="known"):
            folder = pathlib.Path(os.environ[named])
            seen.append(sorted(file.name for file in folder.iterdir()))
            (folder / "after").touch()
    return expect("what Dart's analyzer knows", (seen, os.environ.get(named)), ([["before"], ["before"]], was))


def the_set():
    """Has it what it promises?"""
    given, bad = elsewhere.load(), []
    for name, pin in given["projects"].items():
        bad += expect(f"{name}: address and licence", (pin["address"].startswith("https://github.com/"), bool(pin["licence"]), len(pin["commit"])), (True, True, 40))
    for lang, language in elsewhere.LANGUAGES.items():
        rows = [one for one in given["changes"] if given["projects"][one["project"]]["lang"] == lang]
        seen = [one for one in rows if one["what"] in elsewhere.SEEN]
        kinds = {one["what"] for one in seen}
        bad += expect(f"{language}: enough of each", (len(seen) >= 15, len(rows) - len(seen) >= 5, kinds == set(elsewhere.SEEN)), (True, True, True))
        for one in rows:
            is_seen, is_unseen = (one["what"] in kinds for kinds in (elsewhere.SEEN, elsewhere.UNSEEN))
            bad += expect(f"{one['project']} {one['commit'][:9]}", (len(one["commit"]), is_unseen, bool(one["truth"][0])), (40, not is_seen, is_seen))
    if len({elsewhere.key(one) for one in given["changes"]}) != len(given["changes"]):
        bad.append("a change is there twice")
    return bad


def main():
    base = tempfile.TemporaryDirectory()
    try:
        folder = pathlib.Path(base.name).resolve()
        bad = measured() + compiled() + asked(folder) + learned(folder) + the_set()
    finally:
        with contextlib.suppress(OSError):  # On Windows a program that was ended can hold its folder for a moment.
            base.cleanup()
    print("\n".join(bad) or "The measure is right.")
    return 1 if bad else 0
