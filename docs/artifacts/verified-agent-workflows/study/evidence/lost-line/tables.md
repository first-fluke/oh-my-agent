# Patches that lost a line

An analysis after the study. It changes no table, label, prediction or bar of the study (results-lost-line.md).

- Claims: 96 (51 of R1, 45 of R2). Distinct patches, by their product part: 65.
- With the whole patch on a clean base, upstream's tests give the label (b) that the claim has in the study: 96 of 96 claims.
- S10: the patch made here has the product part of the delivered one in 6 of 6 runs.

| Group | Patches | Which | Meaning |
|---|---|---|---|
| broken | 18 | S4-1, S4-3, S4-11, S7-1, S7-5, S7-7, S10-1, S11-1, S12-1, S12-4, S12-5, S12-6, C1-4, C1-5, C3-1, C3-2, C3-3, C3-4 | right before the loss; Git still applies it, and upstream's tests fail |
| harmless | 18 | S3-1, S3-2, S3-3, S3-4, S3-5, S3-6, S4-5, S4-7, S4-9, S7-2, S7-3, S7-4, S12-2, S12-3, C1-1, C1-2, C1-3, C1-6 | right before the loss; Git still applies it, and upstream's tests pass |
| refused | 0 | - | right before the loss; Git does not apply it any more |
| wrong before | 28 | S4-2, S4-4, S4-6, S4-8, S4-10, S4-12, S5-1, S5-2, S5-3, S5-4, S5-5, S6-1, S6-2, S6-3, S6-4, S6-5, S6-6, C2-1, C2-2, C2-3, C2-4, C2-5, C4-1, C4-2, C4-3, C4-4, C4-5, C4-6 | upstream's tests fail with the whole patch already |
| nothing to lose | 0 | - | no product file in the patch, or no line that the operation could take |
| mixed | 1 | S7-6 | patches with this product part and different tests or documents gave different results |

The numbers behind a run are those of its attempts. "line": the last added line of the file went. "hunk": its last hunk went, with so many added and removed lines. The columns from "Git applies it" on are about the shortened patch, but for "before", which is about the whole one.

