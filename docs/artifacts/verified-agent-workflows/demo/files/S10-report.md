# S10 report
Root cause: bin/semver.js filtered input versions with `semver.valid(v)` without passing the parsed CLI options, so `-l/--loose` never applied to validation and loosely-valid versions (e.g. `1.2.3beta`) were dropped.

Fix: call `semver.valid(v, options)`. Updated the two snapshot entries in tap-snapshots/test/bin/semver.js.test.cjs that use `-l` and now also print the loose version (`1.2.3-foo`, `2.0.0-asdf`).

Checks: repro (test/study/S10.js) and suite (test/bin/semver.js) both pass via `oma agent verify`.
