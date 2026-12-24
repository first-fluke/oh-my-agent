# Phase Gates

What has to be true before the next phase of `/ultrawork` starts. Answer each point from evidence: a verdict, a receipt, the output of a check, the diff. Where a step is named, its review answers the point, not the coordinator. What follows when a gate is not met stands in `ultrawork.md`.

`../../../skills/_shared/core/execution-policy.md` says what needs an authorization. One that exists is enough; ask only for a decision that is missing.

## PLAN_GATE

- [ ] Every requirement has a task with acceptance criteria (step 2)
- [ ] Nothing in the plan is more than the request needs (step 3)
- [ ] Assumptions that matter are written down, and the alternatives for each architecture decision that was open
- [ ] Every `test_approach` is valid: `tdd`, `test_after` or `not_applicable`, the last one with `test_approach_rationale` and `alternative_verification`, and never `tdd` for a refactoring (`../../../skills/_shared/core/test-approach.md`)
- [ ] The request authorizes the scope

## IMPL_GATE

- [ ] The `required_checks` of every task pass on the merged state. A build is among them only when the user asked for one
- [ ] A `tdd` task has its `TDD_EVIDENCE`; `oma verify agent` looks for it
- [ ] Only planned files are changed, and nothing is added that nobody asked for
- [ ] For an experiment, the ledger holds the baseline

## VERIFY_GATE

- [ ] The work does what the request and the plan say (step 5)
- [ ] No CRITICAL or HIGH finding is open (steps 5 to 7)
- [ ] What worked before still works (step 7)
- [ ] The targets that the project measures are met. A good number does not make up for a failed check

## REFINE_GATE

- [ ] Changed files and functions follow the structure and the conventions of the project, and can be understood and tested (step 11)
- [ ] What could be reused is reused or written down (step 9), and unused code is gone
- [ ] No side effect is open, and no behaviour and no measured target got worse through the cleanup. If one did, repair or take back only that part of the cleanup, and check again what it touches

### Skip Conditions

- Simple tasks < 50 lines total change
- User explicitly skips

## SHIP_GATE

- [ ] Lint and type check pass (step 13)
- [ ] The coverage target is met. Where the project or the task has none, the other way of checking and its limits are written down (`../../../skills/_shared/core/test-approach.md`)
- [ ] The user flows work (step 14)
- [ ] No secret stands in the code, and migrations are safe (step 15)
- [ ] Related issues are dealt with, and the project's list for a deployment is complete (step 15)
- [ ] For an experiment, its changes are merged, the affected checks ran again, and the ledger holds decisions and limits
