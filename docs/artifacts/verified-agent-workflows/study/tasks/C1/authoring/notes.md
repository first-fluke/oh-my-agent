# C1 draft notes

## What I ran
- Confirmed the bug: `intcomma(10**400)` raises `OverflowError: int too large to convert to float` (from `float(value)` in `src/humanize/number.py`).
- `python -B -m pytest -p no:cacheprovider -q tests/study/test_C1.py` -> 6 failed (OverflowError), as intended.
- `python -B -m pytest -p no:cacheprovider -q tests/test_number.py` -> 232 passed.
- Before/after each check: compared `git status --porcelain --ignored` and sha256 of all declared inputs (scratch files `before.txt`, `hash_before.txt` here). Identical for both checks.
- All declared inputs exist.

## Uncertainties
- Scope: the repro only covers `int` objects without `ndigits`. Strings of huge integers (`intcomma(str(10**400))` currently returns `'+Inf'`) and `intcomma(10**400, 2)` also misbehave, but the task statement says "large Python integers" and the expected output for these cases is not specified, so I left them out to avoid failing a valid fix.
- Expected output is `f"{value:,}"` (default locale), i.e. exact digits; assumed a fix must not lose precision via float.
- An earlier exploratory `python -c` (without `-B`) created `src/humanize/__pycache__/`; I removed it since it did not exist before my run (it is ignored and was not part of the checkout).
