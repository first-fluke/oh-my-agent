---
title: Important Defaults
description: The oh-my-agent defaults that affect routing, model selection, providers, updates, telemetry, browser MCP, Serena transport, and workflow recovery.
---

# Important Defaults

These defaults apply to the installed OMA runtime. Loading one skill with
`skills use` supplies instructions without configuring project hooks, providers,
or services. Start with [Choose a setup](./choose-setup.md) to select that task
path or a runtime installation.

Defaults are selected to make a first project usable while keeping user-owned configuration stable. They are resolved at runtime, so an omitted key can behave differently from an explicit empty value. Start here when the harness works but behaves differently from your expectation.

## Defaults that affect the first run

| Area | Default | Consequence | Override |
|---|---|---|---|
| Response language | Saved language, otherwise system language; `en` fallback | Install detects the language without prompting. Regional locales map to a supported base language, such as `ko_KR.UTF-8` → `ko`; unsupported locales use `en`. The user's prompt language takes priority over this setting. | `language` in `.agents/oma-config.yaml` |
| Model routing ([model preset](./glossary.md#model-preset)) | `auto` | The current runtime's native agent configuration is used. Unknown runtimes fall back to `agents.default.cli` when set. | `model_preset`, `agents.default.cli`, or `agents.<id>` |
| Skill content ([skill preset](./glossary.md#skill-preset)) | Interactive selection; `all` for unattended setup unless `--preset` is given | A preset selects skills. Shared files, all workflow and agent definitions, hooks, and provider setup remain part of the runtime install; other existing skills are retained. | `oma install --preset <name>`; see [preset limits](./installation.md#presets) |
| Code intelligence ([capability provider](./glossary.md#capability-provider)) | `serena` | A fresh install tries to install Serena and wires its MCP configuration. | `providers.code_intelligence: gortex` or `serena` |
| Code-search guard | `block` | While a code-intelligence provider is configured, a PreToolUse hook denies native `Grep`/`Glob` and recursive shell search (`rg`, `grep -r`, `find -name`) and points the agent at the provider's tools. Searches confined to confirmed exclusions or paths outside the project are allowed. The hook does not advertise a bypass for project source. | `providers.code_intelligence_guard: off` |
| Role guard | on | In Claude Code and Codex, a PreToolUse hook refuses edits of the project by roles that only review or research, and edits of `.agents/` by any role. Their result files are allowed. An edit through a shell command is not seen. | `role_guard.enabled: false` |
| Semantic memory | `agentmemory` | Install and update reuse a healthy AgentMemory endpoint or install and start the managed local service. If AgentMemory installation, startup, or the health check fails, `oma install` and `oma update` warn and still finish; run `oma memory status` and `oma memory setup --start` to repair it. Explicit custom endpoints are checked without replacement. | `providers.semantic_memory: honcho` or `none`; `OMA_NO_AGENTMEMORY=1` skips AgentMemory setup. |
| Web search | `native` | Search uses the runtime's native web channel unless a provider is selected. | `providers.web` |
| Documentation provider | `context7` | Documentation lookup uses the Context7 provider when a skill requests it. | `providers.docs` |
| Telemetry | disabled | OMA writes vendor opt-out settings during linking. | `telemetry: true` |
| CLI auto-update | enabled | The CLI checks for updates unless disabled. When the project's assets are newer than the CLI, hooks tell the agent and update only the CLI in the background. | `auto_update_cli: false` |
| Date format | `ISO` | Dates use ISO-style formatting when a project sets no format. | `date_format: US` or `EU` |
| Time zone | system time zone | Scheduled and reported times follow the host when `timezone` is omitted. | `timezone: Australia/Sydney` (or another IANA name) |
| Serena transport | `bridge` | Sessions share one Serena server per folder. It starts with the first tool call and stops after 15 minutes without one; language servers stop after 5. The bridge is the only path: it restarts a daemon that dies mid-session, and there is no stdio fallback. | `serena.mode: stdio` |
| Serena auto-update | enabled | `oma update` upgrades the local Serena tool when possible. | `serena.auto_update: false` |
| Serena project trust | trust all projects | On fresh Serena 2.x configs where `trusted_project_path_patterns` is missing or empty, OMA sets `["**"]` so project `ls_specific_settings` apply. Trusting a project also allows its `activation_command`; user-defined patterns are never overwritten. | `serena.trust_all_projects: false` |
| Browser DevTools MCP | unset | Existing browser entries are preserved; a fresh interactive install offers `aside`. | `mcp.devtools_browsers: [aside]`, `[chrome]`, `[firefox]`, `[ego]`, or `[]` |
| Serena Reaper | scheduled path disabled | `serena_reaper.enabled: false` keeps periodic reaping inactive. Interactive `oma serena reap` still runs. | `serena_reaper.enabled: true` plus `oma serena reaper enable` |

The provider names and defaults come from the runtime loaders and installer prompts. The config file generated by the installer includes comments for the available sections; use those comments as the version-specific schema guide.

## Configuration precedence

OMA loads global defaults from `$OMA_HOME/.agents/` (default `~/.oma/.agents/`), then overlays the nearest project `.agents/` shared config and its local file. Different ancestor project roots are not merged. `OMA_MODEL_PRESET` overrides `model_preset` after file loading. Invalid local configuration stops loading. Within each scope, `oma-config.local.yaml` overrides `oma-config.yaml`.

Model routing has two special cases before the fixed-preset order:

- With `model_preset: auto`, the current runtime's native agent/model configuration is used. Explicit `agents.<id>` overrides still take precedence; an unknown runtime can use `agents.default.cli`.
- With `model_preset: free` (or any other `providers.<name>` LLM provider), child spawns use that gateway. `providers.free.default_model` selects the gateway model and replaces per-agent model pins; when it is omitted, `FREELLM_MODEL` or the provider fallback `auto` is used.

For a fixed preset, the effective order is:

1. `agents.<id>` explicit override.
2. The built-in preset's entry for the role. A role the preset does not list follows the runtime, as with `auto`.

`agents.default.cli` is read by `oma agent spawn` only: it names the vendor to spawn when the runtime is unknown. `custom_presets` and `agents.orchestrator` are no longer read; `oma doctor` names them when a config file still has them.

The `free` preset supplies defaults for all three provider settings: `base_url` is `http://127.0.0.1:31415/v1`, `api_key_env` is `FREELLM_API_KEY` (with `FREELLMAPI_API_KEY` accepted as its compatibility alias), and `model` is `auto`. A usable API key in the selected environment variable is still required; there is no vendor fallback. Set these values in `oma-config.local.yaml` when they should stay machine-local, or use `FREELLM_BASE_URL` and `FREELLM_MODEL` for process-level overrides.

## Defaults with surprising consequences

An omitted `mcp.devtools_browsers` key means “leave current browser entries alone.” An explicit empty list removes browser entries during reconciliation. Browser MCP processes run per agent session, so enable them only when a task drives a browser.

The default Serena `bridge` mode reduces duplicate language-server processes when several agents work in one project. There is no automatic stdio fallback: the bridge is the only path, and it recovers by itself — when the shared daemon dies mid-session it starts a replacement and re-initialises the session, and while Serena is unavailable the code-search guard stops blocking native search. `stdio` remains an explicit opt-out for strict process isolation. Serena self-heals its language-server children on the next tool call; the memory reaper is separate and does not need to be enabled for normal use.

Serena 2.x leaves `trusted_project_path_patterns` empty in fresh configs, which means project-level `ls_specific_settings` (including OMA's Dart SDK/lazy-analysis settings) are ignored. OMA defaults to trusting all projects by writing `trusted_project_path_patterns: ["**"]` only when the key is missing or empty; existing user patterns are preserved. Because trusted projects may also run a project `activation_command`, set `serena.trust_all_projects: false` in `oma-config.yaml` if you want OMA to leave trust unmanaged.

The default telemetry setting is opt-out. Setting `telemetry: true` removes OMA's vendor opt-out entries on the next link/update, which can re-enable vendor features that depend on telemetry. This setting controls vendor integration changes; it does not change the session-cost files OMA writes for its own accounting.

Serena's usage reporting is separate and off by default: OMA sets `SERENA_USAGE_REPORTING=false` for the Serena it starts and in the `stdio` MCP entries it writes. To keep reporting, set the variable to `true` in your environment, or in the `env` block of the Serena MCP entry, which takes precedence there.

## Recovery paths

| Symptom | Check first | Recovery |
|---|---|---|
| Vendor files are stale | `oma doctor` and `oma link --dry-run` | Run `oma link <vendor>` after editing `.agents/`; preserve the SSOT as the source. |
| A model is not accepted | `oma doctor --profile` | Switch to `auto`, use a built-in preset, or define a model slug under `models:`. |
| Serena tools time out | `oma doctor` and the provider section | Try `serena.mode: stdio`; if memory pressure is the issue, preview with `oma serena reap --dry-run`. |
| A [persistent workflow](./glossary.md#persistent-workflow) will not stop | `.agents/state/*-state.json` | Say `workflow done`; inspect the state file only when the workflow did not clean up. |
| A scheduled reaper does nothing | `oma doctor` Serena Reaper section | Set `serena_reaper.enabled: true`, then run `oma serena reaper enable`. |
| Local config breaks startup | `oma doctor` error path | Fix or remove the local overlay. |

Continue with [Installation](./installation.md), [Per-Agent Models](../guide/per-agent-models.md), or [OMA configuration semantics](../guide/oma-config-semantics.md). For problems not listed here, see [Troubleshooting](../guide/troubleshooting.md).
