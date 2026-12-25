---
title: "Guide: Global Install"
sidebar_label: Global Installation
description: Install oh-my-agent into the OMA global home (~/.oma/) instead of per-project so the same skills, workflows, and rules apply across every project. Covers oma install --global, oma update --global, oma uninstall --global, OMA_HOME override, dual-install detection via oma doctor, and platform caveats (sudo refusal, CI, WSL, cwd=HOME guard).
---

## What is a global install?

By default, `oma install` scopes everything to the current project directory: the SSOT lives at `<cwd>/.agents/` and vendor configs are written into `<cwd>/.claude/`, `<cwd>/.codex/`, etc. A **global install** (`oma install --global`) installs oh-my-agent into the OMA global home instead, so the same skills, workflows, and rules are available in every project you open without repeating the install step. The SSOT lives at `~/.oma/.agents/`; vendor configs remain at `~/.claude/`, `~/.codex/`, etc.

## Project vs global comparison

| Aspect | Project (`oma install`) | Global (`oma install --global`, default OMA home) |
|--------|------------------------|--------------------------------|
| SSOT location | `<cwd>/.agents/` | `~/.oma/.agents/` |
| Hook wrapper | Per-vendor `<cwd>/.<host>/hooks/oma-hook.sh` (self-contained in repo) | One shared `~/.oma/hooks/oma-hook.sh`, referenced from each host's global config |
| Skills and workflows for the tools | `<cwd>/.agents/skills/` | `~/.agents/skills/`, with links to `~/.oma/.agents/` |
| Vendor configs | `<cwd>/.claude/`, `<cwd>/.codex/`, etc. | `~/.claude/`, `~/.codex/`, etc. |
| Lock file | `<cwd>/.agents/_install.lock` | `~/.oma/.agents/_install.lock` |
| Metadata | `<cwd>/.agents/skills/_version.json` (schemaVersion 2) | `~/.oma/.agents/skills/_version.json` (schemaVersion 2) |
| Use case | Per-project customization | Personal default across all projects |
| oma-config.yaml scope | Project-specific | User-wide baseline |

Both modes can coexist. `oma doctor` reports both installs if present and flags drift between them.

Most tools read the skills and workflows in `~/.agents/skills/` themselves. Claude Code, Hermes, and Kiro get links to them in a folder of their own.

Vendor configs go into the folder that the tool itself reads. When `CLAUDE_CONFIG_DIR` or `CODEX_HOME` names another folder, oma writes the agents, hooks, rules, settings, and the skill links of Claude Code there instead of into `~/.claude/` or `~/.codex/`. The same holds for `COPILOT_HOME`, `GROK_HOME`, `HERMES_HOME`, `KIMI_CODE_HOME`, `KIRO_HOME`, `MINIMAX_DATA_DIR`, `PI_CODING_AGENT_DIR`, `QODER_CONFIG_DIR`, `QWEN_HOME`, and `XDG_CONFIG_HOME` (OpenCode and Kilo). A blank value counts as not set. There is one exception. Some programs give each account a folder that mirrors the default one; its `skills` is a link into the default folder. Then oma writes into the default folder, because that reaches every account. If you change a variable later, the install in the other folder stays, and `oma uninstall --global` removes oma from every folder.

After a successful global install, verify the user-rooted files and resolved profile:

```bash
oma doctor --global --json
oma doctor --global --profile
```

The first command reports install and vendor health; the profile command shows the model plan used by agents. Keep `--global` (or `-g`): without it, both commands inspect the project in the current directory, with that project's configuration overlaid on the global defaults.

## First-run setup

The first time you run `oma install --global` on a machine, the install shows an explanatory note before proceeding:

```text
This is your first global install of oh-my-agent.
Scope:
  - SSOT: ~/.oma/.agents/  (all skills, workflows, rules)
  - Vendor configs: ~/.claude/, ~/.codex/, ~/.gemini/, ~/.qwen/  (symlinks + settings)
  - Lock file: ~/.oma/.agents/_install.lock
Existing per-project installs are not affected.

? Proceed with the global install? (y/N)
```

Confirm to continue. The install then follows the same interactive flow as a project install (language, model preset, project type, vendor selection).

After a successful install, the next steps are shown:

```text
1. Open your project in your IDE
2. Type /work to spawn a multi-agent workflow
3. Run `oma doctor` if anything looks off
```

## Caveats

### Sudo refused

`oma install` (in any mode) exits immediately when run under `sudo`:

```text
Refusing to install under sudo. Re-run as the target user (without sudo) — oma writes to your HOME and runs as your user.
```

Run the command as your normal user without `sudo`.

### CI environments

Running `oma install --global` inside a CI pipeline modifies the CI runner's HOME directory. This is usually undesirable. If you do need it (e.g., a bootstrapping pipeline), oma emits a warning:

```text
Running `oma install --global` in CI. This will modify the CI user's HOME. Proceeding because --yes / non-interactive mode is set.
```

The warning appears when `CI` is `true` or `1`. Those values already make the install non-interactive, so it proceeds with defaults and does not wait for input. Outside CI, `--yes` or `OMA_YES=1` gives the same non-interactive behavior.

### WSL: Linux HOME vs Windows USERPROFILE

When oma detects it is running inside Windows Subsystem for Linux, it prints:

```text
WSL detected: your $HOME (/home/<user>) is the WSL Linux home and is distinct
from your Windows %USERPROFILE%. oma will install only to the WSL HOME.
If you want a Windows-side install, re-run this command from PowerShell.
```

