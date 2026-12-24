---
name: review
description: Full QA review pipeline covering security audit (OWASP Top 10), performance analysis, accessibility check (WCAG 2.2 AA), and code quality review
disable-model-invocation: true
---

- Follow `.agents/skills/_shared/core/execution-policy.md` for authorization, clarification, verification, and completion. Execute required steps on the selected path in dependency order; apply documented branch and skip conditions.
- Follow `.agents/skills/_shared/core/code-intelligence.md`: discover configured
  tools; if unavailable or timed out, use native search only for paths outside this project or ignored paths. Do not install
  or track repositories automatically.
- Persist review state through `.agents/skills/_shared/runtime/memory-protocol.md`.

---

## Vendor Detection

Before starting, determine your runtime environment by following `.agents/skills/_shared/core/vendor-detection.md`.
The detected vendor determines how the QA agent is spawned (Step 7).

### L1 Decision Events

Emit required L1 decisions by calling `oma state emit` directly, as documented in the `Emitting Decisions` section of `.agents/skills/_shared/runtime/event-spec.md`. `{sessionId}` is the ID that the caller passed; otherwise generate one for this run, in `YYYYMMDD-HHmmss` format.

---

## Step 1: Identify Review Scope

Take the scope from the request: specific files, a feature branch, a PR, or the entire project. If a PR or branch is provided, diff against the base branch to scope the review.
With no scope given, review the current uncommitted and branch changes and state that assumption; ask only when there is nothing to scope from.

---

## Step 2: Run Automated Security Checks

Run available security tools: `npm audit` (Node.js), `bandit` (Python), or equivalent.
Check for known vulnerabilities in dependencies. Flag any CRITICAL or HIGH findings.

---

## Step 3: Manual Security Review (OWASP Top 10)

Use configured code intelligence or the documented native fallback to review code for:
- Injection (SQL, XSS, command)
- Broken auth, sensitive data exposure
- Broken access control, security misconfig
- Insecure deserialization
- Known vulnerable components
- Insufficient logging

---

## Step 4: Performance Analysis

Use configured code intelligence or the documented native fallback to check for:
- N+1 queries, missing indexes
- Unbounded pagination, memory leaks
- Unnecessary re-renders (React)
- Missing lazy loading
- Large bundle sizes, unoptimized images

---

## Step 5: Accessibility Review (WCAG 2.2 AA)

Check for:
- Semantic HTML, ARIA labels
- Keyboard navigation, color contrast
- Focus management, screen reader compatibility
- Image alt text

When product or landing-page copy is in scope, apply `.agents/skills/_shared/core/copy-review.md` inline or pass it to the QA reviewer. Report findings at the inspected page or state.

---

## Step 6: Code Quality Review

Use configured code intelligence or the documented native fallback to check for:
- Consistent naming, proper error handling
- Test coverage, TypeScript strict mode compliance
- Unused imports/variables
- Proper async/await usage
- Public API documentation

---

## Step 7: Generate QA Report

Compile all findings into a prioritized report:
- **CRITICAL**: Security breaches, data loss risks
- **HIGH**: Blocks launch
- **MEDIUM**: Fix this sprint
- **LOW**: Backlog

Each finding must include: `file:line`, description, and remediation code.
Use memory write tool to record the final report.

Before report handoff, record the classification once for the review round, with the severity of every finding. When there are no findings, record the reviewed scope and checks with that outcome:

```bash
oma state emit "decision.made" '{"subject":"review.severity-classification","instanceId":"<review round>@<reviewed revision>","decision":"<F1 CRITICAL; F2 and F3 HIGH; F4 LOW|no findings in the identified scope>","rationale":"<observed impact, prerequisites, and evidence that decided the severities>","evidence":["<review report and relevant check/log paths>"]}' --session-id {sessionId}
oma state verify --workflow review --checkpoint severity-classification --instance "<review round>@<reviewed revision>" --session-id {sessionId}
```

---

## Agent Delegation: Spawn QA Agent

For large review scopes, delegate Steps 2-7 to a QA agent instead of running inline.

Dispatch by the Dispatch Rule in `.agents/skills/_shared/core/vendor-detection.md`.

- **Native**: one `qa-reviewer` with the prompt "Review the following files for security, performance, accessibility, and code quality issues: [file list]. Follow .agents/skills/oma-qa/SKILL.md for review standards. Report findings as: CRITICAL / HIGH / MEDIUM / LOW with file:line, description, and remediation code."
- **CLI fallback**:

```bash
oma agent spawn qa-agent review-prompt.md {sessionId} --task-id {qa_review_task.id} -w {workspace}
```

**Wait for the QA agent to complete and collect its findings before compiling the Step 7 report.** On the CLI path, read the injected claim and run-scoped result report.

---

## Fix-Verify Loop (with --fix option)

When user wants fixes too, execute review then fix then re-review loop:

1. Spawn QA agent (per the delegation method above) to get issue list.
2. If CRITICAL/HIGH issues exist, spawn the owning domain agents to fix them:
   - **Native**: one call per domain role (`backend-engineer`, `frontend-engineer`, …) with "Fix these issues: [issues + fix instructions]".
   - **CLI fallback**:

     ```bash
     oma agent spawn backend backend-fix-prompt.md {sessionId} --task-id {backend_fix_task.id} -w ./backend &
     oma agent spawn frontend frontend-fix-prompt.md {sessionId} --task-id {frontend_fix_task.id} -w ./frontend &
     wait
     ```

3. Re-spawn QA agent (per the delegation method above) to re-review fixed code.
4. Repeat up to 3 times until no CRITICAL/HIGH issues remain.
