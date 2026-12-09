---
title: "Guide: oma-config.yaml Semantics"
sidebar_label: Configuration Loading
description: How OMA loads global and project YAML settings and applies local overrides.
---

## Overview

OMA reads global defaults from `$OMA_HOME/.agents/` (default `~/.oma/.agents/`),
then overlays the nearest project `.agents/` found above the working directory.
Each scope can have these layers:

- **Shared**: `oma-config.yaml`.
- **Local**: `oma-config.local.yaml`.

Project shared and local settings override global settings. Different ancestor
project roots are never merged; an empty nearest `.agents/` is still a project
boundary. Global defaults do not change project identity. See
[Configuration reference](/docs/guide/configuration-reference) for supported keys and defaults.

## Resolution flow

OMA runs the same steps for the global scope and for the nearest project scope, then merges the two results:

```mermaid
flowchart TD
  global["Global shared YAML"] --> globalLocal["Global local YAML"]
  globalLocal --> project["Nearest project shared YAML"]
  project --> projectLocal["Project local YAML"]
  projectLocal --> envPreset["OMA_MODEL_PRESET"]
  envPreset --> effective(["Effective configuration"])
```

When no project `.agents/` is found, or the walk reaches the global `.agents/` directory itself, only the global result is used.

## Precedence table

Later rows win. Plain maps merge recursively; arrays, scalars, and `null` replace the earlier value.

| Order | Layer | Rule |
|:-----:|-------|------|
| 1 | Global `oma-config.yaml` | OMA reads shared settings from `.agents/oma-config.yaml`. |
| 2 | Global `oma-config.local.yaml` | A malformed local file stops configuration loading. |
| 3 | Project `oma-config.yaml` | Nearest project `.agents/` at or above the working directory. |
| 4 | Project `oma-config.local.yaml` | A malformed local file stops configuration loading. |
| 5 | `OMA_MODEL_PRESET` | A non-empty value replaces `model_preset` for that process. An empty value is an error. |

:::tip[Which file do I edit?]
OMA reads shared settings from `.agents/oma-config.yaml`. Within each scope, `oma-config.local.yaml` overrides `oma-config.yaml`. `oma doctor --profile` lists the files it loaded under **Configuration sources**.
:::

For a project-local override, put only the changed leaves in the local file. For example, a local model choice can be kept out of the shared file:

```yaml
# .agents/oma-config.local.yaml
model_preset: claude
agents:
  backend:
    model: anthropic/claude-sonnet-5-5
```

Run the command from the project so the nearest `.agents/` directory is selected. A malformed local file fails loudly; fix or remove it before retrying.

## Check your configuration

```bash
oma doctor --profile                           # loaded files, resolved preset, per-role model and CLI
```

To migrate an older CUE configuration, run `oma update`. OMA backs up the original files and converts edited settings if `cue` is available. If conversion fails, OMA keeps the old file. Move its settings to the corresponding shared or local YAML file.

