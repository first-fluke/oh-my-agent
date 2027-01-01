# `.agents` Specification

This document defines the project convention used by `oh-my-agent` for portable agent skills, workflows, and shared resources.

It is not a formal external standard. It is the interoperability contract used by this repository and its installer.

## Goals

- keep one project-level source of truth for skills
- make skills portable across multiple AI IDEs and CLIs
- separate reusable skills from workflow orchestration
- support generated compatibility directories without duplicating content

## Source-of-Truth Layout

```text
.agents/
├── agents/                 (abstract agent definitions — vendor-neutral SSOT)
│   ├── backend-engineer.md
│   ├── frontend-engineer.md
│   └── ...
├── skills/
│   ├── _shared/
│   │   ├── core/
│   │   ├── conditional/
│   │   └── runtime/
│   ├── <skill-name>/
│   │   ├── SKILL.md
│   │   └── resources/
│   ├── <workflow-name>/
│   │   └── SKILL.md        (link to ../../workflows/<workflow-name>.md)
│   └── _version.json
├── workflows/
├── config/
├── brain/
├── stack/                  (generated backend stack — SSOT exception)
│   └── variants/           (language/framework variant definitions)
└── mcp.json
```

## Skills

Each skill lives at:

```text
.agents/skills/<skill-name>/SKILL.md
```

A folder whose `SKILL.md` declares `metadata.oma-kind: workflow` (or links to a user-created `.agents/workflows/<name>.md`) is no skill. It shows a workflow to the runtimes, which list it beside the skills.

### Required file

- `SKILL.md`

### Required frontmatter

- `name`
- `description`

### Optional skill folders

- `resources/`
- `scripts/`
- `templates/`
- `config/`
- `stack/` (generated backend stack artifacts, language-agnostic)
- `variants/` (stack variant definitions for different languages/frameworks)

## Shared Resources

Shared, non-skill-specific materials live under:

```text
.agents/skills/_shared/
```

This includes:

- `core/` for commonly referenced guides and rules
- `conditional/` for protocols loaded only when a workflow reaches a trigger
- `runtime/` for CLI/runtime-injected protocols
- shared templates such as `core/api-contracts/`

## Abstract Agent Definitions

Vendor-neutral agent definitions live under:

```text
.agents/agents/<agent-name>.md
```

Each definition contains only portable fields:

- `name`: agent identifier (e.g., `backend-engineer`)
- `description`: role summary
- `skills`: list of domain skills the agent may use

These definitions contain no vendor-specific fields (no Claude `allowed_tools`, no Codex `model`, etc.). The CLI generates vendor-adapted files from these abstractions:

- `.claude/agents/*.md` (Claude Code, Markdown with frontmatter)
- `.codex/agents/*.toml` (Codex CLI, TOML format)
- `.commandcode/agents/`, `.cursor/agents/`, `.grok/agents/`, `.kiro/agents/`, `.opencode/agents/`, `.qwen/agents/` (Markdown)

Antigravity CLI gets no generated agent files; it dispatches natively by sending `@<agent> …` to an `agy acp` (Agent Client Protocol) session. See [SUPPORTED_AGENTS.md](./SUPPORTED_AGENTS.md) for the full per-vendor table. The Gemini CLI vendor was removed: oma no longer generates `.gemini/agents/`.

## Workflows

Multi-step orchestration flows live under:

```text
.agents/skills/<workflow-name>/SKILL.md   (with metadata.oma-kind: workflow)
```

User-created custom workflows may also live under `.agents/workflows/*.md` and are linked into `.agents/skills/<name>/SKILL.md`.

These are distinct from skills:

- **skills** provide reusable role/domain behavior
- **workflows** sequence multiple agents or phases

## Config

Project-level settings live in `.agents/oma-config.yaml`. A local overlay for one machine, `.agents/oma-config.local.yaml`, sits next to it and is merged over it; install, link and update add the local file to `.gitignore`. Objects merge; arrays, scalars and `null` replace.

Typical examples:

- user preferences
- the model preset
- per-agent model overrides

### `model_preset` and `agents`

