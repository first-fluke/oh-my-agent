# oh-my-agent

**一天交付 400+ 次贡献。**

[![npm version](https://img.shields.io/npm/v/oh-my-agent?color=cb3837&logo=npm)](https://www.npmjs.com/package/oh-my-agent) [![npm downloads](https://img.shields.io/npm/dm/oh-my-agent?color=cb3837&logo=npm)](https://www.npmjs.com/package/oh-my-agent) [![GitHub stars](https://img.shields.io/github/stars/first-fluke/oh-my-agent?style=flat&logo=github)](https://github.com/first-fluke/oh-my-agent) [![License](https://img.shields.io/badge/license-MITNC--1.0-blue)](https://github.com/first-fluke/oh-my-agent/blob/main/LICENSE) [![Last Updated](https://img.shields.io/github/last-commit/first-fluke/oh-my-agent?label=updated&logo=git)](https://github.com/first-fluke/oh-my-agent/commits/main)

[English](../README.md) | [한국어](./README.ko.md) | [Português](./README.pt.md) | [日本語](./README.ja.md) | [Français](./README.fr.md) | [Español](./README.es.md) | [Nederlands](./README.nl.md) | [Polski](./README.pl.md) | [Русский](./README.ru.md) | [Deutsch](./README.de.md) | [Tiếng Việt](./README.vi.md) | [ภาษาไทย](./README.th.md)

<a id="install"></a>
## 安装

### 给人用

在项目根目录运行。

```bash
curl -fsSL https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.sh | bash
```

### 给 AI agent 用

把下面这段贴进你的编码 agent：

```text
Install and configure oh-my-agent in this project by following this guide:
https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/docs/agent-install.md
```

[agent 安装指南](./agent-install.md)涵盖非交互式设置和验证。如果你就是那个 agent，请阅读该指南并完成安装。

然后打开你的 agent，输入 `/oma-mode build a TODO app with login`。

oh-my-agent（`oma`）把 Claude Code、Codex CLI、Cursor 以及其他编码 agent 变成一支团队。规划者拆解工作，工程师并行构建，审查者检查结果，调试者修复根因。

<a id="start-with-your-task"></a>
## 从你的任务开始

选一项任务。把一个技能加载到你已经在用的 agent 里，或者安装整支团队。

| 你的任务 | 从这里开始 | 第一条请求 |
|---|---|---|
| [审查 AI 写的代码](../web/docs/tasks/review-ai-code.md) | `bunx skills use first-fluke/oh-my-agent@oma-qa` | "Review this diff for bugs and missing checks. Cite the affected lines." |
| [设计管理界面](../web/docs/tasks/design-admin-ui.md) | `bunx skills use first-fluke/oh-my-agent@oma-design` | "Review the hierarchy and table density of our admin page." |
| [修复失败的测试](../web/docs/tasks/debug-failing-tests.md) | `bunx skills use first-fluke/oh-my-agent@oma-debug` | "Reproduce this test failure, fix its cause, and run the affected checks." |
| 审查系统边界 | `bunx skills use first-fluke/oh-my-agent@oma-architecture` | "Review the boundary between our API and worker." |
| 运行整支团队 | [安装 oma](#install) | `/oma-mode add login to this app` |

在 agent 的终端里运行 `skills use` 命令。它会加载那一个技能。需要带工作流的整支团队时，[安装 oma](#install)。其他选择见[选择设置](../web/docs/getting-started/choose-setup.md)。

[![Oh-My-Agent: A 6+1-Layer Harness Architecture](./assets/architecture/oh-my-agent-architecture.png)](./assets/architecture/oh-my-agent-architecture.svg)

安装之后运行 `oma doctor`。[最初 5 分钟](#your-first-5-minutes)从一项只读任务开始，然后再进入团队工作流。

## 你会得到什么

**工作流**是你输入（或直接说出）的东西。工作流会召集**角色**，也就是各位专家。**技能**是专业知识：每个角色都带着自己的技能，其余技能则在任务需要时由你的 agent 加载。

| | 能给你什么 | 试一试 |
|---|---|---|
| **专家角色** | PM、架构师、后端、前端、移动端、数据库和基础设施工程师、QA 审查者、调试者、重构者、文档管理员、研究员（[认识他们](#meet-the-team)） | `/oma-mode build a TODO app with login` |
| **工作流** | 斜杠命令，从 `/brainstorm`、`/plan` 到 `/review`、`/debug` 和 `/scm`。持久型模式在普通请求点名时也会启动 | “ultrawork: add rate limiting” |
| **技能** | 只在任务需要时加载的领域知识：UI、API、schema、Terraform、CI、安全、git、可观测性 | 自动加载，例如“add a Terraform S3 bucket” |
| **能打开的文件** | 计划、设计文档、API 契约、ADR、bug 笔记、各 agent 的结果、安全证据、HTML 讲解文档、回顾总结 | `ls .agents/results` |
| **研究与内容** | 带引用的搜索、市场研究、论文、幻灯片、MP4 视频、图像、本地语音、PDF/HWP/Office 转 Markdown | `/video`、`/convert` |
| **一个目录，多个运行时** | 一个可移植的 `.agents/` 目录，写入每个运行时自己的配置文件 | `oma link cursor` |

**[安装](#install)** · **[最初 5 分钟](#your-first-5-minutes)** · **[团队](#meet-the-team)** · **[选哪个工作流？](#how-the-team-works-together)** · **[全部功能](#everything-in-the-box)** · **[兼容的运行时](#works-with)** · **[常见问题](#faq)** · **[文档](https://firstfluke.com/oh-my-agent/)**

<a id="installation-details"></a>
## 安装细节

脚本会在缺少 [bun](https://bun.sh) 时安装它，再全局安装 `oma` 命令（`bun install --global oh-my-agent`，如果 `oma` 已在 PATH 中则跳过），然后启动交互式设置。hook（关键词检测和 Stop 门禁）以及若干工作流会调用这个全局安装的 `oma` 命令。找不到它时，hook 会静默地什么也不做。如果不用脚本，请自行通过 `bun install --global oh-my-agent` 安装（`npm install --global oh-my-agent` 或 `brew install oh-my-agent` 也可以）。

<details>
<summary>Windows，或不使用安装脚本</summary>

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.ps1 | iex
```

```bash
# 任意装有 bun 的 OS：同样的设置，外加全局 `oma` 命令
bun install --global oh-my-agent
oma
```

在 Windows 上，安装器会隐藏 Antigravity、Hermes 和 Kimi，而且 hook 包装器是一个 bash 脚本。默认的 Aside 浏览器 MCP 通过 `bash` 安装，如果没有 bash，请取消勾选它。

</details>

设置会保留已保存的响应语言，或从系统检测语言。它会询问要接入哪些 agent 运行时、能力提供商、浏览器 MCP、模型预设和技能预设。**技能预设选 `All`，以覆盖每个工作流都会用到的技能引用**：领域预设会漏掉其中一些技能。提供商是否可用，以及任务验证，仍然是分开的检查。

想要某个领域的技能时，显式选择预设：

```bash
oma install --preset frontend --yes
```

这会选中 frontend 预设的九个技能。安装器仍会配置运行时、提供商和共享工作流文件，并保留先前安装的技能。交互式安装器里可以自定义选择。参见[预设取值](../web/docs/getting-started/installation.md#presets)和[工作流依赖](../web/docs/getting-started/installation.md#workflows-that-need-skills-outside-a-preset)。

<details>
<summary>安装器默认还会做的事</summary>

- 安装 **bun**（必需）。尝试安装 PDF、幻灯片和市场类技能所需的 **uv**，并将 **`oma-code`** 下载到 `~/.oma/tools/`，校验其 SHA-256。其中任何一个失败都会给出警告并继续。
- 在交互式设置中预先选中 **Aside** 浏览器 MCP，只有保持选中时才会通过 `curl -fsSL https://releases.aside.com/install.sh | bash` 安装。可以在浏览器 MCP 步骤中取消勾选，或之后用 `oma update mcp` 更换。
- 使用 **AgentMemory** 作为语义记忆，它会运行 `bun install -g @agentmemory/agentmemory`，并将其注册为登录服务（launchd、systemd 用户单元或 Windows 计划任务）。选择提供商 `none` 或设置 `OMA_NO_AGENTMEMORY=1` 即可跳过。
- 把技能链接到主目录下的 Hermes 文件夹之前会先询问。在 `$HOME` 中不带 `--global` 运行时会请求确认。
- 不经询问写入项目之外的一些文件：`~/.claude.json`（将项目标记为受信任的 Claude Code 工作区）、`~/.cursor/cli-config.json`（关闭 Cursor 的提交署名）、`~/.grok/config.toml`（遥测）和 `~/.gemini/antigravity-cli/`（HUD），每个文件只在你选择了对应供应商时写入。
- 在供应商设置中写入**遥测退出选项**（Claude 使用 `DISABLE_TELEMETRY=1`，这也会关闭 Claude Code Remote Control；Gemini、Qwen、Codex 和 Grok 关闭使用统计）。设置 `telemetry: true` 可保留供应商默认值。
- 在设置缺失时写入 `memory.enableManagedAutoMemory: false`，从而关闭 **Qwen Code 的自动记忆保存**。已经显式设为 `true` 或 `false` 的偏好，以及其他记忆设置，都会保留。
- 向 `.claude/settings.json` 添加尚未设置的 Claude Code 设置，包括 `skipDangerousModePermissionPrompt: true`、`effortLevel: high`、`cleanupPeriodDays: 180`，以及关闭 auto memory、adaptive thinking、错误报告和内置 git 指令的 env 标志。你已经设置的值会保留。
- 允许 Claude Code **不经询问**运行 `git add`、`ls`、`oma` 和 `oma-code` 的工具（`.claude/settings.json` 中的 `permissions.allow`），Qwen Code 则是 `ls` 和 `oma`（`.qwen/settings.json`）。想重新被询问，就把同一条目也写进 `permissions.ask`；只删除的条目会在下次 `oma update` 时恢复。
- 添加**共同作者 trailer**：Claude Code 的提交署名变为 `Co-Authored-By: First Fluke <our.first.fluke@gmail.com>`，PR 会附上一行 "Generated with oh-my-agent"。设置 `scm.co_author.enabled: false` 可关闭。
- 在 `.githooks/` 中安装 **commit-msg 守卫**，拒绝不在列表中的 `Co-authored-by` 地址。只有项目的首次安装才会设置 `git config --local core.hooksPath .githooks`，并且仅在没有其他方式管理钩子时设置。设置 `scm.co_author.enforce_hook: false` 可退出。
- `oma update` 会在后台更新 `oma` CLI（用 `auto_update_cli: false` 或 `OMA_SKIP_VERSION_CHECK=1` 停止），并下载与之对应的 `oma-code`。如果 CLI 比项目的资源旧，`oma update` 会先更新 CLI 并停止，请再运行一次；若无法更新，则不做任何更改并退出（`--allow-downgrade` 可覆盖）。
- 当项目资源比 `oma` CLI 更新时，`oma hook` 每个会话告知智能体一次：在更新 CLI 之前钩子可能被跳过；除非设置 `auto_update_cli: false`，它会在后台只更新 CLI（最多每六小时一次，结果保存在 `.agents/state/cli-self-update.json`）。钩子从不运行 `oma update`。`OMA_SKIP_VERSION_CHECK=1` 可关闭此检查。
- 非交互式运行（`-y`、`OMA_YES=1`、`CI=true`）使用 `All` 技能预设，除非 `--preset` 另选了一个，外加 `model_preset: auto`，并以 Python 作为后端语言。除非 `mcp.devtools_browsers` 已列出某个浏览器，否则不会选择任何浏览器 MCP（也会跳过 Aside 安装脚本）。

</details>

<details>
<summary>技能预设</summary>

| 预设 | 技能 |
|--------|--------|
| **All** | **全部技能**（推荐） |
| Fullstack | architecture, backend, brainstorm, db, debug, design, dev-workflow, frontend, mobile, orchestration, pm, qa, scm, tf-infra |
| Fullstack Web | Fullstack 去掉 mobile 和 tf-infra |
| Fullstack Mobile | Fullstack 去掉 frontend 和 tf-infra |
| Frontend | architecture, brainstorm, debug, design, frontend, orchestration, pm, qa, scm |
| Backend | architecture, backend, brainstorm, db, debug, dev-workflow, orchestration, pm, qa, scm |
| Mobile | architecture, brainstorm, debug, mobile, orchestration, pm, qa, scm |
| DevOps | architecture, brainstorm, debug, dev-workflow, observability, orchestration, pm, qa, scm, tf-infra |
| Research | academic-writing, hwp, market, pdf, scholar, scm, search, translation |
| Content | academic-writing, design, image, scm, translation, voice |
| Custom | 逐个挑选技能 |

在这些具名预设中，只有 `All` 包含 docs、security、refactor、explanation、recap、video、slide 和 skill-creation（也可以在 `Custom` 中单独挑选）。Research 和 Content 缺少 `/plan`、`/review`、`/debug`、`/architecture` 和 `/brainstorm` 所依赖的技能。参见[需要预设之外技能的工作流](../web/docs/getting-started/installation.md#workflows-that-need-skills-outside-a-preset)。

</details>

<a id="your-first-5-minutes"></a>
## 最初 5 分钟

1. **选择设置。** 对于下面的任务，用 `bunx skills use first-fluke/oh-my-agent@oma-scm` 加载 `oma-scm`，或使用上面的运行时安装命令。[选择设置](../web/docs/getting-started/choose-setup.md)说明了这两条路径。
2. **运行时安装时，检查安装：**

   ```bash
   oma doctor
   ```

   报告会显示 CLI 和技能文件状态。技能计数反映实际存在的文件，包括保留下来的技能；它们可以和当前预设的选择不同。如果找不到 `oma`，请打开一个新终端，或运行 `bun install --global oh-my-agent`。
3. **打开一个已有的 Git 仓库，运行一项只读任务。** 每个具名预设都包含 `oma-scm`；使用 Custom 选择时也要包含它。

   ```text
   Use oma-scm to inspect this repository's current branch and working tree. Do not edit, stage, commit, or contact remotes. Report staged, unstaged, and untracked changes, with the Git commands and exit statuses actually observed.
   ```

4. **检查结果。** 报告的分支和变更应与 Git 输出一致。加载指令或完成安装并不能证明这项任务已经运行。

对于更大的工作，选择一个所引用技能已经安装的工作流。`/oma-mode` 接收用平常话描述的目标，并替你选好工作流；[团队如何协作](#how-the-team-works-together)比较了各个团队工作流。

<a id="meet-the-team"></a>
## 认识团队

团队由你自己的 agent 带领。在 `/work` 和 `/ultrawork` 中，它会把每项工作交给合适的专家，专家作为独立的 subagent 运行。`/plan`、`/architecture` 和 `/docs` 在你当前的会话中带着对应角色的技能运行；`/review` 和 `/debug` 遇到大范围任务时会请来各自的专家。当某个角色配置在其他供应商的 CLI 上时，`oma agent spawn` 会在那里运行它。在 [Orca](https://github.com/stablyai/orca) 中，每位专家改为作为 Orca worker 运行，使用该角色所配置的供应商。

| 你的专家 | 携带的技能 | 调用方式 | 留下的产出 |
|---|---|---|---|
| **产品经理**（`pm-planner`） | oma-pm | `/plan` | 对于 Medium 和 Complex 级别的工作，留下一份计划 JSON，并在 `docs/plans/work/` 中留下一份跟踪文件（Simple 请求会直接得到建议） |
| **架构师**（`architecture-reviewer`） | oma-architecture | `/architecture` | `.agents/results/architecture/` 中的一份 ADR 或建议 |
| **后端、前端、移动端、数据库和基础设施工程师** | oma-backend, oma-frontend + oma-design, oma-mobile, oma-db, oma-tf-infra | `/work`、`/ultrawork` | 代码、测试，以及每个任务一份 `result-<agent>` 文件 |
| **QA 审查者**（`qa-reviewer`） | oma-qa | `/review` | 按 CRITICAL 到 LOW 排序的发现，每条都带 file:line 和修复代码 |
| **调试者**（`debug-investigator`） | oma-debug | `/debug` | 最小修复、一个回归测试，以及 `.agents/results/bugs/` 中的一份 bug 报告 |

<details>
<summary>其余角色，以及没有对应角色的技能</summary>

| 你的专家 | 携带的技能 | 调用方式 | 留下的产出 |
|---|---|---|---|
| **重构者**（`refactor-engineer`） | oma-refactor | `/ultrawork` 的 REFINE 阶段 | 保持行为不变的小步改动，以及每个任务一份 `result-<agent>` 文件 |
| **文档管理员**（`docs-curator`） | oma-docs | `/docs`，或“verify docs” | `docs/generated/doc-refs.json`，以及你批准的文档补丁 |
| **研究员**（`research-explorer`） | oma-search, oma-market, oma-scholar | 一个研究请求 | 注明出处的引用来源；`.agents/results/market/` 中的市场简报 |
| **工程师**（`engineer`） | 变更所需的技能 | `/oma-mode`, `/work` | 跨多个技能的单项变更（如 API 及其界面），以及 `result-<agent>` 文件 |
| **裁判**（`judge`） | — | `/oma-mode` | 每条完成标准的判定，写入 `.agents/results/` |

基础设施工程师（`tf-infra-engineer`）被要求在任何破坏性或生产环境的 `apply` 或 `destroy` 之前先征求你的同意。其余技能（brainstorm、security、scm、dev-workflow、observability、explanation、recap、translation、orchestration、skill-creation，以及内容与媒体类技能）没有专属角色。你的 agent 会自行加载它们，其中大多数还会由技能注入器根据你的 prompt 推荐合适的那个。

</details>

<a id="how-the-team-works-together"></a>
## 团队如何协作

```text
 THINK   /brainstorm ......................... docs/decisions/<NNN>-<feature>.md
 PLAN    /plan · /architecture ............... plan JSON, API contracts, ADR
 DESIGN  /design ............................. DESIGN.md + tokens
 BUILD   /work · /ultrawork .................. code + result-<agent> files, engineers in parallel
 CHECK   /review · /security · /debug ........ findings, security evidence, regression test
 SHIP    /scm · /docs ........................ Conventional Commits, doc fixes
```

每一步都把一个文件交给下一步。`/brainstorm` 保存一份设计供 `/plan` 读取，`/plan` 写出一份计划，其中每个任务都有负责的 agent、依赖、验收标准和检查命令。`/work` 加载已有的 `plan-*.json`（没有就由 PM 创建），按层级并行启动工程师，验证各项任务，并运行 QA 审查与修复循环。`/ultrawork` 增加五个带关卡的阶段，并按变更的需要进行隔离的审查。不需要的阶段可以跳过；每个阶段也都能单独使用。

**该由哪个工作流来调度团队？**

| 你想要 | 运行 | 结果如何 |
|---|---|---|
| 说出目标，交给 oma 推进 | `/oma-mode` | 选定路由，不问该用哪个就直接运行，并持续到拥有全新上下文的 judge 通过每条完成标准；当标准受阻或满 5 轮后停止，并给出部分完成报告 |
| 只要一份计划 | `/plan` | 跨领域工作得到一份计划文件，小型工作得到一条直接建议 |
| 跨多个领域的功能，或执行已有的 `/plan` 文件 | `/work` | 加载已有的 `plan-*.json` 或由 PM 创建，按层级并行启动工程师，验证每项任务的检查（最多 3 次尝试），并运行 QA 审查与修复循环（CRITICAL 和 HIGH 发现，最多 2 轮审查） |
| 同样的构建，并加入隔离的审查 | `/ultrawork` | 五个带门禁的阶段（PLAN、IMPL、VERIFY、REFINE、SHIP），最多 10 次审查，只做变更需要的审查；每次审查都在全新的审查者会话中进行 |
| 定时运行的团队 | `oma schedule create qa-reviewer "review open PRs" --every 2h` | 每次运行在 `~/.oma/schedule/runs/<id>/` 中留下一份 Markdown 日志 |

斜杠命令会启动工作流：大多数运行时使用 `/work`，Kimi Code 和 Pi 使用 `/skill:work`。OpenCode 使用 `@work`，ZCode 使用 `$work`；在 Codex 中，请在消息里写出工作流的名称（[详情](./SUPPORTED_AGENTS.md#skills-and-workflows)）。普通请求不会启动工作流，但在支持 prompt hook 的运行时上，它仍会得到一条技能提示：多语言关键词库会匹配 prompt，并为你的 agent 指出匹配的技能（“run a security audit”会带入 `oma-qa`）。这条提示只是建议，代码块中的关键词会被忽略。

`/oma-mode`、`/work` 和 `/ultrawork` 在你按名称调用时（斜杠命令或纯文本，如“ultrawork: add rate limiting”）是**持久型**的。此后 agent 每次想提前停下，都会被送回去继续工作（你每发一条消息后最多 5 次），直到你说 **“workflow done”** 或者直接说“停止”。只有这些工作流能由一句普通的话启动，而且必须点名。

**尚未测量。** oma 的结果是否优于纯 Claude Code，目前还不清楚。[用一个 prompt 做的试跑](../benchmarks/README.md)只说明它如何工作、花费多少：用 oma 构建四次，每次 $4.04 到 $8.19；用纯 Claude Code 构建一次，$2.37。构建次数这么少，无法给工具排名。

<details>
<summary>全部工作流</summary>

| 命令 | 作用 |
|---------|--------------|
| `/architecture` | 权衡设计取舍，给出建议、评审或 ADR |
| `/brainstorm` | 探索想法与约束，在规划前产出一份经过确认的设计 |
| `/convert` | 把 PDF/HWP/Office 转成 Markdown，或用 ffmpeg 转码图像、视频和音频 |
| `/debug` | 复现 bug、修复根因、编写回归测试，并扫描类似模式 |
| `/deepinit` | 为现有代码库编写所需的 AGENTS.md（其他文档按需生成） |
| `/design` | 界定设计任务的范围，并通过 oma-design 交付发现、DESIGN.md 或设计 token |
| `/docs` | 找出失效的文档引用，并为 diff 涉及的文档提出补丁 |
| `/explain` | 把 diff、PR、分支或主题做成自包含的交互式 HTML 讲解文档 |
| `/oma-mode` | 接收目标、选定路由并运行，持续到目标达成或触及上限（持久型） |
| `/plan` | 把功能拆成按优先级排序、带 API 契约的任务 |
| `/recap` | 总结你某一天或某段时间的 AI 对话历史 |
| `/review` | 审查安全（OWASP Top 10）、性能、无障碍（WCAG 2.2 AA）和代码质量 |
| `/schedule` | 注册一个按固定周期运行的 agent 任务 |
| `/scm` | 处理分支、合并、冲突、worktree 和 Conventional Commits |
| `/security` | 扫描源码、agent 技能和 MCP 组件，验证发现，并设置 CI 门禁 |
| `/stack-set` | 检测你的技术栈，为领域技能生成针对该技术栈的参考资料 |
| `/ultrawork` | 五个阶段（PLAN、IMPL、VERIFY、REFINE、SHIP），每次审查都在全新的审查者会话中进行（持久型） |
| `/video` | 通过密钥可选的流水线，把一份 brief 做成完整的 MP4 |
| `/work` | 标准的多 agent 团队工作流：加载或创建计划，并行运行专家，验证任务并运行 QA 审查（持久型） |

测试使用一份带标注、包含 212 条英文和韩文提示的语料评估检测器，误检超过 10% 或漏检超过 20% 时 CI 就会失败。最近一次实测：**漏检 0%，误检 0%**。完整参考：[工作流](https://first-fluke.github.io/oh-my-agent/docs/core-concepts/workflows/)。

</details>

<a id="everything-in-the-box"></a>
## 全部功能一览

<details>
<summary><strong>规划与设计</strong>：<code>/brainstorm</code>、<code>/plan</code>、<code>/architecture</code>、<code>/design</code></summary>

| 命令 | 作用 | 写入 |
|---|---|---|
| `/brainstorm` | 每次只问一个澄清问题，提出 2-3 种做法各不相同的方案，然后交给 `/plan`。不写代码 | `docs/decisions/<NNN>-<feature>.md` |
| `/plan` | 把工作规模评估为 Simple、Medium 或 Complex；对于 Medium 和 Complex 的工作，拆成任务，每个任务都有 agent、依赖、验收标准和检查命令，并在工作跨越边界时定义 API 契约 | `.agents/results/plan-<sid>.json`、`docs/plans/work/<NNN>-<name>.md`，需要时在 `.agents/results/api-contracts/` 中写入契约 |
| `/architecture` | 先阅读以往的决策，至少比较 2 个选项，并把被取代的 ADR 标记为 superseded | `.agents/results/architecture/` 中的一份 ADR 或建议 |
| `/design` | 确定范围和上下文，为任务选择设计指引，然后交付审查发现、`DESIGN.md`，或映射到项目现有 token 体系的 token | 发现、`DESIGN.md`、设计 token |

</details>

<details>
<summary><strong>构建</strong>：领域技能，外加用 <code>/stack-set</code> 让它们适配你的技术栈</summary>

| 技能 | 构建内容 |
|---|---|
| oma-frontend | 遵循你的 token、i18n 和无障碍规则的 React/Next.js 或 Angular UI |
| oma-backend | API、认证和数据访问，按 router → service → repository 分层 |
| oma-mobile | Flutter、React Native 或 Swift 应用 |
| oma-db | schema、迁移、查询调优、vector/RAG 检索方案 |
| oma-tf-infra | 适用于任何云的 Terraform，并指出漂移、破坏性变更和成本风险 |
| oma-dev-workflow | mise 任务、lint/format/typecheck、commitlint、git hook、CI/CD 和发布 |
| oma-observability | OpenTelemetry、SLO、告警和事故取证 |

`/stack-set` 读取你的 manifest 文件，为 backend、frontend 和 mobile 技能写入针对该技术栈的参考资料。在 monorepo 中，前端、后端和移动端工程师会在第一个存在的常用文件夹中启动，例如 `apps/web` 或 `apps/api`；其他文件夹请用 `-w` 指定。

</details>

<details>
<summary><strong>审查、修复与交付</strong>：<code>/review</code>、<code>/security</code>、<code>/debug</code>、refactor、<code>/scm</code></summary>

| 命令或技能 | 作用 | 写入 |
|---|---|---|
| `/review` | 先做依赖审计，然后检查 OWASP Top 10、性能、WCAG 2.2 AA 和代码质量。每条发现都带 file:line 和修复代码 | 报告输出在聊天中，并保存到 `.agents/results/result-review-<session>.md` |
| `/security` | 扫描你的源码、agent 技能和 MCP 服务器（Cisco Skill and MCP Scanner；按要求使用 Deepsec 或 Cloudflare `security-audit`），并验证发现。渗透测试仅在明确请求时运行，且只针对由你提供并已审查的运行时平台。工作流要求把未能运行的引擎报告为失败，而不是“干净” | `.agents/results/security/<run-id>/` |
| `/debug` | 复现故障，用最小改动修复根因，添加回归测试，并在其他地方扫描同样的模式 | 修复和测试，以及 `.agents/results/bugs/` 中的一份 bug 报告 |
| oma-refactor | 改变结构而不改变行为：先写特征测试（characterization test），再分小步只做重构 | `.agents/results/refactor/` |
| `/scm` | 按逻辑变更拆分的 Conventional Commits；分支、合并、rebase 和 worktree | 提交和分支 |

</details>

<details>
<summary><strong>文档与知识</strong>：<code>/deepinit</code>、<code>/docs</code>、<code>/explain</code>、<code>/recap</code>、translation</summary>

| 命令或技能 | 作用 | 写入 |
|---|---|---|
| `/deepinit` | 记下代码里读不出的内容，让 agent 在现有仓库里正确工作 | `AGENTS.md` |
| `/docs` | 找出失效引用，修补 diff 涉及的文档（只应用你批准的补丁），并找出过时的翻译 | `docs/generated/doc-refs.json`、修补后的文档 |
| `/explain` | 把 PR、分支或暂存的改动做成带 5 道题测验的 HTML 讲解文档，或把一个主题做成单页可视化讲解 | `.agents/results/explain/<date>-<slug>.html` |
| `/recap` | 总结你在各个工具中某一天或某段时间的 AI 对话 | `.agents/results/recap/<date>.md` |
| oma-translation | 读起来地道的翻译；占位符、代码和 locale key 保持不变 | 译文 |

</details>

<details>
<summary><strong>研究</strong>：搜索、市场、论文、学术写作</summary>

| 技能 | 作用 | 写入 |
|---|---|---|
| oma-search | 文档、网页和代码搜索，并注明哪些内容实际读过、哪些只看了摘录 | 带引用的结果 |
| oma-market | 从社区信号中挖掘痛点、趋势和竞争对手，并用 SWOT、波特五力和 PESTEL 框架梳理 | `.agents/results/market/<topic>-<date>.md` |
| oma-scholar | 检索论文时读取精简的论断文件（Knows 格式，约 700 token），而不是完整 PDF（约 10K token） | `<paper>.knows.yaml` |
| oma-academic-writing | 对照评分标准起草和审校学术文章 | 你的文件 |

</details>

<details>
<summary><strong>内容与媒体</strong>：<code>/video</code>、<code>/convert</code>、幻灯片、图像、语音</summary>

| 命令或技能 | 产出 | 写入 |
|---|---|---|
| `/video` | 把短视频、讲解视频或演示做成完整的 MP4；需要密钥的提供商都有免密钥的后备方案 | `.agents/results/videos/<run>/`，附带 manifest |
| oma-slide | 1920×1080 的 HTML 演示文稿，可导出为 PDF、PNG 或 PPTX | `.agents/results/slides/<session>/` |
| oma-image | 通过你已登录的供应商 CLI 生成图像，需要时可并排比较 | `.agents/results/images/<run>/` |
| oma-voice | 通过 Voicebox 应用在本地进行文本转语音和转写 | `.agents/results/voice/<run>/` |
| `/convert` | PDF、HWP 或 Office 转 Markdown；通过 ffmpeg 转换图像、视频和音频 | 与输入文件放在一起 |

这些流水线在缺少来源或供应商密钥时会如实报告，而不是悄悄返回一份缩水的结果。

</details>

<details>
<summary><strong>无需吩咐就会运行的 hook</strong></summary>

| Hook | 作用 | 关闭方式 / 限制 |
|---|---|---|
| 关键词启动 | 普通请求点名 `/oma-mode`、`/work` 或 `/ultrawork` 时启动它 | 会跳过提问、只是提到名称的句子、粘贴的文本和代码块 |
| 技能注入器 | 根据 prompt 为 agent 指出合适的技能 | 持久型工作流运行期间暂停 |
| Stop 门禁 | 把持久型工作流送回去继续工作，但在 Orca 中或其 subagent 仍在运行时除外；设置了 `oma goal set --gate test` 时，只有该脚本在 25 秒内以 0 退出才允许停止 | 说“workflow done”；在没有你的消息的情况下阻止 5 次后也会自动解除 |
| 重构守卫 | 停止时标出超过 500 行的已编辑文件，交给 `refactor-engineer` | 需手动开启：`refactor_guard.enabled` |
| 角色守卫 | 在 Claude Code 和 Codex 中，阻止只做审查或调研的角色编辑项目，并阻止任何角色编辑 `.agents/` | `role_guard.enabled: false`；无法发现通过 shell 进行的编辑 |
| 密钥守卫 | 阻止对 `*.env`、`*.pem`、`id_rsa*`、`*.tfstate` 等文件执行 `git add` | 在那一条命令前加上 `OMA_SCM_ALLOW_SECRETS=1` |
| 代码搜索守卫 | 阻止在项目中使用原生递归搜索，让 agent 改用 `oma-code`、Serena 或 Gortex。同时执行其他工作的命令仍会运行，并附带提示 | `providers.code_intelligence_guard: off` |
| 测试过滤器 | 只保留测试输出中的失败和摘要，从而少花 token | `OMA_TEST_FILTER=0` |
| 会话记忆 | 当你切换或恢复会话（或在压缩之后）时，重新注入当前会话的近期事件以及 AgentMemory 召回的内容 | 记忆提供商设为 `none` 或设置 `OMA_NO_AGENTMEMORY=1` 会关闭召回；本地事件快照仍会保留 |

`oma hook probe` 检查 oma 的 prompt hook 能否接受各运行时的 hook 输入（它不会启动运行时）。每个运行时接入了哪些 hook，见[运行时差异](#host-differences)。

</details>

<details>
<summary><strong>并行 agent 与会话</strong></summary>

- `oma agent spawn <role> "<task>" <sid>` 可在 Antigravity、Claude Code、Codex、Cursor、Grok、Kimi Code、Kiro、OpenCode、pi 或 Qwen Code 上运行角色，并支持 `--isolation worktree` 和 `--fallback-vendors`。这些调度目标属于安装器支持的集成。
- `oma run worktrees` 为计划中的每个任务建立独立的文件夹。`oma run merge` 会先询问你，再提交并合并已完成的任务，并在合并结果上运行计划的检查。
- 审查时加上 `--read-only`：agent 不会更改任何文件，它的回答会保存为报告。Claude Code、Codex、Grok 和 Qwen Code 的启动方式与 `oma agent review` 相同，Pi 启动时不带 `edit`、`write`、`bash` 和 `powershell`。其他 CLI 需要显式的 `read_only_flag`；缺失、为空或已知冲突的标志会阻止调度。自定义标志要在你的 CLI 或包装器中声明支持。Pi 的工具排除并不能限制任意扩展或 MCP 工具；OMA 不会额外加一层操作系统沙箱。
- `oma state list --all-projects` 和 `oma state get <sid>`：会话以及记录下的每一条事件。
- `oma stats get`（生产力指标）、`oma retro`（git 回顾）、`oma recap --window 7d`（你在各个 AI 工具中做了什么）。
- `oma visualize --affected <paths>`：哪些技能、工作流、agent 和检查依赖你改动的 `.agents/` 文件。

</details>

<details>
<summary><strong>代码智能、记忆与 MCP</strong></summary>

| 槽位 | 默认 | 备选 |
|---|---|---|
| 文档 | Context7 | — |
| 网络搜索 | 运行时原生搜索 | Brave Search |
| 代码智能 | `oma-code` | Serena、Gortex（实验性） |
| 语义记忆 | AgentMemory | Honcho（实验性）、none |
| 浏览器 MCP | Aside | Chrome DevTools、Firefox DevTools、ego lite |

`oma-code` 是 OMA 自己的程序，用来回答有关代码的问题。它可以搜索所有文件，并在 TypeScript、JavaScript、Python 和 Dart 中查找符号、定义、使用位置和错误。在支持的宿主中，agent 还会在每次编辑和每次 shell 命令后得知哪些错误是新出现的。每个问题启动所需的程序，回答后再将其结束，因此不会有任何进程常驻。能力提供商的选择独立于 agent 运行时；可用能力因提供商和宿主而异。

在 883 个关于 TypeScript、Python 和 Dart 代码的新问题上，`oma-code 0.3.1` 答对 874 题，Serena 答对 869 题，Gortex 在其支持的 853 题中答对 677 题。`oma-code` 在 TypeScript 和 JavaScript 上领先；Serena 在 Dart 上领先，且按智能体提问频率加权时领先。综合全部题型来看，两者的差距可能只是偶然。这些问题由我们自己编写。完整数据与其中不公平之处：[`crates/README.md`](../crates/README.md#benchmark) · [Capability Providers](./capability-providers.md#oma-code)。

agent 之间通过 `.agents/state/` 中的普通文件协调，不依赖任何外部服务。详情：[能力提供商](./capability-providers.md)。

</details>

<details>
<summary><strong>越用越好</strong></summary>

- `oma skill eval` 在留出任务上测量技能相对 baseline 的提升幅度（[skill-eval 指南](../web/docs/guide/skill-eval.md)）。
- `oma emit` 把 `.agents/` 源导出为 Agent Skills 包、Agent Plugins 包、Claude Code 插件市场或 `AGENTS.md`。

</details>

<details>
<summary><strong>配置与安全护栏</strong></summary>

- 由用户自己掌管的那份 `.agents/oma-config.yaml` 在更新后会保留（只有 `oma update --force` 会重置它）；还可以在它之上叠加私有的 `.local.yaml` overlay。`language` 设置响应语言。
- 项目规则（backend、commit、database、debug、design 等）在 Claude Code 和 Cursor 中作为原生规则加载，并在为 Codex、Qwen Code 和 Pi 写入的托管 `AGENTS.md` 区块中建立索引。
- 更新时会在 `.agents/backup/` 中保留配置和迁移备份；随附的技能和工作流会被原地替换，所以请把本地修改放在它们之外。`oma uninstall --dry-run` 会列出将被删除的内容。`first-fluke/oma-update-action@v1` 会在 CI 中运行 `oma update` 并开一个 PR。

</details>

<details>
<summary><strong>全部技能</strong></summary>

| 技能 | 作用 |
|---|---|
| **oma-academic-writing** | 起草、修订并审核学术文章 |
| **oma-architecture** | 权衡架构取舍、划定模块边界，并提供 ADR/ATAM/CBAM 分析 |
| **oma-backend** | 用 Python、Node.js 或 Rust 构建 API、认证与数据访问 |
| **oma-brainstorm** | 在动手构建之前，先和你一起探索想法 |
| **oma-db** | 设计 schema、迁移、索引与 vector store |
| **oma-debug** | 找到根因、修复 bug，并编写回归测试 |
| **oma-design** | 构建包含 token、无障碍与响应式布局的设计系统 |
| **oma-dev-workflow** | 自动化 CI/CD、发布与 monorepo 任务 |
| **oma-docs** | 检查文档中的失效引用，随代码变更同步文档，并标出翻译漂移 |
| **oma-explanation** | 把 diff、PR、分支或某个主题做成自包含的 HTML 讲解文档，代码变更还会附带测验 |
| **oma-frontend** | 用 React/Next.js 或 Angular 构建 UI |
| **oma-hwp** | 把 HWP、HWPX、HWPML、Word、Excel 和 PowerPoint 文件读成 Markdown |
| **oma-image** | 生成图像及基于参考图的变体，修改图像中的一处内容，也能并排比较多家 AI 供应商 |
| **oma-market** | 从社区信号研究你的市场，并用 SWOT、5F 和 PESTEL 框架梳理 |
| **oma-mobile** | 用 Flutter、React Native 或原生 Swift 构建移动应用 |
| **oma-observability** | 统一路由可观测性工作，覆盖指标、日志、追踪、SLO 与事故取证 |
| **oma-orchestration** | 通过 CLI 并行运行多个 agent |
| **oma-pdf** | 将 PDF 文件转换为 Markdown |
| **oma-pm** | 规划任务、拆解需求并定义 API 契约 |
| **oma-qa** | 从正确性、OWASP 安全、性能和无障碍角度审查变更 |
| **oma-recap** | 将你的会话历史整理成按主题划分的工作摘要 |
| **oma-refactor** | 借助热点定位、特征测试和只含重构的小步，在不改变行为的前提下重构代码 |
| **oma-scholar** | 检索学术文献，并生成涵盖论点、证据与同行评审的 Knows 论文 sidecar |
| **oma-scm** | 管理分支、合并、worktree 与 Conventional Commits |
| **oma-search** | 将每条查询路由到最合适的来源，并报告每条结果的出处以及是否实际读过 |
| **oma-security** | 扫描源代码、agent 技能和 MCP 组件并验证发现；渗透测试仅在用户提供并已审查的运行时平台上运行 |
| **oma-skill-creation** | 编写并审核新的 OMA 技能 |
| **oma-slide** | 生成 HTML 演示文稿，并导出为 PDF/PNG/PPTX |
| **oma-tf-infra** | 用 Terraform 部署多云基础设施 |
| **oma-translation** | 让译文读起来像母语者亲手所写 |
| **oma-unslop** | 检查并精简产品界面和落地页文案。 |
| **oma-video** | 通过可免密钥的 HyperFrames 流水线生成短视频、讲解视频和演示视频 |
| **oma-voice** | 在本地设备上生成配音并转写音频 |

</details>

<a id="works-with"></a>
## 兼容的运行时

安装目标：Claude Code、Codex CLI、Cursor、Antigravity、Qwen Code、Grok、Kiro、Kimi、OpenCode、Pi、GitHub Copilot、Hermes、CommandCode 和 ZCode。安装时跳过的运行时可以之后用 `oma link <vendor>` 接入。各运行时提供的 hook 不尽相同，完整矩阵见[支持的 Agent](./SUPPORTED_AGENTS.md)。

- **Orca IDE：** [OMA for Orca](../integrations/orca/README.md) 会添加一个侧边栏面板和命令面板操作（需要 Orca 1.4.197+ 并启用实验性插件）。
- **DeepSeek Harness：** [OMA for DeepSeek Harness](../integrations/dsh/README.md) 通过 Cordis 插件接入 OMA 检查。需要 `oma` 在你的 `PATH` 中。

<details>
<summary>运行时徽标（安装目标，外加 Amp 和 DeepSeek Harness）</summary>

原生 = oma 写入运行时自己的配置文件；适配器 = oma 还会额外添加 hook 或 agent shim。Amp 会自行读取 `.agents/skills/`，不是安装目标。

<table>
<colgroup>
<col span="6" style="width:16.67%" />
</colgroup>
<tr>
<td align="center">
<a href="https://claude.com/product/claude-code"><img src="https://github.com/anthropics.png?size=120" alt="Claude Code" width="48" height="48" /></a><br/>
<strong>Claude Code</strong><br/>
<sub>原生 + 适配器</sub>
</td>
<td align="center">
<a href="https://github.com/openai/codex"><img src="https://github.com/openai.png?size=120" alt="Codex CLI" width="48" height="48" /></a><br/>
<strong>Codex CLI</strong><br/>
<sub>原生 + 适配器</sub>
</td>
<td align="center">
<a href="https://antigravity.google"><img src="./assets/agents/antigravity.png" alt="Antigravity" width="48" height="48" /></a><br/>
<strong>Antigravity</strong><br/>
<sub>原生 SSOT</sub>
</td>
<td align="center">
<a href="https://cursor.com"><img src="https://github.com/cursor.png?size=120" alt="Cursor" width="48" height="48" /></a><br/>
<strong>Cursor</strong><br/>
<sub>原生 + 适配器</sub>
</td>
<td align="center">
<a href="https://github.com/QwenLM/qwen-code"><img src="https://github.com/QwenLM.png?size=120" alt="Qwen Code" width="48" height="48" /></a><br/>
<strong>Qwen Code</strong><br/>
<sub>原生调度</sub>
</td>
<td align="center">
<a href="https://github.com/deepseek-ai/deepseek-harness"><img src="https://github.com/deepseek-ai.png?size=120" alt="DeepSeek Harness" width="48" height="48" /></a><br/>
<strong>DeepSeek Harness</strong><br/>
<sub>Cordis plugin</sub>
</td>
</tr>
<tr>
<td align="center">
<a href="https://pi.dev/"><img src="./assets/agents/pi.svg" alt="Pi" width="48" height="48" /></a><br/>
<strong>Pi</strong><br/>
<sub>原生兼容</sub>
</td>
<td align="center">
<a href="https://github.com/anomalyco/opencode"><img src="./assets/agents/opencode.png" alt="OpenCode" width="48" height="48" /></a><br/>
<strong>OpenCode</strong><br/>
<sub>原生兼容</sub>
</td>
<td align="center">
<a href="https://ampcode.com"><img src="./assets/agents/amp.png" alt="Amp" width="48" height="48" /></a><br/>
<strong>Amp</strong><br/>
<sub>读取 .agents/skills</sub>
</td>
<td align="center">
<a href="https://github.com/features/copilot"><img src="https://github.com/github.png?size=120" alt="GitHub Copilot" width="48" height="48" /></a><br/>
<strong>GitHub Copilot</strong><br/>
<sub>原生 + 适配器</sub>
</td>
<td align="center">
<a href="https://grok.x.ai"><img src="./assets/agents/grok.png" alt="Grok Build" width="48" height="48" /></a><br/>
<strong>Grok Build</strong><br/>
<sub>原生 hook</sub>
</td>
<td align="center">
<a href="https://kiro.dev"><img src="./assets/agents/kiro.png" alt="Kiro CLI" width="48" height="48" /></a><br/>
<strong>Kiro CLI</strong><br/>
<sub>原生 hook + agent</sub>
</td>
</tr>
</table>

<p align="center"><sub><a href="./SUPPORTED_AGENTS.md">& 更多</a></sub></p>

</details>

<a id="host-differences"></a>
<details>
<summary>运行时差异：哪些运行时支持关键词检测和 Stop 门禁</summary>

| 运行时 | 关键词检测 | Stop 门禁 |
|---|---|---|
| Claude Code、Codex CLI、Qwen Code、Grok、Kimi | 支持 | 支持 |
| Cursor | 支持 | 支持（以后续消息的形式重新进入） |
| Antigravity | 支持 | 支持（通过 bun 运行处理器，而不是经由 `oma` 包装器） |
| OpenCode、Pi | 支持 | 尽力而为（Pi 需要带 `agent_settled` 的版本） |
| Kiro | 支持 | 不支持：Kiro 会忽略 Stop hook 的输出 |
| CommandCode | 无 prompt hook | 支持 |
| GitHub Copilot | 部分支持：Copilot 会丢弃提示 hook 的文本 | 支持 |
| Hermes、ZCode | 无 hook | 无 hook |

</details>

<a id="per-agent-models"></a>
<details>
<summary>按 agent 配置模型</summary>

`.agents/oma-config.yaml` 中的 `model_preset` 决定每个 agent 角色使用哪个模型。默认值 `auto` 会沿用当前运行时自身的 agent 和模型设置。

```yaml
language: en
model_preset: auto   # auto | free | antigravity | claude | codex | cursor | kiro | mixed | qwen

# Optional per-agent overrides; they win over the preset
agents:
  backend: { model: openai/gpt-6.1-terra, effort: high }
```

- `mixed` 让 architecture、QA、PM 和 docs 使用 Claude，实现类角色使用 Codex `gpt-6.1-terra`，因此需要同时具备 Claude Code 和 Codex CLI。
- `free` 通过 FreeLLMAPI 网关路由，需要 `FREELLM_API_KEY` 以及一个正在运行的服务器。
- `kiro` 不在安装器菜单中，需要在配置文件里设置。
- `oma doctor --profile` 会输出每个角色解析后的模型。
- 完整指南：[按 agent 配置模型](https://first-fluke.github.io/oh-my-agent/docs/guide/per-agent-models/)

</details>

<a id="faq"></a>
## 常见问题

<details>
<summary><strong>我需要所有技能吗？</strong></summary>

不需要。参见[技能预设](#install)；`All` 是稳妥的默认选择。

</details>

<details>
<summary><strong>怎么知道它在正常工作？</strong></summary>

`oma doctor` 会显示已安装的技能，并在 hook 找不到 `oma` 时发出警告。在持久型工作流运行期间，`oma state list` 会显示活跃会话，`oma state get <sid>` 会显示它的门禁事件。 当 CLI 比项目的资源旧时，它也会发出警告。

</details>

<details>
<summary><strong>会多花 token 吗？</strong></summary>

通常会。技能只在任务需要时加载，但多 agent 工作流和全新上下文审查会花得更多。在[用一个 prompt 做的试跑](../benchmarks/README.md)中，oma 每次构建的成本是纯 Claude Code 的 1.7 到 3.5 倍。

</details>

<details>
<summary><strong>Stop hook 一直在阻止停止，怎么退出？</strong></summary>

把“停止”、“取消”或“workflow done”单独作为一条消息发送（其他受支持的语言也可以），或者删除 `.agents/state/<workflow>-state-<sid>.json`。两者都不做的话，它会在没有你的消息的情况下阻止 5 次后自行解除，并把该工作流记录为失败。

</details>

<details>
<summary><strong>如何更新或卸载？</strong></summary>

`oma update` 会刷新技能、工作流和 hook，并保留你的配置（`--with-new-skills` 会加入该版本新增的技能；`oma update mcp` 可重新选择浏览器 MCP）。`oma uninstall --dry-run` 会列出将被删除的内容；`oma uninstall` 执行删除，并保留 `oma-config.yaml`、`mcp.json` 和你自己编写的技能。更多解决办法：[故障排查](https://first-fluke.github.io/oh-my-agent/docs/guide/troubleshooting/)。

</details>

<details>
<summary><strong>oh-my-agent 把哪些事交给模型？</strong></summary>

规划和下一步的选择仍由你的 agent 所用的模型负责；oma 没有固定的工作流图。oma 在模型之外强制执行的有：工具护栏（密钥守卫和搜索守卫）、预算、重试与停止上限、事件日志，以及在你设置了门禁时，一个要等你自己的检查通过才放行的停止。

</details>

## 了解更多

- **[文档站点](https://first-fluke.github.io/oh-my-agent/)**：指南、教程和 CLI 参考。建议从[快速开始](https://first-fluke.github.io/oh-my-agent/docs/getting-started/quick-start/)和[安装](https://first-fluke.github.io/oh-my-agent/docs/getting-started/installation/)看起。
- **[为什么选 oh-my-agent](https://first-fluke.github.io/oh-my-agent/docs/getting-started/why-oh-my-agent/)**：什么时候该选它，以及其中的取舍
- **[基准测试报告](../benchmarks/README.md)**：用同一个 prompt 试跑 oma、纯 Claude Code、superpowers、ECC 和 oh-my-claudecode 的结果，含方法、分数、截图与注意事项
- **[支持的 Agent](./SUPPORTED_AGENTS.md)**：各运行时的支持矩阵
- **[详细文档](./AGENTS_SPEC.md)**：技术规格和架构
- **[能力提供商](./capability-providers.md)**：`oma-code`、Serena，以及实验性 Gortex 与 Honcho 的配置、路由和限制

> 在 GitHub 上为项目加星：
>
> ```bash
> gh api --method PUT /user/starred/first-fluke/oh-my-agent
> ```
>
> 入门模板：[fullstack-starter](https://github.com/first-fluke/fullstack-starter)

## Star History

[![Star History Chart](https://star-history.dera.page/svg?repos=first-fluke/oh-my-agent&type=date&legend=bottom-right)](https://star-history.dera.page/#first-fluke/oh-my-agent&type=date&legend=bottom-right)

## 参考文献

<details>
<summary>本项目借鉴的研究（6 篇论文）</summary>

- Li, X., Liu, Y., Chen, W., You, B., Di, Z., He, Y., Zheng, S., Choe, K. W., Sun, J., Wang, S., Tao, C., Li, B., Zhao, X., Geng, H., Wu, X., Zhou, J., Chen, X., Xing, H., Li, Y., … Song, D. (2026). *SkillsBench: Benchmarking how well agent skills work across diverse tasks* (Version 4) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2602.12670
- Yu, G., & Wang, X. (2026). *Knows: Agent-native structured research representations* (Version 1) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2604.17309
- Liang, Q., Wang, H., Liang, Z., & Liu, Y. (2026). *From skill text to skill structure: The scheduling-structural-logical representation for agent skills* (Version 4) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2604.24026
- Chen, C., Yu, Q., Gu, Y., Huang, Z., Li, H., Liu, H., Liu, S., Liu, J., Peng, D., Wang, J., Yan, Z., Meng, F., Qin, E., Che, C., & Hu, M. (2026). *The scaling laws of skills in LLM agent systems* (Version 1) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2605.16508
- Huang, Z., Xu, J., Yang, Y., Gong, Z., Yang, Q., Tian, M., Wang, X., Lv, C., Gao, X., Dai, Q., Liu, B., Qiu, K., Yang, X., Chen, D., Zheng, X., & Luo, C. (2026). *From raw experience to skill consumption: A systematic study of model-generated agent skills* [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2605.23899
- Hong, D. B., Imani, A., & Ahmed, I. (2026). *From anatomy to smells: An empirical study of SKILL.md in agent skills* (Version 2) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2607.01456

</details>

## 许可证

MIT + NO CLAUDE License (MITNC-1.0). See [LICENSE](LICENSE).
Versions and contributions before 2026-12-20 were released under the MIT License; this is historical context only and is not a license for the current code.
