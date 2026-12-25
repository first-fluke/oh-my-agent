# Phase Gates

What has to be true before the next phase of `/ultrawork` starts. Answer each point from evidence: a verdict, a receipt, the output of a check, the diff. Where a review is named, it answers the point, not the coordinator. When that review is not due, you answer the point yourself. What follows when a gate is not met stands in `ultrawork.md`.

`../../../skills/_shared/core/execution-policy.md` says what needs an authorization. One that exists is enough; ask only for a decision that is missing.

## PLAN_GATE

- [ ] Every requirement has a task with acceptance criteria (completeness)
- [ ] Nothing in the plan is more than the request needs (simplicity)
- [ ] Assumptions that matter are written down, and the alternatives for each architecture decision that was open
- [ ] Every `test_approach` is valid: `tdd`, `test_after` or `not_applicable`, the last one with `test_approach_rationale` and `alternative_verification`, and never `tdd` for a refactoring (`../../../skills/_shared/core/test-approach.md`)
- [ ] The request authorizes the scope

## IMPL_GATE

- [ ] The `required_checks` of every task pass on the merged state. A build is among them only when the user asked for one
- [ ] A `tdd` task has its `TDD_EVIDENCE`; `oma verify agent` looks for it
- [ ] Only planned files are changed, and nothing is added that nobody asked for
- [ ] For an experiment, the ledger holds the baseline
- [ ] `reviews-{sessionId}.json` says for all five ids whether the review is due, and why

## VERIFY_GATE

- [ ] The work does what the request and the plan say (alignment)
- [ ] No CRITICAL or HIGH finding is open (alignment, safety, regression)
- [ ] What worked before still works (regression)
- [ ] The targets that the project measures are met. A good number does not make up for a failed check

## REFINE_GATE

Only when the `refine` review is due.

- [ ] Changed files and functions follow the structure and the conventions of the project, and can be understood and tested (consistency)
- [ ] What could be reused is reused or written down (reuse), and unused code is gone
- [ ] Lint, types, coverage and complexity meet the standards of the project (quality)
- [ ] No side effect is open, and no behaviour and no measured target got worse through the cleanup. If one did, repair or take back only that part of the cleanup, and check again what it touches

## SHIP_GATE

- [ ] `oma verify reviews --session-id {sessionId}` passes: each review that is due has a finished run of its own. Run one that it names; until then it has not passed
- [ ] Lint and type check pass on the final code
- [ ] The coverage target is met. Where the project or the task has none, the other way of checking and its limits are written down (`../../../skills/_shared/core/test-approach.md`)
- [ ] The user flows that the change touches work (user flow)
- [ ] No secret stands in the code, and migrations are safe (release)
- [ ] Related issues are dealt with, and the project's list for a deployment is complete (release)
- [ ] For an experiment, its changes are merged, the affected checks ran again, and the ledger holds decisions and limits
