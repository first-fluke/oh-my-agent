# Verified agent workflows

Materials for the tool paper on [OMA](https://github.com/first-fluke/oh-my-agent) (oh-my-agent). When a coding agent says that a task is completed, OMA decides whether the claim may be accepted. It looks at the recorded checks, at the inputs of the task as they are now, and at the files that the agent delivered.

| Folder or page | What it is |
|---|---|
| [study/](study/README.md) | The study: 16 tasks and 5 probes with real agents, two runtimes, every record |
| [demo/](demo/README.md) | One task of the study to repeat on your own computer, without a model |
| [protocol.md](protocol.md) | The rules by which OMA decides |

All of this is about one release, `oh-my-agent@27.6.1` (tag `cli-v27.6.1`). [One analysis after the study](study/results-asked-again.md) asks two newer ones. [The last section](#earlier-material-oma-20103) is about older material, for 20.10.3.

## The study

**Question.** Does OMA refuse a claim whose evidence no longer holds, and does it accept the others?

**Set-up.** The 16 tasks come from real commits of four open-source projects, two in Python and two in JavaScript. In the 12 "stale" ones, the evidence does not support the claim when it is decided: it is missing, too narrow, failed or out of date. The other 4 are controls. Four methods decide on the same states: no gate, a hash cache, a new run of all checks, and OMA. Two runtimes worked on all tasks, with three repetitions each: Claude Code with Claude Opus 5.5 on Linux (R1), and OpenHands with GPT-6 Luna on Windows (R2). The design, the tasks and the predictions were published before the first run.

**Result.** The first number is R1, the second one R2. The checks are those over all tasks and probes. For "refused", the pages of the study say "blocked".

| Method | Stale tasks refused, of 12 | Controls refused, of 4 | Checks run to decide |
|---|---|---|---|
| No gate | 0, 1 | 0, 0 | 0, 0 |
| Hash cache | 9, 9 | 0, 0 | 66, 69 |
| New run of all checks | 10, 10 | 0, 0 | 119, 126 |
| OMA | 11, 11 | 0, 0 | 0, 0 |

This meets the bar that the design had set: at least 11 stale tasks and no control, on each runtime. But the table needs these sentences next to it:

- **OMA refused right work.** It accepts no claim that lists an open point, even if all checks have passed. On R1 it refused four of the five attempts at the control C3 for this reason. The rule of the study leaves such attempts out, so C3 counts with one repetition. If they counted, OMA would have refused one of the four controls on R1, and the bar would be missed.
- **Its lead over the hash cache is two tasks,** S10 and S11, in which a delivered file changes. In the other nine stale tasks that OMA refuses, the cache decides alike. There OMA only saves the new run of the checks.
- **It misses S12,** in which a file changes that the contract does not name. A new run of the checks finds it.
- **No method notices a wrong product that passes its checks.** That was so in two of the four controls, on both runtimes.
- **The study set up every stale state that counts.** Of the 96 claims whose state it had not touched, none was unsupported.
- **When a delivered file had changed, an agent that was to repair only the evidence ended none of 12 blocks.** An agent that did the task again ended 11 of 12.

| Where | What |
|---|---|
| [results-r1.md](study/results-r1.md) | R1 against the predictions, and both runtimes next to each other |
| [results-r2.md](study/results-r2.md) | R2 alone |
| [results-overhead.md](study/results-overhead.md) | The time that OMA adds to a check, and the bytes that it stores |
| [results-lost-line.md](study/results-lost-line.md) | An analysis after the study: what a lost line does to the patches of the other tasks |
| [results-two-methods.md](study/results-two-methods.md) | Another one: what a check when the agent stops and what the pipeline tool DVC say about the recorded runs. DVC decides on all 16 tasks as OMA does |
| [results-asked-again.md](study/results-asked-again.md) | A third one: what releases 29.12.1 and 29.15.1 say about the recorded states. Both refuse all 12 stale tasks and no control, and still every recorded claim that lists an open point |
| [evidence/states.md](study/evidence/states.md) | Where the 410 labeled states come from |
| [evidence/tables.md](study/evidence/tables.md) | Every number, made by a script from the records |
| [DESIGN.md](study/DESIGN.md) | The design, its amendments before the first run, and all that happened after it ("Deviations") |

### Check the results without a model

Use a clone of the repository. The archives that GitHub offers for download leave out the raw output of the runs.

1. **Make all tables again from the records.** This needs Python 3.9 or later and takes a second:

   ```sh
   cd docs/artifacts/verified-agent-workflows/study
   python3 analysis/tables.py evidence --out /tmp/oma-tables > /dev/null
   diff /tmp/oma-tables/tables.md evidence/tables.md && echo "the same tables"
   python3 analysis/lost_line.py --table evidence/lost-line | diff - evidence/lost-line/tables.md && echo "the same tables"
   python3 analysis/two_methods.py --table evidence/two-methods | diff - evidence/two-methods/tables.md && echo "the same tables"
   python3 analysis/asked_again.py --table evidence/asked-again | diff - evidence/asked-again/tables.md && echo "the same tables"
   python3 analysis/states.py evidence | diff - evidence/states.md && echo "the same tables"
   ```

2. **Look into a run.** Each attempt has a folder, for example `study/evidence/R1/S10/attempt-1/`: `result.json` has every decision and label, and `raw.zip` has the events of the agent, OMA's own records, and the states of the project as patches.
3. **Label every state again.** The second pass of the oracle builds each state from its record and runs the checks and upstream's tests on it. It ran on another computer and gave the same label for all 410 states. In a fork, start the workflow "Study self-test" with the input `second_pass`: 12 jobs of one to ten minutes for each runtime.
4. **Run the harness with a script in place of the agents.** The same workflow does this for every change of the study, on Linux and on Windows. [study/README.md](study/README.md) says what each part does.

## Try the tool

[demo/](demo/README.md) repeats task S10 in 13 steps. It takes one or two minutes on Linux, on macOS or in a container, and needs no model. One lost line in a delivered patch makes OMA say `blocked`, although both tests still pass. Two steps show what OMA misses and what it wrongly refuses. In the last two, OMA starts the agents of a session itself, and a script plays them.

To use OMA in a project of your own, see the [documentation of the tool](https://github.com/first-fluke/oh-my-agent). Its newest release may have other rules than those in [protocol.md](protocol.md).

## Earlier material (OMA 20.10.3)

This folder first held examples for `oh-my-agent@20.10.3` (commit `6df65bc42db756f2e7dd73c8f3d48fc474cb3ae7`): a request limiter in JavaScript with three tasks, and scripted edits in place of an agent. The study does not use them. They stay here with their recorded output, and they still need that release. [protocol.md](protocol.md#what-changed-since-20103) says what has changed since then.

| Material | What it is |
|---|---|
| `demo.py` | Seven situations and nine observations, with the published package and `npx`. Start it with `python3 demo.py` |
| `review_experiments.py`, [review-comparison.md](review-comparison.md) | OMA's scheduler next to a new run of all checks and two hash caches. It needs the source at that commit, and Bun |
| `compare.py`, [comparison.md](comparison.md) | An older comparison of decisions only |
| [evidence/](evidence/) | What they printed. These records keep the local paths of the computer that made them |

They show how the rules work on one example. They do not show how well agents work with them, and their caches were written for the comparison. They are not runs of Bazel or Shake.
