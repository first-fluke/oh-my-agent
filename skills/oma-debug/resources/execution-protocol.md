# Debug Agent - Execution Protocol

## Preparation
Use the task's scope, existing project conventions, and acceptance criteria. Follow `../references/_shared/core/execution-policy.md` when it has not already been supplied. Read only references needed by the selected operation; consult lessons or recovery guides for an observed issue. Expand planning depth only when the change requires it.

## Step 1: Understand
- Gather: What happened? What was expected? Error messages? Steps to reproduce?
- Read relevant code following `../references/_shared/core/code-intelligence.md`: locate the failing function, find callers, and search similar issues with configured tools or native fallback
- Classify: logic bug, runtime error, performance issue, security flaw, or integration failure

## Step 2: Reproduce & Diagnose
- Trace execution flow from entry point to failure
- Identify the exact line and condition that causes the bug
- Determine root cause (not just symptom):
  - Null/undefined access?
  - Race condition?
  - Missing validation?
  - Wrong assumption about data shape?

Before fixing a confirmed cause in an active OMA debug workflow, record `debug.root-cause` with the actual causal mechanism, selected remedy, bug/reproduction revision as `instanceId`, and reproduction/trace evidence. Verify the same instance using the command pair in `.agents/workflows/debug.md`; a matching subject from an older diagnosis is insufficient.

## Step 3: Fix & Test
- Write a regression test that:
  - Fails without the fix
  - Passes with the fix
  - Covers the specific edge case
- **When the user or the active workflow asks for checks, run the regression test before applying the fix where feasible**: record the failing output (RED), apply the minimal fix, record the pass (GREEN), and include both in the answer, result file, or bug report (see `../references/_shared/core/test-approach.md` §Debug parity). Otherwise give the command and report the test as not run
- Apply minimal fix that addresses the root cause
- Search the project for the same bug pattern
- If found, fix proactively or report them

## Step 4: Document & Verify
- Check applicable items in `resources/checklist.md`
- State in the answer: root cause, fix, test, residual risk, prevention advice
- Save a bug report to `.agents/results/bugs/` when the user or the active workflow asks for one, or for a CRITICAL/HIGH bug: `resources/bug-report-template.md` for Complex/CRITICAL/HIGH, the condensed form in `resources/debugging-checklist.md` §Documentation Template for Simple/Medium
- Review related functionality for regressions. Run broader suites only when the user or the active workflow requires it; otherwise report them as not run

## On Error
See `resources/error-playbook.md` for recovery steps.
