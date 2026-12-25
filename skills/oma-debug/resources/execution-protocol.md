# Debug Agent - Execution Protocol

## Preparation
Use the task's scope, existing project conventions, and acceptance criteria. Follow `../references/_shared/core/execution-policy.md` when it has not already been supplied. Read only references needed by the selected operation; consult lessons or recovery guides for an observed issue. Expand planning depth only when the change requires it.

## Step 1: Understand
- Gather: What happened? What was expected? Error messages? Steps to reproduce?
- Read relevant code as `../references/_shared/core/code-intelligence.md` says: locate the failing function, find callers, and search similar issues
- Classify: logic bug, runtime error, performance issue, security flaw, or integration failure

## Step 2: Reproduce & Diagnose
- Trace execution flow from entry point to failure
- Identify the exact line and condition that causes the bug
- Determine root cause (not just symptom):
  - Null/undefined access?
  - Race condition?
  - Missing validation?
  - Wrong assumption about data shape?
- For a regression, find the commit that introduced it with `git bisect`
- For a bug in the UI, reproduce it in the browser (§Browser Checks)

Before fixing a confirmed cause in an active OMA debug workflow, record `debug.root-cause` with the actual causal mechanism, selected remedy, bug/reproduction revision as `instanceId`, and reproduction/trace evidence. Verify the same instance using the command pair in `.agents/skills/debug/SKILL.md`; a matching subject from an older diagnosis is insufficient.

## Step 3: Fix & Test
- Write a regression test that:
  - Fails without the fix
  - Passes with the fix
  - Covers the specific condition that triggers the bug
- **When the user or the active workflow asks for checks, run the regression test before applying the fix where feasible**: record the failing output (RED), apply the minimal fix, record the pass (GREEN), and include both in the answer, result file, or bug report (see `../references/_shared/core/test-approach.md` §Debug parity). Otherwise give the command and report the test as not run
- Apply the minimal fix that addresses the root cause, without unrelated changes
- Handle the edge cases of the changed code: null, empty, boundary values
- Introduce no SQL injection, XSS, or auth bypass, and expose no sensitive data in error messages or logs
- Search the project for the same bug pattern. Fix or report what you find, and say when a systemic cause needs an architectural fix

## Step 4: Hand Over
- State in the answer: root cause, fix, changed files, test, residual risk, prevention advice
- Save a bug report to `.agents/results/bugs/` from `resources/bug-report-template.md` when the user or the active workflow asks for one, or for a CRITICAL/HIGH bug
- Review related functionality for regressions. Run broader suites only when the user or the active workflow requires it; otherwise report them as not run
- Route work that falls outside the fix to its owner per `../references/_shared/core/skill-routing.md`

## Browser Checks
Browser verification uses the browsers selected in `mcp.devtools_browsers`: Aside (`aside`, default), Chrome DevTools MCP (`chrome`), Firefox DevTools MCP (`firefox`), and ego lite (`ego`). Multiple selections are supported; use `oma update mcp` to change them. For an MCP selection, discover the selected server’s actual tools before use; tool names and capabilities differ between servers. ego lite has no MCP server: run `ego-browser skill` and follow the guide it prints for the installed version; if `ego-browser` is missing, report it instead of installing ego lite. An empty selection disables browser verification; report any unverified UI checks.

## On Error
See `resources/error-playbook.md` for recovery steps.
