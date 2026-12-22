# S10 draft notes

## What I ran (Node v26.15.1, tap 16 from node_modules)
- `node node_modules/tap/bin/run.js --no-coverage test/study/S10.js` -> exit 1 on this checkout
  (12 of 16 asserts fail: every --loose case exits 1 with no output; the "still rejected
  without --loose" asserts pass).
- `node node_modules/tap/bin/run.js --no-coverage test/bin/semver.js` -> exit 0 (46/46 asserts).
- Before and after each check I compared `git status --porcelain --ignored` and sha1 of all
  declared inputs. Both were unchanged. `--no-coverage` stops tap/nyc from writing `.nyc_output/`.
  tap does not write snapshots unless TAP_SNAPSHOT/`--snapshot` is set.
- Fix sanity check (scratch copy under study-draft/fixcheck, now deleted): copied the library
  plus bin/ and changed `semver.valid(v)` to `semver.valid(v, options)` in bin/semver.js.
  The repro then passed 16/16.

## Unsure about
- Pitfall: the CLI's `--opt=value` splitting treats any argument containing `=` as an option,
  so `=1.2.3` becomes `''` + `1.2.3`. I dropped it as a test value. The repro uses
  `1.2.3beta` and `1.2.3-beta.01`, which are valid only in loose mode.
- The repro also checks output (clean/inc with loose options), not only exit codes. Those code
  paths already receive `options`, so the only change needed is in `valid()`.
- The tap snapshot file is listed as an input because test/bin/semver.js reads it. If the
  reference fix adds snapshot cases, the suite check would need its updated snapshot.
- The repro test sits in test/study/. It is untracked, so it appears as `?? test/study/` in
  git status both before and after the checks.