| Symptom or message | Cause | Fix |
|--------------------|-------|-----|
| `OMA_MODEL_PRESET must be non-empty` | The variable is exported but empty | `unset OMA_MODEL_PRESET` |
| `Unknown model_preset "..."` | Typo, or a name defined under the removed `custom_presets` key | Use a preset named in the error message |
| `Legacy preset name "..." is no longer valid` | A pre-rename key such as `claude-only` | Rename it as the message says, or run `oma update` |
| `[model-registry] User inline model "..." failed validation` | An incomplete or invalid `models:` entry | See [Inlining model slugs](/docs/guide/per-agent-models#inlining-model-slugs) |

## Default values

| Key | Default | When applied |
|-----|---------|--------------|
| `auto_update_cli` | `true` | Both files absent or key missing |
| `serena.mode` | `bridge` | Both files absent or key missing |
| `serena.auto_update` | `true` | Both files absent or key missing |
| `telemetry` | `false` | Both files absent or key missing |
| `vendor_auto_update` | unset | Both files absent or key missing; vendor update settings are then left alone |
| `language` | `en` | Both files absent or key missing |
| `model_preset` | Required | The shipped project template uses `auto`; the schema requires a non-empty value. |
| `translation_voice` | `balanced` | Both files absent or key missing |
| `timezone` | System timezone | Both files absent or key missing |

## Read order rationale

Edit `~/.oma/.agents/oma-config.yaml` (with `OMA_HOME` set: `<OMA_HOME>/.agents/oma-config.yaml`)
for user-wide defaults. Project shared/local files override those defaults
without inheriting unrelated ancestor projects. A project selection of `none`
for semantic memory overrides global AgentMemory selection.

## Notes

- `language` in `oma-config.yaml` controls agent response language. Install retains a saved value in both interactive and unattended mode. New installs read `LC_ALL`, `LC_MESSAGES`, then `LANG`, falling back to the runtime locale when none is set. Regional, script, and encoding suffixes map to a supported base language; unsupported locales, `C`, and `POSIX` use `en`. There is no language prompt. Install/update warning messages use the system locale (`$LANG`).
- `auto_update_cli` uses project overrides before global defaults and defaults to enabled when neither scope sets it.
- `telemetry` (default `false`) maps to each vendor's own opt-out, written by `oma install` / `oma update` / `oma link`: Claude `DISABLE_TELEMETRY` + `CLAUDE_CODE_DISABLE_FEEDBACK_SURVEY`, Gemini/Qwen `privacy.usageStatisticsEnabled`, Codex `analytics.enabled` + `feedback.enabled`, Grok `[features] telemetry`, and Antigravity (agy) `enableTelemetry` in `~/.gemini/antigravity-cli/settings.json`. Setting `telemetry: true` opts back in by removing oma's opt-out for that vendor.
- `vendor_auto_update` is unset by default, and oma then leaves each vendor's update settings alone. `false` writes the vendor's own update opt-out at `oma install` / `oma update` / `oma link`: Claude `env.DISABLE_AUTOUPDATER`, Codex `check_for_update_on_startup`, and Qwen `general.enableAutoUpdate` in the project config; Grok `[cli] auto_update`, Kiro `app.disableAutoupdates`, opencode `update`, Kilo `autoupdate`, Kimi `[upgrade] auto_install`, and Copilot `autoUpdate` in each CLI's user config, once that CLI has created its config directory. `true` removes the opt-outs oma wrote. Antigravity, Cursor, pi, Command Code, ZCode, and Hermes have no config-file opt-out and are not changed.
- `diagram` is retired and ignored: both `archify` and `stack-diagram` now resolve directly as upstream agent skills without a CLI wrapper or config section. See [Diagram Engine](/docs/guide/diagram-engine).
- `video.hyperframes.check_interval_min` throttles the latest-version checks for the per-run HyperFrames toolchain (`oma video compose`, `oma update`); the heygen-com/hyperframes skills are skills-CLI installs.
- `market` (`path|python|save_dir`) configures the installed `last30days` engine behind `oma market`; `managed|channel|check_interval_min` are deprecated and ignored. See [Market Research](/docs/guide/market-research).
- The typed runtime schema covers `providers`, `free`, `agents`, `models`, `vendors`, `session`, `docs`, and the sparse skill sections. Shipped templates also contain consumer-owned blocks such as `scm`, `memory`, `serena_reaper`, and `mcp`; their consumers own their nested keys. Do not infer a key from this list—use the [Configuration reference](/docs/guide/configuration-reference) and the feature guide for that block.
- Editing `oma-config.yaml` directly is safe. `oma install` and `oma update` use regex-level field replacement and preserve user-edited keys that they do not manage (e.g., custom `agents:` overrides, `session.quota_cap`).
- `oma update` additionally appends top-level keys that the shipped template defines but your file lacks (with template defaults), under an `# Added by oma update` marker. Keys you already have are never modified — existing content stays byte-identical. Keys you deliberately deleted will reappear with the template default; set the value explicitly instead of deleting the key to opt out.
