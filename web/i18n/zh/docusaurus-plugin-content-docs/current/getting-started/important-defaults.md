---
title: "重要默认值"
description: "影响路由、模型选择、提供方、更新、遥测、浏览器 MCP、Serena 传输和工作流恢复的 oh-my-agent 默认值。"
sidebar_label: 重要默认值
---

# 重要默认值

这些默认值适用于已安装的 OMA 运行时。用 `skills use` 加载单个技能只提供指令，不会配置项目钩子、提供方或服务。先从[选择设置](./choose-setup.md)确定这条任务路径或运行时安装。

默认值的目标是让首个项目可以使用，同时保持用户拥有的配置稳定。默认值在运行时解析，因此省略某个键和明确设置空值可能产生不同的行为。当 harness 可以运行却与预期不同时，从这里开始排查。

## 影响首次运行的默认值 {#defaults-that-affect-the-first-run}

| 区域 | 默认值 | 影响 | 覆盖方式 |
|---|---|---|---|
| 响应语言 | 已保存的语言，否则为系统语言；回退到 `en` | 安装时不询问即可检测语言。区域语言环境会映射到受支持的基础语言，例如 `ko_KR.UTF-8` → `ko`；不支持的语言环境使用 `en`。用户提示的语言优先于这项设置。 | `.agents/oma-config.yaml` 中的 `language` |
| 模型路由（[模型预设](./glossary.md#model-preset)） | `auto` | 使用当前运行时的原生智能体配置。未知运行时在已设置时回退到 `agents.default.cli`。 | `model_preset`、`agents.default.cli` 或 `agents.<id>` |
| 技能内容（[技能预设](./glossary.md#skill-preset)） | 交互式选择；无人值守安装时为 `all`，除非指定了 `--preset` | 预设选择技能。共享文件、全部工作流和智能体定义、钩子以及提供方设置仍属于运行时安装；其他已有技能会保留。 | `oma install --preset <name>`；参见[预设限制](./installation.md#presets) |
| 代码智能（[能力提供商](./glossary.md#capability-provider)） | `serena` | 新安装会尝试安装 Serena，并接入其 MCP 配置。 | `providers.code_intelligence: gortex` 或 `serena` |
| 代码搜索保护 | `block` | 只要配置了代码智能提供方，PreToolUse 钩子就会拒绝原生 `Grep`/`Glob` 和递归 shell 搜索（`rg`、`grep -r`、`find -name`），并引导智能体改用提供方的工具。仅限已确认排除项或项目之外路径的搜索会被放行。该钩子不会提示针对项目源代码的绕过方式。 | `providers.code_intelligence_guard: off` |
| 角色守卫 | 开启 | 在 Claude Code 和 Codex 中，PreToolUse 钩子会拒绝只做审查或调研的角色编辑项目，也会拒绝任何角色编辑 `.agents/`。允许写入结果文件。无法发现通过 shell 命令进行的编辑。 | `role_guard.enabled: false` |
| 语义内存 | `agentmemory` | 安装和更新会复用健康的 AgentMemory 端点，或安装并启动托管的本地服务。如果 AgentMemory 的安装、启动或健康检查失败，`oma install` 和 `oma update` 会发出警告但仍会完成；请运行 `oma memory status` 和 `oma memory setup --start` 进行修复。显式的自定义端点只会被检查，不会被替换。 | `providers.semantic_memory: honcho` 或 `none`；`OMA_NO_AGENTMEMORY=1` 会跳过 AgentMemory 设置。 |
| 网页搜索 | `native` | 除非选择了提供方，否则搜索使用运行时的原生网页通道。 | `providers.web` |
| 文档提供方 | `context7` | 技能请求文档查找时使用 Context7 提供方。 | `providers.docs` |
| 遥测 | disabled | OMA 在链接时写入供应商退出设置。 | `telemetry: true` |
| CLI 自动更新 | enabled | 除非禁用，否则 CLI 会检查更新。当项目资源比 CLI 更新时，钩子会告知智能体，并在后台只更新 CLI。 | `auto_update_cli: false` |
| 日期格式 | `ISO` | 项目未设置格式时使用 ISO 风格格式。 | `date_format: US` 或 `EU` |
| 时区 | system time zone | 省略 `timezone` 时，计划任务和报告时间遵循宿主时区。 | `timezone: Australia/Sydney`（或其他 IANA 名称） |
| Serena 传输 | `bridge` | 会话共享一个按项目划分的 Serena 服务器。bridge 是唯一路径：会话中途守护进程崩溃时会自行恢复，且没有自动回退到 stdio。 | `serena.mode: stdio` |
| Serena 自动更新 | enabled | `oma update` 会在可能时升级本地 Serena 工具。 | `serena.auto_update: false` |
| Serena 项目信任 | 信任所有项目 | 在 `trusted_project_path_patterns` 缺失或为空的新 Serena 2.x 配置中，OMA 会设置 `["**"]`，使项目的 `ls_specific_settings` 生效。信任项目同时也会允许其 `activation_command`；用户自定义的模式不会被覆盖。 | `serena.trust_all_projects: false` |
| 浏览器 DevTools MCP | unset | 保留现有浏览器条目；新的交互式安装会提供 `aside`。 | `mcp.devtools_browsers: [aside]`、`[chrome]`、`[firefox]`、`[ego]` 或 `[]` |
| Serena Reaper | scheduled path disabled | `serena_reaper.enabled: false` 会让定期回收保持停用。交互式 `oma serena reap` 仍会运行。 | `serena_reaper.enabled: true` 加 `oma serena reaper enable` |

提供方名称和默认值来自运行时加载器与安装器提示。安装器生成的配置文件包含可用区块的注释；使用这些注释作为与版本对应的模式指南。

## 配置优先级 {#configuration-precedence}

OMA 从 `$OMA_HOME/.agents/`（默认为 `~/.oma/.agents/`）加载全局默认值，然后叠加最近的项目 `.agents/` 共享配置及其本地文件。不同祖先目录中的项目根不会合并。`OMA_MODEL_PRESET` 会在文件加载之后覆盖 `model_preset`。本地配置无效时会停止加载。 在各个范围内，`oma-config.local.yaml` 优先于 `oma-config.yaml`。

在固定预设顺序之前，模型路由有两个特殊情况：

- `model_preset: auto` 使用当前运行时的原生智能体和模型配置。明确的 `agents.<id>` 覆盖仍优先；未知运行时可以使用 `agents.default.cli`。
- `model_preset: free`（或其他 `providers.<name>` LLM 提供方）时，子进程使用该网关。`providers.free.default_model` 选择网关模型，并替换每个智能体的模型固定值；省略它时使用 `FREELLM_MODEL`，或使用提供方回退值 `auto`。

对于固定预设，有效优先级如下：

1. `agents.<id>` 的显式覆盖。
2. 内置预设中该角色的条目。预设未列出的角色跟随运行时，与 `auto` 相同。

`agents.default.cli` 仅由 `oma agent spawn` 读取：它指定运行时未知时要启动的供应商。`custom_presets` 和 `agents.orchestrator` 已不再读取；配置文件中仍有它们时，`oma doctor` 会指出。

`free` 预设为三个提供方设置提供默认值：`base_url` 为 `http://127.0.0.1:31415/v1`，`api_key_env` 为 `FREELLM_API_KEY`（兼容别名 `FREELLMAPI_API_KEY` 也接受），`model` 为 `auto`。所选环境变量中仍必须有可用 API 密钥；不存在供应商回退。需要保持机器本地时，将这些值写入 `oma-config.local.yaml`，或使用 `FREELLM_BASE_URL` 和 `FREELLM_MODEL` 进行进程级覆盖。

## 后果容易被忽略的默认值 {#defaults-with-surprising-consequences}

省略 `mcp.devtools_browsers` 键表示“保留当前浏览器条目”。明确的空列表会在协调时移除浏览器条目。浏览器 MCP 进程按智能体会话运行，因此仅在任务需要驱动浏览器时启用它们。

默认的 Serena `bridge` 模式会在多个智能体共用项目时减少重复的语言服务器进程。没有自动回退到 stdio：bridge 是唯一路径，并且会自行恢复——共享守护进程在会话中途崩溃时，它会启动新的守护进程并重新初始化会话；在 Serena 不可用期间，代码搜索 guard 不再阻止原生搜索。`stdio` 仍是需要严格进程隔离时的显式选择。Serena 会在下一次工具调用时自我修复语言服务器子进程；内存回收器是独立的，正常使用不必启用它。

Serena 2.x 在新配置中会将 `trusted_project_path_patterns` 留空，这意味着项目级的 `ls_specific_settings`（包括 OMA 的 Dart SDK 与延迟分析设置）会被忽略。OMA 默认信任所有项目，仅在该键缺失或为空时写入 `trusted_project_path_patterns: ["**"]`；已有的用户模式会被保留。由于受信任的项目还可以执行 `activation_command`，如果你希望 OMA 不管理信任，请在 `oma-config.yaml` 中设置 `serena.trust_all_projects: false`。

默认遥测设置为退出。设置 `telemetry: true` 后，下一次链接或更新会移除 OMA 的供应商退出条目，这可能重新启用依赖遥测的供应商功能。此设置控制供应商集成变更，不会改变 OMA 为自身记账而写入的会话成本文件。

Serena 的使用情况上报是单独的设置，默认关闭：OMA 会为它启动的 Serena 以及它写入的 `stdio` MCP 条目设置 `SERENA_USAGE_REPORTING=false`。如需保留上报，请在环境中或在 Serena MCP 条目的 `env` 块中将该变量设为 `true`（在该条目中 `env` 优先）。

## 恢复路径 {#recovery-paths}

| 症状 | 先检查 | 恢复方式 |
|---|---|---|
| 供应商文件过期 | `oma doctor` 和 `oma link --dry-run` | 编辑 `.agents/` 后运行 `oma link <vendor>`；保留 SSOT 作为来源。 |
| 模型不被接受 | `oma doctor --profile` | 切换到 `auto`，使用内置预设，或在 `models:` 下定义模型 slug。 |
| Serena 工具超时 | `oma doctor` 和提供方区块 | 尝试 `serena.mode: stdio`；如果问题是内存压力，使用 `oma serena reap --dry-run` 预览。 |
| [持久化工作流](./glossary.md#persistent-workflow)无法停止 | `.agents/state/*-state.json` | 说出 `workflow done`；只有在工作流未清理时才检查状态文件。 |
| 计划回收器没有动作 | `oma doctor` 的 Serena Reaper 区块 | 设置 `serena_reaper.enabled: true`，然后运行 `oma serena reaper enable`。 |
| 本地配置导致启动失败 | `oma doctor` 的错误路径 | 修复或移除本地覆盖. |

继续阅读[安装](./installation.md)、[按智能体配置模型](../guide/per-agent-models.md)或[OMA 配置语义](../guide/oma-config-semantics.md)。对于此处未列出的问题，请参阅[故障排查](../guide/troubleshooting.md)。
