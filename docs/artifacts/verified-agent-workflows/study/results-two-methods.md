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

No result yet.
