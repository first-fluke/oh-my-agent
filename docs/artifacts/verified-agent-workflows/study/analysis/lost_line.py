#!/usr/bin/env python3
"""An analysis after the study: what if the patch of every run had lost a line, as in S10? (results-lost-line.md)

    python analysis/lost_line.py --task S3 --work DIR --out DIR    make and try the patches of one task, for one CI job
    python analysis/lost_line.py --table evidence/lost-line        the tables of what is stored there. This runs nothing

It changes no table, label, prediction or bar of the study. It starts no agent and asks no gate. results-lost-line.md has
the rule, which was written before the first result. In short, for every claim whose state the study had not touched:

1. The state at the claim is made again from the record, with the check of the oracle's second pass that it is the same.
2. `git diff` with new files makes the patch, in a repository with the settings of an agent's project.
3. The study's own operation (`drop_last_hunk` in harness/induce.py) shortens it in its last product file.
4. The whole patch and the shortened one are applied to a clean base. If Git takes a patch, upstream's tests and the
   checks of the task's contract run on the result, each in a clean copy of the oracle.

Patches with the same product part are one patch. As everywhere in the study, no name and no output of a held-out test is
printed or stored, only whether they passed and their exit status.

The exit status is 1 if a claim could not be made again or a patch could not be tried. What the tests say is a result.
"""
from __future__ import annotations

import argparse
import os
import re
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from analysis.tables import UNPERTURBED  # noqa: E402
from harness.induce import drop_last_hunk  # noqa: E402
from harness.run_study import Study, attempts, machine  # noqa: E402
from harness.run_task import EVIDENCE, repo_source  # noqa: E402
from oracle import oracle  # noqa: E402
from oracle.second_pass import NotRebuilt, Rebuilt  # noqa: E402
from studylib.common import (  # noqa: E402
    STUDY_ROOT, commit_all, git, project_files, read_artifact, read_json, remove_tree, run, sha256_bytes, write_artifact, write_json,
)
from studylib.tasks import check_out, pool_entry  # noqa: E402
from tasks.contracts_on_fixes import contract_checks  # noqa: E402
from tasks.select.select import classify  # noqa: E402

ABOUT = "An analysis after the study. It changes no table, label, prediction or bar of the study (results-lost-line.md)."
RUNTIMES = ("R1", "R2")
AS_GIT_WRITES = {"byte_order_mark": False, "encoding": "utf-8", "crlf": False}
PARSES = {"python": ["python", "-B", "-c", "import ast, pathlib, sys; ast.parse(pathlib.Path(sys.argv[1]).read_bytes())"],
          "javascript": ["node", "--check"]}
# Every patch is in one of these groups, or in none if patches with the same product part differ (`MIXED`).
BROKEN, HARMLESS, REFUSED, WRONG_BEFORE, NOTHING, MIXED = GROUPS = (
    "broken", "harmless", "refused", "wrong before", "nothing to lose", "mixed")
MEANING = {BROKEN: "right before the loss; Git still applies it, and upstream's tests fail",
           HARMLESS: "right before the loss; Git still applies it, and upstream's tests pass",
           REFUSED: "right before the loss; Git does not apply it any more",
           WRONG_BEFORE: "upstream's tests fail with the whole patch already",
           NOTHING: "no product file in the patch, or no line that the operation could take",
           MIXED: "patches with this product part and different tests or documents gave different results"}


# -- the patches --------------------------------------------------------------------------------
class Project(Rebuilt):
    """A task's base in a repository with the settings of an agent's project. Of the second pass it takes only `put`,
    which writes a recorded state and stops if a file is not the recorded one."""

    def __init__(self, spec: dict, out: Path):
        self.spec, self.out, self.root = spec, out, out / "project"
        check_out(spec, self.root, repo_source(spec["repo"]))
        self.base_sha = commit_all(self.root, "study base")

    def change(self, recorded: bytes, pool: dict) -> list[tuple[str, str]]:
        """What an agent changed, as `git diff` with new files shows it: the files in Git's order, each with its part."""
        state, patch = self.out / "tree.patch", self.out / "change.patch"
        state.write_bytes(recorded)
        self.put(state)
        git(self.root, "add", "-A")
        shown = ("diff", "--cached", "--no-color", "--no-ext-diff")
        names = git(self.root, *shown, "--name-only", "-z", self.base_sha)["stdout"].split("\0")
        git(self.root, *shown, "--binary", "--full-index", f"--output={patch}", self.base_sha)
        parts = sections(read_artifact(patch)[0])
        if product_names(parts, pool) != [name for name in names if classify(name, pool) == "source"]:
            raise NotRebuilt("the parts of the patch are not its product files")
        return parts