`model_preset` picks the model of every role: `auto` follows the runtime, a built-in preset (`claude`, `codex`, `antigravity`, `qwen`, `kiro`, `cursor`, `mixed`) pins it.

```yaml
# .agents/oma-config.yaml
language: en
model_preset: mixed
```

`agents` overrides single roles on top of the preset; `agents.default` fills `effort`, `thinking` and `memory` for every role that sets none of its own.

```yaml
# .agents/oma-config.local.yaml
agents:
  backend:
    model: openai/gpt-6.1-terra
    effort: high
```

See [apps/web/docs/guide/per-agent-models.md](../apps/web/docs/guide/per-agent-models.md) for the full resolution order.

## Interoperability Model

`oh-my-agent` authors skills once under `.agents/skills/`.

Compatibility directories are projections, not separate sources of truth:

- `.claude/skills/`, `.kiro/skills/`, `~/.hermes/skills/oma/` (links to the skills and workflows)
- `.codex/agents/` and the other agent folders (generated from `.agents/agents/`)

Most runtimes read `.agents/skills/` themselves and get no skills in a folder of their own. OMA's workflows live directly at `.agents/skills/<workflow>/SKILL.md` as real files (with `metadata.oma-kind: workflow`), so every host—including Codex, which skips symlinked `SKILL.md` files—lists them directly, and no wrapper is generated (`apps/cli/platform/skills-installer/workflow-links.ts`). In global installs and for hosts that read their own folder (`.claude/skills/`, `.kiro/skills/`, `~/.hermes/skills/oma/`), OMA links the workflow directory `<workflow>/`.

### Claude Code Native Adapter

Claude Code uses a hybrid model beyond simple symlinks:

```text
.claude/
├── skills/
│   ├── oma-backend/  → ../../.agents/skills/oma-backend  (symlink, domain skill, language-agnostic)
│   ├── work/         → ../../.agents/skills/work         (symlink, workflow slash command)
│   └── ...
├── agents/
│   ├── backend-engineer.md         (generated from .agents/agents/backend-engineer.md)
│   ├── qa-reviewer.md              (generated from .agents/agents/qa-reviewer.md)
│   └── ...
└── settings.local.json         (hooks for SSOT protection)
```

- **Domain skills**: symlinked from `.agents/skills/` (unchanged)
- **Workflow skills**: each `.claude/skills/<workflow>` is a directory symlink to `.agents/skills/<workflow>` (user-created `.agents/workflows/<name>.md` files are linked at `<workflow>/SKILL.md`), invoked as a slash command (not keyword-auto-activated)
- **Subagents**: `.claude/agents/*.md` definitions generated from `.agents/agents/*.md` abstractions, spawned via Agent tool
- **CLAUDE.md**: project-level integration file auto-loaded by Claude Code

All native files reference `.agents/`; they never replace or duplicate it.

## Same-Vendor Native Dispatch

Workflows resolve a target vendor per agent from `.agents/oma-config.yaml`.

- If `target_vendor === current_runtime_vendor`, OMA should use the runtime's native agent file first:
  - Claude Code -> `.claude/agents/*.md`
  - Codex CLI -> `.codex/agents/*.toml`
  - Cursor -> `.cursor/agents/*.md`
  - Kiro CLI -> `.kiro/agents/*.md`
  - Antigravity CLI -> `@<agent> …` over `agy acp` (no generated files)
- If the task targets a different vendor, or the native path is unavailable, OMA falls back to `oma agent spawn`.

## Packaging Rules

- repository-owned skill metadata is tracked in git
- generated compatibility directories should not become divergent copies
- manifests may be generated for packaging and validation
- workflows and shared resources remain anchored to `.agents/`

## Invariants

- one canonical project skill source
- portable `SKILL.md` shape
- explicit separation between skills, workflows, and shared resources
- compatibility is additive, not a forked content model

## Why This Matters

Without a shared project convention, each AI IDE or CLI tends to create its own isolated prompt/plugin ecosystem.

`.agents/` is the mechanism `oh-my-agent` uses to keep:

- skills reusable
- maintenance centralized
- workflows portable
- team-level agent design consistent
