---
title: "Guide: Multi-Agent Projects"
sidebar_label: Multi-Agent Projects
description: Complete guide for coordinating multiple domain agents across frontend, backend, database, mobile, and QA, from planning through merge.
---

# Guide: Multi-Agent Projects

## When to use multi-agent coordination

Use multi-agent coordination when a feature spans multiple domains, such as a backend API, frontend UI, database schema, mobile client, or QA review, and those domains can progress in parallel without changing the same files.

Multi-agent coordination is the right choice when:

- The task involves 2 or more domains (frontend, backend, mobile, db, QA, debug, pm).
- There are API contracts between domains (e.g., a REST endpoint consumed by both web and mobile).
- You want parallel execution to reduce wall-clock time.
- You need QA review after implementation across all domains.

If your task fits entirely within one domain, use the specific agent directly instead.

---

## The full sequence: /plan to /review

The recommended multi-agent workflow has four steps.

```mermaid
flowchart LR
  plan["/plan"] --> planFile["plan-{sessionId}.json"]
  planFile -->|"loaded by"| work["/work"]
  work -.->|"no usable plan"| plan
  work --> spawn["Agents per priority tier (Orca workers, native subagents, or oma agent spawn)"]
  spawn --> review["/review (QA)"]
```

### Step 1: /plan for requirements and task decomposition

The `/plan` workflow runs inline (no subagent spawning) and produces a structured plan.

```text
/plan
```

What happens:

1. **Gather requirements**: The PM agent asks about target users, core features, constraints, and deployment targets.
2. **Analyze technical feasibility**: Uses the configured code-intelligence provider to scan the existing codebase for reusable code and architecture patterns.
3. **Define API contracts**: Designs endpoint contracts (method, path, request/response schemas, auth, error responses) and saves them to `.agents/results/api-contracts/` (run artifacts), promoting durable specs to `docs/plans/contracts/` when committed.
4. **Decompose into tasks**: Breaks the project into actionable tasks, each with assigned agent, title, acceptance criteria, priority tier (1 runs first), and dependencies.
5. **Show the plan**: Presents tasks, agents, order, and completion criteria, then goes on. It asks only when a decision or an authorization is missing.
6. **Save plan**: Writes the plan to `.agents/results/plan-{sessionId}.json`, and for Medium and Complex work a tracker to `docs/plans/work/`.

The output `.agents/results/plan-{sessionId}.json` is the input for `/work`.

### Step 2: /work for execution

```text
/work
```

