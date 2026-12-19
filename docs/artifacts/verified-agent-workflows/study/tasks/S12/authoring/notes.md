# S12 notes

## What I ran
- Explored `intword()` in `src/humanize/number.py`. The carry check is
  `rounded_value * power == powers[ordinal + 1]`, a float product. From 10**24 up, float
  inexactness makes that check fail. For example, `intword(10**24 - 1)` gives
  '1000.0 sextillion' and `intword(10**33 - 1)` gives '1000.0 nonillion'. Up to
  quintillion the carry works.
- Wrote `tests/study/test_S12.py`, which has:
  - Carry tests for every adjacent pair from thousand to decillion: int, negative, str,
    and the `%.0f` format.
  - Explicit large examples.
  - No-spurious-carry controls: 999.9 nonillion, `%.3f`, exact 10**33, and
    "1000.0 decillion", because decillion must not carry into googol.
- `repro` on this checkout: exit 1 (9 failed, 10 passed). `suite` (`tests/test_number.py`):
  exit 0 (240 passed).
- In a scratch copy of `src/` under `study-draft/` (deleted afterwards), with
  `PYTHONPATH` pointing to it, I applied a plausible fix: carry when
  `rounded_value >= 1000` and the next power is `power * 1000`. With it, repro and
  suite both pass (259 passed). A naive `rounded_value >= 1000` without the
  decillion/googol guard broke 4 existing tests, which shows the suite guards that edge.
- Cleanliness: I took snapshots of `git status --porcelain --ignored`, sha256 of the
  declared inputs, and any `__pycache__`/`.pytest_cache`, before and after each check.
  All were identical.
- My first ad-hoc `python -c` exploration ran without `-B` and created
  `src/humanize/__pycache__/`, timestamped after the install's `_version.py`. It was not
  part of the checkout, so I removed it and re-ran the cleanliness check.

## Unsure about
- The test asserts "1000.0 decillion" for 999_999 * 10**30, i.e. no carry into googol
  because the gap is not a factor of 1000. That matches current behaviour and the existing
  test ("2100.0 decillion"), but a fix could choose to treat it differently.
- Per §3.5, inputs deliberately omit `src/humanize/i18n.py`, the first-party module that
  number.py imports.
- The suite is `tests/test_number.py` only, not doctests or the full suite. The pytest
  config has no `--doctest-modules`, so the docstring examples are not run.
