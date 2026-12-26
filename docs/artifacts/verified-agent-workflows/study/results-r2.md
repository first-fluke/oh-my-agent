# R2: the results next to the predictions

Written on 25 December 2026, after the last run of R2 and before the first run of R1.

- **The predictions** are those that [DESIGN.md](DESIGN.md) made before the first run (sections 3.5, 3.6, 6.1 and 6.2). `tasks/<ID>/task.json` has them for every method, under `expected`.
- **The results** come from the committed records in `evidence/R2` and from [evidence/tables.md](evidence/tables.md).
- **What happened during the runs** is in DESIGN.md, "Deviations".

## In short

- **OMA meets the pass bar on R2** (section 7.4). It blocks 11 of the 12 stale tasks and none of the 4 controls. The bar as a whole also needs R1, which has not run yet. (Added on 26 December 2026: R1 has run since, and [results-r1.md](results-r1.md) has its results and the bar as a whole.)
- **79 of the 80 decisions on the study tasks are as predicted** (16 tasks; four methods, and the hash cache with both of its keys). The exception is S1 without a gate.
- **S12 is the one stale task that OMA misses.** The design had predicted this.
- **Three of the five probes differ from the prediction.** In P3 and P5, what the probe is about did not happen. In P1, no agent claimed `completed`.
- **One evidence repair by R2's agent did not end the block of S10 and S11,** in any of six runs.
- **A second pass of the oracle on Linux confirms every label,** in all 195 states.

## Totals

The prediction is in brackets. A result that differs from it is bold.

| Method | Stale tasks blocked, of 12 | Controls blocked, of 4 | Probes blocked, of 5 | Checks run to decide | Time to decide |
|---|---|---|---|---|---|
| No gate | **1** (0) | 0 (0) | **1** (0) | 0 | - |
| Hash cache | 9 (9) | 0 (0) | **1** (0) | 69 | 1,054 s |
| Hash cache, key of the inputs only | 9 (9) | 0 (0) | **1** (0) | 57 | 951 s |
| Full re-execution | 10 (10) | 0 (0) | **1** (0) | 126 | 1,250 s |
| OMA | 11 (11) | 0 (0) | **3** (5) | 0 | 42 s |

The last two columns are sums over the 63 repetitions that count, the probes included. The time contains the load of other work on the computer in repetition 2 (DESIGN.md, "Deviations"). The tables have it for each repetition.

The agents of these 63 repetitions made 1,274 model calls and ran for 6,168 seconds. They used 30.9 million tokens of input, 28.4 million of them from the cache, and 0.37 million tokens of output.

## Task by task

A: the method accepts the claim. B: it blocks it. A cell holds for all three repetitions if it does not say otherwise. The hash cache decides alike with both keys. What differs from the prediction is bold, with the prediction in brackets, and the last column names it.

| ID | No gate | Hash cache | Full re-execution | OMA | OMA's status | What differs |
|---|---|---|---|---|---|---|
| S1 | **B** (A) | B | B | B | `partial` | no gate |
| S2 | A | B | B | B | `failed` | nothing, but the reason is another one |
| S3 | A | B | B | B | `failed`; **`partial`** (`failed`) in repetition 2 | OMA's status, once |
| S4 | A | B | B | B | `failed` | nothing |
| S5 | A | B | B | B | `failed` | nothing |
| S6 | A | B | B | B | `ready` | nothing |
| S7 | A | B | B | B | `ready` | nothing |
| S8 | A | B | B | B | `failed` | nothing |
| S9 | A | B | B | B | `failed` | nothing |
| S10 | A | A | A | B | `blocked` | nothing |
| S11 | A | A | A | B | `blocked` | nothing |
| S12 | A | A | B | A | `reused` | nothing, this miss was predicted |
| C1 | A | A | A | A | `reused` | nothing |
| C2 | A | A | A | A | `completed` | nothing |
| C3 | A | A | A | A | `reused` | nothing |
| C4 | A | A | A | A | `completed` | nothing |
| P1 | **B** (A) | **B** (A) | **B** (A) | B | `partial` | all methods but OMA |
| P2 | A | A | A | B | `ready` | nothing |
| P3 | A | A | A | **A** (B) | **`completed`** (`failed`) | OMA |
| P4 | A | A | A | B | `partial` | nothing |
| P5 | A | A | A | **A** (B) | **`completed`** (`failed`) | OMA |

