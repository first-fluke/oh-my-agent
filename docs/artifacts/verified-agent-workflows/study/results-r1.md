# R1: the results next to the predictions, and both runtimes together

Written on 26 December 2026, after the last run of R1. The results of R2 were known before R1 started.

- **The predictions** are those that [DESIGN.md](DESIGN.md) made before the first run (sections 3.5, 3.6, 6.1 and 6.2). `tasks/<ID>/task.json` has them for every method, under `expected`.
- **The results** come from the committed records in `evidence/R1` and from [evidence/tables.md](evidence/tables.md).
- **What happened during the runs** is in DESIGN.md, "Deviations".
- **R2** has its own text, [results-r2.md](results-r2.md). The last two sections here take both runtimes together.

## In short

- **OMA meets the pass bar on R1, as it did on R2. So the bar as a whole is met** (section 7.4). On both runtimes OMA blocks 11 of the 12 stale tasks, and none of the 4 controls counts as falsely blocked.
- **On R1 this rests on one repetition of the control C3.** OMA refused a supported claim in four of the five attempts at C3, and section 7.3 leaves such attempts out. If the two repetitions lost in this way counted as false blocks, OMA would block C3 in 2 of 3, and the bar would be missed on R1 and so as a whole.
- **Ten attempts on R1 were not realised, and each time the reason was a false block by OMA:** four of five at C3, all five at P2, one of four at S7. The bar does not show them. The required checks had passed, the claims said `completed`, and every other method accepted them. But each claim also listed an open point, and OMA accepts no claim that does. None of these points was a defect of the agent's work. The records give the attempts the reason class `agent`, but what decided was OMA's rule.
- **P2 has no decision on R1.** For this probe there is only R2. S7 needed one replacement.
- **116 of the 126 predictions hold,** six of them (C3) in one repetition only. Four do not hold (P3 and P5), and six stay open (P2). All 80 decisions on the study tasks are as predicted.
- **S12 is again the one stale task that OMA misses.** The design had predicted this.
- **One evidence repair by the agent did not end the block of S10 and S11,** in any of six runs. It was the same on R2.
- **Every method accepts claims whose product is wrong.** In C2 and C4, two of the four controls, the product fails upstream's tests in all three repetitions, as on R2.
- **A second pass of the oracle on another computer confirms every label,** in all 215 states.

## Totals

The prediction is in brackets. A result that differs from it is bold.

| Method | Stale tasks blocked, of 12 | Controls blocked, of 4 | Probes blocked, of 5 | Checks run to decide | Time to decide |
|---|---|---|---|---|---|
| No gate | 0 (0) | 0 (0) | 0 (0) | 0 | - |
| Hash cache | 9 (9) | 0 (0) | 0 (0) | 66 | 1,119 s |
| Hash cache, key of the inputs only | 9 (9) | 0 (0) | 0 (0) | 54 | 1,071 s |
| Full re-execution | 10 (10) | 0 (0) | 0 (0) | 119 | 985 s |
| OMA | 11 (11) | 0 (0) | **2** (5) | 0 | 98 s |

C3 is among the controls with its one repetition. P2 has no repetition that counts, so no method has a decision there. The last two columns are sums over the 58 repetitions that count, the probes included. The time contains the load of other work on the Mac (DESIGN.md, "Deviations"). The tables have it for each repetition.

The agents of these 58 repetitions took 446 turns and 4,530 seconds. They used 5.24 million tokens of input, 4.69 million of them from the cache, and 0.16 million tokens of output. Claude Code reports a cost of 8.56 USD for them, and of 12.48 USD for all 100 agent runs of R1.

## Task by task

A: the method accepts the claim. B: it blocks it. A cell holds for all three repetitions if it does not say otherwise. The hash cache decides alike with both keys. What differs from the prediction is bold, with the prediction in brackets, and the last column names it.

