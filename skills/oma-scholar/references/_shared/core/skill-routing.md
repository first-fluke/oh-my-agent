# Skill Routing

Use this map when selecting a specialist or coordinating an authorized multi-agent task. Route by the requested outcome and concrete dependencies, not a keyword alone. Choosing a skill does not start a workflow or authorize delegation.

## Context and ownership

The host lists the installed skills; some (Codex CLI by default) list names without descriptions. When the name does not settle the choice, use the table below. Read the owning SKILL.md when the task matches its scope or the user invokes it, under the host's skill rules. Load supporting references only when needed (`context-loading.md`). Use one owning specialist for a scoped task; add a handoff only when it supplies a distinct needed capability.

| Requested outcome | Owning skill |
|---|---|
| Application API, server auth, service/data access logic | `oma-backend` |
| Schema, migration design, indexing, query tuning, database operations | `oma-db` |
| Web components, pages, forms, client state | `oma-frontend` |
| Mobile screens, widgets, platform integration | `oma-mobile` |
| System boundaries, architecture tradeoffs, ADR | `oma-architecture` |
| Diagnose and fix incorrect behavior | `oma-debug` |
| Review correctness, security, accessibility, performance | `oma-qa` |
| Vulnerability scan of source, skills, or MCP servers; penetration test | `oma-security` |
| Logs, metrics, traces, alerts, SLOs, incident diagnosis | `oma-observability` |
| Terraform, cloud resources, IAM, cloud login for CI | `oma-tf-infra` |
| Visual system, DESIGN.md, redesign direction | `oma-design` |
| PDF to Markdown or text | `oma-pdf` |
| Read HWP, Word, Excel, or PowerPoint files | `oma-hwp` |
| Make or change a slide deck | `oma-slide` |
| Requested ideation or alternative exploration | `oma-brainstorm` |
| Requirements, dependencies, acceptance criteria | `oma-pm` |
| Requested parallel specialist execution | `oma-orchestration` |
| Requested manual multi-agent coordination | `oma-orchestration` |
| A task or worklist handed to a named vendor or model | `oma-orchestration` |
| Git branches, commits, merges, repository history | `oma-scm` |

For other domains, select from the installed skills; where the host shows no description, read it in the skill's SKILL.md. Preserve explicit task ownership and vendor/model configuration.

## Dependencies

- Resolve an unsettled architecture or product decision before work that depends on it. Existing decisions do not need to pass through architecture, brainstorming, or PM again.
- Backend and client work may proceed independently when their shared API contract is usable. If it is missing, settle that boundary with the relevant owners; use `api-contracts/README.md` when a contract artifact is needed.
- Review can start on a completed, reviewable portion while independent implementation continues. Do not review an unstable artifact as final evidence.
- A bug found during implementation can be fixed by its owner. Add debug assistance when diagnosis warrants it; there is no required implementation-to-debug chain.
- For a cross-domain defect, identify the failing contract and responsible owner from evidence. An API mismatch does not automatically mean the backend must change.

## Dispatch and completion

Read `dispatch.md` before you start an agent: where it runs, what it gets, its receipt, limits and merging. Parallelize only independent work within the authorized task.

A difficulty estimate does not impose fixed per-agent turn limits. Respect explicit user/runtime budgets and preserve partial progress when a real limit is reached. Completion and unresolved decisions follow `execution-policy.md`.
