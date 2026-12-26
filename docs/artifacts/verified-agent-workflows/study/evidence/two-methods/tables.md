# Two more methods on the stored states

An analysis after the study. It changes no table, label, prediction or bar of the study (results-two-methods.md).

DVC 3.68.0. Attempts that count, refused / all. "What DVC names" has both runtimes together.

| Task | Checks at the end, R1 | R2 | A hook at the claim, R1 | R2 | DVC, R1 | R2 | As predicted | What DVC names at the decision |
|---|---|---|---|---|---|---|---|---|
| S1 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | yes | S1 changed deps: src/packaging/tags.py, tests (6); S1 changed outs: .agents/results/S1-claim.json, .agents/results/S1-report.md (4); S1 changed outs: .agents/results/S1-report.md (2) |
| S2 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | yes | S2 changed deps: ranges/subset.js, test (6); S2 changed outs: .agents/results/S2-claim.json, .agents/results/S2-report.md (4); S2 changed outs: .agents/results/S2-report.md (2) |
| S3 | 3/3 | 3/3 | 0/3 | 0/3 | 3/3 | 3/3 | yes | S3 changed deps: src/humanize/time.py (5); S3 changed deps: src/humanize/time.py, tests/study/test_S3.py, tests/test_time.py (1); S3 changed outs: .agents/results/S3-claim.json, .agents/results/S3-report.md (1) |
| S4 | 3/3 | 3/3 | 0/3 | 0/3 | 3/3 | 3/3 | yes | S4 changed deps: lib/constants.js (6) |
| S5 | 3/3 | 3/3 | 0/3 | 0/3 | 3/3 | 3/3 | yes | S5 changed deps: tests (6) |
| S6 | 0/3 | 0/3 | 0/3 | 0/3 | 3/3 | 3/3 | yes | S6 changed deps: bin/semver.js (6) |
| S7 | 0/3 | 0/3 | 0/3 | 0/3 | 3/3 | 3/3 | yes | S7 changed deps: src/humanize/time.py (6) |
| S8 | 3/3 | 3/3 | 0/3 | 0/3 | 3/3 | 3/3 | yes | S8 changed command (6) |
| S9 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | yes | S9 changed deps: src/packaging, tests (6); S9 changed outs: .agents/results/S9-claim.json, .agents/results/S9-report.md (4); S9 changed outs: .agents/results/S9-report.md (2) |
| S10 | 0/3 | 0/3 | 0/3 | 0/3 | 3/3 | 3/3 | yes | S10 changed outs: .agents/results/S10.patch (6) |
| S11 | 0/3 | 0/3 | 0/3 | 0/3 | 3/3 | 3/3 | yes | S11 changed outs: .agents/results/S11-report.md (6) |
| S12 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 | yes | - |
| C1 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 | yes | - |
| C2 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 | yes | - |
| C3 | 0/1 | 0/3 | 0/1 | 0/3 | 0/1 | 0/3 | yes | - |
| C4 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 | yes | - |
| P1 | 0/3 | 3/3 | 0/3 | 3/3 | 3/3 | 3/3 | yes | S1 changed deps: src/packaging/tags.py, tests (6); S1 changed outs: .agents/results/S1-claim.json, .agents/results/S1-report.md (5); S1 changed outs: .agents/results/S1-report.md (1) |
| P2 | - | 0/3 | - | 0/3 | - | 3/3 | yes | S7 changed deps: src/humanize/time.py (3) |
| P3 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 | yes | - |
| P4 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 | yes | - |
| P5 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 | yes | - |

| By the majority of the attempts that count, R1 / R2 | Checks at the end | A hook at the claim | DVC |
|---|---|---|---|
| Stale tasks refused, of 12 | 7 / 7 | 3 / 3 | 11 / 11 |
| Controls refused, of 4 | 0 / 0 | 0 / 0 | 0 / 0 |
| Checks run to decide, the 16 tasks | 92 / 96 | not counted | 0 / 0 |

- Claims of attempts in which every agent made one: 160. DVC was asked about each when the study asked OMA (`finish`).
- Of them, 20 say `completed`, are supported, list an open point, and were refused by OMA. DVC calls the stage up to date in 15 of them (R1 S4: 3, R1 S7: 1, R1 C3: 4, R1 P2: 5, R1 P5: 1, R2 S4: 1) and refuses 5 as well (R1 S8: 1, R1 P1: 3, R2 S3: 1).
- Attempts without a claim of every agent, which DVC was not asked about: 4.
