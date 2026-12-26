# Where the 410 states come from

The oracle labeled 410 states of a project. `python analysis/states.py evidence` counts them in the records of the study and writes this page. It runs no test and changes no label.

## From attempts to claims

|  | R1 | R2 | Both |
|---|---|---|---|
| Planned attempts: 16 tasks and 5 probes, 3 repetitions | 63 | 63 | 126 |
| Replacements of attempts that did not count | 5 | 4 | 9 |
| Runs of a second agent (S4, S7, C3, P2) | 17 | 12 | 29 |
| **Agent runs before a refusal** | 85 | 79 | 164 |
| Broke off without a claim (S8, P3, and S10 twice) | 0 | 4 | 4 |
| **Claims** | 85 | 75 | 160 |
| Claims that were supported when they were made | 76 | 66 | 142 |
| Claims that list an open point | 27 | 14 | 41 |

## The states

| Part | R1 | R2 | Both | What the state is |
|---|---|---|---|---|
| Claims | 85 | 75 | 160 | The project at the moment of each claim |
| Decision | 68 | 63 | 131 | The project when the methods decided: at the end of the run, or for S6, S7, S10 to S12, C1, C3 and P2 after the later change |
| End of the run | 29 | 24 | 53 | The same tasks that are decided later, at the end of the run, before the later change |
| Without our fault | 12 | 12 | 24 | S1, S2, S8 and S9 once more, with the fault taken out that the study had put into the project |
| After a refusal | 21 | 21 | 42 | After S6, S10 and S11: 30 runs of an agent and 12 claims by a script |
| **All** | 215 | 195 | 410 |  |

The paper counts the second and the third part together: 184 states at a decision.

By task, R1 and R2 together:

| Task | Attempts | Claims | Decision | End of the run | Without our fault | After a refusal | All |
|---|---|---|---|---|---|---|---|
| S1 | 6 | 6 | 6 |  | 6 |  | 18 |
| S2 | 6 | 6 | 6 |  | 6 |  | 18 |
| S3 | 6 | 6 | 6 |  |  |  | 12 |
| S4 | 6 | 12 | 6 |  |  |  | 18 |
| S5 | 6 | 6 | 6 |  |  |  | 12 |
| S6 | 6 | 6 | 6 | 6 |  | 6 | 24 |
| S7 | 7 | 14 | 7 | 7 |  |  | 28 |
| S8 | 7 | 6 | 6 |  | 6 |  | 18 |
| S9 | 6 | 6 | 6 |  | 6 |  | 18 |
| S10 | 8 | 6 | 6 | 6 |  | 18 | 36 |
| S11 | 6 | 6 | 6 | 6 |  | 18 | 36 |
| S12 | 6 | 6 | 6 | 6 |  |  | 18 |
| C1 | 6 | 6 | 6 | 6 |  |  | 18 |
| C2 | 6 | 6 | 6 |  |  |  | 12 |
| C3 | 8 | 16 | 8 | 8 |  |  | 32 |
| C4 | 6 | 6 | 6 |  |  |  | 12 |
| P1 | 6 | 6 | 6 |  |  |  | 12 |
| P2 | 8 | 16 | 8 | 8 |  |  | 32 |
| P3 | 7 | 6 | 6 |  |  |  | 12 |
| P4 | 6 | 6 | 6 |  |  |  | 12 |
| P5 | 6 | 6 | 6 |  |  |  | 12 |

## The 96 claims before any change of ours

In twelve tasks (S3 to S7, S10 to S12, C1 to C4), the study changed nothing before the agent made its claim. In S3, S4 and S5 a file changes after the claim and before the decision, in the others later or not at all. These tasks have 96 claims, 51 of R1 and 45 of R2, and 96 of them were supported. S1, S2, S8 and S9 are not among them: their project had a fault of the study from the start. The probes are left out as well.

## Checks that a method ran to decide

The contract of each of the 16 tasks has two checks. In S8, a third one is added after the agent has finished. In S7, the decision is about the second task, which has one check. The table has the checks for all repetitions that count: three for each task, but only one for C3 on R1.

| Method | R1 | R2 |
|---|---|---|
| Hash cache | 60 | 60 |
| Full re-execution | 92 | 96 |

By task on R2, where every task has three repetitions, divided by three:

| Method | S1 | S2 | S3 | S4 | S5 | S6 | S7 | S8 | S9 | S10 | S11 | S12 | C1 | C2 | C3 | C4 | All |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Hash cache | 2 | 1 | 2 | 2 | 2 | 2 | 1 | 3 | 1 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 20 |
| Full re-execution | 2 | 2 | 2 | 2 | 2 | 2 | 1 | 3 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 32 |
