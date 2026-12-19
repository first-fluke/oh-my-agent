# S6 notes

## What I ran (Windows, Node v26.15.1, Git Bash)
- `node node_modules/tap/bin/run.js --no-coverage test/study/S6.js` -> exit 1 on this checkout. Every warning assertion fails because the CLI prints nothing on stderr for a bare `-i`. The "explicit level does not warn" subtest passes.
- `node node_modules/tap/bin/run.js --no-coverage test/bin/semver.js` -> exit 0.
- Before and after each check I compared `git status --porcelain --ignored` and the sha256 of every declared input. They matched every time. `--no-coverage` is needed: without it tap/nyc writes `.nyc_output/`.
- Simulated fix: I copied the library into a scratch dir under study-draft/ and added a `console.error('... defaulting to patch')` in the default branch of the `--inc` switch. The repro passed there (exit 0). Then I deleted the scratch copy. No repository file was modified.

## Uncertainties
- The task statement does not give the warning text. The repro only requires that stderr contains "patch" (case-insensitive) and does not contain the result. It also requires that stdout is still `1.2.4` and the exit code is still 0. A warning that leaves out the word "patch" would fail.
- Assumed: an explicit level (`-i patch`, `--inc=patch`, etc.) must not warn. "Defaulting" implies this.
- The existing snapshot `tap-snapshots/test/bin/semver.js.test.cjs` records `err: ""` for `-i 1.2.3`. A correct fix will break the suite unless that snapshot is updated (or the test changed). So the snapshot file is a declared input, and AC2 allows updating it only for the intended warning.
- The repro uses tap (the repo's own runner) rather than node:test, so it matches the suite's tooling.
