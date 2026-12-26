# PM Agent - Execution Protocol

## Preparation
Use the task's scope, existing project conventions, and acceptance criteria. Follow `../references/_shared/core/execution-policy.md` when it has not already been supplied. Read only references needed by the selected operation; consult lessons or recovery guides for an observed issue. Expand planning depth only when the change requires it.

## Step 1: Analyze Requirements
- Parse user request into concrete requirements
- Identify explicit and implicit features
- List edge cases and assumptions
- Ask clarifying questions if ambiguous
- Inspect existing structure and relevant symbols as `../references/_shared/core/code-intelligence.md` says
- If risk or governance matters, identify:
  - stakeholders
  - constraints
  - decision owners
  - major delivery risks

## Step 2: Design Architecture
- Select tech stack (frontend, backend, mobile, database, infra)
- Reuse or update API contracts for changed cross-boundary work (method, path, request/response schema)
- Design data models (tables, relationships, indexes)
- Identify security requirements (auth, validation, encryption)
- Plan infrastructure (hosting, caching, CDN, monitoring)
- When relevant:
  - map plan structure to ISO 21500-style project management concepts
  - record top risks and treatments using ISO 31000-style thinking
  - note governance, responsibility, and approval needs using ISO 38500-style thinking

## Step 3: Decompose Tasks
- Size the request first, by its behaviour and not by file counts or turns. **Simple**: a clear change that follows an existing pattern. **Medium**: several coupled changes or a material design choice; settle it, with the dependencies and acceptance criteria, before the work that depends on it. **Complex**: several outcomes that can be verified on their own, or unclear boundaries; give each its own implementation and verification. Use as many deliverables as the dependencies need, without a fixed sprint count, and keep tests and error handling with the behavior they verify. The size is no turn limit
- Break into tasks completable by a single agent
- Each task has: agent, title, description, acceptance criteria, priority, dependencies, **scope**
- For executable acceptance gates, `acceptance_criteria` contains `{id, description}` objects; `required_checks` contains unique `{id, criteria, command, cwd}` objects. Cover every criterion with relevant exact argv and a project-relative cwd. Pin only checks that are safe to repeat: OMA runs them again itself when files change after them. See `task-template.json` and `../references/_shared/runtime/result-contract.md`.
- Preserve canonical `dependencies` task IDs and a self-contained `task` prompt for replay. `retry_policy` defaults to `manual`; use `safe` only when repetition cannot duplicate external effects.
- `inputs` lists the source, test, configuration and dependency files or directories that the task's checks read. Every task that can run at the same time as another one declares it; without it, a file that the other agent saves makes the evidence stale. Only a task that runs alone may omit it. `scope` remains the allowed edit boundary and is not an evidence-input list.
- `agent`: one of the orchestrator-dispatchable domains — `backend`, `frontend`, `mobile`, `db`, `qa`, `debug`, `pm`, `architecture`, `refactor`, `tf-infra`, `docs`, `design`, `explore`, or `engineer` for work that fits none of them (see Roles in `../references/_shared/core/dispatch.md`)
- `scope`: array of directory prefixes this agent is allowed to modify (e.g., `["src/api/", "migrations/"]`). `oma verify agent` checks changed files against it.
- **Test approach (opt-in, per task)**: set `test_approach` where a test strategy matters
  - `tdd`: deterministic, high-risk behavior (validation, authorization, state transitions, calculations, error handling). Implementation agent must record RED→GREEN evidence (see the `TDD_EVIDENCE` block format in `../references/_shared/core/test-approach.md`).
  - `test_after`: automated tests required, but a useful isolated RED state is impractical
  - `not_applicable`: automated tests inappropriate — **must** fill `test_approach_rationale` and `alternative_verification` (documented manual/alternative check)
  - Do **not** mark `tdd` for: documentation, pure styling, generated code, IaC plans, behavior-preserving refactors (refactor tasks keep their characterization-test safety net), or inherently nondeterministic integrations
  - `test_scope`: which layers the tests cover (e.g., `["unit", "integration"]`)
  - No `test_approach` value waives a project-defined coverage requirement. Where no target exists, plan evidence for changed behavior and justify exclusions; do not invent a universal percentage
- Minimize dependencies for maximum parallel execution
- Priority tiers: 1 = independent (run first), 2 = depends on tier 1, etc.
  - The numeric tier is the **canonical** `priority` value in plan JSON (what the orchestrator fans out on).
  - Human-readable trackers (`docs/plans/work/{NNN}-{name}.md`) use the same numeric tier in their Priority column. Do not use a separate P0/P1-style scale.
- Complexity: Low / Medium / High / Very High
- Save to `.agents/results/plan-{sessionId}.json` using the injected session ID; record that same ID in the plan JSON `session_id` field. Do not replace an active workflow's ID with a timestamp.
- Keep injected task/run IDs and the claim path. Write the human-readable `result-{agentId}-{taskId}-{runId}-{sessionId}.md` to `.agents/results/` per `../references/_shared/runtime/memory-protocol.md`. An independent manual run may create local session/task/run IDs once and reuse them throughout its artifacts.

## Step 4: Validate Plan
- Check: Can each task be done independently given its dependencies?
- Check: Are acceptance criteria measurable and testable, each with a stable ID covered by a `required_checks` entry (exact argv and cwd)?
- Check: Are dependencies, replay prompts, and retry policy explicit? Does every task that can run beside another one declare `inputs`, and does the list name everything its checks read?
- Check: Is `test_approach` valid where set (`tdd|test_after|not_applicable`), with rationale + alternative verification for every `not_applicable`? (`oma verify agent pm` enforces this contract)
- Check: Is security considered from the start (not deferred)?
- Check: Are affected API boundaries settled by an existing or updated contract before dependent frontend/mobile work?
- Check: Are major risks, owners, and approval points explicit when needed?

## On Error
See `resources/error-playbook.md` for recovery steps.
