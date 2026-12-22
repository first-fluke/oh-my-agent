# S3 draft notes

## What I ran
- Probed the current behaviour with `python -c` (naturaltime/precisedelta/naturaldelta on far-future
  datetimes and large negative timedeltas). On this checkout `naturaltime(datetime(9999,12,31))`,
  `naturaltime(..., when=datetime(2020,1,1))`, `naturaltime(timedelta(days=-2_000_000))` and
  `precisedelta(timedelta(days=-2_000_000))` all raise `OverflowError: date value out of range`
  (from `_abs_timedelta`'s `now + delta` or from `now - value` in `_date_and_delta`).
  `naturaldelta` on the same timedelta already works ("5,479 years"), which I used as the oracle.
- `python -B -m pytest -p no:cacheprovider -q tests/study/test_S3.py`: 9 failed, exit code 1 (all OverflowError).
- `python -B -m pytest -p no:cacheprovider -q tests/test_time.py`: 392 passed.
- `study-draft/simfix.py` monkeypatches a plausible fix in memory only (abs() instead of
  datetime arithmetic, and catching the overflow on `now - value`). Then repro + test_time.py
  give 401 passed. So the repro can pass and doesn't conflict with the existing suite.
- Ran `git status --porcelain --ignored` plus sha256 of every declared input before and after each check:
  identical.
- Mishap: my first diagnostic `python -c` runs were made without `-B` and created
  `src/humanize/__pycache__/`, which wasn't in the checkout. I deleted it; no tracked or pre-existing file was touched.

## What I'm unsure about
- What "far-future" covers. I tested future datetimes (year 5000, 9999, datetime.max) and large
  negative timedeltas, which the code reads as future. I did not test large positive timedeltas
  in precisedelta: they also overflow today (`now - value` falls before year 1), but that is "far past".
  A fix for the future case only would still pass the repro.
- I did not test numeric seconds so large that `timedelta()` itself overflows (e.g. -10**14).
  naturaldelta deliberately documents raising OverflowError for those, so they are out of scope.
- Exact strings: naturaltime with `when` must equal `naturaldelta(value - when) + " from now"`.
  Without `when`, it only has to end with " years from now". precisedelta must start with
  "5,479 years, 5 months". With minimum_unit="years" it must match `5,?479\.\d+ years` (today,
  float years are not run through intcomma, so I allow either form). A fix that changes the
  wording (e.g. clamping to a max-value message) would fail these tests.
- The relative-to-now tests depend on the wall clock. That's fine for any realistic date (years ≥ 5000).
- Declared inputs include the repro test itself, as well as the target file and its test file.
