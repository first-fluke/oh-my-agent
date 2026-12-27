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

## The result

**Every prediction holds, in every attempt.**

| By the majority of the attempts that count, R1 / R2 | 27.6.1 | 29.12.1 |
|---|---|---|
| Stale tasks refused, of 12 | 11 / 11 | 12 / 12 |
| Controls refused, of 4 | 0 / 0 | 0 / 0 |
| Controls refused if the lost repetitions of C3 count | 1 / 0 | 1 / 0 |
| Checks that OMA ran itself to decide | 0 / 0 | 45 / 43 |

[evidence/asked-again/tables.md](evidence/asked-again/tables.md) has every task and the counts over all 160 claims. The JSON files next to it have every answer with its reason.

- **27.6.1 repeats the study.** It gives its old answer at all 184 states at which the study asked it, and at the 130 claims that nothing had touched before the question.
- **Nine of the 344 answers differ,** the six at S12 and the three at P2 on R2. The label of the study says that 27.6.1 was wrong there. No answer changed the other way.
- **S12 is refused now.** An undeclared file has changed, so 29.12.1 runs the checks again, and one fails.
- **The price is a new check after a harmless change.** In C1 and C3 another file has changed as well. The checks pass again, and the claim is accepted. In all 16 tasks, OMA ran 45 and 43 checks to decide. The hash cache had run 60 for each runtime, and the full re-execution 92 and 96.
- **P2 is accepted on R2.** A parent task has changed without harm. The checks of both tasks run once more and pass. 27.6.1 asked for a new run of the agent.
- **The open points stay.** At the claim, 29.12.1 refuses the same 29 supported claims as 27.6.1: 23 list an open point, and 6 lack a decision that the contract asks for (P4). So on R1 it refuses C3 in four of five attempts, too. If the lost repetitions count, it misses the bar of the study as 27.6.1 does.
- **The 18 unsupported claims are refused, and all 113 accepted ones are supported,** with both releases.
- **It names the changed file** where a change is the reason (S3 to S7, S10 to S12). 27.6.1 does not. One answer names it only in the field `changed`: in an attempt of R2 at S3, the claim delivers this file itself.

**Rule 2 did not hold for S9.** In 10 of the 270 checks of the agents, the inputs have another hash than in the record, all of them in S9. This is the only Python task that declares the folder of a package. In R1's attempts 2 and 3, the agent had started Python itself before its checks. On R2, OpenHands is a Python program and loaded the project's own `packaging` when it started, because the harness sets `PYTHONPATH=src`. Both left a folder `__pycache__` there. Git ignores it, so no record has it. It was there before the first check and did not change afterwards, so no decision of the study rests on it. All 270 checks end with the status of the record.

## What it means

The repairs do on the recorded files what they are for, and no answer that was right before is wrong now. That is all that this shows, because the repairs were made with these cases in view. What 27.6.1 refused for an open point stays refused: the newer release has a list for notes that block nothing, but these agents did not know it. Whether agents use it as meant needs new runs.

## How it ran

On 27 December 2026 in CI (run 51990995148), in 20 jobs on Ubuntu 26.04 with Node.js 26. No newer release had been asked about a recorded state before commit ca86907d4, which has the rule and the predictions above. A trial with 29.10.0 on the same day gave the same decisions. That release has neither the list for notes nor the rule that a claim file must not be older than its run. The numbers here are those of 29.12.1.

```bash
npm install --ignore-scripts --prefix old oh-my-agent@27.6.1
npm install --ignore-scripts --prefix new oh-my-agent@29.12.1
python analysis/asked_again.py --cli old/node_modules/oh-my-agent/bin/cli.js --cli new/node_modules/oh-my-agent/bin/cli.js \
  --work <a new folder outside of any Git checkout> --out <directory>
python analysis/asked_again.py --table evidence/asked-again          # the tables of the stored answers
```

## Once more, with release 29.15.1

Round two ([DESIGN-2.md](DESIGN-2.md)) tests release 29.15.1. The same states go to this release too, by the same rule, so that one newer release stands for both. Two changes since 29.12.1 concern the protocol: the checks decide now before a changed delivered file does (#1729), and a check that failed inside the session of an agent runs once more outside of it (#1735).

**The prediction,** written on 27 December 2026 before this release had been asked about a recorded state: at each of the 344 states, the same decision as from 29.12.1. One thing is new, at S6 on R2. The changed file is an input there, and a delivered file as well. 29.12.1 refused without a check. 29.15.1 runs the two checks first, and `suite` fails. So in the 16 tasks it runs 49 checks for R2 and not 43. For R1, it stays at 45. The second change shows nothing here, because the new receipts are made outside of any agent.

**The result: the prediction holds at every state.** The decisions are those of 29.12.1 at all 344 states, and so are the statuses. The checks that it ran differ only in the three attempts of S6 on R2, where it runs two each. That makes 49 for R2 and still 45 for R1. The bar comes out as with 29.12.1: 12 of 12 stale tasks refused and no control, one control on R1 if the lost repetitions count, and the same 29 supported claims refused.

This ran on 27 December 2026 in CI (run 52029635884) with `oh-my-agent@29.15.1`, as described under "How it ran". 27.6.1 was asked once more beside it and gave its old answers again, all 42 files byte for byte. What this can show is as little as before: these states were known when the repairs were made. The new tasks of round two are the test.
