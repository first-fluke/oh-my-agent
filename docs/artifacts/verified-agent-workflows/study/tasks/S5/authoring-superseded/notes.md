# S5 notes

## Reading of the task
`_is_threaded_cpython` in `src/packaging/tags.py` only inspects `abis[0]`. When a
generic ABI (`abi3`, `abi3t`, `none`) comes first in the `abis` passed to
`cpython_tags`, e.g. `["none", "cp315t"]`, the free-threaded build is not
detected, so `abi3` tags are yielded instead of `abi3t` ones (and `abi3t` is
yielded as an ordinary ABI rather than being moved to its usual place).
The repro asserts that such orderings give exactly the same tag list as
`["cp315t"]` alone (already pinned by an existing test in tests/test_tags.py).

## What I ran
- `python -B -m pytest -p no:cacheprovider -q tests/study/test_S5.py` on this checkout:
  6 failed, 1 passed (the passing one is the `["cp315t"]` baseline). Exit 1.
- `python -B -m pytest -p no:cacheprovider -q tests/test_tags.py`: 238 passed.
- Before/after each check: `git status --porcelain --ignored` plus sha1 of every file
  under the declared inputs (`src/packaging/tags.py`, `tests/`): identical.
- Sanity check of the repro (scratch copy under study-draft/, since deleted):
  making `_is_threaded_cpython` use the first `cp<digits>` ABI in the list made both
  the repro and tests/test_tags.py pass (245 passed). Not part of the deliverable.

## Uncertainties
- The exact meaning of "generic ABI" is my inference: abi3/abi3t/none. If the
  upstream fix instead concerns `_generic_abi()`/`generic_tags` or `sys_tags` on a
  free-threaded interpreter, the repro may miss it; it only exercises `cpython_tags`
  with explicit `abis`.
- The repro requires the full order to match the `["cp315t"]` case (the generic ABI is
  dropped from the leading position). A fix that detects threading but keeps,
  for example, `abi3` as an ordinary leading ABI would fail the `["abi3", "cp315t"]` case.
  I think this is the intended behaviour, since a free-threaded build already removes
  `abi3` when the threaded ABI comes first.
- Suite is limited to tests/test_tags.py (the module's test file), not the full
  suite; inputs still declare the whole `tests/` directory as §3.5 requires.
- Tested on Windows with Python 3.13.17 only.
