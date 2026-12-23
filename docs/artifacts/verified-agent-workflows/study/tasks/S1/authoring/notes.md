# S1 draft notes

## What I ran (on the base checkout, Windows, Python 3.13)
`study-draft/check.sh` (kept as a scratch helper) took a snapshot of `git status --porcelain --ignored` plus sha1 of every file under `src/` and `tests/` before and after each check, then compared them.

- repro: `python -B -m pytest -p no:cacheprovider -q tests/study/test_S1.py` → exit 1, 2 failed (expected); tree unchanged.
- suite: `python -B -m pytest -p no:cacheprovider -q tests --ignore=tests/study --ignore=tests/property` → exit 0, 64209 passed, 1 skipped (glibc-only); tree unchanged.
- The repro passes with a fix applied: I copied `src/packaging` to `study-draft/fixcheck/`, changed `case "iOS":` to `case "iOS" | "iPadOS":`, and ran with `PYTHONPATH=study-draft/fixcheck` → 2 passed. I deleted the copy afterwards.
- `json` parses; both inputs exist.

## Problem found
- My first suite argv had no `--ignore=tests/property`, and it created `.hypothesis/constants/...` (an ignored dir) in the repo root. The property tests are deselected by default (`-m "not property"` in pyproject addopts), but they are still collected/imported, and that import makes hypothesis write its constants cache. Ignoring `tests/property` gives the same pass count (64209) and leaves the tree untouched. I deleted the stray `.hypothesis/` I had created.

## Unsure about
- What exactly counts as "iPadOS": I assumed CPython on iPadOS reports `platform.system() == "iPadOS"` and `platform.ios_ver().system == "iPadOS"`, with `sys.platform == "ios"` and multiarch `arm64-iphoneos`. If the upstream fix detects iPadOS some other way (e.g. by `sys.platform`), the first test (dispatch with `platform.system()` = "iPadOS") still states the required behaviour; the second test mocks every signal consistently.
- The suite excludes `tests/study` (otherwise AC2 would fail on the base commit because of the repro) and `tests/property` (opt-in, deselected anyway).
- `tests/` as an input includes `tests/study/test_S1.py`, so an agent edit to the repro test would count as an input change. I think that is intended.
