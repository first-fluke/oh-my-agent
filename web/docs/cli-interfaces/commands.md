---
title: "CLI Commands"
description: Complete reference for every oh-my-agent CLI command, covering syntax, options, examples, organized by category.
---

# CLI Commands

After installing globally (`bun install --global oh-my-agent`), use `oma` or `oh-my-agent`. For one-time use without installing, run `npx oh-my-agent`.

The environment variable `OH_MY_AG_OUTPUT_FORMAT` can be set to `json` to make JSON the default output on commands that use the shared `--json` / `--output` options. An explicit `--output text` still wins.

If a command fails with `Unknown command`, `Unexpected argument`, or `Removed option`, see [Removed spellings](#aliases) on this page; for installation, hook, and runtime problems, see [Troubleshooting](../guide/troubleshooting.md).

## Start with a task

Choose the smallest command that answers the question you have. Each command below prints a path or report that you can inspect before moving to the next step.

| Task | Start here | Expected result |
|:-----|:-----------|:----------------|
| Install or repair a project | `oma install` then `oma doctor` | Installed resources and a health report; use `oma doctor --profile` when model resolution is the question. |
| Find a command or option from an agent | `oma describe` or `oma describe "image generate"` | JSON describing arguments, options, and nested commands. |
| Generate an image | `oma image generate "<prompt>" --output json` | Image paths and a manifest under `.agents/results/images/`. |
| Plan or render video | `oma video generate "<brief>" --dry-run` | A run directory with planning artifacts; compose and render only after the composition is authored. |
| Speak or transcribe audio | `oma voice say "<text>" --profile <name>` or `oma voice transcribe <file>` | A WAV file or a Markdown transcript, each with a manifest, under `.agents/results/voice/`. |
| Make an interactive code explainer | `/explain` | A validated self-contained HTML artifact under `.agents/results/explain/`. |
| Validate an HTML explainer | `oma explain validate <file>` | Deterministic self-contained HTML check. |
| Research community signals | `oma market detect-trap "<topic>"` | A preflight result; continue with `oma market resolve --output json` and the upstream run only when it passes. |
| Convert or inspect a paper | `oma scholar search "<query>"` | Search results from Knows, OpenAlex, or Semantic Scholar; fetch a sidecar with `oma scholar get`. |
| Build a slide deck | `oma slide create --output-dir <dir>` | A working directory that can be authored, validated, bundled, and exported. |
| Review documentation drift | `oma docs verify --json` | A structured broken-reference report and regenerated reference index. |
| Schedule a recurring agent | `oma schedule create backend "<task>" --every 2h --dry-run` | The resolved cron expression; nothing is registered until you rerun without `--dry-run`. |
| Check skill quality | `oma skill lint` or `oma skill audit` | Offline reports; see [Choosing a skill command](#choosing-a-skill-command) before any command that calls models. |

The canonical names below come from `oma describe`. Only these space-separated paths are accepted: older spellings such as `slide new`, `slide viewer`, `image list-vendors`, `video list-providers`, colon forms such as `agent:spawn`, and the short names `viz`, `s`, and `img` fail with `Unknown command` or `Unexpected argument`. See [Aliases and removed spellings](#aliases).

## Current command surface

Use each family’s `--help` or `oma describe <path>` for the exact argument grammar; [CLI Options](./options.md) lists the registry flags for every command path.

| Family | Registered paths |
|:-------|:-----------------|
| `install` | `install` |
| `describe` | `describe` |
| `uninstall` | `uninstall` |
| `update` | `update`, `update mcp` |
| `link` | `link` |
| `intel` | `intel`, `intel suggest` |
| `market` | `market`, `market detect-trap`, `market resolve`, `market update`, `market run` |
| `doctor` | `doctor` |
| `profile` | `profile`, `profile list`, `profile show`, `profile create`, `profile use`, `profile run` |
| `home` | `home`, `home migrate` |
| `retro` | `retro` |
| `code` | `code`, `code hotspots` |
| `recap` | `recap` |
| `docs` | `docs`, `docs migrate`, `docs verify`, `docs sync`, `docs i18n`, `docs lint` |
| `emit` | `emit` |
| `cleanup` | `cleanup` |
| `bridge` | `bridge` |
| `verify` | `verify`, `verify agent`, `verify judge`, `verify reviews` |
| `vault` | `vault`, `vault store`, `vault get`, `vault list`, `vault delete` |
| `star` | `star` |
| `visualize` | `visualize` |
| `search` | `search`, `search providers`, `search web`, `search fetch`, `search meta`, `search media`, `search archive`, `search trust`, `search code`, `search doctor`, `search api`, `search api fetch`, `search api search`, `search rss`, `search rss fetch`, `search rss google` |
| `slide` | `slide`, `slide validate`, `slide bundle`, `slide edit`, `slide doctor`, `slide create`, `slide preview`, `slide export`, `slide export pdf`, `slide export png`, `slide export pptx`, `slide import`, `slide import pptx`, `slide asset`, `slide asset fetch-video`, `slide style`, `slide style list`, `slide style preview`, `slide style get` |
| `scholar` | `scholar`, `scholar search`, `scholar resolve`, `scholar get`, `scholar cite`, `scholar lint` |
| `image` | `image`, `image generate`, `image edit`, `image doctor`, `image vendor`, `image vendor list` |
| `video` | `video`, `video generate`, `video doctor`, `video compose`, `video render`, `video provider`, `video provider list` |
| `voice` | `voice`, `voice say`, `voice transcribe` |
| `serena` | `serena`, `serena check`, `serena setup`, `serena handshake`, `serena reap`, `serena daemon`, `serena daemon gc`, `serena reaper`, `serena reaper enable`, `serena reaper disable` |
| `explain` | `explain`, `explain render`, `explain lint`, `explain patch`, `explain components`, `explain validate` |
| `help` | `help` |
| `version` | `version` |
| `auth` | `auth`, `auth status` |
| `hook` | `hook`, `hook run`, `hook probe` |
| `state` | `state`, `state emit`, `state migrate`, `state get`, `state list`, `state repair`, `state verify`, `state decisions`, `state decisions list`, `state inject-log`, `state inject-log list`, `state inject-log get`, `state summary`, `state sync-views`, `state trajectory`, `state activate`, `state archive`, `state purge` |
| `goal` | `goal`, `goal set`, `goal status`, `goal cycle` |
| `run` | `run`, `run worktrees`, `run merge` |
| `stack` | `stack`, `stack detect` |
| `stats` | `stats`, `stats get`, `stats reset` |
| `agent` | `agent`, `agent board`, `agent context`, `agent resume`, `agent begin`, `agent verify`, `agent finish`, `agent spawn`, `agent status`, `agent batch`, `agent review` |
| `model` | `model`, `model check`, `model probe`, `model propose` |
| `memory` | `memory`, `memory keys`, `memory init`, `memory setup`, `memory daemon`, `memory daemon status`, `memory daemon start`, `memory daemon stop`, `memory daemon restart`, `memory service`, `memory service install`, `memory service uninstall`, `memory status`, `memory retry`, `memory retry drain`, `memory import`, `memory maintain`, `memory maintain backup`, `memory maintain prune`, `memory maintain vacuum`, `memory gc`, `memory upgrade` |
| `skill` | `skill`, `skill audit`, `skill lint`, `skill eval` |
| `schedule` | `schedule`, `schedule create`, `schedule list`, `schedule delete`, `schedule run`, `schedule sync` |

Other OMA processes call a few internal entry points (`hook script`, `hook cli-update`, `schedule inspect`). They still run, but help and `oma describe` hide them; you do not need them by hand.

When a command delegates its remaining arguments to another tool, the registry intentionally leaves its options open. This applies to `market run` and `profile run`; read the resolved upstream help before running a mutating or networked operation.

---

## Setup & installation

### install

`oma` with no arguments launches the interactive runtime installer. `oma install`
is the explicit form and accepts an install preset plus provider-selection options.
For temporary instruction loading for one task, use [Choose a setup](../getting-started/choose-setup.md).

```bash
oma
oma install
oma install --preset frontend --yes
oma install --web-search native --code-intelligence gortex --semantic-memory agentmemory
```

| Option | Accepted values |
|:-------|:----------------|
| `--preset <name>` | A role install preset (`all`, `engineer`, `researcher`, or `marketing`) or a legacy skill-only preset (`frontend`, `research`, `fullstack`, and the other [named skill presets](../getting-started/installation.md#presets)). Individual Custom selection uses the interactive menu. |
| `--web-search <provider>` | `native`, `brave` |
| `--code-intelligence <provider>` | `serena`, `gortex` |
| `--semantic-memory <provider>` | `agentmemory`, `honcho`, `none` |
| `--honcho-url <url>` | Honcho API origin (new connection default: `http://127.0.0.1:8000`) |
| `--honcho-workspace <id>` | Honcho workspace ID (new connection default: `oma`) |

`--web-search`, `--code-intelligence`, and `--semantic-memory` retain the saved provider choice when omitted. `--honcho-url` and `--honcho-workspace` configure a new Honcho connection when that provider is selected. The root `-y, --yes` flag skips prompts and uses defaults; `--global` targets `$OMA_HOME/.agents/` (default `~/.oma/.agents/`). Project installation stays at `<cwd>/.agents/` even when `OMA_HOME` is set.

`--preset` takes priority over the interactive preset prompt and unattended
`all` default. Unknown names, empty values, and `custom` are rejected before
installation. A role bundle seeds the skill list, the DevTools browser MCP
selection, and the code-intelligence provider, and is saved as top-level
`preset:` in `.agents/oma-config.yaml`; each seeded value can still be changed
at its own prompt. A legacy skill-only name selects only skill content.
Neither layer filters shared files, workflow/agent definitions, or hooks, and
both retain other installed skills. [Workflow dependencies](../getting-started/installation.md#workflows-that-need-skills-outside-a-preset)
can therefore differ from the selected bundle.

**What it does:**
1. Checks for legacy `.agent/` directory and migrates to `.agents/` if found.
2. In interactive mode, detects other agent tools and asks whether to uninstall them (default: keep). `--yes`, `OMA_YES`, and CI installations keep them; `oma update` does not offer removal.
3. Uses `--preset` when supplied; otherwise asks for an install preset first in interactive mode (its seeded skills can be fine-tuned, or replaced through Custom selection) and reuses the saved `preset:` on an unattended reinstall. A fresh unattended setup without `--preset` installs every skill.
4. If backend is selected, prompts for language variant (Python, Node.js, Rust, Other).
5. Asks about GitHub Copilot symlinks.
6. Downloads the latest tarball from the registry.
7. Installs shared resources, workflows, configs, and selected skills.
8. Installs vendor adaptations for selected vendors. See [installation effects](../getting-started/installation.md#what-the-installer-also-does-by-default) for project and HOME-level changes.
9. Creates CLI symlinks.
10. Offers recommended **global** git config (opt-in confirm):
    - `rerere.enabled=true` — multi-agent merge conflict reuse
    - `init.defaultBranch=main` — consistent default branch for new repos
    - Skipped entirely under `--yes` / CI (prints manual fix hints instead)
11. Offers to configure MCP where applicable.
12. Prompts for GitHub star if `gh` is authenticated.

The final summary lists selected skills and checks referenced skill manifests
using the files actually present, including retained skills and conditional
branches. It reports missing or unreadable workflow/agent skill references and
points to the doctor command for that install root. This is static manifest
coverage; resource contents, tools, providers, and execution are not verified.

**Example:**
```bash
cd /path/to/my-project
oma install --preset frontend
# Confirm the remaining runtime and provider choices
```

### doctor

Health check for CLI installations, MCP configs, and skill status.

```text
oma doctor [--json] [--output <format>] [--profile]
```

**Options:**

| Flag | Description |
|:-----|:-----------|
| `--json` | Output as JSON. The command exits `1` when the report's `issues` count is above zero. |
| `--output <format>` | Output format (`text` or `json`) |
| `--profile` | Show profile health matrix. Displays the resolved model slug, CLI, and auth status per agent from the active `model_preset` and `agents:` overrides. See [Per-Agent Models](../guide/per-agent-models.md). |

**What it checks:**
- CLI installations: `claude`, `codex`, `qwen`, `agy`, `grok`, `kiro-cli`, `kimi`, and `pi` (version and path). A missing CLI counts as an issue only when `vendors:` in `oma-config.yaml` lists it.
- Authentication status for each CLI.
- MCP configuration for each installed CLI: the first file the host reads, project before user, that names a server.
- Installed skills: which skills are present and their status.
- Memory store directory: `.agents/state/memories/` existence and file count (older projects fall back to the legacy `.serena/memories/` path).
- Dual install markers (project vs global) and related warnings.
- Recommended **global** git config (`gitRecommended` in JSON):
  - `rerere.enabled=true`
  - `init.defaultBranch=main`
  - Each mismatch counts toward the issue total (`issues` in JSON)
- Project vendor context file (`AGENTS.md` OMA block when Codex, Qwen, or Claude Code ≥ 2.1.277 is installed).
- AgentMemory, state/hooks health, Serena reaper diagnostics, and related issue counters.
- Dangling vendor wrappers (`danglingWrappers` in JSON): links and generated wrapper files that oma wrote into a vendor folder, for a selected vendor or not, whose workflow or skill no longer exists in `.agents/`. The host lists each one as a command that reads a missing file. Each counts toward the issue total, and the report names the command that removes them (`oma link`).
- Retired skills (`retiredSkills` in JSON): skills oma installed that this release no longer ships. They are kept, because nothing on disk shows whether you changed them, and the report prints the command that removes each one. This is a notice and is not counted as an issue.
- Skills listed twice (`pluginDuplicates` in JSON): the oh-my-agent plugin of Claude Code or Codex is on while `oma install` gave the same skills to the project or to you. The report names the skills and how to turn the plugin off for this project. Nothing is switched off, and this is not counted as an issue.
- Reports in Codex (`codexReports` in JSON): the project uses Codex, but your Codex configuration keeps `.agents/results` and `.agents/state` read-only. The report names the page with the setting, [Codex Permissions](../guide/codex-permissions.md). This is not counted as an issue.

**Auto-repair:** If missing skills are detected, `doctor` offers to install them interactively. If recommended git config is missing or wrong, it offers the same opt-in global fixes used by install/update. Without a terminal, or with `CI=true` or `OMA_YES=1`, it asks nothing and reports these findings with the command that fixes each one.

**Examples:**
```bash
# Interactive text output
oma doctor

# JSON output for CI pipelines
oma doctor --json

# Pipe to jq for specific checks
oma doctor --json | jq '.clis[] | select(.installed == false)'

# Inspect the profile resolution matrix
oma doctor --profile
```

### update

Update skills to the latest version from the registry.

```text
oma update [-f, --force] [--with-new-skills] [--ci] [-y, --yes] [--all] [--vendor <vendors>] [--preset <name>]
```

**Options:**

| Flag | Description |
|:-----|:-----------|
| `-f, --force` | Overwrite user-customized config files (`oma-config.yaml`, `mcp.json`) |
| `--with-new-skills` | Install skills that are new in this release; without it, the saved install preset decides (`all` keeps new skills, the curated role bundles do not), otherwise only skills already installed are refreshed. |
| `--ci` | Run in non-interactive CI mode (skip prompts, plain text output) |
| `-y, --yes` | Skip prompts. Vendor scope is unchanged: only existing vendor directories are updated unless `--all` or `--vendor` is provided. |
| `--allow-downgrade` | Replace newer installed assets with this older CLI's release. Without it, `oma update` first updates the CLI and stops, or exits with an error and the command to run, without writing any assets (an interactive run may ask instead). |
| `--all` | Create/update all supported project-scoped vendors. |
| `--vendor <vendors>` | Create/update specific vendors. Accepts a comma-separated list such as `claude,qwen`. |
| `--preset <name>` | Install preset to re-apply and persist (`all`, `engineer`, `researcher`, or `marketing`). Without it, the saved `preset:` decides the new-skill policy. Also accepted as `oma update mcp --preset <name>`, where it re-applies the bundle's browser seed. |

**What it does:**
1. Takes the running CLI's version as the release to install (`bunx oh-my-agent@25.9.0 update` installs 25.9.0).
2. Compares with the local version in `.agents/skills/_version.json`.
3. If already up to date, exits.
4. Downloads that release's `agent-skills.tar.gz` asset and verifies its checksum before extracting it. A release without the asset stops the run.
5. Preserves user-customized files (unless `--force`).
6. Copies new files over `.agents/`.
7. Restores preserved files.
8. Updates vendor adaptations and refreshes symlinks. By default this only touches vendor directories that already exist in the project. The same step removes oma's wrappers whose workflow or skill no longer exists in `.agents/`, in every vendor folder, including vendors that are not selected and the retired `.gemini/` folder. This cleanup also runs when the install is already up to date.
9. Offers recommended **global** git config (same opt-in as install: `rerere.enabled`, `init.defaultBranch`). Skipped under `--yes` / `--ci` and without a terminal.

**Examples:**
```bash
# Standard update (preserves config)
oma update

# Force update (resets all config to defaults)
oma update --force

# CI mode (no prompts, no spinners)
oma update --ci

# CI mode with force
oma update --ci --force

# Update existing vendors without prompts
oma update --yes

# Create/update every supported project-scoped vendor
oma update --all

# Create/update only Claude and Qwen integrations
oma update --vendor claude,qwen

# Also refresh browser MCP selections
oma update mcp --ci
```

`oma update mcp` has its own `--yes`, `--ci`, `--all`, `--vendor <vendors>`, and `--preset <name>` options. It selects supported browser MCP servers (Aside, Chrome DevTools, or Firefox DevTools), or the ego lite CLI, for the chosen project-scoped vendors.

### uninstall

Preview or remove files owned by OMA from the selected install root:

```bash
oma uninstall --dry-run
oma uninstall --yes
```

`--dry-run` lists removals without changing files. `--yes` skips the confirmation prompt. The command preserves `oma-config.yaml`, `mcp.json`, and the skills, agents, workflows, and rules you wrote.

In the host folders it removes OMA's hooks, plugins, generated agents and rules, MCP entries that start `oma`, and the OMA block in `AGENTS.md`. Your own entries in the same files stay; the preview marks such files with `~`. Other settings OMA added, such as permissions, `env`, browser MCP servers, `.gitignore` lines, and `.githooks/`, also stay.

The AgentMemory service, the Serena cleanup timer, and the Serena reaper serve every project on the machine, so only `oma uninstall --global` removes them.

If the preview includes a file you still need, stop and keep the dry-run output for review.

### link

Regenerate vendor-native files from the `.agents/` source of truth without reinstalling.

```text
oma link [vendors...] [--dry-run] [--global]
```

`--dry-run` previews what would be written without changing files.

**Examples:**

```bash
# Preview the files link would write
oma link --dry-run

# Regenerate all configured vendors
oma link

# Regenerate only Claude and Codex files
oma link claude codex

# Regenerate the global install (~/.oma/.agents/) from any directory
oma link opencode --global
```

Without `--global`, link targets `<cwd>/.agents/`; with it, `~/.oma/.agents/` (or `$OMA_HOME/.agents/`). `OMA_HOME` does not change the project target. See [Global install](../guide/global-install.md).

**What it does:**
1. Rebuilds vendor-native agent files from `.agents/agents/`
2. Refreshes hooks and local settings for the selected vendors
3. Regenerates the `AGENTS.md` integration block for every configured vendor, Claude Code included. `CLAUDE.md` and `GEMINI.md` are never created or given an OMA block. Claude Code ≥ 2.1.277 reads `AGENTS.md` natively but ignores it whenever a `CLAUDE.md` exists, so when a user-owned `CLAUDE.md` is present link appends a single `@AGENTS.md` import line; `oma update` also strips the legacy `CLAUDE.md` OMA block once that version is detected
4. Links skills and workflows into the skill folder of each vendor and creates the folder when it is missing; a folder in your HOME (Antigravity, Hermes, Kimi) is created only for a vendor that `vendors` lists.
5. Removes oma's dangling wrappers from every vendor folder, not only the vendors being linked: links into `.agents/` and generated wrapper files whose workflow or skill no longer exists. A file you wrote or changed is kept. `--dry-run` lists what would be removed.
6. Writes each server with an address (`url`) from `.agents/mcp.json` into the MCP file of every vendor, in the form that vendor expects, and prints where you sign in to it. A vendor keeps a server it already has under that name; Cursor and Antigravity follow the shared file. A server whose headers or address hold a key or a reference goes to no further vendor; link names the vendors that lack it

Use this after editing `.agents/agents/`, `.agents/workflows/`, `.agents/rules/`, `.agents/mcp.json`, or hook definitions.

**Model behavior:**
- Same-vendor native dispatch uses the model defined in the generated vendor agent file.
- External fallback dispatch uses each vendor's `default_model` from `.agents/skills/oma-orchestration/config/cli-config.yaml`.

**Dispatch behavior:**
- If the target vendor matches the current runtime and that runtime supports native role agents, OMA uses native dispatch.
- Otherwise OMA falls back to `oma agent spawn`.

### Reconfigure an existing install {#setup-workflow}

There is no `/setup` workflow. To change an installed project, rerun `oma install`, or use `oma update mcp` to choose the browser MCP servers. Check per-agent model resolution with `oma doctor --profile`; per-agent model pins live under `agents:` in `.agents/oma-config.yaml` ([Per-Agent Models](../guide/per-agent-models.md)).

---

## Monitoring & metrics

### stats

View productivity metrics.

```text
oma stats get [--json] [--output <format>]
oma stats reset [--json] [--output <format>]
```

**Options:**

| Flag | Description |
|:-----|:-----------|
| `--json` | Output as JSON |
| `--output <format>` | Output format (`text` or `json`) |

**Metrics tracked:**
- Session count
- Skills used (with frequency)
- Tasks completed
- Total session time
- Files changed, lines added, lines removed
- Last updated timestamp

**Cost telemetry** (aggregated across every `session-cost-*.md` file under `.agents/state/memories/`):
- Recorded tokens, with actual native usage distinguished from prompt-length estimates
- Total spawns
- Reserved spawns and runs with partial native usage coverage
- Estimated USD using a per-vendor rate table; this estimate is separate from actual token counts
- Per-vendor breakdown (tokens · spawns · USD)

The USD estimate is not a billing-accurate amount. Configure `session.quota_cap` in `.agents/oma-config.yaml` to block the next spawn when recorded token usage or spawn counts reach a limit. Missing native usage retains an explicit estimate, and running children are not interrupted. See [Session quota caps](../guide/configuration-reference.md#session-quota-caps).

Metrics are stored in `.agents/state/metrics.json`; a legacy `.serena/metrics.json` is read when present. Data is collected from git stats and memory files.

**Examples:**
```bash
# View current metrics
oma stats get

# JSON output
oma stats get --json

# Reset all metrics
oma stats reset
```

### recap

Recap AI tool conversation history across Claude, Codex, Antigravity, Qwen, Cursor, and Grok sessions.

```text
oma recap [--window <period>] [--date <date>] [--since <date>] [--until <date>] [--tool <tools>] [--top <n>] [--sort <metric>] [--mermaid] [--graph] [--json] [--output <format>]
```

**Options:**

| Flag | Description | Default |
|:-----|:-----------|:--------|
| `--window <period>` | Time window: `1d`, `3d`, `7d`, `2w`, `30d` | `1d` |
| `--date <date>` | Specific date (`YYYY-MM-DD`); takes precedence over `--window` | |
| `--since <date>` | First day of a period (`YYYY-MM-DD`); cannot be combined with `--window` or `--date` | |
| `--until <date>` | Last day of the period, included (`YYYY-MM-DD`); needs `--since` | today |
| `--tool <tools>` | Comma-separated filter: `grok,claude,codex,qwen,cursor,antigravity` | all |
| `--top <n>` | Show top N projects/topics | |
| `--sort <metric>` | Sort by `count` or `duration` | `count` |
| `--mermaid` | Output as Mermaid Gantt chart | |
| `--graph` | Open interactive graph in the browser | |
| `--json` / `--output <format>` | Machine-readable output | `text` |

**Examples:**

```bash
oma recap                                     # Today (1d)
oma recap --window 7d                         # Past 7 days
oma recap --date 2026-04-20 --tool grok,claude
oma recap --window 7d --mermaid > week.mmd
oma recap --window 30d --graph                # Interactive browser graph
oma recap --since 2026-04-13 --until 2026-04-19  # One week, both days included
```

### retro

Engineering retrospective with metrics and trends.

```text
oma retro [window] [--json] [--output <format>] [--compare]
```

**Arguments:**

| Argument | Description | Default |
|:---------|:-----------|:--------|
| `window` | Time window `<n>h`, `<n>d`, or `<n>w` (for example `24h`, `7d`, `2w`). Months are not accepted; use `30d`. | Last 7 days |

**Options:**

| Flag | Description |
|:-----|:-----------|
| `--json` | Output as JSON |
| `--output <format>` | Output format (`text` or `json`) |
| `--compare` | Compare current window vs prior same-length window |

**What it shows:**
- Tweetable summary (one-line metrics)
- Summary table (commits, files changed, lines added/removed, contributors)
- Trends vs last retro (if previous snapshot exists)
- Contributor leaderboard
- Commit time distribution (hourly histogram)
- Work sessions
- Commit types breakdown (feat, fix, chore, etc.)
- Hotspots (most-changed files)

In a partial clone (`git clone --filter=blob:none`) the line counts are left out (`null` in JSON), because Git would have to download old file contents for them.

**Examples:**
```bash
# Last 7 days (default)
oma retro

# Last 30 days
oma retro 30d

# Last 2 weeks
oma retro 2w

# Compare with previous period
oma retro 7d --compare

# JSON for automation
oma retro 7d --json
```

### code hotspots

Rank the code files that change often and are complex, the first candidates for a refactoring.

```text
oma code hotspots [path] [--limit <n>] [--json] [--output <format>]
```

**Arguments:**

| Argument | Description | Default |
|:---------|:-----------|:--------|
| `path` | Folder whose files are ranked | Current directory |

**Options:**

| Flag | Description |
|:-----|:-----------|
| `--limit <n>` | Number of files to print (default: `30`) |
| `--json` | Output as JSON |
| `--output <format>` | Output format (`text` or `json`) |

**What it shows:** for each file `changes` (commits of the last year), `complexity` (the cyclomatic complexity of all its functions together) and `score` (both multiplied), highest score first. It measures the 300 code files that changed most.

It needs [lizard](https://github.com/terryyin/lizard): `uv tool install lizard` or `pip install lizard`.

**Example:**
```bash
oma code hotspots --limit 4
```

```text
score  changes  complexity  file
12328       67         184  cli/commands/update/run.ts
11250       45         250  cli/__tests__/hooks-keyword-detector.test.ts
10192       49         208  cli/commands/update/update-global.test.ts
10040       20         502  cli/commands/skills/eval.test.ts
```

---

## Global home, sessions, and local profiles

### home migrate

Copy OMA-owned global definitions and runtime metadata into the unified home:

```bash
oma home migrate --dry-run --json
oma home migrate --json
oma schedule sync
```

`OMA_HOME` selects the global storage root, defaulting to `~/.oma`. Definitions
use its `.agents/`; schedules use `schedule/`; Serena and the vault key-name index
use `state/`. Profile storage uses `u/` unless `OMA_STATE_HOME` explicitly selects
a different profile root.

The migration preserves original content, skips identical copies, merges vault
key names, and reports destination conflicts or data in use. Verified OMA-owned
skill directories can be archived under `$OMA_HOME/backup/legacy-global-skills/`
before their old discovery paths become managed links to the migrated copies.
User skills and foreign links stay in place. It does not move vendor
authentication, OS Keychain secrets, or external memory data. Global
install/update run this migration automatically. OS job registration is separate:
run `oma schedule sync` after migration when schedules exist.

### state list

List the current project's OMA workflow sessions. Explicit global discovery
lists sessions across projects within the selected local profile:

```bash
oma state list
oma state list --all-projects --json
oma state list --all-projects --project /path/to/project
oma state list --all-projects --search migration
```

`--all-projects` is read-only. It cannot be combined with session activation or
maintenance. Normal session reads and writes retain their project scope.
Other repositories' legacy sessions must first migrate to home storage before
they appear in the aggregate listing.

### profile

Manage the local storage profiles under `~/.oma/u/<slot>/`. Slots are
non-negative decimal integers; they are separate from model presets and
provider login accounts.

```bash
oma profile list --json
oma profile create 1
oma profile show
eval "$(oma profile use 1 --shell zsh)"
oma profile show
oma profile run 1 -- oma state list --all-projects --json
```

`profile use` prints shell activation; evaluating it sets `OMA_PROFILE` in the
current shell. It does not modify the parent shell when run on its own, change
already-running applications, or save a separate CLI-only default. CLI commands
and vendor hooks started from the activated shell inherit the same profile.
The default is profile `0`; storage follows `OMA_HOME` (default `~/.oma`). An explicit `OMA_STATE_HOME` overrides only profile storage.
`profile run <slot> -- <command> [args...]` selects the profile for only that
command and its children. The separator keeps child options such as `--help`
and `--json` attached to the child command.

---

## Agent management

### agent spawn

Spawn a subagent process.

```text
oma agent spawn <agent-id> <prompt> <session-id> [--vendor <vendor>] [-w <workspace>] [--isolation <mode>]
```

**Arguments:**

| Argument | Required | Description |
|:---------|:---------|:-----------|
| `agent-id` | Yes | Agent type. One of: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore` |
| `prompt` | Yes | Task description. Can be inline text or a path to a file. |
| `session-id` | Yes | Session identifier, such as `20260324-143000` or the `sid` of a workflow run |

**Options:**

| Flag | Description |
|:-----|:-----------|
| `--vendor <vendor>` | CLI vendor override: `antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok`, `pi` |
| `-w, --workspace <path>` | Working directory for the agent. If omitted or `.`, the first usual folder of the role that exists, such as `apps/web`, or else the current directory. |
| `--resumed-from <run-id>` | Link a retry to its preceding run ID. |
| `--task-id <id>` | Task ID from the session plan. Defaults to the agent ID. |
| `--isolation <mode>` | Per-spawn isolation mode. Currently supports `worktree`: creates a fresh git worktree at `${tmpdir}/oma-worktrees/{sessionId}/{agentId}` on branch `oma/{sessionId}/{agentId}` and runs the agent there. The worktree is retained after exit, with the agent's changes uncommitted; the commands to review, commit, merge, or discard them are printed (no auto-merge). |
| `--read-only` | For a reviewer: the agent changes no file, and its last message is saved as its report in `.agents/results/`. `claude`, `codex`, `grok`, and `qwen` start with the options of [`agent review`](#agent-review); that section says what such an agent can do and which version it needs. `pi` starts without its edit and shell tools. Any other vendor needs a `read_only_flag` in its configuration and is refused without one. |
| `--fallback-vendors <vendors>` | Opt in to an ordered, comma-separated chain of up to three configured CLI vendors. Continuation requires a recognized quota/rate-limit/transient failure and a fresh safe-handoff checkpoint. |

**Vendor resolution order:** `--vendor` flag > `agents:` override in `oma-config.yaml` > active `model_preset` agent defaults.

**Prompt resolution:** If the prompt argument is a path to an existing file, the file contents are used as the prompt. Otherwise, the argument is used as inline text. The execution policy, the result contract, and what only that vendor needs are appended automatically.

**Exit codes:**

| Code | Meaning |
|:-----|:--------|
| `0` | The run record finished as `completed`. |
| `3` | The vendor process exited 0, but the run did not finish as a verified `completed` run (for example `partial`, `blocked`, or `failed`), and a `blocker.raised` event with code `spawn.incomplete-result` is recorded. Also returned when a `--fallback-vendors` successor cannot start. Do not treat the spawn as completed. The reasons and the path of the result file are printed. |
| `130` | Interrupted (Ctrl+C or SIGTERM). |
| other | The vendor process itself failed; its exit code is passed through. |

See [Agent results and resume](../guide/agent-results-and-resume.md) for the run record and claim that decide `completed`.

**Examples:**
```bash
# Inline prompt, auto-detect workspace
oma agent spawn backend "Implement /api/users CRUD endpoint" 20260324-143000

# Prompt from file, explicit workspace
oma agent spawn frontend ./prompts/dashboard.md 20260324-143000 -w ./apps/web

# Override vendor to Claude
oma agent spawn backend "Implement auth" 20260324-143000 --vendor claude -w ./api

# Allow a prepared task handoff to another configured vendor
oma agent spawn backend "Implement auth" 20260324-143000 --vendor claude --fallback-vendors codex,qwen -w ./api

# Mobile agent with auto-detected workspace
oma agent spawn mobile "Add biometric login" 20260324-143000

# Run inside an isolated git worktree (useful for hypothesis spawns or
# when parallel agents would touch shared files)
oma agent spawn backend "Try a Drizzle-based rewrite" 20260324-143000 --isolation worktree
```

**Vendor failover:** fallback candidates must have a vendor entry in the
installed CLI configuration. Each attempt uses its target vendor's model
configuration and passes through the existing session quota checks. The `pi`
multi-provider proxy is excluded from this initial vendor fallback feature.
No additional provider credentials or paid API route are created.

When failover is enabled, the task receives instructions to prepare a
run-specific safe-handoff record under `.agents/results/`. A successor reads
that record and checks the workspace before continuing the remaining work.
Quota exhaustion without a usable checkpoint stops with a needs-review
record. Cancellation, ordinary task failures, and completed runs do not start
another attempt. `--read-only` does not waive the checkpoint requirement.

Session events record the transition reason and source/target vendors; each
attempt has its own run identity and the successor links to its predecessor.
This applies to subprocesses launched by `oma agent spawn`; it does not
automatically switch an existing interactive conversation in a vendor app.
Omitting `--fallback-vendors` preserves the usual single-vendor execution.

### agent status

Check the status of one or more subagents.

```text
oma agent status <session-id> [agent-ids...] [--project-root <path>]
```

**Arguments:**

| Argument | Required | Description |
|:---------|:---------|:-----------|
| `session-id` | Yes | The session ID to check |
| `agent-ids` | No | Space-separated list of agent IDs. If omitted, no output. |

**Options:**

| Flag | Description | Default |
|:-----|:-----------|:--------|
| `--project-root <path>` | Project whose run records, memories, and PID files are checked | Current directory |

**Status values:**
- `running`, `completed`, `partial`, `blocked`, `failed`: the status of the latest run record for that agent in the session. A `running` record whose runner process is gone is reported as `failed`. The short and the long name of a role (`backend`, `backend-engineer`) find the same runs.
- `stale`: the run is recorded as `completed`, but its evidence no longer validates.
- `legacy-<status>`, `unverified`, `legacy-completed`: read from an older `result-<agent>.md` file or a temporary status file when no run record exists.
- `running` / `crashed` from a PID file: the process is alive, or it is gone.
- `not-found`: no run record, result file, status file, or PID file was found.

**Output format:** One line per agent: `{agent-id}:{status}`

**Examples:**
```bash
# Check specific agents
oma agent status 20260324-143000 backend frontend

# Output:
# backend:running
# frontend:completed

# Check another project
oma agent status 20260324-143000 qa --project-root /path/to/project
```

### agent review

Run a code review using an external AI CLI (codex, claude, qwen, or grok).

```text
oma agent review [--vendor <vendor>] [-p <prompt>] [-w <path>] [--no-uncommitted]
```

**Options:**

| Flag | Description |
|:-----|:-----------|
| `--vendor <vendor>` | CLI vendor to use: `codex`, `claude`, `qwen`, or `grok`. Defaults to `codex` when the resolved config vendor is unsupported. |
| `-p, --prompt <prompt>` | Custom review prompt. If omitted, a default code review prompt is used. |
| `-w, --workspace <path>` | Path to review. Defaults to the current working directory. |
| `--no-uncommitted` | Review committed changes only: the commits that the default branch does not have, or the last commit when there are none. |

**What it does:**
- Runs in a new session, or in the one that you name with `--session-id`.
- For `codex`: uses the native `codex review` subcommand.
- For `claude`, `qwen`, and `grok`: constructs a prompt-based review request and invokes the CLI with the review prompt.
- By default, reviews uncommitted changes in the working directory, with the files that Git does not track yet.
- With `--no-uncommitted`, reviews the commits since the branch left the default branch (`origin/HEAD`, otherwise `main` or `master`). Without such commits, for example on the default branch after a push, reviews the last commit. Uncommitted changes are left out.

**What a reviewer can do:**

A review changes no file. Each CLI starts in the narrowest mode in which it still reads the whole repository and runs `git diff`, `git show`, `git log`, and `git status` without a question. The vendor's `auto_approve_flag` is never used. A version older than the one in the table is refused with an error.

| Vendor | From version | What keeps it from writing |
|:-----|:-----|:-----------|
| `codex` | 0.163.0 | Its read-only sandbox, whatever the Codex settings say. Apps and plugins are off. |
| `claude` | 2.1.323 | It has no editing tools. Its commands run in the sandbox of Claude Code, which keeps the repository read-only and closes the network. |
| `qwen` | 0.21.5 | Plan mode without editing tools, in which only commands that read run. |
| `grok` | 1.0.114 | Its read-only sandbox. It has no editing tools. This is the version in npm, which the Grok of the installer prints as `public`. |

- The only MCP tools are those of the code-intelligence provider that do nothing but read. `serena` and `gortex` have none, so the reviewer searches with `rg`, `grep`, and `find`.
- On Linux, the sandbox of `claude` needs `bubblewrap` and `socat`, and that of `grok` needs `bubblewrap`. Without `bubblewrap`, Grok does not start. Claude Code says that its sandbox is off, and then runs only commands that read and those that the user's own settings allow.
- On Windows, `claude` and `grok` have no such sandbox: a command that the user's own settings allow can still change files. OMA says so when the review starts.
- Two gaps remain. Claude Code runs a command outside its sandbox when the user's settings name it in `sandbox.excludedCommands` and a rule allows it. On Linux, a command of Grok can still change the permissions of a file.
- Grok ends a review at the first command that needs a question, for example one that writes to a file with `>`. OMA then says that the review is not complete and exits with code 1.

**Examples:**
```bash
# Review uncommitted changes with default vendor
oma agent review

# Review with codex (uses native codex review command)
oma agent review --vendor codex

# Review with claude using a custom prompt
oma agent review --vendor claude -p "Focus on security vulnerabilities and input validation"

# Review a specific path
oma agent review -w ./apps/api

# Review only committed changes (skip working tree)
oma agent review --no-uncommitted

# Review committed changes in a specific workspace with qwen
oma agent review --vendor qwen -w ./apps/web --no-uncommitted
```

### goal set

Attach a goal contract to an active persistent workflow (oma-mode, ultrawork, work). The contract is enforced mechanically by the persistent-mode Stop hook — completion stops being a model judgment call.

```text
oma goal set [--workflow <name>] [--session-id <id>] [--gate <keyword>] [--budget-minutes <n>] [--end <status> --reason <text>] [--description <text>]
```

Pass at least one of `--gate`, `--budget-minutes`, `--end`, or `--description`; otherwise the command fails with `Nothing to set`. See [Persistent workflow](../getting-started/glossary.md#persistent-workflow) and [Stop gate](../getting-started/glossary.md#stop-gate) in the glossary.

**Options:**

| Flag | Description |
|:-----|:-----------|
| `--gate <keyword>` | Deterministic stop gate: `typecheck`, `test`, or `lint`. Maps to the package.json script of the same name, run as an argv array with no shell. While set, the Stop hook allows the workflow to end **only when this script passes**; on failure it blocks with the output tail so the agent knows what to fix. Free-form commands are rejected — the gate value lives in an agent-writable state file, so executing arbitrary strings from it would bypass the permission layer. |
| `--budget-minutes <n>` | Wall-clock budget measured from workflow activation. When exceeded, the Stop hook deactivates the workflow and allows an honest partial stop (machine verdict, recorded as `gate.failed` with `gate: "budget"` on the session event trail). |
| `--end <status>`, `--reason <text>` | End a run that is not complete as `partial` or `failed`, and say what ended it. The next stop ends the workflow without running a gate, inside Orca too, and records it as failed with the reason. A completed run is proved with `--gate` instead. |
| `--description <text>` | Human description of the objective. Informational only. |
| `--workflow <name>` | Target workflow when several persistent workflows are active. |
| `--session-id <id>` | The run to set it for: its session ID, or the vendor session ID suffix of the state file. Required with `--end`, and when several persistent workflows are active. |

**Behavior notes:**
- Gate pass → workflow deactivates, `gate.passed` is emitted, the stop is allowed.
- Each gate run has a 25-second budget (`OMA_GATE_TIMEOUT_MS` can only lower it). Gate failure and timeout both count toward the reinforcement limit (5), so a permanently red gate cannot block stops forever. Prefer `--gate test` only when the `test` script finishes well within that budget.
- While the session waits for its subagents or background commands, and always [inside Orca](../core-concepts/parallel-execution.md#inside-orca), the stop is allowed and the gate does not run. `--budget-minutes` still counts.
- Before a passing gate or `--end` ends the workflow, the Stop hook asks once for the required decisions that the run has not recorded. [`state verify`](#state) shows the same list.
- Without a goal contract, persistent mode behaves exactly as before (reinforcement prompts only) — the contract is fully opt-in.

**Examples:**
```bash
# Near the end of /ultrawork: the session may end only when typecheck passes
oma goal set --gate typecheck

# Bound an autonomous run: stop honestly after 2 hours even if incomplete
oma goal set --workflow ultrawork --budget-minutes 120

# A limit ended the run before it was complete
oma goal set --session-id 20261225-101500 --end partial --reason "no review round is left"
```

### goal cycle

Tell whether a review may take place once more. One change gets two review rounds, and a repair needs the second one. The answer comes from the run receipts of that review: nobody has to count, and asking changes nothing. `/work`, `/ultrawork` and `/review` ask before they have a finding repaired.

```text
oma goal cycle --session-id <id> --task-id <id> [--max <n>]
```

**Options:**

| Flag | Description |
|:-----|:-----------|
| `--session-id <id>` | Session that the review runs in; in `/ultrawork` and `/review` it is `{sessionId}-reviews`. Required. |
| `--task-id <id>` | Task ID of the review. Required. |
| `--max <n>` | Review rounds that the change may have. Default: `2`. |

**Behavior notes:**
- Each finished run of the review is a round. A run that broke off is not, but after 3 attempts (or `max_attempts` of the plan) no round is left either.
- A new session that continues the plan (`lineage_id`) does not start the count again.

**Exit codes:** `0` another round may start; `3` no round is left; `1` there is no answer, for example because the plan has no such task.

**Example:**
```bash
oma goal cycle --session-id 20261225-101500-reviews --task-id verify
# Review round 2/2 may start: 1 finished, 1 of 3 attempts used.
```

### run worktrees

Give each task of a plan a folder and a branch of its own, so that agents can work at the same time without touching each other's files. Every task that can start now gets one. Run it again after each `oma run merge`.

```text
oma run worktrees --session-id <id> [--task-id <ids...>]
```

**Options:**

| Flag | Description |
|:-----|:-----------|
| `--session-id <id>` | Session of the plan `.agents/results/plan-{sessionId}.json`. Required. |
| `--task-id <ids...>` | Only these tasks, also when their work is merged already and needs a repair. |

**Behavior notes:**
- The folder is beside the repository, `{repository}-{sessionId}-{taskId}`, on the branch `oma/{sessionId}/{taskId}`, and starts from the last commit of your branch. It does not have changes that are not committed; the command names them.
- It has the plan and what Git ignores in `docs/plans/` and `.agents/results/api-contracts/`, but no installed packages and no `.env` file.
- The roles `qa`, `design`, `judge`, and `explore` change no files and get no folder. A task that failed keeps its folder for the next attempt.

### run merge

Commit what the finished tasks left in their folders, merge them into your current branch in the order of their dependencies, and run the checks of the plan on the result.

```text
oma run merge --session-id <id> [--yes]
```

**Options:**

| Flag | Description |
|:-----|:-----------|
| `--session-id <id>` | Session of the plan. Required. |
| `-y, --yes` | Write the commits without a question. An agent may pass it only when you have agreed. Without it, the command shows what it would do and asks; where there is no terminal, it changes nothing and exits with `1`. |

**Behavior notes:**
- Worktrees that `oma agent spawn --isolation worktree`, Claude Code, or Orca made are merged as well: the run of a task tells where it worked.
- The title of the task becomes the commit message. The commits have your Git identity, pass the Git hooks of the project and `scm.merge_invariants`, and get a co-author line only when `scm.co_author` asks for one. Nothing is pushed.
- It stops before the first commit and names the files when your own changes are not committed, when a new file exists on both sides, or when a task left a likely secret or a file outside its `scope`.
- A conflict stays open in your folder. Resolve and commit it, then run the command again, which goes on with the tasks that are left; or take the merge back with `git merge --abort`.
- Reports, plans, and contracts that the agents wrote are copied into the project. After the merge, a folder from `oma run worktrees` is removed, unless an ignored file exists only there.

**Exit codes:** `0` all finished work is merged and every check passes; `1` something is open, such as an unfinished task, a conflict, or a failed check.

**Example:**
```bash
oma run worktrees --session-id 20261225-101500
# task-1  backend   created  /projects/shop-20261225-101500-task-1  on oma/20261225-101500/task-1
# task-2  frontend  waits for task-1
oma agent spawn backend "Build the login API" 20261225-101500 --task-id task-1 -w ../shop-20261225-101500-task-1
oma run merge --session-id 20261225-101500
```

---

## Scheduled agents

### Schedule lifecycle

A scheduled job moves through the commands below. The OS scheduler, not a running `oma` process, fires each run.

```mermaid
flowchart TD
  create["oma schedule create"] --> dry{"--dry-run?"}
  dry -->|yes| preview["Print the resolved cron; write nothing"]
  dry -->|no| rounded{"--every rounded without --accept-rounded?"}
  rounded -->|yes| refuse["Fail and ask for --accept-rounded"]
  rounded -->|no| envfile["Write the optional --env file"]
  envfile --> osjob["Register OS job dev.oma.sch_ID"]
  osjob --> manifest["Write the manifest entry"]
  manifest --> fire["OS scheduler runs: oma schedule run ID"]
  fire --> expired{"Recurring job past --expires-after?"}
  expired -->|yes| remove["Remove the job"]
  expired -->|no| spawn["oma agent spawn, 1-hour timeout"]
  spawn --> runlog["Write run log and update lastFiredAt"]
  runlog --> once{"--once job that exited 0?"}
  once -->|yes| remove
  once -->|no| fire
```

| Stage | Triggered by | What happens | Recorded in |
|:------|:-------------|:-------------|:------------|
| Preview | `schedule create ... --dry-run` | Resolves the cron expression and prints any `--every` rounding note | stdout only |
| Register | `schedule create` | Writes the `--env` file when requested, registers the OS job, then writes the manifest entry | OS scheduler; `~/.oma/schedule/schedules.json`; `~/.oma/schedule/env/<id>` |
| Fire | OS scheduler | Runs `oma schedule run <id>`; a recurring job past its `--expires-after` age is removed instead of run | — |
| Run | `schedule run` | Runs `oma agent spawn` for the job with a 1-hour timeout | `~/.oma/schedule/runs/<id>/` |
| Record | `schedule run` | Updates `lastFiredAt`; removes a `--once` job only after a run that exits 0 | manifest |
| Inspect and repair | `schedule list`, `schedule sync` | Compares the manifest with the OS scheduler and repairs drift | — |
| Remove | `schedule delete <id>` | Removes the job from the manifest and the OS scheduler | — |

`~/.oma` is the default `OMA_HOME`. For symptoms such as a job that never fires, see [Troubleshooting](../guide/troubleshooting.md).

### schedule create

Register a scheduled agent job. Exactly one of `--cron` or `--every` is required.

```text
oma schedule create <agent-id> <prompt> (--cron <expr> | --every <phrase>) [--vendor <vendor>] [-w <path>] [--once] [--expires-after <duration>] [--env <KEY1,KEY2>] [--dry-run] [--accept-rounded]
```

**Arguments:**

| Argument | Required | Description |
|:---------|:---------|:-----------|
| `agent-id` | Yes | Agent ID passed to `oma agent spawn` at fire time, for example `backend`, `frontend`, `qa`, or an agent-file alias such as `qa-reviewer`. It is not validated until the job fires. |
| `prompt` | Yes | Task description passed to the agent at fire time |

**Options:**

| Flag | Description |
|:-----|:-----------|
| `--cron "<expr>"` | 5-field cron expression (e.g. `"0 9 * * *"`). Mutually exclusive with `--every`. |
| `--every "<phrase>"` | Natural-language interval: `5m`, `2h`, `1d`, `every 20m`, `every 5 minutes`. A value that is not a clean cron step (for example `7m`) is rounded, and the job is **not** registered unless you add `--accept-rounded`. Mutually exclusive with `--cron`. |
| `--vendor <vendor>` | CLI vendor override passed to `oma agent spawn`: `antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok`, `pi`. Defaults to auto-detect. |
| `-w, --workspace <path>` | Working directory for the agent. Defaults to current directory at registration time. |
| `--once` | One-shot mode: fires once, then self-removes after a successful run. |
| `--expires-after <duration>` | Remove a recurring job at its first fire after this age. Give whole days with the `d` unit, for example `30d`; `0` means never. A bare number such as `30`, and values such as `12h` or `2w`, are rejected. |
| `--env <KEY1,KEY2>` | Capture named env vars into `~/.oma/schedule/env/<id>` (0600) for injection at run time. Only listed keys are captured; never a full env dump. |
| `--dry-run` | Print the resolved cron and any rounding note without creating an OS job, manifest entry, or env file. |
| `--accept-rounded` | Register an interval that `--every` rounded, after reviewing the preview. |

**What it does:**
1. Parses and validates the cron expression (or converts the `--every` phrase to cron). With `--dry-run`, it stops here.
2. With `--env`, writes the listed variables to `~/.oma/schedule/env/<id>`.
3. Registers the job with the OS scheduler: launchd on macOS; on Linux a systemd `--user` timer, or the user crontab when systemd is unavailable; Task Scheduler (`schtasks`) on Windows; crontab on other POSIX systems. The OS job calls `oma schedule run <id>` at the configured interval.
4. Writes the job to `~/.oma/schedule/schedules.json` (global manifest, permissions 0600).

**Examples:**
```bash
# Exact cron: weekdays at 9 AM
oma schedule create qa-reviewer "Run QA review on latest changes" --cron "0 9 * * 1-5"

# Natural language: every 2 hours
oma schedule create backend "Check for slow queries" --every "2h"

# One-shot, pinned vendor and workspace
oma schedule create pm "Generate sprint plan" --cron "0 9 * * 1" --once --vendor claude -w /path/to/project

# Capture specific env vars for the job
oma schedule create backend "Sync external data" --cron "0 * * * *" --env SYNC_API_KEY,SYNC_TARGET_URL

# Expire a recurring job after 30 days
oma schedule create backend "Check for slow queries" --every "2h" --expires-after 30d

# Preview a rounded interval, then register it
oma schedule create backend "Check logs" --every 7m --dry-run
oma schedule create backend "Check logs" --every 7m --accept-rounded
```

The preview for `--every 7m` prints:

```text
Preview: requested interval resolves to */6 * * * *
Note: Requested every 7m -- 7 is not a divisor of 60; rounded to every 6m (*/6 * * * *).
Preview only: no OS job, manifest entry, or env file was written.
```

See the [Scheduled Agents guide](../guide/scheduled-agents.md) for a full walkthrough.

### schedule list

List all scheduled jobs across all projects, grouped by project, with OS drift state.

```text
oma schedule list [--json] [--output <format>]
```

**Options:**

| Flag | Description |
|:-----|:-----------|
| `--json` | Output as JSON |
| `--output <format>` | Output format (`text` or `json`) |

**Drift states:**

| State | Meaning | Repair |
|:------|:--------|:-------|
| `synced` | The manifest entry and the OS job agree | — |
| `stale` | The OS registration invokes a command the current CLI no longer accepts | `oma schedule sync` (`oma update` also does this) |
| `missing-in-os` | A manifest entry has no OS job | `oma schedule sync` |
| `orphan-in-os` | The OS has a job that is not in the manifest | `oma schedule sync --prune` |

**Examples:**
```bash
oma schedule list
oma schedule list --json | jq '.jobs[] | select(.drift != "synced")'
```

### schedule delete

Remove a scheduled job from both the manifest and the OS scheduler.

```text
oma schedule delete <id>
```

**Arguments:**

| Argument | Required | Description |
|:---------|:---------|:-----------|
| `id` | Yes | Job ID from `schedule list` (format: `sch_` followed by 12 characters from `a-z` and `2-7`) |

**Example:**
```bash
oma schedule delete sch_k7d2mq4xa3pz
```

### schedule run

Execute a scheduled job by ID. This is the entry point called by the OS scheduler at fire time. Not normally invoked by hand, but can be used to debug a job.

```text
oma schedule run <id>
```

**What it does:**
1. Looks up `<id>` in the manifest (exits non-zero if not found).
2. Removes a recurring job whose `--expires-after` age has passed, instead of running it.
3. Loads captured env vars from `~/.oma/schedule/env/<id>` and injects them.
4. Calls `oma agent spawn <agentId> <prompt> schedule-<id>-<epoch-ms> [--vendor <vendor>] --workspace <workspace>` with a 1-hour timeout. `--vendor` is passed only when the job has one.
5. Writes the result to `~/.oma/schedule/runs/<id>/<timestamp>.md`.
6. Updates `lastFiredAt` in the manifest. A `--once` job is removed only after a run that exits 0; a failed one-shot fires again at its next matching time.
7. Loud-fails on auth expiry: exits non-zero and prints `re-auth required: <vendor>` to stderr. Other failures also exit non-zero. Never silently succeeds.

**Example:**
```bash
# Invoke manually to debug a job
oma schedule run sch_k7d2mq4xa3pz
```

### schedule sync

Re-synchronize the manifest to the OS scheduler. Repairs drift after system migrations or OS scheduler resets.

```text
oma schedule sync [--prune]
```

**Options:**

| Flag | Description |
|:-----|:-----------|
| `--prune` | Also remove OS jobs not present in the manifest (orphan-in-os). Without `--prune`, orphans are reported but not removed. |

**Examples:**
```bash
# Repair missing-in-os jobs
oma schedule sync

# Repair missing-in-os AND remove orphans
oma schedule sync --prune
```

---

## Memory management

### memory init

Initialize the coordination memory store schema.

```text
oma memory init [--json] [--output <format>] [--force]
```

**Options:**

| Flag | Description |
|:-----|:-----------|
| `--json` | Output as JSON |
| `--output <format>` | Output format (`text` or `json`) |
| `--force` | Overwrite empty or existing schema files |

**What it does:** Creates the `.agents/state/memories/` directory structure with initial schema files that agents and workflows use for reading and writing coordination state.

**Examples:**
```bash
# Initialize memory
oma memory init

# Force overwrite existing schema
oma memory init --force
```

---

## Integration & utilities

### auth status

Check authentication status of all supported CLIs.

```text
oma auth status [--json] [--output <format>]
```

**Options:**

| Flag | Description |
|:-----|:-----------|
| `--json` | Output as JSON |
| `--output <format>` | Output format (`text` or `json`) |

**Checks:** GitHub CLI (`gh`), Claude CLI, Codex CLI, Command Code, Cursor CLI, Qwen CLI, Antigravity CLI (`agy`), Grok, Kimi Code CLI, Kiro CLI, pi, and OpenCode CLI. `--json` prints one boolean per key, for example `{ "github": true, "claude": true, "codex": false, ... }`.

**Examples:**
```bash
oma auth status
oma auth status --json
```

### bridge

Proxy MCP stdio onto a shared per-project Serena server.

```text
oma bridge [--context <name>]
```

**Options:**

| Flag | Description |
|:-----|:-----------|
| `--context <name>` | Serena context for the daemon (default `ide`); daemons are keyed by it |

**What it does:** This is what every vendor's serena MCP entry runs by default —
you do not invoke it by hand. Serena's stdio transport gives each agent session
its own Python process plus a full language-server stack, so the cost scales
with the number of open sessions. The bridge collapses that to one server per
project: it resolves the project root from the working directory, starts a
`--project`-pinned Serena HTTP server if none is running, and proxies the
session onto it.

Pinning `--project` matters — a server started without it exposes the
`activate_project` tool, letting any session swap the project out from under
every other one.

**Architecture:**

```mermaid
flowchart LR
  sessionA["Agent session A"] -->|stdio| bridgeA["oma bridge"]
  sessionB["Agent session B"] -->|stdio| bridgeB["oma bridge"]
  bridgeA -->|HTTP| server["One Serena server per project, with its language servers"]
  bridgeB -->|HTTP| server
```

**Lifecycle:** memory follows use, not the number of open sessions.

- The proxy answers the MCP handshake and the tool list from answers it stored
  earlier and starts the server with the first tool call. Only the first session
  after a Serena or OMA upgrade starts it right away.
- A language server starts with the first request for a file of its language. A
  project-wide symbol search starts one only for files that are not cached yet.
  It stops after `serena.language_server_idle_minutes` (5) without use.
- The server stops after `serena.idle_minutes` (15) without a tool call, even
  while sessions are open. The next call starts it again, which takes a few
  seconds.
- When the last session ends or is killed, the server and its language servers
  end within about 30 seconds. A restarted agent re-attaches in that time.
- One server serves one folder. Git worktrees of a repository do not share one,
  so results and edits never cross between them.

There is no automatic stdio fallback: if the shared server cannot start, the MCP
connection or the tool call fails. Run `oma doctor`, then retry.

Opt out with `serena.mode: stdio` in `.agents/oma-config.yaml`.

**Example:**
```bash
# Connect to a server you manage yourself
oma bridge http://localhost:12341/mcp
```

### stack detect

List the backend, frontend and mobile parts of a project from its manifests. It only reads: the files Git tracks or does not ignore, without dependency and build folders. `/stack-set` starts with it.

```text
oma stack detect [dir] [--json] [--output <format>]
```

Without `dir` it reads the project root. Each part has its `path`, `language`, `framework`, `skill` (whose `stack/` describes it), `from` (the files that gave the answer) and `details` (versions and libraries). A folder without one clear answer is listed under `unsure` with the reason, for example when `package.json` and `pyproject.toml` lie side by side.

**Example:**
```bash
oma stack detect --json
```

### verify

Verify subagent output against expected criteria.

```text
oma verify agent <agent-type> [-w <workspace>] [--session-id <id>] [--task-id <id>] [--run-id <id>] [--json] [--output <format>]
oma verify judge --session-id <id> [--iteration <n>] [--no-emit] [--json] [--output <format>]
oma verify reviews --session-id <id> [--no-emit] [--json] [--output <format>]
```

**`verify agent` arguments:**

| Argument | Required | Description |
|:---------|:---------|:-----------|
| `agent-type` | Yes | A role: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore`, or the full agent name (`db-engineer`) |

**Options:**

| Flag | Description | Default |
|:-----|:-----------|:--------|
| `-w, --workspace <path>` | Workspace path to verify | Current directory |
| `--session-id <id>` | Select the session plan and reports | |
| `--task-id <id>` | Select one task's scope and report; requires a session or run ID | |
| `--run-id <id>` | Select the exact run report; infer session/task from its local receipt | |
| `--json` | Output as JSON | |
| `--output <format>` | Output format (`text` or `json`) | |

**What it does:** Runs the configured checks for the specified agent type, including tests, static inspections, and scope compliance. Workspace code checks still inspect the workspace when a task or run is selected.

When several session plans or run receipts match, verification fails and asks for an explicit identity instead of selecting a file by name. A new run without a report cannot reuse an earlier run's report. `--run-id` checks the receipt's agent and workspace before using its session/task. Without a local receipt, supply all three IDs. Legacy unscoped TDD reports are accepted only with the legacy `.agents/plan.json` plan.

`verify judge` is the `/oma-mode` judge gate. It reads artifacts only and exits `0` when `.agents/results/result-judge-{sessionId}-iter{N}.md` is bound, by content hash, to a finished `judge` (or `qa-reviewer`) run receipt in the session `{sessionId}-judge` whose workspace fingerprint still matches, or when the session file records `judge-inline-fallback at iteration {N}`. It checks the latest iteration unless `--iteration` names one, and exits `1` with the reason and a remediation otherwise, also for any iteration past the fifth, the limit of `/oma-mode`, appending a `gate.failed` event to the active session unless `--no-emit` is set. Each `warning:` line is non-blocking: one reports an inline judge, another a judge that shares its vendor and model with the implementer.

`verify reviews` is the `/ultrawork` review gate. It reads `.agents/results/reviews-{sessionId}.json`, the record of the due reviews, and the run receipts. It exits `0` only when each due review (`plan`, `verify`, `refine`, `flow`, `release`) has a finished `qa-reviewer` run with that task id in the session `{sessionId}-reviews`. `verify` is always due, every review needs its entry and a reason, and the newest run of a review counts. A receipt names no agent, so an agent that begins and finishes several runs itself is not detected. A failure appends a `gate.failed` event to the active session unless `--no-emit` is set.

The registered path is `verify agent`; the old top-level spelling `oma verify <agent-type>` is rejected with `Unexpected argument`.

**Common checks (all agent types):**
- **Scope Check**: Reads the task scopes in `.agents/results/plan-{sessionId}.json` at the project root, also when `--workspace` is a folder below it or a worktree of its own. Fails on a file that `git diff` shows, or a new untracked one, outside the agent's scope. Files of another task of the plan, new files from before the plan and OMA's own files do not count.
- **TDD Evidence**: Requires each applicable task's selected report to contain its exact task ID and its own nonempty `red:` and `green:` entries. Reports from another session or retry cannot replace the selected report.
- **Hardcoded Secrets**: Scans `.py`, `.ts`, `.tsx`, `.js`, `.dart` files for patterns like `password = "..."`, `api_key = "..."` (excludes test/example files). Only files that Git tracks or does not ignore are read.
- **Test Smells**: Parses the test files the working tree changes against `HEAD` (plus untracked ones) and fails on tests that pass whatever the code does. Nothing is executed. JS/TS (`*.test.*`, `*.spec.*`, `__tests__/`) is parsed with `oxc-parser`: no assertion (`JS001`), focused test (`JS002`), skipped test (`JS003`), duplicate title (`JS004`), duplicate hook (`JS005`), floating promise (`JS006`), tautological assertion (`JS007`). Python (`test_*.py`, `*_test.py`) is parsed with the standard-library `ast` through `uv run --no-project python`, falling back to `python3`: no assertion (`TS001`), assertions only under `if`/`for`/`while`/`except` (`TS002`), swallowed exception (`TS003`), unconditional skip or non-strict `xfail` (`TS004`), tautology (`TS005`). A test that only checks for a crash says so in its title or a comment (`smoke`, `does not throw`); any other deliberate case takes `test-smell: ignore[CODE] <reason>` in a comment on the reported line or the line above. Skipped when no test file changed; warns when a changed test file could not be parsed. `--json` lists every finding in `details`.
- **TODO/FIXME Comments**: Counts `TODO`, `FIXME`, `HACK`, `XXX` comments (warns if any found).

**Agent-specific checks:**

<!-- Stack manifests in this table are optional outputs of /stack-set, not shipped files. -->
<!-- oma-docs:ignore-start -->
| Agent Type | Additional Checks |
|:-----------|:-----------------|
| `backend` | Syntax check, search for possible SQL injection (for Python with ruff's rule `S608` through `uvx`, otherwise with text patterns), and tests, all from the `verify` commands in `.agents/skills/oma-backend/stack/stack.yaml` (written by `/stack-set`). Skipped when that file is missing |
| `frontend` | Syntax check and tests from the `verify` commands in `.agents/skills/oma-frontend/stack/stack.yaml` (or `.agents/skills/angular-developer/stack/stack.yaml` when that skill is installed); without it, TypeScript compilation (`tsc --noEmit`) and frontend tests (`vitest`). Always: inline style detection (`style={{`, warns only), `any` type usage (fails if > 3) |
| `mobile` | Syntax check and tests from the `verify` commands in `.agents/skills/oma-mobile/stack/stack.yaml`; without it, Flutter/Dart analysis (`flutter analyze` or `dart analyze`) and Flutter tests (`flutter test`) |
| `engineer` | The `backend`, `frontend` and `mobile` checks of each domain that the change touches: the domains whose skills the planned task names (`oma-backend`, `oma-frontend`, `oma-mobile`), or without a plan or such a name, the parts of `oma stack detect` that hold changed files. Each check names its domain, and a domain without a changed file is left out |
| `qa` | Fails when there is no QA report (`.agents/results/result-qa-*.md`) for the session, or it names no verdict (`PASS`, `WARNING`, `FAIL`, `NOT_ASSESSED`) |
| `debug` | Runs Python tests or frontend tests based on detected project type |
| `pm` | Validates `.agents/results/plan-{sessionId}.json` exists and is valid JSON |
| `refactor` | Warns when a test file that was there before was changed or removed |
| `db` | Fails when a new migration of Alembic, Prisma Migrate, SQLx or sea-orm-migration has neither a way back nor a comment `irreversible: <reason>` |
| `docs` | Fails on broken references in the documents this task changed, as `oma docs verify` finds them |
| `tf-infra` | `terraform fmt -check` on the changed files and `terraform validate` on their modules; skipped when terraform or `terraform init` is missing |
| `architecture` | Warns about changed files outside `docs/decisions/` and `.agents/results/` |
| other roles | Only the common checks |
<!-- oma-docs:ignore-end -->

`stack.yaml` is read from the workspace, or else from the project root. Its commands run in the folder that holds that `.agents/`, or in `verify.cwd` below it, such as one part of a monorepo.

The checks for `engineer`, `refactor`, `db`, `docs`, `tf-infra` and `architecture` look at what that role changed since the plan was written, commits included, or without a plan at what is not committed. Files in another task's scope are left to that task.

**Output format:**
Each check reports `PASS`, `FAIL`, `WARN`, or `SKIP` with a detail message. Overall result is `ok: true` only if zero checks fail.

**Examples:**
```bash
# Verify backend output in default workspace
oma verify agent backend

# Verify frontend in specific workspace
oma verify agent frontend -w ./apps/web

# JSON output for CI
oma verify agent backend --json

# Verify one run's scope and evidence
oma verify agent backend --run-id run-123 --json

# Check that the /oma-mode judge ran as an independent run
oma verify judge --session-id 20260101-120000

# Check that each due /ultrawork review ran as a run of its own
oma verify reviews --session-id 20260101-120000
```

### hook run {#hook}

Dispatch a vendor hook event through oma's single hook entry point. This is the canonical ABI invoked by every vendor's generated `oma-hook.sh` wrapper. It can also be used directly to debug or test handler chains in isolation.

```text
oma hook run --vendor <v> --event <nativeEvent> [--matcher <tool>]
```

**Options:**

| Flag | Required | Description |
|:-----|:---------|:-----------|
| `--vendor <v>` | Yes | Vendor identity. One of: `antigravity`, `claude`, `codex`, `commandcode`, `cursor`, `grok`, `kimi`, `kiro`, or `qwen`. |
| `--event <e>` | Yes | Native hook event name as registered in the vendor settings (e.g. `UserPromptSubmit`, `PreToolUse`, `Stop`) |
| `--matcher <m>` | No | Optional tool name / matcher forwarded from the hook registration (e.g. `Bash`) |
| `--raw` | No | Print the handler result as JSON. The in-process bridges use it; it also accepts `pi`, `opencode` and `kilo` as `--vendor` |

**Stdin / stdout contract:**
- **stdin**: vendor-native JSON payload (the same object the vendor passes to hook processes).
- **stdout**: vendor-dialect JSON (or plain text for kiro prompts) when a handler fires; empty when no handler produces output.
- **exit code**: always `0` (fail-open — errors are written to stderr and the agent is never blocked).

**Runtime data flow:**

```mermaid
flowchart TD
  fire["Vendor fires oma-hook.sh --vendor claude --event UserPromptSubmit"] --> stdin["stdin: vendor JSON payload with prompt, cwd, sessionId"]
  stdin --> resolve["Resolve the handler chain from the route table built into the CLI (source: .agents/hooks/variants/claude.json)"]
  resolve --> run["Run in-process: keyword-detector, state-boundary, skill-injector, code-intelligence-primer"]
  run --> merge["Merge results: context concatenates; pre_tool last mutate wins; stop any block wins"]
  merge --> emit["Emit vendor dialect JSON on stdout"]
  emit --> exit["Exit 0"]
```

**Debugging handler chains in isolation:**

```bash
# Test what keyword-detector injects for a given prompt (Claude)
echo '{"prompt":"ultrawork the auth feature","cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Test a Bash pre_tool block (Claude): scm-guard denies staging a likely-secret file
echo '{"tool_name":"Bash","tool_input":{"command":"git add .env"},"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event PreToolUse --matcher Bash

# Test persistent-mode Stop enforcement (Codex)
echo '{"cwd":"/path/to/project"}' \
  | oma hook run --vendor codex --event Stop

# Test Antigravity prompt-time injection (agy fires PreInvocation)
echo '{"prompt":"brainstorm","cwd":"/path/to/project"}' \
  | oma hook run --vendor antigravity --event PreInvocation
```

Empty stdout means the chain produced a no-op for that event. An event name that the vendor's route table does not register (for example `BeforeTool` for `antigravity`) runs an empty chain and prints nothing. A JSON object on stdout is the vendor dialect the agent session would receive.

**Scope notes:**
- `statusLine`/hud entries are not routed through `oma hook run` (hot-path display stays on a direct `bun` path).
- When both a project and a global install register an event, the global one does nothing in `oma hook run`; the project hooks handle it.

See `cli/commands/hook/command.ts` for the router implementation and `cli/commands/hook/probe/` for the per-vendor compatibility matrix.

**Examples:**
```bash
# Inspect Claude keyword-detection output for a real prompt
echo '{"prompt":"plan the new checkout feature","cwd":"'$(pwd)'"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Verify a Qwen Stop event fires the persistent-mode block
echo '{"cwd":"'$(pwd)'"}' | oma hook run --vendor qwen --event Stop

# Check Antigravity hook output format
echo '{"prompt":"brainstorm","cwd":"'$(pwd)'"}' \
  | oma hook run --vendor antigravity --event PreInvocation
```

`oma hook script --vendor <v> --script <name>` runs one installed hook handler through the CLI memory adapter.

---

### hook probe

Probe per-vendor hook compatibility and print a coverage matrix.

```text
oma hook probe [--vendor <list>] [--output <fmt>] [--hooks-dir <dir>]
```

**Options:**

| Flag | Description | Default |
|:-----|:-----------|:--------|
| `--vendor <list>` | Comma-separated vendors to probe | `claude,codex,cursor,grok,kimi,kiro,qwen,antigravity` |
| `--output <fmt>` | Output format: `text`, `md`, or `json` | `text` |
| `--hooks-dir <dir>` | Override the `.agents/hooks/core` directory | Auto-detected |

**What it checks:** For each vendor, probes whether the core hook scripts (`keyword-detector`, `persistent-mode`, etc.) are present and whether the variant JSON maps events correctly to handler chains. Exit code `1` if any vendor reports `failed` status.

**Examples:**
```bash
# Text matrix for all vendors
oma hook probe

# Markdown matrix (useful in CI PR comments)
oma hook probe --output md

# JSON for programmatic consumption
oma hook probe --output json | jq '.results[] | select(.status == "failed")'

# Probe a subset of vendors
oma hook probe --vendor claude,codex,antigravity
```

---

### vault

Manage API keys and other secrets in the OS keychain (macOS Keychain, Linux Secret Service, or Windows Credential Manager), backed by `@napi-rs/keyring`. Values never appear in shell history or environment files; only key names are tracked in `~/.oma/state/vault-index.json` so `oma vault list` can enumerate without exposing secret values.

```text
oma vault store <name> [--value <value>]
oma vault get <name>
oma vault list [--json]
oma vault delete <name>
```

**Sub-commands:**

| Sub-command | Description |
|:------------|:-----------|
| `store <name>` | Prompts for a secret value (hidden input) and writes it under `name` in the OS keychain. `--value <value>` accepts the value inline for non-interactive use (visible in shell history; prefer the prompt). |
| `get <name>` | Prints the stored value to stdout with no decoration so it can be used inside shells: `export ANTHROPIC_API_KEY=$(oma vault get anthropic)`. Exits with code `2` when the key does not exist. |
| `list` | Lists stored key names with their `createdAt` timestamps. Values are never displayed. |
| `delete <name>` | Removes the secret from the keychain and the index. The old `vault rm` spelling is rejected. |

**Key name rules:** 1-64 characters from `[A-Za-z0-9._-]`. Examples: `anthropic`, `openai-prod`, `github_pat`, `sentry.dsn`.

**Native dependency:** The `@napi-rs/keyring` native module is loaded lazily; if it fails to load (for example, headless Linux without `libsecret` or `gnome-keyring`), the command surfaces an explicit error with an install hint instead of falling back silently.

**Examples:**
```bash
# Store with a hidden interactive prompt
oma vault store anthropic

# Non-interactive (note: value is visible in shell history)
oma vault store openai --value sk-test-...

# Use in a shell pipeline
export ANTHROPIC_API_KEY=$(oma vault get anthropic)
oma agent spawn backend "Refactor /api/auth" 20260517-150000

# List entries (names only)
oma vault list

# Remove
oma vault delete anthropic
```

### cleanup

Clean up orphaned subagent processes and temp files.

```text
oma cleanup [--dry-run] [--json] [--output <format>]
```

**Options:**

| Flag | Description |
|:-----|:-----------|
| `--dry-run` | Show what would be cleaned without making changes |
| `--json` | Output as JSON |
| `--output <format>` | Output format (`text` or `json`) |

**What it cleans:**
- Orphaned `subagent-*.pid` files in the OS temp directory (`os.tmpdir()`: usually `/tmp` on Linux, `$TMPDIR` on macOS, `%TEMP%` on Windows).
- Orphaned `subagent-*.log` files in the same directory.
- **Orphaned Serena language servers** — when an MCP client (e.g. Claude) exits, its `serena start-mcp-server` reparents to init and its LSP children (`tsserver`, `pyright`, …, hundreds of MB) keep running with no client. These are reaped here. The *idle-but-still-attached* case is handled separately by [`serena reap`](#serena).

**Examples:**
```bash
# Preview what would be cleaned
oma cleanup --dry-run

# Clean up
oma cleanup

# JSON output for automation
oma cleanup --json
```

### serena

Reclaim memory from Serena's per-project language servers. Serena spawns an LSP
stack (`tsserver`, `pyright`, …, ~300 MB) per open project. OMA already stops
language servers that are not used (see [`bridge`](#bridge)); the reaper is an
extra, stricter policy that keeps only the most recently used projects warm.
Serena respawns a reaped server on the next tool call (no restart needed).

```text
oma serena reap [--dry-run] [--quiet]
oma serena reaper enable [--dry-run]
oma serena reaper disable [--dry-run]
oma serena daemon gc [--quiet]
oma serena check [--project <path>] [--dart-sdk <path>] [--timeout <duration>] [--staged]
oma serena setup
```

**Subcommands:**

| Command | Description |
|:--------|:-----------|
| `serena reap` | Reap idle LSPs once now. Interactive runs always execute; `--quiet` (the scheduled path) honors the `enabled` opt-in. |
| `serena reap --dry-run` | Preview reap targets and projected freed memory — never kills. |
| `serena reaper enable` | Install a background task that runs `serena reap --quiet` every 5 minutes (launchd / systemd timer / Windows Task Scheduler). |
| `serena reaper disable` | Remove the background task. |
| `serena daemon gc` | Stop shared Serena daemons that have had no clients for the idle grace period. `--quiet` suppresses output for the periodic cleanup task. |
| `serena check` | Analyze a Dart package through the managed shared Serena LSP. `--project` defaults to `apps/mobile`; `--timeout` (default `60s`) applies to startup and to analysis; `--staged` rejects inputs that differ from the Git index. |
| `serena setup` | Repair the managed adapter and install the `oma-dart-check` compatibility launcher. |

**Policy:** `lru` (default) keeps the `keep_warm` most-recently-active projects
warm and reaps the rest; `idle` reaps any project idle past `idle_minutes`. A
`grace_seconds` window protects in-flight tool calls.

**Configuration** (`.agents/oma-config.yaml`, opt-in — disabled by default):

```yaml
serena_reaper:
  enabled: false     # gates the scheduled (--quiet) path; interactive reap always runs
  policy: lru        # lru | idle
  keep_warm: 2       # LRU: keep this many most-recently-active projects warm
  idle_minutes: 10   # idle threshold / LRU secondary floor
  grace_seconds: 90  # in-flight protection; SIGTERM→SIGKILL window
```

Diagnostics (per-project KEEP/REAP state and the activity signal source) are
shown by [`oma doctor`](#doctor). Orphaned (dead-client) Serena LSPs are reaped
by [`oma cleanup`](#cleanup) regardless of this setting.

**Examples:**
```bash
# See what would be reclaimed across all open projects
oma serena reap --dry-run

# Reap idle LSPs once, right now
oma serena reap

# Turn on automatic 5-minute background reaping
#   (set serena_reaper.enabled: true in oma-config.yaml first)
oma serena reaper enable

# Turn it back off
oma serena reaper disable
```

### visualize

Visualize project structure as a dependency graph.

```text
oma visualize [--focus <node-or-path>] [--affected <paths...>] [--json] [--output <format>]
```

**Options:**

| Flag | Description |
|:-----|:-----------|
| `--focus <node-or-path>` | Select only the references the node or path requires (transitively) |
| `--affected <paths...>` | Find definitions, workflows, and checks affected by changes to these paths |
| `--json` | Output as JSON |
| `--output <format>` | Output format (`text` or `json`) |

**What it does:** Analyzes the project structure and generates a dependency graph showing relationships between skills, agents, workflows, and shared resources.

**Examples:**
```bash
oma visualize
oma visualize --json
```

### search

Mechanical search primitives covering fetch, metadata, RSS, media, code, and trust scoring. Most subcommands output JSON to stdout (pretty-printed with `--pretty`); `rss google` prints a URL.

```text
oma search <subcommand> ...
```

**Subcommands:**

| Subcommand | Purpose |
|:-----------|:--------|
| `fetch <url>` | Fetch URL via auto-escalating strategy pipeline (api → probe → impersonate → browser → archive) |
| `api fetch <url>` | Fetch via the matched platform API handler (the first strategy `fetch` tries) |
| `api search <query>` | Fan-out keyword search across platforms that support it (`--platforms <list>`) |
| `meta <url>` | Extract OGP / JSON-LD / Schema.org metadata |
| `rss fetch <url>` | Discover and parse RSS / Atom feed |
| `rss google <query>` | Build a Google News RSS URL for a query (`--locale`, default `en-US`) |
| `web <query>` | Search with the selected web provider (`--provider`, `--limit`, `--timeout`) |
| `providers` | List registered providers without making a network request |
| `media <url>` | Extract media metadata via `yt-dlp` (1858 sites) |
| `archive <url>` | Fetch via AMP / archive.today / Wayback fallback |
| `trust <domain>` | Resolve trust level / score for a domain |
| `code <query>` | Search code via `gh` (GitHub) or `glab` (GitLab) |
| `doctor` | Check dependencies (Chrome, `python3` + `curl_cffi`, `yt-dlp`, `gh`) |

**Common options on URL/query subcommands:**

| Flag | Description | Default |
|:-----|:-----------|:--------|
| `--timeout <duration>` | Per-strategy timeout, for example `15s` (not accepted by `trust` or `code`) | `15s` (`30s` for `media`) |
| `--locale <value>` | `Accept-Language` header | `en-US,en;q=0.9` |
| `--pretty` | Pretty-print JSON output | `false` |

**`fetch` extras:**

| Flag | Description |
|:-----|:-----------|
| `--only <strategies>` | Comma-separated strategies to run (`api,probe,impersonate,browser,archive`) |
| `--skip <strategies>` | Comma-separated strategies to skip |
| `--include-archive` | Append archive strategy as a last fallback |

**`media` extras:**

| Flag | Description |
|:-----|:-----------|
| `--subs` | Write subtitles |
| `--sub-lang <list>` | Subtitle languages, comma-separated (default: `en`) |
| `--format <spec>` | yt-dlp format spec |

**`code` extras:**

| Flag | Description | Default |
|:-----|:-----------|:--------|
| `--host <github\|gitlab>` | Host | `github` |
| `--language <lang>` | Language filter | |
| `--repo <owner/repo>` | Scope to a repo | |
| `--limit <n>` | Max results | `20` |

**Exit codes:** `0` ok, `1` error, `2` blocked, `3` not-found, `4` invalid-input, `5` auth-required, `6` timeout.

**Examples:**

```bash
# Auto-escalating fetch
oma search fetch https://example.com/article --pretty

# Force a single strategy
oma search fetch https://example.com --only browser

# Cross-platform keyword search via API handlers
oma search api search "RAG patterns" --platforms hackernews,reddit

# Find a repo's trust score
oma search trust github.com

# Code search (defaults to GitHub)
oma search code "useEffect cleanup" --language ts --limit 10

# Verify your local dependencies
oma search doctor
```

The registry also exposes these explicit discovery helpers:

```bash
# Inspect which providers are registered without making a network request
oma search providers --json

# Use the selected web provider with bounded output
oma search web "latest browser automation" --limit 10 --timeout 30s --pretty

# Fetch metadata and feeds directly
oma search meta https://example.com/article --pretty
oma search media https://example.com/video --subs --sub-lang en --pretty
oma search archive https://example.com/article --pretty

# Platform API and RSS routes
oma search api fetch https://example.com/article --pretty
oma search api search "RAG patterns" --platforms hackernews,reddit --pretty
oma search rss fetch https://example.com/feed.xml --pretty
oma search rss google "browser automation"
```

`search` emits JSON even without `--json` (except `rss google`, which prints a URL). `--pretty` changes presentation only; it does not change the result schema. `search web` accepts `--provider`, `--limit`, `--timeout`, `--json`, and `--pretty`. If a strategy is blocked or a dependency is missing, use the exit code table above and rerun `oma search doctor` before changing strategies.

### image

AI image generation with the vendor you are signed in to, or with several vendors for a comparison.

```text
oma image <subcommand> ...
```

**Subcommands:**

| Subcommand | Purpose |
|:-----------|:--------|
| `generate <prompt...>` | Generate images via `codex` (your ChatGPT plan), `antigravity` (`agy` CLI, free with Gemini Code Assist sign-in), or `pollinations` (API key, paid from its pollen balance) |
| `edit <picture> <change...>` | Change one thing in a picture with `codex` or `antigravity`; the original stays as it is |
| `doctor` | Show per vendor whether it is ready, what it can do, and what a picture costs |
| `vendor list` | List registered vendors and supported models |

**`image generate` options:**

| Flag | Description | Default |
|:-----|:-----------|:--------|
| `--vendor <name>` | `auto` (first ready vendor) \| `codex` \| `antigravity` \| `pollinations` \| `all` (compare) | `image.default_vendor`, else `auto` |
| `--size <size>` | Any `WxH` with edges divisible by 16, 16–3840, and aspect ratio 1:3–3:1; `auto` is also accepted. | `1024x1024` |
| `--quality <level>` | `low` \| `medium` \| `high` \| `auto` | `auto` |
| `-n, --count <n>` | Number of images (1..5) | `1` |
| `--output-dir <path>` | Output directory | `.agents/results/images/{timestamp}-{shortid}/` (`-compare` suffix with `--vendor all`) |
| `--allow-external-output` | Allow output paths outside `$PWD` | `false` |
| `--model <name>` | Model of the `pollinations` vendor; `codex` and `antigravity` choose theirs themselves. | `flux` |
| `--timeout <duration>` | Per-image timeout | `180s` |
| `-r, --reference <path>` | Reference image(s); repeatable or comma-separated. `codex` takes up to 5, `antigravity` up to 3, `pollinations` none. Each ≤5MB PNG/JPEG/GIF/WebP (magic-byte validated). | |
| `-y, --yes` | Skip cost confirmation | `false` |
| `--no-prompt-in-manifest` | Store SHA256 of prompt instead of raw text | `false` |
| `--dry-run` | Print plan and cost estimate; do not execute | `false` |
| `--output <format>` | CLI output format: `text` \| `json` | `text` |

Each run writes a `manifest.json` next to the generated images recording vendor, model, prompt (or hash), size, quality, and cost. It replaces none: in a folder that has one, it writes `manifest-2.json`, `manifest-3.json`, and so on, and prints the path.

**`image edit` options:** `--vendor auto|codex|antigravity` (`auto` takes codex, then antigravity), `--output-dir`, `--allow-external-output`, `--timeout`, `-y`, `--no-prompt-in-manifest`, `--dry-run`, and `--output`, as for `generate`. The result is saved as `<name>-edit.<ext>` without replacing a file; `pollinations` and `--vendor all` are refused with exit code 4. The vendor redraws the whole picture and chooses size and format; see [Editing a picture](../guide/image-generation.md#editing-a-picture).

**Examples:**

```bash
# Needs at least one authenticated vendor: POLLINATIONS_API_KEY (free key),
# a Codex login, or a signed-in agy. Check first with: oma image doctor
oma image generate "minimalist sunrise over mountains"

# Specific vendor + size + count, skip cost prompt
oma image generate "logo concept" --vendor codex --size 1024x1024 -n 3 -y

# All vendors in parallel for comparison
oma image generate "cat astronaut" --vendor all

# Cost estimate without spending
oma image generate "test prompt" --dry-run

# Use a reference image to guide style / subject (codex or antigravity)
oma image generate "same otter in dramatic lighting" --vendor codex -r ~/Downloads/otter.jpeg

# Multiple references (repeatable or comma-separated)
oma image generate "blend these styles" --vendor antigravity -r a.png -r b.png
oma image generate "blend these styles" --vendor antigravity -r a.png,b.png

# Change one thing in a picture; cup.png stays, out/cup-edit.png is new
oma image edit cup.png "make only the background light gray" --output-dir out

# Per-vendor doctor check
oma image doctor --output json
```

### video

Plan, author, and render short-form, explainer, and demo videos. `generate` creates the brief, script, render specification, and run manifest; a composition and a working compositor are required before a real MP4 can be rendered.

```text
oma video generate "three ways to reduce build times" --mode shorts --dry-run --output json
oma video generate "product walkthrough" --mode demo --polish --capture ./capture.mp4 --output json
oma video doctor --output json
oma video provider list --output json
oma video compose <runDir> --output json
oma video render <runDir> --output json
```

`generate` accepts `--mode shorts|explainer|demo`, `--aspect`, `--locale`, `--captions`, `--visual`, `--voice`, `--music`, `--duration`, `--compositor hyperframes|mpt`, `--capture`, `--source file|web`, `--url`, `--device`, `--ready-selector`, `--show-cursor`, `--polish`, `--capture-timeout`, and `--capture-stop duration:<seconds>|selector:<css>`. A demo takes a recording you supply with `--capture`; `--source file` is the default, and `--source web --url <url>` only adds the URL as context (the CLI does not open or record a browser). `--polish` routes the capture through the `Demo` composition, where personal information is masked; without it the output MP4 is the raw, unmasked capture. `--visual stock` selects the Pexels provider when its key is set, and a slide visual needs `visual.ref` in the script to point at an existing deck directory. `--output-dir` selects the run root, `--allow-external-output` permits a path outside `$PWD`, `--max-usd` sets a cost ceiling, `-y, --yes` skips the cost confirmation, `--seed` stabilizes planning inputs, `--timeout` limits each visual and music provider call, `--script` injects an agent-authored `script.json`, and `--no-brief-in-manifest` stores a brief hash instead of its text. `--dry-run` stops after planning. `--output text|json` controls the CLI envelope. `--force` makes every picture again; without it, pictures of an earlier run are kept when nothing that was asked for changed.

`doctor` checks the cached HyperFrames/MPT toolchain and accepts `--install`, `--upgrade`, `--install-mpt`, and `--install-strudel`. `provider list` reports provider availability and key status. `compose` scaffolds or refreshes the run composition and reports the authoring contract; `render` lints, renders, and probes the output. Missing compositor, composition, or toolchain dependencies are errors. The test-only `OMA_VIDEO_MOCK=1` path is the sole placeholder mode; a normal run never substitutes a text or tiny-file MP4.

Successful JSON output contains `runDir`, `manifestPath`, `scriptPath`, and `renderSpecPath`; the manifest records selected providers, inputs, and generated assets. After `compose`, author the generated composition according to its `AUTHORING.md`, then rerun `render`. If a provider key is unavailable, run `oma video doctor`; if a demo run stops with recording instructions, supply the recording with `--capture`; if rendering fails, fix the composition diagnostics before retrying.

### voice

Turn text into a WAV file, or an audio file into a transcript, with the local Voicebox app or a VoiceStudio backend (`voice.backend`).

```text
oma voice say "The build is ready for review." --profile narrator --output-file done.wav
oma voice transcribe standup.m4a --output-file standup.md --language en
```

`say` accepts `--profile`, `--output-file`, `--language`, `--engine`, `--force`, and `--no-manifest`. Without `--profile` it takes `voice.asset_profile`; `--language` and `--engine` work with Voicebox only, and it plays nothing. `transcribe` accepts `--output-file`, `--language`, `--model`, and `--force`. Without `--output-file` the result goes into a new folder under `.agents/results/voice/`. Both write a `manifest.json` and keep an existing file unless `--force` is passed. Voicebox refuses when a model is missing; VoiceStudio may download the weights of a speech engine at its first use.

### star

Star oh-my-agent on GitHub.

```text
oma star
```

No options. Requires `gh` CLI to be installed and authenticated. Stars the `first-fluke/oh-my-agent` repository.

**Example:**
```bash
oma star
```

### describe

Describe CLI commands as JSON for runtime introspection.

```text
oma describe [command-path]
```

**Arguments:**

| Argument | Required | Description |
|:---------|:---------|:-----------|
| `command-path` | No | The command to describe. If omitted, describes the root program. |

**What it does:** Outputs a JSON object with the command's name, description, arguments, options, and subcommands. Used by AI agents to understand available CLI capabilities. Paths use spaces, for example `skill eval`; colon and other removed spellings return `Unknown command`.

**Examples:**
```bash
# Describe all commands
oma describe

# Describe a specific command
oma describe "agent spawn"

# Describe a subcommand
oma describe "agent status"
```

---

## Research and artifact commands

These families are useful when the output is a research artifact, a presentation, or a report. They are intentionally short here; the linked guides explain the workflow and recovery choices.

### intel suggest

Suggest product work from market and repository signals:

```bash
oma intel suggest --topic "developer onboarding" --target ./my-product --dry-run
oma intel suggest --config .agents/intel.yaml --json
```

`--config` supplies the full configuration. For one-off runs, `--topic`, `--target`, `--repos`, `--since`, and `--last-commits` select inputs. `--output-dir` controls local reports, and `--fixture` supplies a local JSON fixture for deterministic review. `--create-issue` files the accepted candidates in GitHub and requires a configured target plus confirmation; pair it with `--base-repo <owner/name>` to select the repository and `--yes` only in an already-approved automation context. `--dry-run` and `--json` are safe inspection paths.

### market

The market family delegates to the resolved upstream `last30days` engine. Start with the gate and resolver:

```bash
TOPIC="browser automation pain points"
oma market detect-trap "$TOPIC"
oma market resolve --output json
oma market run "$TOPIC" --days 30 --emit=compact
```

`market detect-trap` returns exit 2 with a reframe for keyword-trap or overly broad topics; `--force` bypasses that gate only when the user explicitly wants to continue. `market resolve` accepts `--refresh` and `--offline`, and `market update` installs the last30days version that OMA has reviewed, or moves an installed one to it. It asks first; without a terminal, or with `--json`, it installs nothing unless you pass `--yes`. `market run` passes its remaining arguments to the resolved Python engine and adds `--save-dir` from `market.save_dir` when a topic is supplied. Read [Market Research](../guide/market-research.md) before selecting upstream flags; its `--help` output belongs to the managed engine and changes with the release.

### docs

Use the docs family to inspect documentation drift. The commands are report-oriented; `sync` lists candidates for the host agent and does not edit files itself.

```bash
oma docs verify --json
oma docs verify --no-urls --report-file .agents/results/docs-drift.md
oma docs sync HEAD~3..HEAD --json
oma docs i18n --json --min-severity HIGH
oma docs lint --json --locales ko,ja
```

`verify` checks local references and regenerates `docs/generated/doc-refs.json`; `--urls-sync` waits for the optional `lychee` URL pass. `sync` defaults to staged changes, then `HEAD~1..HEAD`, and emits `{doc, changedFiles, matchedRefs}` candidates. `i18n` reports structural drift between source docs and translations, while `lint` reports translated-document style issues. Both read `web/docs` and the Docusaurus folders in `web/i18n`; [`docs.i18n` in `oma-config.yaml`](../guide/configuration-reference.md) names other places. A check that finds no doc to read exits with an error. None of these subcommands auto-edits the docs.

### slide

`oma slide` operates on a working directory of 1920×1080 HTML slide fragments. A smallest working path is:

```bash
oma slide create --output-dir .agents/results/slides/demo
# author slide-01.html and meta.json in that directory
oma slide validate --workspace .agents/results/slides/demo --output json
oma slide preview --workspace .agents/results/slides/demo
oma slide bundle --workspace .agents/results/slides/demo
```

The quality gate reports overflow, overlap, and font-size findings. Use `--slide <file>` for a single-slide check and `--report-file <path>` with JSON output. Export only after validation:

```text
oma slide export pdf --workspace <dir> --output-file <file>
oma slide export png --workspace <dir> --output-dir <dir> --resolution 1080p
oma slide export pptx --workspace <dir> --output-file <file>
```

PPTX export is experimental: the text lies in text boxes above a picture of each slide, and `--pictures-only` leaves all text in the pictures. `slide import pptx <file>`, `slide asset fetch-video <url>`, and `slide style list|preview|get <slug>` cover input assets and style discovery. Use [oma-slide](../guide/content-and-research.md#slides-and-presentations) for authoring decisions and the fixed-stage constraints.

### scholar

Search papers and work metadata, then validate sidecars before sharing:

```bash
oma scholar search "vision language action" --limit 10
oma scholar resolve "Attention Is All You Need"
oma scholar get --section statements "knows:generated/reconvla/1.0.0"
oma scholar get "10.48550/arXiv.1706.03762"
oma scholar cite "10.1109/CVPR.2016.90" --style apa
oma scholar lint paper.knows.yaml
```

`search` can limit OpenAlex results with `--year-min` and add Semantic Scholar with `--always-fallback`. `get --section` accepts `statements`, `evidence`, `relations`, `artifacts`, or `citation`. `lint --lenient` demotes dangling cross-record references to warnings; `--fail-on-warning` makes warnings fail for CI. The CLI searches Knows and OpenAlex together, turns to Semantic Scholar when OpenAlex has no result, and lists a paper with the same title once; it does not submit sidecars upstream. `cite` prints a BibTeX, APA, or IEEE reference (`--style`) for a DOI or `arXiv:<id>` from the record its DOI registry holds; a field that record lacks is left out.

### explain

`/explain` is the authoring workflow. The CLI renders the draft that the workflow writes and validates the result:

```bash
oma explain render draft.md
oma explain render draft.md --template doc --theme card
oma explain lint draft.md
oma explain components flow
oma explain patch .agents/results/explain/2026-09-09-change.html --panel C panel.md
oma explain validate .agents/results/explain/2026-09-09-change.html
oma explain validate --input-dir .agents/results/explain --output json --report-file .agents/results/explain/report.json
```

`render` turns a Markdown draft (a file, or stdin with `-`) into one self-contained HTML page at `.agents/results/explain/{YYYY-MM-DD}-{slug}.html`; `--output-file` picks another path. The draft holds content only: one panel per `## ` heading, plus component blocks (`flow`, `sequence`, `tree`, `timeline`, `limits`, `annot`, `kv`, `callout`, `quiz`). The renderer computes the diagram layout, packs the panels into rows, and applies the theme (`--theme blueprint|card`, `--mode auto|light|dark`). `--style off|warn|strict` sets the prose check, and `strict` fails the render on any warning. `components [name]` prints the syntax of a component. `patch` replaces one panel from the draft embedded in the page. `render --template sheet|doc` chooses between a grid of panels and one column with a contents list. `lint` checks the prose of a draft without rendering it.

Pass a file or `--input-dir`, not both. Validation covers the self-contained HTML contract and reports machine-readable failures; it does not judge the accuracy of the explanation. See [Code Explainer](../guide/code-explainer.md).

## State, model, and memory inspection

The following families expose durable workflow state and model/provider diagnostics. Prefer `--dry-run` on cleanup-style actions and `--json` when another program will consume the result.

### state

```text
oma state list --json
oma state list --all-projects --project /path/to/project --search migration
oma state get <session-id> --json
oma state trajectory <session-id>
oma state trajectory <session-id> --open
oma state decisions list work --json
oma state verify --workflow work --session-id <session-id> --json
oma state verify --workflow work --checkpoint remediation-choice --instance <review-round> --session-id <session-id> --json
oma state archive --older-than 90d --dry-run --json
oma state purge --older-than 90d --dry-run --json
```

`state verify --workflow <name>` lists the decisions that a run of `work`, `ultrawork`, or `oma-mode` should have recorded and has not; its run receipts show which ones were due. With `--checkpoint` and `--instance` it checks a single decision of any workflow; list a workflow's checkpoints with `state decisions list <workflow>`. `state summary [session-id]` exports a session summary to the coordination store.

`state emit` records one [L1](../getting-started/glossary.md#l1-and-l2-memory) event with explicit category and session metadata. It refuses a decision that a workflow requires when it has no `instanceId`, which says what the decision is about. `state migrate` moves legacy sessions to the selected profile. `state repair` repairs malformed state files. `state decisions list` and `state inject-log list|get` inspect required decisions and injection audit entries. `state trajectory` joins a session's L1 events with the transcripts of the vendor sessions it ran on, giving one turn-by-turn ledger of prompts, model responses, tool calls, durations, and token usage; `--open` shows it in the web dashboard at `/trajectory`. Transcripts are read from each vendor's own session store: Claude Code, Codex, Antigravity, Grok, Qwen Code, Kiro, pi, Command Code, Kimi, DeepSeek Harness, and Cursor. `CLAUDE_CONFIG_DIR`, `CODEX_HOME`, `KIMI_SHARE_DIR`, and `DSH_HOME` are honored. Kiro timestamps only prompts, and Cursor records neither timestamps nor tool results, so a Cursor transcript is shown whole instead of being cut to the session. A vendor without a readable transcript appears with its L1 events only. `state activate`, `state archive`, and `state purge` are explicit actions; the old boolean action flags are rejected. Archive or purge only after reviewing a dry-run, because these commands change local state.

### model

```bash
oma model check --json
oma model check --owner openai --fail-on-drift
oma model probe openai/gpt-5 --timeout 30s --json
oma model propose --owner anthropic --json
```

`model check` compares the registry with live vendor lists and can probe new candidates. `model probe` tests one slug against its vendor CLI. `model propose` emits an `oma-config` `models:` patch; use `--write` only when you intend to change configuration. Vendor availability and quota can make probes fail even when a registry entry is valid.

### agent evidence commands

Native agent runs use an evidence-backed sequence:

```bash
SESSION_ID="session-$(date +%Y%m%d-%H%M%S)"
oma agent context docs --difficulty Medium
oma agent begin docs docs "$SESSION_ID" --workspace .
# Use the runId and claimPath printed by begin.
oma agent verify "<run-id>" --required
# Or record one check and its real exit code
oma agent verify "<run-id>" -- bun run test
oma agent finish "<run-id>" "<claim-path>"
# Inspect, then resume a session
oma agent resume "$SESSION_ID" --dry-run
```

`agent context` loads graph-selected context; `begin` starts a run, prints a generated run ID plus claim path, and warns when it finds no plan for the session in this checkout; `verify` receives that run ID and executes the pinned checks (`--required`), narrows them with `--affected`, or runs the command after `--` and records its exit code; `finish` receives the run ID and the claim file path. `agent resume <session-id> --dry-run` reports ready and reusable tasks, and `agent resume <session-id> --max-attempts <n>` (default `3`) retries only tasks allowed by the plan. `agent verify` and `agent resume` accept `--project-root <path>` to target another project. See [Agent results and resume](../guide/agent-results-and-resume.md) for the plan and claim shape. These commands are for the OMA execution contract; ordinary user work can use `agent spawn` or `agent review` instead.

### memory

```bash
oma memory status --json
oma memory keys --kind connection --dry-run --json
oma memory init --json
oma memory setup --port 3111 --dry-run --json
oma memory import --source claude --since 7d --dry-run --json
oma memory gc --scope sessions --keep 20 --dry-run --json
```

`memory gc --scope` accepts `all` (default), `sessions`, or `serena`. `--max-age <duration>` needs a unit, for example `50d`; `0` disables age-based pruning.

`memory keys` configures Honcho connection or embedding credentials; `--dry-run` previews destinations without reading or writing keys. `memory setup` prepares an AgentMemory endpoint and can optionally `--install` or `--start` it. `memory daemon` and `memory service` manage local process or OS-service integration. `memory maintain backup|prune|vacuum`, `memory retry drain`, `memory upgrade`, and `memory gc` are maintenance actions; inspect their JSON or dry-run output before applying them. A backup copies `~/.agentmemory` and, when AgentMemory keeps its store in another folder, that folder as `data-dir/`.

## Skill management

### Choosing a skill command

Start with the offline commands. Commands marked **live** call models through your configured vendor CLIs, which costs quota or money; most of them print a cost preview and ask for confirmation unless you pass `--yes`.

| Goal | Command | Model calls | Writes | Prerequisite |
|:-----|:--------|:------------|:-------|:-------------|
| Check description overlap between skills | `oma skill audit` | None | Nothing | Installed skills |
| Lint SKILL.md authoring | `oma skill lint [--skill <id>]` | None | Nothing | Installed skills |
| Replay recorded utility verdicts | `oma skill eval --skill <id>` (mock, the default) | None | Nothing | Task fixtures in `.agents/eval/<id>/` with recorded `_rollouts/`; at least 5 scoreable tasks for a decision |
| Measure skill utility | `oma skill eval --skill <id> --live [--record]` | **Live**: a baseline and a treatment arm per task (repeated with `--trials`), plus judge calls | `_rollouts/` only with `--record` | Task fixtures |

For "no coverage" or "insufficient" results, see [Troubleshooting](../guide/troubleshooting.md).

### skill audit {#skills-audit}

Check installed skills for overlapping descriptions, black-hole generalism, and library-size routing decay.

```text
oma skill audit [--json] [--output <format>]
```

**Options:**

| Flag | Description |
|:-----|:-----------|
| `--json` | Output as JSON for CI/CD |
| `--output <format>` | Output format (`text` or `json`) |

**What it checks:**
- **Pairwise description similarity**: TF-IDF cosine similarity between every pair of installed skills. Warns at ≥ 60%, fails at ≥ 75%.
- **Black-hole detection**: flags any skill whose mean similarity to all others is a positive outlier (≥ mean + 1.5 × stddev), indicating an over-generic description that could hijack routing.
- **Library-size decay**: warns when more than 60 skills are installed (routing accuracy decays logarithmically as the library grows).
- **Focus check**: warns when a skill sprawls into a bundle — more than 20 reference docs (`.md` files besides `SKILL.md`, vendored trees excluded) or a `SKILL.md` body over 25,000 chars. Focused skills outperform bundles (SkillsBench, arXiv:2602.12670); the fix is splitting, not deleting.

**Exit codes:** `0` all findings in warn band or none; `1` at least one fail-band pair.

**Examples:**
```bash
oma skill audit
oma skill audit --json | jq '.findings'
```

### skill lint {#skills-lint}

Detect per-skill authoring smells: quality defects inside a single `SKILL.md`, as opposed to `skill audit` which checks relations *between* skills. Based on the skill-smell taxonomy of arXiv:2607.01456 (over 99% of in-the-wild SKILL.md files carry at least one smell).

```text
oma skill lint [--skill <id>] [--json] [--output <format>]
```

**Options:**

| Flag | Description |
|:-----|:-----------|
| `--skill <id>` | Lint a single skill |
| `--json` | Output as JSON for CI/CD |
| `--output <format>` | Output format (`text` or `json`) |

**Smells:**

| Smell | Severity | Meaning |
|:------|:---------|:--------|
| `missing-name` | fail | frontmatter `name` absent or empty |
| `missing-description` | fail | frontmatter `description` absent or empty — routing depends on it |
| `weak-description` | warn | description under 40 chars — too thin to route on |
| `body-too-long` | warn | SKILL.md body over 500 lines — move detail into `resources/` behind progressive disclosure |
| `template-placeholder` | warn | leftover `{Placeholder}` text outside code spans |
| `broken-reference` | fail | references a `resources/`, `config/`, `scripts/`, or `assets/` file that does not exist |
| `verbose-description` | warn | description over 350 characters — keep routing triggers and exclusions in it and move operation details to references |
| `malformed-frontmatter` | fail | SKILL.md does not start with a valid YAML frontmatter mapping |
| `invalid-directory`, `missing-skill-file`, `unreadable-skill-file` | fail | the skill selected with `--skill` is not a directory, has no SKILL.md, or cannot be read |

**Exit codes:** `0` no fail-severity smells; `1` at least one fail smell.

**Examples:**
```bash
oma skill lint
oma skill lint --skill oma-scholar
oma skill lint --json | jq '.smells'
```

### skill eval {#skills-eval}

Measure per-skill utility: does loading a skill actually improve held-out task outcomes? This is the *utility* counterpart to `skill audit` (which measures description-boundary overlap). Where `audit` asks "are two skills redundant?", `eval` asks "does this skill help?"

```text
oma skill eval [--skill <id>] [--mock | --live] [--record] [--yes]
               [--against <path>]
               [--task-dir <path>] [--max-tasks <n>] [--trials <n>]
               [--neg-transfer] [--routing] [--require-coverage]
               [--json] [--output <format>]
```

**Options:**

| Flag | Description |
|:-----|:-----------|
| `--skill <id>` | Skill ID to evaluate (simple name, no path separators). Defaults to `_all`. |
| `--mock` | Replay recorded rollouts from `_rollouts/` (default; deterministic, no LLM dispatch). Safe for CI. |
| `--live` | Live agent dispatch — runs two arms (baseline and treatment) per task through internal dispatch. Prints a cost preview and asks for confirmation unless `--yes`. |
| `--against <path>` | Also run another `SKILL.md`, or a folder with one, and compare the texts. Needs `--live` and `--skill`. |
| `--record` | Write captured live rollouts (including judge verdicts) to `_rollouts/` for future `--mock` replay. Only meaningful with `--live`. |
| `--yes` | Skip the cost-preview confirmation prompt. Only meaningful with `--live`. |
| `--task-dir <path>` | Override the task fixture directory (must be inside the workspace root). Default: `.agents/eval/<skill>/`. |
| `--max-tasks <n>` | Cap number of tasks evaluated (applied in deterministic sort order). |
| `--trials <n>` | Repeat every arm n times in alternating order (1–10; only with `--live`). |
| `--neg-transfer` | Also sample same-domain neighbor tasks to detect negative transfer (off by default). |
| `--routing` | Measure activation: which installed skill the model would load for each task (`--live` measures; mock replays the recording). |
| `--require-coverage` | Exit non-zero when fewer than 5 tasks are found (prevents silent green in CI). |
| `--json` | Output as JSON for CI/CD |
| `--output <format>` | Output format (`text` or `json`) |

**How it works:**

For each task fixture in `.agents/eval/<skill>/`:
1. **Baseline arm** — the task prompt is dispatched without the skill loaded.
2. **Treatment arm** — `SKILL.md` is prepended to the prompt, then dispatched. The files of the skill lie in a folder that the prompt names.
3. Each arm is scored by its checker (judge by default; assert or regex for deterministic opt-ins; command for tasks that change a project).
4. `utilityLift = weighted_mean(treatment scores) − weighted_mean(baseline scores)`.

**Decisions:**

| Decision | Condition |
|:---------|:---------|
| `pass` | `utilityLift ≥ 5%` with at least 2 trials, and a 95% interval above zero |
| `warn` | `utilityLift > 0%`, but not enough for a `pass` |
| `fail` | `utilityLift ≤ 0%` (exit code 1) |
| `insufficient` | Fewer than 5 scoreable tasks (exit code 1 only with `--require-coverage`) |

**Recommended mode:** Use `--live` with judge checkers to measure actual skill utility. Use `--mock` to replay recorded judge verdicts offline or to run deterministic `assert`/`regex` contract checks.

**Mode selection:** flags alone choose the mode. A run is live only when `--live` is passed; mock replay is the default. No environment variable overrides this, so keep `--live` out of CI commands.

**Exit codes:** `0` pass or warn; `1` fail or insufficient-with-`--require-coverage`.

**Examples:**
```bash
# Replay recorded rollouts (CI-safe)
oma skill eval --skill oma-scholar

# Live run with cost preview
oma skill eval --skill oma-scholar --live

# Live run, record results for future mock replay, skip prompt
oma skill eval --skill oma-scholar --live --record --yes

# JSON output for CI
oma skill eval --skill oma-scholar --json

# Fail CI when no tasks exist
oma skill eval --skill oma-scholar --require-coverage

# Compare a shorter text with the installed one
oma skill eval --skill oma-scholar --live --trials 3 --against drafts/oma-scholar/SKILL.md

# Limit to 10 tasks
oma skill eval --skill oma-scholar --max-tasks 10
```

See the [Skill Utility Eval guide](../guide/skill-eval.md) for the `.agents/eval/` fixture format and checker types.

---

### help

Show help information.

```text
oma help
```

Displays the full help text with all available commands.

### version

Show the version number.

```text
oma version
```

Outputs the current CLI version and exits.

---

## Troubleshooting

| Symptom | Cause | Fix |
|:--------|:------|:----|
| `Unknown command: ... Use oma --help.` | A short alias (`viz`, `s`, `img`), a colon spelling (`agent:spawn`, `memory:init`), or a plural `skills audit` / `lint` / `eval` | Use the canonical path from [Aliases and removed spellings](#aliases) |
| `Unexpected argument for oma <path>. Use oma <replacement>.` | A renamed subcommand, such as `vault rm`, `search api <url>`, or `verify backend` | `vault delete`, `search api fetch <url>`, `verify agent backend` |
| `Removed option -r. Use --project-root.` (also `--root`, `--session`, `--timeout-minutes`, `--max-age-days`) | The option was renamed | Use the spelling the message prints: `--project-root`, `--session-id`, `--timeout`, `--expires-after` or `--max-age` |
| `Invalid duration: 30. Include a unit, e.g. 30s or 2m.` | A duration option such as `--expires-after` or `--max-age` got a bare number | Add a unit, for example `30d` |
| `Interval was rounded. Review with --dry-run, then re-run with --accept-rounded to register it.` | The `--every` value is not a clean cron step | Preview with `--dry-run`, then add `--accept-rounded` or use `--cron` |
| `Nothing to set: pass at least one of --gate, --budget-minutes, --end, --description` | `oma goal set` was run without a contract | Add `--gate`, `--budget-minutes`, `--end`, or `--description` |

For installation, vendor, hook, and schedule problems, see the [Troubleshooting guide](../guide/troubleshooting.md).

---

## Environment variables

| Variable | Description | Used By |
|:---------|:-----------|:--------|
| `OH_MY_AG_OUTPUT_FORMAT` | Set to `json` to make JSON the default output; an explicit `--output text` wins | Commands that use the shared `--json` / `--output` options |
| `MEMORIES_DIR` | Override the memories directory path | `agent status` |
| `OMA_GATE_TIMEOUT_MS` | Lower the 25-second stop-gate budget set by `oma goal set --gate` | persistent-mode Stop hook |

`oma skill eval` has no environment override for its mode; only `--live` makes a run live.

---

## Aliases and removed spellings {#aliases}

`oma` is the only alias: it is the short binary name for `oh-my-agent`, and both are installed with the package.

Older spellings are rejected with `Unknown command`, `Unexpected argument`, or `Removed option`. Use the canonical form:

| Old spelling | Use |
|:-------------|:----|
| `viz`, `s`, `img`, `vid`, `sl` | `visualize`, `search`, `image`, `video`, `slide` |
| Colon forms such as `agent:spawn`, `memory:init`, `schedule:add` | `agent spawn`, `memory init`, `schedule create` |
| `skills audit`, `skills lint`, `skills eval` | `skill audit`, `skill lint`, `skill eval` |
| `verify <agent-type>` | `verify agent <agent-type>` |
| `vault rm` | `vault delete` |
| `recap --tool gemini`, `memory import --source gemini` | No replacement: the Gemini CLI history reader was removed; Antigravity has its own (`--tool antigravity`) |
| `bridge <url>`, `OMA_BRIDGE_URL` | Point the MCP client at the URL itself; `oma bridge` always uses the project's shared server |
| `search api <url>`, `search api:search`, `search rss <url>`, `search rss:google` | `search api fetch <url>`, `search api search`, `search rss fetch <url>`, `search rss google` |
| `slide new`, `slide viewer`, `image list-vendors`, `video list-providers` | `slide create`, `slide preview`, `image vendor list`, `video provider list` |
| `-r`, `--root` | `--project-root` |
| `--session` | `--session-id` |
| `--timeout-minutes <n>` | `--timeout <duration>` |
| `--max-age-days <n>` | `--expires-after <duration>` (`schedule create`) or `--max-age <duration>` (`memory gc`) |

Only `schedule:run` and `serena daemon:gc` still resolve, so OS scheduler entries registered by older versions keep working.
