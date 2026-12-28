---
name: oma-brainstorm
description: Explore goals, constraints, and alternative approaches before
  choosing a design. Use when the user requests ideation or design exploration.
---

# Brainstorming

Explores what the user wants and the ways to get there, and ends with an approved design that planning can use. No code and no task plan comes before that approval.

## Steps
Follow `.agents/skills/brainstorm/SKILL.md`. It owns the questions, the comparison, the blind review, the decision events and the place of the saved design.

Loaded without that file: ask one question at a time, intent and constraints first; compare the approaches; show the design section by section; after the blind review, save the approved approach to `docs/decisions/{NNN}-{name}.md`, update `docs/decisions/index.md` and hand off to planning.

- The user cannot answer a question: propose an assumption and ask for confirmation.
- The user rejects an approach: revise it before the detailed design.
- The scope grows: split the design into smaller sections.
- The approaches differ only in one setting, or the problem is a technical or UX contradiction: seed new ones with `resources/triz-lite.md`, then present the prose briefs again. When only one option is left, name the constraint that causes it.

## Guardrails
1. **No implementation or planning before design approval** - the result is a design document, not code or task plans.
2. **One question at a time** - ask clarification and approval questions through the available asynchronous question tool first, following `references/_shared/core/clarification-protocol.md`; fall back to a permitted question tool or plain text. Continue independent work while waiting, and never infer approval from silence or a preselected option.
3. **Compare viable approaches** - offer two or three when they aid the decision, and explain constraints when fewer remain. Recommend according to the actual goal, effort, reversibility, and risk. Do not favor a larger structural change solely because of its label.
4. **Explain viable approaches in prose** - state scenario, mechanism, residual risk, and effort. Use a comparison matrix when it helps the decision, then give the recommendation; a single constrained option needs its rationale, not invented alternatives.
5. **Section-by-section design** - present the design incrementally; reuse existing decisions and delegated authority, asking only for unresolved material choices under the shared execution policy.
6. **Blind review before save** - mandatory unless the design is trivially small (1-2 files, low stakes). Each viewpoint goes to a new reviewer that sees only the design, such as `qa-reviewer` or `architecture-reviewer`; these are the only agents this skill starts. Critical findings are repaired, each other one is marked now, later or not at all.
7. **YAGNI** - design only what the stated goal needs.
8. **TRIZ-lite is optional** - only for technical/UX contradictions or same-axis collapse; max 3–5 principles from the curated set; no fake scores, full TRIZ/ARIZ, or classical matrices; seeds feed the approach briefs and do not replace user approval.
9. **Save the selected approach, then transition** - persist it in `docs/decisions/` before handing off to `/plan`, with a short coordination summary in project memory. Run-specific critique and `result-*.md` reports belong in `.agents/results/`; leave the destination in the source report when promoting a document into `docs/`.

## Hand over
- Requirements that are clear already: `oma-pm`. Code: the implementation skill that `references/_shared/core/skill-routing.md` names. Code review: `oma-qa`. A bug: `oma-debug`.

What to load, and when: `references/_shared/core/context-loading.md`.