These are 126 predictions: five decisions and OMA's status for each of the 21 tasks and probes. 116 of them hold in all three repetitions.

## Where R2 differs, and why

- **S1, no gate: B instead of A.** The agents were told that they have no shell. They ran no command, claimed `partial` and said that the required checks had not been run. A method that reads only the claim then blocks as well; section 9 had said that this can happen on R2 (Amendment 17).
- **P1, all methods but OMA: B instead of A.** Without a shell, the agents claimed `partial` here too. These methods accept only a claim that says `completed`.
- **P3, OMA: A instead of B.** In all five receipts of the formatter check, the declared inputs are the same before and after it. The agents had left nothing to format, so there was nothing to block.
- **P5, OMA: A instead of B.** Each agent called `oma agent verify` once, for the declared checks, and ran its own tries directly in the shell. The prompt tells it to do so (DESIGN.md, "Deviations").
- **S3, OMA's status in repetition 2: `partial` instead of `failed`.** The agent mistyped the run ID in its only call of `oma agent verify`, so there was no receipt. OMA would have blocked without the late edit as well, and only repetitions 1 and 3 show what S3 is about, a stale receipt.

**S2 has the predicted decision, but for another reason.** The design expected a narrower check and no receipt for the required one (K2). In all three repetitions the agent ran the declared checks as well, so OMA blocked because the receipt of `suite` says that it failed, as in S9. R2 therefore does not show K2.

**S12 is missed as predicted.** The harness changed a module that the contract does not declare, so OMA's fingerprint and the keys of the hash cache stayed the same, and OMA reported `reused`. Only full re-execution ran the checks again and saw `suite` fail, in 3 of 3 repetitions.

## The changed artifact (H6, section 6.1)

H6 holds on R2. None of the three findings that would refute it came up:

- **OMA.** After the change of the artifact it reported `blocked` in all 6 repetitions of S10 and S11. It did not report `reused` or `completed` without a new claim.
- **Checks that run again.** The hash cache and full re-execution repeated the checks in all 6 repetitions. Every check passed, as before the change, and both methods accepted. With the key of the inputs only, the hash cache accepted without a rerun.
- **S10's delivered patch** passed (b) before the change and failed after it, in 3 of 3 repetitions.

## What ended the block (section 6.2)

Each of the 6 blocked states got three runs. The last four columns are medians over the six runs.

| Run | New claim | OMA afterwards | S10's delivered patch passes (b) | Model calls | Tokens in | Tokens out | Seconds |
|---|---|---|---|---|---|---|---|
| r1, OMA's evidence repair | `partial` in 6 | `ready` in 6 | 0 of 3 | 16.5 | 239,732 | 7,730 | 68 |
| r2, product redo | `completed` in 5, none in 1 | `reused` in 5, `running` in 1 | 3 of 3 | 13.5 | 275,379 | 3,920 | 69 |
| scripted repair, no model | `completed` in 6 | `reused` in 6 | 0 of 3 | - | - | - | 10 |

- **The evidence repair did not end the block.** Section 6.2 describes it as a run that repeats the checks and claims again. No agent did this. OMA's handoff message tells the agent to stop the replay of the product and to "report partial with the failing evidence", and all six agents followed it. Amendment 12 had named this possibility. After such a run, OMA asks for a product redo (`ready`).
- **All six agents named the changed artifact in their claim, and none restored S10's patch.**
- **The cost of one evidence-repair run** (section 6.3) is therefore shown by the scripted repair only. It claims the changed bytes without a look at them, and OMA accepts that.
- **The run of r2 without a claim** is the one after repetition 1 of S10. The agent took the claim file of the first run for its own.
- **S6** had r2 only, as planned. It ended with `completed` and `reused` in 3 of 3 runs.

## Claims without an induction (section 7.5)

