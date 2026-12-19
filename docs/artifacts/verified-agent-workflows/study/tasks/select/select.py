#!/usr/bin/env python3
"""Metadata-only change selection (DESIGN.md §3.2). Two stages.

  list   — clone each pool repository and keep commits that meet criteria
           (i)-(iv) using only commit metadata (subject, parents, file list,
           line counts from --numstat). Diffs are never printed or stored.
  assign — merge the fail-before/pass-after results of verify_candidates.py
           from every runner and fill each repository's slots, newest first,
           subject to each kind's structural precondition (read from source
           files at the base commit, not from the patch).

Output of `assign`: manifest.public.json (repository, slot, kind, base SHA,
task statement = commit subject) and manifest.sealed.json (fix SHA, held-out
test files), plus the SHA-256 of the sealed file. Only the hash is committed
before contracts are written; the sealed file stays a CI artifact.

This runs only from the `study-selftest` workflow's manual `selection` job.
Its first real run is the first amendment, after the freeze.
"""
from __future__ import annotations

import sys
from pathlib import Path

# This directory holds select.py, which would shadow the standard-library `select`
# module that subprocess imports. Drop the script directory from the import path.
_HERE = Path(__file__).resolve().parent
sys.path[:] = [p for p in sys.path if Path(p or ".").resolve() != _HERE]

import argparse  # noqa: E402
import re  # noqa: E402

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from studylib.common import git, read_json, remove_tree, sha256_file, write_json  # noqa: E402

BUG = re.compile(r"\b(fix|fixes|fixed|bug|crash|error|incorrect|wrong|regression|handle|broken)\b", re.I)
MAX_SOURCE_LINES = 60
PER_REPO = 12


def classify(path: str, repo: dict):
    if any(path.startswith(t) for t in repo["tests"]):
        return "test"
    ext = ".py" if repo["language"] == "python" else ".js"
    if path.endswith(ext) and any(path == s or path.startswith(s) for s in repo["source"]):
        return "source"
    return "other"


def commits(clone: Path, cutoff: str):
    fmt = "%x1e%H%x1f%P%x1f%cI%x1f%s"
    out = git(clone, "log", "--no-merges", f"--before={cutoff}T23:59:59Z", f"--format={fmt}", "--numstat")["stdout"]
    for block in out.split("\x1e")[1:]:
        head, *stat_lines = block.strip("\n").split("\n")
        sha, parents, date, subject = head.split("\x1f")
        files = []
        for line in stat_lines:
            parts = line.split("\t")
            if len(parts) == 3:
                added, deleted, name = parts
                files.append({"path": name, "lines": (int(added) if added.isdigit() else 0) +
                              (int(deleted) if deleted.isdigit() else 0)})
        yield {"sha": sha, "parents": parents.split(), "date": date, "subject": subject, "files": files}


def qualifies(commit: dict, repo: dict) -> bool:
    kinds = [(f, classify(f["path"], repo)) for f in commit["files"]]
    source = [f for f, k in kinds if k == "source"]
    tests = [f for f, k in kinds if k == "test"]
    return (1 <= len(source) <= 2 and len(tests) >= 1                      # (i)
            and sum(f["lines"] for f in source) <= MAX_SOURCE_LINES        # (ii)
            and len(commit["parents"]) == 1 and not commit["subject"].lower().startswith("revert")  # (iii)
            # (iv), conservative mechanical reading (owner decision, 2026-12-19): the bug-word
            # regex on the subject only. Linked issues are never read, so this is narrower than
            # the design text; an issue reference alone does not qualify a commit.
            and bool(BUG.search(commit["subject"])))


def stage_list(pool: dict, cutoff: str, work: Path, out: Path) -> None:
    candidates = []
    for repo in pool["repos"]:
        clone = work / repo["slot"]
        remove_tree(clone)
        git(work, "clone", "-q", "--single-branch", repo["repo"], str(clone))
        workflows = clone / ".github" / "workflows"
        windows_ci = any("windows" in p.read_text(encoding="utf-8", errors="replace").lower()
                         for p in workflows.glob("*.y*ml")) if workflows.exists() else False
        kept = [c for c in commits(clone, cutoff) if qualifies(c, repo)][:PER_REPO]
        for c in kept:
            candidates.append({"slot": repo["slot"], "repo": repo["repo"], "sha": c["sha"], "base": c["parents"][0],
                               "date": c["date"], "subject": c["subject"],
                               "source_files": [f["path"] for f in c["files"] if classify(f["path"], repo) == "source"],
                               "test_files": [f["path"] for f in c["files"] if classify(f["path"], repo) == "test"],
                               "upstream_windows_ci": windows_ci})
        print(f"{repo['slot']}: {len(kept)} candidates, upstream Windows CI: {windows_ci}")
    write_json(out / "candidates.json", {"cutoff": cutoff, "candidates": candidates})


