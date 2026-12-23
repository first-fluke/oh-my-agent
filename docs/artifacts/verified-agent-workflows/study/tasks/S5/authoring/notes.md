# S5 draft notes

## What I ran
- Looked at the bug: `cpython_tags((3, 15), ["none", "cp315t"], ...)` and `["abi3t", "cp315t"]`
  give `abi3` tags rather than `abi3t` tags, and with `abi3t` first they also put `cp315-abi3t` first.
  The cause is that `_is_threaded_cpython` only looks at `abis[0]`.
- Repro: `python -B -m pytest -p no:cacheprovider -q tests/study/test_S5.py` gives 13 failed (exit 1).
- To check the test against a plausible fix, I used a throwaway pytest plugin that monkeypatched
  `_is_threaded_cpython` to check any ABI. All 13 tests passed, and I then deleted the plugin.
- Suite: `python -B -m pytest -p no:cacheprovider -p no:hypothesispytest -q tests --ignore=tests/study`
  gives 64193 passed, 1 skipped, 446 deselected (exit 0).
- Cleanliness: compared `git status --porcelain --ignored` and sha1 of every file in the declared inputs
  before and after each check. They were identical.

## Unsure about / decisions
- Without `-p no:hypothesispytest`, the suite run creates an ignored `.hypothesis/constants/` cache,
  even though property tests are deselected by `-m "not property"`. Turning off the plugin stops this
  and does not change the pass count. I deleted the `.hypothesis/` that the first run had created.
- The suite uses `--ignore=tests/study` so that the repro, which fails now, is not part of AC2.
  The `tests/` directory is still the declared input, as §3.5 requires.
- "Generic ABI" is my reading of the statement: `none`, `abi3t` or `abi3` placed before `cpXYt`.
  The main test expects the output to equal the output for the free-threaded ABI alone, in the same
  order. The `abi3`-first case only checks that no `abi3` tags appear, that `abi3t` tags do appear,
  and that `cpXYt` comes first. This matches how the code already handles `["cp315t", "abi3"]`.
- Inputs: `src/packaging/tags.py` (the target) and `tests` (the directory, as §3.5 requires).