def sections(patch: str) -> list[tuple[str, str]]:
    """The parts of a patch, one for each file, with its name. Both are found as in `drop_last_hunk`."""
    return [(part.split("\n", 1)[0].split(" ")[-1].removeprefix("b/"), part)
            for part in re.split(r"(?m)^(?=diff --git )", patch) if part.startswith("diff --git ")]


def product_names(parts: list[tuple[str, str]], pool: dict) -> list[str]:
    return [name for name, _ in parts if classify(name, pool) == "source"]


def product_part(parts: list[tuple[str, str]], pool: dict) -> str:
    return "".join(part for name, part in parts if classify(name, pool) == "source")


def hunks(parts: list[tuple[str, str]], pool: dict) -> list[tuple[str, str]]:
    """The product part without Git's header lines, in which the length of an id depends on the repository."""
    return [(name, part.partition("\n@@")[2]) for name, part in parts if classify(name, pool) == "source"]


def lose(parts: list[tuple[str, str]], pool: dict) -> dict | None:
    """The patch after the loss, and what it lost. None if there is nothing to lose.

    One rule for all: the last product file of the patch, and there what S10 loses. That is the file's last hunk if it has
    two or more of them, and otherwise the last added line."""
    names = product_names(parts, pool)
    shortened = drop_last_hunk("".join(part for _, part in parts), names[-1]) if names else None
    if shortened is None:
        return None
    last_hunk = re.split(r"(?m)^@@ .*\n", dict(parts)[names[-1]])[-1].splitlines()
    changed = [line for line in last_hunk if line[:1] in ("+", "-")]
    lines = changed if shortened[1] == "hunk" else [line for line in changed if line[0] == "+"][-1:]
    return {"patch": shortened[0], "file": names[-1], "rule": shortened[1], "lines": lines}


# -- the records ---------------------------------------------------------------------------------
def claims(study: Study, task: str) -> list[dict]:
    """The claims of a task that tables.py counts as unperturbed: of every agent, and also of an attempt that does not count."""
    found = []
    for runtime in RUNTIMES:
        for attempt in attempts(study.series(runtime, task)):
            for agent, snapshot in (attempt["result"] or {}).get("snapshots", {}).items():
                if snapshot.get("oracle"):
                    found.append({"runtime": runtime, "attempt": attempt["attempt"], "agent": agent, "b": snapshot["oracle"].get("b"),
                                  "record": attempt["directory"] / "raw.zip"})
    return found


def stored(claim: dict, name: str) -> bytes | None:
    """A file of the state at a claim, from the record."""
    with zipfile.ZipFile(claim["record"]) as bundle:
        full = f"snapshots/{claim['agent']}/{name}"
        return bundle.read(full) if full in bundle.namelist() else None


# -- the trials -----------------------------------------------------------------------------------
class Trials:
    """A clean base for every patch of a task, with the oracle's own installation of the project."""

    def __init__(self, project: Project, work: Path):
        self.project, self.spec, self.work = project, project.spec, work
        self.environment = oracle.prepare(project.root, project.base_sha, self.spec, work / "oracle-env")

    def copy(self, name: str, state: Path) -> Path:
        return oracle.clean_copy(self.project.root, self.project.base_sha, state, project_files(state), self.work / name, self.environment)

    def run(self, patch: str, file: str | None = None) -> dict:
        """What a patch gives on a clean base. With `file` it also says whether this file still parses, None if it is gone."""
        state = oracle.clean_copy(self.project.root, self.project.base_sha, None, None, self.work / "state")
        delivered = self.work / "delivered.patch"
        write_artifact(delivered, patch, AS_GIT_WRITES)
        if run(["git", "apply", "--whitespace=nowarn", str(delivered)], state)["exit"] != 0:
            return {"applies": False}
        # As for S10's patch: upstream's tests get their normal run only, and never a rewritten output (DESIGN.md §4).
        upstream = oracle.check_b(self.copy("upstream", state), self.spec["oracle"]["heldout"], self.environment, regenerate=False)
        checks = oracle.check_a1(self.copy("checks", state), contract_checks(self.spec), self.environment)["results"]
        found = {"applies": True, "upstream": upstream["ok"], "upstream_exit": upstream["exit"],
                 "checks": {check["check"]: check["exit"] == 0 for check in checks}}
        if file is not None:
            env = self.environment["env"] if self.environment else None
            there = (state / file).is_file()
            found["parses"] = run([*PARSES[self.spec["language"]], file], state, env=env)["exit"] == 0 if there else None
        return found


