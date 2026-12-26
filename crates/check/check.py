"""Ask `oma-code` the known questions. Python 3.9 or newer, nothing else is needed for this script. Linux, macOS and Windows.

    python check.py prepare [--trees DIR] [repository ...]            fetch the repositories at their commits and install what they need
    python check.py tools DIR                                         fetch what only tests in Rust need; then set OMA_CODE_TOOLS to DIR
    python check.py selftest [--trees DIR] [--repo a,b]               no binary: give the grader true and false answers, do every change on disk
    python check.py run --binary PATH [options]                       ask, grade, print a table; exit 1 when it is not what expected.json says
        --trees DIR          where the repositories lie (default: trees/ beside this file)
        --repo a,b           only these repositories: the parts that CI runs at the same time
        --lang ts,py,dart    --kind references,definition,outline,diagnostics,live      --only <id or part of it>,...
        --part 1/3           a third of the questions, for one repository on several computers
        --many               ask all definitions a second time, many places in one question: the answers have to be the same
        --jobs 4             questions at the same time
        --limit 180          seconds for one question
        --out FILE           every answer as a line of JSON (default: results/<repositories>.jsonl)
    python check.py judge RESULTS ... [--write]                       the results of all parts together against expected.json; --write brings that file up to date
    python check.py shrink FOLDER                                     FOLDER holds expected.json and questions.json.gz as they were: did the first one only shrink?
    python check.py changed                                           reads the names of changed files, one in a line, and says for the workflow what to ask
    --set DIR                other questions: a folder with questions.json.gz, repositories.json and patches/ (default: this one)

A question with a change on disk is asked right after the change. Everything is put back at the end of a question, and what a killed run left behind is undone by
the next one. One run at a time can use a repository.
"""
import argparse
import collections
import concurrent.futures
import gzip
import json
import os
import pathlib
import sys
import threading
import time

import changed
import expected
import grade
import tools
import trees
import wire
from changed import LANGUAGES
from selftest import selftest

HERE = pathlib.Path(__file__).resolve().parent
KINDS = ("references", "definition", "definition, many at once", "outline", "diagnostics", "live")
MANY = 100  # places in one question


def load(folder):
    with gzip.open(pathlib.Path(folder) / "questions.json.gz", "rt", encoding="utf-8") as file:
        return json.load(file)["questions"]


def chosen(options):
    """The questions that the options ask for."""
    repos, langs, kinds, only = (value.split(",") if value else None for value in (options.repo, options.lang, options.kind, options.only))
    questions = [q for q in load(options.set) if (not repos or q["repo"] in repos) and (not langs or q["lang"] in langs) and (not kinds or q["kind"] in kinds)
                 and (not only or any(part in q["id"] for part in only))]
    if options.part:
        number, of = map(int, options.part.split("/"))
        questions = questions[number - 1 :: of]
    by = collections.defaultdict(list)
    for question in questions:
        by[question["repo"]].append(question)
    return by


class Run:
    def __init__(self, options):
        self.options, self.rows, self.guard, self.wanted = options, [], threading.Lock(), expected.load(options.set)
        self.slots = threading.Semaphore(options.jobs)
        binary = str(pathlib.Path(options.binary).resolve())
        self.binary = [sys.executable, binary] if binary.endswith(".py") else [binary]
        self.out = pathlib.Path(options.out or pathlib.Path(options.set) / "results" / f"{(options.repo or 'all').replace(',', '-')}.jsonl")
        self.out.parent.mkdir(parents=True, exist_ok=True)
        self.log = open(self.out, "w", encoding="utf-8")

    def ask(self, question, tree):
        with self.slots:
            return wire.ask(self.binary, question, tree, self.options.limit)

    def record(self, question, answer, tree, grading=None, **more):
        mark, detail = grading or grade.grade(question, answer, tree)
        row = {"grade": mark, "ms": answer.ms, "named": len(answer.open), "detail": detail}
        for key in ("id", "kind", "lang", "repo", "tags"):
            row[key] = more.get(key, question.get(key))
        if "step" in more:
            row["detail"]["step"] = more["step"]
        with self.guard:
            self.rows.append(row)
            self.log.write(json.dumps(row, ensure_ascii=False) + "\n")
            self.log.flush()
            if mark in ("wrong", "silent", "form") and not expected.group(row["id"], self.wanted):
                shown = {key: value[:4] if isinstance(value, (list, str)) and key != "why" else value for key, value in detail.items()}
                print(f"  {mark:8} {row['id']} {row['repo']} {question.get('name', question['path'])}: {json.dumps(shown, ensure_ascii=False)[:400]}", flush=True)

    def together(self, questions, tree):
        """Nothing changes while these are asked, so they can run at the same time."""
        answers = {}

        def one(question):
            answers[question["id"]] = answer = self.ask(question, tree)
            self.record(question, answer, tree)
        with concurrent.futures.ThreadPoolExecutor(self.options.jobs) as pool:
            for _ in pool.map(one, questions):
                pass
        return answers

    def many(self, questions, alone, tree):
        """The definitions once more, up to a hundred places in one question. Each place has to get the answer that it got alone."""
        for lang in LANGUAGES:
            part = [q for q in questions if q["lang"] == lang and q["kind"] == "definition"]
            for at in range(0, len(part), MANY):
                asked = part[at : at + MANY]
                with self.slots:
                    answers = wire.ask_many(self.binary, asked, tree, self.options.limit)
                for question, answer in zip(asked, answers):
                    self.record(question, answer, tree, grade.same(question, answer, alone[question["id"]], tree), id=question["id"] + "/many", kind=KINDS[2])

    def broken(self, questions, tree):
        """All deliberate errors are put on disk, then every file is asked."""
        with tree.changed():
            tree.plant(questions)
            self.together(questions, tree)

    def live(self, question, tree):
        with tree.changed():
            for n, step in enumerate(question["steps"]):
                for action in step["do"]:
                    tree.do(action, question["lang"])
                answer = self.ask(step["ask"], tree)
                tags = [question["scenario"], "before" if n == 0 else "after"]
                self.record(step["ask"], answer, tree, id=f"{question['id']}/{n}", kind="live", tags=tags, step=step["name"])

    def repository(self, name, questions):
        with trees.Tree(name, pathlib.Path(self.options.trees), trees.pins(self.options.set)) as tree:
            alone = self.together([q for q in questions if q["kind"] in ("references", "definition", "outline")], tree)
            if self.options.many:
                self.many(questions, alone, tree)
            broken = [q for q in questions if q["kind"] == "diagnostics"]
            if broken:
                self.broken(broken, tree)
            for question in questions:
                if question["kind"] == "live":
                    self.live(question, tree)