A WSL install and a PowerShell install are independent. If you want global coverage on both sides, run `oma install --global` once from WSL and once from PowerShell.

### cwd = HOME guard (project mode)

`oma link` and `oma update` (without `--global`) refuse to run while your current directory is your HOME. In project mode `<cwd>/.claude/settings.json` would be `~/.claude/settings.json` — your global Claude Code settings — and the project-scoped render would rewrite its `~/.oma/hooks/oma-hook.sh` commands to `$CLAUDE_PROJECT_DIR/...`, breaking every hook and the statusline in projects without their own `.claude/hooks/`. Use `oma link --global` / `oma update --global` for the global install instead, or `cd` into a project first.

If you run `oma install` (without `--global`) while your current directory is your HOME, oma warns you:

```text
You're running oma in your HOME directory without --global. This will scatter
files in ~/. Are you sure?
```

In non-interactive / CI mode this aborts automatically. Use `--global` if you intend a user-wide install.

## Relinking a global install

`oma link` regenerates vendor-native files from the SSOT without reinstalling. Like `install` and `update`, it resolves its target from the install context, so pass `--global` to reconcile `~/.oma/.agents/` — it works from any directory, not just `$HOME`:

```bash
# Regenerate every configured vendor in the global install
oma link --global

# Regenerate only opencode (e.g. after editing per-agent models in ~/.oma/.agents/oma-config.yaml)
oma link opencode --global
```

Without `--global`, `oma link` targets `<cwd>/.agents/` — so running it inside a project when your install is global reports that no `.agents/` directory was found there.

## Uninstall

```bash
# Preview what would be removed (never deletes anything)
oma uninstall --global --dry-run

# Remove the global install
oma uninstall --global
```

The uninstall command separates oma-owned files from user-owned files. It removes only the skills recorded as OMA-managed in `managed-skills.json` under `.agents/state/`; the `<!-- oma:generated -->` marker identifies generated prompt files. It also takes OMA's hooks, generated agents, and MCP entries out of every vendor folder, and removes the AgentMemory service, `oma-code`, and the timers that older versions set up for Serena. User-owned content (`oma-config.yaml`, `mcp.json`, skills not recorded as managed, and your own agents, workflows, and rules) is never deleted. Run `--dry-run` first to see the exact list.

To uninstall a project install, omit `--global`:

```bash
oma uninstall [--dry-run]
```

## OMA_HOME override

Set `OMA_HOME` to an absolute path to relocate OMA-owned global data:

```bash
OMA_HOME=/tmp/oma-test oma install --global
```

`OMA_HOME` is the global storage root, not a project install target. With the value above, global definitions live at `/tmp/oma-test/.agents/`; project install and link still use `<cwd>/.agents/`. Vendor-native settings and authentication stay outside `OMA_HOME`. Global OpenCode integration files are written to `~/.config/opencode/` under the actual HOME directory, or to `$XDG_CONFIG_HOME/opencode/` when that variable is set.

`OMA_STATE_HOME` is an explicit exception for profile/L1/project runtime storage: it must be absolute and contains `u/`. When unset, profiles follow `OMA_HOME`. `XDG_CONFIG_HOME` no longer relocates OMA state. OS Keychain secrets, AgentMemory/Honcho data, and managed toolchain caches stay with their existing owners.

## Global storage layout

Global data lives under `~/.oma` by default. When `OMA_HOME` is set, replace `~/.oma` with its value:

| Data | Location |
|---|---|
| Global definitions, config, install metadata | `~/.oma/.agents/` |
| Shared global hook wrapper (`oma-hook.sh`) | `~/.oma/hooks/` |
| Schedule manifest, captured environment, run logs | `~/.oma/schedule/` |
| Global backups | `~/.oma/backup/` |
| `oma-code` and the compilers it starts | `~/.oma/tools/oma-code/` |
| Vault key-name index | `~/.oma/state/vault-index.json` |
| Profiles, L1 sessions, project runtime | `~/.oma/u/<profile>/` (`<OMA_STATE_HOME>/u/<profile>/` when `OMA_STATE_HOME` is set) |

Global config supplies defaults. The nearest project `.agents/oma-config.*` and
its local overlay override them; different ancestor project roots are not merged.
See [Configuration loading](./oma-config-semantics.md#precedence-table) for the full order.
A project selecting `semantic_memory: none` keeps memory disabled even when the
global config selects AgentMemory.

## Existing installations

The home migration copies OMA-owned data from `~/.agents/` and `~/.config/oma/`
into the new layout. Originals remain, except verified OMA-owned skill directories
converted to discovery links: their original content is archived under
`~/.oma/backup/legacy-global-skills/` before the old path becomes a link to the migrated
skill. Existing destination files are not overwritten; conflicts and data in use
are reported for retry. Vault indexes
merge key names, without moving secret values out of the OS keychain. User
skills and foreign links remain in place; vendor authentication files are not
moved. Runtime readers use only
the new paths.

```bash
oma home migrate --dry-run --json
oma home migrate --json
oma schedule sync
```

Global install and update run the migration before writing their global files.
Project install/update use the unified roots without migrating unrelated global
data. The migration does not change OS job registrations; run `oma schedule sync`
after migration if schedules exist. Active services or runners can defer data;
finish those processes and rerun the migration.

## See also

- [Configuration loading](./oma-config-semantics.md): how global, project, and local config files merge
- [Existing project integration](./integration.md): project-mode install, verification, and rollback
- [Automated updates](./automated-updates.md): run `oma update` from CI