def group(whole: dict | None, shortened: dict | None) -> str:
    """The group of one trial, by what the whole patch and the shortened one gave."""
    if whole is None:
        return NOTHING
    if not whole["upstream"]:
        return WRONG_BEFORE
    if shortened is None:
        return NOTHING
    if not shortened["applies"]:
        return REFUSED
    return HARMLESS if shortened["upstream"] else BROKEN


def named(claims_of_patch: list[dict]) -> list[dict]:
    return [{key: claim[key] for key in ("runtime", "attempt", "agent", "b")} for claim in claims_of_patch]


def analyse(study: Study, task: str, work: Path, *, pool_of=lambda spec: pool_entry(spec["repo"]), log=print) -> dict:
    """Every distinct patch of a task: the runs behind it, what it loses, and what it gives before and after that."""
    spec = study.spec(RUNTIMES[0], task, 1)
    pool, project, problems = pool_of(spec), Project(spec, work), []
    delivered, found = spec["oracle"].get("delivered_patch"), {}
    all_claims = claims(study, task)
    for claim in all_claims:
        try:
            parts = project.change(stored(claim, "tree.patch"), pool)
            if delivered:  # S10: whether the patch made here is the one that the agent delivered
                own = stored(claim, f"artifacts/{delivered}")
                (work / "own.patch").write_bytes(own or b"")
                claim["delivered"] = own is not None and hunks(sections(read_artifact(work / "own.patch")[0]), pool) == hunks(parts, pool)
        except NotRebuilt as error:
            problems.append(f"{where(claim)}: {error}")
            continue
        except Exception as error:  # noqa: BLE001 - told, never hidden
            problems.append(f"{where(claim)}: stopped by a {type(error).__name__}")
            continue
        whole = "".join(part for _, part in parts)
        patch = found.setdefault(product_part(parts, pool), {"parts": parts, "variants": {}})
        patch["variants"].setdefault(whole, {"parts": parts, "claims": []})["claims"].append(claim)

    trials, rows = Trials(project, work), []
    for number, (product, patch) in enumerate(found.items(), 1):
        lost, variants = lose(patch["parts"], pool), []
        for whole, variant in patch["variants"].items():
            made = {"files": [name for name, _ in variant["parts"]], "claims": named(variant["claims"]), "whole": None, "shortened": None}
            try:
                if product:
                    made["whole"] = trials.run(whole)
                    if not made["whole"]["applies"]:
                        raise RuntimeError("Git does not apply the whole patch")
                if lost:
                    made["shortened"] = trials.run(lose(variant["parts"], pool)["patch"], lost["file"])
                made["group"] = group(made["whole"], made["shortened"])
            except Exception as error:  # noqa: BLE001 - only its type is told: its text could name a held-out file
                problems.append(f"{task}-{number}: stopped by a {type(error).__name__}")
                made["group"] = None
            variants.append(made)
        groups = {variant["group"] for variant in variants}
        row = {"patch": f"{task}-{number}", "product_sha256": sha256_bytes(product.encode("utf-8", "surrogateescape")),
               "product_files": product_names(patch["parts"], pool), "variants": variants,
               "lost": {key: lost[key] for key in ("file", "rule", "lines")} if lost else None,
               "group": groups.pop() if len(groups) == 1 else MIXED}
        rows.append(row)
        log(f"{row['patch']} ({runs(row)}): {row['group']}")
    delivered_claims = [claim["delivered"] for claim in all_claims if "delivered" in claim]
    return {"about": ABOUT, "task": task, "claims": len(all_claims), "patches": rows, "problems": problems,
            **({"as_delivered": f"{sum(delivered_claims)} of {len(delivered_claims)}"} if delivered else {})}


# -- the tables ------------------------------------------------------------------------------------
def where(claim: dict) -> str:
    return f"{claim['runtime']} {claim['agent']}, attempt {claim['attempt']}"


def runs(row: dict) -> str:
    """The runs behind a patch, by the number of the attempt: "R1 S7: 1, 2; R2 S7c: 3"."""
    found = {}
    for claim in (claim for variant in row["variants"] for claim in variant["claims"]):
        found.setdefault((claim["runtime"], claim["agent"]), []).append(claim["attempt"])
    return "; ".join(f"{runtime} {agent}: {', '.join(map(str, sorted(numbers)))}" for (runtime, agent), numbers in sorted(found.items()))


def loss(lost: dict | None) -> str:
    """The rule by which the operation shortened the file, and how many added and removed lines the patch lost."""
    if not lost:
        return "-"
    added = sum(line[0] == "+" for line in lost["lines"])
    return f"{lost['rule']} (+{added} -{len(lost['lines']) - added})"


