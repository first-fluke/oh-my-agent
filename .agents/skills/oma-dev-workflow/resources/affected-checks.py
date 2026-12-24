#!/usr/bin/env python3
"""Run existing app checks for staged changes or a complete branch diff."""
import argparse
from pathlib import Path
import subprocess

APPS = ("web", "api", "mobile")
# Adapt each entry to applicable apps; absent required tasks must fail.
CHECK_APPS = {kind: APPS for kind in ("check", "lint", "typecheck", "test")}

def affected_apps(paths):
    """Unknown/shared/root paths conservatively affect every example app."""
    affected = set()
    for path in paths:
        parts = path.split("/")
        if len(parts) >= 3 and parts[0] == "apps" and parts[1] in APPS:
            affected.add(parts[1])
        else:
            return list(APPS)
    return [app for app in APPS if app in affected]

def changed_paths(repo, *, staged=False, base=None):
    def git(*args, check=True):
        return subprocess.run(["git", "-C", str(repo), *args], check=check, capture_output=True)
    # A moved file counts for the app that lost it and for the app that got it.
    diff = ["diff", "--name-only", "--no-renames", "-z"]
    if staged:
        found = git(*diff, "--cached").stdout
    else:
        if not base:
            return None # unknown base: run every app instead of silently skipping
        branch = git(*diff, f"{base}...HEAD", check=False)
        if branch.returncode:
            return None
        found = (branch.stdout + git(*diff, "HEAD").stdout
                 + git("ls-files", "--others", "--exclude-standard", "--full-name", "-z", ":/").stdout)
    return [p.decode("utf-8", "surrogateescape") for p in found.split(b"\0") if p]

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--kind", choices=tuple(CHECK_APPS), required=True)
    parser.add_argument("--staged", action="store_true")
    parser.add_argument("--base", help="PR target revision or configured target branch")
    parser.add_argument("--repo", type=Path, default=Path.cwd())
    parser.add_argument("--list", action="store_true", help="Print app names without running checks")
    args = parser.parse_args()
    paths = changed_paths(args.repo, staged=args.staged, base=args.base)
    apps = list(APPS) if paths is None else affected_apps(paths)
    apps = [app for app in apps if app in CHECK_APPS[args.kind]]
    failed = []
    for app in apps:
        if args.list:
            print(app)
        elif subprocess.run(["mise", "run", f"//apps/{app}:{args.kind}"], cwd=args.repo).returncode:
            failed.append(app)
    if failed:
        raise SystemExit(f"{args.kind} failed: {', '.join(failed)}")

if __name__ == "__main__":
    main()
