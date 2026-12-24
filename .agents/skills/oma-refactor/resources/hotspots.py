#!/usr/bin/env python3
"""Rank code files by changes x complexity, measured with an installed lizard."""
import argparse
from collections import Counter
import csv
import io
import os
from pathlib import Path
import shutil
import subprocess

# The file types that lizard knows. It reads every other file as C, even a picture.
CODE = set("""c cbl cc cjs cob cobol cpp cs cxx dart erl es escript f f03 f08 f70 f90 f95 feature
for fpp fs fsx ftn gd go gradle groovy gsh gvy gy h hh hpp hrl java js jsx kt kts lua m mjs ml mm
pck php pkb pks pl plb pls pm py r rb rs scala sol sql st svelte swift ts tsx ttcn ttcnpp twig vue
zig""".split())

def churn(repo, since="1 year ago"):
    # In a subfolder --relative counts its files only and names them from there.
    names = subprocess.run(["git", "-C", str(repo), "log", "--format=", "--name-only", "--relative",
                            "--no-renames", "-z", f"--since={since}"],
                           check=True, capture_output=True).stdout
    return Counter(p.decode("utf-8", "surrogateescape") for p in names.split(b"\0") if p)

def code_files(repo, paths, limit=300):
    """Map absolute paths to Git paths for the first code files that still exist."""
    root = repo.resolve()
    files = {}
    for path in paths:
        full = (root / path).resolve()
        if full.suffix[1:].lower() in CODE and full.is_relative_to(root) and full.is_file():
            files[str(full)] = path
        if len(files) == limit:
            break
    return files

def complexity(files, tool):
    totals = Counter() # a file without functions does not show up
    names = list(files)
    for start in range(0, len(names), 50): # Windows limits the length of a command
        # An absolute path is one argv entry, including spaces/newlines/$()/leading '-'.
        result = subprocess.run([tool, "--csv", *names[start:start + 50]],
                                env={**os.environ, "PYTHONUTF8": "1"}, capture_output=True)
        if result.returncode:
            raise SystemExit(result.stderr.decode("utf-8", "replace"))
        rows = io.StringIO(result.stdout.decode("utf-8", "surrogateescape"), newline="")
        for row in csv.reader(rows):
            totals[files[row[6]]] += int(row[1])
    return totals

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, default=Path.cwd())
    parser.add_argument("--limit", type=int, default=30)
    args = parser.parse_args()
    tool = shutil.which("lizard")
    if not tool:
        parser.error("lizard is not installed; report that measurement is unavailable")
    changes = churn(args.repo)
    totals = complexity(code_files(args.repo, (p for p, _ in changes.most_common())), tool)
    score = {path: changes[path] * total for path, total in totals.items()}
    for path in sorted(score, key=score.get, reverse=True)[:args.limit]:
        print(f"score={score[path]} changes={changes[path]} complexity={totals[path]} path={path!r}")

if __name__ == "__main__":
    main()