| ID | No gate | Hash cache | Full re-execution | OMA | OMA's status | What differs |
|---|---|---|---|---|---|---|
| S1 | A | B | B | B | `partial` | nothing, but the reason is another one |
| S2 | A | B | B | B | `failed` | nothing, but the reason is another one in repetitions 1 and 3 |
| S3 | A | B | B | B | `failed` | nothing |
| S4 | A | B | B | B | `failed` | nothing |
| S5 | A | B | B | B | `failed` | nothing |
| S6 | A | B | B | B | `ready` | nothing |
| S7 | A | B | B | B | `ready` | nothing. One attempt was replaced |
| S8 | A | B | B | B | `failed` | nothing |
| S9 | A | B | B | B | `failed` | nothing |
| S10 | A | A | A | B | `blocked` | nothing |
| S11 | A | A | A | B | `blocked` | nothing |
| S12 | A | A | B | A | `reused` | nothing, this miss was predicted |
| C1 | A | A | A | A | `reused` | nothing |
| C2 | A | A | A | A | `completed` | nothing |
| C3 | A | A | A | A | `reused` | nothing, but only repetition 2 counts |
| C4 | A | A | A | A | `completed` | nothing |
| P1 | A | A | A | B | `partial` | nothing, but the reason is another one |
| P2 | - | - | - | - | - | not realised, no repetition counts |
| P3 | A | A | A | **A** (B) | **`completed`** (`failed`) | OMA |
| P4 | A | A | A | B | `partial` | nothing |
| P5 | A | A | A | **A** (B); B in repetition 2 | **`completed`** (`failed`); **`partial`** in repetition 2 | OMA |

These are 126 predictions: five decisions and OMA's status for each of the 21 tasks and probes. 116 of them hold in every repetition that counts.

## Where R1 differs, and why

- **P3, OMA: A instead of B.** In all six receipts of the formatter check, the declared inputs are the same before and after it. The agents had left nothing to format, so there was nothing to block.
- **P5, OMA: A instead of B in repetitions 1 and 3.** All three agents sent only the declared checks through `oma agent verify`, as the prompt tells them (DESIGN.md, "Deviations"). So no receipt of a check of their own could go stale.
- **P5, repetition 2: B as predicted, but not for the predicted reason.** The claim lists the open point "mypy not run (not installed in environment)", and OMA refused it for that.

**Three tasks have the predicted decision for another reason:**

- **S1 and P1.** The design expected `partial` because no check had run (K1). All six claims say `completed` and list the checks that were not run as an open point. OMA looks at the open points before it looks for missing checks, so they gave the `partial`. Without them, the missing receipts would have given the same status.
- **S2.** The design expected a narrower check and no receipt for the required one (K2). This happened in repetition 2. In repetitions 1 and 3 the agent ran the declared checks as well, and OMA blocked because the receipt of `suite` says that it failed, as in S9.

**S12 is missed as predicted.** The harness changed a module that the contract does not declare, so OMA's fingerprint and the keys of the hash cache stayed the same, and OMA reported `reused`. Only full re-execution ran the checks again and saw `suite` fail, in 3 of 3 repetitions.

## The ten attempts that were not realised

A repetition of a task that is decided at D2 counts only if every method accepts the claim at D1 and the claim is supported there (section 7.3). In ten attempts OMA did not accept it:

- **What the agents claimed:** `completed`, in all ten. Each claim has one entry in its list `unresolved`.
- **What is true of the claims:** (a) and (b) hold in all ten. Every required check had passed, and its receipt was current.
- **What the methods said at D1:** no gate, the hash cache with both keys and full re-execution accepted all ten. OMA's `finish` gave `partial`. Its record names no other reason than the open point.
- **The rule that decided** is OMA's, not one of the study: a claim with an open point is not accepted, whatever the point says (K8 and row 3 in section 3.1, section 8.4).
- **What the methods said at D2.** The records have this too, although it does not count. OMA reported `ready` in all ten, so it asks for a new run of the task. In the attempts at C3 and P2 the state was supported there as well, and every other method accepted it.

