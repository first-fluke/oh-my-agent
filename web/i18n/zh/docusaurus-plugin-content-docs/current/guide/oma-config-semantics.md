---
title: "指南：oma-config.yaml 语义"
sidebar_label: 配置加载
description: OMA 如何加载全局和项目 YAML 配置并应用本地覆盖。
---

## 概览 {#overview}

OMA 先从 `$OMA_HOME/.agents/`（默认 `~/.oma/.agents/`）读取全局默认值，
再叠加从工作目录向上找到的最近项目 `.agents/`。
每个作用域都可以包含以下层：

- **共享配置：**: `oma-config.yaml`.
- **本地配置：**: `oma-config.local.yaml`.

项目的共享设置和本地设置会覆盖全局设置。不同祖先项目根目录永远不会合并；
即使最近的 `.agents/` 为空，它仍然是项目边界。全局默认值不会改变项目身份。
支持的键和默认值请参见[配置参考](/docs/guide/configuration-reference)。

## 解析流程 {#resolution-flow}

OMA 对全局作用域和最近项目作用域执行相同的步骤，然后合并两者的结果：

```mermaid
flowchart TD
  global["Global shared YAML"] --> globalLocal["Global local YAML"]
  globalLocal --> project["Nearest project shared YAML"]
  project --> projectLocal["Project local YAML"]
  projectLocal --> envPreset["OMA_MODEL_PRESET"]
  envPreset --> effective(["Effective configuration"])
```

如果找不到项目 `.agents/`，或者向上查找时到达全局 `.agents/` 目录本身，则只使用全局结果。

## 优先级表 {#precedence-table}

靠后的行优先。普通映射递归合并；数组、标量和 `null` 会替换先前的值。

| 顺序 | 层 | 规则 |
|:-----:|-------|------|
| 1 | 全局 `oma-config.yaml` | OMA 从 `.agents/oma-config.yaml` 读取共享配置。 |
| 2 | 全局 `oma-config.local.yaml` | 本地文件无效时，配置加载会停止。 |
| 3 | 项目 `oma-config.yaml` | 位于工作目录或其上层的最近项目 `.agents/`。 |
| 4 | 项目 `oma-config.local.yaml` | 本地文件无效时，配置加载会停止。 |
| 5 | `OMA_MODEL_PRESET` | 非空值会在当前进程中替换 `model_preset`。空值会报错。 |

:::tip[应该编辑哪个文件？]
OMA 从 `.agents/oma-config.yaml` 读取共享配置。 在各个范围内，`oma-config.local.yaml` 优先于 `oma-config.yaml`。 `oma doctor --profile` 会在 **Configuration sources** 下列出它加载的文件。
:::

本地覆盖只需在本地文件中写入已修改的叶节点。例如，可以把本地模型选择留在共享文件之外：

```yaml
# .agents/oma-config.local.yaml
model_preset: claude
agents:
  backend:
    model: anthropic/claude-sonnet-5-6
```

请从项目目录运行命令，这样才能选择最近的 `.agents/` 目录。本地文件格式错误会明确失败；修复或移除它后再重试。

## 检查配置 {#check-your-configuration}

```bash
oma doctor --profile                           # loaded files, resolved preset, per-role model and CLI
```

运行 `oma update` 迁移旧版 CUE 配置。OMA 会备份原文件，并在 `cue` 可用时转换已编辑的设置。如果转换失败，OMA 会保留旧文件。请将设置移至对应的共享或本地 YAML 文件。

