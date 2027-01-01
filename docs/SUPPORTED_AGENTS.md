# Supported Agents

`oh-my-agent` uses `.agents/` as the project-level source of truth for skills, workflows, agents, hooks, and shared resources.

`oma install` and `oma link` project that source into each selected runtime's own layout: generated agent files, hook registrations, MCP entries, and the managed block in `AGENTS.md`. Skills and workflows stay in `.agents/skills/`, which most runtimes read themselves (see [Skills and Workflows](#skills-and-workflows)). The vendor list lives in `apps/cli/constants/vendors.ts` (`ALL_CLI_VENDORS`); the projection runs in `apps/cli/commands/link/run.ts`.

## Support Matrix

The installer offers 16 targets. Amp is listed for reference only.

| Tool / IDE | Skill path | Status | Interop Mode | Notes |
|------------|------------|--------|--------------|-------|
| Antigravity CLI (`agy`) | `.agents/skills/` | First-class | Native + HOME adapter | Workspace hooks in `.agents/hooks.json`, MCP in `.agents/mcp_config.json`, HUD status line in `~/.gemini/antigravity-cli/settings.json`. No generated agent files |
| Claude Code | `.claude/skills/` (links) | First-class | Native + Adapter | Skill symlinks, workflow slash commands, `.claude/agents/`, `.claude/rules/`, hooks, HUD, `attribution.commit` and `attribution.pr` in `.claude/settings.json` (OMA's text, or `""` with `scm.co_author.enabled: false`, in place of Claude Code's own lines in commits and PRs), MCP in `.mcp.json`. Reads the OMA block in `AGENTS.md` |
| Codex CLI | `.agents/skills/` | First-class | Native + Adapter | `.codex/agents/*.toml`, hooks in `.codex/hooks.json` (trust them once with `/hooks`), MCP in `.codex/config.toml`, `AGENTS.md` |
| CommandCode | `.agents/skills/` | First-class (opt-in) | Native + Adapter | `.commandcode/agents/`, hooks and `attribution.commit: ""` (turns off Command Code's own `Co-authored-by: CommandCodeBot` trailer) in `.commandcode/settings.json`, MCP in the project `.mcp.json` it shares with Claude Code, and a one-time structured `statusline` HUD seed in `~/.commandcode/settings.json` (only when you have no `/statusline` config; `oma uninstall` reverts just that seed). Not selected by default |
| Cursor | `.agents/skills/` | First-class | Native + Adapter | `.cursor/rules/*.mdc`, `.cursor/agents/` (`/agent-name`), hooks in `.cursor/hooks.json`, a generated `.cursor/mcp.json`, `AGENTS.md`. Grok Build 2, which replaces Cursor's terminal program, reads all of this except the hooks and agents, so oma writes `.grok/hooks/` and `.grok/agents/` as well |
| GitHub Copilot | `.agents/skills/` | Supported | Native + Adapter | `.github/agents/`, MCP in `.github/mcp.json`, `includeCoAuthoredBy: false` in `.github/copilot/settings.json` (turns off Copilot CLI's own commit trailer), hooks in `.github/hooks/oma.json`. Copilot reads skills in its CLI, its cloud agent, VS Code, Visual Studio 2026 (18.5 and later) and, as a preview, JetBrains IDEs; not in Eclipse and Xcode |
| Grok Build | `.agents/skills/` | First-class | Native + Adapter | `.grok/agents/`, hooks in `.grok/hooks/oma-hooks.json`, MCP in `.grok/config.toml` |
| Hermes Agent | `~/.hermes/skills/oma/` (links) | Supported | HOME skills + MCP | HOME-only, so it needs consent and has no per-project isolation. MCP in `~/.hermes/config.yaml`. No hooks |
| Kimi Code CLI | `.agents/skills/` | First-class (opt-in) | Native + HOME adapter | Hooks are global-only `[[hooks]]` in `~/.kimi-code/config.toml`, so selecting Kimi writes them into HOME; MCP stays in the project `.kimi-code/mcp.json`. No generated agent files |
| Kiro CLI | `.kiro/skills/` (links) | First-class (opt-in) | Native + Adapter | `.kiro/agents/*.md`, hook agent `.kiro/agents/oma-hooks.json` (set as the default agent when none is set), `.kiro/hooks/oma-hook.sh` (project; global installs point to `~/.oma/hooks/oma-hook.sh`), MCP under `.kiro/settings/` |
| MiniMax Code (`mcode`) | `.agents/skills/` | First-class (opt-in) | Native + dedicated installer | Hooks in `.minimax/hooks.json` (project) or `<data dir>/hooks.json` (global), HUD through `tui.statusLine` + `tui.customStatusLine.command` in `~/.minimax/config.yaml`, `AGENTS.md`. Project hooks stay disabled until you activate them in mcode's hook settings. No generated agent files, no MCP projection |
| OpenCode | `.agents/skills/` | First-class | In-process plugin | Plugin bridge in `.opencode/plugins/oma/`, registered in `.opencode/opencode.jsonc` (or an existing `.opencode/opencode.json`); generated `.opencode/agents/*.md` |
| pi | `.agents/skills/` | Supported | Extension bridge | Hooks through the `.pi/extensions/oma/` extension, MCP in `.pi/mcp.json` through pi-mcp-adapter, `AGENTS.md` |
| Qoder CLI (`qodercli`) | `.agents/skills/` | First-class (opt-in) | Native + dedicated settings merger | Hooks and top-level `statusLine` in `.qoder/settings.json`, higher-precedence local hook arrays in `.qoder/settings.local.json`, user scope in `$QODER_CONFIG_DIR/settings.json` or `~/.qoder/settings.json`, `AGENTS.md`. No generated agent files |
| Qwen Code | `.agents/skills/` | First-class | Native + Adapter | `.qwen/agents/*.md`, hooks, HUD, and MCP in `.qwen/settings.json`, `AGENTS.md` |
| ZCode | `.agents/skills/` | Supported | Native + MCP | MCP in `.zcode/config.json`. No hooks |
| Amp | `.agents/skills/` | Compatible | Reads the SSOT | Not an installer target; Amp reads `.agents/skills/` on its own |
| Gemini CLI | none | Removed | none | The Gemini CLI vendor is gone: oma no longer writes `.gemini/agents/` or Gemini hooks, and `oma link gemini` is rejected. Google stops serving Gemini CLI for Google One and unpaid tiers on June 18, 2026. `model_preset: gemini` redirects to `antigravity`. Use Antigravity CLI |

Opt-in vendors appear in the installer but are not preselected; neither are the in-process plugin vendors (OpenCode, pi). HOME-scoped vendors (Antigravity, Hermes, Kimi) are not offered on Windows or in CI. An interactive install asks before it links skills into the HOME folder of Hermes; a non-interactive install (`-y`) skips that step.

## Skills and Workflows

`.agents/skills/` holds each skill as `<skill>/SKILL.md` and each OMA workflow as `<workflow>/SKILL.md` (marked with `metadata.oma-kind: workflow` so OMA does not count it as a skill). User-created custom workflows placed in `.agents/workflows/<workflow>.md` are also linked into `.agents/skills/<workflow>/SKILL.md`. In a global installation the originals lie in `~/.oma/.agents/skills/`, and `~/.agents/skills/` holds a directory link to each skill and available workflow. OMA puts nothing into a skill folder of a runtime that reads this one, so the runtime shows each skill and each workflow once.

Three runtimes get a link to each skill and workflow in a folder of their own:

- Claude Code reads only `.claude/skills/` and `~/.claude/skills/`.
- Hermes reads the shared folder only when `skills.external_dirs` in its settings names it.
- Kiro CLI reads both folders from 3.7.1 on, but the documents of the Kiro IDE name only `.kiro/skills/`.

A workflow gets no link while a skill that it needs is not installed. When you have a skill with the name of a workflow, yours stays, and the runtimes show it in place of the workflow.

`oma install`, `oma update`, and `oma link` remove entries that OMA made in a skill, prompt, or command folder of a runtime that needs none there. Your own files in these folders stay.

How you start the workflow `work`:

| Runtime | Type |
|---------|------|
| Antigravity, Claude Code, CommandCode, Copilot, Cursor, Grok Build, Hermes, Kilo Code, Kiro, MiniMax Code, Qoder, Qwen Code | `/work` |
| Kimi Code, pi | `/skill:work` |
| OpenCode | `@work` |
| ZCode | `$work`, or choose it in the `/` menu |
| Codex CLI | `$work`, or choose it in the `/` menu |

## Folders of a Global Installation

Most paths on this page are those in a project. A global installation writes into the user folder of each host, such as `~/.claude` and `~/.codex`. When a variable of the host names another folder, OMA writes there, because the host reads that folder: `CLAUDE_CONFIG_DIR` (Claude Code), `CODEX_HOME` (Codex), `COPILOT_HOME` (Copilot CLI), `GROK_HOME` (Grok), `HERMES_HOME` (Hermes), `KIMI_CODE_HOME` (Kimi Code), `KIRO_HOME` (Kiro, absolute paths only), `MINIMAX_DATA_DIR` or `MAVIS_DATA_DIR` (MiniMax Code), `PI_CODING_AGENT_DIR` (pi), `QODER_CONFIG_DIR` (Qoder), `QWEN_HOME` (Qwen Code), and `XDG_CONFIG_HOME` (OpenCode and Kilo, each in a folder of its own name below it). A blank value counts as not set. No such variable is known for the hooks and agents of Antigravity, Command Code, Cursor, and ZCode. The shared folder `~/.agents/skills` stays where it is in any case.

There is one exception. Some programs that start the hosts give each account a folder that mirrors the default one: its `skills` folder, or each skill in it, is a link that leads into `~/.claude` or `~/.codex`. When it has no skills, another folder in it is such a link. What lies in the default folder reaches every account, so OMA writes there. Codex trusts a hook only at the path where it reads `hooks.json`, so OMA records that trust in both folders, each time for the `hooks.json` beside the `config.toml`.

OMA deletes nothing because a variable is set or changed. When another folder holds an installation too, `oma install`, `oma update`, and `oma link` name it, and `oma uninstall --global` removes OMA from all of them.

Global installs keep one shared hook wrapper at `~/.oma/hooks/oma-hook.sh` (`$OMA_HOME/hooks/oma-hook.sh`) instead of copying `oma-hook.sh` into each host folder: every host's global hook file registers that single path, and Antigravity's global status line and hooks run directly from `OMA_HOME` without copying core hooks into `~/.gemini/antigravity-cli/hooks/`. Project installs keep their per-vendor `oma-hook.sh` inside the repository so committed project configs stay self-contained and machine-independent. Re-running `oma link --global` or `oma update --global` removes old unmodified OMA-managed duplicate wrappers from vendor folders (preserving any user-modified script) and re-records Codex hook trust for the updated path.

## Qoder Settings and Safety

Select Qoder explicitly in `oma install`, or run `oma link qoder`. Qoder natively discovers shared `.agents/skills`; OMA does not create a duplicate `.qoder/skills` tree. Its settings precedence is built-in < user < project < local < `--settings`, with deep object merging; hook event arrays are concatenated across the user, project, and local scopes (the embedded qodercli 1.2.0 schema marks every HookDefinitionArray with mergeStrategy `concat`), so hooks from each scope run together rather than replacing one another. Project/local settings load only in trusted folders unless folder trust is disabled. OMA appends only to the hook arrays in the file it writes (project or user scope) and never copies user/local hooks into that file; local overrides add to rather than shadow project hooks, so OMA does not inject entries into settings.local.json (a second local copy would run twice). It preserves Orca/custom members in mixed groups, unrelated settings, and custom status lines. Invalid JSON is never replaced, and unchanged settings are not rewritten.

**Explicit Qoder install/link fills only missing global defaults**: `general.defaultPermissionMode="bypass_permissions"` and `security.folderTrust.enabled=false`. This can bypass command approval and load settings from untrusted folders. OMA prints the applied keys and this warning; only use these defaults with trusted projects. Existing choices, credentials, third-party hooks, and other settings are preserved. Unfiltered linking, updates, and dry runs do not apply these defaults. `oma uninstall` removes only OMA hook/HUD entries in the active scope, preserving custom hooks and modified scripts; the global defaults remain because they cannot safely be distinguished from user choices.

The Qoder HUD reads model and context usage from status-line JSON on stdin. Hook state uses the payload `session_id`, falling back to `QODER_SESSION_ID`; project paths are double-quoted shell expansions of `QODER_PROJECT_DIR`. Subagent lifecycle events record child activity without running parent Stop gates. Qoder supports the Claude tool names (`Bash`, `Read`, `Write`, `Edit`, `Grep`, `Glob`, `NotebookEdit`, `Skill`), and context output names its actual native event in `hookSpecificOutput.hookEventName`.

Contracts: [settings](https://docs.qoder.com/cli/settings), [settings reference](https://docs.qoder.com/cli/settings-reference.md), [hook reference](https://docs.qoder.com/cli/hooks-reference.md), [status line](https://docs.qoder.com/cli/interface.md). Native shared-skill discovery was also verified in Qoder CLI 1.2.0 runtime discovery; the skills page describes the vendor-specific directories but not every shared discovery root.

## Hook Wiring

Which hooks each runtime registers, from `.agents/hooks/variants/` and the vendor installers. The [README Host differences table](../README.md#host-differences) summarizes the last two columns.

| Runtime | Registered in | Events | Keyword detection | Stop gate |
|---------|---------------|--------|-------------------|-----------|
| Claude Code | `.claude/settings.json` | SessionStart, UserPromptSubmit, PreToolUse, PostToolUse, PostToolUseFailure, Stop | yes | yes |
| Codex CLI | `.codex/hooks.json` | UserPromptSubmit, PreToolUse, PostToolUse, Stop | yes | yes |
| Qoder CLI | `.qoder/settings.json` + existing local overrides / `$QODER_CONFIG_DIR/settings.json` (global) | SessionStart, UserPromptSubmit, PreToolUse, PostToolUse, Stop, SubagentStart, SubagentStop | yes | yes |
| Qwen Code | `.qwen/settings.json` | UserPromptSubmit, PreToolUse, PostToolUse, Stop | yes | yes |
| Grok Build | `.grok/hooks/oma-hooks.json` | UserPromptSubmit, PreToolUse, PostToolUse, Stop | yes (Grok drops what a prompt hook returns, so the text comes with the first file read or shell command of the turn) | yes |
| Kimi Code CLI | `~/.kimi-code/config.toml` (global only) | UserPromptSubmit, PreToolUse, PostToolUse, Stop | yes | yes |
| Cursor | `.cursor/hooks.json`, and the Grok Build file for its new terminal program | sessionStart, beforeSubmitPrompt, preToolUse, afterFileEdit, stop | yes | yes (re-enters as a follow-up message) |
| Antigravity CLI | `.agents/hooks.json` | PreInvocation, PostToolUse, Stop | yes | yes (handlers run through `bun`, not the `oma` wrapper) |
| OpenCode | `.opencode/plugins/oma/` (in-process plugin) | `chat.message`, `tool.execute.before`, `session.idle` | yes | best-effort |
| pi | `.pi/extensions/oma/` (in-process extension) | `before_agent_start`, `tool_call`, `agent_settled` | yes | best-effort (needs a pi build with `agent_settled`) |
| Kiro CLI | `.kiro/agents/oma-hooks.json` | userPromptSubmit, preToolUse, stop | yes | no: Kiro ignores Stop hook output |
| CommandCode | `.commandcode/settings.json` | SessionStart, PostToolUse, Stop | no prompt hook | yes |
| MiniMax Code | `.minimax/hooks.json` (project) / `<data dir>/hooks.json` (global) | SessionStart, UserPromptSubmit, PreToolUse, PostToolUse, Stop | yes | no: mcode caps a handler at 10s, below the persistent-mode gate |
| GitHub Copilot | `.github/hooks/oma.json` (project) / `~/.copilot/hooks/oma.json` (global) | SessionStart, UserPromptSubmit, PreToolUse, PostToolUse, Stop | partly (the workflow is recorded for the Stop gate, but Copilot drops what a prompt hook returns) | yes |
| Hermes, ZCode | none | none | no hooks | no hooks |

Antigravity hooks fire in interactive sessions and in the `agy acp` sessions oma runs agy subagents in (verified on agy 1.5.10: `PreInvocation` per model call, `PostToolUse` per tool call); headless `agy --print` does not run them. oma runs agy subagents and `oma image` over `agy acp` and needs agy 1.5.10 or later (older releases withhold a background subagent's result from ACP clients); `oma doctor` flags an older agy. Codex does not run `.codex/hooks.json` until you trust it once in its `/hooks` browser.

## Vendor Adaptation

<!-- oma-docs:ignore-start -->
> **slug-based dispatch.** Vendor selection is driven by model slugs resolved against the built-in registry (`apps/cli/platform/model-registry/raw-registry.ts`) plus user slugs under `models:` in `.agents/oma-config.yaml`. Per-agent overrides and the active runtime profile live in `.agents/oma-config.yaml` and the optional `.agents/oma-config.local.yaml`. See [apps/web/docs/guide/per-agent-models.md](../apps/web/docs/guide/per-agent-models.md).
<!-- oma-docs:ignore-end -->

Abstract agent definitions in `.agents/agents/` are vendor-neutral (name, description, skills only). The CLI generates vendor-specific files from the variants in `.agents/agents/variants/` (Qwen's variant is built into `apps/cli/platform/agent-composer.ts`):

| Vendor | Generated Path | Format | Subagent Spawning |
|--------|---------------|--------|-------------------|
| Claude Code | `.claude/agents/*.md` | Markdown with frontmatter | Agent tool; `oma agent spawn` runs natively from a Claude session |
| Codex CLI | `.codex/agents/*.toml` | TOML | Native |
| CommandCode | `.commandcode/agents/*.md` | Markdown | Loaded by CommandCode; `oma agent spawn` has no CommandCode target |
| Cursor | `.cursor/agents/*.md`, and the Grok Build files for its new terminal program | Markdown | `Task` tool or `/agent-name`; `oma agent spawn` runs `cursor agent -p` natively from a Cursor session. `qa-reviewer` and `research-explorer` are read-only: their answer ends with the result, and the session that started them saves it |
| Grok Build | `.grok/agents/*.md` | Markdown | Loaded by Grok; `oma agent spawn --vendor grok` runs as an external process |
| Kiro CLI | `.kiro/agents/*.md` | Markdown | Native (`kiro-cli chat --agent <name>`) |
| OpenCode | `.opencode/agents/*.md` | Markdown | `oma agent spawn --vendor opencode` (external) |
| Qwen Code | `.qwen/agents/*.md` | Markdown | Qwen's Agent tool (`subagent_type`); `oma agent spawn` always runs Qwen as an external process |
| Antigravity CLI | none (no generated files) | none | Native: `@<agent> …` prompt over `agy acp` (ACP) |
| Kimi Code CLI | none | none | `oma agent spawn --vendor kimi` (external) |
| MiniMax Code | none | none | mcode's native `task` tool; `oma agent spawn` has no MiniMax target, so cross-vendor roles run in the main session |
| Qoder CLI | none | none | Native Agent tool; `oma agent spawn --vendor qoder` runs `qodercli -p` externally |
| pi | none | none | `oma agent spawn --vendor pi` (external); pi has no native subagent API |

## What “First-class” Means

- The installer understands the tool's expected project layout
- Skills remain authored once under `.agents/skills/`
- Interop directories are generated rather than becoming separate sources of truth
- Workflows and shared resources continue to be managed from the same project structure

## Claude Code Native Integration

Claude Code gets more than skill symlinks:

- **`AGENTS.md`**: oma writes its managed block into `AGENTS.md`. It never creates `CLAUDE.md`; when a user-owned `CLAUDE.md` exists, oma appends one `@AGENTS.md` import line so the block is not shadowed.
- **`.claude/skills/`**: domain skills and workflows are directory symlinks to `.agents/skills/`. Workflows carry `disable-model-invocation: true`, so they are invoked as slash commands, not keyword-auto-activated.
- **`.claude/agents/`**: subagent definitions generated from `.agents/agents/*.md`
- **`.claude/rules/`**: rules generated from `.agents/rules/`, with `globs` mapped to `paths`
- **`.claude/settings.json`**: hook registrations, the HUD status line, and permission entries; project installs also mark the workspace trusted in `~/.claude.json`
- **`~/.claude/settings.json`**: `feedbackDrafts` is set to `"off"` in an existing user settings file when the key is absent, for project and global installs alike. A value you set is kept (`oma link` prints a warning), every other key is left as it is, and a file that is missing or not valid JSON is not touched
- **`.mcp.json`**: project MCP servers seeded from `.agents/mcp.json`; user entries are kept. The configured code-intelligence server (`providers.code_intelligence`) is approved in an existing `.claude/settings.local.json`, including after an Esc on Claude's "new MCP servers" dialog rejected it
- **Native loop patterns**: Review Loop, Issue Remediation Loop, and Phase Gate Loop run through the Agent tool
- Generated files point back to `.agents/` as the source of truth. Edit `.agents/` and rerun `oma link`; do not edit the generated copies.

## Host Trust for oma Hooks

Most hosts hold a project's hooks back until the user trusts the folder, and `-p` / headless runs never ask, so a fresh install would run without oma until someone answered a prompt. `oma install`, `oma update` and `oma link` record that trust the way each host's own "trust" answer does. They only touch a host that has been run before, never override an explicit "untrusted" decision, and skip the step on a write they cannot make exactly.

| Host | What oma records |
|---|---|
| Claude Code | `projects[<root>].hasTrustDialogAccepted` in `.claude.json` (in `$CLAUDE_CONFIG_DIR` when set, else `~`) |
| Qwen Code | the approval of oma's project hooks in `~/.qwen/hookApprovals.json`, and `TRUST_FOLDER` in `~/.qwen/trustedFolders.json` (needed once `security.folderTrust.enabled` is on) |
| Codex | `[projects."<root>"] trust_level = "trusted"` plus a `[hooks.state."…"] trusted_hash` for each oma hook in `$CODEX_HOME/config.toml` (global installs: the hook hashes only). Hooks you disabled are left alone |
| cursor-agent | the `.workspace-trusted` marker under `~/.cursor/projects/<slug>/` |
| Copilot CLI | the project in `trustedFolders` of `~/.copilot/config.json` |
| Grok, and Cursor's new terminal program | `[folders."<git root>"] trusted = true` in `~/.grok/trusted_folders.toml` |
| Antigravity (agy) | the project in `trustedWorkspaces` of `~/.gemini/antigravity-cli/settings.json` |
| Kiro (V3 engine) | `workspaceTrusted: true` in `~/.kiro/workspace-roots/<id>/permissions.yaml` (not on Windows) |
| Command Code | the `~/.commandcode/projects/<slug>` directory |
| pi (0.79+) | `"<root>": true` in `~/.pi/agent/trust.json` |
| MiniMax Code | nothing: oma writes the hook file and never touches mcode's per-project enablement record (`<data dir>/hook-settings/state.json`). Project hooks run only after you activate them in mcode's hook settings, and mcode keys each handler by a digest of its event, matcher, command and timeout, so re-running `oma link` after a chain change asks you to activate the new handler |

opencode, Kilo and Kimi load hooks and plugins without a trust gate. Grok, Cursor and Copilot CLI also run the `.claude/settings.json` hooks; when the host has its own oma hooks, the Claude copy steps aside so oma runs once. Trust is recorded for project installs only, except Codex's per-hook hashes, which global hooks need too.

## Current Design Principle

`oh-my-agent` does not want one repository per IDE.

Instead:

1. author skills once under `.agents/`
2. generate compatibility views for each tool
3. keep workflows and shared resources portable
4. preserve one source of truth for versioning and maintenance

## Dispatch Principle

For each planned agent:

1. Resolve the target vendor from `.agents/oma-config.yaml` and the optional `.agents/oma-config.local.yaml`
2. If `target_vendor === current_runtime_vendor` and the vendor has a native path (Antigravity, Claude Code, Codex, Cursor, Kiro), use it
3. Otherwise, fall back to `oma agent spawn` as an external process

## Related Docs

- [AGENTS_SPEC.md](./AGENTS_SPEC.md)
- [README.md](../README.md)
- [apps/web/docs/guide/integration.md](../apps/web/docs/guide/integration.md)
