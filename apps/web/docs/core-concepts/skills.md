---
title: Skills
description: How OMA skills are selected and loaded progressively, including SKILL.md anatomy, on-demand resources, shared and conditional protocols, what `oma agent spawn` injects, context measurement, ownership routing, and troubleshooting missing skill hints.
---

# Skills

[Skills](../getting-started/glossary.md#skill) are structured knowledge packages that give a dispatch role its domain guidance. They contain execution protocols, tech stack references, code templates, error playbooks, quality checklists, and examples where the skill supplies them, organized in a two-layer architecture designed for token efficiency. For the list of installed skills, see the [skill catalog](./agents.md#skill-catalog).

---

## The two-layer design

A skill reaches the context in stages. Selection puts only a path or a description in front of the model; the owning SKILL.md is read in full once the skill is chosen; supporting files are read one at a time when their trigger applies.

```mermaid
flowchart TD
    prompt["User prompt"] --> host["Host skill discovery: every SKILL.md by name, on most hosts with its description"]
    prompt --> hook["OMA skill-injector hook: keywords in triggers.json"]
    prompt --> explicit["Slash workflow or named skill"]
    hook -->|"up to 3 matches not yet suggested in this session"| hint["Advisory note with SKILL.md paths, no skill bodies"]
    host --> entry["Layer 1: owning SKILL.md, read in full"]
    hint --> entry
    explicit --> entry
    entry -->|"reference trigger applies"| ref["Layer 2: one resources/ file"]
    entry -->|"observed failure only"| playbook["resources/error-playbook.md"]
    entry -->|"condition in context-loading.md"| cond["_shared/conditional/*.md"]
```

Sources: `.agents/hooks/core/skill-injector.ts`, `.agents/skills/_shared/core/skill-routing.md`, and `.agents/skills/_shared/core/context-loading.md`.

### Layer 1: SKILL.md (read when the skill is selected)

Every skill has a `SKILL.md` file at its root. The injector hook passes a **path reference**, not the body, so an unselected skill costs nothing beyond its `description`. Every `SKILL.md` has YAML frontmatter with `name` and a routing `description` (what the skill does and when to use it). The body has no fixed headings. It holds what a model cannot know by itself: the steps with their commands and files, the rules and decisions of the project, and the Layer 2 files, each with the condition that justifies reading it. `oma skill lint` reports a body of more than 500 lines, broken references, and leftover placeholders.

Current `oma-frontend` frontmatter:

```yaml
---
name: oma-frontend
description: "Implement or modify web UI in React, Next.js, or Angular. Use for components, pages, styles, forms, and frontend state or data flows."
---
```

Host runtimes show the model each skill's `description`, so it is written as a routing sentence. OMA's keyword hook does not read it; its keywords live in `.agents/hooks/core/triggers.json`.

### Layer 2: resources/ (loaded on-demand)

The `resources/` directory contains deep execution knowledge. These files are loaded only when:
1. The host or workflow has selected the skill (for example, through a native skill match or an explicit command)
2. The current task meets the reference's loading condition

This on-demand loading is governed by the context-loading guide (`.agents/skills/_shared/core/context-loading.md`), which distinguishes entry instructions from task-selected references.

### What `oma agent spawn` injects

CLI dispatch assembles the subagent prompt itself, so the subagent starts with the contracts and the owning skill already in context:

```mermaid
flowchart TD
    task["Task prompt"] --> contracts["Append execution-policy.md, result-contract.md, and what only that vendor needs"]
    contracts --> body["Append the owning SKILL.md in full"]
    body --> deferred["List the skill's other references as deferred paths"]
```

Source: `apps/cli/commands/agent/spawn-status.ts`, `apps/cli/platform/agent-config/loaders.ts`, and `apps/cli/platform/context-loader.ts`. Native subagents get the same task context from `oma agent context <agent-id>` and read the policy and result contract themselves if the runtime has not supplied them.

---

## File structure example

```text
.agents/skills/oma-frontend/
├── SKILL.md                          ← Layer 1: read when selected
└── resources/
    ├── execution-protocol.md         ← Layer 2: step-by-step workflow
    ├── tech-stack.md                 ← Layer 2: detailed technology specs
    ├── tailwind-rules.md             ← Layer 2: Tailwind conventions
    ├── angular-rules.md              ← Layer 2: Angular-specific conventions
    ├── snippets.md                   ← Layer 2: copy-paste code patterns
    ├── error-playbook.md             ← Layer 2: error recovery procedures
    └── checklist.md                  ← Layer 2: quality verification checklist

.agents/skills/oma-backend/
├── SKILL.md
├── resources/
│   ├── execution-protocol.md
│   ├── orm-reference.md              ← Domain-specific (ORM queries, N+1, transactions)
│   ├── checklist.md
│   └── error-playbook.md
└── variants/                          ← Stack presets; an install with a chosen preset has stack/ instead
    ├── stack.schema.json
    ├── node/                          ← stack.yaml, tech-stack.md, snippets.md, api-template.ts
    ├── python/                        ← stack.yaml, tech-stack.md, snippets.md, api-template.py
    └── rust/                          ← stack.yaml, tech-stack.md, snippets.md, api-template.rs

.agents/skills/oma-mobile/
├── SKILL.md
├── resources/
│   ├── execution-protocol.md
│   ├── tech-stack.md                 ← Platform index and shared response-cache contract
│   ├── checklist.md
│   └── error-playbook.md
└── variants/                          ← Platform variants; read directly when stack/ does not exist
    ├── README.md
    ├── stack.schema.json
    ├── flutter/                       ← stack.yaml, tech-stack.md, snippets.md
    ├── kotlin-android/                ← stack.yaml, tech-stack.md, snippets.md
    ├── react-native/                  ← stack.yaml, tech-stack.md, snippets.md
    └── swift-ios/                     ← stack.yaml, tech-stack.md, snippets.md

.agents/skills/oma-design/
├── SKILL.md
└── resources/
    ├── execution-protocol.md         ← Operation scope, artifacts, and handoff
    ├── external-design-skills.md     ← Supplier selection (Interface Design, Taste, Impeccable)
    ├── product-interface-review.md   ← Post-implementation product-interface review
    ├── redesign-protocol.md          ← Preserve vs Overhaul for an existing product
    ├── design-md-spec.md             ← Creating or materially revising DESIGN.md
    ├── design-tokens.md              ← Semantic token handoff to implementation
    ├── data-grid.md                  ← Data table and grid rules
    ├── asset-strategy.md             ← Actual assets, claims, provenance, placeholders
    ├── getdesign-fetcher.md          ← Requested vendor inspiration
    ├── stitch-integration.md         ← Requested Stitch operation
    ├── checklist.md                  ← Affected-result verification
    └── error-playbook.md             ← Observed supplier or design-tool failure
```

---

## Per-skill resource types

| Resource Type | Filename Pattern | Purpose | When Loaded |
|--------------|-----------------|---------|-------------|
| **Execution Protocol** | `execution-protocol.md` | Step-by-step workflow: Analyze -> Plan -> Implement -> Verify | Selected operation needs its command or contract details |
| **Tech Stack** | `tech-stack.md` | Detailed technology specs, versions, configuration | Selected framework or stack decision |
| **Error Playbook** | `error-playbook.md` | Symptom-to-recovery steps; missing information or authority pauses only the dependent action | Only after an observed failure |
| **Checklist** | `checklist.md` | Domain-specific quality verification | Relevant sections, for unresolved verification |
| **Snippets** | `snippets.md` | Copy-paste ready code patterns | Unfamiliar implementation or output shape |
| **Examples** | `examples.md` | Worked input/output examples (oma-pm, oma-db, oma-tf-infra, oma-observability) | Unfamiliar implementation or output shape |
| **Variants** | `variants/` directory | Language/framework stack references. Backend ships `node`, `python`, and `rust`; mobile ships `flutter`, `react-native`, `swift-ios`, and `kotlin-android`. A skill uses `stack/` when it exists and the matching variant otherwise; `/stack-set` seeds the project's `stack/` from a variant. | When the project has no `stack/`, or a matching stack is being set up |
| **Templates** | `api-template.*` in the backend stack reference; mobile keeps its screen and API patterns in `variants/<platform>/snippets.md` | Boilerplate for a new API module or screen | Creating that file |
| **Domain Reference** | `orm-reference.md`, `vector-db.md`, `data-grid.md`, etc. | Deep domain knowledge for specific subtasks | Task-type specific |

---

## Shared resources (_shared/)

All agents share common foundations from `.agents/skills/_shared/`. These are organized into three categories:

### Core resources (`.agents/skills/_shared/core/`)

| Resource | Purpose | When Loaded |
|----------|---------|-------------|
| **`execution-policy.md`** | Authorization, clarification, verification, and completion rules for every skill and workflow. | Injected into every `oma agent spawn` prompt; native agents read it if not supplied |
| **`skill-routing.md`** | Routes by task outcome, ownership, and actual dependencies; no compulsory agent chain or turn quota. | Referenced by the orchestration skill and the multi-agent workflows |
| **`context-loading.md`** | What to read, what to hand to another agent, and what to save before the context fills up. | When composing context or a handoff, and in long tasks |
| **`clarification-protocol.md`** | Resolves routine details from context and asks only for material missing information or authorization. | When requirements are ambiguous |
| **`code-intelligence.md`** | Use the configured code-intelligence capability for code search, navigation, and impact analysis. | Code search or navigation |
| **`test-approach.md`** | Per-task `test_approach` from the PM plan and the `TDD_EVIDENCE` block for `tdd` tasks. | Tasks whose plan sets `test_approach` |
| **`dispatch.md`** | How agents are started, what they are given, how often work is repeated, and how it is merged. | Before the first agent starts |
| **`runtime-errors.md`** | What to do at a provider quota limit, when workflow files cannot be read or written, and after repeated failures. | After one of these errors |
| **`anti-ai-prose.md`** | Shared prose diagnostics. | Academic prose audits and translation style reviews |
| **`git-signals.md`** | Commands that read churn, ownership, bug files, trend and reverts from Git history. | Choosing refactoring targets, assessing an unfamiliar repository |
| **`stack-verify.schema.json`** | Shared `verify:` definitions reused by the backend and mobile stack schemas. | Stack schema validation |
| **`api-contracts/`** | Optional contract template. Reuse project schemas; generated contracts live outside the skill source. | When cross-boundary work is planned |

### Runtime resources (`.agents/skills/_shared/runtime/`)

| Resource | Purpose |
|----------|---------|
| **`result-contract.md`** | Run identity, claim path, and completion contract for agent results. Injected into every `oma agent spawn` prompt; native agents follow it with `oma agent begin`, `oma agent verify`, and `oma agent finish`. |
| **`memory-protocol.md`** | The notes of a run: which files there are, who writes them, and when. The memory tools (read/write/edit) are configurable. |
| **`event-spec.md`** | How to record a workflow decision with `oma state emit`, and how it is verified. |

What only one vendor needs, such as how its question tool or its file tools are used, is part of OMA: `oma agent spawn` appends it to the prompt, and the agent files that OMA writes for that vendor end with it.

### Conditional resources (`.agents/skills/_shared/conditional/`)

These are loaded only when specific conditions are met during execution:

| Resource | Trigger Condition | Loaded By |
|----------|-------------------|-----------|
| **`experiments.md`** | Another approach is compared with a baseline, a failure keeps coming back, a lesson is kept or looked up, or a retrospective is requested | The agent that needs it; the coordinator keeps the ledger |
| **`diagram-engine.md`** | A workflow is about to emit a structural diagram (architecture, sequence, data-flow, lifecycle) | The workflow emitting the diagram |

These resources are deferred until their individual triggers apply. Difficulty alone does not inject them.

---

## How a skill gets selected {#how-skills-route-via-skill-routingmd}

Three paths bring a skill into context. None of them starts a workflow or authorizes delegation on its own.

1. **Host-native discovery.** Runtimes with skill support list the installed skills, and the model reads the SKILL.md that matches the requested outcome. Most find them in `.agents/skills/` (`~/.agents/skills/` for a global install); Claude Code, Hermes, and Kiro find them through links in a folder of their own. Most list each skill's `name` and `description`. Codex CLI (0.176.0 and later) leaves the descriptions out by default. OMA turns that off (`omit_skill_descriptions = false` under `[features]`) in the Codex config it sets up: the project's `.codex/config.toml`, or yours in a global install. A value you set yourself stays.
2. **OMA keyword hint.** Where OMA installs its prompt hook, `skill-injector` matches the prompt against multilingual keywords in `.agents/hooks/core/triggers.json` and adds an advisory `[OMA SKILLS DETECTED: ...]` note listing up to three SKILL.md paths. For "Build a login form with Tailwind CSS", the keywords `login form`, `with tailwind` and `css` match, so the note suggests `oma-frontend`.
3. **Explicit invocation.** A slash workflow such as `/plan`, `/review`, or `/debug`, or naming the skill in the prompt.

### Ownership by outcome

One owning skill handles a scoped task; add a handoff only when another skill supplies a distinct capability. This table mirrors `.agents/skills/_shared/core/skill-routing.md`. For other domains, select from the installed skill descriptions in the [skill catalog](./agents.md#skill-catalog).

| Requested outcome | Owning skill |
|-------------------|--------------|
| Application API, server auth, service/data access logic | oma-backend |
| Schema, migration design, indexing, query tuning, database operations | oma-db |
| Web components, pages, forms, client state | oma-frontend |
| Mobile screens, widgets, platform integration | oma-mobile |
| System boundaries, architecture tradeoffs, ADR | oma-architecture |
| Diagnose and fix incorrect behavior | oma-debug |
| Review correctness, security, accessibility, performance | oma-qa |
| Vulnerability scan of source, skills, or MCP servers; penetration test | oma-security |
| Logs, metrics, traces, alerts, SLOs, incident diagnosis | oma-observability |
| Terraform, cloud resources, IAM, cloud login for CI | oma-tf-infra |
| Visual system, DESIGN.md, redesign direction | oma-design |
| Requested ideation or alternative exploration | oma-brainstorm |
| Requirements, dependencies, acceptance criteria | oma-pm |
| Requested parallel specialist execution, automated or step by step | oma-orchestration |
| Git branches, commits, merges, repository history | oma-scm |

### Dependencies between skills

There is no fixed execution chain. Order work by real dependencies:

- Resolve an unsettled architecture or product decision before work that depends on it. Existing decisions do not need to pass through architecture, brainstorming, or PM again.
- Backend and client work may proceed independently when their shared API contract is usable. If it is missing, settle that boundary with the relevant owners first.
- Review can start on a completed, reviewable portion while independent implementation continues. Do not review an unstable artifact as final evidence.
- A bug found during implementation can be fixed by its owner. Add debug assistance when diagnosis warrants it; there is no required implementation-to-debug chain.
- For a cross-domain defect, identify the failing contract and responsible owner from evidence. An API mismatch does not automatically mean the backend must change.

### When a skill hint does not appear

All of these behaviors come from `.agents/hooks/core/skill-injector.ts`.

| Symptom | Cause | What to do |
|---------|-------|------------|
| No `[OMA SKILLS DETECTED]` note at all | The prompt starts with `/`, a [persistent workflow](../getting-started/glossary.md#persistent-workflow) is active for the session, or the message is a relayed agent message | Expected: the workflow owns context. Name the skill if you need it |
| An expected skill is missing from the note | Only the top 3 matches are listed (10 points per matched keyword; one inside a longer matched keyword does not count) | Use a more specific term or name the skill |
| A skill suggested earlier is not suggested again | A SKILL.md path is suggested once per session; the record in `.agents/state/skill-sessions.json` expires after an hour without new suggestions | The earlier suggestion still applies |
| A keyword is ignored | Text inside code fences, backticks, or double quotes is removed before matching | Mention the term in plain text |
| The hint names an unrelated skill | Matching is keyword-based and advisory | State the outcome you want; the note tells the model to apply judgement |

---

## Skills from other repositories {#skills-from-other-repositories}

Some OMA skills hand part of their work to a skill of another project, for example [ppt-master](https://github.com/hugohe3/ppt-master) for editable PowerPoint files or [archify](https://github.com/tt-a1i/archify) for interactive diagrams. OMA contains no copy of these skills. The agent takes the first one that it finds:

1. A copy that is installed for your runtime, in the version that you installed.
2. The version that OMA has reviewed, loaded with the [skills CLI](https://github.com/vercel-labs/skills) for the task at hand. Nothing is installed.

A maintainer of OMA reads one commit of each repository, and the agent loads exactly that commit. A later change in the other project reaches you only when an OMA release moves to it. [`external-sources.ts`](https://github.com/first-fluke/oh-my-agent/blob/main/apps/cli/constants/external-sources.ts) lists all of them.

Three work differently:

- **last30days** is installed: `oma market update` asks, then installs the reviewed version. See [Market Research](../guide/market-research.md).
- **Understand-Anything** runs only as a complete plugin: the agent uses an installed one or, after your yes, checks out and builds the reviewed version. See [Code Explainer](../guide/code-explainer.md).
- **HyperFrames** follows its newest release, and its skills have to match: `oma video doctor --install` installs them in the newest version. See [Video Generation](../guide/video-generation.md).

The skills CLI refuses a skill that a security audit on [skills.sh](https://www.skills.sh) rates as critical. The agent then shows you the findings and loads the skill only after your yes. The skills CLI leaves the check out when `DISABLE_TELEMETRY` or `DO_NOT_TRACK` is set; OMA sets `DISABLE_TELEMETRY` for Claude Code unless `telemetry` is `true` in oma-config.

---

## Token savings math

Measure context cost before claiming savings. The scenarios that `scripts/measure-skill-context.ts` prints (`routed`, `simple`, `medium`, `complex`, `all`) are cumulative file-size comparisons, not loading policies, and `all` is only an upper bound.

```bash
bun scripts/measure-skill-context.ts
bun scripts/measure-skill-context.ts --skills oma-pm,oma-backend,oma-frontend --json
oma agent context backend
```

The script reports UTF-8 bytes / 4 estimates. `routed` is the entry alone; `simple`, `medium`, and `complex` add hypothetical protocol, example, and stack files for comparison. Their names are retained for script compatibility, not as preload instructions. A fresh checkout may use one platform seed as a size proxy; it does not load every platform.

The context command prints the actual task-context injection: a `## Task context (graph-selected, approximately N tokens)` header, the owning SKILL.md, and the list of deferred references. It does not include the rest of the conversation or every host/runtime instruction, and a spawned prompt is larger because `oma agent spawn` also adds the execution policy, result contract, and vendor protocol. Use an assembled prompt or usage telemetry to measure total input tokens, latency, and cost on a named model. Do not infer those from repository size or generated mirror counts.

## Resource loading by task

Loading starts with the owning skill. The graph is a reference index; adjacency does not authorize loading another specialist, an error playbook, or a conditional experiment workflow.

The owning SKILL.md is injected in full, and its other references are listed as deferred paths, read when their trigger applies. `--difficulty` does not change which files are injected. It only sets the size (1,500 / 4,000 / 8,000 estimated tokens for Simple / Medium / Complex) above which the output notes that the skill is over budget.

Verification follows the task's risk and project requirements.

## Context-loading task maps (per agent)

These are examples of references to consult when the task needs them. Use the owning skill's current index and select only applicable sections:

### Backend agent

<!-- oma-docs:ignore-start -->

| Task Type | Required Resources |
|-----------|-------------------|
| CRUD API creation | `snippets.md` and `api-template.*` from the stack reference (`stack/` when present, otherwise the matching `variants/<language>/`), alongside existing project code |
| Authentication | `snippets.md` + `tech-stack.md` from the stack reference |
| DB migration | `snippets.md` from the stack reference; schema design goes to oma-db |
| Performance optimization | `orm-reference.md` and any matching examples supplied by the skill |
| Existing code modification | project code-intelligence provider and relevant execution resources |

<!-- oma-docs:ignore-end -->

The stack reference is supplementary: project manifests and existing code come first. An installed project with a chosen preset has `stack/` and no `variants/`; the plugin and source layouts have `variants/node`, `variants/python`, and `variants/rust` and no `stack/`.

### Frontend agent

| Task Type | Required Resources |
|-----------|-------------------|
| Component creation | snippets.md + the project’s existing component patterns |
| Form implementation | snippets.md (form + Zod) |
| API integration | snippets.md (TanStack Query) |
| Styling | tailwind-rules.md |
| Page layout | snippets.md (grid) |

### Design agent

| Task Type | Required Resources |
|-----------|-------------------|
| Any design operation | execution-protocol.md + external-design-skills.md (select one supplier) |
| Design system creation or revision | design-md-spec.md |
| Redesign of an existing site or app | redesign-protocol.md |
| Design token handoff | design-tokens.md |
| Post-implementation product-interface review | product-interface-review.md |
| Surface built around a data table or grid | data-grid.md |
| Imagery, brand marks, or placeholders | asset-strategy.md |
| Design audit or pre-delivery verification | checklist.md |

### QA agent

| Task Type | Required Resources |
|-----------|-------------------|
| Security review | checklist.md (Security section) |
| Performance review | checklist.md (Performance section) |
| Accessibility review | checklist.md (Accessibility section) |
| Full audit | checklist.md (all sections), plus iso-quality.md when a standards-based review is requested |
| Defined metric comparison | experiments.md (conditional) |

---

## Orchestrator prompt composition

When the orchestrator writes a subagent prompt (`oma-orchestration/resources/subagent-prompt-template.md`), it supplies only task data: agent role, task ID, workspace, allowed paths, task description, acceptance criteria, task references with their load conditions, and material constraints.

- For CLI dispatch, `oma agent spawn` already injects `execution-policy.md`, `result-contract.md`, and the owning SKILL.md, so the prompt does not repeat them.
- For native dispatch, pass the paths of those files and of the owning skill if the runtime has not supplied them.
- Add an error-playbook section only after an observed failure, and `runtime/memory-protocol.md` only when the agent coordinates or resumes durable task state.

The targeted prompt keeps unrelated resources out and leaves more context available for the task.

---

## Session evidence and retrospective review

Session records capture material corrections, scope changes, rework, and adjudicated review findings with evidence. Necessary clarification carries no penalty, and no points are assigned to questions, corrections, or review judgments.

Use existing task results where possible. A separate `session-metrics-{sessionId}.md` is optional under the configured coordination store. A repeated failure or requested retrospective may justify a lesson, but an ordinary failing check or a disputed finding does not automatically establish one. Keep historical logs; do not rewrite them into the new format.

`oma stats` reports productivity and recorded usage/cost summaries. `oma retro` groups actual gate, blocker, and missing-decision events into suggestions. Neither turns these Markdown artifacts into scores.

## Task decomposition and context recovery

Plan around dependencies and independently verifiable behavior. Fixed sprint counts, file counts, and turn estimates do not determine review depth or completion. Keep tests and error handling with the behavior they verify.

For an observed stall or loss of useful context, save completed work, remaining criteria, relevant paths, and verification evidence before resuming or re-dispatching. Preserve existing work and avoid duplicating a live attempt. A turn/progress ratio alone does not require a reset.

## Conditional measurement and exploration

A defined baseline or experiment comparison activates measurement guidance; simply having tests or lint does not. Record comparable metrics with units, method, revision, and evidence. Required correctness and security checks remain independent. OMA has no default composite formula, letter-grade gate, or score-triggered rollback.

An actual experiment records its hypothesis, baseline and candidate evidence, required checks, decision, and owned files. Repeated failures may justify testing another mechanism within the existing recovery budget. Isolate experiment changes, preserve unrelated edits, and verify the integrated candidate before resuming the gate.

---

## Related

- [Agents](./agents.md): skill catalog, dispatch roles, definitions, and native agent files
- [Workflows](./workflows.md): slash workflows that read skills
- [Project structure](./project-structure.md): where `.agents/skills/` lives after install
- [Agent results and resume](../guide/agent-results-and-resume.md): the native `oma agent begin` → `oma agent finish` lifecycle
- [Skill evaluation](../guide/skill-eval.md)
- Authoring: use the `oma-skill-creation` skill, then run `oma skill lint` and `oma skill audit`
