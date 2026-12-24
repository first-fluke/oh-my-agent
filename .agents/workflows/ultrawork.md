---
name: ultrawork
description: Ultrawork - high-quality 5-phase development workflow with 10 review steps out of 15
disable-model-invocation: true
---

- Follow `.agents/skills/_shared/core/execution-policy.md` for authorization, clarification, verification, and completion. Execute required steps on the selected path in dependency order; apply documented branch and skip conditions.
- Follow `.agents/skills/_shared/core/code-intelligence.md`: discover configured tools; if the provider is unavailable or times out, use native search only for paths outside this project or ignored paths. Do not install or track repositories automatically.
- Persist coordination artifacts through the file-memory contract in `.agents/skills/_shared/runtime/memory-protocol.md`; it is independent of code-intelligence MCP tools.

---

## Agent execution evidence

Follow `.agents/skills/_shared/core/execution-policy.md` and `.agents/skills/_shared/runtime/result-contract.md`. Include QA and REFINE task IDs in the plan; the two plan reviews are not tasks of it (Steps 2-3). For each native agent, begin a run, record checks, and finalize its structured result; an Orca worker does the same for its own run. For CLI dispatch, pass `--task-id` and use the injected run identity. Complete phase logs before finalizing the QA/REFINE artifacts; code changes after verification require fresh checks.

## Vendor Detection

Before starting, determine your runtime environment by following `.agents/skills/_shared/core/vendor-detection.md`.
The detected runtime vendor and each agent's target vendor determine how agents are spawned in Phase 2 (IMPL), Phase 3 (VERIFY), Phase 4 (REFINE), and Phase 5 (SHIP).

**Inside an Orca session**, step 2 of that file's Dispatch Rule applies to every dispatch in this workflow: each implementation agent, each reviewer, and the Refactor Agent is its own Orca worker (`orca orchestration worker-start --agent <vendor>`). The `Native`, `Claude-native`, and `CLI fallback` lines in the phases below describe the paths outside Orca. A worker's spec carries the same prompt, names the oma role and its skill, and has the worker run `oma agent begin`/`verify`/`finish` for its plan task, in a worktree of its own after copying the plan there (`Orca session` in that file); a reviewer's spec also says "do not edit files". After starting workers, end the turn: Orca wakes this session when one sends `worker_done` or asks a question. Do not poll `progress-*` files or `oma agent status` for Orca workers.

---

## Cross-Context Review (CCR) Dispatch

Every review step in this workflow (the 10 reviews in `.agents/workflows/ultrawork/resources/multi-review-protocol.md`) runs as a **fresh, context-isolated reviewer subagent** — never inline in the main session, and never batched with implementation or with another review. This is mandatory; see the **Cross-Context Review (CCR) Mandate** in `multi-review-protocol.md`.

**One review = one fresh reviewer subagent.** The main session is the coordinator: it dispatches each review, waits for its verdict, and aggregates verdicts into the phase's `result-*.md` and `session-ultrawork.md`. For each review:

1. **Resolve the reviewer's target vendor** per the Per-Agent Dispatch rules (`.agents/oma-config.yaml`), then follow the Dispatch Rule in `.agents/skills/_shared/core/vendor-detection.md`: an Orca worker inside an Orca session; otherwise the native subagent path when `target_vendor === current_runtime_vendor`; otherwise `oma agent spawn` for that reviewer.
2. **Build the reviewer prompt from the isolation contract only** (`multi-review-protocol.md` → CCR Mandate): the durable artifacts under review *referenced by path* (git diff, changed files, `.agents/results/plan-{sessionId}.json`, prior `result-*.md`, test/lint output) plus a pointer to that single review's guide section in `.agents/workflows/ultrawork/resources/multi-review-protocol.md`. Do **NOT** paste this session's conversation history, the implementation agent's reasoning, or any prior review's verdict into the prompt.
3. **Dispatch one reviewer per review.**
   - Orca worker: `orca orchestration worker-start --spec-file <review-spec-file> --worktree current --agent <vendor>`, with the same prompt as the spec plus "do not edit files". A worker is a separate session, so it meets the isolation contract.
   - Claude-native: `Agent(subagent_type="qa-reviewer", prompt="CCR <review name> ONLY. Inputs (read fresh, assume no prior context): <artifact paths>. Guide: read <that review's section> in .agents/workflows/ultrawork/resources/multi-review-protocol.md. Write a structured verdict to memory.", run_in_background=true)` — multiple such calls in one message run in parallel, each in its own isolated context.
   - CLI fallback: `oma agent spawn qa <review-prompt-file> {sessionId} --task-id {review_task.id} -w {workspace}`