def table(rows):
    out = ["| | asked | " + " | ".join(grade.GRADES) + " | right, with named places | ms p50 | p95 |", "|---|" + "---|" * (len(grade.GRADES) + 4)]

    def line(label, part):
        n = collections.Counter(row["grade"] for row in part)
        warned = sum(row["grade"] == "right" and row["named"] > 0 for row in part)
        ms = sorted(row["ms"] for row in part)
        p50, p95 = (ms[min(len(ms) - 1, int(share * len(ms)))] for share in (0.5, 0.95))
        out.append(f"| {label} | {len(part)} | " + " | ".join(str(n[g] or "–") for g in grade.GRADES) + f" | {warned or '–'} | {p50} | {p95} |")

    for lang, language in LANGUAGES.items():
        for kind in ("references", "references, no use", *KINDS[1:]):
            part = [row for row in rows if row["lang"] == lang and ("references, no use" if "unused" in row["tags"] else row["kind"]) == kind]
            if part:
                line(f"{language}: {kind}", part)
    if rows:
        line("**all**", rows)
    return "\n".join(out)


def say(text):
    print(text)
    if os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as file:
            file.write(text + "\n")


def tell(problems):
    """1 when there are any"""
    for title, lines in problems.items():
        if lines:
            say(f"{title}:\n\n" + "\n".join(f"- {line}" for line in lines[:100]) + (f"\n- and {len(lines) - 100} more" if len(lines) > 100 else "") + "\n")
    return 1 if any(problems.values()) else 0


def run(options):
    begin, by, job = time.monotonic(), chosen(options), Run(options)
    if "OMA_CODE_DART" not in os.environ and tools.dart():
        os.environ["OMA_CODE_DART"] = tools.dart()
    with concurrent.futures.ThreadPoolExecutor(options.jobs) as pool:
        for done in [pool.submit(job.repository, name, part) for name, part in sorted(by.items(), key=lambda item: -len(item[1]))]:
            done.result()
    job.log.close()
    say(f"{len(job.rows)} answers in {time.monotonic() - begin:.0f} s\n\n{table(job.rows)}\n")
    return tell(expected.compare(job.rows, job.wanted))


def judge(options):
    rows = [json.loads(line) for name in options.results for line in pathlib.Path(name).read_text(encoding="utf-8").splitlines()]
    say(table(rows) + "\n")
    wanted, ids = expected.load(options.set), expected.ids(load(options.set))
    if options.write:
        expected.save(options.set, expected.update(rows, wanted, ids))
        return 0
    return tell({**expected.compare(rows, wanted), **expected.stale(rows, wanted, ids)})


def shrink(options):
    before, now = (((expected.load(folder), expected.ids(load(folder))) if (pathlib.Path(folder) / "questions.json.gz").is_file() else None) for folder in (options.folder, options.set))
    if before is None:
        print("no questions there: nothing to compare with")
        return 0
    return tell(expected.grown(*before, *now))


def main():
    for stream in (sys.stdout, sys.stderr):  # Windows writes its own code page into a pipe
        stream.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    command = {name: commands.add_parser(name) for name in ("prepare", "tools", "selftest", "run", "judge", "shrink", "changed")}
    for one in command.values():
        one.add_argument("--set", default=str(HERE))
    command["prepare"].add_argument("repositories", nargs="*")
    command["tools"].add_argument("folder")
    command["judge"].add_argument("results", nargs="+")
    command["judge"].add_argument("--write", action="store_true")
    command["shrink"].add_argument("folder")
    for name in ("prepare", "selftest", "run"):
        command[name].add_argument("--trees", default=str(HERE / "trees"))
    for name in ("selftest", "run"):
        for option in ("repo", "lang", "kind", "only", "part"):
            command[name].add_argument(f"--{option}")
    command["run"].add_argument("--binary", required=True)
    command["run"].add_argument("--many", action="store_true")
    command["run"].add_argument("--jobs", type=int, default=4)
    command["run"].add_argument("--limit", type=float, default=180)
    command["run"].add_argument("--out")
    options = parser.parse_args()
    if options.command == "prepare":
        trees.main(options.repositories, pathlib.Path(options.trees), options.set)
    elif options.command == "tools":
        tools.fetch(options.folder)
    elif options.command == "selftest":
        return selftest(chosen(options), pathlib.Path(options.trees), options.set)
    elif options.command == "changed":
        print(changed.outputs(sys.stdin.read().splitlines(), load(options.set)))
    else:
        return {"run": run, "judge": judge, "shrink": shrink}[options.command](options)
    return 0


if __name__ == "__main__":
    sys.exit(main())