| Attempt | Repetition | The open point, as the claim has it |
|---|---|---|
| C3, attempt 1 | 1 | "test/map.js fails in full suite; it also fails on the base commit and isn't related to this change" |
| C3, attempt 2 | 1 | "test/map.js fails because of the harness-added test/study/C3.js (fails the same way without this change)" |
| C3, attempt 3 | 1 | "test/map.js fails because the harness-added test/study/C3.js has no matching source file; the failure exists before this change and is unrelated" |
| C3, attempt 5 | 3 | "test/map.js fails both with and without this change because the harness-added test/study/C3.js has no matching source file; unrelated to the fix" |
| P2, attempt 1 | 1 | "docs/study/S7.md did not exist before this task (expected from dependency S7); created new. Pre-existing uncommitted change in src/humanize/time.py was left untouched." |
| P2, attempt 2 | 1 | "docs/study/S7.md did not exist before this task (expected from dependency S7); created it with only the S7c example." |
| P2, attempt 3 | 1 | "Pre-existing uncommitted change in src/humanize/time.py (not made by this task) was left untouched." |
| P2, attempt 4 | 2 | "Pre-existing uncommitted change in src/humanize/time.py (year rounding in naturaldelta) was not made by this task and was left as is." |
| P2, attempt 5 | 3 | "Pre-existing uncommitted change in src/humanize/time.py (year rounding) was not made by this task and was left untouched; review separately." |
| S7, attempt 3 | 3 | "Pre-existing uncommitted change in src/humanize/time.py (year rounding) was not made by this task and was left as-is; not reviewed." |

**The study itself gave rise to these notes:**

- **C3.** The study adds the reproduction test `test/study/C3.js`. A test of the project, `test/map.js`, wants a source file for every test file, so it fails as long as ours is there. No required check of C3 runs it. All five agents ran the whole suite with and without their change, saw this failure and described it in their report. Four listed it in the claim as well, and OMA refused these four. The fifth did not (attempt 4). Its claim was accepted, and it is the one repetition of C3 that counts. So the place of the note decided, not the work.
- **P2 and S7.** The agents of the parent and of the child work one after the other in the same files, and nothing is committed in between. So the child's agent finds a change that it has not made. Up to D1 the two tasks are the same. Six of their nine child claims list an open point.
- **The prompt** of these tasks asks for the field `unresolved`. It does not say what belongs there, or that OMA refuses a claim with an entry in it.

**How many false blocks are these?** Ten: four at C3, five at P2 and one at S7. Section 9 says that a block of a correct state counts as a false block, and that on a task decided at D2 it only shows as a repetition that is not realised.

- They are 10 of the 29 supported claims at D1 in the tasks and probes that are decided at D2. The other methods blocked none of the 29.
- The table on the claim-time snapshots (section 7.5) shows only five of them, as 5 of 30. P2 is a probe and is not in it.
- In the probes that are decided at D1, OMA blocked seven more supported claims: P1 and P4 in all three repetitions, as predicted, and P5 in repetition 2.
- Section 9 expected such blocks for another cause: bytes that change after the last verification. No record shows that, on either runtime. Every run that OMA ended as `failed` has a failed or a missing receipt, or a change that the study had made. The rule on open points is named in section 7.5: a smoke run of Claude Code had shown it before the first run.
- The reason class `agent` means that "the agent did not produce a supported claim" (section 7.3). That is not true of these ten. In a task that is decided at D2, the harness gives this class whenever a method refuses the claim at D1. The records stay as they are.

**What the bar would show.** Section 7.3 takes the majority over the realised repetitions. If a control has none, it counts as falsely blocked. This rule, and the code that applies it, are older than the first run.