| 症状或消息 | 原因 | 解决方法 |
|--------------------|-------|-----|
| `OMA_MODEL_PRESET must be non-empty` | 该变量已导出但值为空 | `unset OMA_MODEL_PRESET` |
| `Unknown model_preset "..."` | 拼写错误，或名称定义在已移除的 `custom_presets` 键下 | 使用错误消息中列出的预设 |
| `Legacy preset name "..." is no longer valid` | 使用了重命名前的键，例如 `claude-only` | 按消息提示重命名，或运行 `oma update` |
| `[model-registry] User inline model "..." failed validation` | `models:` 条目不完整或无效 | 请参见[内联模型 slug](/docs/guide/per-agent-models#inlining-model-slugs) |

## 默认值 {#default-values}

| 键 | 默认值 | 应用时机 |
|-----|---------|----------|
| `auto_update_cli` | `true` | 两个文件都不存在或缺少该键 |
| `serena.mode` | `bridge` | 两个文件都不存在或缺少该键 |
| `serena.auto_update` | `true` | 两个文件都不存在或缺少该键 |
| `telemetry` | `false` | 两个文件都不存在或缺少该键 |
| `vendor_auto_update` | unset | 两个文件都不存在或缺少该键；此时不改动供应商的更新设置 |
| `language` | `en` | 两个文件都不存在或缺少该键 |
| `model_preset` | 必填 | 随附项目模板使用 `auto`；schema 要求非空值。 |
| `translation_voice` | `balanced` | 两个文件都不存在或缺少该键 |
| `timezone` | 系统时区 | 两个文件都不存在或缺少该键 |

## 读取顺序的原因 {#read-order-rationale}

用户级默认值请编辑 `~/.oma/.agents/oma-config.yaml`（设置了 `OMA_HOME` 时为 `<OMA_HOME>/.agents/oma-config.yaml`）。
项目的共享/本地文件会覆盖这些默认值，但不会继承无关的祖先项目。
项目将语义记忆选择为 `none` 时，会覆盖全局的 AgentMemory 选择。

## 说明 {#notes}

- `oma-config.yaml` 中的 `language` 控制智能体响应语言。安装在交互模式和无人值守模式下都会保留已保存的值。新安装依次读取 `LC_ALL`、`LC_MESSAGES`、`LANG`，都未设置时回退到运行时语言环境。区域、文字和编码后缀会映射到受支持的基础语言；不支持的语言环境、`C` 和 `POSIX` 使用 `en`。没有语言提示。安装和更新的警告消息使用系统语言环境（`$LANG`）。
- `auto_update_cli` 先使用项目覆盖值，再使用全局默认值；两个作用域都未设置时默认启用。
- `telemetry`（默认 `false`）映射为各供应商自己的退出选项，由 `oma install`、`oma update` 和 `oma link` 写入：Claude 使用 `DISABLE_TELEMETRY` 与 `CLAUDE_CODE_DISABLE_FEEDBACK_SURVEY`，Gemini/Qwen 使用 `privacy.usageStatisticsEnabled`，Codex 使用 `analytics.enabled` 与 `feedback.enabled`，Grok 使用 `[features] telemetry`，Antigravity（agy）在 `~/.gemini/antigravity-cli/settings.json` 中使用 `enableTelemetry`。设置 `telemetry: true` 会移除 oma 为该供应商写入的退出设置，重新启用遥测。
- `vendor_auto_update` 默认未设置，此时 oma 不改动任何供应商的更新设置。设为 `false` 时，`oma install`、`oma update` 和 `oma link` 会写入供应商自己的更新退出选项：项目配置中写入 Claude 的 `env.DISABLE_AUTOUPDATER`、Codex 的 `check_for_update_on_startup` 和 Qwen 的 `general.enableAutoUpdate`；各 CLI 的用户配置中写入 Grok 的 `[cli] auto_update`、Kiro 的 `app.disableAutoupdates`、opencode 的 `update`、Kilo 的 `autoupdate`、Kimi 的 `[upgrade] auto_install` 和 Copilot 的 `autoUpdate`，前提是该 CLI 已经创建了自己的配置目录。`true` 删除 oma 写入的退出选项。Antigravity、Cursor、pi、Command Code、ZCode 和 Hermes 没有配置文件形式的退出选项，因此不做改动。
- `diagram` 已停用并会被忽略：`archify` 和 `stack-diagram` 现在直接作为上游智能体技能解析，没有专门的 CLI 命令，也没有配置区段。参见[图表引擎](/docs/guide/diagram-engine)。
- `video.hyperframes.check_interval_min` 会限制每次运行的 HyperFrames 工具链的最新版本检查频率（`oma video compose`、`oma update`）；heygen-com/hyperframes 技能通过 skills CLI 安装。
- `market`（`path|python|save_dir`）配置 `oma market` 背后已安装的 `last30days` 引擎；`managed|channel|check_interval_min` 已弃用并被忽略。请参见[市场研究](/docs/guide/market-research)。
- 类型化运行时 schema 涵盖 `providers`、`free`、`agents`、`models`、`vendors`、`session`、`docs` 和稀疏技能段。随附模板还包含 `scm`、`memory`、`serena_reaper` 和 `mcp` 等由消费者负责的区块，其嵌套键由各自消费者管理。不要从此列表推断键，请使用[配置参考](/docs/guide/configuration-reference)和相应功能指南。
- 直接编辑 `oma-config.yaml` 是安全的。`oma install` 和 `oma update` 以正则级字段替换，并保留不由其管理的用户键（例如自定义 `agents:` 覆盖和 `session.quota_cap`）。
- `oma update` 还会追加随附模板已定义但你的文件缺少的顶层键（使用模板默认值），并放在 `# Added by oma update` 标记下。已有键不会修改，现有内容保持字节级不变。你主动删除的键会以模板默认值重新出现；若要退出，请显式设置该键的值，不要删除该键。
