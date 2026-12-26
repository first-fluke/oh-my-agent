# After the study: two more methods on the stored states

This is an analysis after the study. It changes no table, label, prediction or bar of the study.

## The question

The study compares OMA with no gate, with a hash cache and with a full re-execution of the checks. The cache and the re-execution are our own programs. Two methods are missing that a reader will ask about:

- **A check when the agent stops.** Claude Code and other agent programs can run a command when an agent wants to finish, and send it back to work if the command fails. What does it find, and what does it miss?
- **A product that others wrote and that compares outputs.** Our cache runs the checks again when a delivered file has changed. It was built like this, and it could refuse as well. So "only OMA refuses S10 and S11" is partly our own doing. DVC records hashes of the inputs and the outputs of a command, and says later which of them have changed.

Both can decide on the states that the study has stored. Nothing here starts an agent or runs a check of a task.

## The rule

**What was known when it was written.** All results of the study. How DVC 3.68.0 answers in a toy project with two stages: `dvc status` names a changed dependency, a changed output and a changed command, and it calls a stage changed that never ran or whose last run failed. No recorded run had been given to DVC.

1. **Attempts.** All attempts in which every agent made a claim. The tables count those that count in the study, by the majority of the repetitions, as the study does.
2. **Checks at the end.** The required checks run once, when the run ends (D1), and nobody looks later. This is the best that a completion hook can do. The study has stored it: it is the decision of the full re-execution at D1, also for the tasks that are decided later.
3. **A hook at the claim.** A real hook runs when the agent stops. That is before the study's change in S3, S4, S5 and S8. The study has stored this as well: the checks of the contract on the state at the claim, by the oracle.
4. **DVC.** `analysis/two_methods.py` plays every recorded run once more, with the recorded claims in place of the agents:
   - One stage for each task of the plan. Its command is the required checks. Its dependencies are the declared inputs and the files that its parent tasks deliver, because in DVC one stage follows another through files. Its outputs are the files that the claim delivers. A delivered file that is also a declared input is a dependency only, because DVC allows no file on both sides.
   - At a claim, `dvc commit` records the stage without running it. That is what `dvc repro` leaves behind when the command succeeds. It happens only if the last run of every required check had passed, all of them on one state of the inputs.
   - Then come the study's own changes. If one changes the contract, the stage gets the new command.
   - `dvc status` decides for the stage and those before it (`--with-deps`). If all of them are up to date, DVC accepts, and otherwise it refuses. Nothing runs.
5. **What this grants DVC.** A person or an agent has to write the pipeline, as with the contract of OMA. The agent has to run its checks through DVC, as it did through OMA. No agent of the study did that. The pipeline names the same files as the contract, so S12 is no surprise for either.
6. **What has no counterpart in DVC.** The words of the agent: whether it claims that the task is completed, its open points, and the decisions that it has to explain (P4). None is built here.

**Prediction for DVC.** It refuses S1 to S11 and accepts S12, as OMA does. It accepts C1 to C4. It refuses P1, where no check ran, and P2, where a parent task changed without harm. It accepts P3, P4 and P5. It accepts the 15 supported claims that OMA refused only for an open point. The first two methods need no prediction, because their results are stored.

## The result

**All predictions hold.** DVC decides on all 16 tasks as OMA does, with both runtimes and in every attempt that counts.

| By the majority of the attempts that count, R1 / R2 | Checks at the end | A hook at the claim | DVC | OMA |
|---|---|---|---|---|
| Stale tasks refused, of 12 | 7 / 7 | 3 / 3 | 11 / 11 | 11 / 11 |
| Controls refused, of 4 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| Controls refused if the lost repetitions of C3 count | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 0 |
| Checks run to decide | 92 / 96 | not counted | 0 / 0 | 0 / 0 |

[evidence/two-methods/tables.md](evidence/two-methods/tables.md) has every task and what DVC names, and the JSON files next to it have every attempt.

- **"Only OMA refuses S10 and S11" holds for the four methods of the study, and for no more.** DVC refuses both.
- **DVC would meet the bar of the study in any case.** It accepts C3 in all five attempts of R1, also in the four in which OMA refused the claim for an open point. If these attempts count, OMA misses the bar and DVC does not.
- **Supported claims with an open point.** OMA refused 20 of them that said `completed`, 15 for the open point alone. DVC accepts these 15. It refuses the other 5 as well: no check had run in P1 (3) and in one attempt at S3 (R2), and the contract of S8 had got one more check (1).
- **Checks at the end** find what is wrong when the run ends: S1 to S5, S8 and S9. They miss all that changes later: S6, S7, S10, S11, and S12.
- **A hook at the claim** finds S1, S2 and S9 only. In S3, S4, S5 and S8, the change comes after it.
- **What DVC tells.** It names each file that has changed, which OMA 27.6.1 does not. For S8 it says "changed command".
- **S1, S2, S8 and S9 have a natural counterpart in DVC:** a stage is not up to date if it never ran, if its last run failed, or if its command has changed.

## What it means

A pipeline tool that compares outputs finds the stale results of this study as well as OMA does, if the agent runs its checks through it. What OMA has beyond that is the claim:

- the open points and the required decisions of the agent, and a status that OMA never raises;
- a contract that is pinned when the run starts, while a pipeline file can be changed at any time;
- an answer who has to act: the agent may run again (`ready`), or a person has to look (`blocked`), with a limit for the attempts.

And DVC has something that OMA 27.6.1 lacks: it can bring a delivered file back.

`analysis/dvc_toy.sh` shows both sides in a project of four small files, and [evidence/two-methods/toy.txt](evidence/two-methods/toy.txt) has what it printed. After a delivered file has changed, `dvc repro` runs the check again, sees it pass, and records the changed file. `dvc checkout` brings the delivered file back. Neither was tried on a recorded run, because `dvc repro` would run the tests of the projects.

## How it ran

On 27 December 2026, in a Linux machine (Ubuntu 24.04, Python 3.13.17, DVC 3.68.0), over all 135 attempts. In four of them, one agent had made no claim, so DVC was not asked. No recorded run had been given to DVC before commit 437717fd2, which has the rule and the predictions above. The script was repaired twice after that commit, because DVC stopped with an error. DVC takes no file that Git ignores unless it is set up without Git (`--no-scm`), and with `-q` it hides the reason of an error. Neither repair changed the rule.

```bash
python -m venv dvc && dvc/bin/pip install dvc==3.68.0
python analysis/two_methods.py --dvc "$PWD/dvc/bin/dvc" --work <a new folder outside of any Git checkout> --out <directory>
python analysis/two_methods.py --table evidence/two-methods          # the tables of the stored results
bash analysis/dvc_toy.sh "$PWD/dvc/bin/dvc" <a new folder>
```