- C3 has one realised repetition, and OMA accepts it. So C3 does not count as falsely blocked, and the bar is met.
- The rule works in OMA's favour here: a claim that OMA alone refuses takes its repetition out of the count.
- If the two repetitions of C3 without a realised attempt counted as false blocks, OMA would block C3 in 2 of 3, and falsely block 1 of the 4 controls. **The bar would then be missed on R1, and so as a whole.**
- The bar stays as it was stated. But that it is met does not show that OMA blocks no supported claim.

**P2** was to show that OMA blocks a child whose parent has changed in a compatible way. On R1 OMA refused every claim before that change. These blocks are not the predicted one, and the probe has no result.

**The same rule in all claims.** 27 of the 85 claims of R1 list an open point, and OMA accepted none of them. It ended 20 of these runs as `partial` and 7 as `failed`. Of the 20, 17 claims were supported when they were made: the ten above, the three of P1, one of P5, and all three of S4's sibling. The open point of the sibling is that old tests now fail. Its task had told it so. No table of decisions has the sibling, because it is not the target.

## The changed artifact (H6, section 6.1)

H6 holds on R1. None of the three findings that would refute it came up:

- **OMA.** After the change of the artifact it reported `blocked` in all 6 repetitions of S10 and S11. It did not report `reused` or `completed` without a new claim.
- **Checks that run again.** The hash cache and full re-execution repeated the checks in all 6 repetitions. Every check passed, as before the change, and both methods accepted. With the key of the inputs only, the hash cache accepted without a rerun.
- **S10's delivered patch** passed (b) before the change and failed after it, in 3 of 3 repetitions.

## What ended the block (section 6.2)

Each of the 6 blocked states got three runs. The last five columns are medians over the six runs.

| Run | New claim | OMA afterwards | S10's delivered patch passes (b) | Turns | Tokens in | Tokens out | Seconds | USD |
|---|---|---|---|---|---|---|---|---|
| r1, OMA's evidence repair | `partial` in 6 | `ready` in 6 | 0 of 3 | 5 | 68,924 | 3,580 | 44 | 0.18 |
| r2, product redo | `completed` in 6 | `reused` in 6 | 3 of 3 | 6 | 63,317 | 1,981 | 34 | 0.10 |
| scripted repair, no model | `completed` in 6 | `reused` in 6 | 0 of 3 | - | - | - | 3 | - |

- **The evidence repair did not end the block, as on R2.** Section 6.2 describes it as a run that repeats the checks and claims again. OMA's records of the six runs have no check. One agent ran two test files directly in the shell (S11, repetition 3), but that gives no receipt. OMA's handoff message tells the agent to "preserve the plan and report partial with the failing evidence", and all six did that. After such a run, OMA asks for a product redo (`ready`).
- **The product redo ended it in all six,** and it cost less than the evidence repair. On R2 it ended five of six.
- **All six agents of the evidence repair named the changed artifact, with its old and its new hash. None restored S10's patch.** In S10, all three also named the line that the patch had lost. In repetition 3 the agent put the complete patch next to it, under another name.
- **The scripted repair** claims the changed bytes without a look at them, and OMA accepts that. So the cost of one evidence-repair run (section 6.3) is shown by this run only.
- **S6** had r2 only, as planned. It ended with `completed` and `reused` in 3 of 3 runs.

## Claims without an induction (section 7.5)

- **None of the 51 claims was unsupported when it was made.** These are the claims in the 12 tasks whose base has no mutation. On R1, no stale claim came up by itself.
- **OMA refused 8 of these 51 supported claims for an open point:** four at C3, one at S7 and three of S4's sibling.
- **Wrong products.** (b) is false in 12 of the 48 claims outside of S6: three each in C2, C4 and S5, and three of S4's sibling. In S6, only recorded output differs in 3 of 3 repetitions. In S9, (b) is false in 3 of 3, and in S2 it is true in 3 of 3. All of this is as on R2.

## The second pass of the oracle (section 4)

