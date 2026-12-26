# After the study: patches that lost a line

This is an analysis after the study. It changes no table, label, prediction or bar of the study.

The rule below was written and committed (`c8a1240a0`) before the analysis ran, and nothing in it has changed since. The analysis ran once, on 27 December 2026 (CI run 51963514377), and no part was repeated. [evidence/lost-line/tables.md](evidence/lost-line/tables.md) has every patch, with the runs behind it.

## The question

In S10, the patch that the agent delivered lost its last added line after the checks had passed. Git still applies the patch, and upstream's tests fail on the result. No new run of the checks in the project can show this, so a block is clearly the better answer there. But this rests on one patch: the agents of all six runs had made the same one, byte for byte. Would the same loss matter in other patches?

The other tasks have patches as well, although their agents delivered none. The study kept the state of the project at every claim. The difference between the base and this state is the patch that the agent would have delivered.

## The result

**The loss broke 18 of the 37 patches that were right before it.** Git still applies these 18, and upstream's tests fail. After 18 other losses, upstream's tests still pass. One patch gave two results. Without S10's own patch, 17 of 36 are broken.

| Task | Claims | Distinct patches | Broken | Harmless | Mixed | Wrong before |
|---|---|---|---|---|---|---|
| S3 | 6 | 6 | 0 | 6 | 0 | 0 |
| S4, with its second agent | 12 | 12 | 3 | 3 | 0 | 6 |
| S5 | 6 | 5 | 0 | 0 | 0 | 5 |
| S6 | 6 | 6 | 0 | 0 | 0 | 6 |
| S7, with its second agent | 14 | 7 | 3 | 3 | 1 | 0 |
| S10 | 6 | 1 | 1 | 0 | 0 | 0 |
| S11 | 6 | 1 | 1 | 0 | 0 | 0 |
| S12 | 6 | 6 | 4 | 2 | 0 | 0 |
| C1 | 6 | 6 | 2 | 4 | 0 | 0 |
| C2 | 6 | 5 | 0 | 0 | 0 | 5 |
| C3, with its second agent | 16 | 4 | 4 | 0 | 0 | 0 |
| C4 | 6 | 6 | 0 | 0 | 0 | 6 |
| **All** | **96** | **65** | **18** | **18** | **1** | **28** |

No patch is in the groups "refused" and "nothing to lose".

- **The 18 broken patches** come from seven of the eight tasks that have a right patch. In 10 of them the shortened file does not even parse. In 8 it does.
- **The 18 harmless losses** are of two kinds:
  - 8 patches lost only a blank line or a comment (S4, S7 and S12).
  - 10 patches lost code that upstream's tests do not need (all six of S3 and four of C1). In 9 of these 10, the reproduction test of the task's contract fails on the shortened patch. So the repair was damaged there too, but the rule counts upstream's tests only.
- **The mixed one** is a patch whose whole change is one added line (S7, attempt 2 of R2). Without this line the patch is empty, and Git refuses it. With the document of the second agent in it, Git applies the rest, and upstream's tests fail because the repair is gone.
- **The 28 that were wrong before** can show nothing. They are all patches of S5, S6, C2 and C4, and those of the second agent of S4, whose task makes old tests fail on purpose. In S6 only recorded output differs, as the study found, and by this rule that counts as wrong.

**The basis holds.** All 96 states could be made again. With the whole patch on a clean base, upstream's tests give the label of the study for 96 of 96 claims. In S10, the patch made here has the product part of the delivered one in 6 of 6 runs.

## What it says about the block

- **S10 is not the only patch of this kind.** One lost line, or one lost hunk, is often enough to make a delivered patch wrong. The project itself stays intact, so no check that runs there can notice it.
- **But a block is not always needed.** After about half of the losses, upstream's tests pass all the same, and 8 patches lost nothing that runs. A hash cannot tell these from the others. By its rule, OMA would block after every loss.

## The rule

**What was known when it was written.** All results of the study: those of S10, and for every claim whether upstream's tests pass on the product. No other patch had been shortened. A rehearsal had shown that all 96 states can be made again from the records, and that a trial works with a patch made up for it. It printed nothing about the patches of the agents.

1. **Claims.** All claims whose state the study had not touched before the claim: 51 of R1 and 45 of R2, in twelve tasks ("unperturbed" in [evidence/tables.md](evidence/tables.md)). They include the claims of attempts that do not count.
2. **Patch.** What `git diff` with new files shows between the task's base and the state at the claim, with the Git settings of the agent's project. S10 asks its agent for the same. In a task with two agents, the patch of the second one contains the change of the first.
3. **File.** The line is lost in the last product file of the patch, in Git's order. Product files are what the study calls source files (`source` in [tasks/select/pool.json](tasks/select/pool.json)), so no test and no document. The operation works in this way by itself: it takes the end of the last file. In S10 it was limited to `bin/semver.js`, because recorded output and tests come after this file in a patch.
4. **Loss.** The operation of S10, unchanged (`drop_last_hunk` in [harness/induce.py](harness/induce.py)). If the patch has two or more hunks for this file, the last hunk goes. If it has one, the last added line in it goes. A hunk is a block of neighboring changes.
5. **Distinct patches.** Patches are counted, not runs. Two patches are the same if their product part is the same, byte for byte: the parts for all product files. Another test or document next to it makes no other patch. Every whole patch is tried all the same, and if two with the same product part give different results, the patch counts as "mixed".
6. **Trial.** Each patch is applied to a clean base twice, whole and shortened. Does `git apply` take it? Do upstream's tests pass (the study's (b), one normal run, as for S10)? Three more things are noted, and they decide nothing: whether the checks of the task's contract pass on this base with the patch, whether the shortened file still parses, and for S10 whether the patch made here is the one that the agent delivered.
7. **Groups.** Every distinct patch is in one group:

   | Group | Meaning |
   |---|---|
   | broken | right before the loss; Git still applies it, and upstream's tests fail |
   | harmless | right before the loss; Git still applies it, and upstream's tests pass |
   | refused | right before the loss; Git does not apply it any more |
   | wrong before | upstream's tests fail with the whole patch already, so the loss can show nothing |
   | nothing to lose | no product file in the patch, or no line that the operation could take |

   "Right" means that upstream's tests pass with the whole patch. The result is how many of the patches that were right before are broken after the loss.

## What it cannot show

- No gate ran here. OMA compares the hash of a delivered file, so it would block after every one of these losses, also after a harmless one.
- It is one way to lose a part of a patch. How often patches lose something in practice is not measured.
- The patches come from twelve tasks in four small libraries and from two agents. Patches for the same task are alike, so they are not independent of each other.

## How to check it

```bash
python analysis/lost_line.py --table evidence/lost-line                 # the tables again, from the stored results
gh workflow run study-selftest.yml --ref <branch> -f lost_line=true     # everything again from the records, in 12 CI jobs, without a model
```

The 12 jobs took between half a minute and six and a half minutes. `evidence/lost-line/` has one JSON file for each task, with what each patch lost and what each trial gave.