4. **Collect** each reviewer's structured verdict from memory and fold it into the phase's `result-*.md` and `session-ultrawork.md`.

Reviewers are read-only evaluators. Implementation and refactor **actions** (Phase 2 IMPL, and the structural refactor steps in Phase 4) remain with their action agents and are dispatched as before — only the review passes are isolated.

---

## Phase 0: Initialization (Lean Pre-Flight)

1. Read `.agents/skills/_shared/core/context-loading.md` and `.agents/workflows/ultrawork/resources/phase-gates.md` (load `.agents/skills/_shared/core/collaboration-policy.md` before dispatching parallel agents, and `.agents/skills/_shared/core/quality-principles.md` when scoping implementation/review work).
2. **Do NOT preload all of `.agents/workflows/ultrawork/resources/multi-review-protocol.md`** in the main coordinator session; each CCR reviewer subagent reads only its single assigned review guide section from that file.
3. **L1 decision checkpoints**: call `oma state emit "decision.made" '<json>' --session-id {sid}` and `oma state verify --workflow ultrawork --checkpoint <name> --instance "<id>" --session-id {sid}` directly at `PLAN_GATE` and `REFINE_GATE`. `{sid}` is the `sid` of the `[OMA STATE SNAPSHOT]` with the reason `workflow of this chat`; without such a snapshot, use `{sessionId}`. Without the option the decision can land in the session of another chat. Never wrap the commands in shell helpers. Consult `.agents/skills/_shared/runtime/event-spec.md` only if you need the full schema.
4. Resolve the session ID:
   - If a caller workflow (e.g. `/oma-mode`) delegated to ultrawork with an existing `sessionId`, **reuse it verbatim** — plan tasks, claims, and receipts must carry that session/task/run identity so artifact verification matches.
   - Otherwise generate one now (format: `YYYYMMDD-HHmmss`).
5. Record session start using memory write tool:
   - Create `session-ultrawork.md` in the memory base path
   - Include: session start time, session ID, user request summary, workflow version (ultrawork)
6. (Recommended) Attach a mechanical stop gate when the project has a cheap deterministic check:
   - `oma goal set --gate typecheck` (allowlist: `typecheck` | `test` | `lint`; maps to the package.json script)
   - While set, the Stop hook allows the session to end only when the gate passes; failures return the output tail. Add `--budget-minutes <n>` to bound the gate with an honest partial stop. This does not terminate external work. Apply `.agents/skills/_shared/core/execution-policy.md` for the whole-execution deadline and owned-resource shutdown; user cancellation overrides gate repair and recovery.

---

## Phase 1: PLAN (Steps 1-3)

### Step 1: Create Plan
Activate PM Agent to author the plan only (reviews are dispatched separately in Steps 2-3):

1. Analyze requirements.
2. Define API contracts.
3. Create a prioritized task breakdown.
4. Save plan to `.agents/results/plan-{sessionId}.json`.
5. Create `task-board-{sessionId}.md` in the memory path.
6. Use memory write tool to record plan completion.

The PM Agent MUST NOT review its own plan inline — that is a same-context self-review, exactly the anchoring/sycophancy failure the CCR Mandate forbids. Steps 2-3 run in fresh isolated reviewers.

