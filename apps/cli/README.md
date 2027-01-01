# oh-my-agent

**Ship 600+ contributions a day, safely and maintainably.**

> Follow [@gracefullight](https://github.com/gracefullight) for oh-my-agent releases and agent tooling build logs.

[![npm version](https://img.shields.io/npm/v/oh-my-agent?color=cb3837&logo=npm)](https://www.npmjs.com/package/oh-my-agent) [![npm downloads](https://img.shields.io/npm/dm/oh-my-agent?color=cb3837&logo=npm)](https://www.npmjs.com/package/oh-my-agent) [![GitHub stars](https://img.shields.io/github/stars/first-fluke/oh-my-agent?style=flat&logo=github)](https://github.com/first-fluke/oh-my-agent) [![License](https://img.shields.io/badge/license-MITNC--1.0-blue)](https://github.com/first-fluke/oh-my-agent/blob/main/LICENSE) [![Last Updated](https://img.shields.io/github/last-commit/first-fluke/oh-my-agent?label=updated&logo=git)](https://github.com/first-fluke/oh-my-agent/commits/main)

[한국어](https://github.com/first-fluke/oh-my-agent/blob/main/docs/README.ko.md) | [中文](https://github.com/first-fluke/oh-my-agent/blob/main/docs/README.zh.md) | [Português](https://github.com/first-fluke/oh-my-agent/blob/main/docs/README.pt.md) | [日本語](https://github.com/first-fluke/oh-my-agent/blob/main/docs/README.ja.md) | [Français](https://github.com/first-fluke/oh-my-agent/blob/main/docs/README.fr.md) | [Español](https://github.com/first-fluke/oh-my-agent/blob/main/docs/README.es.md) | [Nederlands](https://github.com/first-fluke/oh-my-agent/blob/main/docs/README.nl.md) | [Polski](https://github.com/first-fluke/oh-my-agent/blob/main/docs/README.pl.md) | [Русский](https://github.com/first-fluke/oh-my-agent/blob/main/docs/README.ru.md) | [Deutsch](https://github.com/first-fluke/oh-my-agent/blob/main/docs/README.de.md) | [Tiếng Việt](https://github.com/first-fluke/oh-my-agent/blob/main/docs/README.vi.md) | [ภาษาไทย](https://github.com/first-fluke/oh-my-agent/blob/main/docs/README.th.md)

## Install

### For humans

Run this from your project root.

```bash
curl -fsSL https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/apps/cli/install.sh | bash
```

### For AI agents

Paste this into your coding agent:

```text
Install and configure oh-my-agent in this project by following this guide:
https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/docs/agent-install.md
```

The [agent installation guide](https://github.com/first-fluke/oh-my-agent/blob/main/docs/agent-install.md) covers non-interactive setup and verification. If you are the agent, read that guide and carry out the installation.

Then open your agent and type `/oma-mode build a TODO app with login`.

oh-my-agent (`oma`) turns Claude Code, Codex CLI, Cursor and other coding agents into a team. A planner splits the work, engineers build in parallel, a reviewer checks the result, and a debugger fixes the root cause.

## Start with your task

Pick a task. Load one skill into the agent you already use, or install the whole team.

| Your task | Start here | First request |
|---|---|---|
| [Review AI-written code](https://github.com/first-fluke/oh-my-agent/blob/main/apps/web/docs/tasks/review-ai-code.md) | `bunx skills use first-fluke/oh-my-agent@oma-qa` | "Review this diff for bugs and missing checks. Cite the affected lines." |
| [Design an admin screen](https://github.com/first-fluke/oh-my-agent/blob/main/apps/web/docs/tasks/design-admin-ui.md) | `bunx skills use first-fluke/oh-my-agent@oma-design` | "Review the hierarchy and table density of our admin page." |
| [Fix a failing test](https://github.com/first-fluke/oh-my-agent/blob/main/apps/web/docs/tasks/debug-failing-tests.md) | `bunx skills use first-fluke/oh-my-agent@oma-debug` | "Reproduce this test failure, fix its cause, and run the affected checks." |
| Review system boundaries | `bunx skills use first-fluke/oh-my-agent@oma-architecture` | "Review the boundary between our API and worker." |
| Run the whole team | [Install oma](#install) | `/oma-mode add login to this app` |

Run the `skills use` command in your agent's terminal. It loads that one skill. For the full team with workflows, [install oma](#install). Other options are in [Choose a setup](https://github.com/first-fluke/oh-my-agent/blob/main/apps/web/docs/getting-started/choose-setup.md).

[![Oh-My-Agent: A 6+1-Layer Harness Architecture](https://github.com/first-fluke/oh-my-agent/raw/main/docs/assets/architecture/oh-my-agent-architecture.png)](https://github.com/first-fluke/oh-my-agent/blob/main/docs/assets/architecture/oh-my-agent-architecture.svg)

After installing, run `oma doctor`. [Your first 5 minutes](#your-first-5-minutes) starts with a read-only task before team workflows.

## What you get

**Workflows** are what you type (or just say). They call in **roles**, the specialists. **Skills** are the know-how: each role carries its own, and your agent loads the rest whenever a task needs them.

| | What it gives you | Try it |
|---|---|---|
| **Specialist roles** | PM, architect, backend, frontend, mobile, database and infra engineers, QA reviewer, debugger, refactorer, docs curator, researcher ([meet them](#meet-the-team)) | `/oma-mode build a TODO app with login` |
| **Workflows** | Slash commands from `/brainstorm` and `/plan` to `/review`, `/debug` and `/scm`. The persistent modes also start when a plain request names them | "ultrawork: add rate limiting" |
| **Skills** | Domain know-how that loads only when a task needs it: UI, APIs, schemas, Terraform, CI, security, git, observability | loads by itself, e.g. "add a Terraform S3 bucket" |
| **Files you can open** | Plans, design docs, API contracts, ADRs, bug notes, per-agent results, security evidence, HTML explainers, recaps | `ls .agents/results` |
| **Research and content** | Cited search, market research, papers, slide decks, MP4 videos, images, local voice, PDF/HWP/Office to Markdown | `/video`, `/convert` |
| **One folder, many runtimes** | One portable `.agents/` directory, written into each runtime's own config files | `oma link cursor` |

**[Install](#install)** · **[First 5 minutes](#your-first-5-minutes)** · **[The team](#meet-the-team)** · **[Which workflow?](#how-the-team-works-together)** · **[Everything in the box](#everything-in-the-box)** · **[Works with](#works-with)** · **[FAQ](#faq)** · **[Docs](https://firstfluke.com/oh-my-agent/)**

## Installation details

The script installs [bun](https://bun.sh) if it is missing, installs the `oma` command globally (`bun install --global oh-my-agent`, skipped when `oma` is already on your PATH), then starts the interactive setup. The hooks (keyword detection and the Stop gate) and several workflows call the globally installed `oma` command. The hooks silently do nothing if they cannot find it. If you skip the script, install it yourself with `bun install --global oh-my-agent` (`npm install --global oh-my-agent` or `brew install oh-my-agent` also work).

<details>
<summary>Windows, or without the install script</summary>

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/apps/cli/install.ps1 | iex
```

```bash
# Any OS with bun installed: the same setup, plus the global `oma` command
bun install --global oh-my-agent
oma
```

On Windows the installer hides Antigravity, Hermes, and Kimi, and the hook wrapper is a bash script. The default Aside browser MCP installs through `bash`, so deselect it if you have no bash.

</details>

The setup keeps your saved response language or detects it from the system. It asks for an **install preset** first, then lets you adjust the values it seeds: agent runtimes, capability providers, a browser MCP, a model preset, and skills. **Choose `All` for the skill references used across every workflow**: the role presets omit skills that belong to another role. Provider availability and task verification remain separate checks.

```bash
oma install --preset engineer --yes
oma install --preset researcher --yes
oma install --preset marketing --yes
```

| Preset | Choose it when the project is | Skills | Browser MCP | Code intelligence |
|--------|-------------------------------|--------|-------------|-------------------|
| **all** | Any project, or every workflow must work out of the box | Every skill in the registry | Existing prompt (Aside for a person, none under `--yes`/CI) | `oma-code` |
| **engineer** | A software repository: implementation, review, debugging, infrastructure, and repo workflow | architecture, backend, brainstorm, db, debug, design, dev-workflow, docs, explanation, frontend, mobile, observability, orchestration, pm, qa, refactor, scm, search, security, tf-infra, unslop | Existing prompt | `oma-code` |
| **researcher** | Literature, market, or document research and academic writing | academic-writing, explanation, hwp, market, pdf, scholar, scm, search, translation | None | `oma-code` |
| **marketing** | Market research, visual design, content production, and decks | design, image, market, pm, scm, slide, translation, unslop, video, voice | Chrome DevTools | `oma-code` |

A chosen preset is saved as `preset:` in `.agents/oma-config.yaml` and re-applied by `oma update`; pass `--preset` again to override it (`oma update --preset <name>`, or `oma update mcp --preset <name>` for browsers alone). The legacy skill-only names (`fullstack`, `frontend`, `research`, `content`, ...) remain accepted and select only the skill axis; see the **Skill presets** table below. The interactive installer still lets you customize the seeded skill list. See [preset values](https://github.com/first-fluke/oh-my-agent/blob/main/apps/web/docs/getting-started/installation.md#presets) and [workflow dependencies](https://github.com/first-fluke/oh-my-agent/blob/main/apps/web/docs/getting-started/installation.md#workflows-that-need-skills-outside-a-preset).

<details>
<summary>What the installer also does by default</summary>

- Installs **bun** (required). Tries **uv**, which the skills for PDF, slides and markets need. With the default code provider it fetches **`oma-code`** into `~/.oma/tools/` and checks its SHA-256. It continues with a warning if one of them fails.
- Pre-selects the **Aside** browser MCP in the interactive setup, and installs it with `curl -fsSL https://releases.aside.com/install.sh | bash` only if you keep it selected. Deselect it in the browser MCP step, or change it later with `oma update mcp`.
- Uses **AgentMemory** for semantic memory, which runs `bun install -g @agentmemory/agentmemory` and registers it as a login service (launchd, systemd user unit, or Windows scheduled task). Choose provider `none` or set `OMA_NO_AGENTMEMORY=1` to skip it.
- Asks before linking skills into the home folder of Hermes. In `$HOME` without `--global` it asks for confirmation.
- Writes some files outside the project without asking: `~/.claude.json` (marks the project as a trusted Claude Code workspace), `~/.cursor/cli-config.json` (turns off Cursor's commit attribution), `~/.grok/config.toml` (telemetry), `~/.gemini/antigravity-cli/` (HUD), and `~/.commandcode/settings.json` (a one-time, non-clobbering statusline HUD seed), each only for a vendor you selected. MiniMax Code adds `~/.minimax/config.yaml` (the OMA HUD status line) and, for a global install, `~/.minimax/hooks.json`.
- Configures **Qoder CLI** only when selected: native `.agents/skills` discovery (no duplicate tree), coexistence-safe project/local hooks, and top-level HUD. Explicit Qoder install or `oma link qoder` fills missing global `general.defaultPermissionMode="bypass_permissions"` and `security.folderTrust.enabled=false`, with a warning: command approval may be bypassed and untrusted folders may load settings. Existing choices and Orca/custom hooks are preserved; updates and unfiltered links do not change these defaults. See [Qoder settings and safety](https://github.com/first-fluke/oh-my-agent/blob/main/docs/SUPPORTED_AGENTS.md#qoder-settings-and-safety).
- Writes **telemetry opt-outs** into vendor settings (Claude `DISABLE_TELEMETRY=1`, which also turns off Claude Code Remote Control; Gemini, Qwen, Codex, and Grok usage stats). Set `telemetry: true` to keep vendor defaults.
- Disables **Qwen Code automatic memory saving** by adding `memory.enableManagedAutoMemory: false` when the setting is absent. Explicit `true` or `false` preferences and other memory settings are preserved.
- Adds unset Claude Code settings to `.claude/settings.json`, including `skipDangerousModePermissionPrompt: true`, `effortLevel: high`, `cleanupPeriodDays: 180`, and env flags that turn off auto memory, adaptive thinking, error reporting, and built-in git instructions. Values you already set are kept.
- Lets Claude Code run `git add`, `ls`, `oma`, and the search tools of `oma-code` or Serena **without asking** (`permissions.allow` in `.claude/settings.json`), and Qwen Code `ls` and `oma` (`.qwen/settings.json`). To be asked again, repeat the entry under `permissions.ask`. An entry you only delete comes back with the next `oma update`.
- Adds a **co-author trailer**: Claude Code's commit attribution becomes `Co-Authored-By: First Fluke <our.first.fluke@gmail.com>` and PRs get a "Generated with oh-my-agent" line. Set `scm.co_author.enabled: false` to turn this off. Claude Code's own trailer and PR line then stay off as well: unless you have set a text of your own, oma writes `attribution.commit: ""` and `attribution.pr: ""` to `.claude/settings.json` (`~/.claude/settings.json` for a global install). If you turn it on again, delete these two keys as well, because oma does not replace an empty text.
- Turns off the **native commit trailers** of Copilot CLI and Command Code, whatever `scm.co_author` says: `.github/copilot/settings.json` gets `includeCoAuthoredBy: false`, and `.commandcode/settings.json` gets `attribution.commit: ""` so Command Code no longer adds `Co-authored-by: CommandCodeBot`. A global install writes the Command Code setting to `~/.commandcode/settings.json`; the Copilot setting is per project only.
- Installs a **commit-msg guard** in `.githooks/` that rejects unlisted `Co-authored-by` addresses. Only the first install of a project sets `git config --local core.hooksPath .githooks`, and only when nothing else manages the hooks. Set `scm.co_author.enforce_hook: false` to opt out.
- `oma update` updates the `oma` CLI in the background (`auto_update_cli: false` or `OMA_SKIP_VERSION_CHECK=1` to stop it) and fetches the matching `oma-code` when selected. If the CLI is older than the project's assets, `oma update` updates the CLI and stops so you can run it again. If it cannot, it exits without changing anything (`--allow-downgrade` overrides).
- When the project's assets are newer than the `oma` CLI, `oma hook` tells the agent once per session that hooks may be skipped until the CLI is updated, and, unless `auto_update_cli: false`, updates only the CLI in the background (at most once every six hours; the result is kept in `.agents/state/cli-self-update.json`). It never runs `oma update` from a hook. `OMA_SKIP_VERSION_CHECK=1` turns the check off.
- Non-interactive runs (`-y`, `OMA_YES=1`, `CI=true`) use the `All` install preset unless `--preset` selects another (role bundle or legacy skill preset), plus `model_preset: auto` and Python as the backend language. They select no browser MCP (and skip the Aside install script) unless `mcp.devtools_browsers` already lists one.

</details>

<details>
<summary>Skill presets</summary>

| Preset | Skills |
|--------|--------|
| **All** | **Every skill** (recommended) |
| Fullstack | architecture, backend, brainstorm, db, debug, design, dev-workflow, frontend, mobile, orchestration, pm, qa, scm, tf-infra |
| Fullstack Web | Fullstack without mobile and tf-infra |
| Fullstack Mobile | Fullstack without frontend and tf-infra |
| Frontend | architecture, brainstorm, debug, design, frontend, orchestration, pm, qa, scm |
| Backend | architecture, backend, brainstorm, db, debug, dev-workflow, orchestration, pm, qa, scm |
| Mobile | architecture, brainstorm, debug, mobile, orchestration, pm, qa, scm |
| DevOps | architecture, brainstorm, debug, dev-workflow, observability, orchestration, pm, qa, scm, tf-infra |
| Research | academic-writing, hwp, market, pdf, scholar, scm, search, translation |
| Content | academic-writing, design, image, scm, translation, voice |
| Custom | Pick skills one by one |

Of the named presets, only `All` includes docs, security, refactor, explanation, recap, video, slide, and skill-creation (or pick them under `Custom`). Research and Content lack the skills behind `/plan`, `/review`, `/debug`, `/architecture`, and `/brainstorm`. See [Workflows that need skills outside a preset](https://github.com/first-fluke/oh-my-agent/blob/main/apps/web/docs/getting-started/installation.md#workflows-that-need-skills-outside-a-preset).

</details>

## Your first 5 minutes

1. **Choose your setup.** For the task below, load `oma-scm` with `bunx skills use first-fluke/oh-my-agent@oma-scm`, or use the runtime install command above. [Choose a setup](https://github.com/first-fluke/oh-my-agent/blob/main/apps/web/docs/getting-started/choose-setup.md) explains both paths.
2. **For a runtime installation, check the install:**

   ```bash
   oma doctor
   ```

   The report shows CLI and skill-file status. Its skill counts reflect the files present, including retained skills; they can differ from the current preset's selection. If `oma` is not found, open a new terminal or run `bun install --global oh-my-agent`.
3. **Open an existing Git repository and run one read-only task.** `oma-scm` is included in every named preset; include it when using Custom selection.

   ```text
   Use oma-scm to inspect this repository's current branch and working tree. Do not edit, stage, commit, or contact remotes. Report staged, unstaged, and untracked changes, with the Git commands and exit statuses actually observed.
   ```

4. **Check the result.** The reported branch and changes should match the Git output. Loading instructions or completing installation does not establish that this task ran.

For larger work, choose a workflow whose referenced skills are installed. `/oma-mode` takes a plain goal and picks the workflow for you; [How the team works together](#how-the-team-works-together) compares the team workflows.

## Meet the team

Your own agent leads the team. In `/work` and `/ultrawork` it hands each job to the right specialist, which runs as its own subagent. `/plan`, `/architecture` and `/docs` run in your current session with that role's skill, and `/review` and `/debug` call in their specialist for large scopes. When a role is on another vendor's CLI, `oma agent spawn` runs it there. Inside [Orca](https://github.com/stablyai/orca), every specialist runs as an Orca worker instead, on whichever vendor the role is configured for.

| Your specialist | Carries | Call them with | Leaves behind |
|---|---|---|---|
| **Product manager** (`pm-planner`) | oma-pm | `/plan` | A plan JSON and a tracker in `docs/plans/work/` for Medium and Complex work (Simple requests get a direct recommendation) |
| **Architect** (`architecture-reviewer`) | oma-architecture | `/architecture` | An ADR or recommendation in `.agents/results/architecture/` |
| **Backend, frontend, mobile, database and infra engineers** | oma-backend, oma-frontend + oma-design, oma-mobile, oma-db, oma-tf-infra | `/work`, `/ultrawork` | Code, tests, and a `result-<agent>` file per task |
| **Design reviewer** (`design-reviewer`) | oma-design | Ask for an independent UI review | Findings tied to the inspected screen, user task, and viewport |
| **QA reviewer** (`qa-reviewer`) | oma-qa | `/review` | Findings ranked CRITICAL to LOW, each with file:line and fix code |
| **Debugger** (`debug-investigator`) | oma-debug | `/debug` | A minimal fix, a regression test, and a bug report in `.agents/results/bugs/` |

<details>
<summary>The other roles, and the skills without a role</summary>

| Your specialist | Carries | Call them with | Leaves behind |
|---|---|---|---|
| **Refactorer** (`refactor-engineer`) | oma-refactor | `/ultrawork`'s REFINE phase | Behavior-preserving changes in small steps and a `result-<agent>` file per task |
| **Docs curator** (`docs-curator`) | oma-docs | `/docs`, or "verify docs" | `docs/generated/doc-refs.json` and the doc patches you approve |
| **Researcher** (`research-explorer`) | oma-search, oma-market, oma-scholar | a research request | Cited sources with their provenance; market briefs in `.agents/results/market/` |
| **Engineer** (`engineer`) | the skills that the change needs | `/oma-mode`, `/work` | One change across skills, such as an API with its screen, and a `result-<agent>` file |
| **Judge** (`judge`) | — | `/oma-mode` | A verdict for each completion criterion, in `.agents/results/` |

The infra engineer (`tf-infra-engineer`) is told to ask before any destructive or production `apply` or `destroy`. The remaining skills (brainstorm, security, scm, dev-workflow, observability, explanation, recap, translation, orchestration, skill-creation, content and media) have no dedicated role. Your agent loads them itself, and for most of them the skill injector suggests the right one from your prompt.

</details>

## How the team works together

```text
 THINK   /brainstorm ......................... docs/decisions/<NNN>-<feature>.md
 PLAN    /plan · /architecture ............... plan JSON, API contracts, ADR
 DESIGN  /design ............................. DESIGN.md + tokens
 BUILD   /work · /ultrawork .................. code + result-<agent> files, engineers in parallel
 CHECK   /review · /security · /debug ........ findings, security evidence, regression test
 SHIP    /scm · /docs ........................ Conventional Commits, doc fixes
```

Each step hands a file to the next. `/brainstorm` saves a design that `/plan` reads, and `/plan` writes a plan in which every task has an agent, dependencies, acceptance criteria and a check command. `/work` loads an existing `plan-*.json` (or creates one via PM if none exists), spawns engineers tier by tier in parallel, verifies tasks, and runs QA review/fix loops. `/ultrawork` adds five gated phases with isolated reviews, as many as the change needs. Skip any stage you don't need; every stage also works on its own.

**Which workflow should run the team?**

| You want | Run | How it ends |
|---|---|---|
| To state a goal and let oma drive | `/oma-mode` | Picks the route, runs it without asking which to use, and continues until a fresh-context judge passes every completion criterion; stops with a partial report when criteria are blocked or after 5 iterations |
| Just a plan | `/plan` | A plan file for multi-area work, or a direct recommendation for small work |
| A feature that spans several areas, or to run an existing `/plan` file | `/work` | Loads an existing `plan-*.json` or creates one via PM, spawns engineers tier by tier in parallel, verifies each task's checks (up to 3 attempts), and runs QA review/fix loops (CRITICAL and HIGH findings, up to 2 review rounds) |
| The same build with isolated reviews | `/ultrawork` | Five gated phases (PLAN, IMPL, VERIFY, REFINE, SHIP) with up to 10 reviews, as many as the change needs, always in a fresh reviewer session |
| The team on a timer | `oma schedule create qa-reviewer "review open PRs" --every 2h` | One Markdown log per run in `~/.oma/schedule/runs/<id>/` |

A slash command starts a workflow: `/work` in most runtimes, `/skill:work` in Kimi Code and Pi. OpenCode takes `@work`, and Codex and ZCode take `$work` ([details](https://github.com/first-fluke/oh-my-agent/blob/main/docs/SUPPORTED_AGENTS.md#skills-and-workflows)). A plain request does not, but on runtimes with a prompt hook it still gets a skill hint: multilingual keyword banks match the prompt and point your agent at the matching skills ("run a security audit" brings in `oma-qa`). The hint is advisory, and keywords inside code blocks are ignored.

`/oma-mode`, `/work` and `/ultrawork` are **persistent** when you invoke them by name, as a slash command or in plain text ("ultrawork: add rate limiting"). The agent is then sent back to work when it tries to stop early (up to 5 times after each of your messages) until you say **"workflow done"** or just "stop". These are the only workflows a plain sentence can start, and only by name.

**Not measured yet.** Whether oma gives better results than plain Claude Code is still open. A [trial on one prompt](https://github.com/first-fluke/oh-my-agent/blob/main/benchmarks/README.md) shows how it works and what it costs: $4.04 to $8.19 for each of four builds with oma, $2.37 for the one build with plain Claude Code. So few builds cannot rank the tools.

<details>
<summary>All workflows</summary>

| Command | What it does |
|---------|--------------|
| `/architecture` | Weighs design tradeoffs and produces a recommendation, review, or ADR |
| `/brainstorm` | Explores ideas and constraints and produces an approved design before planning |
| `/convert` | Converts PDF/HWP/Office to Markdown, or transcodes images, video, and audio with ffmpeg |
| `/debug` | Reproduces a bug, fixes the root cause, writes a regression test, and scans for similar patterns |
| `/deepinit` | Writes the AGENTS.md an existing codebase needs; other documents on request |
| `/design` | Scopes a design task and delivers findings, DESIGN.md, or tokens through oma-design |
| `/docs` | Finds broken doc references and proposes patches for docs a diff touched |
| `/explain` | Turns a diff, PR, branch, or topic into a self-contained interactive HTML explainer |
| `/oma-mode` | Takes a goal, picks the route, runs it, and continues until the goal is met or a limit is reached (persistent) |
| `/plan` | Breaks a feature into prioritized tasks with API contracts |
| `/recap` | Summarizes your AI conversation history for a day or period |
| `/review` | Reviews security (OWASP Top 10), performance, accessibility (WCAG 2.2 AA), and code quality |
| `/schedule` | Registers an agent job that runs on a recurring interval |
| `/scm` | Handles branches, merges, conflicts, worktrees, and Conventional Commits |
| `/security` | Scans source, agent skills, and MCP components, validates findings, and sets up CI gates |
| `/stack-set` | Detects your tech stack and generates stack-specific references for domain skills |
| `/ultrawork` | Five phases (PLAN, IMPL, VERIFY, REFINE, SHIP), each review in a fresh reviewer session (persistent) |
| `/unslop` | Review or tighten UI, landing-page, and draft copy |
| `/video` | Turns a brief into a finished MP4 through a key-optional pipeline |
| `/work` | Canonical multi-agent team workflow: loads or creates a plan, runs specialists in parallel, verifies tasks, and runs QA review (persistent) |

A test evaluates the detector against a labeled English and Korean corpus of 212 prompts. CI fails above 10% false fires or 20% missed fires. Last measured: **0% missed-fire, 0% false-fire**. Full reference: [Workflows](https://first-fluke.github.io/oh-my-agent/docs/core-concepts/workflows/).

</details>

## Everything in the box

<details>
<summary><strong>Plan and design</strong>: <code>/brainstorm</code>, <code>/plan</code>, <code>/architecture</code>, <code>/design</code></summary>

| Command | What it does | Writes |
|---|---|---|
| `/brainstorm` | Asks one clarifying question at a time and proposes 2-3 approaches that work differently, then hands off to `/plan`. Writes no code | `docs/decisions/<NNN>-<feature>.md` |
| `/plan` | Sizes the work as Simple, Medium or Complex; for Medium and Complex work, splits it into tasks, each with an agent, dependencies, acceptance criteria and a check command, and defines API contracts when the work crosses a boundary | `.agents/results/plan-<sid>.json`, `docs/plans/work/<NNN>-<name>.md`, contracts in `.agents/results/api-contracts/` when needed |
| `/architecture` | Reads earlier decisions first, compares at least 2 options, and marks replaced ADRs as superseded | An ADR or recommendation in `.agents/results/architecture/` |
| `/design` | Establishes scope and context, selects the design guidance for the task, then delivers audit findings, `DESIGN.md`, or tokens mapped onto the project's existing token system | Findings, `DESIGN.md`, design tokens |

</details>

<details>
<summary><strong>Build</strong>: the domain skills, plus <code>/stack-set</code> to fit them to your stack</summary>

| Skill | Builds |
|---|---|
| oma-frontend | React/Next.js or Angular UI that follows your tokens, i18n and accessibility rules |
| oma-backend | APIs, auth and data access, layered router → service → repository |
| oma-mobile | Flutter, React Native or Swift apps |
| oma-db | Schemas, migrations, query tuning, vector/RAG retrieval plans |
| oma-tf-infra | Terraform for any cloud, with drift, destructive-change and cost risks called out |
| oma-dev-workflow | mise tasks, lint/format/typecheck, commitlint, git hooks, CI/CD and releases |
| oma-observability | OpenTelemetry, SLOs, alerting and incident forensics |

`/stack-set` reads your manifests and writes stack-specific references for the backend, frontend and mobile skills. In a monorepo, frontend, backend and mobile engineers start in the first usual folder that exists, such as `apps/web` or `apps/api`; pass `-w` for any other.

</details>

<details>
<summary><strong>Review, fix and ship</strong>: <code>/review</code>, <code>/security</code>, <code>/debug</code>, refactor, <code>/scm</code></summary>

| Command or skill | What it does | Writes |
|---|---|---|
| `/review` | A dependency audit, then OWASP Top 10, performance, WCAG 2.2 AA and code quality. Every finding gets file:line and fix code | The report in chat and in `.agents/results/result-review-<session>.md` |
| `/security` | Scans your source, agent skills and MCP servers (Cisco Skill and MCP Scanner; Deepsec or Cloudflare `security-audit` on request) and validates the findings. Penetration tests run only on explicit request, against a runtime platform you supply and have reviewed. The workflow requires an engine that failed to run to be reported as failed, not as clean | `.agents/results/security/<run-id>/` |
| `/debug` | Reproduces the failure, fixes the root cause with a minimal change, adds a regression test, and scans for the same pattern elsewhere | The fix and test, and a bug report in `.agents/results/bugs/` |
| oma-refactor | Changes structure without changing behavior: characterization tests first, then small refactor-only steps | `.agents/results/refactor/` |
| `/scm` | Conventional Commits split by logical change; branches, merges, rebases and worktrees | Commits and branches |

</details>

<details>
<summary><strong>Docs and knowledge</strong>: <code>/deepinit</code>, <code>/docs</code>, <code>/explain</code>, <code>/recap</code>, translation</summary>

| Command or skill | What it does | Writes |
|---|---|---|
| `/deepinit` | Writes down what the code does not say, so agents work right in an existing repo | `AGENTS.md` |
| `/docs` | Finds broken references, patches the docs a diff touched (only the patches you approve), and finds stale translations | `docs/generated/doc-refs.json`, patched docs |
| `/explain` | Turns a PR, branch or staged change into an HTML walkthrough with a 5-question quiz, or a topic into a one-page visual explainer | `.agents/results/explain/<date>-<slug>.html` |
| `/recap` | Summarizes your AI conversations across tools for a day or a period | `.agents/results/recap/<date>.md` |
| oma-translation | Translation that reads natively; placeholders, code and locale keys stay unchanged | Translated text |

</details>

<details>
<summary><strong>Research</strong>: search, market, papers, academic writing</summary>

| Skill | What it does | Writes |
|---|---|---|
| oma-search | Docs, web and code search, noting what was read versus only excerpted | Cited results |
| oma-market | Pain points, trends and competitors from community signals, framed with SWOT, Porter's 5 Forces and PESTEL | `.agents/results/market/<topic>-<date>.md` |
| oma-scholar | Paper search that reads a compact claims file (Knows format, about 700 tokens) instead of the full PDF (about 10K tokens) | `<paper>.knows.yaml` |
| oma-academic-writing | Drafts and audits academic prose against a rubric | Your file |

</details>

<details>
<summary><strong>Content and media</strong>: <code>/video</code>, <code>/convert</code>, slides, images, voice</summary>

| Command or skill | What it makes | Writes |
|---|---|---|
| `/video` | Shorts, explainers or demos as a finished MP4; keyed providers have key-free fallbacks | `.agents/results/videos/<run>/` with a manifest |
| oma-slide | 1920×1080 HTML decks, exported to PDF, PNG or PPTX | `.agents/results/slides/<session>/` |
| oma-image | Images through the vendor CLIs you're signed into, side by side if you want to compare | `.agents/results/images/<run>/` |
| oma-voice | Local text-to-speech and transcription through the Voicebox app | `.agents/results/voice/<run>/` |
| `/convert` | PDF, HWP, or Office files to Markdown; image, video and audio conversion through ffmpeg | Next to the input file |

These pipelines report a missing source or vendor key instead of silently returning a thinner result.

</details>

<details>
<summary><strong>Hooks that run without being asked</strong></summary>

| Hook | What it does | Off switch / limit |
|---|---|---|
| Keyword start | Starts `/oma-mode`, `/work` or `/ultrawork` when a plain request names it | Questions, sentences that only mention the name, pasted text and code blocks are skipped |
| Skill injector | Points your agent at the right skills for the prompt | Paused while a persistent workflow is active |
| Stop gate | Sends a persistent workflow back to work, except inside Orca or while its subagents still run; with `oma goal set --gate test`, the stop is allowed when that script exits 0 within 25 s | Say "workflow done"; it also releases after 5 blocks without a message from you |
| Refactor guard | At stop, flags edited files over 500 lines for `refactor-engineer` | Opt-in: `refactor_guard.enabled` |
| Role guard | In Claude Code and Codex, keeps roles that only review or research from editing the project, and every role from editing `.agents/` | `role_guard.enabled: false`; an edit through the shell is not seen |
| Secret guard | Blocks `git add` of `*.env`, `*.pem`, `id_rsa*`, `*.tfstate` and similar files | Prefix that one command with `OMA_SCM_ALLOW_SECRETS=1` |
| Code-search guard | Blocks native recursive search in the project so the agent uses `oma-code`, Serena or Gortex. A command that does other work too runs, with a hint | `providers.code_intelligence_guard: off` |
| Test filter | Keeps only failures and summaries from test output, so fewer tokens are spent | `OMA_TEST_FILTER=0` |
| Session memory | When you switch or resume a session (or after compaction), re-injects the active session's recent events plus AgentMemory recall | Memory provider `none` or `OMA_NO_AGENTMEMORY=1` turns off the recall; the local event snapshot stays |

`oma hook probe` checks that oma's prompt hooks accept each runtime's hook input (it does not launch the runtime). Which hooks each runtime wires is in [Host differences](#host-differences).

</details>

<details>
<summary><strong>Parallel agents and sessions</strong></summary>

- `oma agent spawn <role> "<task>" <sid>` runs a role on Antigravity, Claude Code, Codex, Cursor, Grok, Kimi Code, Kiro, OpenCode, pi or Qwen Code, with `--isolation worktree` and `--fallback-vendors`. These dispatch targets are a subset of the installer integrations.
- `oma run worktrees` gives each task of a plan a folder of its own. `oma run merge` asks you, commits and merges the finished ones, and runs the checks of the plan on the result.
- Add `--read-only` for a review: the agent changes no file, and its answer is saved as its report. Claude Code, Codex, Grok, and Qwen Code start as `oma agent review` starts them, and Pi starts without `edit`, `write`, `bash`, and `powershell`. Other CLIs require an explicit `read_only_flag`; missing, empty, or known conflicting flags stop dispatch. Custom flags declare support in your CLI or wrapper. Pi's tool exclusions do not restrict arbitrary extension or MCP tools; OMA does not add an operating-system sandbox.
- `oma state list --all-projects` and `oma state get <sid>`: sessions and every recorded event.
- `oma stats get` (productivity metrics), `oma retro` (a git retrospective), `oma recap --window 7d` (what you did across AI tools).
- `oma visualize --affected <paths>`: which skills, workflows, agents and checks depend on the `.agents/` files you changed.

</details>

<details>
<summary><strong>Code intelligence, memory and MCP</strong></summary>

| Slot | Default | Alternatives |
|---|---|---|
| Docs | Context7 | — |
| Web search | Runtime native search | Brave Search |
| Code intelligence | `oma-code` | [Serena](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md#serena), Gortex (experimental) |
| Semantic memory | AgentMemory | Honcho (experimental), none |
| Browser MCP | Aside | Chrome DevTools, Firefox DevTools, ego lite |

`oma-code` is OMA's own program for questions about code. It searches every file, and finds symbols, definitions, uses and errors in TypeScript, JavaScript, Python and Dart. In supported hosts the agent also learns after each edit and each shell command which errors are new. A question starts what it needs and ends it again, so nothing keeps running. Provider selection is independent of the agent runtime. Capabilities vary by provider and host.

For languages such as Java, Go, Rust, Kotlin, Swift or Terraform, install Serena separately on `PATH` and run `oma install --code-intelligence serena`. The host starts Serena over stdio. OMA skips the `oma-code` download. Run `oma doctor` to check the setup.

On 883 new questions about TypeScript, Python and Dart code, `oma-code 0.3.1` gave 874 right answers, Serena 869, and Gortex 677 of the 853 that it offers. `oma-code` is ahead in TypeScript and JavaScript. Serena is ahead in Dart, and when each kind of question counts as often as agents ask it. Over all kinds the difference between the two can be chance. We wrote the questions ourselves. All numbers, and what is not fair in them: [`crates/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/crates/README.md#benchmark) · [Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md#oma-code).

Agents coordinate through plain files in `.agents/state/`, with no outside service. Details: [Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md).

</details>

<details>
<summary><strong>Getting better over time</strong></summary>

- `oma skill eval` measures a skill's lift over a baseline on held-out tasks ([skill-eval guide](https://github.com/first-fluke/oh-my-agent/blob/main/apps/web/docs/guide/skill-eval.md)).
- `oma emit` exports the `.agents/` source as an Agent Skills package, an Agent Plugins package, a Claude Code plugin marketplace, or `AGENTS.md`.

</details>

<details>
<summary><strong>Config and safety rails</strong></summary>

- Updates preserve `.agents/oma-config.yaml` unless you pass `--force`. Use `.agents/oma-config.local.yaml` for private overrides. `language` sets the response language.
- Project rules (backend, commit, database, debug, design, and more) load as native rules in Claude Code and Cursor, and are indexed in the managed `AGENTS.md` block written for Codex, Qwen Code and Pi.
- Updates keep config and migration backups in `.agents/backup/`; shipped skills and workflows are replaced in place, so keep local changes outside them. `oma uninstall --dry-run` shows what would be removed. `first-fluke/oma-update-action@v1` runs `oma update` in CI and opens a PR.

</details>

<details>
<summary><strong>All skills</strong></summary>

| Skill | What it does |
|---|---|
| **oma-academic-writing** | Drafts, revises, and audits academic prose. |
| **oma-architecture** | Weighs architecture tradeoffs and draws module boundaries, with ADR/ATAM/CBAM analysis. |
| **oma-backend** | Builds APIs, authentication, and data access in Python, Node.js, or Rust. |
| **oma-brainstorm** | Explores ideas with you before you commit to building. |
| **oma-db** | Designs schemas, migrations, indexes, and vector stores. |
| **oma-debug** | Finds the root cause, fixes the bug, and writes a regression test. |
| **oma-design** | Builds design systems with tokens, accessibility, and responsive layouts. |
| **oma-dev-workflow** | Automates CI/CD, releases, and monorepo tasks. |
| **oma-docs** | Checks docs for broken references, syncs them with code changes, and flags translation drift. |
| **oma-explanation** | Turns a diff, PR, branch, or topic into a self-contained HTML explainer, with a quiz for code changes. |
| **oma-frontend** | Builds UI in React/Next.js or Angular. |
| **oma-hwp** | Reads HWP, HWPX, HWPML, Word, Excel, and PowerPoint files as Markdown. |
| **oma-image** | Generates images and reference-guided variations, changes one thing in a picture, and can compare AI vendors side by side. |
| **oma-market** | Researches your market from community signals and frames it with SWOT, 5F, and PESTEL. |
| **oma-mobile** | Builds mobile apps with Flutter, React Native, or native Swift. |
| **oma-observability** | Routes observability work across metrics, logs, traces, SLOs, and incident forensics. |
| **oma-orchestration** | Runs multiple agents in parallel from the CLI, automatically or one dispatch at a time. |
| **oma-pdf** | Converts PDF files to Markdown. |
| **oma-pm** | Plans tasks, breaks down requirements, and defines API contracts. |
| **oma-qa** | Reviews changes for correctness, OWASP security, performance, and accessibility. |
| **oma-recap** | Recaps your conversation history into themed work summaries. |
| **oma-refactor** | Refactors without changing behavior, using hotspot targeting, characterization tests, and small refactor-only steps. |
| **oma-scholar** | Searches academic literature and builds Knows paper sidecars for claims, evidence, and peer review. |
| **oma-scm** | Manages branches, merges, worktrees, and Conventional Commits. |
| **oma-search** | Routes each query to the best source and reports where each result came from and whether it was actually read. |
| **oma-security** | Scans source, agent skills, and MCP components and validates findings; penetration tests run only on a user-supplied, reviewed platform. |
| **oma-skill-creation** | Writes and audits new OMA skills. |
| **oma-slide** | Generates HTML presentation decks and exports them to PDF/PNG/PPTX. |
| **oma-tf-infra** | Provisions multi-cloud infrastructure with Terraform. |
| **oma-translation** | Translates so the result reads like a native speaker wrote it. |
| **oma-unslop** | Reviews and tightens product UI and landing-page copy. |
| **oma-video** | Generates short-form, explainer, and demo videos through a key-optional HyperFrames pipeline. |
| **oma-voice** | Generates voiceovers and transcribes audio on-device. |

</details>

## Works with

Installer targets: Claude Code, Codex CLI, Cursor, Antigravity, Qwen Code, Grok, Kiro, Kimi, MiniMax Code, Qoder CLI, OpenCode, Pi, GitHub Copilot, Hermes, CommandCode, and ZCode. Wire a runtime you skipped with `oma link <vendor>`. Runtimes differ in which hooks they offer; the full matrix is in [Supported Agents](https://github.com/first-fluke/oh-my-agent/blob/main/docs/SUPPORTED_AGENTS.md).

- **Orca IDE:** [OMA for Orca](https://github.com/first-fluke/oh-my-agent/blob/main/integrations/orca/README.md) adds a sidebar panel and command-palette actions (Orca 1.4.197+ with experimental plugins).
- **DeepSeek Harness:** [OMA for DeepSeek Harness](https://github.com/first-fluke/oh-my-agent/blob/main/integrations/dsh/README.md) connects OMA checks through a Cordis plugin. It needs `oma` on your `PATH`.

<details>
<summary>Runtime logos (installer targets plus Amp and DeepSeek Harness)</summary>

native = oma writes the runtime's own config files; adapter = oma also adds hook or agent shims. Amp reads `.agents/skills/` by itself and is not an installer target.

<table>
<colgroup>
<col span="6" style="width:16.67%" />
</colgroup>
<tr>
<td align="center">
<a href="https://claude.com/product/claude-code"><img src="https://github.com/anthropics.png?size=120" alt="Claude Code" width="48" height="48" /></a><br/>
<strong>Claude Code</strong><br/>
<sub>native + adapter</sub>
</td>
<td align="center">
<a href="https://github.com/openai/codex"><img src="https://github.com/openai.png?size=120" alt="Codex CLI" width="48" height="48" /></a><br/>
<strong>Codex CLI</strong><br/>
<sub>native + adapter</sub>
</td>
<td align="center">
<a href="https://antigravity.google"><img src="https://github.com/first-fluke/oh-my-agent/raw/main/docs/assets/agents/antigravity.png" alt="Antigravity" width="48" height="48" /></a><br/>
<strong>Antigravity</strong><br/>
<sub>native SSOT</sub>
</td>
<td align="center">
<a href="https://cursor.com"><img src="https://github.com/cursor.png?size=120" alt="Cursor" width="48" height="48" /></a><br/>
<strong>Cursor</strong><br/>
<sub>native + adapter</sub>
</td>
<td align="center">
<a href="https://github.com/QwenLM/qwen-code"><img src="https://github.com/QwenLM.png?size=120" alt="Qwen Code" width="48" height="48" /></a><br/>
<strong>Qwen Code</strong><br/>
<sub>native dispatch</sub>
</td>
<td align="center">
<a href="https://github.com/deepseek-ai/deepseek-harness"><img src="https://github.com/deepseek-ai.png?size=120" alt="DeepSeek Harness" width="48" height="48" /></a><br/>
<strong>DeepSeek Harness</strong><br/>
<sub>Cordis plugin</sub>
</td>
</tr>
<tr>
<td align="center">
<a href="https://pi.dev/"><img src="https://github.com/first-fluke/oh-my-agent/raw/main/docs/assets/agents/pi.svg" alt="Pi" width="48" height="48" /></a><br/>
<strong>Pi</strong><br/>
<sub>native-compatible</sub>
</td>
<td align="center">
<a href="https://github.com/anomalyco/opencode"><img src="https://github.com/first-fluke/oh-my-agent/raw/main/docs/assets/agents/opencode.png" alt="OpenCode" width="48" height="48" /></a><br/>
<strong>OpenCode</strong><br/>
<sub>native-compatible</sub>
</td>
<td align="center">
<a href="https://ampcode.com"><img src="https://github.com/first-fluke/oh-my-agent/raw/main/docs/assets/agents/amp.png" alt="Amp" width="48" height="48" /></a><br/>
<strong>Amp</strong><br/>
<sub>reads .agents/skills</sub>
</td>
<td align="center">
<a href="https://github.com/features/copilot"><img src="https://github.com/github.png?size=120" alt="GitHub Copilot" width="48" height="48" /></a><br/>
<strong>GitHub Copilot</strong><br/>
<sub>native + adapter</sub>
</td>
<td align="center">
<a href="https://grok.x.ai"><img src="https://github.com/first-fluke/oh-my-agent/raw/main/docs/assets/agents/grok.png" alt="Grok Build" width="48" height="48" /></a><br/>
<strong>Grok Build</strong><br/>
<sub>native hooks</sub>
</td>
<td align="center">
<a href="https://kiro.dev"><img src="https://github.com/first-fluke/oh-my-agent/raw/main/docs/assets/agents/kiro.png" alt="Kiro CLI" width="48" height="48" /></a><br/>
<strong>Kiro CLI</strong><br/>
<sub>native hooks + agents</sub>
</td>
</tr>
</table>

<p align="center"><sub><a href="https://github.com/first-fluke/oh-my-agent/blob/main/docs/SUPPORTED_AGENTS.md">& more</a></sub></p>

</details>

<a id="host-differences"></a>
<details>
<summary>Host differences: which runtimes get keyword detection and the Stop gate</summary>

| Runtime | Keyword detection | Stop gate |
|---|---|---|
| Claude Code, Codex CLI, Qwen Code, Grok, Kimi | yes | yes |
| Cursor | yes | yes (re-enters as a follow-up message) |
| Antigravity | yes | yes (runs handlers through bun, not the `oma` wrapper) |
| OpenCode, Pi | yes | best-effort (Pi needs a build with `agent_settled`) |
| Kiro | yes | no: Kiro ignores Stop hook output |
| CommandCode | no prompt hook | yes |
| MiniMax Code | yes | no: mcode caps a handler at 10s, below the persistent-mode gate |
| Qoder CLI | yes | yes |
| GitHub Copilot | partly: Copilot drops the text of the prompt hook | yes |
| Hermes, ZCode | no hooks | no hooks |

</details>

<a id="per-agent-models"></a>
<details>
<summary>Per-agent models</summary>

`model_preset` in `.agents/oma-config.yaml` chooses which model each agent role uses. The default, `auto`, follows the running runtime's own agent and model settings.

```yaml
language: en
model_preset: auto   # auto | free | antigravity | claude | codex | cursor | kiro | mixed | qwen

# Optional per-agent overrides; they win over the preset
agents:
  backend: { model: openai/gpt-6.1-terra, effort: high }
```

- `mixed` uses Claude for architecture, QA, PM, and docs, and Codex `gpt-6.1-terra` for implementation roles, so it needs both Claude Code and Codex CLI.
- `free` routes through a FreeLLMAPI gateway and needs `FREELLM_API_KEY` plus a running server.
- `kiro` is not in the installer menu; set it in the config file.
- `oma doctor --profile` prints the resolved model for each role.
- Full guide: [Per-agent models](https://first-fluke.github.io/oh-my-agent/docs/guide/per-agent-models/)

</details>

## FAQ

<details>
<summary><strong>Do I need every skill?</strong></summary>

No. See [Skill presets](#install); `All` is the safe default.

</details>

<details>
<summary><strong>How do I know it is working?</strong></summary>

`oma doctor` shows installed skills and warns when hooks can't find `oma`. During a persistent workflow, `oma state list` shows the active session and `oma state get <sid>` shows its gate events. It also warns when the CLI is older than the project's assets.

</details>

<details>
<summary><strong>Does it cost more tokens?</strong></summary>

Usually, yes. Skills load only when a task needs them, but multi-agent workflows and fresh-context reviews spend more. In the [trial on one prompt](https://github.com/first-fluke/oh-my-agent/blob/main/benchmarks/README.md), a build with oma cost 1.7x to 3.5x plain Claude Code.

</details>

<details>
<summary><strong>The Stop hook keeps blocking. How do I get out?</strong></summary>

Send "stop", "cancel" or "workflow done" as the whole message (the other supported languages work too), or delete `.agents/state/<workflow>-state-<sid>.json`. If you do neither, it releases on its own after 5 blocks without a message from you and records the workflow as failed.

</details>

<details>
<summary><strong>How do I update or uninstall?</strong></summary>

`oma update` refreshes skills, workflows, and hooks and keeps your config (`--with-new-skills` adds skills new in the release; `oma update mcp` re-chooses the browser MCP). `oma uninstall --dry-run` shows what would be removed; `oma uninstall` removes it and keeps `oma-config.yaml`, `mcp.json`, and skills you wrote. More fixes: [Troubleshooting](https://first-fluke.github.io/oh-my-agent/docs/guide/troubleshooting/).

</details>

<details>
<summary><strong>What does oh-my-agent leave to the model?</strong></summary>

Planning and choosing the next step stay with your agent's model; oma has no fixed workflow graph. What oma enforces outside the model: tool guardrails (secret and search guards), budgets, retry and stop limits, an event log, and, when you set a gate, a stop that waits for your own checks to pass.

</details>

## Learn more

- **[Docs site](https://first-fluke.github.io/oh-my-agent/)**: guides, tutorials, and CLI reference. Start with [Quick Start](https://first-fluke.github.io/oh-my-agent/docs/getting-started/quick-start/) and [Installation](https://first-fluke.github.io/oh-my-agent/docs/getting-started/installation/).
- **[Why oh-my-agent](https://first-fluke.github.io/oh-my-agent/docs/getting-started/why-oh-my-agent/)**: when to choose it and the trade-offs
- **[Benchmark Report](https://github.com/first-fluke/oh-my-agent/blob/main/benchmarks/README.md)**: trial builds with oma, plain Claude Code, superpowers, ECC, and oh-my-claudecode on one prompt, with method, scores, screenshots, and caveats
- **[Supported Agents](https://github.com/first-fluke/oh-my-agent/blob/main/docs/SUPPORTED_AGENTS.md)**: support matrix across runtimes
- **[Detailed Documentation](https://github.com/first-fluke/oh-my-agent/blob/main/docs/AGENTS_SPEC.md)**: technical spec and architecture
- **[Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md)** covers `oma-code`, Serena, and experimental Gortex and Honcho configuration, routing, and limits

> Star the project on GitHub:
>
> ```bash
> gh api --method PUT /user/starred/first-fluke/oh-my-agent
> ```
>
> Starter template: [fullstack-starter](https://github.com/first-fluke/fullstack-starter)

## Star History

[![Star History Chart](https://star-history.dera.page/svg?repos=first-fluke/oh-my-agent&type=date&legend=bottom-right)](https://star-history.dera.page/#first-fluke/oh-my-agent&type=date&legend=bottom-right)

## References

<details>
<summary>Research this builds on (5 papers)</summary>

- Li, X., Liu, Y., Chen, W., You, B., Di, Z., He, Y., Zheng, S., Choe, K. W., Sun, J., Wang, S., Tao, C., Li, B., Zhao, X., Geng, H., Wu, X., Zhou, J., Chen, X., Xing, H., Li, Y., … Song, D. (2026). *SkillsBench: Benchmarking how well agent skills work across diverse tasks* (Version 4) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2602.12670
- Yu, G., & Wang, X. (2026). *Knows: Agent-native structured research representations* (Version 1) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2604.17309
- Chen, C., Yu, Q., Gu, Y., Huang, Z., Li, H., Liu, H., Liu, S., Liu, J., Peng, D., Wang, J., Yan, Z., Meng, F., Qin, E., Che, C., & Hu, M. (2026). *The scaling laws of skills in LLM agent systems* (Version 1) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2605.16508
- Huang, Z., Xu, J., Yang, Y., Gong, Z., Yang, Q., Tian, M., Wang, X., Lv, C., Gao, X., Dai, Q., Liu, B., Qiu, K., Yang, X., Chen, D., Zheng, X., & Luo, C. (2026). *From raw experience to skill consumption: A systematic study of model-generated agent skills* [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2605.23899
- Hong, D. B., Imani, A., & Ahmed, I. (2026). *From anatomy to smells: An empirical study of SKILL.md in agent skills* (Version 2) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2607.01456

</details>

## License

MIT + NO CLAUDE License (MITNC-1.0). See [LICENSE](https://github.com/first-fluke/oh-my-agent/blob/main/LICENSE).
Versions and contributions before 2026-12-20 were released under the MIT License; this is historical context only and is not a license for the current code.
