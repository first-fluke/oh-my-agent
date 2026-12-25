---
name: deepinit
description: Write the AGENTS.md a project needs (commands, decisions with their reasons, what is forbidden), and other harness documents when asked
disable-model-invocation: true
metadata:
  oma-kind: workflow
---

- Follow `.agents/skills/_shared/core/execution-policy.md` for authorization, clarification, verification, and completion. Execute required steps on the selected path in dependency order; apply documented branch and skip conditions.
- Follow `.agents/skills/_shared/core/code-intelligence.md`: discover the configured provider’s tools; when they are unavailable or time out, use the fallback described there. Do not install a provider or track a repository automatically.
- Use native file tools and `.agents/skills/_shared/runtime/memory-protocol.md` for durable coordination state; code-intelligence memory tools are not required.
- **Exclude directories:**
  - Respect the project's `.gitignore` as the source of truth for excluding directories.
  - Automatically skip framework-generated cross-platform build/project directories (e.g., Flutter/React Native's `android`, `ios`, `macos`, `linux`, `windows`, `web` folders).

---

> **Vendor note:** This workflow executes inline (no subagent spawning). All vendors use their native file exploration, code analysis, and file writing tools.

---

## Step 0: Preparation

If `AGENTS.md`, or a document that this workflow wrote, already exists, this is an **update run**: keep everything below a `<!-- MANUAL -->` marker, every block that a tool manages (for example `<!-- OMA:START -->` to `<!-- OMA:END -->`) and every file this workflow did not generate, and change only what this workflow owns. Drift checks belong to `oma-docs` (Step 4).

---

## Step 1: Find what the code does not say

An agent reads folders, modules and dependencies from the code. Collect what it cannot read there:

- **Commands**: how to test, lint and run here, from the CI workflows, the task runner, the package scripts and the Git hooks. Note the ones that look right but fail or do the wrong thing. Run one only when the user asks; otherwise say where you took it from.
- **Decisions with their reason**: from ADRs, `docs/decisions/` (or the legacy `docs/plans/designs/` and `docs/design-docs/`), the contributing guide, code comments and history.
- **What is forbidden**: lint and CI guards, "do not" comments, traps that history shows.
- **Differences** from what the framework or language usually suggests.

Report what you found before writing, and ask for the reasons you could not find. Do not invent a reason or a rule.

---

## Step 2: Write AGENTS.md

One file at the root; your part of it stays under 100 lines.

- The findings of Step 1, each as a rule or a command. Mark a rule you could not confirm with `<!-- TODO: confirm this rule -->`.
- Links only to documents that exist, for example `docs/CODE-REVIEW.md`, so agents load them.
- No map of folders, no list of modules, no summary of the README.
- End with `<!-- MANUAL: Notes below this line are preserved on regeneration -->`.

---

## Step 3: Other documents, only when the user asks

Write only the ones asked for, and only from what you found.

| Document | What it holds |
|----------|---------------|
| `ARCHITECTURE.md` | Domains and what each owns, layers and dependency direction, integration points, data flow, infrastructure. Under 200 lines |
| Boundary `AGENTS.md` | The rules of one package or app that differ from the root. Under 60 lines, first line `<!-- Parent: ../AGENTS.md -->` |
| `docs/README.md` | Index of the documents below, and where each kind of file is kept |
| `docs/decisions/` | `index.md`, `core-beliefs.md`, and decisions with context, options, rationale and consequences |
| `docs/plans/work/` | Execution plans (`{NNN}-{name}.md` with a `Status` header) and `tech-debt-tracker.md`. Add `docs/plans/` to `.gitignore` |
| `docs/product-specs/` | `index.md` and feature specifications with acceptance criteria |
| `docs/references/{library}-llms.txt` | The API surface and pitfalls of a dependency the project relies on |
| `docs/generated/` | Schemas or API specs derived from code, each marked with how and when it was generated |
| `docs/DESIGN.md`, `FRONTEND.md`, `PRODUCT-SENSE.md`, `RELIABILITY.md`, `SECURITY.md`, `PLANS.md` | The rules of that area. Where `/design` keeps a root `DESIGN.md`, link to it instead |
| `docs/CODE-REVIEW.md` | Review checklist, severity levels, areas that need extra care, patterns to flag, when a human must review |
| `docs/QUALITY-SCORE.md` | Quality grades per domain or layer, with the gaps over time |

Keep `docs/decisions/` versioned. Run-specific reviews, diagnoses and comparisons belong in `.agents/results/`; when you promote a chosen approach into `docs/decisions/`, note its destination in the source report and update `index.md`.

---

## Step 4: Check and report

1. Every link in the files you wrote resolves, and every `<!-- Parent: -->` path too.
2. Nothing in them that an agent reads from the code anyway.
3. The line limits above hold, and each index lists the files that exist.

Report the result. For later drift, the user can run `/oma-docs verify`, or set `docs.auto_verify: true` in `oma-config.yaml` to run it at the end of `/scm`, `/work` and `/ultrawork`.
