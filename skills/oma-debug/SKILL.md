---
name: oma-debug
description: Diagnose a reproducible failure, fix its cause, and verify the
  regression. Use for crashes, incorrect behavior, and failing tests.
---

# Debugging

Finds the cause of a failure, repairs it there, and proves the repair with a regression test. Nothing changes that the repair does not need.

## Steps
1. Write down the symptom, the logs, the suspected scope, the way to reproduce it, and the command that will verify the repair.
2. Reproduce first, then diagnose; never guess at a fix. Run the smallest command that shows the failure: a test, a runtime or a log command. When it does not fail here, take the closest reliable signal from logs or tests and say that it is weaker. When the environment is missing, report that blocker with the closest static diagnosis.
3. Locate the failing function, its callers and similar error patterns with the configured code-intelligence provider first. `references/_shared/core/code-intelligence.md` lists its operations. When it does not know the language or does not answer, fall back to native search and scoped reads as that file says.
4. Read the failing code, the affected tests, the references, and the similar patterns.
5. Establish the causal mechanism: isolate the root cause, not a symptom, and reject the hypotheses that the evidence does not support. `resources/execution-protocol.md` has the browser checks, and the diagnosis record that an active OMA workflow needs.
6. Add the regression test and apply the smallest fix. When the user or the active workflow asks for checks, as `/debug` does, run that test and the original failing check (RED before the fix, GREEN after), and broader suites only when they ask for those. Otherwise give the exact commands and report them as not run.
   - The failure is still there: go back to step 5 and look for the root cause again before any other change. Do not build on the patch.
   - The fix grows beyond the failure: stop and name the broader design issue.
   - A regression test is not feasible: say why, and include a manual verification.
7. Search for the same pattern elsewhere, and patch only cases that are affected.
8. State the root cause, the fix, the test, and the residual risk in the final answer. Write a report under `.agents/results/bugs/` as well (`resources/bug-report-template.md`) when the user or the active workflow asks for one, or for a CRITICAL/HIGH bug.

## Outcome
- **Success**: the bug is fixed and a regression test covers it. The original failing check and that test pass, or the answer gives their commands and says that they were not run.
- **Partial success**: the cause is not established or the fix is not verified, and the answer says so with the root cause as far as it is known and the blocker.

## Hand over
- Behavior that never existed is a feature, even when the ticket says bug: `oma-frontend`, `oma-backend` or `oma-mobile` builds it.
- A general code review where nothing fails: the QA agent, `oma-qa`.
- Traces and logs of a production failure by `trace_id`, 6-dimension forensics: `../oma-observability/SKILL.md` §Integrations.

A step of your own fails: `resources/error-playbook.md`. The same failure before, or a retrospective: `references/_shared/conditional/experiments.md`. What to load, and when: `references/_shared/core/context-loading.md`.