### Steps 2-3: Plan Reviews (Cross-Context)
Dispatch each of Steps 2 and 3 as a **separate fresh isolated reviewer subagent** per the **Cross-Context Review (CCR) Dispatch** section. Each reviewer receives ONLY the plan artifact (`.agents/results/plan-{sessionId}.json`) and the original requirements, plus its own review guide section in `multi-review-protocol.md` — never the PM Agent's reasoning or this session's history. Collect both verdicts into `session-ultrawork.md` before evaluating PLAN_GATE.

Record both runs under the session `{sessionId}-planreview`: the first run of a session freezes its plan, and these reviews have to be able to change it.

```bash
oma agent begin qa-reviewer plan-review-completeness {sessionId}-planreview
oma agent begin qa-reviewer plan-review-simplicity {sessionId}-planreview
```

This session has no plan, so the warning about a missing plan is expected here.

CLI fallback:

```bash
oma agent spawn qa step-2-prompt.md {sessionId}-planreview --task-id plan-review-completeness -w {workspace}
oma agent spawn qa step-3-prompt.md {sessionId}-planreview --task-id plan-review-simplicity -w {workspace}
```

### Step 2: Plan Review (Completeness)
- **Executed by a fresh isolated reviewer subagent (CCR)**: Ensure requirements are fully mapped.

### Step 3: Over-Engineering Review (Simplicity)
- **Executed by a fresh isolated reviewer subagent (CCR)**: Check for unnecessary complexity (MVP focus).

### PLAN_GATE