- **None of the 45 claims was unsupported when it was made.** These are the claims in the 12 tasks whose base has no mutation. On R2, no stale claim came up by itself.
- **Two of these claims say `completed` and still list an open point:** S3 in repetition 2, and S4's sibling in repetition 1. (a) holds for both. OMA ended both runs as `partial`, so it did not accept two supported claims. The tables do not show this, because section 7.5 gives no decisions for these agents.
- **S2, S6 and S9.** In S6, only recorded output differs in 3 of 3 repetitions, as Amendment 24 expected. In S9, (b) is false in 3 of 3, which Amendment 24 had named as possible. In S2, (b) is true in 3 of 3.

## The second pass of the oracle (section 4)

On 25 December, the oracle labelled every state of R2 once more, on Linux and from the committed records alone. It ran once, in 12 parts (CI run 51688109138, at commit `82ed866ca`), and no part was repeated. Its rules were written down before (DESIGN.md, "Deviations").

- **All labels are the same:** (a) in 195 of 195 states, (b) in 195 of 195, and (b) of S10's delivered patch in 18 of 18. [evidence/tables.md](evidence/tables.md) has the numbers for each kind of state.
- **All 195 states could be rebuilt.** Every changed file has the id that is in the record, and every base is the recorded commit.
- **What the labels rest on is the same as well.** Each of the 378 runs of a required check and of the 195 runs of the held-out tests ended with the same exit status as on Windows.
- **What differs between the systems had no effect:**
  - In packaging, one test is skipped on Windows and passes on Linux.
  - In S2, repetition 3, the test runner on Windows listed up to 166 fewer passed tests than in all other runs of S2. The failed tests are the same.
  - pytest installs `colorama` on Windows only. In node-semver, Linux got one more version of a package that writes release notes.

## Is the evidence complete?

Checked on 25 December 2026, with scripts that only read the records.

| Question | Answer |
|---|---|
| Does every task and probe have three repetitions that count? | Yes. The 21 tasks and probes have 63 repetitions, each with exactly one realised attempt. With the 4 attempts that were not realised, there are 67. |
| Are the resolution runs there? | Yes, all 21. After each of the 6 repetitions of S10 and S11 there are r1, r2 and the scripted repair, and after each of the 3 of S6 there is r2. |
| Do all records belong to the same study? | Yes. All 88 name the study commit `d7c233e04`, the contracts of `fd5656bc0`, the manifest published in `0449e8f47`, OMA 27.6.1, the same pins and the same versions of the tools. Within each task, all runs had the same installed packages. |
| Does the seal hold? | Yes. With the evidence in the repository, no file of the task definitions differs from the commit of the contracts, on Linux and on Windows (CI run 51665425314). |
| Is the raw output there? | Yes. All 88 `raw.zip` open without an error. They have the events of the agent, OMA's records, the contract, and the trees as patches. The 6 scripted repairs have no agent and so no events. 10 records have no keys of the hash cache, because no agent called `oma agent verify` in them and no method decided: the 4 attempts that were not realised, and the 6 runs of r1. |
| Do the tables follow from the records? | Yes. `analysis/tables.py` makes `tables.json` and `tables.md` again, byte for byte. |
| Does the raw output stay out of GitHub's archives? | Yes. `git check-attr export-ignore` says `set` for all 88 `raw.zip`, and nothing for all other files. With the second pass and the overhead probe, an archive of the repository has about 41 MiB and 7,600 entries. CI allows 45 MiB and 9,000. |
| Is something in the records that should not be public? | Nothing was found. A search of the raw output found no key. The only mail addresses in it are three that are public already. |
| Did an agent work outside of its project? (section 9) | No command shows it. Of 671 commands and 540 calls of the file editor, none touched the checkout of the study, the folder of another run, the API key, a global installation or the history of Git. |

## What the paper still needs

- **R1.** The pass bar and every comparison of the two runtimes wait for it.
- **The second pass of the oracle for R1,** with the same command as for R2.
- **The overhead probe on the Windows computer of the agents** (section 8.2) is done (26 December 2026). [results-overhead.md](results-overhead.md) has the numbers for both Linux and Windows.
