# After the study: patches that lost a line

This is an analysis after the study. It changes no table, label, prediction or bar of the study.

The rule below was written and committed before the analysis ran. The results are not here yet.

## The question

In S10, the patch that the agent delivered lost its last added line after the checks had passed. Git still applies the patch, and upstream's tests fail on the result. No new run of the checks in the project can show this, so a block is clearly the better answer there. But this rests on one patch: the agents of all six runs had made the same one, byte for byte. Would the same loss matter in other patches?

The other tasks have patches as well, although their agents delivered none. The study kept the state of the project at every claim. The difference between the base and this state is the patch that the agent would have delivered.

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
python analysis/lost_line.py --table evidence/lost-line                 # the tables, from the stored results
gh workflow run study-selftest.yml --ref <branch> -f lost_line=true     # everything again from the records, in 12 CI jobs, without a model
```
