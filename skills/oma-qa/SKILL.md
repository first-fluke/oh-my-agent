---
name: oma-qa
description: Review changes for correctness, security, accessibility, and
  performance. Use for scoped quality reviews or verification plans; bug fixes
  use oma-debug.
---

# Quality review

Finds what is wrong with a change, proves it, and reports it with the repair as code. It builds nothing, and makes no broad change unless the user explicitly asks for one.

## Steps
1. Settle the scope and the questions: diff, files, commands, standards, and the acceptance criteria of the user. Without files or a diff, ask for the scope or review the current working tree.
2. Detect the stack and the project's own audit, lint, test, and coverage commands. `references/_shared/core/code-intelligence.md` says how to search the code.
3. Choose only tools that fit the detected stack and an available target: a dependency audit (e.g. `npm audit`), static security analysis (e.g. `bandit -r .`), a runtime or performance audit (e.g. `lighthouse <url>`). A tool for another stack is not missing.
4. Run them, before the manual review where practical. Run lint, tests, and coverage when the review request or the active workflow requires that evidence; otherwise report them as not run. When a tool that fits is not available, write that limit down and check by hand.
5. With Vitest, pytest or Dart tests in scope and a configured code provider that can run it, run the test-smell audit (`resources/test-smell-audit.py`) as `resources/test-smell-audit.md` says, changed test files first. A finding is a candidate: fix a real defect in the test code, say why any other is left, and never suppress one or raise a threshold to pass.
6. Review in this order: security and correctness, performance, accessibility, code quality. Security follows OWASP Top 10:2025, with A03 Software Supply Chain Failures and A10 Mishandling of Exceptional Conditions; accessibility follows WCAG 2.2 AA. `resources/checklist.md` has the items; check those that fit the scope. `resources/execution-protocol.md` has the runtime checks. For product or landing-page copy in scope, apply `references/_shared/core/copy-review.md` in review mode.
7. Reproduce each candidate and reject false positives. What you cannot reproduce is no finding.
8. Report.

## Report
- **Findings**, sorted by severity whatever the area: CRITICAL (security breach/data loss), HIGH (blocks launch), MEDIUM (this sprint), LOW (backlog). Each one has `file:line`, the severity, the description with its evidence, and remediation code, not only a sentence about it.
- **Verification summary**: which checks ran and which did not, with the reason. Missing evidence makes the review `partial` or `blocked`; it is neither a defect nor a pass. Give no PASS while a required check is unverified.
- **Test gaps and residual risk**, with hypotheses that you could not confirm and what would confirm them. Without findings, say that there are none, and still name these.

When relevant, or when a review by a standard is requested, map findings to **ISO/IEC 25010** quality characteristics and propose **ISO/IEC 29119**-aligned test improvements (`resources/iso-quality.md`).

## Hand over
- A new feature or a first implementation: the specialist of that domain builds it, and the review comes after. Before that, this skill can give acceptance criteria, a checklist, or a verification plan. A repair that needs work in a domain goes to the same specialist.
- A bug to find and fix: `oma-debug`.
- Scans, penetration tests, finding validation, and security CI gates: `oma-security`. Security findings here come from reading code and use the severities above; scanner candidates, exploit proof, and the dispositions `confirmed` / `needs_validation` belong there.
- Core Web Vitals targets, evidence for backend performance: `../oma-observability/SKILL.md` §Integrations.

## When it is needed
- A tool, access to the source, or a quota fails during the review: `resources/error-playbook.md`.
- Inside the ultrawork workflow, which owns the VERIFY and SHIP gates: `.agents/skills/ultrawork/resources/phase-gates.md`, `.agents/skills/ultrawork/resources/multi-review-protocol.md`.
- A requested retrospective, or a correction or finding worth keeping: `references/_shared/conditional/experiments.md`.
- What to load: `references/_shared/core/context-loading.md`.