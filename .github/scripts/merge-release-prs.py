"""Squash-merge the open release pull requests that take back no other work.

Release Please reads the version files and commits them on top of main a few
minutes later. When main moves in between, the release commit holds the old
text of those files and removes what was merged. A good release turns one
version into one other, and one date into one other, and changes nothing else.

    merge-release-prs.py                    merge, or make a release again
    merge-release-prs.py --check NUMBER...  only say which pass; changes nothing

Needs gh, GH_REPO, and for a merge GITHUB_SHA, the commit this run started on.
"""

import difflib
import json
import os
import re
import subprocess
import sys
import time

VERSION = re.compile(
    r"[0-9]+\.[0-9]+\.[0-9]+"
    r"(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?"
    r"(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?"
)
DATE = re.compile(r"[0-9]{4}-[0-9]{2}-[0-9]{2}")

MOVED = ("Closed without a merge because main moved while this release was made, "
         "so Release Please makes it again.")
CONFLICT = ("Closed without a merge because it conflicts with main, "
            "so Release Please makes it again.")


def gh(*args, check=True):
    result = subprocess.run(["gh", *args], capture_output=True, text=True,
                            encoding="utf-8", errors="replace")
    if check and result.returncode:
        raise RuntimeError(f"gh {' '.join(args)}: exit {result.returncode}: {result.stderr.strip()}")
    return result


def changed_lines(diff):
    """The removed and the added lines of each file, without any CHANGELOG.md."""
    files = {}
    current = None
    in_hunk = False
    for line in diff.split("\n"):
        if line.startswith("diff --git "):
            in_hunk = False
            names = re.fullmatch(r"diff --git a/(.+) b/(.+)", line)
            sides = names.groups() if names else (line,)
            changelog = all(side.split("/")[-1] == "CHANGELOG.md" for side in sides)
            current = None if changelog else files.setdefault(sides[-1], ([], []))
        elif line.startswith("@@"):
            in_hunk = True
        elif in_hunk and current and line.startswith(("-", "+")):
            current[line.startswith("+")].append(line[1:])
    return files


def other_changes(diff):
    """What the diff changes besides its version and date, ready to print."""
    report = []
    # (old, new) -> the lines that make that change.
    versions, dates = {}, {}
    for path, (removed, added) in changed_lines(diff).items():
        before, after = ([VERSION.sub("X", DATE.sub("D", line)) for line in side]
                         for side in (removed, added))
        if before != after:
            report.append(path)
            matcher = difflib.SequenceMatcher(None, before, after, autojunk=False)
            for tag, start, end, new_start, new_end in matcher.get_opcodes():
                if tag != "equal":
                    report += [f"  - {line}" for line in removed[start:end]]
                    report += [f"  + {line}" for line in added[new_start:new_end]]
            continue
        for old, new in zip(removed, added):
            for found, values in ((versions, lambda line: VERSION.findall(DATE.sub("D", line))),
                                  (dates, DATE.findall)):
                for pair in zip(values(old), values(new)):
                    if pair[0] != pair[1]:
                        found.setdefault(pair, []).append((path, old, new))
    # A dependency taken back looks like a release line. It is a second pair.
    for found in (versions, dates):
        if len(found) < 2:
            continue
        others = sorted(found.values(), key=len, reverse=True)
        # The most frequent pair is the release. On a tie nothing tells which.
        if len(others[0]) > len(others[1]):
            others = others[1:]
        for path, old, new in (entry for entries in others for entry in entries):
            report += [path, f"  - {old}", f"  + {new}"]
    return report


def diff_of(repo, number):
    return gh("pr", "diff", number, "--repo", repo, "--color", "never").stdout


def view(repo, number):
    return json.loads(gh("pr", "view", number, "--repo", repo,
                         "--json", "state,mergeable,headRefOid").stdout)


