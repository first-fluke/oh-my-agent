---
title: "Guide: Configuration Reference"
sidebar_label: Configuration Reference
description: Supported OMA configuration locations, precedence, typed keys, defaults, and update ownership rules.
---

# Configuration reference

OMA reads configuration from `.agents/oma-config.yaml`. A local overlay, `.agents/oma-config.local.yaml`, is useful for machine-specific settings that should not enter the shared file.

Run this from the project whose configuration you want to inspect:

```bash
oma doctor --profile
```

The expected result is a resolved profile showing the selected preset and per-agent model plan. If the command reports a parse error, fix the nearest config layer before changing model settings.

## Which file wins

The loader reads global defaults from `$OMA_HOME/.agents/` (default
`~/.oma/.agents/`), then walks upward from the current directory and stops at
the nearest project `.agents/` directory. In each selected directory:

1. `oma-config.yaml` supplies the shared values.
2. One local file (`oma-config.local.yaml`) is merged over the shared result.

The project shared/local result overrides the global shared/local result.
`OMA_MODEL_PRESET`, when set, overrides `model_preset` after all file layers.
The full order, a flow diagram, and troubleshooting are in
[Configuration loading](/docs/guide/oma-config-semantics#precedence-table).

Maps merge recursively. Arrays, scalars, and `null` replace the shared value. A malformed local file is fatal so a private override cannot be silently ignored.

Different ancestor project roots are not merged. An empty nearest project
`.agents/` still establishes that boundary. The retired `~/.agents/` installation
is migration input and is not read as a project fallback. Global defaults do not
change the current project's identity or memory scope.

## Top-level keys

The following keys are read by the current runtime schema or by shipped OMA consumers. A key marked sparse is intentionally partial: omit a nested value to keep the code default.

`oma update` and `oma doctor` name every key they do not know and every value of the wrong kind, with the file that holds it. OMA ignores such a line, so a typo has no other effect.

| Key | Type or accepted values | Default when absent | Purpose |
| --- | --- | --- | --- |
| `language` | string | `en` | Response language used by workflows and skills. Install retains an existing value or initializes it from the system language without prompting. |
| `translation_voice` | `formal`, `balanced`, `interpreter` | `balanced` in the shipped template | Voice selection for `oma-translation`. |
| `date_format` | `ISO`, `US`, `EU` | `ISO` in the shipped template; omission leaves no explicit override | Date formatting preference. |
| `timezone` | IANA name | system time zone | Dates used by schedules and reports. |
| `auto_update_cli` | boolean | `true` | Background CLI updates: at the end of `oma update`, and from `oma hook` when the project's assets are newer than the CLI (CLI only, at most every six hours); opt out with `false`. |
| `telemetry` | boolean | `false` | Vendor telemetry opt-in used by install, update, and link reconciliation. |
| `vendor_auto_update` | boolean | unset | One switch for every selected vendor CLI's self-updater: `false` writes each vendor's update opt-out, `true` removes the opt-outs OMA wrote, and an absent key leaves vendor update settings untouched. See [the notes](/docs/guide/oma-config-semantics#notes) for the per-vendor keys. |
| `model_preset` | non-empty string | `auto` in new templates | `auto`, a built-in model preset, or a `providers.<name>` key. `OMA_MODEL_PRESET` overrides it for one process. |
| `free` | `base_url`, `api_key_env`, `model` | unset | Legacy spelling of `providers.free` (`model` is `default_model` there); still read, and `oma update` moves it. |
| `providers` | `docs`, `web`, `code_intelligence`, `code_intelligence_guard`, `semantic_memory`; `brave`, `exa`, `honcho` credential sections; any other `<name>` → LLM provider object | `context7`, `native`, `oma-code`, `block`, `agentmemory`; no credentials or LLM providers | Select documentation, search, code-intelligence, and semantic-memory providers, hold their credential references, and declare LLM endpoints agents can be routed through. See [Providers](#providers). |
| `brave`, `exa`, `honcho` | as under `providers` | unset | Legacy top-level spellings of `providers.brave`, `providers.exa`, and `providers.honcho`; still read, and `oma update` moves them. |
| `agents` | agent ID → `model`, optional `effort`, `thinking`, `memory`; `default` → `cli`, `effort`, `thinking`, `memory` | preset resolution; `default.cli` falls back to `claude` (`codex` for a provider route) | Per-agent overrides applied over the selected preset. Effort is `none`, `low`, `medium`, `high`, or `xhigh`; memory is `user`, `project`, or `local`. `agents.default` fills those fields for every role that sets none, and its `cli` (one of `claude`, `codex`, `cursor`, `antigravity`, `qwen`, `grok`, `kimi`, `kiro`, `opencode`, `pi`) is read by `oma agent spawn` only and is the vendor used when nothing else selects one: an undetected runtime under `auto`, or a provider route after `--vendor`, `OMA_RUNTIME_VENDOR`, and the detected runtime. A `<provider>/<model-id>` model routes the role through that LLM provider. |
| `models` | model slug → CLI mapping | unset | Inline model definitions for supported vendor CLIs. `cli_model` and `supports.native_dispatch_from` are read by `oma agent spawn` only. |
| `custom_presets`, `agents.orchestrator` | any | ignored | Removed. Neither key is read; a file that still has one parses as before, and `oma doctor` names it. Use `auto` or a built-in `model_preset` and put the differences in `agents.<id>`. |
| `serena`, `serena_reaper` | any | ignored | Removed. Neither key is read; a file that still has one parses as before, and `oma doctor` names it. |
| `vendors` | `string[]` of selected vendor IDs | absent: `oma link` uses every linkable vendor, `oma update` uses vendors whose project directories exist | Selects which vendor integrations `oma install` and `oma update` project. The dispatch capability map lives in the managed orchestration config; see [Vendor selection and dispatch metadata](#vendor-selection-and-dispatch-metadata). |
| `default_cli` | vendor ID | unset | Legacy spelling of `agents.default.cli`; still read, and `oma update` moves it. |
| `session.quota_cap` | `tokens`, `spawn_count`, `per_vendor: map<string, integer>` | each omitted dimension is uncapped | Recorded token usage and spawn limits checked before the next `oma agent spawn`; native subagents and Orca workers are not counted. See [Session quota caps](#session-quota-caps). |
| `diagnostic_feedback` | `enabled`, `host_diagnostics`, `timeout_ms` | automatic for supported terminal hosts, `false`, `3000` | Compare `oma-code` diagnostics before and after native file edits and shell commands; see [Diagnostic feedback](#diagnostic-feedback). |
| `docs` | `auto_verify`, `check_urls`, `exclude`, `i18n` | `false`, `true`, `[]`, Docusaurus folders in `web/` | `oma docs verify` behavior and scan exclusions. `i18n` tells `oma docs i18n` and `oma docs lint` where the docs and their translations are, for example `{ locales: [ko], paths: { docs/en: "docs/{lang}", README.md: "README.{lang}.md" } }`. |
| `mcp.devtools_browsers` | `aside`, `chrome`, `ego`, `firefox`, or `[]` | unset = leave existing setup alone | Browser DevTools MCP selection during reconciliation. An explicit empty list removes selected browser entries. |
| `video` | sparse skill-owned map | skill default; see [Video Generation](/docs/guide/video-generation) | Video routing, provider order, output, cost, limits, and HyperFrames refresh settings. |
| `image` | sparse skill-owned map | skill default; see [Image Generation](/docs/guide/image-generation) | Image vendor, size, quality, output, comparison, and cost settings. |
| `voice` | `backend`, `notification_profile`, `asset_profile`, `output_dir`, `auto_notify_after_sec`, `max_tts_chars`, `max_stt_minutes` | `backend: auto`; other keys skill default; see [Content and Research Workflows](/docs/guide/content-and-research#generate-speech-or-transcribe-audio) | Speech backend (`auto`, `voicebox`, `voicestudio`; also used by `oma video` narration), profile, output, and length settings. |
| `hwp` | `format`, `version.*`, `output.*` | skill default; see [Content and Research Workflows](/docs/guide/content-and-research#extract-hwp-family-documents) | Kordoc format, version channel, and output location. |
| `pdf` | `format`, `image_output`, `image_format`, `use_struct_tree`, `ocr.*`, `output.*` | skill default; see [Content and Research Workflows](/docs/guide/content-and-research#extract-pdf-content) | PDF extraction, OCR, image, and overwrite settings. |
| `scholar` | `base_url` | skill default; see [Content and Research Workflows](/docs/guide/content-and-research#search-and-validate-scholarly-material) | Knows endpoint host; protocol shape remains skill-owned. |
| `diagram` | *(retired)* | — | Retired: the agent loads `archify` itself, as an upstream skill (see [Diagram Engine](/docs/guide/diagram-engine)). Existing keys are ignored. |
| `market` | `path`, `python`, `save_dir` | skill default; see [Market Research](/docs/guide/market-research) | last30days engine pin, interpreter, and result location. The retired `managed`, `channel`, and `check_interval_min` are ignored with a notice, and `oma update` removes them. |

The shipped template also contains consumer-owned blocks. Their current keys and defaults are:

| Block | Keys read by the consumer | Default | Effect |
| --- | --- | --- | --- |
| `memory.gc` | `keep_sessions`, `max_age_days` | keep 100 sessions; prune run artifacts older than 50 days; `0` disables age pruning | Defaults for `oma memory gc`; command flags override them. `keep_sessions` also decides which copies of delivered files and working-tree snapshots to retain; native runs have no session folder, so the most recent of those sessions count. |
| `refactor_guard` | `enabled`, `max_lines` | `false`, `500` | Opts into the stop-hook line-budget guard and sets its per-file code budget. |
| `role_guard` | `enabled` | `true` | In Claude Code and Codex, keeps the roles that only review or research (`qa-reviewer`, `design-reviewer`, `judge`, `research-explorer`) from editing the project, and every role from editing `.agents/`. Turn it off when your agents develop what is in `.agents/`. |
| `scm` | `conventional_commits`, `branching_strategy`, `require_pr_for_default_branch`, `co_author.*`, `forbidden_patterns`, `allowed_exceptions` | shipped template enables conventional commits and PR protection, with the template’s co-author and filename lists | Governs the SCM skill, commit hook, and secret-pattern guard. Replace template identity values with your own before enabling co-author trailers. |

These blocks are accepted through the configuration passthrough and are interpreted by their feature or workflow. Read the corresponding feature guide before adding nested keys; this page does not invent keys outside the consumers listed here.

## Exact nested objects

### Providers

`providers` selects one provider per capability:

| Key | Accepted values | Default |
| --- | --- | --- |
| `docs` | `context7` | `context7` |
| `web` | search provider ID (lowercase letters, digits, `_`, `-`), such as `native` or `brave` | `native` |
| `code_intelligence` | `oma-code`, `gortex`, `serena` | `oma-code` |
| `code_intelligence_guard` | `block`, `off` | `block` |
| `semantic_memory` | `agentmemory`, `honcho`, `none` | `agentmemory` |

Three reserved keys hold the credential or connection section for a selector: `providers.brave` and `providers.exa` (`api_key_env` or `api_key_vault`) for `web`, and `providers.honcho` for `semantic_memory` (see [Honcho semantic memory](#honcho-semantic-memory)). Their legacy top-level spellings are still read.

Any other key under `providers` is an **LLM provider**: an OpenAI- or Anthropic-compatible endpoint that `oma agent spawn` can route a child CLI through instead of that CLI's own account. The value is an object:

| Field | Accepted values | Required | Purpose |
| --- | --- | --- | --- |
| `base_url` | absolute HTTP(S) URL without credentials, query, or fragment; `/v1` is appended when missing | yes | The endpoint. |
| `api_key_env` | environment-variable name | yes (except `free`, which defaults to `FREELLM_API_KEY`) | Where the key is read from; the file never holds the key. `base_url` is likewise optional only for `free` (`http://127.0.0.1:31415/v1`). |
| `transport` | `chat_completions` (default), `responses`, `anthropic_messages`, `multi` | no | The wire protocol the endpoint speaks. It selects the child CLI: `chat_completions` → Codex or Qwen, `responses` → Codex, `anthropic_messages` → Claude, `multi` (a gateway serving all three) → Codex, Claude, or Qwen. |
| `default_model` | model ID | when the provider is used as `model_preset` | The model every role uses under `model_preset: <name>`. |

```yaml
providers:
  code_intelligence: oma-code
  exaone:
    base_url: https://api.exaone.ai/v1
    api_key_env: EXAONE_API_KEY
    transport: chat_completions
    default_model: k-exaone_v2.5
agents:
  default: { effort: medium }
  backend: { model: exaone/k-exaone_v2.5 }
```

`free` is the built-in provider for a local FreeLLMAPI gateway: every field has a default, `FREELLM_BASE_URL` and `FREELLM_MODEL` override the file, and the legacy top-level `free:` block is still read (its `model` is `default_model` here); see [Custom LLM providers](/docs/guide/per-agent-models#custom-llm-providers).

`code_intelligence_guard` controls the PreToolUse search guard. It refuses a native search of the project and names the provider's tools. A shell command that does other work besides the search runs, and the agent gets a hint for the next time. Native searches confined to confirmed provider exclusions or paths outside the project are allowed without a bypass. The guard treats paths that git ignores as exclusions; it does not infer dependencies from directory names.

### Honcho semantic memory

The `providers.honcho` map (legacy top-level `honcho`, still read) is validated by `HonchoConfigSchema`. The key names and effective runtime behavior are:

| Key | Shape | Effective default or constraint |
| --- | --- | --- |
| `base_url` | URL string | `https://api.honcho.dev`; HTTPS is required except for loopback HTTP. Credentials, query strings, and fragments are rejected. |
| `workspace_id` | 1–128 letters, digits, `_`, or `-` | Required when the provider starts. The interactive installer seeds `oma` when no saved value exists. |
| `project_id` | trimmed string, 1–128 characters | Omitted means the current OMA project root. |
| `api_key_env` | environment-variable name | `HONCHO_API_KEY`. A non-loopback endpoint needs this variable or `api_key_vault`. |
| `api_key_vault` | vault key name (`A-Z`, `a-z`, digits, `.`, `_`, `-`; 1–64 chars) | Omitted means no vault lookup. If both credential references are present, the environment value is used first. |
| `timeout_ms` | integer `100`–`30000` | `5000` milliseconds. The same deadline covers a status or memory request. |
| `max_results` | integer `1`–`50` | `8` recall results. |
| `max_tokens` | integer `128`–`16000` | `2000` UTF-8 bytes for recalled content and inferred context. |
| `recall_mode` | `messages` or `hybrid` | The installer writes `messages` for a new selection. An omitted value enables the provider's representation request as well as message recall. |

For example, a remote workspace can use a secret reference without putting the secret in YAML:

```yaml
providers:
  semantic_memory: honcho
honcho:
  base_url: https://honcho.example.com
  workspace_id: team
  project_id: product-docs
  api_key_vault: honcho-team
  timeout_ms: 5000
  max_results: 8
  max_tokens: 2000
  recall_mode: messages
```

The installer uses `http://127.0.0.1:8000` as its initial URL when setting up Honcho interactively or non-interactively without a saved URL. That installer seed is separate from the provider's runtime fallback above. Use `oma memory status` after selecting the provider; a missing workspace or credential is reported as unavailable rather than silently switching to another memory provider.

### Session quota caps

`session.quota_cap` is a partial map. It counts `oma agent spawn` runs only: native subagents and Orca workers are not counted or limited. Every field is optional; an omitted field leaves that dimension uncapped. Values must be non-negative integers written without `_` separators (YAML reads `2_000_000` as a string, which leaves that dimension uncapped). `per_vendor` maps dispatch vendor IDs such as `claude`, `codex`, or `antigravity` to token budgets:

```yaml
session:
  quota_cap:
    tokens: 2000000
    spawn_count: 30
    per_vendor:
      claude: 1500000
      codex: 500000
```

Before a spawn, OMA checks `spawn_count`, total `tokens`, and `per_vendor` in that order. A limit is reached when usage is greater than or equal to it; OMA blocks the next spawn and reports the dimension that won.

OMA reserves an input-token estimate when a run starts. When a supported native transcript is available after the run, recorded input, cache, and output usage replaces that estimate without counting another spawn. Otherwise the record remains explicitly estimated from prompt length. Observed root-session usage is marked partial when native subagents are outside the capture scope. Token caps therefore depend on the available observations; they do not interrupt an already running child or guarantee a billing limit. `spawn_count` is the most predictable limit.

### Session execution budget

Set `session.execution` to bound elapsed time for OMA-managed CLI dispatch and verification (`oma agent spawn` and the commands below; native subagents and Orca workers are not limited). Use either a positive `timeout_seconds` or an ISO 8601 `deadline` with a timezone:

```yaml
session:
  execution:
    timeout_seconds: 1800
```

The `oma agent spawn`, `review`, `resume`, `begin`, and `verify` commands accept `--timeout-seconds` or `--deadline`. Preparation, execution, retries, and checks share one absolute deadline. The earliest configured, inherited, or persisted deadline wins; retries and resume do not reset the clock. Omit `session.execution` and both flags to leave this dimension uncapped, unless the parent supplied a deadline.

Execution history is retained under `.agents/state/executions/`. Cancellation or timeout blocks further execution in that session and records the stop reason. These controls cover processes launched through the managed CLI path. Native vendor agents and arbitrary shell jobs need their host's cancellation mechanism; CPU, RAM, and storage caps require provider support.

Managed child CLIs inherit `OMA_EXECUTION_DEADLINE`, `OMA_EXECUTION_STATE`, and `OMA_EXECUTION_ID`. The state path and execution ID form a bound inheritance reference; a foreign, malformed, or mismatched ledger is rejected before writing. Forward the complete inherited environment when wrapping an OMA child. Setting these variables does not add deadline enforcement to an unrelated program.

On cancellation, OMA stops admission and attempts bounded termination of owned computation. It retains logs, results, worktrees, and registered resource metadata. Deleting artifacts or external resources requires a request or an explicit retention policy. An unsuccessful termination remains visible instead of being reported as fully cleaned up.

### Diagnostic feedback

For supported terminal hosts, OMA asks `oma-code` after a native file edit, and after a shell command that has changed code, which errors and warnings are new, and adds them to the next tool feedback. It does so for TypeScript, JavaScript, Python and Dart while `oma-code` is the effective code-intelligence provider (the default when no provider is specified). It never runs a build.

```yaml
diagnostic_feedback:
  enabled: true
  host_diagnostics: false
  timeout_ms: 3000
```

Set `enabled: false` to disable this feedback. Set `host_diagnostics: true` when the host already supplies edit diagnostics; Cursor and Antigravity are skipped automatically. Project-local overrides follow the normal configuration layers. Environment overrides are `OMA_DIAGNOSTIC_FEEDBACK`, `OMA_HOST_DIAGNOSTICS`, and `OMA_DIAGNOSTIC_FEEDBACK_TIMEOUT_MS`.

After a shell command, OMA looks for code files that have changed since the last one, be it by `sed -i`, a script, a formatter, `git checkout` or somebody else who works in the same folder. Such a look costs one `git status`, and when nothing has changed, nothing is asked. After a command that only reads, such as `cat`, `git diff` or `sed -n 1,20p`, there is no look, and the agent hears after its next other command what somebody else has changed. The look needs a Git repository. It leaves out files that Git ignores, submodules, other working trees and repositories inside of the project, and folders whose name begins with a dot. OMA keeps the earlier texts outside the project, in `~/.oma/u/<profile>/diagnostic-feedback/`, and removes them a day after the session. Some hosts call no hook after a command that failed; there the agent hears of its changes after the next command.

On Claude Code 2.1.69+ and Codex 0.148.0+, OMA starts the first look at session start. If it is still running, the first shell command waits up to one third of `timeout_ms` (one second by default). The look continues in the background after that. After a shell command, the host can continue while OMA checks the changes. Native edits still give immediate feedback.

One look runs at a time per session. Commands that overlap it share one follow-up. Each look has its own 20 seconds for Git and the compiler, starting when the previous look finishes. If `oma-code` refuses a batch, OMA asks about each file separately within the remaining time. A refusal in the background skips only that version of that file.

Claude Code can wake the main conversation with a finding. Codex adds findings to the next model request in the thread that ran the hook. Each other agent whose command the look covered gets the finding at its next synchronous tool hook or when it stops. Codex Stop and both hosts’ SubagentStop can wait up to three seconds for that agent’s check. If a subagent ends first, its parent gets the late finding. Keep the session open to receive background results.

Older Claude Code versions ignore unsupported hook options and wait for the command. OMA installs background hooks for Codex unless it detects a version older than 0.148.0. This also covers Codex supplied by an app or IDE outside `PATH`. Run `oma update` after upgrading Codex.

The `timeout_ms` setting applies to synchronous checks and is limited to 100–10,000 milliseconds. Synchronous shell checks skip a look if another is running. Git gets one sixth of the timeout, twice as much for the first look. A slow Git can finish in the background for the next check. Two such timeouts in a row suspend looks for ten minutes. A failed or timed-out compiler query starts a short cooldown. Missing or stale pre-edit baselines also skip feedback.

OMA checks at most three files after an edit and 50 per shell check. When more than 50 files change, OMA checks the first 50 and refreshes its copy of the Git index. OMA reports up to eight new errors or warnings per edit or per command covered by a shared check. It counts the remaining findings once and leaves them out of later checks.

### Vendor selection and dispatch metadata

In the user-owned `.agents/oma-config.yaml`, `vendors` is a list of selected integration IDs:

```yaml
vendors:
  - claude
  - codex
  - pi
```

A list selects exactly those vendors, and `vendors: []` selects none. With no `vendors` key, `oma link` targets every vendor in OMA's linkable-vendor registry, while `oma update` targets only vendors whose project directories already exist. The list controls install/update projections; it is not the per-vendor command capability map.

The managed `.agents/skills/oma-orchestration/config/cli-config.yaml` contains that capability map. Each `vendors.<id>` entry supports these fields:

| Field | Shape | Use |
| --- | --- | --- |
| `command` | executable string | Binary to run. |
| `subcommand` | string | Subcommand inserted before options, such as `codex exec`. |
| `prompt_flag` | string, or `none`/`null` to disable | Flag paired with the prompt; a positional prompt is used when disabled. |
| `auto_approve_flag` | string | Vendor permission-bypass flag for writable runs. Suppressed in read-only mode, and never used by `oma agent review`. |
| `read_only_flag` | string | Vendor read-only flag, used by `oma agent spawn --read-only`. If absent, the builder uses its built-in options for `claude`, `codex`, `grok`, `pi`, and `qwen`; any other vendor refuses the launch. |
| `edit_only_flag` | string | Vendor flag that approves file edits and nothing else, used by `--edit-only`. If absent, the builder uses its built-in mode; a vendor without one refuses the launch. A flag that approves every tool is rejected. |
| `output_format_flag` | string | Flag that selects machine-readable output. |
| `output_format` | string | Value paired with `output_format_flag`. |
| `model_flag` | string | Flag paired with `default_model`. |
| `default_model` | string | Model value used when a resolved plan does not supply one. |
| `isolation_env` | `NAME=value` string | Optional environment assignment; unsafe loader/interpreter keys are rejected and `$$` expands to the current process ID. |
| `isolation_flags` | shell-style argument string | Extra isolation arguments split into argv tokens. |

The managed capability file is regenerated by OMA updates. Edit the user-owned `agents` and `models` keys for model selection; use this capability map only when maintaining the managed orchestration data or debugging a vendor adapter. The commented `vendors.pi` object in older templates is fallback metadata and does not replace the selected-vendor list or the managed dispatch registry.

## Common changes

Choose a fixed preset for a project while keeping a personal override local.

**Shared file** (committed):

```yaml
# .agents/oma-config.yaml
language: en
model_preset: mixed
```

**Local overlay** (Git-ignored):

```yaml
# .agents/oma-config.local.yaml
agents:
  backend:
    model: openai/gpt-6.1-terra
    effort: high
```

Select the code-intelligence and memory providers explicitly:

```yaml
providers:
  code_intelligence: oma-code
  code_intelligence_guard: block   # off → advisory primer only, no tool denial
  semantic_memory: none
```

Keep browser configuration unchanged during updates, or remove it deliberately:

```yaml
# Omit mcp.devtools_browsers to leave existing browser entries unchanged.
mcp:
  devtools_browsers: []
```

## Update and ownership rules

`.agents/oma-config.yaml` is user-owned. `oma update` preserves existing content and may append newly shipped top-level template keys under an `# Added by oma update` marker. `oma update --force` can replace user configuration and MCP configuration; use it only when resetting those customizations is intended. It keeps the stack directories. Local overlay files remain the private place for machine-specific values.

Do not put API keys in this file. Use `api_key_env` or `api_key_vault` fields and keep the actual credential in the referenced secret store or environment.

For model resolution details, see [Per-agent model configuration](/docs/guide/per-agent-models). For layer semantics and failure behavior, see [oma-config semantics](/docs/guide/oma-config-semantics).
