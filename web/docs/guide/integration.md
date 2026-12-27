---
title: "Guide: Existing Project Integration"
sidebar_label: Existing Projects
description: Complete guide for adding oh-my-agent to an existing project, covering CLI path, manual path, verification, SSOT symlink structure, and what the installer does under the hood.
---

# Guide: Existing Project Integration

## Two integration paths

There are two ways to add oh-my-agent to an existing project:

1. **CLI path**: Run `oma` (or `npx oh-my-agent`) and follow the interactive prompts. Recommended for most users.
2. **Manual path**: Copy files and configure symlinks yourself. Useful for restricted environments or custom setups.

Both paths produce the same result: a `.agents/` directory (the SSOT) plus vendor-native generated files such as `.claude/agents/`, `.codex/agents/`, and `.qwen/agents/`.

---

## CLI path: step by step

### 1. Install the CLI

```bash
# Global install (recommended)
bun install --global oh-my-agent

# Or use npx for one-time runs
npx oh-my-agent
```

After global install, the `oma` (or `oh-my-agent`) command is available.

### 2. Navigate to your project root

```bash
cd /path/to/your/project
```

Run the installer from the project directory you want to configure. OMA writes the SSOT relative to its install root; a Git repository is recommended for review and rollback but is not required by the installer.

### 3. Run the installer

```bash
oma
```

The default command (no subcommand) launches the interactive installer.

### 4. Select project type