def view_after_failed_merge(repo, number):
    """GitHub answers UNKNOWN for a moment after main has changed."""
    for _ in range(10):
        pr = view(repo, number)
        if pr["state"] != "OPEN" or pr["mergeable"] != "UNKNOWN":
            break
        time.sleep(float(os.environ.get("MERGEABLE_WAIT_SECONDS", "3")))
    return pr


def parent_of_release(repo, number):
    # `gh api` has no --repo; its path names the repository. The first commit of
    # the pull request is the one Release Please made.
    return gh("api", f"repos/{repo}/pulls/{number}/commits",
              "--jq", ".[0].parents[0].sha").stdout.strip()


def close_to_make_again(repo, number, reason):
    print(f"::warning title=Release made again::PR #{number}: {reason}")
    result = gh("pr", "close", number, "--repo", repo, "--comment", reason,
                "--delete-branch", check=False)
    if result.returncode:
        if view(repo, number)["state"] != "CLOSED":
            raise RuntimeError(f"Failed to close release PR #{number}: {result.stderr.strip()}")
        print(f"PR #{number} is closed, but its branch stayed: {result.stderr.strip()}")
    return "again"


def merge_one(repo, sha, number):
    """Returns "merged", "again", "blocked", or None when there is nothing to do."""
    pr = view(repo, number)
    if pr["state"] != "OPEN":
        return "merged" if pr["state"] == "MERGED" else None

    other = other_changes(diff_of(repo, number))
    if other:
        if parent_of_release(repo, number) != sha:
            return close_to_make_again(repo, number, MOVED)
        # Made on the commit this run started on, so main did not move. Making
        # it again would give the same result, run after run.
        print(f"::error title=Release changes more than its version::PR #{number} was not merged. "
              "A person has to look at these lines.")
        print("\n".join(other))
        return "blocked"
    if pr["mergeable"] == "CONFLICTING":
        return close_to_make_again(repo, number, CONFLICT)

    print(f"Squash-merging release PR #{number}")
    result = gh("pr", "merge", number, "--repo", repo, "--squash", "--delete-branch",
                "--match-head-commit", pr["headRefOid"], check=False)
    if result.returncode == 0:
        return "merged"
    pr = view_after_failed_merge(repo, number)
    if pr["state"] == "MERGED":
        return "merged"
    if pr["mergeable"] == "CONFLICTING":
        return close_to_make_again(repo, number, CONFLICT)
    raise RuntimeError(f"Failed to merge release PR #{number} (state: {pr['state']}): "
                       f"{result.stderr.strip()}")


def merge_all(repo, sha):
    numbers = gh("pr", "list", "--repo", repo, "--label", "autorelease: pending",
                 "--state", "open", "--json", "number", "--jq", ".[].number").stdout.split()
    if not numbers:
        print("No pending release pull requests")
    results = []
    try:
        for number in numbers:
            results.append(merge_one(repo, sha, number))
    finally:
        # Also after a failure: what was merged still has to be tagged.
        if output := os.environ.get("GITHUB_OUTPUT"):
            dispatch = "true" if {"merged", "again"} & set(results) else "false"
            with open(output, "a", encoding="utf-8") as file:
                file.write(f"dispatch={dispatch}\n")
    return 1 if "blocked" in results else 0


def check(repo, numbers):
    failed = False
    for number in numbers:
        other = other_changes(diff_of(repo, number))
        failed = failed or bool(other)
        print(f"PR #{number}: {'changes more than' if other else 'changes only'} its version and date")
        if other:
            print("\n".join(other))
    return 1 if failed else 0


def main(args):
    repo = os.environ["GH_REPO"]
    if args[:1] == ["--check"] and len(args) > 1:
        return check(repo, args[1:])
    if args:
        raise SystemExit("usage: merge-release-prs.py [--check NUMBER...]")
    return merge_all(repo, os.environ["GITHUB_SHA"])


if __name__ == "__main__":
    sys.stdout.reconfigure(line_buffering=True, errors="replace")
    sys.exit(main(sys.argv[1:]))
