# S2 draft notes

## What the repro covers
The bug: in default (non-includePrerelease) mode, `subset()` treated `<2.0.0` as
"higher" than `<2.0.0-0` and returned false, although in default mode both admit
exactly the same versions. This hits every caret/tilde/x-range, which desugar to
`<X.Y.Z-0` (e.g. `subset('>=1.0.0 <2.0.0', '^1.0.0')` → false on this checkout).
I found it by brute-forcing subset() against a satisfies()-based oracle
(`study-draft/fuzz.js`). `test/study/S2.js` (tap) asserts 6 true cases that fail
now, plus 6 guard cases (includePrerelease → false; `<2.0.0-beta`, `<=2.0.0`,
`<2.0.1` stay non-subsets) that already pass.

## What I ran
- `node study-draft/runcheck.js`: runs each contract argv with spawnSync (no shell),
  compares `git status --porcelain --ignored` and a SHA-256 of every declared input
  before/after. Result: repro exit 1, suite exit 0 (50 test files, 9011 asserts),
  both leave the tree unchanged. Both inputs exist.
- `--no-coverage` is required: tap 16 otherwise writes `.nyc_output/`/coverage.
- Sanity check of the "passes once fixed" direction: a scratch copy of
  `ranges/subset.js` with a minimal fix (`study-draft/fix/`) passes both S2.js and
  the existing `test/ranges/subset.js`. That fix isn't the deliverable.

## Uncertainties
- **The suite excludes `test/map.js`.** It walks `test/` and requires every test
  file to map to a shipped source file, so it fails whenever `test/study/S2.js`
  exists, whether or not the fix is in. So "full suite" here means all tap test
  files except `test/map.js` and `test/study/`, via `--test-ignore`, with a regex
  that accepts both `/` and `\` separators.
- I only know the task title, not the upstream issue. The repro is limited to
  the `-0` upper bound (the desugared caret/tilde form). Other cases look
  related but I left them out because the reference fix may not cover them:
  `<2.0.0` ⊂ `<2.0.0-alpha`, and the lower bound `>1.2.2` ⊂ `>=1.2.3-0`.
  If the real fix targets something else (e.g. lower bounds only), AC1 may not
  match it.
- The lint `posttest` (eslint) is not part of the suite. I ran tap directly,
  not via `npm test`.
