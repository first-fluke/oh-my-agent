# S9 draft notes

## How I read the task
"Defer formatting parse exception messages". On this checkout, `Requirement.__init__`
and `Marker.__init__` call `str(e)` on the `ParserSyntaxError` when they re-raise it as
`InvalidRequirement` / `InvalidMarker`. That call builds the full display text (message,
source line, `~~~^` marker) every time parsing fails, even when the caller never shows
the error. The repro checks that raising does not call `ParserSyntaxError.__str__` (it
patches that method to count calls). It also checks that `str(exc)` still gives the same
three-line text afterwards, and that `message`/`source`/`span` and pickling are kept.
There are four cases: two requirement errors and two marker errors.

## What I ran
- `repro` on this checkout: the 4 deferral cases fail at the `format_calls == []`
  assertion. The 2 manual-construction cases pass.
- Sanity check of the test: I copied `src/packaging` into `study-draft/scratch` and added
  a rough fix there (lazy `__str__` on InvalidRequirement/InvalidMarker, and no `str(e)`
  in the constructors). Then I ran repro + test_requirements + test_markers with
  `PYTHONPATH` set to the copy: all 7928 tests passed. I deleted the scratch copy afterwards.
- `suite` on this checkout: 64191 passed, 1 skipped, 446 deselected (property tests are
  deselected by the pyproject addopts `-m`). Exit code 0.
- Tree identity: I compared `git status --porcelain --ignored` plus sha1 of every file
  under src/ and tests/ before and after each check. Both were identical.

## Argv adjustment
Without `-p no:hypothesispytest`, the hypothesis pytest plugin creates an ignored
`.hypothesis/` directory at the repo root, even for the repro run. I saw this in a first
run and removed the directory afterwards. Disabling the plugin stops this. The property
tests are deselected by default anyway, so nothing is lost.

## Unsure about
- The test assumes the formatting goes through `ParserSyntaxError.__str__`, or through
  code that does not call it while raising. A fix that moved eager formatting into a
  different helper would not be caught. A fix that changed the display text itself would
  fail the `str(exc)` equality check, but I take that text as existing behaviour.
- The upstream fix might also defer other things, such as the f-string in
  `Tokenizer.expect`. The repro does not check those.
- `inputs` covers all of `src/packaging` and `tests`, because the suite is the full suite.
