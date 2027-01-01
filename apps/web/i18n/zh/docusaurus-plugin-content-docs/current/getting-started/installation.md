---
title: 安装
description: 安装 oh-my-agent，选择技能和能力提供商，了解生成的项目文件，配置模型与运行时默认值，并使用 oma doctor 验证设置。
---

# 安装

若只处理单个任务，请先从[单个技能](./choose-setup.md#load-one-skill)开始。若需要项目钩子和团队工作流，请使用下方的运行时安装。[安装方式指南](./choose-setup.md)区分了指令加载、技能预设和 Claude Code 市场安装。

Grok Bot 请使用 [Grok Bot 安装页面](/grok-bot/)。原生的 **Add to Grok Bot** 链接需要 Cursor 市场上架审批通过，待审期间不可用。针对 Bot 主机的 `oma install --target grok-bot` 说明见独立的[手动安装指南](https://github.com/first-fluke/oh-my-agent/blob/main/integrations/grok-bot/README.md)。下方的 Grok Build 运行时集成属于不同的安装目标。

## 使用 AI 智能体安装 {#install-with-an-ai-agent}

将以下内容粘贴到你的编码智能体中：

```text
Install and configure oh-my-agent in this project by following this guide:
https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/docs/agent-install.md
```

[智能体安装指南](https://github.com/first-fluke/oh-my-agent/blob/main/docs/agent-install.md)涵盖了 CLI 准备、非交互式项目设置以及使用 `oma doctor` 进行验证。

## 前置要求 {#prerequisites}

- **AI 驱动的 IDE 或 CLI**：至少安装一个受支持的主机，例如 Claude Code、Codex CLI、Qwen Code、Antigravity CLI（`agy`）、Cursor、OpenCode、Kimi Code CLI、Kiro、CommandCode、pi、GitHub Copilot 或 Hermes
- **bun**：JavaScript 运行时和包管理器（安装脚本缺少时会自动安装）
- **uv**：Python 包管理器（引导脚本缺少时会提供安装选项）
- **代码智能提供商**：`oma-code` 是默认提供商。安装器会下载 `oma-code`；如果失败，会发出警告并继续，之后可以用 `oma code install` 重试。选择 Gortex 后，项目模式的 `oma install` 和 `oma update` 会在项目尚未被跟踪时，将其注册到 Gortex 守护进程（`gortex track`），并通过 Gortex CLI 把 OMA 生成的目录加入该项目的排除列表；不会向项目目录写入任何内容。Gortex 本身需要单独安装。
- 如需使用 Serena，请单独安装，确保 MCP 主机能通过 `PATH` 找到 `serena`。运行 `oma install --code-intelligence serena` 即可选择 Serena。OMA 会通过 stdio 注册 Serena，跳过 `oma-code` 下载，也不会启动后台服务。

安装器按能力组织集成。钩子供应商包括 Antigravity、Claude、Codex、CommandCode、Copilot、Cursor、Grok、Kimi、Kiro 和 Qwen；OpenCode 与 pi 使用扩展桥接；Hermes 会获得技能链接；ZCode 会获得 MCP 服务器。你可以选择多个供应商，但第一次任务只需要选择计划使用的主机。

---

## 方式一：一键安装 {#method-1-one-liner-install}

```bash
# macOS / Linux
curl -fsSL https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/apps/cli/install.sh | bash
```

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/apps/cli/install.ps1 | iex
```

两个引导脚本的行为相同：
1. 检测平台（macOS、Linux 或 Windows）
2. 检查 bun 和 uv，缺少时安装
3. 通过 `bun install --global oh-my-agent` 全局安装 `oma` 命令，除非 `oma` 已在 PATH 中（钩子和工作流会调用它）
4. 运行交互式安装器，选择预设和提供商
5. 使用选定的技能和配置创建 `.agents/`
6. 设置运行时集成层（针对检测到的供应商配置钩子、符号链接和设置）
7. 配置代码智能和内存 MCP 服务器

引导脚本会在可选依赖失败后继续，并报告后续命令。AgentMemory 是默认的语义记忆提供商。如果 AgentMemory 的安装、启动或健康检查失败，`oma install` 和 `oma update` 会发出警告但仍会完成；请运行 `oma memory status` 和 `oma memory setup --start` 进行修复。选择 `providers.semantic_memory: none` 或 `honcho`，或设置 `OMA_NO_AGENTMEMORY=1`，会跳过 AgentMemory 的自动准备。安装器结束后运行 `oma doctor`。

### 安装器默认还会做的事 {#what-the-installer-also-does-by-default}

- **Aside 浏览器 MCP**：在交互式设置中预先选中；只有保持选中时，才会在缺失时通过 `curl -fsSL https://releases.aside.com/install.sh | bash` 安装。可以在浏览器 MCP 步骤中取消勾选，或之后用 `oma update mcp` 取消。
- **AgentMemory 服务**：通过 `bun install -g @agentmemory/agentmemory` 安装，并注册为登录服务（launchd、systemd 用户单元或 Windows 计划任务）。
- **写入项目之外**：`~/.claude.json`（将项目标记为受信任的 Claude Code 工作区）、`~/.cursor/cli-config.json`（关闭 Cursor 的提交署名）、`~/.grok/config.toml`（遥测）和 `~/.gemini/antigravity-cli/`（HUD），每项都只针对选中的供应商。将技能链接到主目录下的供应商文件夹（Antigravity、Hermes、Kimi）之前会先询问。
- **遥测退出**：Claude `DISABLE_TELEMETRY=1`（这也会关闭 Claude Code Remote Control），以及 Gemini、Qwen、Codex 和 Grok 的使用统计。设置 `telemetry: true` 可保留供应商默认值。
- **Claude Code 设置**：补全 `.claude/settings.json` 中尚未设置的键，包括 `skipDangerousModePermissionPrompt: true`、`effortLevel: high`、`cleanupPeriodDays: 180`，以及关闭 auto memory、adaptive thinking、错误报告和内置 git 指令的 env 标志。你已经设置的值会保留。
- **不经询问就运行的命令**：Claude Code 中是 `git add`、`ls`、`oma` 和 `oma-code` 的工具（`.claude/settings.json` 中的 `permissions.allow`），Qwen Code 中是 `ls` 和 `oma`（`.qwen/settings.json`）。想重新被询问，就把同一条目也写进 `permissions.ask`；只删除的条目会在下次 `oma update` 时恢复。
- **共同作者 trailer**：Claude Code 的提交署名变为 `Co-Authored-By: First Fluke <our.first.fluke@gmail.com>`，PR 会附上一行 "Generated with oh-my-agent"。设置 `scm.co_author.enabled: false` 可关闭。此时 Claude Code 自己的 trailer 和 PR 署名行也不会出现：如果你没有设置自己的文本，oma 会在 `.claude/settings.json`（全局安装时为 `~/.claude/settings.json`）中写入 `attribution.commit: ""` 和 `attribution.pr: ""`。重新开启时，也要删除这两个键，因为 oma 不会替换空文本。
- **关闭原生提交 trailer**：无论 `scm.co_author` 如何设置，Copilot CLI 的 `.github/copilot/settings.json` 都会写入 `includeCoAuthoredBy: false`，Command Code 的 `.commandcode/settings.json` 都会写入 `attribution.commit: ""`，使 Command Code 不再追加 `Co-authored-by: CommandCodeBot`。全局安装会将 Command Code 设置写入 `~/.commandcode/settings.json`；Copilot 设置仅按项目生效。
- **commit-msg 守卫**：`.githooks/commit-msg` 会拒绝不在 `.githooks/co-authors.allow` 或 `scm.co_author.email` 中的 `Co-authored-by` 地址。只有项目的首次安装才会设置 `git config --local core.hooksPath .githooks`，并且仅在该值未设置、也没有其他方式管理钩子（hk、husky、lefthook、pre-commit 或 `.git/hooks` 中的文件）时设置；否则 oma 会打印如何启用该守卫。如果早期版本设置了该值，而你自己的钩子不再运行，请运行 `git config --unset core.hooksPath`。设置 `scm.co_author.enforce_hook: false` 可退出。
- **后台更新**：`oma update` 会在后台更新 `oma` CLI（用 `auto_update_cli: false` 或 `OMA_SKIP_VERSION_CHECK=1` 停止），并下载与之对应的 `oma-code`。
- **非交互式运行**（`-y`、`OMA_YES=1`、`CI=true`）在重新安装时使用已保存的安装预设，否则安装全部技能，除非 `--preset` 选择了其他预设（角色组合包或旧版技能预设）；同时使用 `model_preset: auto`，并以 Python 作为后端语言。除非已保存的 `mcp.devtools_browsers` 条目或 `marketing` 等角色组合包已选中某个浏览器，否则不会选择任何浏览器 MCP（也会跳过 Aside 安装脚本）。不带 `--preset` 的全新无人值守运行会安装全部技能，但不会写入已保存的 `preset:`；传入 `--preset all` 可持久化该选择。

---

## 方式二：通过 bunx 手动安装 {#method-2-manual-install-via-bunx}

```bash
bunx oh-my-agent@latest
```

这会启动交互式安装器，但不会执行依赖引导。你需要先安装 bun。

安装器会先询问安装预设，再让你逐项调整预填值。角色组合包定义在 `apps/cli/platform/install-presets.ts` 中，旧版纯技能预设定义在 `apps/cli/constants/skill-data.ts` 的 `PRESETS` 中。两层只共用一个 `--preset` 名称 `all`，在两层中都表示同一个全部技能列表：

### 预设 {#presets}

选择与仓库所需工作相匹配的预设。下表中的技能名称省略了 `oma-` 前缀。

**角色安装预设**一次回答多项提示：它们会预填技能列表、DevTools 浏览器 MCP 选择和代码智能提供商，并附带 `oma update` 后续应用的新技能策略。在交互模式下，每个预填值仍可在各自的提示（或对应的提供商标志）中单独覆盖；重新安装时，已保存的提供商或浏览器选择仍然优先于预填值。

| 预设 | 适用的项目 | 包含的技能 | 浏览器 MCP 预填 | 代码智能 | 更新时的新技能 |
|--------|-------------------------------|-----------------|------------------|-------------------|----------------------|
| **all** | 任何项目，或希望所有工作流开箱即用 | 注册表中的全部技能 (33) | 默认提示（交互模式下预选 Aside；无人值守时除非已保存否则不选） | `oma-code` | 保留（`--with-new-skills` 行为） |
| **engineer** | 软件仓库：实现、审查、调试、基础设施与仓库工作流 | architecture, backend, brainstorm, db, debug, design, dev-workflow, docs, explanation, frontend, mobile, observability, orchestration, pm, qa, refactor, scm, search, security, tf-infra, unslop (21) | 默认提示 | `oma-code` | 不自动安装；传入 `--with-new-skills` 以添加 |
| **researcher** | 文献、市场或文档研究及学术写作 | academic-writing, explanation, hwp, market, pdf, scholar, scm, search, translation (9) | 不预填（已保存的选择仍然优先） | `oma-code` | 不自动安装；传入 `--with-new-skills` 以添加 |
| **marketing** | 市场研究、视觉设计、内容制作与演示文稿 | design, image, market, pm, scm, slide, translation, unslop, video, voice (10) | 预填 Chrome DevTools（已保存的选择仍然优先） | `oma-code` | 不自动安装；传入 `--with-new-skills` 以添加 |

在交互提示中或通过 `--preset all|engineer|researcher|marketing` 选择的角色组合包会作为顶级字段 `preset:` 保存在 `.agents/oma-config.yaml` 中。`oma update` 会重新应用它（读取其新技能策略），`oma update mcp` 也会在没有已保存浏览器选择时重新应用它的浏览器预填选项；向 `oma update` 或 `oma update mcp` 传入 `--preset <name>` 可覆盖并持久化另一个组合包。在非交互式重新安装时会复用已保存的组合包。没有已保存组合包的全新非交互式运行会安装全部技能，但不会写入 `preset:`；传入 `--preset all` 可持久化它。

**旧版纯技能预设**仍可通过 `--preset` 供现有脚本使用。它们只选择技能维度：不预填浏览器 MCP、代码智能提供商或新技能策略，也不会保存为 `preset:`。共享文件、智能体、工作流、钩子和提供方设置仍遵循运行时安装器，使用较小的预设重装时也会保留之前已安装的技能。

| 预设 | 适用的项目 | 包含的技能 | 数量 |
|--------|-------------------------------|-----------------|-------|
| **fullstack** | 带后端和 Terraform 基础设施的 Web 与移动客户端 | architecture, brainstorm, design, frontend, unslop, backend, mobile, db, pm, qa, orchestration, debug, scm, tf-infra, dev-workflow | 15 |
| **fullstack-web** | 带后端和数据库的 Web 前端 | architecture, brainstorm, design, frontend, unslop, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 13 |
| **fullstack-mobile** | 带后端和数据库的移动应用 | architecture, brainstorm, design, mobile, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 12 |
| **frontend** | 仅 Web UI | architecture, brainstorm, design, frontend, unslop, pm, qa, orchestration, debug, scm | 10 |
| **backend** | 带数据库的 API 或服务 | architecture, brainstorm, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 10 |
| **mobile** | 仅移动应用 | architecture, brainstorm, mobile, pm, qa, orchestration, debug, scm | 8 |
| **devops** | 基础设施、CI/CD 和可观测性工作 | architecture, brainstorm, tf-infra, dev-workflow, observability, pm, qa, orchestration, debug, scm | 10 |
| **security** | 安全扫描、代码审查和修复 | security, architecture, qa, debug, refactor, scm | 6 |
| **research** | 论文、市场研究以及 PDF/HWP/Office 转换 | scholar, market, pdf, hwp, academic-writing, search, translation, scm | 8 |
| **content** | 设计素材、图像、语音和文字内容 | design, image, voice, academic-writing, translation, unslop, scm | 7 |

预设是技能集合，不会为每项技能创建一个子智能体定义。`all` 预设从实时技能注册表展开，因此列表可以随着仓库增长。精选角色组合包和旧版领域预设只包含该方向所需的技能。

从命令行选择预设：

```bash
oma install --preset engineer --yes
oma install --preset researcher --yes
oma install --preset marketing --yes
oma install --preset frontend --yes # legacy skill-only preset
```

`--preset` 使用上表中的角色组合包名和旧版名称，优先级高于交互式预设与技能提示以及非交互式的 `all` 默认值。未知名称会在安装开始前被拒绝。省略该选项时，交互模式下会询问预设，无人值守模式下则沿用现有的选择流程。自定义选择只能通过交互式菜单完成，`--preset` 不接受 `custom` 和空值。在交互模式下，当安装器询问是否自定义时，仍可微调角色组合包预填的技能。

安装完成后，请查看已选技能列表和工作流可用性报告。只有当工作流所需的技能清单包含有效名称和说明时，该工作流才会公开暴露。现有保留的技能可以满足这些要求。条件引用会单独报告，不会扩展所选预设。此检查只覆盖清单；工具、提供方、凭据和执行仍需各自单独验证。

### 需要预设之外技能的工作流 {#workflows-that-need-skills-outside-a-preset}

每个预设都会复制工作流和智能体定义，但只有所需技能可用的工作流才会公开对应的命令和提示词。例如，全新安装的 frontend 预设不会提供 `/docs`，因为它缺少 `oma-docs`；而 `/work` 和 `/ultrawork` 可以使用，因为该预设自带的 PM、QA 和 orchestration 技能已经满足它们的入口要求。角色组合包遵循同样的规则：全新安装的 `engineer` 满足 `/docs`、`/explain` 和 `/security`，全新安装的 `researcher` 满足 `/explain` 但不满足 `/plan` 或 `/review`（既没有 PM 也没有 QA），全新安装的 `marketing` 满足 `/video` 和 `/plan` 但不满足 `/review`。安装器会报告缺少的技能，而不会自动切换到 `all`。

| 工作流 | 必需的入口技能 | 包含这些技能的预设 |
|----------|-------------|-------------------------|
| `/oma-mode` | 无 | 所有预设 |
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
| `/scm` | oma-scm | 所有预设 |

分支级引用仍然只是建议性的。例如，`/convert` 会在检查输入后再选择 PDF、HWP 或视频工具；`/oma-mode` 和 `/ultrawork` 在重构分支上可能需要 `oma-refactor`。这些引用不是无条件的入口要求。

运行 `oma doctor` 可诊断缺失或无效的清单。要添加缺失的技能，请运行 `oma install` 并选择 **Select individually**。修复清单后，运行 `oma link` 刷新工作流暴露列表；重新安装也会刷新它。对于 OMA 全局安装，请使用对应的 `--global` 作用域。移除不可用的 OMA 命令时，用户自有的命令会保留。

### 领域插件 {#domain-plugins}

Claude Code 市场用户在添加 `oh-my-agent` 市场后，可以选择领域入口：

```bash
claude plugin install oma-frontend@oh-my-agent
# Alternatives: oma-security@oh-my-agent, oma-research@oh-my-agent
```

领域入口包含 frontend、security 或 research 技能以及匹配的原生智能体选择。每个入口还为这些技能能够运行的每个工作流提供命令，例如 `/oma-security:security`。它们的会话引导程序会把该预设传给运行时安装器。共享运行时设置和现有已安装技能遵循上述安装器行为。`oma` 入口则保留完整插件。生成的 Codex 市场目录以及 Grok Build 和 ZCode 目录中也声明了相同的领域根入口。Antigravity CLI（对生成目录或 `oma-antigravity-plugin.tar.gz` 发布产物执行 `agy plugin install ./antigravity-plugin`）、Grok Build CLI、ZCode 和 Kimi Code（`/plugins install`）各自读取生成的清单；各宿主的具体步骤见[兼容 Claude 的插件宿主](../guide/vendor-capabilities.md#claude-compatible-plugin-hosts)。

固定版本的宿主 CI 作业会在全新 runner 上注册本地市场、安装领域入口并检查生成的清单。这些检查不调用模型。运行时凭据、外部提供方以及首个任务的成功执行仍需各自验证。发布检查还要求每个领域根入口中的两份清单都与 CLI 版本一致，并配有 Release Please 版本更新器。

无论选择哪个预设，共享资源（`_shared/`）都会安装。这些资源包括核心路由、上下文加载、结果契约和内存协议。

### 安装后生成的内容 {#what-gets-created}

安装后，项目会包含：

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

安装器只会为你选择的主机创建供应商目录。钩子源代码保留在 `.agents/hooks/core/`；生成的供应商文件是集成输出。

---

## 方式三：全局安装 {#method-3-global-install}

如需使用 CLI 级功能（智能体启动和诊断），请全局安装 oh-my-agent：

:::note
本节安装的是 `oma` 命令。它不同于 `oma install --global`，后者会把技能、工作流和规则安装到 OMA 全局主目录（`~/.oma/.agents/`），供所有项目使用。请参阅[全局安装](../guide/global-install.md)。
:::

### Homebrew（macOS/Linux） {#homebrew-macoslinux}

```bash
brew install oh-my-agent
```

### npm / bun 全局安装 {#npm--bun-global}

```bash
bun install --global oh-my-agent
# or
npm install --global oh-my-agent
```

这会全局安装 `oma` 命令，让你可以从任意目录访问全部 CLI 命令：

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
oma memory init # Initialize coordination memory schema
oma auth status # Check CLI auth status
oma search # Mechanical search primitives
oma image # Multi-vendor AI image generation
oma video # Video generation and capture
oma voice # Speech and transcription through a local app
oma slide # Presentation generation and export
```

`oma` 是 `oh-my-agent` 的缩写。两者都可以作为 CLI 命令使用。

---

## AI CLI 工具安装 {#ai-cli-tool-installation}

你至少需要安装一个 AI CLI 工具。oh-my-agent 支持多个供应商，可以通过智能体到 CLI 的映射，为不同智能体混用不同 CLI。

### Claude Code {#claude-code}

```bash
curl -fsSL https://claude.ai/install.sh | bash
# or
npm install --global @anthropic-ai/claude-code
```

首次运行时会自动完成认证。Claude Code 使用 `.claude/` 保存钩子和设置，技能通过符号链接从 `.agents/skills/` 引入。

### Codex CLI {#codex-cli}

```bash
bun install --global @openai/codex
# or
npm install --global @openai/codex
```

安装后运行 `codex login` 完成认证。

### Qwen CLI {#qwen-cli}

```bash
bun install --global @qwen-code/qwen-code
```

安装后在 CLI 中运行 `/auth` 完成认证。

### Antigravity CLI（`agy`） {#antigravity-cli-agy}

```bash
curl -fsSL https://antigravity.google/cli/install.sh | bash
```

首次运行时由 `agy` 处理认证。二进制文件名为 `agy`。在无头环境中，改为设置 `ANTIGRAVITY_API_KEY` 环境变量。`oma doctor` 会通过 `~/.gemini/antigravity-cli/cache/onboarding.json` 报告认证状态。

---

## oma-config.yaml {#oma-configyaml}

`oma install` 命令会创建 `.agents/oma-config.yaml`。这是所有 oh-my-agent 行为的中央配置文件：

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

# Optional — capability providers (defaults are context7/native/oma-code/agentmemory)
# providers:
#   docs: context7
#   web: native
#   code_intelligence: oma-code
#   code_intelligence_guard: block   # deny native Grep/Glob/rg while the provider is available (off to disable)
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

### 字段参考 {#field-reference}

| 字段 | 类型 | 必填 | 说明 |
|-------|------|----------|-------------|
| `language` | string | 是 | 响应语言代码。支持 en、ko、ja、zh、es、fr、de、pt、ru、nl、pl。 |
| `model_preset` | string | 是 | 当前[模型预设](./glossary.md#model-preset)键。`auto` 遵循当前运行时；固定键包括 `free`、`antigravity`、`claude`、`codex`、`qwen`、`cursor`、`kiro` 和 `mixed`。参见[按智能体配置模型](../guide/per-agent-models.md)。 |
| `preset` | string | 否 | 安装时选择并保存的角色安装预设（`all`、`engineer`、`researcher` 或 `marketing`）。`oma update` 会重新应用其新技能策略，`oma update mcp` 会重新应用其浏览器预填选项；向任一命令传入 `--preset` 可覆盖并持久化新的组合包。参见[预设](#presets)。该字段与 `model_preset` 不同。 |
| `agents` | map | 否 | 按角色覆盖的模型设置；`agents.default` 包含 `cli`（仅由 `oma agent spawn` 读取：运行时未知时要启动的供应商）以及默认的 `effort`、`thinking` 和 `memory`。 |
| `providers` | map | 否 | 能力提供商：`code_intelligence`（`oma-code`、`gortex` 或 `serena`）、`code_intelligence_guard`（`block` 或 `off`）、`docs`（`context7`）、`web`（`native` 或 `brave`）和 `semantic_memory`（`agentmemory`、`honcho` 或 `none`）；对应的凭据章节（`brave`、`exa`、`honcho`）；以及具名 LLM 提供商，如 `free`（`model_preset: free` 使用的 FreeLLMAPI 网关）。请把 API 密钥保留在环境变量中。 |
| `date_format` | string | 否 | 时间戳格式（`ISO`、`US`、`EU`）。默认值：`ISO`。 |
| `timezone` | string | 否 | 时区标识符（例如 `Asia/Seoul`）。省略时使用主机系统时区。 |
| `auto_update_cli` | boolean | 否 | `oma update` 是否同时更新 CLI。该命令会等待包管理器完成，并检查 PATH 选中的版本。默认值：`true`（使用 `false` 退出）。如果 CLI 比项目的资源旧，`oma update` 会先更新 CLI 并请你再运行一次；若无法更新，则在不更改资源的情况下停止。 |
| `telemetry` | boolean | 否 | 是否加入供应商遥测。默认值：`false`。 |
| `agents` | map | 否 | 按智能体进行的部分覆盖（仅对象形式的 `AgentSpec`）。在预设默认值之上进行浅合并。 |
| `models` | map | 否 | 用户定义的模型 slug，过去保存在 `models.yaml` 中。 |
| `mcp.devtools_browsers` | list | 否 | DevTools MCP 使用的浏览器：`aside`、`chrome`、`ego` 或 `firefox`。省略时保留现有设置；`[]` 会显式停用浏览器服务器。 |

> **配置格式：** OMA 从 `.agents/oma-config.yaml` 读取共享配置。 请将机器专属设置放在 `.agents/oma-config.local.yaml`。安装、链接和更新命令会将该文件加入 `.gitignore`。 本地文件无效时，配置加载会停止。 `OMA_MODEL_PRESET` 会在当前进程中覆盖文件值。

### 供应商解析 {#vendor-resolution}

启动智能体时，CLI 分两步解析设置：先是 `agents.<id>`，然后是运行时（`model_preset: auto`）或所选内置预设中该角色的条目。预设未列出的角色跟随运行时。当 `model_preset: auto` 时，当前运行时的原生配置提供模型；未知运行时回退到 `agents.default.cli`。完整矩阵见[按智能体配置模型](../guide/per-agent-models.md)。

---

## 验证：`oma doctor` {#verification-oma-doctor}

安装和设置完成后，验证各项是否正常：

```bash
oma doctor
```

此命令会检查：
- 选定的主机 CLI 已安装且可访问；可选工具会单独报告
- 已配置的 MCP 服务器条目有效（例如 `oma-code`、Gortex、Serena、Context7 或 DevTools）
- 技能文件存在，且 SKILL.md 的前置元数据有效
- 符号链接和钩子脚本指向有效目标
- 供应商设置文件中的钩子配置正确
- 选定的代码智能和内存提供商可访问（使用 Gortex 时，还会检查当前项目是否在守护进程的跟踪集合中）
- 选择 Serena 时，`oma doctor` 会检查 `PATH` 和 MCP 条目。
- `oma-config.yaml` 有效且包含必填字段

如果发现问题，`oma doctor` 会指出缺失或无效的项目，并区分第一次任务的阻塞项与可选集成警告。

要查看每个智能体解析出的模型和 CLI，请运行：

```bash
oma doctor --profile
```

完整矩阵和迁移细节见[按智能体配置模型](../guide/per-agent-models.md)。

---

## 更新 {#updating}

### CLI 更新 {#cli-update}

```bash
oma update
```

这会把全局 oh-my-agent CLI 更新到最新版本。

### 项目技能更新 {#project-skills-update}

可以通过 GitHub Action（`apps/update-action/`）自动更新项目中的技能和工作流，也可以手动重新运行安装器：

```bash
bunx oh-my-agent@latest
```

安装器会检测已有安装并提供更新选项，同时保留你的 `oma-config.yaml` 和所有自定义配置。

---

## 接下来 {#what-is-next}

在选定的 AI IDE 或 CLI 中打开项目，开始使用 oh-my-agent。技能路由取决于主机；启用的钩子可以检测工作流。试试：

```text
"Build a login form with email validation using Tailwind CSS"
```

也可以使用工作流命令：

```text
/plan authentication feature with JWT and refresh tokens
```

详见[使用指南](/docs/guide/usage)，或阅读[智能体](/docs/core-concepts/agents)了解每个专家的职责。如果安装或钩子的行为不符合预期，请参阅[故障排查](../guide/troubleshooting.md)。
