---
name: work
description: Canonical multi-agent workflow that loads or creates a plan, dispatches parallel specialist agents, monitors progress, verifies results, and runs QA review
disable-model-invocation: true
---

- Follow `.agents/skills/_shared/core/execution-policy.md` for authorization, clarification, verification, and completion. Execute required steps on the selected path in dependency order; apply documented branch and skip conditions.
- Follow `.agents/skills/_shared/core/code-intelligence.md`: discover the configured provider's tools; use native search only for paths outside this project or ignored paths when unavailable or timed out. Do not install a provider or track a repository automatically.
- Persist coordination artifacts through native file tools and `.agents/skills/_shared/runtime/memory-protocol.md`; that path is independent of code-intelligence MCP tools.
- Follow `.agents/skills/_shared/core/context-loading.md` and load only task-relevant resources.

---

## Agent execution evidence

Follow `.agents/skills/_shared/core/execution-policy.md` and `.agents/skills/_shared/runtime/result-contract.md`. Include QA and REFINE task IDs in the plan. For each native agent, begin a run, record checks, and finalize its structured result; an Orca worker does the same for its own run. For CLI dispatch, pass `--task-id` and use the injected run identity. Complete phase logs before finalizing QA/REFINE artifacts; code changes after verification require fresh checks.

### Plan lineage and bounded recovery

- Follow the lineage and evidence-failure rules in `result-contract.md`. Set a stable plan `lineage_id` (defaults to the session ID) and task `goal_id` (defaults to the task ID). Alternate task IDs for the same logical goal share its budget. Reuse this lineage when a session is resumed; never mint an identity to reset recovery counters.
- The first task dispatch freezes the full JSON plan. Do not add PM, plan-review, or evidence-repair tasks, rename tasks, or revise acceptance criteria after dispatch. A real scope/contract change requires an explicitly separated new session and lineage, with the prior run reported as `partial` or `failed`.
- Validate dependencies before dispatch. Reject cycles and tasks whose purpose is to recursively regenerate or review this execution plan. Plan creation and initial plan review happen before executable task dispatch.
- `max_attempts` defaults to 3 including the original attempt, shared by lineage and logical goal across direct dispatch, retries, and exploration (one aggregate recovery budget). Set any different bound before dispatch. Review/cost limits can stop earlier; they cannot reset this counter.
- Classify failures as `PRODUCT_FAILURE` or `WORKFLOW_EVIDENCE_FAILURE` before choosing recovery. Passing current product checks with invalid claims, artifact bindings, or coordination digests is an evidence failure. Never return to Step 1 or import ultrawork's plan-review loop for it.
- Automatic resume blocks evidence-only replay. At most one metadata-only repair may use the existing task and frozen contract, consuming the same budget. Correct claims/report bindings and reverify; do not change product inputs or launch more planners/reviewers. If it still fails, stop with `partial` or `failed` (never force-complete), reporting the failing run/claim/artifact paths, the exact diagnostic, and the remaining correction. Report product verification separately from workflow completion.

## Vendor Detection

Before starting, determine your runtime environment by following `.agents/skills/_shared/core/vendor-detection.md`.
Whether the session runs inside Orca, the detected runtime vendor, and each agent's target vendor determine how agents are spawned (Step 3) and monitored (Step 4).

---

## Step 0: Preparation (Lean Pre-Flight)

1. Follow `.agents/skills/_shared/core/context-loading.md` and `.agents/skills/_shared/runtime/memory-protocol.md`. Load `.agents/skills/_shared/core/collaboration-policy.md` before dispatching parallel agents.
2. **L1 decisions**: call `oma state emit "decision.made" '<json>' --session-id {sid}` and `oma state verify --workflow work --checkpoint <name> --instance "<id>" --session-id {sid}` directly with a concrete `instanceId` — never wrap them in shell helpers. `{sid}` is the `sid` of the `[OMA STATE SNAPSHOT]` with the reason `workflow of this chat`; without such a snapshot, use `{sessionId}`. Without the option the decision can land in the session of another chat. Consult `.agents/skills/_shared/runtime/event-spec.md` only if you need the full event schema reference.
3. **Session ID**: if a caller workflow (e.g., `/oma-mode`) delegated to `/work` with an existing `sessionId`, reuse it verbatim. Otherwise generate one now in `YYYYMMDD-HHmmss` format. It keys `.agents/results/plan-{sessionId}.json`, `task-board-{sessionId}.md`, and run-scoped `progress-*` / `result-*` artifacts.
4. Track session state in `session-work.md` and `task-board-{sessionId}.md` in the memory base path (or sync via `oma state sync-views`), recording session start time, session ID, and user request summary. Inside an Orca session, keep `session-work.md` only; Orca Tasks hold task status (Step 2).

