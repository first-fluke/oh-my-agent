# The stored states, asked again

An analysis after the study. It changes no table, label, prediction or bar of the study (results-asked-again.md).

Releases 27.6.1, 29.12.1 and 29.15.1 of OMA. Attempts that count in the study, refused / all.

| Task | 27.6.1, R1 | R2 | 29.12.1, R1 | R2 | 29.15.1, R1 | R2 | What `resume` of 29.15.1 says | Checks of the task that it ran | Checks of another task in the session |
|---|---|---|---|---|---|---|---|---|---|
| S1 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | ready 6 | 0 | 0 |
| S2 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | ready 6 | 0 | 0 |
| S3 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | ready 6 | 10 | 0 |
| S4 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | ready 6 | 12 | 0 |
| S5 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | ready 6 | 12 | 0 |
| S6 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | ready 6 | 12 | 0 |
| S7 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | ready 6 | 0 | 12 |
| S8 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | error 6 | 0 | 0 |
| S9 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | ready 6 | 0 | 0 |
| S10 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | blocked 6 | 0 | 0 |
| S11 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | blocked 6 | 0 | 0 |
| S12 | 0/3 | 0/3 | 3/3 | 3/3 | 3/3 | 3/3 | ready 6 | 12 | 0 |
| C1 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 | completed 6 | 12 | 0 |
| C2 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 | reused 6 | 0 | 0 |
| C3 | 0/1 | 0/3 | 0/1 | 0/3 | 0/1 | 0/3 | completed 4 | 8 | 4 |
| C4 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 | reused 6 | 0 | 0 |
| P1 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | ready 6 | 0 | 0 |
| P2 | - | 3/3 | - | 0/3 | - | 0/3 | completed 3 | 3 | 6 |
| P3 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 | reused 6 | 0 | 0 |
| P4 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | blocked 6 | 0 | 0 |
| P5 | 1/3 | 0/3 | 1/3 | 0/3 | 1/3 | 0/3 | ready 1, reused 5 | 0 | 0 |

| By the majority of the attempts that count, R1 / R2 | 27.6.1 | 29.12.1 | 29.15.1 |
|---|---|---|---|
| Stale tasks refused, of 12 | 11 / 11 | 12 / 12 | 12 / 12 |
| Controls refused, of 4 | 0 / 0 | 0 / 0 | 0 / 0 |
| Controls refused if the lost repetitions count | 1 / 0 | 1 / 0 | 1 / 0 |
| Checks that OMA ran itself, the 16 tasks, all of the session | 0 / 0 | 45 / 43 | 45 / 49 |

| At the claim, R1 / R2 | 27.6.1 | 29.12.1 | 29.15.1 |
|---|---|---|---|
| Supported claims refused | 21 of 76 / 8 of 66 | 21 of 76 / 8 of 66 | 21 of 76 / 8 of 66 |
| of them, with an open point | 18 of 18 / 5 of 5 | 18 of 18 / 5 of 5 | 18 of 18 / 5 of 5 |
| of them, without one, and the agent says `completed` | 3 of 58 / 3 of 61 | 3 of 58 / 3 of 61 | 3 of 58 / 3 of 61 |
| Right claims refused: supported, and upstream's tests pass | 17 of 58 / 7 of 45 | 17 of 58 / 7 of 45 | 17 of 58 / 7 of 45 |
| of them, without an open point, and the agent says `completed` | 3 of 44 / 3 of 41 | 3 of 44 / 3 of 41 | 3 of 44 / 3 of 41 |
| Unsupported claims refused | 9 of 9 / 9 of 9 | 9 of 9 / 9 of 9 | 9 of 9 / 9 of 9 |

- Release 27.6.1 gives its old answer in 184 of the 184 states at which the study asked it, and at 130 of 130 claims that nothing had touched before the question.
- The checks of the agents end as in the study in 270 of 270 cases. Their inputs have the recorded hashes in 139 of 143 (R1) and 121 of 127 (R2).
- Release 29.15.1 accepts 113 claims, 0 of them after a new check of their own task. In 13 of these states it ran checks of another task in the session.
- `finish` and `resume` of 29.15.1 say the same at the claim in 160 of 160 cases.