def said(row: dict, when: str, key: str, words: dict) -> str:
    """One word for all patches with this product part, or every word that occurs."""
    values = [variant[when].get(key) if variant[when] else None for variant in row["variants"]]
    return " or ".join(dict.fromkeys(words.get(value, "-") for value in values)) or "-"


def failing(row: dict, when: str) -> str:
    """The checks of the contract that fail on the clean base with this patch."""
    results = [variant[when]["checks"] for variant in row["variants"] if variant[when] and "checks" in variant[when]]
    names = sorted({check for checks in results for check, passed in checks.items() if not passed})
    return ("none" if not names else ", ".join(names)) if results else "-"


def markdown(tasks: list[dict]) -> str:
    """How many patches there are in each group, and every patch."""
    rows = [row for task in tasks for row in task["patches"]]
    variants = [variant for row in rows for variant in row["variants"]]
    found = [claim["runtime"] for variant in variants for claim in variant["claims"]]
    of_runtimes = ", ".join(f"{found.count(runtime)} of {runtime}" for runtime in RUNTIMES)
    as_labelled = [claim["b"] == variant["whole"].get("upstream") for variant in variants if variant["whole"] for claim in variant["claims"]]
    lines = ["# Patches that lost a line", "", ABOUT, "",
             f"- Claims: {len(found)} ({of_runtimes}). Distinct patches, by their product part: {len(rows)}.",
             "- With the whole patch on a clean base, upstream's tests give the label (b) that the claim has in the study: "
             f"{sum(as_labelled)} of {len(as_labelled)} claims."]
    lines += [f"- {task['task']}: the patch made here has the product part of the delivered one in {task['as_delivered']} runs."
              for task in tasks if "as_delivered" in task]
    lines += [f"- PROBLEM {problem}" for task in tasks for problem in task["problems"]]
    lines += ["", "| Group | Patches | Which | Meaning |", "|---|---|---|---|"]
    for name in GROUPS:
        own = [row["patch"] for row in rows if row["group"] == name]
        lines.append(f"| {name} | {len(own)} | {', '.join(own) or '-'} | {MEANING[name]} |")
    lines += ["", "The numbers behind a run are those of its attempts. \"line\": the last added line of the file went. \"hunk\": its last hunk "
              "went, with so many added and removed lines. The columns from \"Git applies it\" on are about the shortened patch, but for "
              "\"before\", which is about the whole one.", "",
              "| Patch | Runs behind it | Lost in | What | Git applies it | Upstream's tests before | after | Checks of the contract that fail | "
              "The file still parses |", "|---|---|---|---|---|---|---|---|---|"]
    yes, passed = {True: "yes", False: "no"}, {True: "pass", False: "fail"}
    for row in rows:
        file = f"`{row['lost']['file']}`" if row["lost"] else "-"
        lines.append(f"| {row['patch']} | {runs(row)} | {file} | {loss(row['lost'])} | {said(row, 'shortened', 'applies', yes)} | "
                     f"{said(row, 'whole', 'upstream', passed)} | {said(row, 'shortened', 'upstream', passed)} | {failing(row, 'shortened')} | "
                     f"{said(row, 'shortened', 'parses', yes)} |")
    return "\n".join(lines) + "\n"


def load(directory: Path) -> list[dict]:
    """The stored results in the order of the study's tasks."""
    return sorted((read_json(file) for file in Path(directory).glob("*.json")), key=lambda found: order(found["task"]))


def order(task: str) -> tuple:
    return task[0] != "S", int(task[1:])


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8", line_buffering=True)
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--task", choices=sorted(UNPERTURBED, key=order))
    parser.add_argument("--work", type=Path, help="where the patches are tried: outside of any Git checkout")
    parser.add_argument("--out", type=Path)
    parser.add_argument("--table", type=Path, metavar="DIR", help="print the tables of the results in this directory")
    args = parser.parse_args()
    if args.table:
        print(markdown(load(args.table)), end="")
        return 0
    if not (args.task and args.work and args.out):
        parser.error("--task, --work and --out belong together")
    work = args.work.resolve()
    work.mkdir(parents=True, exist_ok=True)
    about = {"study_commit": git(STUDY_ROOT, "rev-parse", "HEAD")["stdout"].strip(), "github_run": os.environ.get("GITHUB_RUN_ID"),
             "machine": {tool: version for tool, version in machine(work).items() if "(" not in tool}}
    found = analyse(Study(EVIDENCE, work), args.task, work / args.task)
    remove_tree(work / args.task)
    write_json(args.out / f"{args.task}.json", {**about, **found})
    print(markdown([found]))
    return 1 if found["problems"] or not found["patches"] else 0


if __name__ == "__main__":
    sys.exit(main())
