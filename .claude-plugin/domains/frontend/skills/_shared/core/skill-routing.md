# Skill Routing

Which specialist owns a requested outcome. Route by the outcome and concrete dependencies, not a keyword alone; choosing a skill starts no workflow and authorizes no delegation.

The host lists the installed skills; some (Codex CLI by default) list names without descriptions. When the name does not settle the choice, use the table below. Read the owning SKILL.md when the task matches its scope or the user invokes it. Use one owner for a scoped task, and add another only for a distinct capability that it supplies.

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

For other domains, choose from the installed skills; where the host shows no description, read it in the skill's SKILL.md. Keep explicit task ownership and the configured vendor and model. Read `dispatch.md` before you start an agent.