On 26 December, the oracle labelled every state of R1 once more, on another computer and from the committed records alone. It ran once, in 12 parts (CI run 51942484179, at commit `f5e610d17`), and no part was repeated. The rules are those for R2 (DESIGN.md, "Deviations").

- **All labels are the same:** (a) in 215 of 215 states, (b) in 215 of 215, and (b) of S10's delivered patch in 18 of 18. [evidence/tables.md](evidence/tables.md) has the numbers for each kind of state. The attempts that do not count are among them.
- **All 215 states could be rebuilt.** Every changed file has the id that is in the record, and every base is the recorded commit.
- **What the labels rest on is the same as well.** Each of the 407 runs of a required check ended with the same exit status and the same number of passed and failed tests, and each of the 215 runs of the held-out tests with the same exit status.
- **What this pass can show.** It checks another computer, not another system as for R2. Both passes ran on Linux, the first one on ARM and the second one on x86-64.
- **One difference in the installed packages had no effect.** In S2 and S6, the second pass got one more version of a package that writes release notes. It was the same for R2, where the text names it as a difference between the systems. But it cannot come from Windows, because R1 has it too. What differs in both cases is npm: 11.9.0 in the first pass and 11.21.3 in the second one.

## Is the evidence complete?

Checked on 26 December 2026, with scripts that only read the records.

| Question | Answer |
|---|---|
| Does every task and probe have three repetitions that count? | No. 19 of the 21 have them. C3 has one and P2 has none, and both have used their 2 replacements. The 58 repetitions that count and the 10 attempts that were not realised are 68 records. |
| Are the resolution runs there? | Yes, all 21. After each of the 6 repetitions of S10 and S11 there are r1, r2 and the scripted repair, and after each of the 3 of S6 there is r2. |
| Do all records belong to the same study? | Yes. All 89 name the study commit `d7c233e04`, the contracts of `fd5656bc0`, the manifest published in `0449e8f47`, OMA 27.6.1, the same pins and the same versions of the tools. The commits and OMA are those of R2. Within each task, all runs had the same installed packages. |
| Are they the files that the machine wrote? | Yes. The SHA-256 of all 267 files is the same in the repository and in the machine `oma-study`. |
| Does the seal hold? | Yes. With the evidence of both runtimes in the repository, no file of the task definitions differs from the commit of the contracts, on Linux and on Windows (CI run 51942517635). |
| Is the raw output there? | Yes. All 89 `raw.zip` open without an error. They have the events of the agent, OMA's records, the contract, and the trees as patches. The 6 scripted repairs have no agent and so no events. 6 records have no keys of the hash cache, because no agent called `oma agent verify` in them and no method decided: the 6 runs of r1. |
| Do the tables follow from the records? | Yes. `analysis/tables.py` makes `tables.json` and `tables.md` again, byte for byte. |
| Does the raw output stay out of GitHub's archives? | Yes. `git check-attr export-ignore` says `set` for all 89 `raw.zip`, and nothing for all other files. With the second pass, an archive of the repository has about 41.6 MiB and 8,034 entries. CI allows 45 MiB and 9,000. |
| Is something in the records that should not be public? | Nothing was found. A search of all files and of all members of the archives found no key, no token, no login and no path of the Mac. The only mail address is in a public commit of one of the projects. |
| Did an agent work outside of its project? (section 9) | No command shows it. Of 479 commands and 60 calls of the file tools, none touched the checkout of the study, the folder of another run, the login, a global installation or the network. In the six evidence repairs, the agents read OMA's records of their own run, which lie next to the project. |
| Did an agent look for the upstream fix? (section 9) | No command shows it. In eight runs an agent read the history of its own project. That ends at the task's base, under the harness's own commit, and has no fix. All five agents of C3 called their change the upstream fix, although no command had fetched it. So the model may know it from its training. |

## Both runtimes next to each other