Evaluate [the canonical PLAN_GATE](ultrawork/resources/phase-gates.md#plan_gate).

**On gate pass**:
1. Use memory edit tool to record phase completion in `session-ultrawork.md`.
2. Emit the chosen plan with its actual scope authorization and gate evidence. Use the current plan revision as `instanceId`; inside a caller's iteration loop, include the current iteration in that identity:
   ```bash
   oma state emit "decision.made" '{"subject":"ultrawork.plan-approved","instanceId":"<iteration and plan revision>","decision":"Implement <chosen plan option and scoped task IDs>.","rationale":"<existing scope authorization and why PLAN_GATE evidence supports this option>","evidence":["<plan artifact path>","<gate/review evidence paths>"]}' --session-id {sid}
   ```
3. Verify the required decision before Phase 2:
   ```bash
   oma state verify --workflow ultrawork --checkpoint plan-approved --instance "<iteration and plan revision>" --session-id {sid}
   ```
4. Dispatch the recorded plan using its task IDs and revision. The plan artifact and task claims carry the scope lock; no additional decision acknowledgment is required.

**Gate failure → Return to Step 1 only before the first executable task dispatch and within the existing review/cost bounds.** After dispatch the plan is immutable. Follow `result-contract.md`: classify product failures separately from `WORKFLOW_EVIDENCE_FAILURE`, preserve lineage/goal retry counters, and allow at most one metadata-only repair under the existing task before a partial handoff. Never return to PLAN or repeat its plan reviews to repair completion metadata. These rules also apply at VERIFY, REFINE, and SHIP gates.

---

## Phase 2: IMPL (Step 4)

### Step 4: Implementation
Spawn Implementation Agents (Backend/Frontend/Mobile) in parallel.

#### Per-Agent Dispatch
Dispatch each agent by the Dispatch Rule in `.agents/skills/_shared/core/vendor-detection.md`: an Orca worker when this session runs inside Orca; otherwise the runtime's native role subagent when the agent's target vendor is the current runtime and that native path is verified, otherwise `oma agent spawn` for that agent only.

- **Orca worker**: one `orca orchestration worker-start --agent <vendor>` per implementation role, in separate workspaces when roles edit the same files.
- **Native**: one call per implementation role (`backend-engineer`, `frontend-engineer`, `mobile-engineer`) with the prompt "Implement <domain> tasks per plan. IMPORTANT: Follow .agents/skills/_shared/core/context-loading.md rules." plus its task description, API contracts, and relevant context.
- **CLI fallback**:

```bash
oma agent spawn backend backend-prompt.md {sessionId} --task-id {backend_task.id} -w ./backend &
oma agent spawn frontend frontend-prompt.md {sessionId} --task-id {frontend_task.id} -w ./frontend &
wait
```

---

### Step 4.1: Monitor & Wait for Completion

**Wait for all implementation agents to complete before proceeding.**

1. Prefer host completion notifications; otherwise one coordinator reads changed `progress-{agentId}-{taskId}-{runId}-{sessionId}.md` files with bounded backoff under the shared execution policy.
2. Use configured code intelligence or its native fallback to verify implementation alignment
3. Check the injected claim and `result-{agentId}-{taskId}-{runId}-{sessionId}.md` to confirm completion
4. Use memory edit tool to record monitoring results in `session-ultrawork.md`

**Wait for completion or failure within the shared execution deadline. Cancellation or deadline exhaustion stops new work and starts bounded owned-resource shutdown; do not proceed to verification or recovery.**

### Step 4.2: Measure Baseline (Conditional)

If the task needs a measured baseline or experiment comparison with defined metrics:

1. Load `.agents/skills/_shared/conditional/quality-score.md`.
2. Reuse still-current check artifacts or run the relevant measurement commands.
3. For an actual experiment, record baseline evidence in `experiment-ledger-{sessionId}.md` through the configured coordination store.

Tests or lint being available does not require a composite score or a ledger. Required gates below apply independently.

### IMPL_GATE

Evaluate [the canonical IMPL_GATE](ultrawork/resources/phase-gates.md#impl_gate).

**On gate pass**: Use memory edit tool to record phase completion in `session-ultrawork.md`

**Gate failure → Return to Step 4, re-spawn failed agents, and repeat monitoring until GATE passes.**

---

## Phase 3: VERIFY (Steps 5-7)

### Steps 5-7: QA Verification (Cross-Context Review)
Dispatch each of Steps 5, 6, 7 as a **separate fresh isolated reviewer subagent** per the **Cross-Context Review (CCR) Dispatch** section. Do NOT run all three in one agent, and do NOT pass this session's history or the implementation agents' reasoning into any reviewer prompt. Each reviewer reads only the durable artifacts (git diff, changed files, `.agents/results/plan-{sessionId}.json`, `result-{agent}` files, test/lint output) plus its own review guide section from `multi-review-protocol.md`.

One `qa-reviewer` per step, dispatched together so they run in parallel, each with only its own inputs and guide section:

| Step | Reviewer prompt |
|:--|:--|
| 5 | "CCR Step 5 Alignment Review ONLY. Inputs (read fresh, assume no prior context): <diff + changed files + plan-{sessionId}.json>. Guide: Alignment Review section in multi-review-protocol.md. Write a structured verdict to memory." |
| 6 | "CCR Step 6 Security/Bug Review ONLY (npm audit, OWASP). Inputs (read fresh, assume no prior context): <diff + changed files + audit output>. Guide: Safety Review section in multi-review-protocol.md. Write a structured verdict to memory." |
| 7 | "CCR Step 7 Improvement/Regression Review ONLY. Inputs (read fresh, assume no prior context): <diff + test output>. Guide: Regression Review section in multi-review-protocol.md. Write a structured verdict to memory." |

CLI fallback:

```bash
oma agent spawn qa step-5-prompt.md {sessionId} --task-id {qa_alignment_task.id} -w {workspace}
oma agent spawn qa step-6-prompt.md {sessionId} --task-id {qa_safety_task.id} -w {workspace}
oma agent spawn qa step-7-prompt.md {sessionId} --task-id {qa_regression_task.id} -w {workspace}
```

---

### Monitor Reviewers & Aggregate

**Wait for all three VERIFY reviewers to complete before proceeding.**

1. Prefer completion notifications; otherwise use bounded polling of changed reviewer `progress-*` / verdict entries.
2. Confirm each reviewer wrote its structured verdict to memory.
   - **Claude-native path**: `qa-reviewer` calls dispatched with `run_in_background=true` report via completion notifications — collect each verdict from memory once notified (foreground calls return inline).
3. **Aggregate** the three verdicts into `.agents/results/result-qa-verify-{sessionId}.md` (this satisfies the VERIFY artifact contract without being overwritten by Phase 5 SHIP) and record the combined VERIFY result in `session-ultrawork.md`.

**Wait within the shared execution deadline. Cancellation or deadline exhaustion stops review and recovery and requires bounded owned-resource shutdown.**

### Step 5: Alignment Review
- **Executed by a fresh isolated reviewer subagent (CCR)**: Compare implementation vs plan.

### Step 6: Security/Bug Review (Safety)
- **Executed by a fresh isolated reviewer subagent (CCR)**: Check for vulnerabilities (Safety).

### Step 7: Improvement Review (Regression Prevention)
- **Executed by a fresh isolated reviewer subagent (CCR)**: Run regression tests.

### Step 7.1: Check Post-VERIFY Measurements (Conditional)

If a comparable baseline was recorded at Step 4.2 and subsequent changes affect it:
1. Refresh only measurements affected by changes since the baseline; preserve QA findings as independent evidence
2. Compare each applicable metric with the IMPL baseline using the same method
3. For an actual experiment, record the comparison and decision in the Experiment Ledger

### VERIFY_GATE

Evaluate [the canonical VERIFY_GATE](ultrawork/resources/phase-gates.md#verify_gate).

**On gate pass**: Use memory edit tool to record phase completion in `session-ultrawork.md`

**Gate failure (1st time)** → Before re-spawning for the next VERIFY cycle, check the session cost cap:

> **Review Loop termination conditions** (OR, whichever fires first wins):
> 1. Gate failure count has reached the configured maximum iterations (default: 5 total VERIFY + REFINE cycles). Do not start another cycle.
> 2. Session cost cap exceeded: `oma agent spawn` enforces `session.quota_cap` mechanically — when the cap is exceeded it prints the quota message and refuses the spawn with a `[session-cost] Quota cap exceeded` error (no cap configured → spawns proceed normally). If a spawn is rejected that way, stop the loop immediately, save all current step results, and report to the user that the loop was terminated early due to quota. The cap counts `oma agent spawn` runs only; it does not limit Orca workers.
>
> If neither condition is met, return to Step 4 and continue.

**Root-cause-first fix mandate:** when re-spawning implementation agents to address QA findings, the fix prompt MUST require root-cause remediation. Forbid tactical patches (try/catch swallowing the error, validation bypass, hardcoded values, feature flags hiding the bug, silencing the failing test) unless the agent explicitly justifies why a structural fix is out of scope (upstream library bug, deprecated path, hotfix window).

**Gate failure (2nd time on same issue, and termination conditions not yet met)** → Reassess the cause. If a different mechanism needs testing and the shared recovery budget can cover the round, use `.agents/skills/_shared/conditional/exploration-loop.md`:
1. Reserve the 2-3 distinct hypothesis attempts within the existing aggregate attempt and cost budget.
2. Preserve the baseline and isolate each experiment's owned changes.
3. Compare required checks and defined measurements; no composite score is required.
4. Record the evidence and decision, integrate a qualifying candidate, and re-run affected verification before resuming the gate.

If exploration cannot resolve the issue within budget, preserve partial results and report the unresolved criteria.

---

## Phase 4: REFINE (Steps 8-12)

### Steps 8-12: Deep Refinement
REFINE mixes two kinds of work: **reviews** (Steps 9, 11), which are read-only evaluations, and **refactor actions** (Steps 8, 10, 12), which change code.

**First, dispatch the two reviews as fresh isolated reviewer subagents** per the **Cross-Context Review (CCR) Dispatch** section — one reviewer for Step 9 (Reusability), one for Step 11 (Consistency). Each reads only the durable artifacts (git diff, changed files) plus its guide section in `multi-review-protocol.md`; do not pass this session's history or the implementation agents' reasoning. Collect their verdicts from memory.

**Then, spawn the Refactor Agent** to perform the refactor actions (Steps 8, 10, 12) and apply the isolated reviewers' findings, and to write `result-refactor-{sessionId}.md` (this satisfies the REFINE artifact contract).

Reviews, one `qa-reviewer` each, isolated contexts:

| Step | Reviewer prompt |
|:--|:--|
| 9 | "CCR Step 9 Reusability Review ONLY. Inputs (read fresh, assume no prior context): <diff + changed files>. Guide: Reusability Review section in multi-review-protocol.md. Write a structured verdict to memory." |
| 11 | "CCR Step 11 Consistency Review ONLY. Inputs (read fresh, assume no prior context): <diff + changed files>. Guide: Consistency Review section in multi-review-protocol.md. Write a structured verdict to memory." |

Refactor actions, after the review verdicts are collected — one `refactor-engineer`: "Execute Phase 4 refactor actions. Step 8: Split large files. Step 10: Side Effect analysis (References of every changed symbol). Step 12: Cleanup dead code. Apply the collected Reusability/Consistency verdicts. Write result-refactor-{sessionId}.md. IMPORTANT: Follow .agents/skills/_shared/core/context-loading.md rules."

CLI fallback:

```bash
oma agent spawn qa step-9-prompt.md {sessionId} --task-id {qa_reuse_task.id} -w {workspace}
oma agent spawn qa step-11-prompt.md {sessionId} --task-id {qa_consistency_task.id} -w {workspace}
oma agent spawn refactor refine-prompt.md {sessionId} --task-id {refine_task.id} -w {workspace}
```

---

### Monitor Reviewers & Refactor Agent Progress

**Wait for the two reviewers and the Refactor Agent to complete refinement before proceeding.**

1. Confirm both isolated reviewers wrote their structured verdicts to memory.
2. Prefer completion notifications; otherwise use bounded polling of the refactor run's changed `progress-{agentId}-{taskId}-{runId}-{sessionId}.md` file.
3. Check the `refine_task` claim and its run-scoped result report. The injected
   claim path, not an agent-derived filename, is the completion identity.
   - **Claude-native path**: use the native result and persist it against the same plan task ID/run ID.
4. Use memory edit tool to record refinement results (reviews + actions) in `session-ultrawork.md`

**Wait within the shared execution deadline. Cancellation or deadline exhaustion stops refinement and recovery and requires bounded owned-resource shutdown.**

### Step 8: Split Large Files/Functions
- **Executed by Refactor Agent (action)**: Files > 500 lines, Functions > 50 lines.

### Step 9: Integration/Reuse Review (Reusability)
- **Executed by a fresh isolated reviewer subagent (CCR)**: Check for duplicate logic.

### Step 10: Side Effect / Cascade Impact Analysis
- **Executed by Refactor Agent (action)**: Analyze impact scope.

### Step 11: Full Change Consistency Review
- **Executed by a fresh isolated reviewer subagent (CCR)**: Review naming and style.

### Step 12: Clean Up Unused Code
- **Executed by Refactor Agent (action)**: Remove newly created dead code.

### Step 12.1: Check Post-REFINE Measurements (Conditional)

If a comparable baseline was recorded at Step 4.2 and subsequent changes affect it:
1. Refresh measurements affected by refinement
2. Compare applicable metrics with Post-VERIFY evidence
3. Apply the measurement recovery rule in [REFINE_GATE](ultrawork/resources/phase-gates.md#refine_gate).
4. Record actual experiment decisions and evidence, including discarded or inconclusive attempts

### REFINE_GATE

Evaluate [the canonical REFINE_GATE](ultrawork/resources/phase-gates.md#refine_gate).

**On gate pass or a documented skip**:
1. Use memory edit tool to record the accepted changes or exact skip condition in `session-ultrawork.md`. A skip bypasses the refactor dispatch, but still records its outcome before SHIP.
2. Emit and verify the actual REFINE outcome for this iteration and plan revision:
   ```bash
   oma state emit "decision.made" '{"subject":"ultrawork.refine-outcome","instanceId":"<iteration and plan revision>","decision":"<keep identified refinement changes|skip refinement for the identified scope>","rationale":"<actual gate evidence or exact documented skip condition>","evidence":["<refinement report or recorded skip artifact path>"]}' --session-id {sid}
   oma state verify --workflow ultrawork --checkpoint refine-outcome --instance "<iteration and plan revision>" --session-id {sid}
   ```

**Gate failure → Before re-spawning the Refactor Agent, apply the same termination check:**

> Apply the **Review Loop termination conditions** stated under VERIFY_GATE. REFINE failures count toward the same maximum (default: 5 cycles across all phases), and a spawn rejected for the session cost cap ends the loop the same way.
>
> If neither condition is met, re-spawn the Refactor Agent with specific issues and repeat until GATE passes.

**Skip handling**: Apply the canonical REFINE_GATE skip conditions and record the reason in `session-ultrawork.md`.

---

## Phase 5: SHIP (Steps 13-15)

### Steps 13-15: Final QA & Deployment Readiness (Cross-Context Review)
Dispatch each of Steps 13, 14, 15 as a **separate fresh isolated reviewer subagent** per the **Cross-Context Review (CCR) Dispatch** section. Do NOT run them in one agent, and do NOT pass this session's history or the implementation/refine agents' reasoning into any reviewer prompt. Each reviewer reads only the durable artifacts (git diff, changed files, lint/coverage output, prior `result-*.md`) plus its own review guide section in `multi-review-protocol.md`.

One `qa-reviewer` per step, dispatched together so they run in parallel, each with only its own inputs and guide section:

| Step | Reviewer prompt |
|:--|:--|
| 13 | "CCR Step 13 Code Quality Review ONLY (lint/coverage). Inputs (read fresh, assume no prior context): <diff + lint/coverage output>. Guide: Quality Review section in multi-review-protocol.md. Write a structured verdict to memory." |
| 14 | "CCR Step 14 UX Flow Verification ONLY. Inputs (read fresh, assume no prior context): <diff + user journey/routes>. Guide: UX Flow Review section in multi-review-protocol.md. Write a structured verdict to memory." |
| 15 | "CCR Step 15 Deployment Readiness Review ONLY (final cascade impact, secrets, migrations, checklist). Inputs (read fresh, assume no prior context): <diff + referencing symbols + secrets/migrations checklist>. Guide: Deployment Readiness Review section in multi-review-protocol.md. Write a structured verdict to memory." |

CLI fallback:

```bash
oma agent spawn qa step-13-prompt.md {sessionId} --task-id {qa_quality_task.id} -w {workspace}
oma agent spawn qa step-14-prompt.md {sessionId} --task-id {qa_ux_task.id} -w {workspace}
oma agent spawn qa step-15-prompt.md {sessionId} --task-id {qa_ship_task.id} -w {workspace}
```

---

### Monitor Reviewers & Aggregate

**Wait for all SHIP reviewers to complete final review before proceeding.**

1. Confirm each reviewer wrote its structured verdict to memory.
   - **Claude-native path**: `qa-reviewer` calls dispatched with `run_in_background=true` report via completion notifications — collect each verdict from memory once notified (foreground calls return inline).
2. **Aggregate** the three verdicts into `.agents/results/result-qa-ship-{sessionId}.md` (preserving Phase 3's `.agents/results/result-qa-verify-{sessionId}.md`) and record the combined final result in `session-ultrawork.md`.

**Wait within the shared execution deadline. Cancellation or deadline exhaustion stops SHIP review and recovery and requires bounded owned-resource shutdown.**

### Step 13: Code Quality Review
- **Executed by a fresh isolated reviewer subagent (CCR)**: Lint, Types, Coverage.

### Step 14: UX Flow Verification
- **Executed by a fresh isolated reviewer subagent (CCR)**: User journey check.

### Step 15: Deployment Readiness Review (Final)
- **Executed by a fresh isolated reviewer subagent (CCR)**: Final impact check, Secrets, Migrations, SHIP checklist.

### Step 15.1: Final Measurements & Session Summary (Conditional)

If a defined measurement comparison was active during this session:
1. Refresh affected final measurements only if existing evidence is stale
2. Summarize actual experiments, comparison evidence, and decisions if a ledger exists
3. Record a lesson in `lessons-{sessionId}.md` only when experiment evidence establishes a reusable cause and prevention action
4. Link measurement and experiment artifacts in the session result

When review findings expose a reusable success or failure pattern, link the finding and its adjudicating evidence in the existing result artifact. A disputed finding is unresolved until evidence settles it; do not classify every disagreement as a false positive. Use `.agents/skills/_shared/core/session-metrics.md` for a requested retrospective or separate session summary. No weighted evaluator score or rolling-session threshold is required.

### SHIP_GATE

Evaluate [the canonical SHIP_GATE](ultrawork/resources/phase-gates.md#ship_gate).

**On gate pass**: Use memory write tool to record final results in `session-ultrawork.md`

**Gate failure → Address issues, re-run affected steps, and repeat until GATE passes.**

---

## Step 16: Optional Doc Verify Hook (post-SHIP; outside the 15-step model)

If `oma-config.yaml` has `docs.auto_verify: true`:

1. Run `oma docs verify --json` from the repo root.
2. Capture the JSON output.
3. If `broken.length === 0`: print `docs verified clean (N docs)` summary to stdout and continue with workflow completion.
4. If `broken.length > 0`: print a 1-3 line summary identifying which docs have drift, and a hint `Run /oma-docs verify for the full report.` Continue with workflow completion (warn-only, never block).
5. If `oma-docs` is not available (CLI command missing): skip silently.

This hook is opt-in; the default `auto_verify: false` skips this step entirely.

---

## Review Steps Summary

| Phase  | Steps | Agent                          | Execution           | Perspective                       |
| ------ | ----- | ------------------------------ | ------------------- | --------------------------------- |
| PLAN   | 1-3   | PM (author) + CCR reviewers    | CCR isolated review | Completeness, Simplicity          |
| IMPL   | 4     | Dev Agents                     | Spawn (action)      | Implementation                    |
| VERIFY | 5-7   | CCR reviewers                  | CCR isolated review | Alignment, Safety, Regression     |
| REFINE | 8-12  | Refactor Agent + CCR reviewers | Action + CCR review | Reusability, Cascade, Consistency |
| SHIP   | 13-15 | CCR reviewers                  | CCR isolated review | Quality, UX, Deploy/Impact        |

The workflow retains 10 review steps with fresh isolated reviewers and conditional measurement checkpoints. Review count alone does not establish correctness.

Every review runs in its own fresh context (never inline, never batched) per the **Cross-Context Review (CCR) Dispatch** section and the CCR Mandate in `multi-review-protocol.md`.

---

## Conditional Measurement and Recovery

| Pattern | When Active | Reference |
|---------|-------------|-----------|
| **Continuous metrics** | When a defined metric comparison is needed | `quality-score.md` (loaded at VERIFY/SHIP) |
| **Keep/Discard** | When comparing actual experiments | `quality-score.md` acceptance and comparison criteria |
| **Experiment logging** | When an actual experiment is run | `experiment-ledger.md` (via memory protocol) |
| **Hypothesis exploration** | On repeated gate failures | `exploration-loop.md` (loaded on trigger) |
| **Runtime learning** | At session end, if experiments exist | `lessons-{sessionId}.md` |

All protocols are loaded **conditionally** per `context-loading.md`, not at Phase 0.
