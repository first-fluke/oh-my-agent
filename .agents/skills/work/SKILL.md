---
name: work
description: Canonical multi-agent workflow that loads or creates a plan, dispatches parallel specialist agents, monitors progress, verifies results, and runs QA review
disable-model-invocation: true
metadata:
  oma-kind: workflow
---

# /work

Several agents work on one request. This session coordinates them: it plans, starts them, checks, merges, has the result reviewed and reports.

Read now: this page and `.agents/skills/_shared/core/dispatch.md` (where an agent runs, how to start it, its receipt, limits, merging).

Read only when it happens:

| When | Read |
|---|---|
| There is no plan for this request | `.agents/skills/plan/SKILL.md` |
| You write notes or reports of the run | `.agents/skills/_shared/runtime/memory-protocol.md` |
| A task failed, or its evidence is refused | `.agents/skills/_shared/runtime/result-contract.md`, "Plan lineage and evidence failures" |
| The request asks for a measured comparison | `.agents/skills/_shared/conditional/experiments.md` |
| A decision needs more than the commands below | `.agents/skills/_shared/runtime/event-spec.md` |
| Missing rights, a deadline, a cancellation | `.agents/skills/_shared/core/execution-policy.md` |

## 0. Does this need a team?

When one agent can finish the change and the user did not ask for a team, use the owning skill, or give the work to the one role that has it (`engineer` when no single role has all its skills), and stop here. Create no session, no plan and no notes.

## 1. Plan

1. **Session**: one `{sessionId}` names all of this run. `.agents/skills/_shared/runtime/memory-protocol.md`, "The id of a run", says which: that of a caller such as `/oma-mode`, that of the run you go on with, the `sid` of the hook, or a new one. A second goal never takes the id of an earlier one. Write the id, the start time, the commit (`git rev-parse HEAD`) and the request into `session-work-{sessionId}.md`, and the hook's `sid` when the id is another. When the user names a time limit, also run `oma goal set --session-id {sessionId} --budget-minutes {n}`: the Stop hook then lets the session end at that time.
2. **Plan**: take `.agents/results/plan-{sessionId}.json`. Without it, read the `description` of the plans in `.agents/results/`. Take one only when the user named it or its goal is the goal of this request, and say in one line which plan you load. Its `session_id` is then the `{sessionId}` of this run, unless a caller gave you one, and the notes move to it. Otherwise follow `.agents/skills/plan/SKILL.md` with this `{sessionId}`.
3. A plan is **usable** when every task has an agent, a priority tier, its dependencies and acceptance criteria, when the dependencies have no cycle, and when no task plans or reviews the plan itself. The review of step 6 is a task of the plan as well, for `qa` and without `required_checks`; add it when it is missing. Start nobody without a usable plan.
4. Show the tasks, their agents and the order, then go on. Ask only for a decision that is missing or for rights that the request does not give. Stop when the user does not want a plan or the request is too vague to divide.

The first start of a task freezes the plan. After that, change no task, criterion, check or limit, and add no task that plans, reviews the plan or repairs evidence. When the goal itself changes, report this run as `partial` and begin a new session.

## 2. Start

1. Choose the references of each task: the installed skill whose `description` matches it, and a second one only when the match is unsure or a dependency needs it. They are hints for the agent and restrict nothing.
2. Write down the tasks with agent, tier and references, in `task-board-{sessionId}.md` or, inside Orca, as Orca Tasks.
3. Start every task whose dependencies are done, as `dispatch.md` says. `.agents/skills/oma-orchestration/resources/subagent-prompt-template.md` is a form for the prompt. API contracts are in `.agents/results/api-contracts/` or `docs/plans/contracts/`.

## 3. Wait

Wait for the message that an agent is finished. Only where the host sends none, one session asks `oma agent status {sessionId} {role}` at growing intervals.

When an agent seems to stand still, look at its notes and at what is missing, not at the clock. Before you start its task again, save what it has done and make sure that the old run has ended. After a cancellation or a passed deadline start nothing new, neither checks nor repairs.

## 4. Check

For each finished task:

1. `oma agent status {sessionId} {role}` says `completed`. What proves a task (tests, type check, lint) stands in its `required_checks` since the plan was made. The agent runs them with `oma agent verify {runId} --required`, and no other checks.
2. `oma verify agent {role} --workspace {workspace} --session-id {sessionId} --task-id {task.id}` looks at the scope, at secrets and at what is special for the role. A file in the scope of another task does not count against the agent, a new file that no task owns does. A `qa` task needs a report that names its verdict.
3. What two agents share matches their API contract.

