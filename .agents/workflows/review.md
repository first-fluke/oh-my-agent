---
name: review
description: QA review of a change, a branch, a pull request or a whole project for security (OWASP Top 10), performance, accessibility (WCAG 2.2 AA) and code quality
disable-model-invocation: true
---

# /review

Find what is wrong, prove it and report it. Repair it only with `--fix` or when the user asks for that in words.

Read `.agents/skills/oma-qa/SKILL.md` first and review as it says. This page adds only what is reviewed, who does it and what to record. `.agents/skills/_shared/core/execution-policy.md` says what needs an authorization. `{sessionId}` is the ID that the caller passed; otherwise make one in the form `YYYYMMDD-HHmmss`.

1. **Scope**: take it from the request: files, a branch, a pull request or the whole project. Compare a branch or a pull request with its base. When the request names nothing, review what is not committed and what the branch has changed, and say so. Ask only when there is nothing to review.
2. **Review**: go through `.agents/skills/oma-qa/resources/checklist.md` and leave out the parts that the scope cannot touch. Run the audit tools for the stack (`npm audit`, `bandit` or their counterpart). Run tests, linters and coverage only when the user asks for them.
3. **Report**: write `.agents/results/result-review-{sessionId}.md`, the most severe finding first. Each one has `file:line`, what is wrong, how you reproduced it, and the repair as code. What you could not reproduce or check stands apart as a gap, with the parts that you left out and the tools that were missing.
4. **Record** the severity of every finding, once per review round and also when there is none, then show the report in the chat. More about these commands: `.agents/skills/_shared/runtime/event-spec.md`.

   ```bash
   oma state emit "decision.made" '{"subject":"review.severity-classification","instanceId":"<review round>@<reviewed revision>","decision":"<F1 CRITICAL; F2 and F3 HIGH; F4 LOW|no findings in the identified scope>","rationale":"<observed impact, prerequisites, and evidence that decided the severities>","evidence":["<review report and relevant check/log paths>"]}' --session-id {sessionId}
   oma state verify --workflow review --checkpoint severity-classification --instance "<review round>@<reviewed revision>" --session-id {sessionId}
   ```

## A large scope

When the scope is too large for this session, one `qa-reviewer` does step 2. Start it as `.agents/skills/_shared/core/dispatch.md` says, in the session `{sessionId}-reviews` with the task id `review`. Give it the request, the files and the commit to compare with. Go on with step 3 when its result is there.

## Repair

Here a `qa-reviewer` does every review, never this session or an agent that repaired something. While a CRITICAL or HIGH finding is open and `oma goal cycle --session-id {sessionId}-reviews --task-id review` ends with exit code 0, give it to the role that owns the code (`backend-engineer`, `frontend-engineer`, …), with the way to repair it. Then a new reviewer looks at the change again. Exit code 3 means that no review round is left (Limits in `dispatch.md`): stop and report what is still open.
