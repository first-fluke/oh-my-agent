---
name: oma-architecture
description: Evaluate system boundaries and architectural tradeoffs. Use for
  architecture decisions, design reviews, and ADRs.
---

# Architecture

Compares structural options and documents the decision with its assumptions, tradeoffs, risks and validation steps. It changes no product code and grants no permission to implement; that is a separate task.

## Steps
1. Name the problem, decision or pain signal before you choose a method, with its scope, quality attributes, constraints, stakeholders and the target artifact. Where evidence is missing, search for it, ask, or state the assumption.
2. Read prior decisions in `docs/decisions/`; read `.agents/results/architecture/`, `docs/design-docs/`, and `docs/plans/designs/` as legacy fallback until migration. A new decision marks the one it replaces as superseded and never contradicts it silently.
3. Look at the modules, ownership and integration points in scope, with the file, symbol, reference and pattern tools of the configured code-intelligence provider. Without one, use the fallback in `references/_shared/core/code-intelligence.md`.
4. Choose Diagnostic, Recommendation, Design-Twice, ATAM-style, CBAM-style, or ADR mode with `resources/methodology-selection.md`: the lightest one that is sufficient. Record it with subject `architecture.route-selection` per `references/_shared/runtime/route-selection.md`, with the reason why a heavier one was not needed.
5. Diagnose, compare and analyze in that mode as `resources/execution-protocol.md` says. Read `resources/api-evolution.md` for versioning, deprecation and lifecycle guarantees of a published contract, and `resources/migration-patterns.md` (strangler fig, branch by abstraction, expand-contract) when the choice restructures a live system.
6. Check assumptions, validation steps, and fit against the constraints with `resources/checklist.md`.
7. Write the artifact in the shape of `resources/output-templates.md` to the folder named under Rules. When the decision changes structure (boundaries, dependencies, data flow), add a Mermaid context or container diagram and follow `references/_shared/conditional/diagram-engine.md`. It picks the route: with the upstream `archify` skill an interactive sibling `<artifact-stem>.archify.json` + `.archify.html`, and for a vendor-stack topology with logos or a poster the `<artifact-stem>.stack.html` of the upstream stack-diagram skill. There is no CLI and no config key for either.
8. Report the recommendation with its assumptions, tradeoffs, risks, and validation steps.

```yaml
outputs:
  - name: architecture-decision
    description: ADR or retained recommendation for a selected approach, with its actual authority status
    artifact: "docs/decisions/*.md"
    required: false
  - name: architecture-artifact
    description: Run-specific review, diagnosis, CBAM analysis, or unselected comparison draft
    artifact: ".agents/results/architecture/*.md"
    required: false
  - name: architecture-decision-diagram-html
    description: archify interactive HTML diagram (+ JSON spec) beside a retained structural decision; only when the archify engine resolves
    artifact: "docs/decisions/*.archify.html"
    required: false
  - name: architecture-diagram-html
    description: archify interactive HTML diagram (+ JSON spec) beside a run-specific structural report; only when the archify engine resolves
    artifact: ".agents/results/architecture/*.archify.html"
    required: false
  - name: architecture-decision-stack-html
    description: stack-diagram HTML poster with vendor logos beside a retained structural decision; only on the stack route when the upstream skill resolves
    artifact: "docs/decisions/*.stack.html"
    required: false
  - name: architecture-stack-html
    description: stack-diagram HTML poster with vendor logos beside a run-specific structural report; only on the stack route when the upstream skill resolves
    artifact: ".agents/results/architecture/*.stack.html"
    required: false
```

## Rules
- ADRs and retained recommendations for a selected approach go to `docs/decisions/`, linked from `docs/decisions/index.md`. Reviews and diagnoses of one run, CBAM analyses and unselected drafts stay in `.agents/results/architecture/`. A document that moves into `docs/` leaves its new place in the source report. Dispatched `result-*.md` reports always go to `.agents/results/` and keep the task, run and session in their names.
- A material decision compares at least two genuinely different options.
- Count the implementation, the operation, the complexity for the team, and later changes as cost.
- Ask stakeholder agents only when the decision crosses enough areas to justify it (`resources/stakeholder-synthesis.md`). Conflicting interests become a tradeoff, not a forced consensus; the recommendation is explicit.
- In an active OMA workflow, record a finished durable artifact with `architecture.adr-complete` (execution protocol, Step 7): the actual recommendation, its authority status, rationale, revision and evidence. A completed proposal is not the user's approval and authorizes no implementation.

## Hand over
- Visual design, design systems, landing pages: `oma-design`. Features and tasks: `oma-pm`.
- Terraform and provisioning: `oma-tf-infra`. A bug: `oma-debug`.
- Review of security, performance or accessibility: `oma-qa`.

An unclear request: `references/_shared/core/clarification-protocol.md`. What to load, and when: `references/_shared/core/context-loading.md`.