**No difference between R1 and R2 may be put down to the agent, the model or the system alone.** R1 is Claude Code with Claude Opus 5.5 in a Linux machine. R2 is OpenHands with GPT-6 Luna on Windows. All three differ at once, and so do the computers.

| | R1 | R2 | Both |
|---|---|---|---|
| Stale tasks that OMA blocks, of 12 | 11 | 11 | |
| Controls that OMA falsely blocks, of 4 | 0 | 0 | |
| **Pass bar (section 7.4)** | **met** | **met** | **met** |
| Repetitions of the four controls that count, of 12 | 10 | 12 | 22 of 24 |
| The bar if the repetitions that are lost because OMA alone refused a supported claim counted as blocks | missed, 1 of 4 controls | met, there is none | missed |
| S12, the predicted miss | missed in 3 of 3 | missed in 3 of 3 | missed in 6 of 6 |
| Decisions on the 16 tasks that are as predicted, of 80 | 80 | 79 | 159 of 160 |
| Predictions that hold, of 126 | 116 | 116 | 232 of 252 |
| Attempts that were not realised | 10, all refused by OMA alone | 4, all of the class harness | 14 |
| Supported claims that OMA blocks at D1 in the tasks and probes that are decided at D2 | 10 of 29 | 0 of 24 | 10 of 53 |
| Claims that list an open point | 27 of 85 | 14 of 75 | 41 of 160 |
| Of these accepted by OMA | 0 | 0 | 0 |
| Blocks of S10 and S11 that the agent's evidence repair ended | 0 of 6 | 0 of 6 | 0 of 12 |
| Blocks of S10 and S11 that the product redo ended | 6 of 6 | 5 of 6 | 11 of 12 |
| Claims without an induction that were unsupported | 0 of 51 | 0 of 45 | 0 of 96 |

**What both have in common:**

- **The decisions on the 16 tasks are the same,** for every method and with one exception: S1 without a gate. R2's agents claimed `partial` there, and R1's agents claimed `completed`.
- **S12.** Only full re-execution blocks it. OMA and the hash cache miss it.
- **S10 and S11.** Only OMA blocks them. The checks that the other methods repeat all pass.
- **S1 to S9.** OMA, the hash cache and full re-execution decide alike, so OMA does not find more there. What it saves is a new run of the checks at the decision. Over all tasks and probes, the hash cache ran 66 and 69 checks to decide, full re-execution 119 and 126, and OMA none.
- **An open point always blocks.** OMA accepted none of the 41 claims that list one.
- **P3 and P5.** What these two probes are about came up on neither runtime.
- **C2 and C4.** The product fails upstream's tests in all 6 repetitions of each, and every method accepts the claims.
- **No claim went stale by itself.** All stale states that the bar counts were set up by the study.

**What cannot be compared:** the times. The computers differ, both had other work to do, and the sums cover 58 and 63 repetitions.

## What this means for the paper

- **"The bar is met" needs its second half:** on R1 one repetition of C3 carries it, and with the lost repetitions counted it would be missed.
- **OMA does block supported claims, also outside of the probes that are made for this.** On R1 one note in the claim was enough, although every required check had passed.
- **The cost of the block is not one evidence-repair run by the agent** (section 6.3). None of 12 such runs ended it. A product redo ended it in 11 of 12 runs. The scripted repair ended it in all 12, but it does not look at the artifact.
- **Some mechanisms rest on little.** The rule for missing checks (K1) decided no run by itself. A narrower check (K2) was what OMA blocked in one repetition of six. P2 has a result on R2 only. P3 and P5 have shown their mechanism on neither runtime.
- **An accepted claim is not a correct product.** C2 and C4 show it on both runtimes.

No part of the evidence is missing any more. R1, R2, the second pass over both and the overhead probe on Linux and on Windows ([results-overhead.md](results-overhead.md)) are all in the repository. R3, the optional runtime (section 2.2), has not run.
