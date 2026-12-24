---
name: debug
description: Structured bug diagnosis and fixing workflow that reproduces, diagnoses root cause, applies a minimal fix, writes regression tests, and scans for similar patterns
disable-model-invocation: true
---

# /debug

Find the cause of a bug, repair it there and prove it. This session does the work.

Read `.agents/skills/oma-debug/SKILL.md` first, when the skill is installed, and follow it with its resources. This page adds only the order, the checks that this workflow asks for, and what to record. `.agents/skills/_shared/core/execution-policy.md` says what needs an authorization.

1. **Collect** the error message, the steps to reproduce, what was expected and the environment from the request and the project. Ask only for what is missing there. An error message is enough to begin.
2. **Reproduce**: run the smallest thing that shows the failure, such as one test, one command or one log query, and keep its output. When nothing shows it here, follow "Cannot Reproduce the Bug" in `.agents/skills/oma-debug/resources/error-playbook.md` and write this limit into the report.
3. **Diagnose**: follow the failure back to the place where it begins. Record the cause before you change code. `{sessionId}` is the ID that the caller passed; otherwise make one in the form `YYYYMMDD-HHmmss`. More about these commands: `.agents/skills/_shared/runtime/event-spec.md`.

   ```bash
   oma state emit "decision.made" '{"subject":"debug.root-cause","instanceId":"<bug or reproduction revision>","decision":"<specific causal mechanism at the affected file/symbol and selected fix approach>","rationale":"<how the reproduction and trace establish this cause and reject competing hypotheses>","evidence":["<reproduction/log/test artifact paths>"]}' --session-id {sessionId}
   oma state verify --workflow debug --checkpoint root-cause --instance "<bug or reproduction revision>" --session-id {sessionId}
   ```

4. **Propose**: tell the user the cause, the smallest repair, and why it removes the cause and not only the symptom. Then go on. Ask only for a decision that is missing or for rights that the request does not give.
5. **Repair**: write the regression test first and run it. It has to fail because of the bug. Make the repair, then run the test and the command of step 2 again. These two checks belong to this workflow; run others only when the user asks for them.
6. **Scan**: search the project for the pattern that caused the bug. Repair the places where it is confirmed, and name the others.
7. **Document**: save the report as `.agents/results/bugs/bug-{YYYYMMDD}-{short-description}.md`: symptom, cause, repair and changed files, where the test is and its output before and after, and the places of step 6. Tell the user the same in short.

Steps 3 and 6 can go to a `debug-investigator` when the error crosses domains, when dependencies have to be traced deeply, or when the scan covers ten files or more. Start it as `.agents/skills/_shared/core/dispatch.md` says, with what you know so far and the part of the project that it looks at.