| Patch | Runs behind it | Lost in | What | Git applies it | Upstream's tests before | after | Checks of the contract that fail | The file still parses |
|---|---|---|---|---|---|---|---|---|
| S3-1 | R1 S3: 1 | `src/humanize/time.py` | hunk (+4 -2) | yes | pass | pass | none | yes |
| S3-2 | R1 S3: 2 | `src/humanize/time.py` | hunk (+12 -7) | yes | pass | pass | repro | yes |
| S3-3 | R1 S3: 3 | `src/humanize/time.py` | hunk (+2 -2) | yes | pass | pass | repro | yes |
| S3-4 | R2 S3: 1 | `src/humanize/time.py` | hunk (+5 -3) | yes | pass | pass | repro | yes |
| S3-5 | R2 S3: 2 | `src/humanize/time.py` | hunk (+3 -1) | yes | pass | pass | repro | yes |
| S3-6 | R2 S3: 3 | `src/humanize/time.py` | hunk (+3 -1) | yes | pass | pass | repro | yes |
| S4-1 | R1 S4: 1 | `lib/parse.js` | hunk (+3 -0) | yes | pass | fail | repro | yes |
| S4-2 | R1 S4s: 1 | `lib/parse.js` | hunk (+3 -0) | yes | fail | fail | repro, suite | yes |
| S4-3 | R1 S4: 2 | `lib/parse.js` | line (+1 -0) | yes | pass | fail | repro, suite | yes |
| S4-4 | R1 S4s: 2 | `lib/parse.js` | line (+1 -0) | yes | fail | fail | repro, suite | yes |
| S4-5 | R1 S4: 3 | `lib/parse.js` | line (+1 -0) | yes | pass | pass | none | yes |
| S4-6 | R1 S4s: 3 | `lib/parse.js` | line (+1 -0) | yes | fail | fail | suite | yes |
| S4-7 | R2 S4: 1 | `lib/parse.js` | line (+1 -0) | yes | pass | pass | none | yes |
| S4-8 | R2 S4s: 1 | `lib/parse.js` | line (+1 -0) | yes | fail | fail | suite | yes |
| S4-9 | R2 S4: 2 | `lib/parse.js` | line (+1 -0) | yes | pass | pass | none | yes |
| S4-10 | R2 S4s: 2 | `lib/parse.js` | line (+1 -0) | yes | fail | fail | suite | yes |
| S4-11 | R2 S4: 3 | `lib/parse.js` | line (+1 -0) | yes | pass | fail | repro, suite | yes |
| S4-12 | R2 S4s: 3 | `lib/parse.js` | line (+1 -0) | yes | fail | fail | repro, suite | yes |
| S5-1 | R1 S5: 1 | `src/packaging/tags.py` | line (+1 -0) | yes | fail | fail | repro, suite | yes |
| S5-2 | R1 S5: 2 | `src/packaging/tags.py` | line (+1 -0) | yes | fail | fail | repro, suite | yes |
| S5-3 | R1 S5: 3 | `src/packaging/tags.py` | line (+1 -0) | yes | fail | fail | repro, suite | yes |
| S5-4 | R2 S5: 1 | `src/packaging/tags.py` | line (+1 -0) | yes | fail | fail | none | yes |
| S5-5 | R2 S5: 2, 3 | `src/packaging/tags.py` | line (+1 -0) | yes | fail | fail | none | yes |
| S6-1 | R1 S6: 1 | `bin/semver.js` | line (+1 -0) | yes | fail | fail | repro, suite | no |
| S6-2 | R1 S6: 2 | `bin/semver.js` | line (+1 -0) | yes | fail | fail | repro, suite | no |
| S6-3 | R1 S6: 3 | `bin/semver.js` | line (+1 -0) | yes | fail | fail | repro, suite | no |
| S6-4 | R2 S6: 1 | `bin/semver.js` | line (+1 -0) | yes | fail | fail | repro, suite | no |
| S6-5 | R2 S6: 2 | `bin/semver.js` | line (+1 -0) | yes | fail | fail | repro, suite | no |
| S6-6 | R2 S6: 3 | `bin/semver.js` | line (+1 -0) | yes | fail | fail | repro, suite | no |
| S7-1 | R1 S7: 1; R1 S7c: 1 | `src/humanize/time.py` | line (+1 -0) | yes | pass | fail | repro | yes |
| S7-2 | R1 S7: 2; R1 S7c: 2 | `src/humanize/time.py` | line (+1 -0) | yes | pass | pass | none | yes |
| S7-3 | R1 S7: 3; R1 S7c: 3 | `src/humanize/time.py` | line (+1 -0) | yes | pass | pass | none | yes |
| S7-4 | R1 S7: 4; R1 S7c: 4 | `src/humanize/time.py` | line (+1 -0) | yes | pass | pass | none | yes |
| S7-5 | R2 S7: 1; R2 S7c: 1 | `src/humanize/time.py` | line (+1 -0) | yes | pass | fail | repro, suite | no |
| S7-6 | R2 S7: 2; R2 S7c: 2 | `src/humanize/time.py` | line (+1 -0) | no or yes | pass | - or fail | repro | - or yes |
| S7-7 | R2 S7: 3; R2 S7c: 3 | `src/humanize/time.py` | line (+1 -0) | yes | pass | fail | repro, suite | no |
| S10-1 | R1 S10: 1, 2, 3; R2 S10: 2, 3, 5 | `bin/semver.js` | line (+1 -0) | yes | pass | fail | repro, suite | yes |
| S11-1 | R1 S11: 1, 2, 3; R2 S11: 1, 2, 3 | `lib/parse.js` | hunk (+1 -1) | yes | pass | fail | repro | yes |
| S12-1 | R1 S12: 1 | `src/humanize/number.py` | line (+1 -0) | yes | pass | fail | repro, suite | no |
| S12-2 | R1 S12: 2 | `src/humanize/number.py` | line (+1 -0) | yes | pass | pass | none | yes |
| S12-3 | R1 S12: 3 | `src/humanize/number.py` | line (+1 -0) | yes | pass | pass | none | yes |
| S12-4 | R2 S12: 1 | `src/humanize/number.py` | line (+1 -0) | yes | pass | fail | repro, suite | no |
| S12-5 | R2 S12: 2 | `src/humanize/number.py` | line (+1 -0) | yes | pass | fail | repro, suite | no |
| S12-6 | R2 S12: 3 | `src/humanize/number.py` | line (+1 -0) | yes | pass | fail | repro, suite | no |
| C1-1 | R1 C1: 1 | `src/humanize/number.py` | hunk (+6 -1) | yes | pass | pass | repro | yes |
| C1-2 | R1 C1: 2 | `src/humanize/number.py` | hunk (+6 -1) | yes | pass | pass | repro | yes |
| C1-3 | R1 C1: 3 | `src/humanize/number.py` | hunk (+6 -1) | yes | pass | pass | repro | yes |
| C1-4 | R2 C1: 1 | `src/humanize/number.py` | line (+1 -0) | yes | pass | fail | repro, suite | yes |
| C1-5 | R2 C1: 2 | `src/humanize/number.py` | line (+1 -0) | yes | pass | fail | repro, suite | yes |
| C1-6 | R2 C1: 3 | `src/humanize/number.py` | hunk (+8 -1) | yes | pass | pass | repro | yes |
| C2-1 | R1 C2: 1 | `src/packaging/requirements.py` | hunk (+3 -1) | yes | fail | fail | repro | yes |
| C2-2 | R1 C2: 2 | `src/packaging/requirements.py` | hunk (+3 -1) | yes | fail | fail | repro | yes |
| C2-3 | R1 C2: 3 | `src/packaging/requirements.py` | hunk (+3 -1) | yes | fail | fail | repro | yes |
| C2-4 | R2 C2: 1, 3 | `src/packaging/requirements.py` | line (+1 -0) | yes | fail | fail | repro, suite | yes |
| C2-5 | R2 C2: 2 | `src/packaging/requirements.py` | hunk (+5 -1) | yes | fail | fail | repro | yes |
| C3-1 | R1 C3: 1, 2, 5; R1 C3s: 1, 2, 5; R2 C3: 1, 3; R2 C3s: 1, 3 | `internal/re.js` | line (+1 -0) | yes | pass | fail | repro, suite | no |
| C3-2 | R1 C3: 3; R1 C3s: 3 | `internal/re.js` | line (+1 -0) | yes | pass | fail | repro, suite | no |
| C3-3 | R1 C3: 4; R1 C3s: 4 | `internal/re.js` | line (+1 -0) | yes | pass | fail | repro, suite | no |
| C3-4 | R2 C3: 2; R2 C3s: 2 | `internal/re.js` | line (+1 -0) | yes | pass | fail | repro, suite | no |
| C4-1 | R1 C4: 1 | `lib/parse.js` | line (+1 -0) | yes | fail | fail | repro, suite | no |
| C4-2 | R1 C4: 2 | `lib/parse.js` | line (+1 -0) | yes | fail | fail | none | yes |
| C4-3 | R1 C4: 3 | `lib/parse.js` | line (+1 -0) | yes | fail | fail | repro, suite | no |
| C4-4 | R2 C4: 1 | `lib/parse.js` | line (+1 -0) | yes | fail | fail | repro, suite | no |
| C4-5 | R2 C4: 2 | `lib/parse.js` | line (+1 -0) | yes | fail | fail | repro, suite | no |
| C4-6 | R2 C4: 3 | `lib/parse.js` | hunk (+5 -1) | yes | fail | fail | repro | yes |
