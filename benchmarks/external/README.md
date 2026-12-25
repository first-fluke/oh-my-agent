# External benchmarks

This directory holds benchmark tracks that are **not** part of the generated
[`benchmarks/README.md`](../README.md) scoreboard.

The main scoreboard compares Claude Code harnesses on one prompt with a fixed
model. External tracks may use different models, executors, task sets, and
scoring, so their numbers are **not comparable** to the main table. Keep them
separate and link the methodology instead of merging scores.

| Track | What it measures | Report |
|---|---|---|
| Main harness benchmark | OMA vs vanilla / omc / ecc / superpowers on one build prompt | [`benchmarks/README.md`](../README.md) |
| Harness² external | Agent task success on JobBench / LAB / WorkBuddy-Bench via OpenCode or Codex | [`harness2/README.md`](harness2/README.md) |
| SkillsBench | 84 of 87 v1.1 tasks graded, OMA/Codex only. No run without OMA, so no gain can be read from it | [`skillsbench/README.md`](skillsbench/README.md) |
| WorkBuddy-Bench | 200 of 260 tasks graded, OMA/Codex only. No run without OMA, so no gain can be read from it | [`workbuddy/README.md`](workbuddy/README.md) |
| Paired Harbor | Bare Codex vs Codex + OMA on Terminal-Bench 4.1.0 through the canonical runner; the only track with a control arm. Stopped after four pairs, no conclusion | [`harbor-paired/README.md`](harbor-paired/README.md) |

External tracks are opt-in and manual. They are not release gates and do not
auto-update any README.

## Full SkillsBench and WorkBuddy run

Both full runs are finished. SkillsBench graded 84 of 87 tasks and WorkBuddy
graded 200 of 260 tasks. The other 60 WorkBuddy tasks, all of them Security
tasks, were not run because the provider refused them. Neither track has a run
without OMA, so no gain can be read from the scores. Each track's README has
the numbers, the conditions and the receipts.

View the state of a run without changing it:

```bash
python3 benchmarks/external/full_run.py status
```

After preparing the upstream checkouts and inventories as described in each
track, start or resume the queues again with:

```bash
python3 benchmarks/external/full_run.py run --retry-errors
```

Runtime state and private logs are under `~/.cache/oma-benchmarks/`. Failed
setup, unavailable resources, model quota, and failed judging retain explicit
statuses; they do not become zero scores. `mean_of_scored_tasks` describes
completed tasks only. Check `all_scored` and coverage before treating a run
as complete.
