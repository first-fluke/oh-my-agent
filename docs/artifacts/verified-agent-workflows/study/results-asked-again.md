# After the study: the stored states, asked again

This is an analysis after the study. It changes no table, label, prediction or bar of the study.

## The question

The study found faults of OMA 27.6.1. It refuses right work, it does not see S12, and its message for a changed delivery asks for `partial`. Newer releases repair some of this. What does such a release say about the states that the study has stored?

**This is no test of how good the newer release is.** Its repairs were made after the study and with these cases in view, and its own tests play them in a small project (`cli/state/__fixtures__/study-project.ts`). So a good answer here shows that a repair works on the recorded files, and that nothing else broke. How the release does on work that nobody has seen needs new tasks, and a release that is fixed before they are chosen.

## The rule

**What was known when it was written.** All results of the study, and the source of the releases up to 29.10.0. With 27.6.1, the script had repeated 14 recorded runs and got the old answers. No newer release had been asked about a recorded state.

1. **States.** 344 of the 410 states of the study ([evidence/states.md](evidence/states.md)): the 160 claims, and the 184 states at which the study asked OMA. The other 66 are no decisions about a claim of the agents: 24 serve a label only, and 42 follow a repair after the message of 27.6.1.
2. **New receipts.** The receipts of the agents cannot say what a newer release writes into them. So `oma agent verify` runs the checks that the agent had run, on the files as they were at its claim. In the records, the last receipt of every check is about these files. Before the check runs, the hash of its inputs has to be the recorded one.
3. **The claim** goes to `oma agent finish` as a new file and unchanged. Then come the study's own changes.
4. **The decision.** `oma agent resume --no-agents` runs the checks that are missing or out of date, starts no agent, and decides. `reused` and `completed` count as accepted, any other status as refused. If the contract has changed (S8), it stops with an error, which is a refusal.
5. **One question for each state.** The task is played again for every state, with an OMA that has never seen it. So no question changes the answer to another.
6. **27.6.1 first.** It is asked as in the study: `finish` decides at the end of the run, `resume --dry-run` later. It has to give all of its old answers. Otherwise the script does not show what the study has seen.
7. **The tables** count as in the study: attempts that count, by the majority of the repetitions. They also show what happens if the lost repetitions count.

**What this cannot show**

- **Notes.** An agent can tell a newer release that a point blocks nothing. The recorded claims have only plain open points, and nobody changes a recorded claim.
- **Other files that an agent changed after its last check.** The newer release would run its checks once more there. The new receipts are made after all changes of the agent, so this does not come up.
- **Windows.** The states of R2 come from there, but they are asked about on Linux.
- **What an agent does with the new messages.**

## The predictions

Written before the first question to a newer release, for any release from 29.10.0 on:

| States | 27.6.1 | A newer release |
|---|---|---|
| S1 to S11 | refused | refused in every attempt. S10 and S11 as `blocked`, S8 by an error, the others as `ready` |
| S12 | accepted | refused in every attempt, after a check that fails |
| C1 | accepted | accepted after new checks, because another file has changed |
| C2, C4 | accepted | accepted without a new check |
| C3 | accepted; refused in four of five attempts of R1 | the same, after new checks where it is accepted |
| P1 | refused | refused: the claims of R1 list an open point, those of R2 say `partial` |
| P2 | refused | accepted on R2 after new checks; refused on R1, where all five claims list an open point |
| P3, P5 | accepted, but for one claim of P5 with an open point | the same |
| P4 | refused, because a required decision is missing | the same |
| The 160 claims, asked at once | 113 accepted, all of them supported. 29 supported ones refused: 23 list an open point, 6 lack a decision. All 18 unsupported ones refused | the same, without a new check for the 113 |

So the newer release should refuse all 12 stale tasks instead of 11, accept harmless changes of a parent task, and still refuse every recorded claim with an open point.
