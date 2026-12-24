# Multi-Review Protocol

## Core Principle
**Every task is reviewed multiple times from different perspectives.**

---

## Cross-Context Review (CCR) Mandate

**Every review below runs in a fresh, context-isolated reviewer subagent — never inline in the main session, and never batched with implementation work or another review.**

### Scope of this review contract
Ultrawork is an explicitly selected review workflow. Fresh reviewer contexts separate evaluation from the implementer's reasoning. The ten review steps remain its current execution contract; ordinary tasks do not activate them automatically.

Do not infer that this review count is optimal for every model or task. Before changing the default contract, compare additional verified findings, completion, latency, and cost across the supported models and task risks using the evaluation guidance in `../../../skills/oma-skill-creation/resources/prompt-evaluation.md`. Keep current evidence and isolation requirements until a revised contract is validated.

### Isolation contract (per review)
Each reviewer subagent's prompt MUST contain ONLY:
1. The **durable artifacts** under review, referenced by path so the reviewer reads them fresh: git diff, changed files, `.agents/results/plan-{sessionId}.json`, prior `result-*.md`, and test/lint output.
2. **That single review's guide section** from below.

Each reviewer subagent's prompt MUST NOT contain:
- the main session's conversation history,
- the implementation agent's reasoning or self-justification, or
- any prior review's verdict.

### Verdict output
The reviewer writes a structured verdict to memory per `.agents/skills/_shared/runtime/memory-protocol.md`:

```
review: <name> (Step N)
verdict: PASS | FAIL
findings: [ { severity: CRITICAL|HIGH|MEDIUM|LOW, file:line, description, fix } ]
evidence: <artifact paths the reviewer actually read>
```

The phase coordinator collects these verdicts and folds them into the phase's `result-*.md` (`result-qa-verify-{sessionId}.md` for VERIFY, `result-qa-ship-{sessionId}.md` for SHIP) and `session-ultrawork-{sessionId}.md` records. Dispatch mechanics (native subagent vs `oma agent spawn`) are defined once in the **Cross-Context Review (CCR) Dispatch** section of `ultrawork.md`.

---

## Review Types Guide

### 1. Completeness Review (Step 2)
- **Question**: "Is anything missing?"
- **Check**: Map requirements to plan items
- **Pass Condition**: All requirements reflected in plan

### 2. Simplicity Review (Step 3)
- **Question**: "Is this over-engineered?"
- **Check**: Question necessity of each component
- **Remove**: "Might need later", speculative features

### 3. Alignment Review (Step 5)
- **Question**: "Did we build what was requested?"
- **Check**: Compare plan vs implementation
- **Pass Condition**: 1:1 mapping confirmed

### 4. Safety Review (Step 6)
- **Question**: "Is there anything dangerous?"
- **Check**: OWASP Top 10, potential bugs
- **Tools**: npm audit, bandit, lighthouse
- **Pass Condition**: Zero CRITICAL/HIGH issues

### 5. Regression Review (Step 7)
- **Question**: "Did improvements break anything?"
- **Check**: Existing tests pass, existing features work
- **Pass Condition**: No regressions

### 6. Reusability Review (Step 9)
- **Question**: "Can we leverage existing code?"
- **Check**: Similar functions/components exist
- **Action**: Integrate if reusable

### 7. Consistency Review (Step 11)
- **Question**: "Is everything harmonious?"
- **Check**: Naming, style, architecture consistency
- **Pass Condition**: Aligns with existing codebase

### 8. Quality Review (Step 13)
- **Question**: "Does it meet quality standards?"
- **Check**: lint, types, coverage, complexity
- **Pass Condition**: All quality metrics pass

### 9. UX Flow Review (Step 14)
- **Question**: "Do the user-facing flows still work end to end?"
- **Check**: Walk the primary user journeys affected by the diff — routes, navigation, forms, error/empty/loading states
- **Pass Condition**: No broken or degraded user journey

### 10. Deployment Readiness Review (Step 15)
- **Question**: "Is this ready to deploy without unhandled side effects?"
- **Check**: Final cascade impact (References of every changed symbol), hardcoded secrets, migration safety, and complete SHIP_GATE checklist verification
- **Pass Condition**: Readiness criteria in `phase-gates.md` → SHIP_GATE are met; authorization follows the shared execution policy

---

## Failure Recovery

| Review | Return Point on Failure |
|--------|------------------------|
| Step 2-3 | Step 1 (Revise plan) |
| Step 5-7 | Step 4 (Fix implementation) |
| Step 9-12 | Step 8 (Restart refinement) |
| Step 13-15 | Appropriate phase based on failure |
