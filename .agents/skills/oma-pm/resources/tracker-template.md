---
oma-docs: skip
---

# Tracker Templates

## Tracker of a plan

For medium and complex work: `docs/plans/work/{NNN}-{name}.md`, such as `008-add-user-authentication.md`.

- `{NNN}` is the next number of three digits in that folder: `ls docs/plans/work/ | grep -E '^[0-9]{3}-' | tail -1`.
- `{name}` is the feature in kebab-case, without `-plan` or `-design`.
- `Priority` is the tier of the JSON plan. Leave out sections that do not apply.
- `Status` goes from `Active` to `Completed`. The file stays where it is.

```markdown
# {Plan Title}

> {One-line goal}

**Status**: Active
**Created**: {date}
**Owner**: {agent or human}

## Goal
{What this plan achieves: a clear outcome that can be tested}

## Context
{Relevant background, related code, prior decisions}

## Constraints
{Rules, dependencies, compatibility requirements}

## Tasks

| # | Task | Agent | Priority | Status | Dependencies |
|---|------|-------|----------|--------|--------------|
| 1 | {task} | {agent} | 1 | TODO | — |
| 2 | {task} | {agent} | 2 | TODO | 1 |

## Done When
- [ ] {criterion that can be tested}

## Decision Log
{Decisions that concern several tasks}

| Date | Decision | Rationale |
|------|----------|-----------|
| {date} | {what was decided} | {why} |

## Progress Notes
{One line for each update; never change an old one}

- [{date}] Plan created
```

## Tech debt

One file for all plans: `docs/plans/work/tech-debt-tracker.md`. Add a line when the work takes a shortcut, and remove it when the debt is paid. Look through it now and then: a line can become a plan of its own.

```markdown
# Tech Debt Tracker

| # | Debt | Source Plan | Priority | Proposed Resolution |
|---|------|-------------|----------|---------------------|
| 1 | {description} | {plan-name} | P1 | {how to fix} |
```
