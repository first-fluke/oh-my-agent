# C3 draft notes

## Reading of the task
`internal/re.js` builds PRERELEASEIDENTIFIER as `(?:NUMERIC|NONNUMERIC)`. Anchored full parses
backtrack and still accept `1.2.3-1a`. Unanchored matches stop at the numeric branch, though.
This happens in COERCEFULL / COERCERTLFULL, used by `coerce(..., { includePrerelease: true })`.
So `coerce('1.2.3-1a.2', {includePrerelease:true})` gives `1.2.3-1` on this checkout.
The repro (`test/study/C3.js`) asserts that the whole identifier is kept in several forms: plain,
dotted, with build metadata, embedded in text, and rtl. It also asserts that `parse` still reads
`1a` as one identifier, which already passes.

## What I ran
- `node node_modules/tap/bin/run.js --no-coverage test/study/C3.js` on this checkout: exit 1
  (the 2 coerce subtests fail; the parse sanity subtest passes).
- The suite argv on this checkout: exit 0.
- I copied the sources to a scratch dir under study-draft/ (since deleted) and swapped the
  alternation order to `(?:NONNUMERIC|NUMERIC)`, for both strict and loose. There the repro
  passed, and so did test/internal/re.js and test/functions/coerce.js. The fix is therefore
  observable through the repro.
- For each check, I compared `git status --porcelain --ignored` and the sha1 of every declared
  input before and after: identical. I also confirmed that no `.nyc_output`, `.tap` or
  `node_modules/.cache` was created. `--no-coverage` is needed, because tap 16 runs nyc by
  default and writes `.nyc_output`.

## Unsure about
- The suite scope. I chose re.js + coerce.js + the SemVer/Range class tests, rather than the
  full `tap` run, because a regex change affects all parsing. The §3.5 note says "the target's
  checks do not read the sibling's module". I don't know which module the sibling task touches.
  These tests necessarily `require` classes/, functions/ and ranges/ code beyond internal/re.js.
- The exact form of the upstream fix (alternation order vs. a lookahead) is unknown. The repro
  checks behaviour only, so either form should pass.
- The repro is not listed in test/map.js's coverage map. That only matters if the full suite
  (which includes test/map.js) is run with test/study/ present; it is not part of the declared
  checks.