1. Loads `.agents/results/plan-{sessionId}.json`, or another plan that you named or that has the goal of this request, and says which one. When no usable plan exists, it creates one through `/plan` with the same session ID; you see that plan before any agent starts.
2. Settles the [session ID](#session-id-strategy) of the run.
3. Selects the skill references each task needs and records the tasks: `task-board-{sessionId}.md` in the memory directory, or Orca Tasks with dependencies inside an Orca session. The selected references are coordinator notes; the launcher does not enforce them.
4. Dispatches agents by priority tier (tier 1 first, then tier 2, and so on), with same-tier tasks in parallel. Each agent gets its task description, API contracts, context, and selected references. Inside Orca every agent is an Orca worker; elsewhere it is a native subagent when the vendor matches, and `oma agent spawn` otherwise.
5. Waits for the message that an agent is finished. Inside Orca the coordinator ends its turn and Orca wakes it when a worker reports or asks a question. Only where the host sends no messages, it asks `oma agent status` at growing intervals.
6. Checks each finished task: its receipt with the required checks of the plan, `oma verify agent` for scope, secrets, and role checks, and the API contracts. Then it merges the work from separate worktrees with `oma run merge`, for which it asks you once before the first worktree, and one QA agent reviews the merged result (OWASP Top 10, performance, accessibility, code quality). `WARNING` means only MEDIUM findings and passes.
7. Sends CRITICAL and HIGH findings back to the owner of the code. A task gets 3 attempts in total, counting the original one, retries, and exploration hypotheses, and a change gets 2 review rounds. When the cause is unknown, an **Exploration Loop** tries two approaches side by side and keeps the better one. At a limit, the task is reported `partial` or `failed`.
8. Collects all `result-{agentId}-{taskId}-{runId}-{sessionId}.md` files and compiles a final report.

`/work` is persistent: the session is sent back to work when it tries to stop early, until the run finishes or you say "workflow done". See [Inside Orca](../core-concepts/parallel-execution.md#inside-orca) for what changes when the session runs in Orca.

### Step 3: agent spawn for CLI-Level agent management

The `agent spawn` command is the low-level mechanism that workflows call internally. You can also use it directly:

```bash
oma agent spawn backend "Implement user auth API with JWT" 20260324-143000 -w ./api
```

**All flags** (`oma agent spawn --help`):

| Flag | Description |
|:-----|:-----------|
| `--vendor <vendor>` | CLI vendor override (antigravity/claude/codex/cursor/opencode/qwen/grok/pi). Overrides model resolution for this spawn. |
| `-w, --workspace <path>` | Working directory for the agent. If omitted or `.`, the first usual folder of the role that exists, such as `apps/web`, or else the current directory. |
| `--task-id <id>` | Binds the spawn to a task in the session plan; defaults to the agent ID. |
| `--isolation worktree` | Creates a git worktree for the spawn; the default is no extra isolation. |
| `--read-only` | For a reviewer: the agent changes no file, and its answer is saved as its report. |
| `--resumed-from <run-id>` | Links a retry to its preceding run. |
| `--fallback-vendors <vendors>` | Ordered, comma-separated fallback vendor chain for this spawn. |

**Vendor resolution order** (first match wins):

1. `--vendor` flag on the command line
2. `agents:` override in `oma-config.yaml` for this agent
3. Active `model_preset` agent defaults

See [Per-Agent Models](./per-agent-models.md) for configuration details.

**Default folder:** without `-w`, the agent starts in the first of its usual folders that exists, such as `apps/web` or `frontend` for the frontend agent. Pass `-w` for any other folder.

**Prompt resolution:** The `<prompt>` argument can be either inline text or a file path. If the path resolves to an existing file, its contents are read and used as the prompt. The execution policy, the result contract, and what only that vendor needs are appended automatically.

### Step 4: /review for QA verification

```text
/review
```

The review workflow runs a full QA pipeline:

1. **Identify scope**: Takes the scope from the request (specific files, a feature branch, a PR, or the entire project). With no scope given, it reviews the current uncommitted and branch changes and states that assumption; it asks only when there is nothing to scope from.
2. **Automated security checks**: Runs `npm audit`, `bandit`, or equivalent.
3. **OWASP Top 10 manual review**: Injection, broken auth, sensitive data, access control, misconfig, insecure deserialization, vulnerable components, insufficient logging.
4. **Performance analysis**: N+1 queries, missing indexes, unbounded pagination, memory leaks, unnecessary re-renders, bundle sizes.
5. **Accessibility**: WCAG 2.2 AA, including semantic HTML, ARIA, keyboard nav, color contrast, focus management.
6. **Code quality**: Naming, error handling, test coverage, TypeScript strict mode, unused imports, async/await patterns.
7. **Report**: Findings categorized as CRITICAL / HIGH / MEDIUM / LOW with `file:line`, description, and remediation code.

For large scopes, the workflow delegates to the QA agent subagent. With the `--fix` option, it enters a Fix-Verify Loop: spawn domain agents to fix CRITICAL/HIGH issues, re-review, for at most 2 review rounds.

---

## Session ID strategy

One session ID names a whole run: its decisions, notes, plan, agent runs, and reports. `/work`, `/ultrawork`, and `/oma-mode` take the first that applies:

1. The ID that a caller passed.
2. The ID of the interrupted run that they go on with, after a compaction or in a new session.
3. The `sid` that the OMA hook reports for the workflow of this chat, such as `2026-12-24_24b1HUqEpKUFGmAb`.
4. Without a hook, a new ID in the format `YYYYMMDD-HHmmss`, such as `20260324-143052`.

When another goal already has a plan or notes under the `sid` or the new ID, as after a second `/work` in one chat, the run adds `-2`, then `-3`.

The session ID is used to:

- Name memory files (`session-work-{sessionId}.md`, `task-board-{sessionId}.md`)
- Track agent processes via PID files in the OS temp directory (`$TMPDIR` on macOS, usually `/tmp` on Linux, `%TEMP%` on Windows): `subagent-{session-id}-{agent-id}.pid`
- Correlate log files in the same directory: `subagent-{session-id}-{agent-id}.log`
- Group results in `.agents/results/parallel-{timestamp}/`

The session ID is settled at Step 1 of `/work` and passed to all spawned agents. This ensures all agents, logs, and PID files for a single run can be traced back to one session.

---

## Workspace assignment per domain

Each agent is spawned in an isolated workspace directory to prevent file conflicts. The assignment follows these rules:

### Default folder

Without `-w` (or with `-w .`), the CLI uses the first of these folders that exists:

- **frontend:** `apps/web`, `apps/frontend`, `apps/client`, `packages/web`, `packages/frontend`, `frontend`, `web`, `client`
- **backend:** `apps/api`, `apps/backend`, `apps/server`, `packages/api`, `packages/backend`, `backend`, `api`, `server`
- **mobile:** `apps/mobile`, `apps/app`, `packages/mobile`, `mobile`, `app`

If nothing matches, the agent runs in the current directory (`.`).

### Explicit override

Always available:

```bash
oma agent spawn frontend "Build landing page" session-id -w ./packages/web-app
```

---

## Contract-first rule

API contracts are the synchronization mechanism between agents. The contract-first rule means:

1. **Contracts are defined before implementation begins.** The `/plan` workflow produces API contracts that are saved to `.agents/results/api-contracts/` (or `docs/plans/contracts/` for durable specs).

2. **Every agent receives its relevant contracts as context.** When `/work` starts agents in Step 2, each agent gets "task description, API contracts, relevant context."

3. **Contracts define the interface boundary.** A contract specifies:
   - HTTP method and path
   - Request body schema (with types)
   - Response body schema (with types)
   - Authentication requirements
   - Error response formats

4. **Contract violations are caught before the merge.** Step 4 of `/work` uses the configured code-intelligence provider to verify API contract alignment between agents.

5. **QA review checks contract adherence.** The QA agent's Alignment Review (VERIFY phase in ultrawork) explicitly compares implementation against the plan, including API contracts.

Without contracts, a backend agent might return `{ "user_id": 1 }` while the frontend agent consumes `{ "userId": 1 }`. The contract-first rule prevents this kind of integration bug.

---

## Merge gates: 4 conditions

Before any multi-agent work is considered complete, four conditions must be met:

### 1. Declared checks succeed

Every acceptance criterion has a relevant check, and the checks declared by the plan pass. A build is included only when the task's project gate requires it; the result contract records the actual argv and exit code.

### 2. Tests pass

The tests that the plan names as checks pass: existing ones that the change can break, and new ones for new behavior. `/work` runs no other tests on its own. The QA agent reviews test coverage as part of its Code Quality Review.

### 3. Only planned files modified

Agents must not modify files outside their assigned scope. The verification step checks that only files related to the agent's task have been changed. This prevents agents from making unintended side effects in shared code.

### 4. QA review clear

No CRITICAL or HIGH findings remain from the QA agent's review. MEDIUM and LOW findings can be documented for future sprints, but blockers must be resolved.

In the ultrawork workflow, these translate into explicit **phase gates** (PLAN_GATE, IMPL_GATE, VERIFY_GATE, REFINE_GATE, SHIP_GATE) with checkbox-style criteria that must all pass before proceeding.

---

## Spawn examples

### Single agent spawn

```bash
# Spawn backend agent; the vendor comes from the resolution order above
oma agent spawn backend "Implement /api/users CRUD endpoint per API contract" 20260324-143000

# Spawn frontend agent with Claude, explicit workspace
oma agent spawn frontend "Build user dashboard with React" 20260324-143000 --vendor claude -w ./apps/web

# Spawn from a prompt file
oma agent spawn backend ./prompts/auth-api.md 20260324-143000 -w ./api
```

## Anti-patterns to avoid

### 1. Rubber-stamping the plan

`/work` can create a plan through `/plan` inline when no usable plan file exists. You see the inline plan before any agent starts, and the fan-out in the next step follows it. For large multi-domain work, run `/plan` up front so you have a durable tracker in `docs/plans/work/` and room to refine the decomposition before any agent spawns.

### 2. Overlapping workspaces

Assigning two agents to the same workspace directory. This causes file conflicts where one agent's changes overwrite another's. Always use separate workspace directories.

### 3. Missing API contracts

Spawning backend and frontend agents without defining contracts first. They will make incompatible assumptions about data formats, field names, and error handling.

### 4. Ignoring QA findings

Treating QA review as optional. CRITICAL and HIGH findings represent real bugs that will surface in production. The workflow enforces this by looping until no blockers remain.

### 5. Manual file coordination

Trying to manually merge agent outputs instead of letting the verification and QA pipeline handle integration. The automated pipeline catches issues that manual review misses.

### 6. Over-parallelization

Running tier 2 tasks before tier 1 tasks complete. Priority tiers exist because later-tier tasks often depend on earlier-tier outputs. The workflows enforce tier ordering automatically.

### 7. Skipping verification

Using `agent spawn` directly without recording the result contract afterward. Run the task's pinned checks and finish a structured claim; see [Agent results and resume](./agent-results-and-resume.md). The workflow's verification step then catches failed checks and scope drift before results are reused.

---

## Cross-domain integration validation

After all agents complete their individual tasks, cross-domain integration must be validated:

1. **API contract alignment**: The configured code-intelligence provider verifies that backend implementations match the contracts consumed by frontend and mobile.

2. **Type consistency**: TypeScript types, Python dataclasses, or Dart models shared across domains must use consistent field names and types.

3. **Authentication flow**: If the backend implements JWT auth, the frontend must correctly send tokens in headers, and the mobile app must store and refresh them appropriately.

4. **Error handling**: All consumers of an API must handle the documented error responses. If the backend returns `{ "error": "unauthorized", "code": 401 }`, all clients must handle this format.

5. **Database schema alignment**: If the database agent creates migrations, the backend ORM models must match the schema exactly.

The QA agent's Alignment Review (VERIFY phase in ultrawork, Step 6 in work) performs this cross-domain validation systematically.

---

## When it's done

A multi-agent project is complete when:

- All agents in all priority tiers have completed successfully.
- Every finished task has passed its required checks and `oma verify agent`.
- QA review reports zero CRITICAL and zero HIGH findings.
- Cross-domain API contract alignment is confirmed.
- After work in separate worktrees, the checks of the plan also pass on the merged result.
- The final report is written to memory and presented to the user.

---

## Next steps

- Audit or resume results: [Results and Resume](./agent-results-and-resume.md)
- Something failed: [Troubleshooting](./troubleshooting.md)
- Pin vendors and models per agent: [Per-Agent Models](./per-agent-models.md)
- Terms such as [plan](../getting-started/glossary.md#plan) and [persistent workflow](../getting-started/glossary.md#persistent-workflow): [Glossary](../getting-started/glossary.md)
