# S7 draft notes

## What I ran (Git Bash, Windows, PYTHONPATH=src)
- `python -B -m pytest -p no:cacheprovider -q tests/study/test_S7.py` -> exit 1
  (6 failed, 3 passed: e.g. 2y+364d gives "2 years", expected "3 years").
- `python -B -m pytest -p no:cacheprovider -q tests/test_time.py` -> exit 0 (387 passed).
- Before/after each check: `git status --porcelain --ignored` plus sha256 of the three
  declared inputs. Identical in both cases (no __pycache__ / .pytest_cache created).
- Sanity check of the repro (scratch copy under study-draft/, since deleted): a copy of
  src/ with `years = round(delta.days / 365)` inserted before the final multi-year return,
  run with PYTHONPATH pointing at the copy -> repro + tests/test_time.py: 396 passed.
  The fix itself was not written into the checkout.

## Uncertainties
- The task statement does not define the rounding rule. I assumed nearest-integer
  rounding of days/365 and avoided cases near .5 (e.g. 2y+183d) and the 1-2 year
  "1 year, N months" branch, so either round-half-up or banker's rounding, or
  month-based rounding, pass.
- Cases where rounding down still applies (2y+35d, 2y+100d, 5y+60d) are included as
  guards; they pass today, so they only constrain over-eager fixes.
- naturaltime is included because it delegates to naturaldelta; the "3 years ago"
  case assumes the fix lives in naturaldelta (as the task says).
- Suite scope: only tests/test_time.py (the module's existing test file), not the full
  suite. The repro imports `humanize` from src/ via PYTHONPATH ("child's check imports
  P's module"), so src/humanize/time.py is a declared input.
