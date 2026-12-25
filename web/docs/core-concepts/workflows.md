---
title: Workflows
description: Complete reference for the oh-my-agent workflows, covering slash commands, persistent vs non-persistent modes, multilingual trigger keywords, phases and steps, files read and written, auto-detection mechanics via triggers.json and keyword-detector.ts, informational pattern filtering, and persistent mode state management.
---

# Workflows

Workflows are structured multi-step processes started by slash commands; the persistent modes also start when a plain request names them. They define how agents collaborate on tasks, from single-phase utilities to complex 5-phase quality gates.

Some workflows are [persistent](../getting-started/glossary.md#persistent-workflow): they maintain state and cannot be accidentally interrupted. The table marks them.

## Workflows at a glance

| Workflow | Use it for | Persistent |
|---|---|---|
| [`/oma-mode`](#oma-mode) | Autonomous mode: state a goal and it picks the route, runs it, and continues until the goal is met | Yes |
| [`/work`](#work) | A multi-domain build in one run: loads a plan or has the PM write one, parallel implementation with per-task checks, QA review, fix loop | Yes |
| [`/ultrawork`](#ultrawork) | The 5-phase quality workflow with up to 10 isolated reviews, as many as the change needs | Yes |
| [`/plan`](#plan) | PM task breakdown with dependencies and API contracts | No |
| [`/brainstorm`](#brainstorm) | Design-first ideation before planning | No |
| [`/architecture`](#architecture) | Architecture decisions, reviews, and ADRs | No |
| [`/deepinit`](#deepinit) | Writing AGENTS.md for an existing codebase; other harness documents on request | No |
| [`/review`](#review) | QA review: security, performance, accessibility, code quality | No |
| [`/security`](#security) | Security scans of source, agent skills, and MCP components; finding validation; CI gates | No |
| [`/debug`](#debug) | Bug diagnosis and fix with a regression test | No |
| [`/design`](#design) | Design findings, DESIGN.md, a redesign direction, or design tokens | No |
| [`/scm`](#scm) | Git operations and Conventional Commits | No |
| [`/convert`](#convert) | Converting documents and media between formats | No |
| [`/docs`](#docs) | Documentation drift detection and sync | No |
| [`/recap`](#recap) | Daily or period work recap across AI tools | No |
| [`/stack-set`](#stack-set) | Stack-specific references for a domain skill | No |
| [`/video`](#video) | MP4 generation through the `oma-video` skill | No |
| [`/schedule`](#schedule) | Recurring, time-based agent jobs | No |
| [`/unslop`](#unslop) | Review or revise UI, landing-page, or draft copy | No |
| [`/explain`](#explain) | An interactive HTML explainer for a code change or a topic | No |

The table shows the form that most hosts use. Kimi Code and Pi take `/skill:work`, OpenCode takes `@work`, and ZCode takes `$work`. In Codex, name the workflow in your message: "Run the work workflow". See [Vendor capabilities](../guide/vendor-capabilities.md) for each host.

---

## Choosing a skill or workflow {#choosing-a-skill-or-workflow}

Choose by the coordination and verification the task needs. If you have already selected a workflow, follow it; continue an active workflow unless you explicitly cancel or change it. For a new task without a selected workflow, use this guide:

| Task needs | Choose | Example |
|---|---|---|
| One domain with no agent coordination | [Single skill](/docs/guide/single-skill) | Add an API endpoint and test its validation |
| A goal you want carried to completion without choosing a workflow | `/oma-mode` | Add login to this app and keep going until the checks pass |
| Multiple domains, planned, implemented, and reviewed in one run | `/work` | Coordinate an API change with its web and mobile clients |
| An explicitly requested comprehensive quality process | `/ultrawork` | Run the full planning, implementation, verification, refinement, and release-readiness reviews |

`/work` runs independent tasks in parallel. It loads a usable plan, or has the PM create one through `/plan` when none exists, so you do not need to run `/plan` first. It freezes that plan at the first dispatch, verifies each task separately, reviews the result with QA, and sends CRITICAL and HIGH findings into a fix loop; a task that runs out of attempts is reported as partial or failed. Start with `/oma-mode` when unsure: it selects among these routes for you.

Acceptance criteria and tests belong in single-skill tasks too. `/oma-mode` records them as completion criteria and has an independent judge re-check every criterion after each iteration. It can stop with incomplete or blocked work when its limits apply.

This table is selection advice, not an automatic workflow router. The host agent can recommend a suitable approach; recommending or explaining a workflow does not start it. A slash command explicitly selects one. Where the keyword-detection hook is enabled, matching configured keywords or patterns can also activate one, subject to its informational-query filters. The detector does not classify domain count, inspect plan readiness, or apply the table as a priority algorithm.

Plan review reuses authorization already given for the task. Agents ask only for a material missing decision or an action outside that scope. A release-readiness review does not itself authorize publishing or deployment.

---

## Persistent workflows

Persistent workflows keep running until all tasks are done. They maintain state in `.agents/state/`, and the Stop hook sends the agent back to work when it tries to stop early.

Persistent mode starts only on an **explicit invocation**: the workflow's slash command (`/ultrawork`, or a namespaced form such as `/oma:ultrawork`), or a sentence that calls the workflow by its own name: "oma-mode", "ultrawork"/"ulw", "work mode"/"work workflow" (also "work 모드", "oma 모드", "울트라워크"). A sentence that only mentions the name ("Add a work mode toggle", "Delete the oma-mode state file") starts nothing, and neither does any other sentence.

### /oma-mode

**Description:** Autonomous mode. You state a goal; it selects the route, runs it without asking which workflow to use, and continues until an independent judge passes every completion criterion or a limit is reached.

**Persistent:** Yes. State file: `.agents/state/oma-mode-state-{sessionId}.json`.

**Trigger keywords:**
| Language | Keywords |
|----------|----------|
| Explicit (persistent) | "oma-mode", "oma mode", "oma 모드" |

**Steps:**
1. **Step 1, Read the goal:** Identify the outcome, any explicit choice or limit, and the finish condition, written as completion criteria that each carry a verification a judge can execute (the check you named, otherwise checks derived from the behavior you described). The criteria are fixed before the first route runs.
2. **Step 2, Select the route:** The first matching row wins: a named workflow or skill; a read-only answer for a question; `/debug` for incorrect behavior; `/review` for a review; `/plan` for a plan only; another workflow that owns the outcome; `/ultrawork` only on explicit request; **Open-ended** (`open-ended-protocol.md`) for a large, high-uncertainty, or cross-cutting change whose unknowns prevent a reliable upfront plan (riskiest unknowns first, verification harness first, atomic landable units); `/work` for a change the request wants a team or a parallel run for, or one a single agent cannot finish: too large for its context, or in need of separate owners who work in parallel; one owner for any other change: the specialist subagent whose role has every owning skill, otherwise `engineer`, and this session for a change the request states completely or when no subagent can be dispatched. When `/work` is unavailable the change goes to the owning skill too.
3. **Step 3, State and record:** Print one `Route:` line and record the selection as a routing decision. It does not wait for confirmation.
4. **Step 4, Run:** Follow the selected workflow, open-ended sequence, or skill unchanged. Re-route with a new `Route:` line when the work proves to belong to a different row. Each step or unit of the route is copied into the task list by name and marked done, or skipped with the reason.
5. **Step 5, Judge and continue:** A separately dispatched judge with fresh context executes every criterion's verification and records PASS, FAIL, REGRESSED, or BLOCKED. All PASS ends the run; a FAIL or REGRESSED criterion starts the next iteration on the remaining work only. The run stops after 5 iterations (`oma verify judge` fails a later one), or when a route reaches its own attempt budget, cost cap, or deadline; the mode never starts another route to get past that limit. After each judgment `oma verify judge` checks the artifacts: the report must be bound to a finished `judge` run receipt whose evidence still matches the workspace, or the inline fallback must be on record. An iteration that fails the check is not judged.
6. **Step 6, Report:** Routes taken, changes, each criterion's final state with the judge's evidence, and what remains, edited against `anti-ai-prose.md` for direct, filler-free prose. The report carries each warning from a final `oma verify judge` run, including the one for a judge that shares its vendor and model with the implementer. The mode then ends persistent mode so the session can stop.

**When to use:** When you want to hand over a goal instead of choosing a workflow. On hosts with a native `/goal` loop (such as Claude Code and Codex CLI), you can drive outer retries with `/goal` by setting the stop condition to the `/oma-mode` judge report passing every criterion. Publishing, deployment, destructive actions, spending beyond a stated budget, and builds still need your authorization.

---

### /work

**Description:** The team workflow for multi-domain work. It loads a usable plan or has the PM create one, dispatches specialists by priority tier, verifies each task, runs QA review, and iterates on the findings.

**Persistent:** Yes. State file: `.agents/state/work-state-{sessionId}.json`.

**Trigger keywords:**
| Language | Keywords |
|----------|----------|
| Explicit (persistent) | "work mode", "work workflow", "work 모드", "work 워크플로우" |

Bare "work" is not a trigger — it is ordinary vocabulary ("Does this work on Windows?"). "step by step" and its translations do not start this workflow either.

**Steps:**
1. **Step 0, Does this need a team?** When one agent can finish the change and you did not ask for a team, the owning skill or role does it. No session, plan, or notes are created.
2. **Step 1, Plan:** Settle the one [session ID](../guide/multi-agent-project.md#session-id-strategy) of the run: the caller's, that of an interrupted run, the hook's `sid`, or a new one. Take `.agents/results/plan-{sessionId}.json`, and another plan only when you named it or its goal is the goal of this request. Otherwise create one through `/plan`. Every task needs an agent, a priority tier, its dependencies, and acceptance criteria. The plan is shown; only missing decisions or rights are asked for.
3. **Step 2, Start:** Choose the skill references of each task, record the tasks in `task-board-{sessionId}.md` or as Orca Tasks, and start every task whose dependencies are done: as an Orca worker inside Orca, as a native subagent when this session can start one for the role's CLI, otherwise with `oma agent spawn`.
4. **Step 3, Wait:** Wait for the message that an agent is finished. Only where the host sends none, ask `oma agent status` at growing intervals.
5. **Step 4, Check:** For each finished task: its receipt with the required checks of the plan, `oma verify agent` for scope, secrets, and role checks, and the API contracts it shares.
6. **Step 5, Merge:** `oma run merge` merges the work from separate worktrees in the order of the dependencies and checks it once as a whole. Because this writes commits into your branch, you are asked once, before the first worktree. The next tier starts from that commit.
7. **Step 6, Review:** One QA agent reviews the merged result for security (OWASP), performance, accessibility, and code quality. `WARNING` means only MEDIUM findings and passes; the findings go into the report.
8. **Step 7, Repair:** Record a decision for each CRITICAL and HIGH finding and send the fix to the owner of the code. A task gets 3 attempts in total (or `max_attempts`), and a change gets 2 review rounds. `session.quota_cap` counts `oma agent spawn` runs only, not Orca workers.
9. **Step 8, Report:** Update the tracker in `docs/plans/work/`, optionally verify the docs (`docs.auto_verify`), and list what is done, partial, and failed.

```mermaid
flowchart TD
  T{"Step 0: can one agent finish it?"} -->|yes| SOLO(["Owning skill or role; no session, plan, or notes"])
  T -->|no| P["Step 1: take the plan of this request, or create it with /plan"]
  P --> D["Step 2: start every task whose dependencies are done; Orca worker, native subagent, or oma agent spawn --task-id"]
  D --> W["Step 3: wait for the message of each agent"]
  W --> C{"Step 4: receipt, oma verify agent, API contracts"}
  C -->|pass| M["Step 5: merge the worktrees of the tier, check once"]
  M -->|"tasks left"| D
  M -->|"no task left"| Q{"Step 6: one QA review of the merged result"}
  Q -->|"PASS or WARNING"| R(["Step 8: update the tracker, final report"])
  Q -->|"FAIL: CRITICAL or HIGH"| L{"Step 7: attempt and review round left?"}
  C -->|fail| L
  L -->|"yes: fix the cause, or try two hypotheses"| D
  L -->|no| STOP(["keep the results; report partial or failed"])
```

**Inside Orca:** when the session runs in [Orca](https://github.com/stablyai/orca) (the environment has `ORCA_CLI_COMMAND` or `ORCA_TERMINAL_HANDLE`), every agent is an Orca worker started with `orca orchestration worker-start --agent <vendor>`, on any vendor Orca has installed. Each worker records its own `oma agent begin`/`verify`/`finish` receipt, and QA workers are read-only by instruction. See [Parallel execution](./parallel-execution.md#inside-orca).

**Files read:** `.agents/results/plan-{sessionId}.json`, `.agents/oma-config.yaml`, run-scoped progress/result files, and structured run receipts.
**Files written:** run-scoped session/task-board state in the configured memory store, structured receipts and claims, and the final report.

**When to use:** Features spanning multiple domains, or running a plan `/plan` already wrote: it plans when needed, builds in parallel, verifies each task, and reviews the result in one run.

---

### /ultrawork

**Description:** The quality-focused workflow: `/work` plus up to ten isolated reviews, as many as the change needs. It has 5 phases. Every phase has a gate that must pass before the next one starts.

**Persistent:** Yes. State file: `.agents/state/ultrawork-state-{sessionId}.json`.

**Trigger keywords:**
| Language | Keywords |
|----------|----------|
| Explicit (persistent) | "ultrawork", "ulw", "울트라워크" |

**Phases and reviews:**

| Phase | Reviews | Due when |
|---|---|---|
| **PLAN** | Completeness, simplicity | The plan has more than one task for the work |
| **IMPL** | None; the implementation agents work in parallel | – |
| **VERIFY** | Alignment, safety (OWASP), regression | Always |
| **REFINE** | Reuse, consistency, quality (lint, types, coverage); then the Refactor Agent cleans up | More than 50 lines changed |
| **SHIP** | User flow | The change touches screens, routes, or texts that a user sees |
| **SHIP** | Release | The change touches migrations, secrets, or the deployment |

One reviewer subagent of its own, with fresh context, does the reviews of one row ([Cross-Context Review](../getting-started/glossary.md#cross-context-review-ccr)). `.agents/results/reviews-{sessionId}.json` says for each row whether it is due, and why. The PM Agent does not review its own plan inline. The reviewers run no checks themselves. Before each phase, the session runs once what they need (tests and audit, later lint, type check, and coverage) and hands them the output. Before SHIP_GATE, `oma verify reviews` checks that each due review has a finished run of its own.

**Gate definitions:**
- **PLAN_GATE:** Plan documented, assumptions listed, alternatives considered, over-engineering ruled out, scope authorized.
- **IMPL_GATE:** Applicable non-emitting checks and tests pass, only planned files modified, baseline evidence recorded for actual experiments. Build checks run only when explicitly requested.
- **VERIFY_GATE:** Implementation matches requirements, zero CRITICAL, zero HIGH, no regressions, applicable project measurement targets met.
- **REFINE_GATE:** Project maintainability rules followed, integration opportunities captured, side effects verified, code cleaned, no unresolved regression.
- **SHIP_GATE:** Quality checks pass, UX verified, related issues resolved, deployment checklist complete, applicable project measurement targets met with current evidence. Reuse existing authorization; publishing or deployment requires authorization for that action.

**Gate failure behavior:**
- Return to the relevant step and fix the cause: one retry with the findings when the cause is known, or two different hypotheses side by side when it is not.
- Limits: after a PLAN failure, the plan can change only before the first task dispatch (it is immutable afterward). In every phase, a task gets 3 attempts in total (or `max_attempts`), and a change gets 2 review rounds. `session.quota_cap` counts `oma agent spawn` runs only. At a limit the workflow stops, keeps the results, and reports `partial` with the checks that still fail.

```mermaid
flowchart TD
  S1["Write the plan JSON, cleanup included"] --> PR["plan review, when due: completeness, simplicity"]
  PR --> PG{"PLAN_GATE"}
  PG -->|"fail, before first dispatch"| S1
  PG -->|pass| S4["Implementation agents in parallel, then decide which reviews are due"]
  S4 --> IG{"IMPL_GATE"}
  IG -->|"fail: only the failed tasks"| S4
  IG -->|pass| VR["verify review, always: alignment, safety, regression"]
  VR --> VG{"VERIFY_GATE"}
  VG -->|"fail: root-cause fix"| S4
  VG -->|pass| RF["refine review, when due: reuse, consistency, quality; then the Refactor Agent"]
  RF --> RG{"REFINE_GATE"}
  RG -->|"fail: re-spawn Refactor Agent"| RF
  RG -->|"pass, or not due"| SR["flow and release reviews, when due"]
  SR --> SG{"SHIP_GATE"}
  SG -->|"fail: back to the phase of the fault"| S4
  SG -->|pass| DONE(["Final results; optional oma docs verify"])
  PG & IG & VG & RG & SG -->|"attempts or review rounds used up"| STOP(["Stop: keep the results, report partial"])
```

**Conditional enhancements:** Defined metric comparisons, experiment decisions and evidence, budgeted hypothesis exploration, and lessons supported by reusable causes.

**When to use:** A full review process before you decide whether the result is ready for release. The workflow records checks and findings; it does not make a production-readiness decision for you.

---

## Non-persistent workflows

### /plan

**Description:** PM-driven task breakdown. Analyzes requirements, selects tech stack, decomposes into prioritized tasks with dependencies, defines API contracts.

**Trigger keywords:** None. Start it with `/plan`. The keyword hook does not open this workflow from a sentence.

**Steps:** Gather requirements -> Analyze technical feasibility (MCP code analysis) -> Assess complexity (Simple/Medium/Complex) -> Define API contracts (if cross-boundary) -> Decompose into tasks -> Show the plan -> Save plan artifacts (machine-readable JSON + human-readable markdown tracker for Medium/Complex).

**Output:** `.agents/results/plan-{sessionId}.json` and (Medium/Complex) `docs/plans/work/{NNN}-{name}.md` with task table, decision log, progress notes. Lifecycle is tracked via the `Status` field in the markdown header (`Active` -> `Completed`); plans are not moved between folders. Approaches selected via `/brainstorm` are saved to `docs/decisions/{NNN}-{name}.md`.

**Execution:** Inline (no subagent spawning). Consumed by `/work`, which updates the tracker once, at the end of a run.

---

### /brainstorm

**Description:** Design-first ideation. Explores intent, clarifies constraints, proposes approaches, produces an approved design document before planning.

**Trigger keywords:** None. Start it with `/brainstorm`. The keyword hook does not open this workflow from a sentence.

**Steps:** Explore project context (MCP analysis) -> Ask clarifying questions (one at a time) -> Propose 2-3 approaches with trade-offs -> Present design section by section (with user approval each step) -> Blind review round -> Save the selected approach to `docs/decisions/{NNN}-{name}.md` and update `docs/decisions/index.md` -> Transition: suggest `/plan`.

**Rules:** No implementation or planning before design approval. No code output. YAGNI.

---

### /architecture

**Description:** Software architecture workflow that diagnoses architecture problems, selects the right analysis method (diagnostic routing / design-twice / ATAM / CBAM / ADR), compares options, synthesizes stakeholder input, and produces a recommendation, review, or ADR.

**Trigger keywords:** None. Start it with `/architecture`. The keyword hook does not open this workflow from a sentence.

**Steps:** Frame the decision (new architecture / review / tradeoff analysis / investment prioritization / ADR authoring) -> Select methodology via diagnostic routing -> Analyze current architecture via `oma-code` (`code_symbols`, `code_definition`, `code_references`) -> Synthesize stakeholder input (only when cross-cutting enough to justify the cost) -> Produce recommendation with explicit assumptions, tradeoffs, risks, validation steps -> Hand off to `/plan` when implementation is required.

**Rules:** Do NOT write implementation code or task plans in this workflow. Hand off to `/plan` after the architecture decision. Use MCP tools throughout; do not substitute with raw file reads or grep.

**When to use:** System architecture choices, module/service/ownership boundary decisions, refactor prioritization, ADR authoring, investigating architectural pain (change amplification, hidden dependencies, awkward APIs).

---

### /deepinit

**Description:** Writes the AGENTS.md an existing codebase needs: commands, decisions with their reasons and what is forbidden. Other documents, such as ARCHITECTURE.md and a `docs/` knowledge base, are written when you ask.

**Trigger keywords:** None. Start it with `/deepinit`. The keyword hook does not open this workflow from a sentence.

**Steps:** Preparation -> Find what the code does not say (commands, decisions and their reasons, forbidden patterns, differences from framework defaults) -> Write AGENTS.md (under 100 lines) -> Write the other documents you ask for (ARCHITECTURE.md, boundary AGENTS.md, `docs/`) -> Check and report (no dead links, line limits).

**Output:** AGENTS.md. On request: ARCHITECTURE.md, AGENTS.md files for monorepo packages, and documents under `docs/` such as decisions, plans and CODE-REVIEW.md.

---

### /review

**Description:** Full QA review pipeline. Security audit (OWASP Top 10), performance analysis, accessibility check (WCAG 2.2 AA), and code quality review.

**Trigger keywords:** None. Start it with `/review`. The keyword hook does not open this workflow from a sentence.

**Steps:** Identify review scope -> Automated security checks (`npm audit`, `bandit`, or the stack's equivalent) -> Manual security review (OWASP Top 10) -> Performance analysis -> Accessibility review (WCAG 2.2 AA) -> Code quality review -> Write the QA report to `.agents/results/result-review-{sessionId}.md`.

**Scope:** The scope comes from the request: specific files, a feature branch, a PR, or the entire project. A PR or branch is diffed against its base branch. With no scope given, the workflow reviews the current uncommitted and branch changes and states that assumption; it asks only when there is nothing to scope from.

**Optional fix-verify loop** (with `--fix`): After QA report, spawn domain agents to fix CRITICAL/HIGH issues, re-run QA, for at most 2 review rounds.

**Delegation:** For large scopes, delegates the review to a spawned QA agent subagent.

---

### /security

**Description:** Run the `oma-security` skill for source code, agent skills, or MCP components. The workflow selects the relevant engine, records its coverage and evidence, validates findings, and applies a configured CI gate. A penetration test of a scoped web test deployment runs only on an explicit ARTEX request, against an ARTEX platform that you supply and that has been reviewed.

**Entry point:** `/security`. The keyword hook does not open this workflow from a sentence. Inside the workflow, the target and intent select how it is checked. A repository scan selects source only; skill, MCP, and runtime scans are not added by implication.

**Targets and engines:**

| Target | Engine |
|--------|--------|
| Source code | The agent reads the code by default; Cloudflare `security-audit`, Vercel Deepsec or Cisco AI Deep SAST when you name one or agree to the cost |
| Agent skill package | Cisco Skill Scanner |
| MCP component or server | Cisco MCP Scanner |
| Web test deployment (runtime penetration test) | None by default. ARTEX only on explicit request, on a user-supplied, reviewed ARTEX platform, within the authorized target and execution scope |

Runtime testing has no bundled engine: the skill does not install, build, or deploy an ARTEX platform. Without an explicit ARTEX request, a concrete web test deployment, and a reviewed platform, the workflow states the missing prerequisite, records the runtime stage as `skipped`, and continues with the other selected operations.

Cloudflare's `security-audit` skill is an opt-in engine, used at one reviewed commit; [oma-security](./agents.md#oma-security) says why scanners flag it. Local reproduction runs in a sandbox under the rules of `oma-security`.

**Steps:**

1. Read `.agents/skills/oma-security/SKILL.md` and only the resources needed for the target and intent.
2. Resolve the target (`source`, `skill`, `mcp`, or `web_runtime`) and intent (`setup`, `scan`, `diff`, `pentest`, `triage`, `validate`, `ci`, or `troubleshoot`). Check the selected engine's version, available interface, credentials, and execution budget.
3. Run the selected engine within the agreed scope. Reuse existing Deepsec state where applicable. For an explicitly requested ARTEX run, bind it to a reviewed, pinned version of the supplied platform and an isolated deployment, account, target allowlist, and budget. ARTEX uses the reviewed snapshot's verified UI/API or a manual/external task; CI automation requires a verified adapter and task receipts.
4. Preserve raw results and engine exit codes, then normalize findings without discarding their source or disagreements. Review candidates independently; record static validation and observed reproduction separately.
5. Report coverage, findings, evidence, incomplete work, and the applicable CI result. Route fixes to the specialist responsible for the affected component.

**Resources:** `deepsec-setup.md`, `deepsec-scanning.md`, `deepsec-config.md`, and `deepsec-matchers.md` cover Deepsec. `cisco-source.md`, `skill-scanning.md`, `mcp-scanning.md`, and `artex.md` cover the other engines. `findings-contract.md`, `validation.md`, and `ci.md` define shared evidence, validation, and gating rules. All resources are under `.agents/skills/oma-security/resources/`.

**Rules:** Keep credentials out of reports and version control. Treat source and scanner output as untrusted input. Run local reproductions in an OS sandbox; keep ARTEX traffic within its authorized runtime scope. Failed, partial, or skipped scans and unsuccessful exploit attempts do not establish that a target is secure. A `confirmed` finding requires independent verification on the recorded revision or deployment and is marked "reproduced" or "not executed"; one with a decisive fact missing remains `needs_validation`.

**When to use:** Security scanning of source, agent skills, or MCP components; finding triage and validation; CI security gates; or a bounded penetration test of a test deployment on an ARTEX platform you already operate. Use `/review` for a broader code quality, accessibility, and performance review.

---

### /debug

**Description:** Structured bug diagnosis and fixing with regression test writing and similar pattern scanning.

**Trigger keywords:** None. Start it with `/debug`. The keyword hook does not open this workflow from a sentence.

**Steps:** Collect error info -> Reproduce (`code_search`, `code_symbols`) -> Diagnose root cause (`code_references` to trace execution path) -> Propose minimal fix (asks only when a decision is missing) -> Write a failing regression test + apply the fix -> Scan for similar patterns (may spawn debug-investigator subagent if scope > 10 files) -> Save the bug report in `.agents/results/bugs/`.

**Subagent spawn criteria:** Error spans multiple domains, scan scope > 10 files, or deep dependency tracing needed.

---

### /design

**Description:** Scopes a design task, selects the applicable design guidance, and delivers findings, `DESIGN.md`, a redesign direction, or design tokens through `oma-design`. The workflow writes no implementation code; implementation is handed to `oma-frontend` or `oma-mobile`. Executes inline (no subagent spawning).

**Trigger keywords:** None. Start it with `/design`. The keyword hook does not open this workflow from a sentence.

**Steps:**

1. **Load the skill:** Read `.agents/skills/oma-design/SKILL.md` and `resources/execution-protocol.md`. The skill owns supplier selection, the project design contract, and delivery evidence; the workflow sequences its operations and adds no visual rules of its own.
2. **Establish scope and context:** Classify the requested result: findings (an audit), a design-system document, a redesign direction, or tokens. Read the request, the existing `DESIGN.md`, `.design-context.md` when present, brand material, supported languages, and the affected UI. For an existing site or application, load `redesign-protocol.md` and establish Preserve or Overhaul before proposing changes. The workflow asks only about a choice that materially changes the result and that the request, the artifacts, and the codebase do not answer. `.design-context.md` is created or updated only when a substantive discovery pass informed the decision.
3. **Select guidance and gather references:** Select one supplier for the operation through `external-design-skills.md` (Interface Design, Taste, or Impeccable). A documentation-only or token-contract task stays local. Optional inputs load only when the task calls for them: a requested vendor seed (`getdesign-fetcher.md`), a requested Stitch operation (`stitch-integration.md`), imagery and placeholders (`asset-strategy.md`), or a surface built around a data table or grid (`data-grid.md`). An unavailable integration is reported as an evidence limit, not replaced silently.
4. **Decide the direction:** Apply the selected guidance to the project evidence. Alternative directions are presented only when an unresolved choice materially affects the result; an existing direction and authorization are sufficient when they answer it.
5. **Produce the artifact:** A design system creates or updates `DESIGN.md` per `design-md-spec.md`: design tokens in the front matter (Google's DESIGN.md format), then its sections and the Agent Prompt Guide. Tokens follow `design-tokens.md` and map semantic roles onto the project's existing token system and theme format. An audit returns findings with the inspected location, evidence, effect, and recommendation, and edits nothing.
6. **Verify and hand off:** Run the applicable checks in `checklist.md` and name what was inspected. Report the delivered artifacts, the selected route and its provenance, the verification results, and the remaining limits, then hand implementation to `oma-frontend` (web) or `oma-mobile` (native).

**Constraints:** Every direction stays within the project's brand, CJK font coverage where those languages are supported, the existing implementation stack, responsive behaviour from the smallest supported viewport, and WCAG AA unless the project sets a stricter target. Checks that need a rendered implementation are specified but stay unrun for document-only work.

---

### /scm

**Description:** Generates Conventional Commits with automatic feature-based splitting.

**Trigger keywords:** None (excluded from auto-detection).

**Steps:** Analyze changes (git status, git diff) -> Separate features (if > 5 files spanning different scope/type) -> Determine type (feat/fix/refactor/docs/test/chore/style/perf) -> Determine scope (changed module) -> Write description (imperative, < 72 chars) -> Execute commit immediately (no confirmation prompt).

**Rules:** Never `git add -A`. Never commit secrets. Use a HEREDOC for multi-line messages. Add a co-author trailer only when effective `scm.co_author` configuration enables it and supplies both values.

---

### /convert

**Description:** Convert a file from one format to another, routed by media category. **Documents** (PDF via `opendataloader-pdf`/`oma-pdf`; HWP/HWPX/HWPML/DOCX/XLSX/PPTX via `kordoc`/`oma-hwp`) extract to Markdown. **Image**, **video**, and **audio** files transcode to a target format via `ffmpeg` (already provisioned for `oma-video`).

**Trigger keywords:** None (invoked explicitly with an input file path).

**Steps:** Validate input & route by category (document `.pdf`/`.hwp*`/`.docx`/`.xlsx`/`.pptx`; image `.jpg`/`.png`/`.webp`/…; video `.mp4`/`.mov`/…; audio `.mp3`/`.wav`/…) -> Resolve target format (document default = Markdown; media = explicit `--to`) -> Convert (PDF: `uvx opendataloader-pdf`, scanned PDFs use kordoc or hybrid OCR; HWP/Office: `bunx kordoc@latest --table-format gfm`; media: `ffmpeg`) -> Verify (read Markdown / `ffprobe` media) -> Report source→target format and any quality/codec choices.

**Rules:** Route by category — never run a document converter on a media file or vice versa. Default output location is the same directory as the input file. Report quality/codec choices for media (transcode is not lossless). Never skip steps. Response language follows `.agents/oma-config.yaml`.

**When to use:** Converting PDF, HWP-family, or Office documents to Markdown for LLM/RAG ingestion, or transcoding images (jpg→webp/png), video (mov→mp4, mp4→gif), and audio (wav→mp3) between formats.

---

### /docs

**Description:** Documentation drift detection and sync via `oma-docs`. Verify mode finds broken refs across all repo markdown (default glob `**/*.{md,mdx}`); sync mode proposes per-doc patches for docs affected by a git diff. The `i18n` mode lists stale or missing translations, and the `lint` mode checks the style of translated docs. Executes inline (no subagent spawning); all vendors invoke `oma docs` directly.

**Trigger keywords:** None. Start it with `/docs`. The keyword hook does not open this workflow from a sentence.

**Steps:** Detect mode (`verify` default; `sync` when the prompt mentions sync or supplies a git diff range; `i18n` for stale or missing translations; `lint` for the style of translated docs) -> Preflight (`command -v oma`; for sync confirm a usable diff, fall back to `HEAD~1..HEAD`) -> Verify: `oma docs verify --json` (exit `0` clean, `1` broken refs), Sync: `oma docs sync --json` against the range, i18n: `oma docs i18n --json`, or lint: `oma docs lint --json` -> Synthesize findings under the host-LLM contract (verify: group by CRITICAL/HIGH/MEDIUM/LOW with concrete fixes; sync: draft minimal unified-diff patches) -> Settle every sync patch first: a request to update the docs covers the patches in its scope; for all others and for open choices, ask (`[y] apply [n] skip [d] show diff [s] show full proposal`) -> Record one decision for the whole run, apply the patches, and regenerate the index once via `oma docs verify --json` -> Report mode, counts by kind, and pointers to `docs/generated/doc-refs.json` / `url-drift.json`.

**Rules:** Apply a sync patch only when the request covers it or the user approves it. The `i18n` and `lint` modes only report: translations are corrected through `oma-translation`, and only when the edits are authorized. Never modify `.agents/` (SSOT). If `oma docs` is missing, print an install hint and exit — do not fall back to manual greps.

**Files read:** target markdown (`**/*.{md,mdx}` or requested glob), `git diff` for sync `changedFiles`.
**Files written:** `docs/generated/doc-refs.json` (always regenerated by verify), `docs/generated/url-drift.json` (when URL check runs), approved doc patches (on sync).

**When to use:** Checking whether docs still match the codebase (broken file paths, CLI commands, config keys, env vars), or proposing doc patches after a code change.

---

### /recap

**Description:** Daily or period work recap via `oma-recap`. Resolves a date or window from natural language, invokes `oma recap --json` across multiple AI tool histories (Grok, Claude, Codex, Qwen, Cursor, Antigravity), delegates theme analysis and Markdown formatting to the skill, and reports a TL;DR plus the saved path. Executes inline (no subagent spawning); all vendors invoke `oma recap` directly.

**Trigger keywords:** None. Start it with `/recap`. The keyword hook does not open this workflow from a sentence.

**Steps:** Detect mode and resolve window (`daily` default with today; `period` for a calendar period such as "this week" or a rolling one such as "지난 7일") -> Extract a `--tool` filter only when the user explicitly names tools (`grok, claude, codex, qwen, cursor, antigravity`) -> Run `oma recap --json` (daily: `--date YYYY-MM-DD`; calendar period or date range: `--since` / `--until`; rolling period: `--window 7d` / `30d`) -> Synthesize and save under the skill contract (15-minute theme threshold, daily vs multi-day template) -> Report a 3-bullet TL;DR and the save path.

**Rules:** Never modify `.agents/` (SSOT). Never auto-translate technical terms (project names, tool names, CLI flags) in the saved recap. Do not fabricate a recap when no source is available.

**Files read:** AI tool conversation histories (via `oma recap`).
**Files written:** `.agents/results/recap/{date}.md` or `.agents/results/recap/{start}~{end}.md`.

**When to use:** Summarizing what you worked on across AI tools for a day or a period (week/month), optionally filtered to specific tools.

---

### /stack-set

**Description:** Auto-detect project tech stack and generate language-specific references for the resolved domain skill. Backend manifests route to `oma-backend`; mobile stacks (Swift/iOS via `Package.swift`/`.xcodeproj`, Kotlin/Android via `settings.gradle.kts`, Flutter via `pubspec.yaml`, React Native via `package.json` + react-native) route to `oma-mobile`; frontend manifests (Angular, Next.js, React, Vue, Svelte) route to `oma-frontend`. When more than one domain is detected and the request does not name one, the workflow asks which to configure.

**Trigger keywords:** None (excluded from auto-detection).

<!-- oma-docs:ignore-start -->
**Steps:** Detect (`oma stack detect --json` reads the manifests of every folder) -> Present (show each part and ask only about what is unsure) -> Generate (`stack/stack.yaml`, `stack/tech-stack.md`, `stack/snippets.md` with 8 mandatory patterns, and for backend `stack/api-template.*`; a mobile stack keeps its API service or repository snippet in `stack/snippets.md`) -> Verify.
<!-- oma-docs:ignore-end -->

**Output:** Files in the resolved domain skill's `stack/` directory (e.g. `.agents/skills/oma-backend/stack/` or `.agents/skills/oma-mobile/stack/`). Does not modify SKILL.md or `resources/`.

---

### /video

**Description:** Drive the `oma-video` skill end-to-end: brief → script → narration → visuals → captions → render-spec → managed HyperFrames (or MoneyPrinterTurbo) compositor. The workflow creates a reproducible run directory and emits a real `.mp4` only after the compositor and ffprobe checks pass. Provider configuration is key-optional for supported asset fallbacks; a compositor or toolchain failure remains a failed run. Executes inline (no subagent spawning).

**Trigger keywords:** None. Start it with `/video`. The keyword hook does not open this workflow from a sentence.

**Steps:**
1. **Resolve the brief and mode:** Pick `shorts` (9:16), `explainer` (16:9), or `demo` (a human screen recording supplied with `--capture`); apply mode defaults, overridable by flags.
2. **Compose the script:** The agent writes the scenes and the narration and passes them with `--script <path>`. Without that file, the CLI builds a deterministic outline from the brief. It calls no LLM.
3. **Synthesize assets:** Narration via `oma-voice`, visuals via `oma-image` by default, key-free caption alignment, and for `demo` the ingested human recording. An `oma-slide` frame is used only for a scene whose `visual.ref` names an existing deck directory; stock (Pexels) visuals are reached with `--visual stock` when the key is set. `--source web --url` adds URL context only; the CLI does not open or record a browser. Each provider degrades to a deterministic fallback.
4. **Build the render-spec:** Write `render-spec.json` (the determinism boundary) plus assets into the run directory.
5. **Render:** Spawn the managed HyperFrames project (or MoneyPrinterTurbo) as a subprocess. A normal compositor or toolchain failure fails the run; the deterministic placeholder is available only through the explicit mock/test path (`OMA_VIDEO_MOCK=1`). A `demo` run needs `--polish` to pass the capture through the `Demo` composition, where personal information is masked; without it the output MP4 is the raw, unmasked capture.

**Output:** A run directory at `.agents/results/videos/{timestamp}-{shortid}-{mode}/` with `script.json`, `render-spec.json`, `timing.json`, `captions.{srt,vtt}`, `audio/`, `visuals/`, `{composition}.mp4`, and `manifest.json`. See the [Video Generation guide](../guide/video-generation.md).

---

### /schedule

**Description:** Register and manage time-based agent jobs via the `oma schedule <action>` commands. Jobs live in a global registry (`~/.oma/schedule/`) and fire through the OS-native scheduler (launchd on macOS, systemd user timers on Linux, schtasks on Windows, crontab as POSIX fallback), each run re-entering the harness via `oma agent spawn`.

**Trigger keywords:** None (slash-invoked workflow for `oma schedule <action>` time-based jobs).

**Steps:** Resolve intent (add / list / remove / sync) -> Parse the schedule (explicit `--cron`, or natural language via `--every`) -> Register with `oma schedule create` (named-only env capture, files 0600) -> Verify with `oma schedule list` (manifest × OS drift, grouped by project) -> Report the job id and next fire time.

**When to use:** Recurring agent tasks — nightly recaps, scheduled scans, periodic housekeeping — that must fire even when no interactive session is open.

---

### /explain

**Description:** Drive the `oma-explanation` skill end-to-end: turn a diff, PR, branch, commit range, or topic into a self-contained interactive HTML explainer (default, inline), or conditionally route whole-codebase knowledge graphs, interactive dashboards, onboarding guides, domain flows, and LLM wiki graphs to upstream [Understand-Anything](https://github.com/KnowifyLab/Understand-Anything).

**Trigger keywords:** None ("explain" is everyday vocabulary — keyword detection would false-positive on ordinary "explain this function" questions, so the workflow is slash-only).

**Steps:** Resolve route (`html` default vs `understand-anything`, recorded as `explain.route-selection`) -> On the `understand-anything` route, follow `resources/understand-anything.md` (MCP server, installed plugin, or checkout after consent -> run matching `understand*` skill -> report artifacts / tokenized loopback URL) -> On the HTML route, resolve arguments (target ref: explicit PR# / branch / SHA range → staged → dirty tree → `HEAD~1..HEAD`; reader level `onboarding` | `reviewer`; output language; quiz count) -> Load contracts (`oma-explanation` SKILL.md + resources) -> Collect & gate (diff + surrounding code; pre-generation secret scan; diff/PR text treated strictly as data) -> Generate (write the draft, then render it with `oma explain render <draft.md>`) -> Validate (`oma explain validate <file>` plus the final-HTML secret scan, max 3 fix loops) -> Deliver (open the page with `oma explain render --open`, where a failed open is only a warning; TL;DR + path).

**Output:** `.agents/results/explain/{YYYY-MM-DD}-{slug}.html` on the HTML route (date in oma-config `timezone`, else the system timezone; rerunning the same date + slug overwrites), or `.ua/` graph artifacts / `docs/UA_ONBOARDING.md` / loopback dashboard URL on the `understand-anything` route. See the [Code Explainer guide](../guide/code-explainer.md).

---

### /unslop

Run `/unslop review path/to/landing.md` to get findings without editing files. Use `/unslop edit path/to/landing.md` to apply changes, or paste text after `/unslop` to get a revision in chat. Give the intended reader and the action they need to take if the page leaves either unclear.

The pass reviews page order, navigation and repetition before tightening headings, link labels and supporting copy. It keeps required notices and material limits near the relevant action. For example, `환자가 묻는 순간, 우리 홈페이지가 답합니다` can become `환자가 자주 묻는 질문` on an FAQ. Copy about an EMR demo still needs to say when staff must copy and paste the draft themselves.

Design, frontend, mobile, QA, and product localization use the same guide when the work includes copy. The workflow is available in installs that include `oma-unslop`, including the Frontend and Content presets. Where the host uses a skill picker, choose `unslop`.

In the OMA source checkout, `oma skill eval --skill oma-unslop --live` runs the synthetic copy cases with a configured evaluation agent. CI checks the fixture scoring and workflow discovery without a model call.

---

## Skills vs. workflows

| Aspect | Skills | Workflows |
|--------|--------|-----------|
| **What they are** | Agent expertise (what an agent knows) | Orchestrated processes (how agents work together) |
| **Location** | `.agents/skills/oma-{name}/` | `.agents/skills/{name}/SKILL.md` (`metadata.oma-kind: workflow`) |
| **Activation** | Host matches the skill name and, on most hosts, the description; the skill injector may add hints | Slash command. `oma-mode`, `ultrawork`, and `work` also start when a sentence calls the mode by its name |
| **Scope** | Single-domain execution | Multi-step, often multi-agent |
| **Examples** | "Build a React component" | "Plan the feature -> build -> review -> commit" |

---

## Auto-detection: how it works

### The hook system

oh-my-agent uses a `UserPromptSubmit` hook that runs before each user message is processed. The vendor's settings register a single `<hookDir>/oma-hook.sh --vendor <v> --event <e>` entry that routes into `oma hook run`, where the handler chain runs in-process. The chain consists of:

1. **`triggers.json`** (`.agents/hooks/core/triggers.json`, inlined into the `oma` binary): The `workflows` table keyword-routes only `oma-mode`, `ultrawork`, and `work`, and only by each mode's explicit name. Skill keyword hints live in the same file.

2. **`keyword-detector.ts`** (`.agents/hooks/core/keyword-detector.ts`): TypeScript logic that scans the user's input for those names and injects workflow activation context. `workflow-call.ts` beside it tells a call of a mode from a mention of its name.

3. **`persistent-mode.ts`** (`.agents/hooks/core/persistent-mode.ts`): Runs on `Stop` and enforces persistent workflow execution: while a state file is active, it sends the agent back to work.

### Detection flow

1. User types a prompt
2. Hook checks if the prompt starts with a `/command` (if so, skip keyword injection; the command loads the workflow). A persistent slash command still writes that mode's state file
3. Hook sanitizes input (strips code blocks, quoted strings, pasted system-echo blocks) then scans the `workflows` keyword lists in `.agents/hooks/core/triggers.json`. Those lists contain only the explicit names of `oma-mode`, `ultrawork`, and `work`.
4. If a match is found, check if the input matches informational patterns
5. If informational (e.g., "what is ultrawork?"), filter it out (no workflow triggers)
6. If the sentence calls the mode ("use ultrawork for this", "work 모드로 고쳐줘"), inject `[OMA WORKFLOW: {workflow-name}]` and tell the agent to start that workflow immediately. A sentence that only mentions the name ("ultrawork is slow", "Add a work mode toggle") triggers nothing. When several names are called, the longest one wins, then the earliest one
7. The same call writes the persistent-mode state file. Naming the mode inside a short question still starts it (`ultrawork로 해줄래?`). A question about the mode (`What is ultrawork?`) does not
8. The agent reads the injected tag and loads the corresponding workflow file from `.agents/skills/{name}/SKILL.md`

### Language section convention

`.agents/hooks/core/triggers.json` uses a per-language section structure for `keywords` and `informationalPatterns`:

| Section | Behavior |
|---------|----------|
| `*` | Universal. Use for English content (lingua franca) and truly cross-language tokens (e.g. workflow name `"ultrawork"`). |
| `en` | English. Functionally equivalent to `*`. |
| `ko`, `ja`, `zh`, `es`, `fr`, `de`, `pt`, `ru`, `nl`, `pl` | Language-specific phrasing. |

Every section is always loaded: users prompt in whichever language they think in, and the `language` setting in `.agents/oma-config.yaml` controls only the response language. A keyword written in one language can only match a prompt containing that script, so merging all sections cannot fire on unrelated prompts.

Word boundaries depend only on the keyword itself, never on `language`: ASCII keywords match whole words only (so "work" does not match "network", and "ulw" does not match a longer identifier), while keywords containing non-ASCII text match as substrings because CJK particles attach directly to the word ("디버그해줘"). If such a keyword begins with an ASCII word, that side keeps its boundary: "work 모드" is not found in "network 모드".

### Informational pattern filtering

The `informationalPatterns` section of `.agents/hooks/core/triggers.json` defines phrases that indicate questions rather than commands. Checked in a 60-character window around each potential workflow match:

| Section | Pattern Examples |
|---------|----------------------|
| `*` (universal English) | "what is", "what are", "how to", "how does", "how do", "should we", "should i", "could we", "would you", "what if", "what about", "why build", "false positive", "trigger when", "auto-trigger" |
| `ko` | "뭐야", "무엇", "어떻게", "설명해", "알려줘", "트리거", "발동", "메타", "왜 만들", "어떻게 만들", "어떨까", "한다면", "할까요" |
| `ja` | "とは", "って何", "どうやって", "説明して" |
| `zh` | "是什么", "什么是", "怎么", "解释" |

If the input matches both an explicit mode name and an informational pattern, the informational pattern takes priority and no workflow is triggered. This is what blocks prompts like:
- `"what is ultrawork?"`: `what is` in `*` blocks the `ultrawork` keyword
- `"ultrawork 트리거 해주면 되나요?"`: `트리거` in `ko` blocks the `ultrawork` keyword

### Workflows the keyword hook does not open

Every workflow other than `oma-mode`, `ultrawork`, and `work` starts from its slash command. The procedure file lives at `.agents/skills/{name}/SKILL.md` (with `disable-model-invocation: true` and `metadata.oma-kind: workflow`). `/explain` stays slash-only because "explain" is everyday vocabulary. Skill keyword hints in the same file are separate and still inject skill context.

---

## Persistent mode mechanics

### State files

Persistent workflows (oma-mode, ultrawork, work) create state files in `.agents/state/` when invoked explicitly (see [Persistent workflows](#persistent-workflows)):

```text
.agents/state/
├── oma-mode-state-{sessionId}.json
├── ultrawork-state-{sessionId}.json
└── work-state-{sessionId}.json
```

`{sessionId}` is the host session ID, so concurrent sessions do not share a file. A file records the workflow name, session ID, activation time, last activity, and reinforcement count, plus the goal contract after `oma goal set`. Phase progress is kept in memory files such as `session-ultrawork-*.md`, not here.

### Reinforcement

While a persistent workflow is active, the `persistent-mode.ts` hook blocks a stop and answers with `[OMA PERSISTENT MODE: {workflow-name}]`: read the workflow again and continue at the first step that has no result. After 5 blocks without a message from you, it lets the session stop and records the workflow as failed.

It neither blocks nor counts while the session waits: its subagents or background commands still run, it has set itself a one-time wake-up, you have asked it to wait, or it runs [inside Orca](./parallel-execution.md#inside-orca), where workers are sessions of their own.

### Goal contract (optional stop gate + budget)

`oma goal set` attaches a mechanical completion contract to an active persistent workflow:

- `--gate typecheck|test|lint`: the Stop hook allows the session to end **only when that package.json script passes** (run as an argv array, no shell; free-form commands are rejected by design). On failure it blocks with the output tail; failures and timeouts count toward the reinforcement limit so a red gate cannot block forever. A gate that passes ends the workflow wherever it stands, so set it near the end. `/work` and `/ultrawork` do that in their last step, with `typecheck` or `lint`, when the project has such a script and it passes.
- `--budget-minutes <n>`: wall-clock budget from activation. Exceeding it deactivates the workflow and allows an honest partial stop, recorded on the session event trail.
- `--end partial|failed --reason <text>`: ends a run that a limit or a missing permission stopped before it was complete. The next stop ends the workflow without running a gate and records it as failed, with the reason. `/work` and `/ultrawork` do that in their last step.

Before a passing gate or `--end` ends the workflow, the hook asks once for the decisions that the run has not recorded, such as the verdict of a review round. The run receipts show which ones were due. What is still missing at the next stop goes into the session's event log as `decision.missing`.

Without a contract, persistent mode behaves as described above — the contract is opt-in. See `goal set` in the [CLI commands reference](../cli-interfaces/commands.md#goal-set).

### Deactivation

To deactivate a persistent workflow, the user sends "stop", "cancel", "workflow done", or the same in any supported language, alone or followed by a last step ("stop and commit"). "Stop the dev server" asks for something else and leaves the workflow on. "Wait", "hold on" or "pause" only holds it until the next message. Deactivation:
1. Deletes the state file from `.agents/state/`
2. Lets the session stop again
3. Returns to normal operation

The workflow can also end naturally when all steps are completed and the final gate passes. When a `goal set` gate is configured, passing that gate deactivates the workflow automatically.

---

## Typical workflow sequences

| Goal | Sequence |
|------|----------|
| Single-domain feature | Describe the task → relevant skill → implement → focused verification |
| A goal handed over end to end | `/oma-mode` → select route → continue until the finish condition holds → report |
| Complex multi-domain project | `/work` → PM plans → review within authorized scope → agents spawn → QA reviews → fix issues → report |
| Running a settled plan | `/plan` → task breakdown → `/work` → resolve dependencies → spawn independent tasks → verify each task → report |
| Maximum quality delivery | `/ultrawork` → PLAN (plan + 2 reviews) → IMPL → VERIFY (3 reviews) → REFINE (3 reviews + cleanup) → SHIP (2 reviews); only the reviews that the change needs run |
| Bug investigation | `/debug` → reproduce → root cause → minimal fix → regression test → similar pattern scan |
| Design-to-implementation pipeline | `/brainstorm` → design document → `/plan` → task breakdown → `/work` → parallel implementation → `/review` → `/scm` |
| New codebase setup | `/deepinit` → AGENTS.md |

---

## See also

- [Parallel execution](./parallel-execution.md): `oma agent spawn` and monitoring
- [Project structure](./project-structure.md): where workflow state and memory files live
- [`oma goal set`](../cli-interfaces/commands.md#goal-set): stop gate and budget for persistent workflows
- [Multi-agent project guide](../guide/multi-agent-project.md)
- [Troubleshooting](../guide/troubleshooting.md)
- [Glossary](../getting-started/glossary.md)