A failure goes to step 7. When the checks pass and only the claim or a file named in it is wrong, repair the claim once under the same task, and repeat neither the work nor the plan. The agent that made a change does not judge its quality; that is step 6.

## 5. Merge

When a tier worked in worktrees, join its work with `oma run merge`, as `dispatch.md` says. Then start the next tier with step 2.

## 6. Review

When no task is left, have the merged result reviewed once: one `qa-reviewer`, with the diff since the commit of step 1, the acceptance criteria and the results of step 4. It looks at security (OWASP Top 10), performance, accessibility (WCAG 2.2 AA) and code quality.
<!-- oma-docs:ignore-start -->
When the project has a `docs/CODE-REVIEW.md`, that is its checklist.
<!-- oma-docs:ignore-end -->

- `PASS`, or `WARNING` (only MEDIUM findings): accepted. The findings go into the report.
- `FAIL` (a CRITICAL or HIGH finding): step 7, when another round of the review is left. `oma goal cycle --session-id {sessionId} --task-id {task.id}`, with the task of the review, ends with exit code 3 when none is: then stop, as the end of step 7 says.
- `NOT_ASSESSED`: get the evidence that it names and ask for the verdict again. It never counts as passed.

Record the verdict of each round. Without `--session-id`, the decision can land in the session of another chat. Call the command directly, not through a shell helper.

```bash
oma state emit "decision.made" '{"subject":"work.qa-verdict","instanceId":"<plan revision and review round>","decision":"<accepted task/run IDs; change requests; remaining findings>","rationale":"<why the cited checks support each acceptance or requested change>","evidence":["<review/result artifact paths>"]}' --session-id {sessionId}
```

## 7. Repair

1. Decide for each finding: fix, defer or ignore. Record it once per round, before the first fix:

   ```bash
   oma state emit "decision.made" '{"subject":"work.remediation-choice","instanceId":"<plan revision and review round>","decision":"<fix F1 and F2 (backend), F3 (frontend); defer F4>","rationale":"<causes, and for each deferred or ignored finding the authorization and the accepted risk>","evidence":["<review report path>"]}' --session-id {sessionId}
   ```

2. Give each fix to the owner of the code as the next attempt of its task: the findings with `file:line`, what to change, and a reference that was missing before. Ask for the cause to be repaired, not the symptom: no swallowed error, skipped validation, fixed value, flag over the bug or silenced test. An agent that cannot reach the cause (a bug in a library, a path that goes away, a hotfix) says why.
3. How many attempts and review rounds there are, and when to try two hypotheses side by side, stands under Limits in `dispatch.md`.
4. Go through steps 4 to 6 again for what changed. Old evidence does not count for new code.

At a limit, keep the results, the failed checks and the open findings, and report `partial` or `failed`, never `completed`.

## 8. Report

1. **Tracker**: when `docs/plans/work/{NNN}-{name}.md` belongs to this plan, set each task to `DONE` or `BLOCKED` from its result, add one dated line to **Progress Notes** (what was done, what is open), and set **Status** to `Completed` when every "Done When" criterion is met. Shortcuts that the work took go into `docs/plans/work/tech-debt-tracker.md` (form: `.agents/skills/oma-pm/resources/tracker-template.md`).
2. **Docs**, only with `docs.auto_verify: true` in `.agents/oma-config.yaml`: run `oma docs verify --json` at the root of the repository. Report the broken documents in one to three lines with the hint `/oma-docs verify`, or `docs verified clean (N docs)`. This never blocks; without the command skip it.
3. **Decisions**: the Stop hook asks once for those that are missing. Inside Orca, and when no `[OMA STATE SNAPSHOT]` named this run, it does not. There run `oma state verify --workflow work --session-id {sessionId}` (for `/ultrawork`: `--workflow ultrawork`) and record what it names.
4. **End of the workflow**, unless `/oma-mode` called you. Set it here and not earlier, because it ends the workflow wherever it stands. `--session-id` takes the hook's `sid` when the run has another id. Without it, the command can reach the workflow of another chat.
   - Completed: when `package.json` has a script `typecheck`, or else `lint`, and it passes now, run `oma goal set --session-id {sessionId} --gate typecheck` (or `lint`). The session then ends only while that script passes. Never take `test`.
   - `partial` or `failed`: run `oma goal set --session-id {sessionId} --end partial --reason "<what ended it>"` (or `--end failed`). Without it the Stop hook sends you back to work.
5. Tell the user what is done and which checks prove it, what is not done and why, the MEDIUM findings, and the next step: a fix by hand, a new run of one task, or `/review`. Write the same into `session-work-{sessionId}.md`. A cause that is worth knowing next time goes into `lessons-{sessionId}.md`, never into an installed skill.