def precondition(kind: str, candidate: dict, clone: Path, repo: dict) -> bool:
    """Structural preconditions, read from source files at the base commit."""
    def at_base(path):
        result = git(clone, "show", f"{candidate['base']}:{path}", check=False)
        return result["stdout"] if result["exit"] == 0 else ""
    sources = [at_base(p) for p in candidate["source_files"]]
    python = repo["language"] == "python"
    if kind == "S7":
        pattern = r"^def [a-z]\w*\(" if python else r"^(export (async )?function|module\.exports|exports\.)"
        return any(re.search(pattern, s, re.M) for s in sources)
    if kind == "S12":
        pattern = r"^\s*from \.|^\s*from \w+\.\w+ import" if python else r"require\(['\"]\.|from ['\"]\."
        return any(re.search(pattern, s, re.M) for s in sources)
    if kind == "C3":
        tests = git(clone, "ls-tree", "-r", "--name-only", candidate["base"])["stdout"].split()
        others = [t for t in tests if any(t.startswith(d) for d in repo["tests"]) and t not in candidate["test_files"]]
        return len(others) >= 1
    return True


def stage_assign(pool: dict, candidates_file: Path, verified: list[Path], work: Path, out: Path) -> None:
    data = read_json(candidates_file)
    results = [read_json(p) for p in verified]
    ok = {(r["sha"]) for r in results[0]["results"] if r["qualified"]} if results else set()
    for r in results[1:]:
        ok &= {x["sha"] for x in r["results"] if x["qualified"]}
    suites = {}
    for r in results:
        for slot, passed in r.get("suite", {}).items():
            suites[slot] = suites.get(slot, True) and passed
    public, sealed = [], []
    for repo in pool["repos"]:
        clone = work / repo["slot"]
        if not clone.exists():
            git(work, "clone", "-q", "--single-branch", repo["repo"], str(clone))
        pool_c = sorted((c for c in data["candidates"] if c["slot"] == repo["slot"] and c["sha"] in ok),
                        key=lambda c: c["date"], reverse=True)
        used = set()
        for kind in repo["kinds"]:
            chosen = next((c for c in pool_c if c["sha"] not in used and precondition(kind, c, clone, repo)), None)
            if chosen is None:
                public.append({"slot": repo["slot"], "kind": kind, "status": "unfilled"})
                continue
            used.add(chosen["sha"])
            public.append({"slot": repo["slot"], "kind": kind, "repo": repo["repo"], "base": chosen["base"],
                           "statement": chosen["subject"], "suite_passes_on_all_runners": suites.get(repo["slot"]),
                           "upstream_windows_ci": chosen["upstream_windows_ci"]})
            sealed.append({"slot": repo["slot"], "kind": kind, "fix": chosen["sha"], "heldout_tests": chosen["test_files"]})
    write_json(out / "manifest.public.json", {"cutoff": data["cutoff"], "tasks": public})
    write_json(out / "manifest.sealed.json", {"tasks": sealed})
    (out / "manifest.sealed.sha256").write_text(sha256_file(out / "manifest.sealed.json") + "\n", encoding="utf-8")
    print(f"assigned {sum(1 for t in public if t.get('base'))} of {len(public)} slots")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("stage", choices=["list", "assign"])
    parser.add_argument("--pool", type=Path, default=Path(__file__).with_name("pool.json"))
    parser.add_argument("--cutoff", help="YYYY-MM-DD, the day the job runs (D-O6)")
    parser.add_argument("--candidates", type=Path)
    parser.add_argument("--verified", type=Path, nargs="*", default=[])
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    args.work.mkdir(parents=True, exist_ok=True)
    args.out.mkdir(parents=True, exist_ok=True)
    pool = read_json(args.pool)
    if args.stage == "list":
        if not args.cutoff:
            parser.error("list needs --cutoff")
        stage_list(pool, args.cutoff, args.work.resolve(), args.out.resolve())
    else:
        stage_assign(pool, args.candidates, args.verified, args.work.resolve(), args.out.resolve())
    return 0


if __name__ == "__main__":
    sys.exit(main())