---

## Step 1: Load or Create Plan

### 1a. Load

Look for an existing plan file:

1. Check `.agents/results/plan-{sessionId}.json` (current session's plan).
2. If not found: find the most recent `.agents/results/plan-*.json` file.
3. A plan is **usable** only when every task carries an agent assignment, a priority tier, its dependencies, and acceptance criteria, with an acyclic graph and no recursive planning/review tasks. Before first dispatch, a missing/incomplete plan falls through to 1b. After dispatch, load only the frozen plan for this lineage; never substitute the most recent plan or create a remediation plan.

### 1b. Create (no usable plan)

1. Analyze the request and identify involved domains (frontend, backend, mobile, db, QA, etc.) using configured code-intelligence tools.
   - **Single domain**: suggest using the owning skill or specialist agent directly (unless the user explicitly requested a team plan).
   - **Multiple domains**: proceed with PM task decomposition.
2. Read and follow `.agents/workflows/plan.md` (or activate the PM Agent), passing this `{sessionId}` and requiring an executable JSON plan at `.agents/results/plan-{sessionId}.json` with API contracts, priority tiers, dependencies, and acceptance criteria.
3. Present the plan (priority tiers, agent assignments, dependencies) under `.agents/skills/_shared/core/execution-policy.md`: proceed immediately when the requested work is already authorized; ask only for a material missing decision or new authorization.
4. Once saved and authorized, load it and continue to Step 2 with the same `{sessionId}`.

- **Do NOT spawn agents without a usable plan.** Stop and report only if the user declines to plan or the request is too underspecified to decompose.

---

## Step 2: Initialize Session & Task References

1. Load `.agents/oma-config.yaml` (`language`, `model_preset`, and per-agent `agents:` overrides) and resolve the agent-to-model mapping.
2. **Task references**: classify each planned task into `domain_tags` by matching against the `Intent signature` block of installed `.agents/skills/oma-*/SKILL.md`, and select the references the task needs (see `.agents/skills/oma-orchestration/SKILL.md`, PHASE 1.5). One confidently matched skill is sufficient; expand only when classification is uncertain or a dependency requires another domain.
3. Record the tasks for the dispatch engine (`.agents/skills/oma-orchestration/SKILL.md`, canonical step 4):
   - **Orca session**: create a Run and one Orca Task per plan task with `orca orchestration task-create`, passing the plan task's dependencies as `--deps`. Put task ownership, `Selected References`, and `Selection Reason` in each Task's spec. Do not write `task-board-{sessionId}.md`.
   - **Otherwise**: write `task-board-{sessionId}.md` (and `orchestrator-session-{sessionId}.md` when coordinating CLI spawns) in the memory base path with task ownership, priority tiers, `Selected References`, and `Selection Reason`.

   These are coordinator notes, not launcher-enforced exposure fields.

---

## Step 3: Spawn Agents by Priority Tier

Load `.agents/skills/_shared/core/collaboration-policy.md` before dispatching parallel agents. Spawn agents by priority tier (lowest first: tier 1, then tier 2, ...), running same-priority tasks in parallel in separate workspaces to avoid file conflicts.

- Each agent receives: task description, API contracts from `.agents/results/api-contracts/` (run artifacts) or `docs/plans/contracts/` (durable specs), relevant context from `.agents/skills/_shared/core/context-loading.md`, and its selected references with load conditions (see `.agents/skills/oma-orchestration/resources/subagent-prompt-template.md`, `Task references`).
- Update `task-board-{sessionId}.md` with agent status and run identities (outside Orca; Orca Tasks record this themselves).
- If a failed task's review history shows a needed domain reference was missing, update its reference selection without changing the frozen acceptance contract and re-dispatch with it.

### Per-Agent Dispatch

Dispatch each planned agent by the Dispatch Rule in `.agents/skills/_shared/core/vendor-detection.md`: an Orca worker when this session runs inside Orca; otherwise the runtime's native role subagent when the agent's target vendor matches the current runtime and that native path is verified, otherwise `oma agent spawn` for that agent only.

- **Orca worker**: one `orca orchestration worker-start --task <id> --agent <vendor>` per ready Task. The spec names the oma role, its skill, the plan task ID, and the commands the worker runs, in this order (`.agents/skills/oma-orchestration/SKILL.md`, canonical step 5):
  1. In a worktree of its own: `mkdir -p .agents/results && cp {project root}/.agents/results/plan-{sessionId}.json .agents/results/`. Git ignores the plan, so a new worktree does not have it.
  2. `oma agent begin`, `oma agent verify`, `oma agent finish`.

  The receipt belongs to the worker's folder; read it with `oma agent status {sessionId} {agent-id} --project-root {worktree}`. A dependent Task becomes ready when the Tasks it depends on succeed.
- **Native**: one call per agent using the role names in `vendor-detection.md` (for example `backend-engineer`, `frontend-engineer`).
- **CLI fallback**: pass `--task-id {task.id}` on every spawn:

```bash
oma agent spawn backend "task description" {sessionId} --task-id {task.id} -w ./backend &
oma agent spawn frontend "task description" {sessionId} --task-id {task.id} -w ./frontend &
wait
```

---

## Step 4: Monitor Progress

- Apply the execution deadline, cancellation, resource ownership, and bounded shutdown rules in `.agents/skills/_shared/core/execution-policy.md`. Cancellation or deadline exhaustion stops dispatch, gate repair, and recovery.
- **Orca workers**: end the turn after starting them. Orca wakes this session when a worker sends `worker_done` or asks a question; act on that message, then start the Tasks that became ready. Do not poll.
- **Other paths**: prefer host completion notifications. If polling is needed, one coordinator checks `oma agent status {sessionId} {agent_id}` and changed `progress-{agentId}-{taskId}-{runId}-{sessionId}.md` files with bounded backoff.
- Update `task-board-{sessionId}.md` with status changes (outside Orca) and verify API contract alignment between agents.
- **Silent misdirected write (`no-artifact` / exit code 3)**: a vendor exiting 0 without writing a result artifact under the workspace is a failed spawn. Never collect it as completed; re-dispatch (natively if the external vendor is unreliable) and check the session trail for `blocker.raised`.
- **Stalled progress**: diagnose from observed failures, missing artifacts, and unmet acceptance criteria rather than fixed turn ratios. Before resuming or re-dispatching, save completed work, remaining criteria, verification, and artifact paths, preserving partial results and avoiding duplicate live attempts (follow `.agents/skills/_shared/core/context-loading.md`).

> **Claude Code note**: agents dispatched with `run_in_background=true` report via background completion notifications, not synchronous return values — wait for each notification before proceeding to verification (foreground calls return inline). `oma agent status` and `progress-*` polling remain the monitoring path for CLI-fallback spawns.

---

## Step 5: Verify Completed Agents & QA Review

For each completed agent, first classify any failure under **Plan lineage and bounded recovery**. An evidence-only failure takes the bounded metadata repair/handoff path and does not restart this product review loop. All cycles below consume the same lineage/goal aggregate recovery budget.

1. **Mechanical self-check**: require the implementation agent to run applicable lint, typecheck, tests, and diff-scope checks. Feed failures back for correction, up to 3 cycles.
2. **Automated verify**: run only for `backend`, `frontend`, `mobile`, `qa`, `debug`, and `pm`. For `db`, `refactor`, `architecture`, `tf-infra`, and `docs`, record `SKIP (unsupported agent type)` and continue:
   ```bash
   bash .agents/skills/oma-orchestration/scripts/verify.sh {agent-type} {workspace}
   ```
   - PASS (exit 0) or documented unsupported-type SKIP: continue to QA cross-review.
   - FAIL (exit 1): recover within the shared aggregate recovery budget; when a bound is reached, preserve partial evidence, stop recovery, and do not report the task as completed.
3. **QA cross-review**: spawn a QA agent (inside Orca, a `qa-reviewer` worker whose spec says "do not edit files") with the diff, acceptance criteria, mechanical-check evidence, and automated-verify result/SKIP reason to review:
   - Security (OWASP Top 10)
   - Performance
   - Accessibility (WCAG 2.2 AA)
   - Code quality
   On FAIL, send findings to Step 6 or back to the implementation agent. After documented review limits, preserve failed checks and unresolved work, then report `partial` or `failed`; never force-complete.

### Step 5.1: Measure Relevant Baseline (Conditional)

Only when the task requires a baseline or experiment comparison with defined metrics:
1. Load `.agents/skills/_shared/conditional/quality-score.md`.
2. Reuse current evidence or measure the relevant behavior with project commands, preserving independent acceptance checks.
3. Record comparable evidence in the ledger for an actual experiment; ordinary QA does not require scoring.

### Collect & Emit Verification Verdict

Read each agent's claim and run-scoped report. Collect as `completed` only plan tasks with successful required checks; summarize partial, blocked, and failed tasks with their remaining issues.

Emit and verify the aggregate verdict before moving on or reporting:

```bash
oma state emit "decision.made" '{"subject":"work.qa-verdict","instanceId":"<plan revision and review round>","decision":"<accepted task/run IDs; change requests; remaining findings>","rationale":"<why the cited checks support each acceptance or requested change>","evidence":["<review/result artifact paths>"]}' --session-id {sid}
oma state verify --workflow work --checkpoint qa-verdict --instance "<plan revision and review round>" --session-id {sid}
```

---

## Step 6: Address Issues and Iterate

If QA finds CRITICAL or HIGH issues:

Apply the shared per-task attempt and cost budget in `.agents/skills/oma-orchestration/SKILL.md`. Count the original attempt, each retry, and every exploration hypothesis; the workflow cycle limit never grants additional attempts.

1. Select the action for each finding and identify its current revision/attempt before re-dispatch. **The fix prompt MUST instruct root-cause remediation, not symptom suppression.** Forbid tactical patches (try/catch swallowing, validation bypass, hardcoded values, feature flags hiding the bug, silencing the failing test) unless the agent explicitly justifies why a structural fix is out of scope for this iteration (e.g., upstream library bug, deprecated path, hotfix window).
2. Emit and verify one record for the review round, before its first fix and before any finding is deferred or ignored:
   ```bash
   oma state emit "decision.made" '{"subject":"work.remediation-choice","instanceId":"<plan revision and review round>","decision":"<fix F1 and F2 (backend), F3 (frontend); defer F4>","rationale":"<causes, and for each deferred or ignored finding the authorization and the accepted risk>","evidence":["<review report path>"]}' --session-id {sid}
   oma state verify --workflow work --checkpoint remediation-choice --instance "<plan revision and review round>" --session-id {sid}
   ```
3. Dispatch authorized fixes to their owners with the recorded action and evidence. If a defined comparison is active, refresh affected measurements after the fix and verify required checks.
4. Before each new fix cycle, apply cancellation/deadline precedence from the shared execution policy, then check termination:

   > **Fix Loop termination conditions** (OR, whichever fires first wins):
   > 1. Total fix cycles have reached the configured maximum (default: 5). Do not start another cycle; report the remaining CRITICAL/HIGH findings and stop.
   > 2. Session cost cap exceeded: `oma agent spawn` enforces `session.quota_cap` mechanically and rejects spawns with `[session-cost] Quota cap exceeded`. Stop immediately, save current results, and report early termination due to quota. `session.quota_cap` applies to `oma agent spawn` only; it does not count or limit Orca workers, so inside Orca only condition 1 ends the loop.
   >
   > If neither condition is met, repeat Steps 4-6.

5. **If reactive recovery has failed and budget remains**: choose an exploration round using `.agents/skills/_shared/conditional/exploration-loop.md`; reserve all 2–3 hypothesis attempts before dispatch. If budget is insufficient, preserve remaining issues and report `partial` or `failed`; never force-complete.
   - Re-spawn the same agent type with distinct hypothesis prompts, the same plan task ID, unique run IDs, and separate workspaces
   - QA checks each candidate against required behavior and comparable measurements; adopt the qualifying candidate and record experiments in the ledger.

---

## Step 7: Optional Doc Verify Hook & Final Report

### Optional Doc Verify Hook

If `.agents/oma-config.yaml` has `docs.auto_verify: true`:

1. Run `oma docs verify --json` from the repo root.
2. If `broken.length === 0`: print `docs verified clean (N docs)` and continue.
3. If `broken.length > 0`: print a 1–3 line summary of drifting docs and a hint `Run /oma-docs verify for the full report.` (warn-only, never block).
4. If `oma-docs` is unavailable (CLI command missing): skip silently.

### Final Report

Present the session summary to the user and record final results in coordination memory:

- Completed tasks with verified checks, plus any partial/failed tasks with error details and suggested next steps (manual fix, targeted re-run, or `/review`).
- If actual experiments were run, summarize experiment decisions and comparable measurement evidence, and record reusable cause/prevention lessons in `lessons-{sessionId}.md` (never edit installed skill definitions).
