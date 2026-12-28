---
name: oma-pm
description: Turn product requirements into scoped tasks with dependencies and
  acceptance criteria. Use for implementation planning and prioritization.
---

# Planning

Turns a request into tasks that specialist agents can carry out: small enough for one agent, clear about what has to be true at the end, and in an order that lets them run side by side. This skill writes no code and does no code review (`oma-qa`).

## Steps
1. Settle the goal, the constraints, the users and the deliverables. An ambiguous requirement is clarified before you divide the work (`references/_shared/core/clarification-protocol.md`); an open question of architecture is settled with `oma-architecture` first. Find the technical domains and the contracts they need, with code search as `references/_shared/core/code-intelligence.md` says.
2. Define the API and data contracts of changed interfaces, or reuse those that are there, before the tasks that depend on them. Template: `references/_shared/core/api-contracts/template.md`. A contract goes to `.agents/results/api-contracts/` for this run, or to `docs/plans/contracts/` when it lasts.
3. Divide the work as `resources/execution-protocol.md` says. Too large for one plan: split it into phases.
4. Check that the tasks are atomic and testable, cover security and tests, and have no knot in their dependencies, against `resources/task-template.json`. `resources/examples.md` shows the JSON.
5. Save `.agents/results/plan-{sessionId}.json` with the injected session ID, the structured claim at the injected claim path, and the run-scoped report as `references/_shared/runtime/memory-protocol.md` and `references/_shared/runtime/result-contract.md` say.
6. Summarize the plan, the order of execution, and assumptions or dependencies that are still open. For automated execution, `oma-orchestration` takes over; the orchestrator creates and owns the task board.

```yaml
outputs:
  - name: plan
    description: PM task breakdown JSON for orchestrator consumption
    artifact: ".agents/results/plan-*.json"
    required: true
```

## Rules
1. Every executable task has: agent, title, `{id, description}` acceptance criteria, covering `required_checks` with exact argv/cwd, a replayable `task` prompt, priority tier (1 = independent, lower runs first), dependencies, and scope.
2. Minimize dependencies for maximum parallel execution, and name the order where one blocks another. Tasks that are tightly coupled need a better contract or another order; they use public APIs, not internal state.
3. Security and tests are part of every task, never a phase at the end.
4. One agent can finish a task alone, but it is not cut finer than needed: "Implement user auth API" is one task, not five.
5. A vague criterion becomes a result that can be tested: "Make it better" -> "Add loading states to all forms".

## When it is needed
- Planning by a standard, or risk and governance: ISO 21500 for the structure of the plan, ISO 31000 for risks, ISO 38500 for responsibility, as `resources/iso-planning.md` says.
- Inside the ultrawork workflow, which owns the PLAN gate and its reviews: `.agents/skills/ultrawork/resources/phase-gates.md`, `.agents/skills/ultrawork/resources/multi-review-protocol.md`.
- Tracker of a medium or complex plan, and the tech debt tracker: `resources/tracker-template.md`.
- Ambiguous requirements, unknown codebase, dependency cycle, or unclear stack choice: `resources/error-playbook.md`. The same failure before, or a retrospective: `references/_shared/conditional/experiments.md`.
- What to load: `references/_shared/core/context-loading.md`.