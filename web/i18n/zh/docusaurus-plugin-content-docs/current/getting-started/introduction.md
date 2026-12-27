---
title: 简介
description: 全面介绍 oh-my-agent。这个多智能体编排框架把 AI 编程助手变成专业工程团队，提供技能包、子智能体定义、渐进式技能加载和跨 IDE 可移植性。
---

# 简介

oh-my-agent 是面向 AI IDE 和 CLI 工具的多智能体编排框架。它不把所有工作都交给同一个 AI 助手，而是把工作路由到技能包和规范调度角色。已纳入版本控制的子智能体定义文件（每个角色一个）提供可复用的实现、审查、规划、调试、文档、研究和基础设施角色。`research-explorer.md` 映射到规范的 `explore` 角色。

只有在主动调用机械检查，或选择包含这些检查的工作流时，OMA 才会运行它们。`oma verify agent <agent-type>` 会运行选定智能体类型的检查；`/oma-mode` 会加入围绕完成标准的 [judge](./glossary.md#judge) 循环；启用的供应商 Stop 钩子（即[停止关卡](./glossary.md#stop-gate)）可以在配置的检查运行期间保持工作流打开。仅加载技能并不代表已通过验收，普通提示也不会自动运行每个工作流关卡。请依据工作流的验收标准和生成的文件判断任务是否完成。

整个系统位于项目内可移植的 `.agents/` 目录中。你可以在 Claude Code、Codex CLI、Antigravity CLI 或 IDE、Cursor、OpenCode 以及其他受支持工具之间切换，智能体配置会随代码一起迁移。

从[选择设置](./choose-setup.md)开始：在当前智能体里为一项任务加载一个技能，选择带钩子和工作流的运行时技能预设，或安装 Claude Code 插件。临时加载技能会提供说明和支持文件；CLI、项目规则和外部服务依赖仍然是明确的。运行时安装会创建 [SSOT](./glossary.md#ssot)和供应商集成。

第一次任务及其实际检查见[快速开始](./quick-start.md)。`oma doctor` 检查运行时安装；[重要默认值](./important-defaults.md)说明其中的提供商和配置。需要协调且所引用的技能已经安装时，再转到 `/work`。

---

## 多智能体范式 {#the-multi-agent-paradigm}

传统 AI 编程助手经常在一个提示上下文中同时处理前端、后端、数据库、安全和基础设施。这会造成：

- **上下文稀释**：加载所有领域的知识会浪费上下文窗口
- **职责不清**：跨领域任务没有为各部分划定明确边界
- **手动协调**：涉及多个领域的复杂功能需要由宿主或用户决定交接方式

OMA 把领域分配给技能，并把任务工作路由给智能体：

1. **每个技能都有主要领域。** 前端技能熟悉 React/Next.js、shadcn/ui、TailwindCSS v4 和 FSD-lite 架构。后端技能熟悉 Repository-Service-Router 模式、参数化查询和 JWT 身份验证。领域在边界处可能重叠，因此应根据任务验收标准判断何时需要第二个技能或协调工作流。

2. **智能体可以并行运行。** 后端智能体构建 API 时，前端智能体可以在自己的工作区中工作。编排器通过持久的、按运行划分的文件和回执进行协调。

3. **质量指导内置其中。** 技能包含领域检查清单、错误处理手册和[章程（charter）](./glossary.md#charter)规则。章程预检会在编写代码前缩小范围；只有选定的工作流包含 QA 审查，或你明确要求时，才会运行 QA 审查。

---

## 当前目录：技能、定义、工作流 {#the-current-catalog-skills-definitions-workflows}

该目录将三个容易混淆的概念分开：

- [**技能**](./glossary.md#skill)是 `.agents/skills/*/SKILL.md` 下的领域知识包。它们根据自然语言意图路由，并逐步加载资源。
- [**智能体定义**](./glossary.md#agent-definition)是 `.agents/agents/` 下的文件。它们提供供应商原生的子智能体角色，并引用一个或多个技能。
- [**工作流**](./glossary.md#workflow)是 `.agents/skills/<name>/SKILL.md`（`metadata.oma-kind: workflow`）下的流程定义。`oma-mode`、`work` 和 `ultrawork` 是[持久化工作流](./glossary.md#persistent-workflow)，其余工作流只生成报告，不会保持持久化模式。

以下各节保留详细的技能目录。名称或描述发生变化时，以实时 `SKILL.md` 前置元数据为准。

已纳入版本控制的定义文件覆盖各运行时角色，每个角色一个文件：`research-explorer.md` 映射到 `explore`，其余定义文件映射到[智能体](../core-concepts/agents.md)中列出的角色。

### 构思、架构与规划 {#ideation-architecture-and-planning}

| 智能体 | 角色 | 主要能力 |
|-------|------|---------|
| **oma-brainstorm** | 设计优先的构思 | 探索用户意图，提出 2 至 3 种方案并分析取舍，在编写代码前生成设计文档。`/brainstorm` 工作流包含 7 个步骤：上下文、问题、方案、设计、盲审、文档（`docs/decisions/`）、过渡到 `/plan`。 |
| **oma-architecture** | 系统架构专家 | 模块、服务和职责边界，取舍分析，利益相关者综合。方法包括诊断路由、双方案设计比较、ATAM 风格的风险分析、CBAM 风格的优先级排序和 ADR 风格的决策记录。默认关注成本。 |
| **oma-pm** | 产品经理 | 按优先级和依赖关系分解需求。定义 API 契约。输出 `.agents/results/plan-{sessionId}.json`，作为交给编排器的交接物；任务板由编排器创建并负责。支持 ISO 21500 概念、ISO 31000 风险框架和 ISO 38500 治理。 |

### 实现 {#implementation}

| 智能体 | 角色 | 技术栈与资源 |
|-------|------|----------------------|
| **oma-frontend** | UI/UX 专家 | React、Next.js、TypeScript、TailwindCSS v4、shadcn/ui、FSD-lite 架构。库：luxon（日期）、ahooks 或 @mantine/hooks（钩子）、es-toolkit（工具）、Jotai/Zustand（客户端状态）、通过 orval 生成的钩子使用 TanStack Query（服务端状态）、@tanstack/react-form + Zod（表单）、better-auth（身份验证）、nuqs（URL 状态）。资源：`execution-protocol.md`、`tech-stack.md`、`tailwind-rules.md`、`snippets.md`、`angular-rules.md`、`error-playbook.md`、`checklist.md`。 |
| **oma-backend** | API 与服务器专家 | Clean Architecture（Router-Service-Repository-Models）。与框架无关；根据项目清单识别 Python/Node.js/Rust/Go/Java/Elixir/Ruby/.NET。身份验证使用 JWT + Argon2id。随附预设：Python（Litestar，通过 Advanced Alchemy 使用 SQLAlchemy 2（异步）、msgspec 模型、内置 JWT 身份验证）、Node.js（NestJS + Prisma，用 Vitest 测试）和 Rust（Axum + SQLx）；用早期 FastAPI 预设安装的项目继续使用 FastAPI。资源：`execution-protocol.md`、`orm-reference.md`、`checklist.md`、`error-playbook.md`，以及技术栈参考资料（存在 `stack/` 时使用它，否则使用匹配的 `variants/<language>/`）。支持 `/stack-set` 生成特定语言的 `stack/` 参考资料。 |
| **oma-mobile** | 跨平台移动端 | Flutter、Dart、Riverpod/Bloc 状态管理、带拦截器的 Dio API 调用、GoRouter 导航。整洁架构：domain-data-presentation。Android 使用 Material Design 3，iOS 使用 HIG。目标 60fps。也支持 React Native、原生 Swift iOS（iOS 17+ 上的 SwiftUI + `@Observable`、Apple `swift-openapi-generator` API 客户端、`App/Core/Features/Shared` 项目布局）和原生 Kotlin Android（Jetpack Compose、Hilt、基于 Ktor 生成的 `*Api` 客户端）。资源：`execution-protocol.md`、`tech-stack.md`、`checklist.md`、`error-playbook.md`；各平台的 `stack.yaml`、`tech-stack.md` 和 `snippets.md`（屏幕、状态、数据层和 API 模式）位于 `variants/<platform>/`。`/stack-set` 已生成 `stack/` 时技能读取它，否则读取匹配的变体。 |
| **oma-db** | 数据库架构 | SQL、NoSQL 和向量数据库建模。模式设计（默认 3NF）、规范化、索引、事务、容量规划和备份策略。支持考虑 ISO 27001/27002/22301 的设计。资源：`execution-protocol.md`、`document-templates.md`、`anti-patterns.md`、`vector-db.md`、`migration-playbook.md`、`query-tuning.md`、`iso-controls.md`、`checklist.md`、`error-playbook.md`、`examples.md`。 |

### 设计 {#design}

| 智能体 | 角色 | 主要能力 |
|-------|------|---------|
| **oma-design** | 视觉系统与设计方向 | 定义或审查视觉系统、`DESIGN.md` 或重新设计方向：排版、布局、颜色、动效和交互决策。确定项目的设计意图，并为每项操作加载一个外部设计技能（产品界面使用 Interface Design，评审、审计和打磨使用 Impeccable，其他 Web 艺术指导使用 Taste）；纯文档任务和令牌契约任务留在本地处理。保留现有品牌、技术栈和 CJK 字体覆盖，默认无障碍目标为 WCAG AA。只询问尚未解决的关键选择，只有存在未决选择时才提出备选方向。不编写实现代码；交接给 `oma-frontend` 或 `oma-mobile`。可选 Stitch 和 getdesign 输入。资源：`execution-protocol.md`、`external-design-skills.md`、`product-interface-review.md`、`redesign-protocol.md`、`design-md-spec.md`、`design-tokens.md`、`data-grid.md`、`asset-strategy.md`、`getdesign-fetcher.md`、`stitch-integration.md`、`checklist.md`、`error-playbook.md`。 |

### 基础设施、DevOps 与可观测性 {#infrastructure-devops-and-observability}

| 智能体 | 角色 | 主要能力 |
|-------|------|---------|
| **oma-tf-infra** | 基础设施即代码 | 跨云 Terraform（AWS、GCP、Azure、Oracle Cloud）。优先 OIDC 身份验证、最小权限 IAM、策略即代码（OPA/Sentinel）和成本优化。支持 ISO/IEC 42001 AI 控制、ISO 22301 连续性以及 ISO/IEC/IEEE 42010 架构文档。资源：`multi-cloud-examples.md`、`cost-optimization.md`、`policy-testing-examples.md`、`iso-42001-infra.md`、`checklist.md`。 |
| **oma-dev-workflow** | 单体仓库任务自动化 | mise 任务运行器、CI/CD 流水线、数据库迁移、发布协调、git 钩子和提交前验证。还负责配置各语言的 lint、format 和 typecheck 工具以及 commitlint。资源：`mise-basics.md`、`tooling-profiles.md`、`validation-pipeline.md`、`example-task-wiring.md`（迁移、API 客户端生成、i18n 构建）、`release-coordination.md`、`troubleshooting.md`。 |
| **oma-observability** | 基于意图的可观测性路由器 | MELT+P 信号覆盖（指标、日志、追踪、性能分析、成本、审计、隐私），传输调优（UDP/MTU、OTLP gRPC 与 HTTP、Collector 拓扑、采样），W3C Trace Context 传播，SLO 管理与燃尽率告警，事件取证（六维定位），元可观测性（自健康、时钟同步、基数、保留期）。资源按触发条件加载；根据工作负载、插件和运维要求在 Fluentd、Fluent Bit 或 OTel Collector 之间选择。 |

### 质量与调试 {#quality-and-debugging}

| 智能体 | 角色 | 主要能力 |
|-------|------|---------|
| **oma-qa** | 质量保证 | 安全审计（OWASP Top 10）、性能分析、无障碍性（WCAG 2.2 AA）和代码质量审查。严重性分为 CRITICAL/HIGH/MEDIUM/LOW，包含文件、行号和修复代码。支持 ISO/IEC 25010 质量特性和 ISO/IEC 29119 测试对齐。由扫描器驱动的扫描和渗透测试归 `oma-security` 负责。资源：`execution-protocol.md`、`iso-quality.md`、`checklist.md`、`error-playbook.md`。 |
| **oma-debug** | Bug 诊断与修复 | 先复现。进行根因分析、最小修复和强制回归测试，并扫描相似模式。使用代码智能 MCP 工具（`oma-code`、Serena 或 Gortex）追踪符号。资源：`execution-protocol.md`、`bug-report-template.md`、`error-playbook.md`。 |
| **oma-refactor** | 保持行为的重构 | 由特征测试安全网保护的渐进式重构。以复杂度 × 变更率定位热点，选择代码异味和 SATD，失败时使用 Mikado 方法回退，对有状态变更使用扩展收缩，每个小步都不混入行为变化。优先使用 IDE 重命名、jscodeshift 或 ast-grep 等引擎变换，并通过已安装的 `lizard` / `radon` 记录指标。可读性是成功标准，指标只是代理。 |

### 本地化、协调与 Git {#localization-coordination-and-git}

| 智能体 | 角色 | 主要能力 |
|-------|------|---------|
| **oma-translation** | 上下文感知翻译 | 翻译方法分四步：阅读含义与受保护语法、选择语体、用目标语言重构、在适当位置保留作者风格。每种目标语言的配置档（`resources/lang/{code}.md`）记录语体和排版规则。资源：`translation-rubric.md`、`anti-ai-patterns.md`、`style-skills.md`、`lang/{ko,ja,zh,en}.md`。 |
| **oma-orchestration** | 自动化多智能体协调器 | 并行启动 CLI 子智能体，通过持久的会话、任务板、进度和结果文件进行协调，并监控验证循环。上限：同时 3 个智能体，每个任务 3 次尝试（首次尝试、重试和探索假设合计），每项变更 2 轮审查。为每个任务选择技能参考资料，并将其记录为协调者备注。包含智能体间审查循环和可选的会话证据。资源：`subagent-prompt-template.md`。 |
| **oma-scm** | 软件配置管理（SCM）与 Git | 处理分支策略、合并/变基/冲突工作流、工作区、基线和发布状态跟踪。还指导使用安全暂存的 Conventional Commit 消息；启用时，共同作者尾注来自有效的 `scm.co_author` 配置。 |

### 搜索、回顾与文档处理 {#search-retrospective-and-document-processing}

| 智能体 | 角色 | 主要能力 |
|-------|------|---------|
| **oma-search** | 面向外部来源的搜索路由器 | 为每个请求选择一条主路由：`docs`（Context7，需要时查找官方站点）、`web`（配置的 `native`、`brave` 或 `exa` 提供商）、`code`（基于 `gh`/`glab` 的 `oma search code`）或 `fetch`（已知 URL）。返回的来源带有路由、实际使用的提供商、内容读取状态、支持证据和局限；它不分配数值化的可信度评分。只有证据缺口需要时才增加另一条路由，明确选定的提供商失败时会如实报告，不会被悄悄替换。标志：`--docs`、`--code`、`--web`、`--strict`、`--wide`、`--gitlab`。本地代码导航使用配置的代码工具。 |
| **oma-recap** | 跨工具工作回顾 | 分析 Grok、Claude、Codex、Qwen、Cursor 和 Antigravity 的对话历史。解析自然语言日期或时间窗口，按工作内容分组（3 天或更长的窗口按项目分组），提取主题，渲染每日或时段摘要，并记录 CLI 将请求窗口限制为 30 天的情况。 |
| **oma-hwp** | HWP 和 Office → Markdown | 通过 `bunx kordoc@latest` 转换 HWP/HWPX/HWPML、DOCX、XLSX 和 PPTX。保留标题、表格（包括嵌套表格）、脚注、超链接和图片。表格写成 GFM 管道表格。只读。 |
| **oma-pdf** | PDF → Markdown | 通过 `uvx opendataloader-pdf` 转换 PDF。保留标题、表格、列表和图片；韩语和英语扫描件用 `kordoc`，其他文字用 OCR 混合模式；需要 Java 11+。 |

### 学术与研究写作 {#academic-and-research-writing}

| 智能体 | 角色 | 主要能力 |
|-------|------|---------|
| **oma-academic-writing** | 出版级学术写作 | 起草、修改和审查论文、报告、摘要、执行摘要、结论与文献综述。应用句式指引（节奏、开头、段落衔接）、动词指引（`academic-verb-guide.md`：确切含义和证据强度）、与证据相匹配的限定语，以及反 AI 文风审查。判断之前先引用所提供的评审标准约束，并使用主张与证据图和逆向提纲。模式：`draft` / `revise` / `review`。 |
| **oma-scholar** | 论文附属信息助手 | 通过 Knows `.knows.yaml` 附属规范（v0.9.0 / `paper@1`）搜索、生成、验证、审查和比较学术论文。以较少令牌访问主张、证据和关系（仅主张约 700 个令牌，完整 PDF 约 10K）。通过 knows.academy 使用 `oma scholar search/resolve/get/lint`，同时检索 knows.academy 和 OpenAlex，OpenAlex 没有结果时使用 Semantic Scholar。反编造：未知字段留空，不猜测。 |

### 安全 {#security}

| 智能体 | 角色 | 主要能力 |
|-------|------|---------|
| **oma-security** | 安全扫描与验证 | 扫描应用源码、智能体技能和 MCP 组件，验证发现并配置扫描关卡。默认情况下，应用源码或 diff 由智能体自己阅读（当用户点名或同意费用时使用 Cloudflare `security-audit`、Deepsec 或 Cisco AI Deep SAST），智能体技能包使用 Cisco Skill Scanner，MCP 组件使用 Cisco MCP Scanner。运行时渗透测试没有默认引擎：对限定范围的 Web 测试部署的渗透测试，只有在明确请求 ARTEX 时才会运行，且须在用户提供并已审查的 ARTEX 平台上。广泛的质量审查请使用 `oma-qa`，修复请使用相应领域技能。 |

### 文档与元工具 {#documentation-and-meta-tooling}

| 智能体 | 角色 | 主要能力 |
|-------|------|---------|
| **oma-docs** | 文档漂移检测器 | `verify` 模式确定性检查 `docs/**/*.md` 中的损坏引用（文件路径、脚本），并以 0/1 退出；`sync` 模式把 Git 差异与候选文档关联，并起草由宿主 LLM 生成的补丁建议，逐文档确认，绝不自动应用。URL 检查委托给 `lychee`；CLI 输出结构化 JSON，宿主 LLM 完成全部综合，不调用供应商 SDK。绝不修改 `.agents/`。 |
| **oma-skill-creation** | 技能编写专家 | 创建、更新和审计 OMA 技能。只写模型自己无法知道的内容，写成一个带有真实命令和文件的流程，并写明接手工作的相邻技能。运行 `oma skill lint` 和 `oma skill audit` 检查失效的引用和描述冲突（TF-IDF 余弦相似度达到 60% 警告、75% 失败）。把较长的变体细节放入 `resources/`。 |
| **oma-explanation** | 变更与主题讲解器 | 将差异、PR、分支或提交范围转为独立的离线 HTML 讲解，包含 Background、Intuition、Code 和 Quiz，或把某个主题讲解成一页可视化页面。模型先写草稿，`oma explain render` 把页面写入 `.agents/results/explain/`，`oma explain validate` 对其进行检查，`oma explain render --open` 将其打开。 |

### 市场研究 {#market-research}

| 智能体 | 角色 | 主要能力 |
|-------|------|---------|
| **oma-market** | 社区信号智能 | 通过 `oma market run` 运行上游 `last30days` 引擎（Reddit 真实点赞和评论、X、YouTube 字幕、TikTok、HN、Polymarket、GitHub、arXiv、Techmeme、Bluesky、Web 等）；该引擎通过 skills-CLI 安装（`oma market update`），oma 每次运行都通过 `detect-trap` 关卡，分类意图（痛点 / 趋势 / 竞品 / 发现），并附加 SWOT / Porter 五力 / PESTEL 章节。在 `.agents/results/market/{slug}-{YYYYMMDD}.md` 输出一份符合 LAW 的简报。 |

### 媒体与内容生成 {#media-and-content-generation}

| 智能体 | 角色 | 主要能力 |
|-------|------|---------|
| **oma-image** | 多供应商图像路由器 | 使用第一个可用供应商，或比较全部供应商：Codex（经 ChatGPT OAuth，优先 CLI）、Antigravity（通过 `agy` CLI 和 Gemini Code Assist）以及 Pollinations（API 密钥，图像从 pollen 余额中扣费）。根据已提供的细节和合理的默认值确定简报，只询问缺失的关键选择，参考图 Codex 最多 5 张、Antigravity 最多 3 张，成本达到 ≥ $0.20 时触发确认，并用 `manifest.json` 保证可复现。设置位于 `.agents/oma-config.yaml` 的 `image:` 下。CLI：`oma image generate`、`oma image edit`（用 Codex 或 Antigravity 按描述修改图像中的一处）、`oma image doctor` 和 `oma image vendor list`。 |
| **oma-slide** | 动画丰富的 HTML 演示文稿生成器 | 在固定 1920×1080 舞台上创作具有特色、避免“AI slop”的演示文稿，然后确定性地验证几何布局，打包成单文件 HTML，并通过 `oma slide` CLI 导出 PDF/PNG/PPTX。提供样式预设和大胆模板，为每种 CJK 语言使用对应的字体，要求可见焦点，并进行最多 3 次自动修复验证循环。图像交给 `oma-image`，也可选用 Canva MCP 导出/导入。CLI：`oma slide create`、`oma slide style get`、`oma slide asset fetch-video`、`oma slide validate`、`oma slide bundle`、`oma slide export pdf|png|pptx`。 |
| **oma-video** | 短视频、讲解和演示路由器 | 通过 `oma video` CLI 创建 shorts/reels（9:16）、讲解视频（16:9）和人工录制的演示（16:9）。确定性资源总线（`script.json` → `timing.json` → `render-spec.json`）把内容送入受管的 HyperFrames 合成器；资源提供商可以使用本地回退，缺少合成或工具链，以及渲染错误都会使运行失败。素材库视觉内容通过 `--visual stock` 启用；幻灯片视觉内容需要 `visual.ref` 指向已有的演示文稿。演示需要 `--polish` 才能生成经过遮蔽、可交付的视频；不加该选项时，输出的是原始录制内容。人工录制不会自动处理凭据。设置位于 `.agents/oma-config.yaml` 的 `video:` 下。 |
| **oma-voice** | 本地优先的 TTS 与 STT | 语音文件和转录通过 `oma voice` 使用本地 Voicebox 或 VoiceStudio，语音通知使用 Voicebox 的 MCP，不进行云端调用，也不产生单次调用费用。TTS 默认输出 WAV，也可以在本地转码为 MP3。长 TTS 文本（最多 50,000 个字符）由 Voicebox 自行切分，STT 输入上限为 30 分钟；语音文件和转录会写入清单。 |

---

## 渐进式披露模型 {#progressive-disclosure-model}

oh-my-agent 使用两层技能架构，避免上下文窗口耗尽：

**第一层：SKILL.md（路由到技能时加载）**

包含智能体身份、路由条件、核心规则以及“何时使用 / 何时不要使用”指导。智能体未主动工作时只加载这一层。

**第二层：resources/（按需加载）**

包含执行协议、技术栈参考、代码片段、错误处理手册、检查清单和示例。只有在智能体被调用执行任务时才加载，而且只加载与具体任务类型相关的资源（何时读取见 `context-loading.md`）。

能节省多少上下文取决于技能和任务，因此请实际测量，不要预设数字。测量脚本及其估算涵盖的内容见[令牌节省计算](../core-concepts/skills.md#token-savings-math)。

---

## `.agents/`：唯一事实来源（SSOT） {#agents-the-single-source-of-truth-ssot}

oh-my-agent 所需的一切都位于 `.agents/` 目录中：

```text
.agents/
├── oma-config.yaml   # Shared preferences and provider/model settings
├── mcp.json          # MCP server configuration
├── skills/           # Skill and workflow directories + _shared resources
│   ├── _shared/      # Core resources used by all agents
│   ├── oma-{skill}/  # Per-skill SKILL.md + resources/variants
│   └── {workflow}/   # Workflow SKILL.md (metadata.oma-kind: workflow)
├── agents/           # Subagent definitions
├── hooks/            # Hook sources, including core/triggers.json
├── rules/            # Project rules projected into vendor files
├── results/          # Plans (plan-{sessionId}.json) and agent results
└── state/            # Active workflow state files
```

`.claude/` 目录只作为 IDE 集成层存在。它包含指向 `.agents/` 的符号链接，以及用于关键词检测和 HUD 状态栏的钩子。编排期间，`.agents/state/memories/` 保存运行时协调状态；较旧项目会回退到传统的 `.serena/memories/` 路径。

这个架构使智能体配置具备以下特点：
- **可移植**：无需重新配置即可切换 IDE
- **受版本控制**：将 `.agents/` 与代码一起提交
- **可共享**：团队成员获得相同的智能体设置

---

## 支持的 IDE 与 CLI 工具 {#supported-ides-and-cli-tools}

oh-my-agent 通过原生技能或提示加载，以及生成的集成文件，支持选定的 AI IDE 和 CLI：

| 工具 | 集成方式 | 并行智能体 |
|------|----------|------------|
| **Claude Code** | 原生技能 + Agent 工具 | Agent 工具实现真正的并行 |
| **Antigravity CLI/IDE** | 自动加载技能；为 `agy` 投影 MCP 设置 | `oma agent spawn` |
| **Codex CLI** | 自动加载技能 | 由模型介导的并行请求 |
| **Cursor** | 自动加载技能；规则、钩子和智能体位于 `.cursor/` | `Task` (`/agent-name`) + `oma agent spawn` |
| **OpenCode** | 技能 + 进程内插件桥接 + 生成的子智能体（`.opencode/agents/`） | `oma agent spawn --vendor opencode` |
| **Kimi Code CLI** | 自动加载技能；钩子位于 `~/.kimi-code/`；项目范围的 `oma-code` MCP | `oma agent spawn --vendor kimi` |

智能体启动会通过供应商检测和活动配置适配选定的供应商。同供应商运行时可以使用原生子智能体；跨供应商工作会回退到 `oma agent spawn`。调度规则见[并行执行](../core-concepts/parallel-execution.md)。

---

## 请求如何流转 {#how-a-request-flows}

流程中，关键词钩子、技能注入器和 Stop 钩子只在启用了钩子集成的宿主上运行。关键词钩子和技能注入器会针对同一个提示依次运行，它们注入的上下文会合并。

```mermaid
flowchart TD
  P["User prompt"] --> SL{"Starts with a /command?"}
  SL -->|yes| WF["Workflow: .agents/skills/name/SKILL.md"]
  SL -->|no| KD["Keyword hook checks triggers.json"]
  KD -->|"explicit name of oma-mode, ultrawork, or work"| CTX["Inject OMA WORKFLOW context"]
  CTX --> WF
  KD -->|"then, unless a persistent workflow is active"| SI["Skill injector adds up to 3 skill hints"]
  SI --> HOST["Host picks skills by name, most hosts also by description"]
  WF --> SK["Skills: .agents/skills/*/SKILL.md"]
  HOST --> SK
  WF --> AG["Agents: native subagent or oma agent spawn"]
  AG --> GATE["Workflow gates: verify script, QA review, oma-mode judge"]
  GATE --> STOP["Stop hook keeps a persistent workflow open until done or 'workflow done'"]
```

来源：`.agents/hooks/core/keyword-detector.ts`（跳过斜杠命令、显式匹配模式名称）、`.agents/hooks/core/skill-injector.ts`、`.agents/hooks/core/persistent-mode.ts`，以及 `.agents/skills/*/SKILL.md` 下的工作流文件。并非每个工作流都具备所有关卡：`/work` 运行验证脚本，`/review` 运行 QA 审查，`/oma-mode` 加入[judge](./glossary.md#judge)。

---

## 技能路由系统 {#skill-routing-system}

宿主根据已安装技能的名称（多数宿主还根据描述）选择技能。OMA 的路由图（`.agents/skills/_shared/core/skill-routing.md`）规定哪个技能负责哪种结果；应按请求的结果及其依赖关系路由，而不是只看关键词。选择技能不会启动工作流，也不代表授权委派。

| 请求的结果 | 负责的技能 |
|---|---|
| 应用 API、服务端认证、服务与数据访问逻辑 | oma-backend |
| 模式、迁移设计、索引、查询调优、数据库运维 | oma-db |
| Web 组件、页面、表单、客户端状态 | oma-frontend |
| 移动端界面、组件、平台集成 | oma-mobile |
| 系统边界、架构权衡、ADR | oma-architecture |
| 诊断并修复错误行为 | oma-debug |
| 审查正确性、安全、无障碍、性能 | oma-qa |
| 视觉系统、DESIGN.md、重设计方向 | oma-design |
| 明确要求的构思或备选方案探索 | oma-brainstorm |
| 需求、依赖关系、验收标准 | oma-pm |
| 明确要求的并行专家执行 | oma-orchestration |
| Git 分支、提交、合并、仓库历史 | oma-scm |

其他领域由宿主从已安装的技能中选择。多领域工作没有固定链路：尚未确定的架构或产品决策先解决；一旦共享 API 契约可用，后端和客户端工作就可以并行推进。

---

## HUD 状态栏 {#hud-statusline}

在 Claude Code 中，oh-my-agent 会在状态栏显示持久的 `[OMA]` 状态指示器，其中包括：
- 模型名称（例如 Opus、Sonnet）
- 带颜色编码的上下文使用量（绿色 < 70%，黄色 70% 至 85%，红色 > 85%）
- 活动工作流状态（如果正在运行持久化工作流）

HUD 由 `.agents/hooks/core/hud.ts` 提供，使用 Claude Code 的 `statusLine` 钩子功能。

### Command Code

Command Code 没有自由格式的 `statusLine` 命令：输入框下方的一行由 `~/.commandcode/settings.json` 中的结构化 `statusline` 对象控制，可通过 `/statusline` 配置。当 OMA 安装或链接 Command Code 时，仅在你尚未配置自己的 `statusline` 时写入**一次**默认布局。该布局启用与 OMA HUD 对应的内置项：模型、上下文用量、Git 分支，以及后台任务、权限模式、IDE、Pull Request、taste 和快捷键提示徽章，加上右侧固定的阶段模型与 `legacy-mods` 分组。已有的 `statusline` 绝不会被覆盖，其他无关配置键会保留，且 `oma uninstall` 仅在该键仍与 OMA 初始模板完全一致时才会移除它；你自己配置或用 `/statusline` 修改过的任何内容都会保留。

内置项无法显示的字段（会话费用、5h/7d 速率限制、增删行数、子智能体与队列状态、当前活动的 OMA 工作流、token 数量以及 `[OMA]` 标签）需要通过 `cmd.ui.setStatus` 提供 Command Code mod 片段。OMA 尚未提供该片段：携带费用与速率限制的供应商状态栏数据不会传给 mod，而且 `oh-my-agent-commandcode` mod 需要另外通过 `cmd mods add` 安装。预置的 `legacy-mods` 分组处于开启状态，因此未来添加的任何 mod 片段无需修改配置即可在该行显示。

---

## 自动检测 {#automatic-detection}

斜杠命令会启动工作流。对于普通请求，oh-my-agent 的钩子系统会对照 `.agents/hooks/core/triggers.json` 中的关键词表扫描输入（这些表被内联到 `oma` 二进制文件，并由所有供应商共享），覆盖英语、韩语、日语、中文、西班牙语、法语、德语、葡萄牙语、俄语、荷兰语和波兰语。

- **技能提示**（例如“运行安全审计”）：技能注入器最多列出三个匹配的技能；这条提示只是建议，不会启动工作流
- **持久化工作流**（`oma-mode`、`work`、`ultrawork`）只有在提示使用该工作流的显式名称时，才会从纯文本启动（例如 `ultrawork: add rate limiting`）
- **其他所有工作流**只能通过各自的 `/command` 启动
- **信息性输入**（例如“ultrawork 是什么？”）会被过滤，不触发工作流
- **显式 `/command`** 会跳过检测，避免重复
- **活动中的持久化工作流**会在智能体想提前停下时让它继续工作，直到你说“workflow done”

每个钩子事件都通过规范的 `oma hook run` ABI 传递：供应商触发 `oma-hook.sh --vendor <v> --event <nativeEvent>`，该命令路由到进程内处理器链，并在标准输出中产生供应商特定的方言（始终以 0 退出，故障开放）。

---

## 跨供应商支持 {#cross-vendor-support}

oh-my-agent 不局限于 Claude Code。支持钩子的供应商共享 `oma hook run` ABI，扩展供应商则使用进程内桥接：

| 供应商 | 钩子传递 | 状态栏 |
|--------|----------|--------|
| **Claude Code** | `oma-hook.sh --vendor claude --event UserPromptSubmit` / `PreToolUse` / `Stop` | `bun .agents/hooks/core/hud.ts`（直接调用，不变） |
| **Codex CLI** | `oma-hook.sh --vendor codex --event UserPromptSubmit` / `PreToolUse` / `Stop` | 无 |
| **Qwen Code** | `oma-hook.sh --vendor qwen --event UserPromptSubmit` / `PreToolUse` / `Stop` | 通过 `ui.statusLine` 的 `bun` 路径 |
| **Cursor** | `oma-hook.sh --vendor cursor --event beforeSubmitPrompt` / `preToolUse` / `stop`；新的终端程序（Grok Build 2）与 Grok 相同 | 无 |
| **Grok** | `oma-hook.sh --vendor grok --event UserPromptSubmit` / `PreToolUse` / `Stop` | 无 |
| **Kiro** | `oma-hook.sh --vendor kiro --event userPromptSubmit` / `preToolUse` / `stop` | 无 |
| **Kimi Code** | `oma-hook.sh --vendor kimi --event UserPromptSubmit` / `PreToolUse` / `Stop`（`~/.kimi-code/config.toml` 中仅支持全局的 `[[hooks]]`） | 无 |
| **Antigravity** | `.agents/hooks.json` → `oma hook script --vendor antigravity` (`PreInvocation` / `PreToolUse` / `PostToolUse` / `Stop`) | `statusLine` → `~/.gemini/antigravity-cli/settings.json` |
| **CommandCode** | `oma-hook.sh --vendor commandcode --event SessionStart` / `PostToolUse` / `Stop` | 结构化 `statusline` 初始模板 → `~/.commandcode/settings.json`（内置项，无自由命令） |
| **OpenCode** | 进程内桥接（`installOpencodePlugin`） → `oma hook run --raw` | 无 |
| **pi** | 进程内桥接（`installPiExtension`） → `oma hook run --raw` | 无 |

`.agents/` 目录仍是事实来源。安装会把技能、工作流、钩子和智能体定义链接或投影到你选择的供应商中；不同供应商的能力有所区别。同供应商的原生子智能体和 CLI 启动的跨供应商智能体都会从这个来源读取。

---

## 接下来 {#what-is-next}

- **[安装](./installation.md)**：三种安装方式、预设、CLI 设置和验证
- **[智能体](/docs/core-concepts/agents)**：深入了解技能、调度角色以及授权与澄清策略
- **[技能](/docs/core-concepts/skills)**：了解两层架构
- **[工作流](/docs/core-concepts/workflows)**：了解全部工作流及其触发器和阶段
- **[使用指南](/docs/guide/usage)**：从单项任务到完整编排的真实示例
