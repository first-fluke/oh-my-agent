---
name: architecture
description: Software architecture workflow that diagnoses architecture problems, selects the right analysis method, compares options, synthesizes stakeholder input, and produces a recommendation, review, or ADR
disable-model-invocation: true
---

- Follow `.agents/skills/_shared/core/execution-policy.md` for authorization, clarification, verification, and completion. Execute required steps on the selected path in dependency order; apply documented branch and skip conditions.
- **Do NOT write implementation code or task plans in this workflow.** Hand off to `/plan` after the architecture decision is made.
- Follow `.agents/skills/_shared/core/code-intelligence.md`: discover the configured provider’s tools; when they are unavailable or time out, use the fallback described there. Do not install a provider or track a repository automatically.
- Use native file tools and `.agents/skills/_shared/runtime/memory-protocol.md` for durable coordination state; code-intelligence memory tools are not required.

---

> **Vendor note:** This workflow executes inline. Use `.agents/skills/oma-architecture/SKILL.md` and its resources as the primary reference for method selection, stakeholder synthesis, and output format.

---

## L1 Decision Events

Emit required L1 decisions by calling `oma state emit` directly, as documented in the `Emitting Decisions` section of `.agents/skills/_shared/runtime/event-spec.md`. `{sessionId}` is the ID that the caller passed; otherwise generate one for this run, in `YYYYMMDD-HHmmss` format.

---

## Step 1: Frame the Decision

Name the kind of work (new recommendation, review, tradeoff analysis, investment prioritization or ADR), the decision or pain point, the constraints, the quality attributes and the non-goals. If the problem is vague, start in Diagnostic Mode.

---

## Step 2: Analyze the Existing System

Read prior decisions in `docs/decisions/` first, and `.agents/results/architecture/`, `docs/design-docs/` and `docs/plans/designs/` as legacy context until migration. A new decision marks the one it replaces as superseded; it never contradicts it silently.

Then map the code with the code-intelligence provider or native search: modules and services, boundaries and ownership, coupling, integration points, pain points and likely risks.

---

## Step 3: Select the Method

Choose the lightest sufficient mode from `.agents/skills/oma-architecture/resources/methodology-selection.md`. State the mode and why it fits better than heavier ones.

---

## Step 4: Run the Analysis

Run the mode as `.agents/skills/oma-architecture/resources/execution-protocol.md` says, with `.agents/skills/oma-architecture/resources/output-templates.md` for the shape of the result. A significant structural decision compares at least two materially different options and their implementation, operation, team and future change cost. Visual design, task planning, debugging and Terraform work are not architecture concerns.

---

## Step 5: Consult Stakeholders Only If Justified

For a cross-cutting decision, read `.agents/skills/oma-architecture/resources/stakeholder-synthesis.md`, consult only the agents that matter, then recommend explicitly.

---

## Step 6: Present the Recommendation

Present the problem, the method, the options reviewed, stakeholder views, the recommendation, risks, assumptions and validation steps. A decision that stays with the user is presented as options with clear tradeoffs.

---

## Step 7: Save the Artifact and Hand Off

Save as Step 7 of the execution protocol says: where each kind of artifact goes, its file name, the ADR `Status` and the report of a dispatched run.

### Step 7a: Diagram

When the decision changes structure (boundaries, dependencies, data flow), put a Mermaid diagram in the artifact, then read `.agents/skills/_shared/conditional/diagram-engine.md` and follow it: it picks the route, saves the picture beside the artifact and links it there.

Record the recommendation, its authority status, and supporting comparison. Keep recommendation completion separate from permission to implement:

```bash
oma state emit "decision.made" '{"subject":"architecture.adr-complete","instanceId":"<artifact path and revision>","decision":"<Proposed|Accepted>: <recommended or authorized option and structural boundary>.","rationale":"<option comparison, constraints, and actual acceptance authority when Accepted>","evidence":["<architecture artifact path>","<supporting comparison/authorization evidence>"]}' --session-id {sessionId}
oma state verify --workflow architecture --checkpoint adr-complete --instance "<artifact path and revision>" --session-id {sessionId}
```

Then guide the next step:
- if approved and implementation is next: suggest `/plan`
- if the issue is actually debugging or QA, redirect to `/debug` or `/review`
