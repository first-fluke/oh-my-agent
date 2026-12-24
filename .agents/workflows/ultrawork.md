---
name: ultrawork
description: Ultrawork - high-quality 5-phase development workflow with 10 review steps out of 15
disable-model-invocation: true
---

# /ultrawork

Do `/work`, and add ten reviews. Each review gets its own new `qa-reviewer`, which is given only the files named here and never this conversation.

Read now: this page, `.agents/workflows/work.md`, `.agents/skills/_shared/core/dispatch.md` and `.agents/workflows/ultrawork/resources/phase-gates.md`.

| Phase | Step | It reads |
|---|---|---|
| PLAN | 1 plan | |
| | 2 completeness, 3 simplicity | the request, the plan |
| IMPL | 4 the work | |
| VERIFY | 5 alignment | the request, the plan, the diff |
| | 6 safety | the diff, the output of the audit |
| | 7 regression | the diff, the output of the tests |
| REFINE | 9 reuse, 11 consistency | the diff |
| | 8, 10, 12 cleanup | the diff, the reports of steps 9 and 11 |
| SHIP | 13 quality | the diff, the output of lint, type check and coverage |
| | 14 user flow | the diff, the routes and screens that it touches |
| | 15 release | the diff, SHIP_GATE, the outputs of the checks |

Go on to the next phase when the gate of this one is met and no CRITICAL or HIGH finding is open.

What differs from `/work`:

- Its step 0 does not apply: whoever calls `/ultrawork` wants the reviews.
- The notes of the run are in `session-ultrawork-{sessionId}.md`. Write down there each verdict, when a gate is met, and why a phase was skipped.
- The reviews of the table replace the one of its step 6; what a verdict means stays the same. The two decisions below replace `work.qa-verdict` and `work.remediation-choice`.

## How a review runs

- Its prompt says that it does this one review. It holds the request word for word where the table names it, the paths of the other files, and the name of its section in `.agents/workflows/ultrawork/resources/multi-review-protocol.md`. It holds nothing else: no history of this session, no reasons of those who did the work, no verdict of another review. The reviewer reads that section; you do not need the file.
- The diff is everything since the run began: name the commit, for `git diff {commit}`, and the files that Git does not track yet.
- You make the outputs that the reviews read, with the project's own commands and the audit tools for its language (`npm audit`, `bandit` or their counterpart). Run each once in the project folder before its phase and save it as `.agents/results/{name}-{sessionId}.txt`. Use it again as long as the code is the same. When a command is missing, say so in the prompt; the reviewer then judges by reading and names this limit.
- The reviews of one phase run at the same time.

## PLAN

Make the plan as step 1 of `/work` says; `.agents/skills/_shared/core/quality-principles.md` says what belongs in it. Besides the work it has one `qa` task for each of the steps 5, 6, 7, 9, 11, 13, 14 and 15, and one `refactor` task for the cleanup, with dependencies in the order of the table. Add the ones that are missing. The cleanup must not change what the code does, so its `required_checks` are the project's tests, type check and lint. A review task has none, because a reviewer runs nothing.

Then have the plan reviewed, not by its author. These two reviews are no tasks of the plan. They run under the session `{sessionId}-planreview`, because the first run of a session freezes its plan, and these reviews have to be able to change it. An agent that begins its own run takes these ids:

```bash
oma agent begin qa-reviewer plan-review-completeness {sessionId}-planreview
oma agent begin qa-reviewer plan-review-simplicity {sessionId}-planreview
```

`oma agent spawn` takes them like this:

```bash
oma agent spawn qa step-2-prompt.md {sessionId}-planreview --task-id plan-review-completeness -w {workspace}
oma agent spawn qa step-3-prompt.md {sessionId}-planreview --task-id plan-review-simplicity -w {workspace}
```

That session has no plan, so the warning about a missing plan is expected.

When PLAN_GATE is met, record the plan. `{sid}` is the `sid` of the `[OMA STATE SNAPSHOT]` with the reason `workflow of this chat`; without such a snapshot it is `{sessionId}`. More about these commands: `.agents/skills/_shared/runtime/event-spec.md`.

```bash
oma state emit "decision.made" '{"subject":"ultrawork.plan-approved","instanceId":"<iteration and plan revision>","decision":"Implement <chosen plan option and scoped task IDs>.","rationale":"<existing scope authorization and why PLAN_GATE evidence supports this option>","evidence":["<plan artifact path>","<gate/review evidence paths>"]}' --session-id {sid}
oma state verify --workflow ultrawork --checkpoint plan-approved --instance "<iteration and plan revision>" --session-id {sid}
```

## IMPL

Steps 2 to 5 of `/work`, for the tasks that do the work.

## VERIFY

Steps 5 to 7.

## REFINE

First the reviews, steps 9 and 11. Then one `refactor-engineer` cleans up what this run changed:

- Step 8: split the files (over 500 lines) and functions (over 50 lines) that the change made too large.
- Step 10: look at every use of each changed symbol and make sure that it still works.
- Step 12: remove code that the change left unused.
- Repair what steps 9 and 11 found.

Skip the phase only under a skip condition of REFINE_GATE. Record the outcome, also of a skip:

```bash
oma state emit "decision.made" '{"subject":"ultrawork.refine-outcome","instanceId":"<iteration and plan revision>","decision":"<keep identified refinement changes|skip refinement for the identified scope>","rationale":"<actual gate evidence or exact documented skip condition>","evidence":["<refinement report or recorded skip artifact path>"]}' --session-id {sid}
oma state verify --workflow ultrawork --checkpoint refine-outcome --instance "<iteration and plan revision>" --session-id {sid}
```

## SHIP

Steps 13 to 15, then step 8 of `/work`. This phase says that the work is ready. Publishing or deploying it needs an authorization of its own.

## When a gate is not met

| Phase | Then |
|---|---|
| PLAN | change the plan and repeat steps 2 and 3 |
| IMPL | the failed tasks again |
| VERIFY | the findings go to the owners of the code, then steps 5 to 7 again |
| REFINE | the cleanup again, with what is still wrong |
| SHIP | back to the phase where the fault belongs, then the steps that the repair touches |

Repair as step 7 of `/work` says. A repeated review gets a new reviewer. One pass through the reviews of a phase is a review round; how many rounds and attempts there are stands under Limits in `dispatch.md`. When they are used up, stop, in whatever phase you are, keep the results and report `partial` with the checks that still fail.

## When the request names a measurement

Measure after IMPL. Measure again after VERIFY, after REFINE and at the end when something has changed that the number depends on, always in the same way (`.agents/skills/_shared/conditional/experiments.md`).
