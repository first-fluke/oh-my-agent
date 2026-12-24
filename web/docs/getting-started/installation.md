---
title: Installation
description: Install oh-my-agent, choose skills and providers, understand the generated project files, configure model and runtime defaults, and verify the setup with oma doctor.
---

# Installation

For one task, start with [a single skill](./choose-setup.md#load-one-skill). For
project hooks and team workflows, use the runtime installation below. The
[setup guide](./choose-setup.md) separates instruction loading, skill presets,
and Claude Code marketplace installation.

For Grok Bot, use the [Grok Bot installation page](/grok-bot/). The native
**Add to Grok Bot** link requires an approved Cursor Marketplace listing; it is
not available while registration is pending. The separate
[manual installation guide](https://github.com/first-fluke/oh-my-agent/blob/main/integrations/grok-bot/README.md)
explains `oma install --target grok-bot` for the Bot computer. Grok Build's
runtime integration below is a different installation target.

## Install with an AI agent

Paste this into your coding agent:

```text
Install and configure oh-my-agent in this project by following this guide:
https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/docs/agent-install.md
```

The [agent installation guide](https://github.com/first-fluke/oh-my-agent/blob/main/docs/agent-install.md) covers CLI preparation, non-interactive project setup, and verification with `oma doctor`.

## Prerequisites

- **An AI-powered IDE or CLI**: at least one supported host such as Claude Code, Codex CLI, Qwen Code, Antigravity CLI (`agy`), Cursor, OpenCode, Kimi Code CLI, Kiro, CommandCode, pi, GitHub Copilot, or Hermes
- **bun**: JavaScript runtime and package manager (auto-installed by the install script if missing)
- **uv**: Python package manager (the bootstrap script offers to install it when missing)
- **Code intelligence provider**: Serena is the default provider. Gortex is also supported when selected in provider configuration. The installer can bootstrap Serena with `uv tool install`; it continues with a warning when an optional dependency is unavailable. With Gortex selected, project-mode `oma install` and `oma update` register the project with the Gortex daemon (`gortex track`) when it is not tracked yet and add OMA's generated directories to that project's exclude list through the Gortex CLI; nothing is written into the project tree. Gortex itself must be installed separately.

The installer groups integrations by capability. Hook vendors include Antigravity, Claude, Codex, CommandCode, Copilot, Cursor, Grok, Kimi, Kiro, and Qwen; OpenCode and pi use extension bridges; Hermes receives skill links; and ZCode receives workflow commands. You can select more than one vendor, but the first task only needs the host you plan to use.

---

## Method 1: one-liner install

```bash
# macOS / Linux
curl -fsSL https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.sh | bash
```

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.ps1 | iex
```

Both bootstrap scripts behave the same way:
1. Detects your platform (macOS, Linux, or Windows)
2. Checks for bun and uv — installing them if missing
3. Installs the `oma` command globally with `bun install --global oh-my-agent` unless `oma` is already on your PATH (hooks and workflows call it)
4. Runs the interactive installer with preset and provider selection
5. Creates `.agents/` with your selected skills and configuration
6. Sets up runtime integration layers (hooks, symlinks, settings for detected vendors)
7. Configures code-intelligence and memory MCP servers

The bootstrap continues after optional dependency failures and reports follow-up commands. AgentMemory is the default semantic-memory provider. If AgentMemory installation, startup, or the health check fails, `oma install` and `oma update` warn and still finish; run `oma memory status` and `oma memory setup --start` to repair it. Selecting `providers.semantic_memory: none` or `honcho`, or setting `OMA_NO_AGENTMEMORY=1`, skips automatic AgentMemory preparation. Run `oma doctor` after the installer finishes.

### What the installer also does by default

- **Aside browser MCP**: pre-selected in the interactive setup, and installed with `curl -fsSL https://releases.aside.com/install.sh | bash` when missing, only if you keep it selected. Deselect it in the browser MCP step or later with `oma update mcp`.
- **AgentMemory service**: `bun install -g @agentmemory/agentmemory`, registered as a login service (launchd, systemd user unit, or Windows scheduled task).
- **Writes outside the project**: `~/.claude.json` (marks the project as a trusted Claude Code workspace), `~/.serena/` (OMA context, answer-size floor, project registration, and by default `trusted_project_path_patterns: ["**"]` when missing/empty; opt out with `serena.trust_all_projects: false`), `~/.cursor/cli-config.json` (turns off Cursor's commit attribution), `~/.grok/config.toml` (telemetry), and `~/.gemini/antigravity-cli/` (HUD), each only for a selected vendor. Linking skills into home-directory vendor folders (Antigravity, Hermes, Kimi) asks first.
- **Telemetry opt-outs**: Claude `DISABLE_TELEMETRY=1` (this also turns off Claude Code Remote Control) and Gemini, Qwen, Codex, and Grok usage stats. Set `telemetry: true` to keep vendor defaults.
- **Claude Code settings**: unset keys in `.claude/settings.json` are filled in, including `skipDangerousModePermissionPrompt: true`, `effortLevel: high`, `cleanupPeriodDays: 180`, and env flags that turn off auto memory, adaptive thinking, error reporting, and built-in git instructions. Values you already set are kept.
- **Commands that run without asking**: `git add`, `ls`, `oma`, and Serena's tools in Claude Code (`permissions.allow` in `.claude/settings.json`), `ls` and `oma` in Qwen Code (`.qwen/settings.json`). To be asked again, repeat the entry under `permissions.ask`; one that you only delete comes back with the next `oma update`.
- **Co-author trailer**: Claude Code's commit attribution becomes `Co-Authored-By: First Fluke <our.first.fluke@gmail.com>`, and PRs get a "Generated with oh-my-agent" line. Set `scm.co_author.enabled: false` to turn it off.
- **Native commit trailers off**: whatever `scm.co_author` says, `.github/copilot/settings.json` gets `includeCoAuthoredBy: false` for Copilot CLI, and `.commandcode/settings.json` gets `attribution.commit: ""` so Command Code no longer adds `Co-authored-by: CommandCodeBot`. A global install writes the Command Code setting to `~/.commandcode/settings.json`; the Copilot setting is per project only.
- **commit-msg guard**: `.githooks/commit-msg` rejects `Co-authored-by` addresses missing from `.githooks/co-authors.allow` or `scm.co_author.email`. Only the first install of a project sets `git config --local core.hooksPath .githooks`, and only while it is unset and nothing else manages the hooks (hk, husky, lefthook, pre-commit, or files in `.git/hooks`); otherwise oma prints how to enable the guard. If an earlier release set it and your own hooks stopped running, run `git config --unset core.hooksPath`. Set `scm.co_author.enforce_hook: false` to opt out.
- **Background updates**: `oma update` updates the `oma` CLI in the background (`auto_update_cli: false` or `OMA_SKIP_VERSION_CHECK=1` to stop it) and runs `uv tool upgrade serena-agent` (`serena.auto_update: false` to stop it).
- **Serena cleanup timer**: with Serena in the default `bridge` mode, the first agent session that starts a shared Serena server registers a timer that stops idle shared Serena servers every 5 minutes (launchd `dev.oma.serena-daemon-gc`, systemd user timer `oma-serena-daemon-gc.timer`, or Windows scheduled task `OMA Serena Daemon GC`). Set `serena.mode: stdio` to skip the shared server and its timer. All projects share the timer, so only `oma uninstall --global` removes it.
- **Non-interactive runs** (`-y`, `OMA_YES=1`, `CI=true`) use the saved install preset on reinstall, or every skill otherwise, unless `--preset` selects another preset (a role bundle or a legacy skill preset), plus `model_preset: auto` and Python as the backend language. They select no browser MCP (and skip the Aside install script) unless a saved `mcp.devtools_browsers` entry or a role bundle such as `marketing` already selects one. A fresh unattended run without `--preset` installs every skill but does not write a saved `preset:`; pass `--preset all` to persist that choice.

---

## Method 2: manual install via bunx

```bash
bunx oh-my-agent@latest
```

This launches the interactive installer without the dependency bootstrap. You need bun already installed.

The installer asks for an install preset first, then lets you adjust each value it seeds. Role bundles are defined in `cli/platform/install-presets.ts`; the legacy skill-only presets are defined in `PRESETS` in `cli/constants/skill-data.ts`. The two layers share only one `--preset` name, `all`, which names the same every-skill list in both layers:

### Presets

Pick the preset that matches the work the repository needs. Skill names below drop the `oma-` prefix.

**Role install presets** answer several prompts at once: they seed the skill list, the DevTools browser MCP selection, and the code-intelligence provider, and they carry the new-skill policy that `oma update` applies later. Each seeded value stays individually overridable at its own prompt (or with its provider flag) in interactive mode; a saved provider or browser choice still wins over the seed on reinstall.

| Preset | Choose it when the project is | Skills included | Browser MCP seed | Code intelligence | New skills on update |
|--------|-------------------------------|-----------------|------------------|-------------------|----------------------|
| **all** | Any project, or you want every workflow to work out of the box | Every skill in the registry (33) | Default prompt (Aside pre-selected interactively; none unattended unless saved) | Serena | Kept (`--with-new-skills` behavior) |
| **engineer** | A software repository: implementation, review, debugging, infrastructure, and repo workflow | architecture, backend, brainstorm, db, debug, design, dev-workflow, docs, explanation, frontend, mobile, observability, orchestration, pm, qa, refactor, scm, search, security, tf-infra, unslop (21) | Default prompt | Serena | Not auto-installed; pass `--with-new-skills` to add them |
| **researcher** | Literature, market, or document research and academic writing | academic-writing, explanation, hwp, market, pdf, scholar, scm, search, translation (9) | None seeded (a saved selection still wins) | Serena | Not auto-installed; pass `--with-new-skills` to add them |
| **marketing** | Market research, visual design, content production, and decks | design, image, market, pm, scm, slide, translation, unslop, video, voice (10) | Chrome DevTools seeded (a saved selection still wins) | Serena | Not auto-installed; pass `--with-new-skills` to add them |

A role bundle chosen in the interactive prompt or with `--preset all|engineer|researcher|marketing` is saved as top-level `preset:` in `.agents/oma-config.yaml`. It is re-applied by `oma update` (which reads its new-skill policy) and by `oma update mcp` (which re-applies its browser seed when no saved browser selection exists); pass `--preset <name>` to `oma update` or `oma update mcp` to override and persist a different bundle. On a non-interactive reinstall the saved bundle is reused. A fresh non-interactive run with no saved bundle installs every skill but does not write `preset:`; pass `--preset all` to persist it.

**Legacy skill-only presets** remain accepted by `--preset` for existing scripts. They select only the skill axis: they do not seed a browser MCP, a code-intelligence provider, or a new-skill policy, and they are not saved as `preset:`. Shared files, agents, workflows, hooks, and provider setup otherwise still follow the runtime installer, and reinstalling with a smaller preset retains previously installed skills.

| Preset | Choose it when the project is | Skills included | Count |
|--------|-------------------------------|-----------------|-------|
| **fullstack** | Web and mobile clients with a backend and Terraform infrastructure | architecture, brainstorm, design, frontend, unslop, backend, mobile, db, pm, qa, orchestration, debug, scm, tf-infra, dev-workflow | 15 |
| **fullstack-web** | A web frontend with a backend and database | architecture, brainstorm, design, frontend, unslop, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 13 |
| **fullstack-mobile** | A mobile app with a backend and database | architecture, brainstorm, design, mobile, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 12 |
| **frontend** | A web UI only | architecture, brainstorm, design, frontend, unslop, pm, qa, orchestration, debug, scm | 10 |
| **backend** | An API or service with a database | architecture, brainstorm, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 10 |
| **mobile** | A mobile app only | architecture, brainstorm, mobile, pm, qa, orchestration, debug, scm | 8 |
| **devops** | Infrastructure, CI/CD, and observability work | architecture, brainstorm, tf-infra, dev-workflow, observability, pm, qa, orchestration, debug, scm | 10 |
| **security** | Security scanning, code review, and remediation | security, architecture, qa, debug, refactor, scm | 6 |
| **research** | Papers, market research, and PDF/HWP/Office conversion | scholar, market, pdf, hwp, academic-writing, search, translation, scm | 8 |
| **content** | Design assets, images, voice, and written content | design, image, voice, academic-writing, translation, unslop, scm | 7 |

Presets are skill bundles; they do not create one subagent definition per skill. The `all` preset expands from the live skill registry, so the list can grow with the repository. The curated role bundles and the legacy domain presets include only the skills for that focus.

Choose a preset from the command line:

```bash
oma install --preset engineer --yes
oma install --preset researcher --yes
oma install --preset marketing --yes
oma install --preset frontend --yes # legacy skill-only preset
```

`--preset` uses the role-bundle and legacy names in the tables above and takes priority over the interactive preset and skill prompts and the non-interactive `all` default. An unknown name is rejected before installation begins. Omitting the option asks for a preset interactively and keeps the existing selection flow unattended. Custom selection is available only through the interactive menu; `custom` and empty values are not accepted by `--preset`. In interactive mode a role bundle's seeded skills can still be fine-tuned when the installer asks whether to customize them.

After installation, read the selected-skill list and workflow availability
report. A workflow is exposed only when its required skill manifests have valid
names and descriptions. Existing retained skills can satisfy those requirements.
Conditional references are reported separately and do not expand the selected
preset. This check covers manifests; tools, providers, credentials, and execution
still need their own checks.

### Workflows that need skills outside a preset

Every preset copies the workflow and agent definitions. Commands and prompts are
exposed only for workflows whose required skills are available. For example, a
fresh frontend installation leaves `/docs` unavailable because it lacks
`oma-docs`, while `/work` and `/ultrawork` are
available: the preset's PM, QA, and orchestration skills satisfy their entry
requirements. The role bundles follow the same rule: a fresh `engineer`
installation satisfies `/docs`, `/explain`, and `/security`, a fresh
`researcher` installation satisfies `/explain` but not `/plan` or `/review`
(it has neither PM nor QA), and a fresh `marketing` installation satisfies
`/video` and `/plan` but not `/review`. The installer reports the missing
skill without switching to `all`.

| Workflow | Required entry skills | Presets that include them |
|----------|-------------|-------------------------|
| `/oma-mode` | none | every preset |
| `/work`, `/ultrawork` | oma-pm, oma-qa | all, engineer, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops |
| `/docs` | oma-docs | all, engineer |
| `/explain` | oma-explanation | all, engineer, researcher |
| `/security` | oma-security | all, engineer, security |
| `/recap` | oma-recap | all |
| `/video` | oma-video | all, marketing |
| `/design` | oma-design | all, engineer, marketing, fullstack, fullstack-web, fullstack-mobile, frontend, content |
| `/architecture` | oma-architecture | all, engineer, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops, security |
| `/plan` | oma-pm | all, engineer, marketing, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops |
| `/review` | oma-qa | all, engineer, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops, security |
| `/scm` | oma-scm | every preset |

Branch-specific references remain advisory. For example, `/convert` chooses PDF,
HWP, or video tools after inspecting its input; `/oma-mode` and `/ultrawork` can need
`oma-refactor` for a refactoring branch. These references are not unconditional
entry requirements.

Run `oma doctor` to diagnose missing or invalid manifests. To add a missing skill,
run `oma install` and choose **Select individually**. After repairing a manifest,
run `oma link` to refresh workflow exposure; reinstalling also refreshes it. Use
the matching `--global` scope for an OMA global installation. Existing user
commands are retained when unavailable OMA commands are removed.

### Domain plugins

Claude Code marketplace users can choose a domain entry after adding the
`oh-my-agent` marketplace:

```bash
claude plugin install oma-frontend@oh-my-agent
# Alternatives: oma-security@oh-my-agent, oma-research@oh-my-agent
```

The domain entries contain the frontend, security, or research skills and a
matching native agent selection. Each also has a command for every workflow those skills can run, such as `/oma-security:security`. Their session bootstrap passes that preset to
the runtime installer. Shared runtime setup and existing installed skills follow
the installer behavior described above. The `oma` entry retains the full plugin.
The same domain roots are declared in the generated Codex marketplace catalog
and in the Grok Build and ZCode catalogs. Antigravity CLI (`agy plugin install
./antigravity-plugin` on the emitted tree or the `oma-antigravity-plugin.tar.gz`
release asset), Grok Build CLI, ZCode, and Kimi Code (`/plugins install`)
each read their own generated manifest; see
[Claude-compatible plugin hosts](../guide/vendor-capabilities.md#claude-compatible-plugin-hosts)
for the exact steps per host.

The pinned host CI jobs register the local marketplace on fresh runners, install
domain entries, and inspect the resulting inventory. These checks run without
model calls. Runtime credentials, external providers, and a successful first
task still need their own verification. Release checks also require both
manifests in every domain root to match the CLI version and have a Release Please
version updater.

The shared resources (`_shared/`) are always installed regardless of preset. This includes core routing, context loading, the result contract, and memory protocol.

### What gets created

After installation, your project will contain:

```text
.agents/
├── oma-config.yaml          # Your preferences
├── mcp.json                 # MCP server configuration
├── skills/
│   ├── _shared/             # Shared resources (always installed)
│   │   ├── core/            # skill-routing, context-loading, etc.
│   │   ├── runtime/         # memory-protocol, result-contract
│   │   └── conditional/     # experiments, diagram-engine, etc.
│   ├── oma-frontend/        # Per preset
│   │   ├── SKILL.md
│   │   └── resources/
│   └── ...                  # Other selected skills
├── workflows/               # Workflow definitions (all 20, every preset)
├── agents/                  # Subagent definitions (all 12, every preset)
├── hooks/                   # Hook sources (core/, variants/)
├── rules/                   # Project rules
├── results/                 # Plans and agent results (populated by workflows)
└── state/                   # Persistent workflow and coordination state
    └── memories/            # Runtime coordination state

.claude/
├── settings.json            # Vendor settings, when Claude Code is selected
├── hooks/
│   ├── oma-hook.sh          # Generated wrapper for the in-process hook chain
│   └── hud.ts               # Optional [OMA] statusline indicator
├── skills/                  # Symlinks → .agents/skills/
└── agents/                  # Generated native subagent files, when supported
```

The installer only creates vendor directories for the hosts you select. Hook source remains in `.agents/hooks/core/`; generated vendor files are integration outputs. Serena may also use a legacy `.serena/memories/` directory in older projects.

---

## Method 3: global install

For CLI-level usage (agent spawning, diagnostics), install oh-my-agent globally:

:::note
This section installs the `oma` command. It is not the same as `oma install --global`, which installs skills, workflows, and rules into the OMA global home (`~/.oma/.agents/`) for every project. See [Global Install](../guide/global-install.md).
:::

### Homebrew (macOS/Linux)

```bash
brew install oh-my-agent
```

### npm / bun global

```bash
bun install --global oh-my-agent
# or
npm install --global oh-my-agent
```

This installs the `oma` command globally, giving you access to all CLI commands from any directory:

```bash
oma doctor # Health check
oma doctor --profile # Show resolved model/CLI per dispatch role
oma agent spawn # Spawn agents from terminal
oma agent status # Check agent status
oma agent review # Code review via an external CLI
oma docs verify # Check documentation references
oma skill audit # Audit skill routing descriptions
oma stats get # Session statistics
oma recap # Conversation history recap across AI tools
oma link # Regenerate vendor-native files from `.agents/` SSOT
oma update # Update installed skills from the registry
oma verify agent <agent-type> # Verify agent output (build/test/scope/secrets)
oma describe # Introspect CLI commands as JSON
oma bridge # Proxy MCP stdio to a shared per-project Serena server
oma memory init # Initialize coordination memory schema
oma auth status # Check CLI auth status
oma search # Mechanical search primitives
oma image # Multi-vendor AI image generation
oma video # Video generation and capture
oma voice # Speech and transcription through a local app
oma slide # Presentation generation and export
```

`oma` is short for `oh-my-agent`. Both work as CLI commands.

---

## AI CLI tool installation

You need at least one AI CLI tool installed. oh-my-agent supports multiple vendors, and you can mix them by using different CLIs for different agents via the agent-CLI mapping.

### Claude Code

```bash
curl -fsSL https://claude.ai/install.sh | bash
# or
npm install --global @anthropic-ai/claude-code
```

Authentication is automatic on first run. Claude Code uses `.claude/` for hooks and settings, with skills symlinked from `.agents/skills/`.

### Codex CLI

```bash
bun install --global @openai/codex
# or
npm install --global @openai/codex
```

After install, run `codex login` to authenticate.

### Qwen CLI

```bash
bun install --global @qwen-code/qwen-code
```

After install, run `/auth` inside the CLI to authenticate.

### Antigravity CLI (`agy`)

```bash
curl -fsSL https://antigravity.google/cli/install.sh | bash
```

Authentication is handled by `agy` on first run. The binary is `agy`. For headless environments, set the `ANTIGRAVITY_API_KEY` environment variable instead. `oma doctor` reports auth state via `~/.gemini/antigravity-cli/cache/onboarding.json`.

---

## oma-config.yaml

The `oma install` command creates `.agents/oma-config.yaml`. This is the central configuration file for all oh-my-agent behavior:

```yaml
# Required
language: en
model_preset: auto          # follows the current runtime's native model settings

# Optional — date/time preferences
date_format: ISO
timezone: Australia/Sydney  # omit to use the system timezone

# Optional — auto-update the CLI in background
auto_update_cli: true
telemetry: false

# Optional — capability providers (defaults are context7/native/serena/agentmemory)
# providers:
#   docs: context7
#   web: native
#   code_intelligence: serena
#   code_intelligence_guard: block   # deny native Grep/Glob/rg while serena is configured (off to disable)
#   semantic_memory: agentmemory

# Optional — browser DevTools MCP. Omit to preserve the current setup.
# mcp:
#   devtools_browsers: [aside]

# Optional — partial override per agent (object-only, shallow merge)
agents:
  backend: { model: openai/gpt-6.1-terra, effort: high }
  qa:      { model: anthropic/claude-sonnet-5-6 }

# Optional — user-defined model slugs
# models:
#   my-fast:
#     cli: antigravity
#     cli_model: "Gemini 3.8 Flash (Medium)"
#     supports: { thinking: true }
```

### Field reference

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `language` | string | Yes | Response language code. Supports en, ko, ja, zh, es, fr, de, pt, ru, nl, pl. |
| `model_preset` | string | Yes | Active [model preset](./glossary.md#model-preset) key. `auto` follows the current runtime; fixed keys include `free`, `antigravity`, `claude`, `codex`, `qwen`, `cursor`, `kiro`, and `mixed`. See [Per-Agent Models](../guide/per-agent-models.md). |
| `preset` | string | No | Saved role install preset (`all`, `engineer`, `researcher`, or `marketing`) chosen at install time. `oma update` re-applies its new-skill policy and `oma update mcp` its browser seed; pass `--preset` to either command to override and persist a new bundle. See [Presets](#presets). This is distinct from `model_preset`. |
| `agents` | map | No | Per-role model overrides; `agents.default` holds `cli` (read by `oma agent spawn` only: the vendor to spawn when the runtime is unknown) plus default `effort`, `thinking`, and `memory`. |
| `providers` | map | No | Capability providers: `code_intelligence` (`serena` or `gortex`), `code_intelligence_guard` (`block` or `off`), `docs` (`context7`), `web` (`native` or `brave`), and `semantic_memory` (`agentmemory`, `honcho`, or `none`); their credential sections (`brave`, `exa`, `honcho`); and named LLM providers such as `free` (the FreeLLMAPI gateway used by `model_preset: free`). Keep API keys in environment variables. |
| `date_format` | string | No | Timestamp format (`ISO`, `US`, `EU`). Default: `ISO`. |
| `timezone` | string | No | Timezone identifier (for example, `Asia/Seoul`). Omitted values use the host system timezone. |
| `auto_update_cli` | boolean | No | Whether `oma update` also updates the CLI. The command waits for the package manager and checks which version PATH selects. Default: `true` (opt out with `false`). If the CLI is older than the project's assets, `oma update` updates the CLI first and asks you to run it again; if it cannot, it stops without changing the assets. |
| `telemetry` | boolean | No | Vendor telemetry opt-in. Default: `false`. |
| `agents` | map | No | Partial per-agent overrides (object-only `AgentSpec`). Shallow-merged over preset defaults. |
| `models` | map | No | User-defined model slugs, formerly in `models.yaml`. |
| `mcp.devtools_browsers` | list | No | Browsers for DevTools MCP: `aside`, `chrome`, `ego`, or `firefox`. Omitted preserves the existing setup; `[]` explicitly disables the browser server. |
| `serena.mode` | string | No | `bridge` shares a project Serena server and is the default; `stdio` opts into one process per session. |
| `serena.auto_update` | boolean | No | Whether `oma update` upgrades Serena. Default: `true`. |

> **Configuration format:** OMA reads shared settings from `.agents/oma-config.yaml`. Use `.agents/oma-config.local.yaml` for overrides on your machine. Install, link and update add this path to `.gitignore`. A malformed local file stops configuration loading. `OMA_MODEL_PRESET` overrides the file value for the current process.

### Vendor resolution

When spawning an agent, the CLI resolves settings in two steps: `agents.<id>`, then the runtime (`model_preset: auto`) or the selected built-in preset's entry for the role. A role the preset does not list follows the runtime. With `model_preset: auto`, the current runtime's native configuration supplies the model; an unknown runtime falls back to `agents.default.cli`. See [Per-Agent Models](../guide/per-agent-models.md) for the full matrix.

---

## Verification: `oma doctor`

After installation and setup, verify everything is working:

```bash
oma doctor
```

This command checks:
- The selected host CLI is installed and accessible; optional tools are reported separately
- Configured MCP server entries are valid (for example, Serena, Gortex, Context7, or DevTools)
- Skill files exist with valid SKILL.md frontmatter
- Symlinks and hook scripts point to valid targets
- Hooks are properly configured in vendor settings files
- Selected code-intelligence and memory providers are reachable (with Gortex, also whether the current project is in the daemon's tracked set)
- `oma-config.yaml` is valid with required fields

If anything is wrong, `oma doctor` identifies the missing or invalid item and separates first-task blockers from optional integration warnings.

To inspect the resolved model and CLI for every agent, run:

```bash
oma doctor --profile
```

See [Per-Agent Models](../guide/per-agent-models.md) for the full matrix and migration details.

---

## Updating

### CLI update

```bash
oma update
```

This updates the global oh-my-agent CLI to the latest version.

### Project skills update

Skills and workflows within a project can be updated via the GitHub Action (`action/`) for automated updates, or manually by re-running the installer:

```bash
bunx oh-my-agent@latest
```

The installer detects existing installations and offers to update while preserving your `oma-config.yaml` and any custom configuration.

---

## What is next

Open your project in the selected AI IDE or CLI and start using oh-my-agent. Skill routing depends on the host; enabled hooks can detect workflows. Try:

```text
"Build a login form with email validation using Tailwind CSS"
```

Or use a workflow command:

```text
/plan authentication feature with JWT and refresh tokens
```

See the [Usage Guide](/docs/guide/usage) for detailed examples, or learn about [Agents](/docs/core-concepts/agents) to understand what each specialist does. If the install or a hook does not behave as expected, see [Troubleshooting](../guide/troubleshooting.md).