The installer asks **What type of project?** and offers a [skill preset](../getting-started/glossary.md#skill-preset): All, Fullstack, Fullstack Web, Fullstack Mobile, Frontend, Backend, Mobile, DevOps, Research, Content, or Custom (choose individual skills). Non-interactive runs use All. The skills in each preset are listed in [Installation → Presets](../getting-started/installation.md#presets).

### 5. Choose backend language (if applicable)

If you selected a preset that includes the backend skill, you are asked to choose a language variant:

- **Python**: Litestar/SQLAlchemy (default)
- **Node.js**: NestJS + Prisma
- **Rust**: Axum/Actix-web
- **Other / Auto-detect**: Configure later with `/stack-set`

### 6. Configure your tools

The installer asks **CLI tools to configure (deselect all to skip):** and offers Claude Code, Codex, Command Code, GitHub Copilot, Cursor, Grok, Kiro CLI, OpenCode, pi (Earendil), Antigravity CLI (agy), Hermes Agent, Kimi Code CLI, Qwen Code, and ZCode. Antigravity CLI, Hermes Agent, and Kimi Code CLI are not offered on Windows or when `CI` is set.

For each selected tool, it generates the vendor's native agent files, hooks, settings, and integration files. pi and OpenCode are extension paths. **ZCode** gets MCP servers only.

Most tools read the skills and workflows in `.agents/skills/` themselves. Claude Code, Hermes Agent, and Kiro CLI get symlinks in a folder of their own, for example `.claude/skills/`.

### 7. Recommended global git config

Near the end of `oma install` and `oma update`, the CLI inspects two **global** git settings that help multi-agent workflows:

| Key | Desired value | Why |
|:----|:--------------|:----|
| `rerere.enabled` | `true` | Reuse recorded resolution — multi-agent merges often hit the same conflicts; rerere replays your previous fix |
| `init.defaultBranch` | `main` | Consistent default branch name for new repos |

If a value is missing or different, the CLI offers an interactive confirm (default **yes**):

```text
Enable git rerere? (Recommended for multi-agent merge conflict reuse) (unset)
Set git init.defaultBranch to main? (Recommended global default) (currently "master")
```

Accepting runs the equivalent of:

```bash
git config --global rerere.enabled true
git config --global init.defaultBranch main
```

**Non-interactive paths** (`--yes`, `--ci`, `CI=true`, and `oma update` without a terminal) never write global git config. They only print a skip note with the manual fix commands.

`oma doctor` reports the same checks under **Git Config**, counts mismatches as issues, exposes them as `gitRecommended` in `--json` output, and can apply fixes interactively. Without a terminal it asks nothing and only reports them.

### 8. MCP configuration

There is no separate MCP prompt. When `oma-code` is the code-intelligence provider (the default), install and update write its MCP entry for the selected vendors. In a project install the entry looks like this:

```json
{
  "mcpServers": {
    "oma-code": {
      "command": "oma-code",
      "args": ["mcp"]
    }
  }
}
```

`oma-code` is a command of the `oh-my-agent` package. It starts the program that `oma install` has fetched for this version. If the program is missing, the server says which command fetches it.

### 9. Completion

The installer displays a summary of everything installed:
- List of installed skills
- Location of the skills directory
- Created symlinks
- Skipped items (if any)

Install and update also migrate legacy document locations to the [artifact layout](./artifact-layout.md). Existing files are preserved when names collide, and reports tied to execution evidence stay at their original paths. Preview the changes before upgrading:

```bash
oma docs migrate --dry-run
```

See [Migrate an existing project](./artifact-layout.md#migrate-an-existing-project) for the source paths, conflict handling, and manual command.

---

## Manual path

For environments where the interactive installer cannot run (CI pipelines, restricted shells, corporate machines). You still need the `oma` CLI for `oma link` and `oma memory init`; only the release download and the prompts are manual.

### Step 1: download and extract

```bash
# Download the tarball of the latest published release
VERSION=$(npm view oh-my-agent version)
curl -L "https://github.com/first-fluke/oh-my-agent/releases/download/cli-v${VERSION}/agent-skills.tar.gz" -o agent-skills.tar.gz

# Verify checksum
curl -L "https://github.com/first-fluke/oh-my-agent/releases/download/cli-v${VERSION}/agent-skills.tar.gz.sha256" -o agent-skills.tar.gz.sha256
sha256sum -c agent-skills.tar.gz.sha256

# Extract
tar -xzf agent-skills.tar.gz
```

### Step 2: copy files to your project

```bash
# Copy the contents of the core .agents/ directory (works whether or not the target exists)
mkdir -p /path/to/your/project/.agents
cp -R .agents/. /path/to/your/project/.agents/

# Regenerate vendor-native files from the SSOT
cd /path/to/your/project
oma link
```

`oma link` regenerates `.claude/`, `.codex/`, `.qwen/`, and related vendor-native files from `.agents/`: agents, hooks, skills, and workflow commands. Without a `vendors` list in `.agents/oma-config.yaml` it does this for every supported tool; name the ones you use to limit it, for example `oma link claude codex`. At runtime, OMA uses native dispatch only when the current runtime vendor matches the target vendor for that agent. Mixed-vendor setups still work, but non-matching agents fall back to external `oma agent spawn`.

For Qwen Code, generated Markdown definitions live in `.qwen/agents/`. Select an OMA role through the Agent tool's `subagent_type`, for example `backend-engineer`. Check the available definitions with `/agents manage` in Qwen Code. Native agents use the same [result lifecycle](./agent-results-and-resume.md) as CLI spawns: `oma agent begin`, `oma agent verify`, and `oma agent finish`. With `model_preset: free`, use `oma agent spawn` so the child receives the gateway configuration.

Qwen Code uses the same `code-intelligence-primer` as the other vendors. Like Claude Code, it registers the shared primer on `SessionStart` and `UserPromptSubmit`: guidance is injected once per session and again after compaction. The primer follows the configured provider (`oma-code`, Serena, or Gortex), includes deferred-tool guidance, and allows native fallback when the provider is unavailable or times out. Qwen does not add separate code-search blocking or provider-result tracking.

After updating the CLI, run `oma link qwen` to regenerate the hook settings and wrapper, then start a new Qwen session. Qwen Code only runs project hooks after you approve that exact configuration (`~/.qwen/hookApprovals.json`); `oma link` records that approval for the hooks it wrote, so neither the first interactive session nor `qwen -p` withholds them. It never approves hooks oma did not write and never overrides a rejection you made in Qwen. Hook output tests verify the integration contract; they do not guarantee which tool a model will choose.

### Step 3: configure user preferences

```bash
mkdir -p /path/to/your/project/.agents
cat > /path/to/your/project/.agents/oma-config.yaml << 'EOF'
language: en
date_format: ISO
timezone: UTC
model_preset: auto
EOF
```

### Step 4: initialize memory directory

```bash
oma memory init
# Or manually:
mkdir -p /path/to/your/project/.agents/state/memories
```

---

## Verification checklist

After installation (either path), verify everything is set up correctly:

```bash
# Run the doctor command for a full health check
oma doctor

# Check output format for CI
oma doctor --json
```

The doctor command checks, among other things:

| Check | What It Verifies |
|:------|:----------------|
| **CLI installations** | agy, claude, codex, qwen (version and availability) |
| **Authentication** | API key or OAuth status for each CLI |
| **MCP configuration** | `oma-code` MCP server setup for each CLI environment |
| **Skill status** | Which skills are installed and whether they are current |

Manual verification commands:

```bash
# Verify .agents/ directory exists
ls -la .agents/

# Verify skills are installed
ls .agents/skills/

# Verify symlinks point to correct targets
ls -la .claude/skills/

ls .agents/oma-config.yaml

# Verify memory directory
ls .agents/state/memories/ 2>/dev/null || echo "Memory not initialized"

# Check version
cat .agents/skills/_version.json 2>/dev/null
```

---

## Multi-IDE symlink structure (SSOT concept)

oh-my-agent uses a Single Source of Truth (SSOT) architecture. The `.agents/` directory is the only place where skills, workflows, configs, and agent definitions live. All IDE-specific directories contain only symlinks pointing back to `.agents/`.

### Directory layout

```text
your-project/
  .agents/                          # SSOT — the real files live here
    agents/                         # Agent definition files
      backend-engineer.md
      frontend-engineer.md
      qa-reviewer.md
      ...
    config/                         # Shipped auxiliary config files
      ...
    oma-config.yaml                 # User-owned project configuration
    mcp.json                        # MCP server configuration
    skills/                         # Installed skills
      _shared/                      # Shared resources across all skills
        core/                       # Core protocols and references
        runtime/                    # Runtime execution protocols
        conditional/                # Conditionally-loaded resources
      oma-frontend/                 # Frontend skill
      oma-backend/                  # Backend skill
      oma-qa/                       # QA skill
      ...
      work/                         # One folder per workflow (metadata.oma-kind: workflow)
        SKILL.md
      ...
    state/                          # Runtime coordination state
      memories/                     # Session, progress, task-board, lessons, experiments
      agent-runs/                   # Structured receipts, claims, verification evidence
      agent-plans/                  # Frozen execution plans
    results/                        # Human-readable result-*.md and domain reports
      plan-{sessionId}.json         # Current plan (generated by /plan)
  docs/
    decisions/                      # Approach proposals and ADRs (draft/accepted/superseded)
    plans/
      work/                         # Work plans and technical debt tracker
      contracts/                    # Adopted API contracts
  DESIGN.md                         # UI design system
  .claude/                          # Claude Code — skill symlinks + generated files
    skills/                         # -> .agents/skills/* (skills and available workflows)
    agents/                         # generated from .agents/agents/*
  .codex/                           # Codex — generated files; it reads .agents/skills/ itself
    agents/                         # generated from .agents/agents/*
```

### Why symlinks?

When `oma update` refreshes `.agents/`, every IDE that points at it picks up the change. Skills are stored once instead of being copied per IDE. Deleting `.claude/` does not remove your skills — the SSOT in `.agents/` stays intact. Symlinks are also small and diff cleanly in git.

---

## Safety tips and rollback strategy

### Before installation

1. **Commit your current work.** The installer creates new directories and files. Having a clean git state means you can `git checkout .` to undo everything.
2. **Check for existing `.agents/` directory.** If one exists from a different tool, back it up first. The installer will overwrite it.

### After installation

1. **Review what changed.** Run `git status` to inspect the SSOT, vendor integration files, and any document migration. For ignored runtime artifacts, also review the migration summary.
2. **Check `.gitignore`.** In a git repo, install/update/link automatically appends the runtime entries to your root `.gitignore` (`.antigravitycli/`, `.agents/results/`, `.agents/state/`, `.agents/backup/`, `docs/plans/`) — verify they landed. Most teams commit `.agents/` and `.claude/` to share the setup.

### Rollback

Preview and remove the OMA-managed files with the uninstaller first:

```bash
oma uninstall --dry-run
oma uninstall
```

It keeps `oma-config.yaml`, `mcp.json`, and skills it did not install. To remove the rest by hand:

```bash
# Remove the SSOT directory
rm -rf .agents/

# Remove IDE symlinks
rm -rf .claude/skills/ .claude/agents/
rm -rf .kiro/skills/  # if created
```

Or simply revert with git:

```bash
git checkout -- .agents/ .claude/
git clean -fd .agents/ .claude/
```

---

## What the installer does under the hood

When you run `oma` (the install command), here is exactly what happens:

### 1. Legacy migration

The installer checks for the old `.agent/` directory (singular) and migrates it to `.agents/` (plural) if found. It also applies the [artifact layout migration](./artifact-layout.md#migrate-an-existing-project), which consolidates decision documents and human-readable result reports. Update uses the same migration. Re-running it leaves an already migrated project unchanged.

### 2. Competitor detection

Interactive installation detects other agent tools and asks whether to uninstall them. The default is to keep them, including project-local `.omc` and `.omx` directories. Removal requires an explicit confirmation; `--yes`, `OMA_YES`, and CI installations keep other tools. `oma update` does not offer to uninstall them.

### 3. Tarball download

The installer downloads the latest release tarball from the oh-my-agent GitHub releases. This tarball contains the complete `.agents/` directory with all skills, shared resources, workflows, configs, and agent definitions.

### 4. Shared resources installation

`installShared()` copies the `_shared/` directory to `.agents/skills/_shared/`. This includes:

- `core/`: Skill routing, context loading, API contracts.
- `runtime/`: Memory protocol.
- `conditional/`: Resources loaded only when specific conditions are met (experiments and lessons, diagram engine).

### 5. Workflow installation

`installWorkflows()` copies every OMA workflow folder to `.agents/skills/{workflow}/` (such as `/work`, `/ultrawork`, and `/plan`), clearing any legacy workflow symlinks first so copies never write through old links. See [Workflows](../core-concepts/workflows.md) for the full list. Alongside it, `installHooks()`, `installAgents()`, and `installRules()` copy the hook, agent definition, and rule sources into `.agents/`.

### 6. Config installation

`installConfigs()` creates `.agents/mcp.json` and bootstraps the user-owned `.agents/oma-config.yaml`. Existing user files are preserved unless `--force` is used; `oma update` also keeps the user config and appends new top-level template keys when needed.

### 7. Skill installation

For each selected skill, `installSkill()` copies the skill directory to `.agents/skills/{skill-name}/`. If a variant was selected (e.g., Python for backend), it also copies that variant into the skill's `stack/` directory and removes the redundant `variants/` directory. A skill installed without a variant, such as oma-mobile, keeps its `variants/` directory, which its SKILL.md reads directly.

### 8. Vendor adaptations

`installVendorAdaptations()` installs IDE-specific files for the selected supported vendors:

- Agent definitions (`.claude/agents/*.md`, `.codex/agents/*.toml`, `.qwen/agents/*.md`)
- Hook configurations (`.claude/hooks/`, `.codex/hooks.json`)
- Settings files and the shared vendor integration doc (`AGENTS.md` only, Claude Code ≥ 2.1.277 included). `CLAUDE.md` and `GEMINI.md` never get an OMA block; an existing user-owned `CLAUDE.md` only receives an `@AGENTS.md` import line so Claude Code does not skip `AGENTS.md`

Codex gates its hooks behind a one-time trust step, so `.codex/hooks.json` does not run until you review it once via the Codex `/hooks` browser. See [Codex Hook Trust](/docs/guide/codex-hook-trust) for details.

### 9. CLI symlinks

`linkSharedWorkflows()` exposes workflows in the shared skill folder: in a project, OMA's workflows already live directly at `.agents/skills/{workflow}/SKILL.md` as real files (and any user-created `.agents/workflows/{name}.md` is linked at `.agents/skills/{name}/SKILL.md`); in a global install, `~/.agents/skills/{workflow}` is a directory link to `~/.oma/.agents/skills/{workflow}`.

`createVendorSymlinks()` and `createVendorWorkflowSymlinks()` create directory symlinks for the tools that read only a folder of their own (`.claude/skills/`, `.kiro/skills/`, `~/.hermes/skills/oma/`):

- `.claude/skills/{skill}` -> `../../.agents/skills/{skill}`
- `.claude/skills/{workflow}` -> `../../.agents/skills/{workflow}`

Entries that OMA made in the folder of any other tool are removed. Your own files there stay.

Vendor-native agent files are generated from `.agents/agents/` by `oma link`, `oma install`, or `oma update` rather than symlinked directly.

### 10. Recommended git config + MCP

As described in the CLI path above, install/update optionally configure recommended **global** git settings (`rerere.enabled`, `init.defaultBranch`) via interactive consent, and may configure MCP settings where applicable.

---

## See also

- [Global install](./global-install.md): install once for every project
- [Configuration loading](./oma-config-semantics.md)
- [Per-agent model configuration](./per-agent-models.md): choose the model and CLI for each agent
- [Codex hook trust](./codex-hook-trust.md): the one-time `/hooks` step for Codex
- [Codex permissions](./codex-permissions.md): the setting for agent reports in a Codex session you start yourself
- [Automated updates](./automated-updates.md): keep the install current from CI
- [Artifact layout](./artifact-layout.md): document locations, promotion, and migration
