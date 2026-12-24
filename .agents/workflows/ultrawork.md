---
name: ultrawork
description: Ultrawork - high-quality 5-phase development workflow with up to ten reviews, as many as the change needs
disable-model-invocation: true
---

# /ultrawork

Do `/work`, and add the reviews that the change needs, up to ten. Each row of this table is the work of one new `qa-reviewer`, which is given only the files named here and never this conversation.

| Phase | Id | Reviews | Due when | It reads |
|---|---|---|---|---|
| PLAN | `plan` | completeness, simplicity | the plan has more than one task for the work | the request, the plan |
| VERIFY | `verify` | alignment, safety, regression | always | the request, the plan, the diff, the outputs of the audit and the tests |
| REFINE | `refine` | reuse, consistency, quality | more than 50 lines changed | the diff, the outputs of lint, type check and coverage |
| SHIP | `flow` | user flow | the change touches screens, routes or texts that a user sees | the diff, the routes and screens that it touches |
| SHIP | `release` | release | the change touches migrations, secrets or the deployment | the diff, SHIP_GATE, the outputs of the checks |

Read now: this page, `.agents/workflows/work.md`, `.agents/skills/_shared/core/dispatch.md` and `.agents/workflows/ultrawork/resources/phase-gates.md`.

Go on to the next phase when the gate of this one is met and no CRITICAL or HIGH finding is open.

What differs from `/work`:

- Its step 0 does not apply: whoever calls `/ultrawork` wants the reviews.
- The notes of the run are in `session-ultrawork-{sessionId}.md`. Write down there each verdict and when a gate is met.
- The reviews of the table replace the one of its step 6; what a verdict means stays the same. The two decisions below replace `work.qa-verdict` and `work.remediation-choice`.

## Which reviews are due

Decide `plan` when the plan stands, and the others after IMPL, from the diff. Before a reviewer starts, its entry is in `.agents/results/reviews-{sessionId}.json`, with a reason that a reader can check:

```json
{
  "plan": { "due": true, "why": "4 tasks" },
  "verify": { "due": true, "why": "always" },
  "refine": { "due": false, "why": "31 changed lines" },
  "flow": { "due": false, "why": "only the API changed" },
  "release": { "due": true, "why": "migration 0042 adds an index" }
}
```

- At the end the file holds all five ids. Changed lines are the added and the removed ones, without generated files.
- When the user asks for a review that is not due, or wants to do without one, that is the reason.
- `verify` is the exception: it always runs. A user who wants to do without it uses `/work`, which reviews the merged result once.
- A review that is due is never left out to save time or cost. A repair can make another one due: change its entry, then start it.

## How a review runs

- The first run of a session freezes its plan, but a review can still change the plan, or become due later. So all reviews run in the session `{sessionId}-reviews`, with their id as the task id. That session has no plan, so the warning about a missing plan is expected. The first line is for an agent that begins its own run:

  ```bash
  oma agent begin qa-reviewer {id} {sessionId}-reviews
  oma agent spawn qa {id}-review-prompt.md {sessionId}-reviews --task-id {id} -w {workspace}
  ```

- Its prompt says that it does the reviews of this one row. It holds the request word for word where the table names it, the paths of the other files, and the name of its section in `.agents/workflows/ultrawork/resources/multi-review-protocol.md`. It holds nothing else: no history of this session, no reasons of those who did the work, no verdict of another review. The reviewer reads that section; you do not need the file.
- The diff is everything since the run began: name the commit, for `git diff {commit}`, and the files that Git does not track yet.
- You make the outputs that the reviews and the gates need, with the project's own commands and the audit tools for its language (`npm audit`, `bandit` or their counterpart). Run each once in the project folder before its phase and save it as `.agents/results/{name}-{sessionId}.txt`. Use it again as long as the code is the same. When a command is missing, say so in the prompt; the reviewer then judges by reading and names this limit.
- Two reviews of one phase run at the same time.

## PLAN

Make the plan as step 1 of `/work` says; PLAN_GATE says what it has to hold. A review is no task of it; take such a task out. Besides the work it has one `refactor` task for the cleanup of REFINE, which depends on all the others; add it when it is missing. The cleanup must not change what the code does, so its `required_checks` are the project's tests, type check and lint.

The `plan` review comes before the first task starts. When PLAN_GATE is met, record the plan. `{sid}` is the `sid` of the `[OMA STATE SNAPSHOT]` with the reason `workflow of this chat`; without such a snapshot it is `{sessionId}`. More about these commands: `.agents/skills/_shared/runtime/event-spec.md`.

```bash
oma state emit "decision.made" '{"subject":"ultrawork.plan-approved","instanceId":"<iteration and plan revision>","decision":"Implement <chosen plan option and scoped task IDs>.","rationale":"<existing scope authorization and why PLAN_GATE evidence supports this option>","evidence":["<plan artifact path>","<gate/review evidence paths>"]}' --session-id {sid}
oma state verify --workflow ultrawork --checkpoint plan-approved --instance "<iteration and plan revision>" --session-id {sid}
```

## IMPL

Steps 2 to 5 of `/work`, for the tasks that do the work. Then decide which of the other reviews are due.

## VERIFY

The `verify` review.

## REFINE

This phase takes place when the `refine` review is due. When it is not, the `refactor` task stays without a run, and the work still counts as complete. Otherwise the review comes first. Then one `refactor-engineer` cleans up what this run changed:

- Split the files (over 500 lines) and functions (over 50 lines) that the change made too large.
- Look at every use of each changed symbol and make sure that it still works.
- Remove code that the change left unused.
- Repair what the review found.

Record the outcome, also when the phase does not take place:

```bash
oma state emit "decision.made" '{"subject":"ultrawork.refine-outcome","instanceId":"<iteration and plan revision>","decision":"<keep identified refinement changes|skip refinement for the identified scope>","rationale":"<gate evidence, or why the refine review is not due>","evidence":["<report of the cleanup, or the path of reviews-{sessionId}.json>"]}' --session-id {sid}
oma state verify --workflow ultrawork --checkpoint refine-outcome --instance "<iteration and plan revision>" --session-id {sid}
```

## SHIP

The `flow` and the `release` review, then step 8 of `/work`. The report also names the reviews that were not due, each with its reason. This phase says that the work is ready. Publishing or deploying it needs an authorization of its own.

## When a gate is not met

| Phase | Then |
|---|---|
| PLAN | change the plan and review it again |
| IMPL | the failed tasks again |
| VERIFY | the findings go to the owners of the code, then `verify` again |
| REFINE | the cleanup again, with what is still wrong |
| SHIP | back to the phase where the fault belongs, then the reviews that the repair touches |

Repair as step 7 of `/work` says. Before you repair what a review found, ask `oma goal cycle --session-id {sessionId}-reviews --task-id {id}` whether it can take place once more (Limits in `dispatch.md`); a repeated review gets a new reviewer. When no round (exit code 3) or no attempt is left, stop, in whatever phase you are, keep the results and report `partial` with the checks that still fail.

## When the request names a measurement

Measure after IMPL. Measure again after VERIFY, after REFINE and at the end when something has changed that the number depends on, always in the same way (`.agents/skills/_shared/conditional/experiments.md`).
