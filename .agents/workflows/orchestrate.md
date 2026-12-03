---
name: orchestrate
description: Deprecated alias of work. Plans or loads tasks, dispatches parallel specialist agents, and verifies results
disable-model-invocation: true
---

- Follow `.agents/skills/_shared/core/execution-policy.md` for authorization, clarification, verification, and completion. Execute required steps on the selected path in dependency order; apply documented branch and skip conditions.
- **`/orchestrate` is deprecated.** It has no steps of its own and runs the canonical `/work` workflow, which owns plan loading/creation, lineage and recovery bounds, parallel dispatch, monitoring, and QA verification.

---

## Run work

Read `.agents/workflows/work.md` and follow it from Step 1 with the user's request as the input:

1. If an existing usable `.agents/results/plan-*.json` is present, Step 1a loads it and proceeds directly to session setup and dispatch.
2. Otherwise Step 1b creates the plan and continues through execution and verification.

Tell the user once, in the first reply, that `/orchestrate` is deprecated and that `/work` does the same work.
