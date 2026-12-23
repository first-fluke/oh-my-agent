# C2 draft notes

## What I ran
- Confirmed the current parser output (message/source/span of the chained
  `ParserSyntaxError`) for each input used in `tests/study/test_C2.py`.
- `python -B -m pytest -p no:cacheprovider -q tests/study/test_C2.py` -> 5 failed
  (exit 1), all `AttributeError: 'InvalidRequirement'/'InvalidMarker' object has
  no attribute 'message'`.
- `python -B -m pytest -p no:cacheprovider -q tests/test_requirements.py tests/test_markers.py tests/test_tokenizer.py`
  -> 7935 passed (exit 0).
- Before/after each check, compared `git status --porcelain --ignored` and sha256
  of every declared input: identical (no caches or `__pycache__` written).
- Sanity check: in a throwaway copy of `src/packaging` under `study-draft/` (since
  deleted), added `message`/`source`/`span` attributes to the two exceptions;
  with `PYTHONPATH` pointing to it the repro test and the module tests all passed.

## Uncertainties
- The task statement does not name the attributes. I assumed they mirror
  `ParserSyntaxError` (`message`, `source`, `span`). If the upstream change uses
  different names (e.g. a single `.error` attribute, or `.position`), the repro
  test would reject a valid implementation.
- `span` is compared via `tuple(...)` so a list or tuple both pass.
- The test also requires `str(exc)` to stay equal to the parser error's rendering
  (and that the exception still chains it via `__cause__`); I believe this is
  preserved by any reasonable implementation.
- Behaviour for non-syntax failures (e.g. an invalid specifier wrapped as
  `InvalidRequirement`) is not tested, as the statement does not specify it.
- Suite scope: requirements, markers and tokenizer modules (the "module tests");
  the full suite was not declared.
