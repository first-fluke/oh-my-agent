---
title: 工作流
description: OMA 工作流的完整参考，涵盖斜杠命令、持久化与非持久化模式、多语言触发关键词、阶段和步骤、读写文件、通过 triggers.json 与 keyword-detector.ts 实现的自动检测、信息性模式过滤，以及持久化模式的状态管理。
---

# 工作流

工作流是由斜杠命令启动的结构化多步骤流程；持久化模式在普通请求点名时也会启动。它们定义智能体如何协作处理任务，范围从单阶段工具到包含 5 个阶段的复杂质量关卡。

部分工作流是[持久化工作流](../getting-started/glossary.md#persistent-workflow)：它们会维护状态，不能被意外中断。下表标出了它们。

## 工作流概览 {#workflows-at-a-glance}

| 工作流 | 用途 | 持久化 |
|---|---|---|
| [`/oma-mode`](#oma-mode) | 自主模式：说出目标，它会选定路由、运行，并持续到目标达成 | 是 |
| [`/work`](#work) | 一次运行完成跨多个领域的构建：加载计划或由 PM 编写计划，并行实现并逐任务检查，QA 审查，修复循环 | 是 |
| [`/ultrawork`](#ultrawork) | 5 阶段质量工作流，最多 10 次隔离审查，只做变更需要的审查 | 是 |
| [`/plan`](#plan) | PM 任务分解，包含依赖关系和 API 契约 | 否 |
| [`/brainstorm`](#brainstorm) | 规划前以设计为先的创意探索 | 否 |
| [`/architecture`](#architecture) | 架构决策、评审和 ADR | 否 |
| [`/deepinit`](#deepinit) | 为现有代码库编写 AGENTS.md（其他 harness 文档按需生成） | 否 |
| [`/review`](#review) | QA 审查：安全、性能、无障碍、代码质量 | 否 |
| [`/security`](#security) | 对源代码、智能体技能和 MCP 组件的安全扫描；发现验证；CI 关卡 | 否 |
| [`/debug`](#debug) | 诊断并修复 bug，附带回归测试 | 否 |
| [`/design`](#design) | 设计发现、DESIGN.md、重新设计方向或设计 token | 否 |
| [`/scm`](#scm) | Git 操作和 Conventional Commits | 否 |
| [`/convert`](#convert) | 在不同格式之间转换文档和媒体 | 否 |
| [`/docs`](#docs) | 文档漂移检测与同步 | 否 |
| [`/recap`](#recap) | 跨 AI 工具的每日或周期工作回顾 | 否 |
| [`/stack-set`](#stack-set) | 为领域技能生成技术栈专用参考资料 | 否 |
| [`/video`](#video) | 通过 `oma-video` 技能生成 MP4 | 否 |
| [`/schedule`](#schedule) | 按时间重复运行的智能体作业 | 否 |
| [`/unslop`](#unslop) | 审阅或改写界面、落地页或草稿中的文案 | 否 |
| [`/explain`](#explain) | 针对代码变更或主题生成交互式 HTML 讲解 | 否 |

表中是大多数宿主使用的形式。Kimi Code 和 Pi 使用 `/skill:work`，OpenCode 使用 `@work`，ZCode 使用 `$work`。在 Codex 中，请在消息里写出工作流的名称，例如“运行 work 工作流”。各宿主的情况见[供应商能力](../guide/vendor-capabilities.md)。

---

## 选择技能或工作流 {#choosing-a-skill-or-workflow}

根据任务所需的协调和验证方式选择。如果已经选择了工作流，就遵循该工作流；工作流启动后应持续执行，除非你明确取消或更换。新任务尚未选择工作流时，可参考下表：

| 任务需求 | 选择 | 示例 |
|---|---|---|
| 单一领域，无需协调智能体 | [单技能](/docs/guide/single-skill) | 添加 API 端点并测试输入验证 |
| 想让目标一路做到完成，而不必自己选工作流 | `/oma-mode` | 为这个应用添加登录，并持续推进直到检查通过 |
| 多个领域，在一次运行中完成规划、实现和审查 | `/work` | 协调 API 变更及其 Web 和移动端客户端的修改 |
| 明确要求完整的质量流程 | `/ultrawork` | 完整执行规划、实现、验证、改进和发布就绪审查 |

`/work` 并行运行相互独立的任务。它会加载可用的计划，没有时由 PM 通过 `/plan` 创建，因此你不必先运行 `/plan`。它在第一次调度时冻结该计划，逐个验证任务，由 QA 审查结果，并把 CRITICAL 和 HIGH 发现送入修复循环；用完尝试次数的任务会报告为 partial 或 failed。不确定时从 `/oma-mode` 开始：它会替你在这些路由中选择。

单技能任务同样需要验收标准和测试。`/oma-mode` 会将它们记录为完成标准，并在每次迭代后由独立的 judge 重新检查每项标准。触及上限时，即使还有未完成或受阻的工作，运行也可能停止。

此表提供选择建议，并非自动工作流路由器。宿主智能体可以推荐合适的方式；推荐或解释工作流不会启动它。斜杠命令可以明确选择工作流。启用关键词检测钩子后，匹配配置中的关键词或模式也可能激活工作流，但仍受信息性查询过滤规则约束。检测器不会判断领域数量、检查计划是否可执行，也不会把此表用作优先级算法。

计划审查沿用任务已有的授权。智能体只会在缺少关键决策或操作超出授权范围时询问。发布就绪审查本身不构成发布或部署授权。

---

## 持久化工作流 {#persistent-workflows}

持久化工作流持续运行直到所有任务完成。它们在 `.agents/state/` 中维护状态；智能体想提前停下时，Stop 钩子会让它继续工作。

只有**显式调用**才会启动持久化模式：工作流的斜杠命令（`/ultrawork`，或带命名空间的形式，例如 `/oma:ultrawork`），或用工作流自己的名称调用它的句子：“oma-mode”、“ultrawork”/“ulw”、“work mode”/“work workflow”（也包括“work 모드”、“oma 모드”、“울트라워크”）。只是提到名称的句子（“Add a work mode toggle”、“Delete the oma-mode state file”）以及其他任何句子都不会启动工作流。

### /oma-mode

**说明：** 自主模式。你说出目标；它会选定路由，不询问使用哪个工作流就开始运行，并持续到独立的 judge 通过每项完成标准或触及某项上限。

**持久化：** 是。状态文件：`.agents/state/oma-mode-state-{sessionId}.json`。

**触发关键词：**
| 语言 | 关键词 |
|------|-------|
| 显式（持久） | "oma-mode"、"oma mode"、"oma 모드" |

**步骤：**
1. **步骤 1：读取目标** 确定预期结果、任何明确的选择或上限，以及完成条件；完成条件写为一组完成标准，每项标准都带有可供 judge 执行的验证（你点名的检查，否则是从你描述的行为推导出的检查）。这些标准在首个路由运行前固定。
2. **步骤 2：选择路由** 第一个匹配的行生效：点名的工作流或技能；提问走只读回答；行为不正确走 `/debug`；审查走 `/review`；只要计划走 `/plan`；结果归其他工作流负责时走该工作流；`/ultrawork` 仅在明确要求时使用；存在关键未知数、无法靠前置计划可靠推进的大型或跨切面变更走 **Open-ended**（按 `open-ended-protocol.md` 先验证风险最高的未知数、先搭建验证框架、再拆分为可独立落地的原子单元）；请求要求团队或并行执行的变更，或单个 agent 无法完成的变更（超出其上下文容量，或需要并行工作的不同负责方）走 `/work`；其余变更交给唯一负责方：角色包含全部负责技能的专家子 agent，否则交给 `engineer`；请求已写明全部内容的变更，或无法派发子 agent 时，由本会话处理。`/work` 不可用时交给负责的技能。
3. **步骤 3：声明并记录** 输出一行 `Route:`，并将这次选择记录为路由决策。不等待确认。
4. **步骤 4：运行** 原样遵循选定的工作流、Open-ended 序列或技能。如果实际工作属于另一行，则用新的 `Route:` 行重新路由。路由的每个步骤或单元都会按原名复制到任务列表中，并标记为已完成，或标记为已跳过并注明原因。
5. **步骤 5：评判与继续** 另行调度、拥有全新上下文的 judge 执行每项标准的验证，并记录 PASS、FAIL、REGRESSED 或 BLOCKED。全部 PASS 即结束运行；存在 FAIL 或 REGRESSED 标准时，仅针对剩余工作开始下一轮迭代。运行在满 5 轮迭代后（`oma verify judge` 会判之后的迭代失败），或在某个路由达到自身的尝试次数预算、成本上限或截止时间时停止；该模式绝不会为了绕过这一上限而启动另一个路由。每次评判之后，`oma verify judge` 会检查产物：报告必须绑定到一条已完成的 `judge` 运行回执，且其证据仍与工作区一致，或者已记录内联回退。未通过该检查的迭代不算已评判。
6. **步骤 6：报告** 走过的路由、变更、每项标准的最终状态及 judge 提供的证据，以及剩余事项，并参照 `anti-ai-prose.md` 去除空话和套话。随后该模式结束持久化模式，会话即可停止。报告会带上最后一次 `oma verify judge` 运行给出的每条警告，包括 judge 与实现方使用相同供应商和模型的警告。

**何时使用：** 想把目标交出去，而不是自己挑选工作流时。在提供原生 `/goal` 循环的宿主（例如 Claude Code 和 Codex CLI）上，可以将停止条件设为 `/oma-mode` judge 报告通过每项标准，从而用 `/goal` 驱动外层重试。发布、部署、破坏性操作、超出既定预算的开销以及构建仍需你授权。

---

### /work

**说明：** 面向多领域工作的团队工作流。它加载可用的计划或由 PM 创建计划，按优先级层级调度专家，验证每个任务，运行 QA 审查，并针对发现进行迭代。

**持久化：** 是。状态文件：`.agents/state/work-state-{sessionId}.json`。

**触发关键词：**
| 语言 | 关键词 |
|------|-------|
| 显式（持久） | "work mode"、"work workflow"、"work 모드"、"work 워크플로우" |

单独的“work”不是触发词，它只是普通词汇（“Does this work on Windows?”）。“step by step”及其各语言译法也不会启动此工作流。

**步骤：**
1. **步骤 0：是否需要团队** 如果一个智能体就能完成修改，而你没有要求团队，则由负责的技能或角色完成，不创建会话、计划或记录。
2. **步骤 1：计划** 确定本次运行的唯一[会话 ID](../guide/multi-agent-project.md#session-id-strategy)：调用方传入的 ID、被中断运行的 ID、钩子报告的 `sid` 或新生成的 ID。使用 `.agents/results/plan-{sessionId}.json`；只有你指定了其他计划，或其目标与本次请求相同时，才使用其他计划。否则通过 `/plan` 创建。每个任务都需要智能体、优先级层级、依赖和验收标准。计划会展示出来，只询问缺少的决定或权限。
3. **步骤 2：启动** 为每个任务选择技能参考资料，把任务记录在 `task-board-{sessionId}.md` 或 Orca Tasks 中，并启动所有依赖已完成的任务：在 Orca 内使用 Orca worker；本会话能为该角色的 CLI 启动原生子智能体时使用原生子智能体；其余情况使用 `oma agent spawn`。
4. **步骤 3：等待** 等待智能体完成的消息。只有宿主不发送消息时，才以逐渐加长的间隔查询 `oma agent status`。
5. **步骤 4：检查** 对每个完成的任务检查：带有计划必需检查的回执，用于范围、密钥和角色检查的 `oma verify agent`，以及它共享的 API 契约。
6. **步骤 5：合并** `oma run merge` 按依赖顺序合并各个 worktree 中的工作，并整体检查一次。由于这会在你的分支中写入提交，创建第一个 worktree 之前会询问你一次。下一层级从该提交开始。
7. **步骤 6：审查** 由一个 QA 智能体审查合并后的结果：安全（OWASP）、性能、无障碍和代码质量。`WARNING` 表示只有 MEDIUM 发现，视为通过，发现写入报告。
8. **步骤 7：修复** 为每个 CRITICAL 和 HIGH 发现记录决定，并把修复交给代码的负责方。每个任务总共有 3 次尝试（或 `max_attempts`），每项变更有 2 轮审查。`session.quota_cap` 只统计 `oma agent spawn` 的运行，不统计 Orca worker。
9. **步骤 8：报告** 更新 `docs/plans/work/` 中的跟踪表，可选地验证文档（`docs.auto_verify`），并列出已完成、部分完成和失败的内容。

```mermaid
flowchart TD
  T{"Step 0: can one agent finish it?"} -->|yes| SOLO(["Owning skill or role; no session, plan, or notes"])
  T -->|no| P["Step 1: take the plan of this request, or create it with /plan"]
  P --> D["Step 2: start every task whose dependencies are done; Orca worker, native subagent, or oma agent spawn --task-id"]
  D --> W["Step 3: wait for the message of each agent"]
  W --> C{"Step 4: receipt, oma verify agent, API contracts"}
  C -->|pass| M["Step 5: merge the worktrees of the tier, check once"]
  M -->|"tasks left"| D
  M -->|"no task left"| Q{"Step 6: one QA review of the merged result"}
  Q -->|"PASS or WARNING"| R(["Step 8: update the tracker, final report"])
  Q -->|"FAIL: CRITICAL or HIGH"| L{"Step 7: attempt and review round left?"}
  C -->|fail| L
  L -->|"yes: fix the cause, or try two hypotheses"| D
  L -->|no| STOP(["keep the results; report partial or failed"])
```

**在 Orca 中：** 当会话在 [Orca](https://github.com/stablyai/orca) 中运行时（环境中有 `ORCA_CLI_COMMAND` 或 `ORCA_TERMINAL_HANDLE`），每个智能体都是用 `orca orchestration worker-start --agent <vendor>` 启动的 Orca worker，可以运行在 Orca 已安装的任何供应商上。每个 worker 记录自己的 `oma agent begin`/`verify`/`finish` 回执，QA worker 按指令只读。参见[并行执行](./parallel-execution.md#inside-orca)。

**读取文件：**`.agents/results/plan-{sessionId}.json`、`.agents/oma-config.yaml`、运行范围内的进度和结果文件，以及结构化运行回执。
**写入文件**：配置的记忆存储中的运行范围会话和任务板状态、结构化回执和声明，以及最终报告。

**何时使用：** 功能跨越多个领域，或执行 `/plan` 已写好的计划时：它在需要时规划，并行构建，验证每个任务，并在一次运行中审查结果。

---

### /ultrawork

**说明**：以质量为核心的工作流：在 `/work` 的基础上增加最多十次隔离审查，只做变更需要的审查。包含 5 个阶段。每个阶段都有必须通过才能继续的关卡。

**持久化：** 是。状态文件：`.agents/state/ultrawork-state-{sessionId}.json`。

**触发关键词：**
| 语言 | 关键词 |
|------|-------|
| 显式（持久） | "ultrawork"、"ulw"、"울트라워크" |

**阶段和审查：**

| 阶段 | 审查 | 何时需要 |
|---|---|---|
| **PLAN** | 完整性、简洁性 | 计划中的工作任务不止一个 |
| **IMPL** | 无；开发智能体并行工作 | – |
| **VERIFY** | 对齐性、安全性（OWASP）、回归 | 始终 |
| **REFINE** | 复用性、一致性、质量（lint、类型、覆盖率）；随后由重构智能体清理 | 变更超过 50 行 |
| **SHIP** | 用户流程 | 变更涉及用户看到的界面、路由或文案 |
| **SHIP** | 发布 | 变更涉及迁移、密钥或部署 |

每一行的审查由一个专属的、全新上下文的审查子智能体完成（[跨上下文审查](../getting-started/glossary.md#cross-context-review-ccr)）。`.agents/results/reviews-{sessionId}.json` 记录每一行是否需要以及原因。PM 智能体不会在流程内审查自己的计划。审查者自己不运行检查。每个阶段开始前，会话会把审查者需要的内容运行一次（先是测试和审计，之后是 lint、类型检查和覆盖率），并把输出交给他们。在 SHIP_GATE 之前，`oma verify reviews` 会检查每个应做的审查是否都有自己已完成的运行。

**关卡定义：**
- **PLAN_GATE：** 计划已文档化、假设已列出、替代方案已考虑、已排除过度工程、工作范围已获授权。
- **IMPL_GATE：** 适用的不生成产物的检查和测试通过、仅修改了计划中的文件、已为实际实验记录基线证据。只有明确要求时才运行构建检查。
- **VERIFY_GATE：** 实现匹配需求、零 CRITICAL、零 HIGH、无回归、适用的项目测量目标已达成。
- **REFINE_GATE：** 遵循项目的可维护性规则、集成机会已捕获、副作用已验证、代码已清理、无未解决的回归。
- **SHIP_GATE：** 质量检查通过、UX 已验证、相关问题已解决、部署清单完成、适用的项目测量目标已达成并有最新证据支撑。沿用已有授权；发布或部署需获得针对该操作的授权。

**关卡失败行为：**
- 返回相关步骤并修复根因：已知原因时，带着发现重试一次；原因不明时，并行尝试两个不同的假设。
- 限制：PLAN 失败后，只有在首次分派任务之前才能修改计划（此后计划不可更改）。在每个阶段，每个任务总共有 3 次尝试（或 `max_attempts`），每项变更有 2 轮审查。`session.quota_cap` 只统计 `oma agent spawn` 的运行。达到上限时，工作流停止、保留结果，并以 `partial` 报告仍未通过的检查。

```mermaid
flowchart TD
  S1["Write the plan JSON, cleanup included"] --> PR["plan review, when due: completeness, simplicity"]
  PR --> PG{"PLAN_GATE"}
  PG -->|"fail, before first dispatch"| S1
  PG -->|pass| S4["Implementation agents in parallel, then decide which reviews are due"]
  S4 --> IG{"IMPL_GATE"}
  IG -->|"fail: only the failed tasks"| S4
  IG -->|pass| VR["verify review, always: alignment, safety, regression"]
  VR --> VG{"VERIFY_GATE"}
  VG -->|"fail: root-cause fix"| S4
  VG -->|pass| RF["refine review, when due: reuse, consistency, quality; then the Refactor Agent"]
  RF --> RG{"REFINE_GATE"}
  RG -->|"fail: re-spawn Refactor Agent"| RF
  RG -->|"pass, or not due"| SR["flow and release reviews, when due"]
  SR --> SG{"SHIP_GATE"}
  SG -->|"fail: back to the phase of the fault"| S4
  SG -->|pass| DONE(["Final results; optional oma docs verify"])
  PG & IG & VG & RG & SG -->|"attempts or review rounds used up"| STOP(["Stop: keep the results, report partial"])
```

**条件增强：** 已定义指标的对比、实验决策与证据、有预算限制的假设探索，以及有可复用原因支撑的经验教训。

**何时使用**：在决定结果是否达到发布条件前运行完整的审查流程。工作流会记录检查和发现，但不会替你做出生产就绪决定。

---

## 非持久化工作流 {#non-persistent-workflows}

### /plan

**说明**：PM 驱动的任务分解。分析需求，选择技术栈，分解为带依赖关系的优先级任务，并定义 API 契约。

**触发关键词：** 无。请用 `/plan` 启动。关键词钩子不会从一句话打开此工作流。

**步骤**：收集需求 -> 使用 MCP 代码分析评估技术可行性 -> 评估复杂度（Simple、Medium、Complex）-> 在跨边界时定义 API 契约 -> 分解任务 -> 展示计划 -> 保存计划产物（Medium/Complex 时同时保存机器可读 JSON 和人类可读的 Markdown 跟踪文件）。

**输出：**`.agents/results/plan-{sessionId}.json`，以及 Medium/Complex 任务的 `docs/plans/work/{NNN}-{name}.md`，其中包含任务表、决策日志和进度备注。Markdown 标题中的 `Status` 字段记录生命周期（`Active` -> `Completed`），计划不会在目录间移动。通过 `/brainstorm` 选定的方案保存到 `docs/decisions/{NNN}-{name}.md`。

**执行方式**：内联执行（不启动子智能体）。由 `/work` 消费，后者会在运行结束时更新一次跟踪文件。

---

### /brainstorm

**说明：** 设计优先的创意探索。探索意图，澄清约束，提出方案，在规划前产出一份经批准的设计文档。

**触发关键词：** 无。请用 `/brainstorm` 启动。关键词钩子不会从一句话打开此工作流。

**步骤：** 探索项目上下文（MCP 分析）-> 逐一提出澄清问题 -> 提出 2-3 个方案并分析权衡 -> 逐节展示设计（每步需用户批准）-> 盲审轮 -> 将选定的方案保存到 `docs/decisions/{NNN}-{name}.md` 并更新 `docs/decisions/index.md` -> 过渡：建议运行 `/plan`。

**规则：** 设计批准前不进行实现或规划。不输出代码。遵循 YAGNI 原则。

---

### /architecture

**说明：** 软件架构工作流，诊断架构问题，选择合适的分析方法（诊断路由 / design-twice / ATAM / CBAM / ADR），对比选项，综合利益相关者的意见，并产出建议、评审或 ADR。

**触发关键词：** 无。请用 `/architecture` 启动。关键词钩子不会从一句话打开此工作流。

**步骤：** 界定决策（新架构 / 评审 / 权衡分析 / 投资优先级 / 撰写 ADR）-> 通过诊断路由选择方法论 -> 通过 `oma-code`（`code_symbols`、`code_definition`、`code_references`）分析当前架构 -> 综合利益相关者意见（仅当决策足够横切以证明成本合理时）-> 产出带有明确假设、权衡、风险、验证步骤的建议 -> 需要实现时交接给 `/plan`。

**规则：** 不要在此工作流中编写实现代码或任务计划。架构决策后交接给 `/plan`。始终使用 MCP 工具；不要用原始文件读取或 grep 代替。

**何时使用：** 系统架构选择、模块/服务/所有权边界决策、重构优先级、撰写 ADR、调查架构痛点（变更放大、隐藏依赖、笨拙的 API）。

---

### /deepinit

**说明：** 为现有代码库编写所需的 AGENTS.md：命令、带理由的决策和禁止事项。ARCHITECTURE.md、`docs/` 知识库等其他文档在你要求时生成。

**触发关键词：** 无。请用 `/deepinit` 启动。关键词钩子不会从一句话打开此工作流。

**步骤：** 准备 -> 找出代码里读不出的内容（命令、决策及其理由、禁止的模式、与框架默认做法的差异）-> 编写 AGENTS.md（不超过 100 行）-> 编写你要求的其他文档（ARCHITECTURE.md、边界 AGENTS.md、`docs/`）-> 检查并报告（无死链接，行数限制）。

**输出：** AGENTS.md。按需生成：ARCHITECTURE.md、monorepo 各包的 AGENTS.md，以及 `docs/` 下的决策、计划、CODE-REVIEW.md 等文档。

---

### /review

**说明：** 完整 QA 审查流水线。安全审计（OWASP Top 10）、性能分析、无障碍检查（WCAG 2.2 AA）和代码质量审查。

**触发关键词：** 无。请用 `/review` 启动。关键词钩子不会从一句话打开此工作流。

**步骤：** 确定审查范围 -> 自动安全检查（`npm audit`、`bandit` 或技术栈的对应工具）-> 手动安全审查（OWASP Top 10）-> 性能分析 -> 无障碍审查（WCAG 2.2 AA）-> 代码质量审查 -> 将 QA 报告写入 `.agents/results/result-review-{sessionId}.md`。

**范围：** 范围来自请求：特定文件、功能分支、PR 或整个项目。PR 或分支会与其基础分支做 diff。没有给出范围时，工作流会审查当前未提交的变更和分支变更，并说明这一假设；只有在无从确定范围时才询问。

**可选的修复-验证循环**（使用 `--fix`）：QA 报告后，启动领域智能体修复 CRITICAL/HIGH 问题，重新运行 QA，最多 2 轮审查。

**委派：** 对于大范围审查，将审查委派给启动的 QA 智能体子智能体。

---

### /security

**说明：** 针对源代码、智能体技能或 MCP 组件运行 `oma-security` 技能。工作流会选择相应引擎，记录覆盖范围和证据，验证发现，并应用已配置的 CI 关卡。对限定范围的 Web 测试部署的渗透测试，只有在明确请求 ARTEX 时才会运行，并且针对的是由你提供并已审查的 ARTEX 平台。

**入口：** `/security`。关键词钩子不会从一句话打开此工作流。在工作流内部，由目标和意图决定检查方式。仓库扫描只选择源码；不会隐含地加入技能、MCP 和运行时扫描。

**目标与引擎：**

| 目标 | 引擎 |
|------|------|
| 源代码 | 默认由智能体阅读代码；当用户点名或同意费用时使用 Cloudflare `security-audit`、Vercel Deepsec 或 Cisco AI Deep SAST |
| 智能体技能包 | Cisco Skill Scanner |
| MCP 组件或服务器 | Cisco MCP Scanner |
| Web 测试部署（运行时渗透测试） | 默认没有。仅在明确请求时使用 ARTEX，须在用户提供并已审查的 ARTEX 平台上，并限于授权目标和执行范围内 |

运行时测试没有随附引擎：该技能不会安装、构建或部署 ARTEX 平台。如果没有明确的 ARTEX 请求、具体的 Web 测试部署和已审查的平台，工作流会说明缺少的前提条件，将运行时阶段记录为 `skipped`，并继续执行其他已选操作。

Cloudflare 的 `security-audit` 技能是可选引擎，只使用一个经过审阅的提交；扫描器为何对它告警，见 [oma-security](./agents.md#oma-security)。本地复现在沙箱中按 `oma-security` 的规则运行。

**步骤：**

1. 读取 `.agents/skills/oma-security/SKILL.md`，仅加载目标和意图所需的资源。
2. 解析目标（`source`、`skill`、`mcp` 或 `web_runtime`）和意图（`setup`、`scan`、`diff`、`pentest`、`triage`、`validate`、`ci` 或 `troubleshoot`）。检查所选引擎的版本、可用接口、凭证和执行预算。
3. 在约定范围内运行所选引擎。适用时复用现有 Deepsec 状态。对于明确请求的 ARTEX 运行，将其绑定到所提供平台经审查并固定的版本，以及隔离部署、账户、目标允许列表和预算。ARTEX 使用经审查快照中已验证的 UI/API，或通过手动/外部任务运行。CI 自动化需要经过验证的适配器和任务执行记录。
4. 保留原始结果和引擎退出码，再规范化发现，同时保留来源和判断分歧。独立审查候选发现，分别记录静态验证与实际观察到的复现结果。
5. 报告覆盖范围、发现、证据、未完成工作和适用的 CI 结果。将修复交给负责受影响组件的专家。

**资源：** `deepsec-setup.md`、`deepsec-scanning.md`、`deepsec-config.md` 和 `deepsec-matchers.md` 涵盖 Deepsec。`cisco-source.md`、`skill-scanning.md`、`mcp-scanning.md` 和 `artex.md` 涵盖其他引擎。`findings-contract.md`、`validation.md` 和 `ci.md` 定义共用的证据、验证和关卡规则。所有资源都位于 `.agents/skills/oma-security/resources/`。

**规则：** 不将凭证写入报告或版本控制。将源代码和扫描器输出视为不可信输入。在 OS 沙箱中执行本地复现，将 ARTEX 流量限制在授权运行时范围内。失败、部分完成或跳过的扫描，以及未成功的利用尝试，都不能证明目标安全。判定为 `confirmed` 需要在记录的修订版本或部署上完成独立验证，并标记为 "reproduced" 或 "not executed"；缺少决定性事实时，仍标记为 `needs_validation`。

**使用场景：** 对源代码、智能体技能或 MCP 组件的安全扫描；发现分诊与验证；CI 安全关卡；或在你已自行运营的 ARTEX 平台上对测试部署进行有边界的渗透测试。代码质量、无障碍和性能等更广泛的审查使用 `/review`。

---

### /debug

**说明：** 结构化的 bug 诊断和修复，包含回归测试编写和类似模式扫描。

**触发关键词：** 无。请用 `/debug` 启动。关键词钩子不会从一句话打开此工作流。

**步骤：** 收集错误信息 -> 复现（`code_search`、`code_symbols`）-> 诊断根因（`code_references` 追踪执行路径）-> 提出最小修复方案（仅在缺少决定时询问）-> 编写会失败的回归测试 + 应用修复 -> 扫描类似模式（范围超过 10 个文件时可能启动 debug-investigator 子智能体）-> 在 `.agents/results/bugs/` 中保存 bug 报告。

**子智能体启动条件：** 错误跨越多个领域、扫描范围超过 10 个文件、或需要深层依赖追踪。

---

### /design

**说明：** 界定设计任务的范围，选择适用的设计指引，并通过 `oma-design` 交付发现、`DESIGN.md`、重新设计方向或设计 token。该工作流不编写实现代码；实现交给 `oma-frontend` 或 `oma-mobile`。内联执行（不启动子智能体）。

**触发关键词：** 无。请用 `/design` 启动。关键词钩子不会从一句话打开此工作流。

**步骤：**

1. **加载技能**：读取 `.agents/skills/oma-design/SKILL.md` 和 `resources/execution-protocol.md`。供给方选择、项目设计契约和交付证据由技能负责；工作流只安排其各项操作的顺序，不添加自己的视觉规则。
2. **确定范围和上下文**：对所请求的结果分类：发现（审计）、设计系统文档、重新设计方向或 token。读取请求、现有的 `DESIGN.md`、存在时的 `.design-context.md`、品牌资料、支持的语言和受影响的 UI。对于现有网站或应用，加载 `redesign-protocol.md`，并在提出变更前确定 Preserve 还是 Overhaul。只有当某个选择会实质性改变结果，且请求、产物和代码库都无法回答时，工作流才会询问。只有实质性的探索过程为决策提供了依据时，才创建或更新 `.design-context.md`。
3. **选择指引并收集参考资料**：通过 `external-design-skills.md` 为该操作选择一个供给方（Interface Design、Taste 或 Impeccable）。纯文档任务或 token 契约任务留在本地处理。可选输入只在任务需要时加载：请求的供应商种子（`getdesign-fetcher.md`）、请求的 Stitch 操作（`stitch-integration.md`）、图像素材和占位内容（`asset-strategy.md`），或围绕数据表格或网格构建的界面（`data-grid.md`）。集成不可用时，将其报告为证据方面的限制，而不是悄悄替换。
4. **决定方向**：将选定的指引应用到项目证据上。只有尚未解决的选择会实质性影响结果时，才提出备选方向；现有的方向和授权已能回答时，它们就足够了。
5. **产出产物**：设计系统任务按 `design-md-spec.md` 创建或更新 `DESIGN.md`：设计令牌写在 front matter 中（Google 的 DESIGN.md 格式），之后是各个章节和 Agent Prompt Guide。token 遵循 `design-tokens.md`，并将语义角色映射到项目现有的 token 体系和主题格式。审计会返回发现，包含检查的位置、证据、影响和建议，且不做任何编辑。
6. **验证并交接**：运行 `checklist.md` 中适用的检查，并说明检查了什么。报告交付的产物、选定的路由及其出处、验证结果和剩余的限制，然后将实现交给 `oma-frontend`（Web）或 `oma-mobile`（原生）。

**约束：** 每个方向都不超出项目的品牌、所支持的 CJK 语言的字体覆盖、现有的实现技术栈、从最小支持视口起的响应式行为，以及 WCAG AA（项目设定了更严格目标时以项目为准）。需要已渲染实现才能进行的检查会被列明，但对于仅产出文档的工作保持不运行。

---

### /scm

**说明：** 生成符合 Conventional Commits 规范的提交，支持自动按功能拆分。

**触发关键词：** 无（排除在自动检测之外）。

**步骤：** 分析变更（git status、git diff）-> 分离功能（如果超过 5 个文件且跨越不同 scope/type）-> 确定类型（feat/fix/refactor/docs/test/chore/style/perf）-> 确定范围（变更的模块）-> 编写描述（祈使语气，< 72 字符）-> 立即执行提交（不需确认提示）。

**规则**：绝不使用 `git add -A`。绝不提交密钥。多行消息使用 HEREDOC。只有生效的 `scm.co_author` 配置启用并同时提供两个值时，才添加共同作者尾注。

---

### /convert

**说明：** 按媒体类别路由，将文件从一种格式转换为另一种格式。**文档**（PDF 通过 `opendataloader-pdf`/`oma-pdf`；HWP/HWPX/HWPML/DOCX/XLSX/PPTX 通过 `kordoc`/`oma-hwp`）提取为 Markdown。**图像**、**视频**和**音频**文件通过 `ffmpeg` 转码为目标格式（`oma-video` 已预先配置）。

**触发关键词：** 无（须使用输入文件路径显式调用）。

**步骤：** 验证输入并按类别路由（文档 `.pdf`/`.hwp*`/`.docx`/`.xlsx`/`.pptx`；图像 `.jpg`/`.png`/`.webp`/…；视频 `.mp4`/`.mov`/…；音频 `.mp3`/`.wav`/…）-> 确定目标格式（文档默认 = Markdown；媒体 = 显式 `--to`）-> 转换（PDF：`uvx opendataloader-pdf`，扫描 PDF 使用 kordoc 或混合 OCR；HWP/Office：`bunx kordoc@latest --table-format gfm`；媒体：`ffmpeg`）-> 验证（读取 Markdown / `ffprobe` 检查媒体）-> 报告源→目标格式以及任何质量/编解码器选择。

**规则：** 按类别路由：切勿对媒体文件运行文档转换器，反之亦然。默认输出位置是与输入文件相同的目录。报告媒体的质量/编解码器选择（转码并非无损）。永远不要跳过步骤。响应语言遵循 `.agents/oma-config.yaml`。

**何时使用：** 将 PDF、HWP 系列或 Office 文档转换为 Markdown 以用于 LLM/RAG 摄取，或在不同格式间转码图像（jpg→webp/png）、视频（mov→mp4、mp4→gif）和音频（wav→mp3）。

---

### /docs

**说明**：通过 `oma-docs` 检测文档漂移并同步。验证模式会检查仓库中全部 Markdown（默认 glob 为 `**/*.{md,mdx}`）的损坏引用；同步模式会为受 Git diff 影响的文档提出逐文档补丁。`i18n` 模式列出过时或缺失的翻译，`lint` 模式检查译文文档的文体。内联执行（不启动子智能体）；所有供应商都直接调用 `oma docs`。

**触发关键词**：无。请用 `/docs` 启动。关键词钩子不会从一句话打开此工作流。

**步骤**：检测模式（默认 `verify`；提示包含 sync 或 Git diff 范围时使用 `sync`；过时或缺失的翻译使用 `i18n`；译文的文体使用 `lint`）-> 预检（`command -v oma`；同步时确认可用 diff，回退到 `HEAD~1..HEAD`）-> 验证：运行 `oma docs verify --json`（干净时退出 `0`，有损坏引用时退出 `1`），同步：针对范围运行 `oma docs sync --json`，i18n：运行 `oma docs i18n --json`，或 lint：运行 `oma docs lint --json` -> 按宿主 LLM 契约综合结果（验证：按 CRITICAL/HIGH/MEDIUM/LOW 分组并给出具体修复；同步：起草最小统一 diff 补丁）-> 先决定每个同步补丁的处理方式：更新文档的请求涵盖其范围内的补丁；其余补丁和未定的选择则询问用户（`[y] apply [n] skip [d] show diff [s] show full proposal`）-> 为整次运行记录一个决定，应用补丁，并用 `oma docs verify --json` 重新生成一次索引 -> 报告模式、按类型统计的数量，以及 `docs/generated/doc-refs.json` / `url-drift.json` 的位置。

**规则**：只有在请求涵盖该补丁或用户同意时，才应用同步补丁。`i18n` 和 `lint` 模式只报告：翻译通过 `oma-translation` 修正，并且只在获准修改时进行。绝不修改 `.agents/`（SSOT）。如果缺少 `oma docs`，打印安装提示后退出，不回退到手工 grep。

**读取文件**：目标 Markdown（`**/*.{md,mdx}` 或请求的 glob），以及同步模式中 `changedFiles` 对应的 `git diff`。
**写入文件：**`docs/generated/doc-refs.json`（验证时始终重新生成）、`docs/generated/url-drift.json`（运行 URL 检查时），以及获准的文档补丁（同步时）。

**何时使用**：检查文档是否仍与代码库一致（损坏的文件路径、CLI 命令、配置键、环境变量），或在代码变更后提出补丁。

---

### /recap

**说明**：通过 `oma-recap` 生成每日或周期工作回顾。解析自然语言中的日期或时间窗口，通过 `oma recap --json` 汇总多个 AI 工具的历史（Grok、Claude、Codex、Qwen、Cursor、Antigravity），将主题分析和 Markdown 格式化交给技能，并报告 TL;DR 和保存路径。内联执行（不启动子智能体）；所有供应商都直接调用 `oma recap`。

**触发关键词**：无。请用 `/recap` 启动。关键词钩子不会从一句话打开此工作流。

**步骤**：检测模式并解析窗口（默认 `daily`，使用今天；“this week”这类日历周期或“지난 7일”这类滚动周期为 `period`）-> 只有用户明确指定工具时才提取 `--tool` 过滤器（`grok, claude, codex, qwen, cursor, antigravity`）-> 运行 `oma recap --json`（daily：`--date YYYY-MM-DD`；日历周期或日期范围：`--since` / `--until`；滚动周期：`--window 7d` / `30d`）-> 按技能契约综合（15 分钟主题阈值，使用 daily 或多日模板）-> 报告 3 条 TL;DR 和保存路径。

**规则**：绝不修改 `.agents/`（SSOT）。保存的回顾中绝不自动翻译技术术语（项目名、工具名、CLI 标志）。没有来源时不要编造回顾。

**读取文件**：AI 工具对话历史（通过 `oma recap`）。
**写入文件：**`.agents/results/recap/{date}.md` 或 `.agents/results/recap/{start}~{end}.md`。

**何时使用**：总结某一天或某个周期（周/月）内跨 AI 工具完成的工作，可选按特定工具过滤。

---

### /stack-set

**说明**：自动检测项目技术栈，为已解析的领域技能生成语言专用参考资料。后端清单路由到 `oma-backend`；移动端技术栈（通过 `Package.swift` / `.xcodeproj` 检测 Swift/iOS，通过 `settings.gradle.kts` 检测 Kotlin/Android，通过 `pubspec.yaml` 检测 Flutter，通过 `package.json` + react-native 检测 React Native）路由到 `oma-mobile`；前端清单（Angular、Next.js、React、Vue、Svelte）路由到 `oma-frontend`。检测到不止一个领域且请求没有点名其中之一时，工作流会询问要配置哪一个。

**触发关键词**：无（排除在自动检测之外）。

<!-- oma-docs:ignore-start -->
**步骤**：检测（`oma stack detect --json` 读取每个文件夹中的清单）-> 展示（显示每个部分，只询问不确定的地方）-> 生成（`stack/stack.yaml`、`stack/tech-stack.md`、包含 8 个必需模式的 `stack/snippets.md`，后端还有 `stack/api-template.*`；移动端技术栈把 API service 或 repository 代码片段保存在 `stack/snippets.md` 中）-> 验证。
<!-- oma-docs:ignore-end -->

**输出**：写入已解析领域技能的 `stack/` 目录，例如 `.agents/skills/oma-backend/stack/` 或 `.agents/skills/oma-mobile/stack/`。不会修改 SKILL.md 或 `resources/`。

---

### /video

**说明**：端到端驱动 `oma-video` 技能：简介 -> 脚本 -> 旁白 -> 视觉素材 -> 字幕 -> render-spec -> 受管的 HyperFrames（或 MoneyPrinterTurbo）合成器。工作流会创建可复现的运行目录，只有合成器和 ffprobe 检查通过后才输出真实的 `.mp4`。受支持素材回退的供应商配置可以不提供密钥；合成器或工具链失败仍会使运行失败。内联执行（不启动子智能体）。

**触发关键词：** 无。请用 `/video` 启动。关键词钩子不会从一句话打开此工作流。

**步骤：**
1. **解析简介和模式**：选择 `shorts`（9:16）、`explainer`（16:9）或 `demo`（通过 `--capture` 提供的真人屏幕录制），应用模式默认值，可用标志覆盖。
2. **组合脚本**：由智能体编写场景和旁白，并通过 `--script <path>` 传入。没有这个文件时，CLI 会根据简介生成确定性大纲。CLI 不调用任何 LLM。
3. **合成素材**：使用 `oma-voice` 生成旁白，默认使用 `oma-image` 生成视觉内容，使用免密钥字幕对齐；`demo` 则使用导入的真人录制内容。只有当场景的 `visual.ref` 指向已有的演示文稿目录时，才使用 `oma-slide` 帧；素材库（Pexels）视觉内容需要设置相应密钥，并通过 `--visual stock` 启用。`--source web --url` 只添加 URL 上下文；CLI 不会打开浏览器，也不会录制。每个供应商都会降级为确定性回退。
4. **构建 render-spec**：在运行目录中写入 `render-spec.json`（确定性边界）和素材。
5. **渲染**：以子进程启动受管的 HyperFrames 项目（或 MoneyPrinterTurbo）。普通合成器或工具链失败会使运行失败；确定性占位符仅可通过显式 mock/test 路径（`OMA_VIDEO_MOCK=1`）使用。`demo` 运行需要 `--polish` 才能让捕获内容经过 `Demo` 组合，个人信息在其中被遮蔽；不加该选项时，输出的 MP4 是未经遮蔽的原始捕获内容。

**输出：**`.agents/results/videos/{timestamp}-{shortid}-{mode}/` 下的运行目录，包含 `script.json`、`render-spec.json`、`timing.json`、`captions.{srt,vtt}`、`audio/`、`visuals/`、`{composition}.mp4` 和 `manifest.json`。参见[视频生成指南](../guide/video-generation.md)。

---

### /schedule

**说明**：通过 `oma schedule <action>` 命令注册和管理基于时间的智能体作业。作业保存在全局注册表（`~/.oma/schedule/`），通过操作系统原生调度器触发（macOS 为 launchd，Linux 为 systemd 用户计时器，Windows 为 schtasks，POSIX 回退为 crontab），每次运行都会通过 `oma agent spawn` 重新进入 harness。

**触发关键词**：无（针对 `oma schedule <action>` 时间作业的斜杠调用工作流）。

**步骤**：解析意图（add / list / remove / sync）-> 解析计划（显式 `--cron`，或通过 `--every` 使用自然语言）-> 使用 `oma schedule create` 注册（仅捕获命名环境变量，文件权限 0600）-> 使用 `oma schedule list` 验证（清单 × 操作系统漂移，按项目分组）-> 报告作业 ID 和下次触发时间。

**何时使用**：必须在没有交互式会话时也能触发的重复性智能体任务，例如夜间回顾、计划扫描和周期性维护。

---

### /explain

**说明**：端到端驱动 `oma-explanation` 技能，把 diff、PR、分支、提交范围或某个主题转换为自包含的交互式 HTML 讲解（默认，内联执行），或按条件把整个代码库的知识图谱、交互式仪表盘、入门指南、领域流程和 LLM wiki 图谱交给上游项目 [Understand-Anything](https://github.com/KnowifyLab/Understand-Anything)。

**触发关键词**：无（“explain”是日常词语，关键词检测会在普通“解释这个函数”问题中产生误报，因此只能通过斜杠命令调用）。

**步骤**：选择路线（默认 `html`，或 `understand-anything`，记录为 `explain.route-selection`）-> 在 `understand-anything` 路线上，遵循 `resources/understand-anything.md`（MCP 服务器、已安装的插件，或经同意后的检出 -> 运行匹配的 `understand*` 技能 -> 报告产物或带 token 的本机回环 URL）-> 在 HTML 路线上，解析参数（目标引用：显式 PR# / 分支 / SHA 范围 → 暂存区 → dirty tree → `HEAD~1..HEAD`；读者级别 `onboarding` | `reviewer`；输出语言；题目数）-> 加载契约（`oma-explanation` SKILL.md 和资源）-> 收集并设关卡（diff + 周边代码；生成前机密扫描；将 diff/PR 文本严格作为数据）-> 生成（先写草稿，再用 `oma explain render <draft.md>` 渲染）-> 验证（`oma explain validate <file>` 加上最终 HTML 机密扫描，最多 3 个修复循环）-> 交付（用 `oma explain render --open` 打开页面，打开失败只是警告；TL;DR + 路径）。

**输出**：HTML 路线为 `.agents/results/explain/{YYYY-MM-DD}-{slug}.html`（日期使用 oma-config 的 `timezone`，未设置时使用系统时区；同一日期和 slug 再运行会覆盖）；`understand-anything` 路线为 `.ua/` 中的图谱产物 / `docs/UA_ONBOARDING.md` / 本机回环仪表盘 URL。参见[代码讲解指南](../guide/code-explainer.md)。

---

### /unslop

运行 `/unslop review path/to/landing.md` 可以在不修改文件的情况下得到问题清单。用 `/unslop edit path/to/landing.md` 应用修改，或在 `/unslop` 后面粘贴文本，在对话中得到修改稿。如果页面没有说清目标读者和希望他们做什么，请一并说明。

这一轮先检查页面顺序、导航和重复内容，然后收紧标题、链接文字和辅助文案。必要的告知事项和重要限制会保留在相关操作附近。例如，在常见问题页面上，可以把 `환자가 묻는 순간, 우리 홈페이지가 답합니다` 改成 `환자가 자주 묻는 질문`。介绍 EMR 演示的文案仍需说明员工何时必须自己复制并粘贴草稿。

设计、前端、移动端、QA 和产品本地化工作只要包含文案，都使用同一份指南。安装中包含 `oma-unslop` 时即可使用此工作流，Frontend 和 Content 预设也包含它。如果宿主使用技能选择器，请选择 `unslop`。

在 OMA 源码检出目录中，`oma skill eval --skill oma-unslop --live` 会用配置好的评估智能体运行合成文案用例。CI 在不调用模型的情况下检查 fixture 评分和工作流发现。

---

## 技能与工作流的区别 {#skills-vs-workflows}

| 方面 | 技能 | 工作流 |
|--------|--------|-----------|
| **定义** | 智能体的专业知识（智能体知道什么） | 编排流程（智能体如何协作） |
| **位置** | `.agents/skills/oma-{name}/` | `.agents/skills/{name}/SKILL.md` (`metadata.oma-kind: workflow`) |
| **激活方式** | 宿主匹配技能名称（多数宿主还匹配描述）；技能注入器可能添加提示 | 斜杠命令。句子用名称调用模式时，`oma-mode`、`ultrawork` 和 `work` 也会启动 |
| **范围** | 单领域执行 | 多步骤，通常涉及多个智能体 |
| **示例** | “构建 React 组件” | “规划功能 -> 构建 -> 审查 -> 提交” |

---

## 自动检测：工作原理 {#auto-detection-how-it-works}

### 钩子系统 {#the-hook-system}

oh-my-agent 使用 `UserPromptSubmit` 钩子，在处理每条用户消息前运行。供应商设置会注册一个 `<hookDir>/oma-hook.sh --vendor <v> --event <e>` 入口，将请求路由到 `oma hook run`，由处理器链在进程内运行。处理器链包括：

1. **`triggers.json`**（`.agents/hooks/core/triggers.json`，内联在 `oma` 二进制中）：`workflows` 表只对 `oma-mode`、`ultrawork` 和 `work` 做关键词路由，而且只按各模式的显式名称。技能关键词提示也位于同一文件中。
2. **`keyword-detector.ts`**（`.agents/hooks/core/keyword-detector.ts`）：在用户输入中查找这些名称，并注入工作流激活上下文的 TypeScript 逻辑。旁边的 `workflow-call.ts` 区分对模式的调用和对名称的单纯提及。
3. **`persistent-mode.ts`**（`.agents/hooks/core/persistent-mode.ts`）：在 `Stop` 时运行，强制执行持久化工作流：只要有活跃的状态文件，就让智能体继续工作。

### 检测流程 {#detection-flow}

1. 用户输入提示。
2. 钩子检查提示是否以 `/command` 开头（如果是，则跳过关键词注入；由该命令加载工作流）。持久化工作流的斜杠命令仍会写入该模式的状态文件。
3. 钩子会清理输入（去除代码块、引号字符串和粘贴的系统回显块），然后扫描 `.agents/hooks/core/triggers.json` 中的 `workflows` 关键词列表。这些列表只包含 `oma-mode`、`ultrawork` 和 `work` 的显式名称。
4. 如果找到匹配项，检查输入是否匹配信息性模式。
5. 如果属于信息性问题（例如“什么是 ultrawork？”），将其过滤，不触发工作流。
6. 如果句子调用了该模式（“use ultrawork for this”、“work 모드로 고쳐줘”），注入 `[OMA WORKFLOW: {workflow-name}]`，并让智能体立即启动该工作流。只是提到名称的句子（“ultrawork is slow”、“Add a work mode toggle”）不会触发任何工作流。同时调用多个名称时，最长的名称优先，其次是最先出现的名称。
7. 同一次调用会写入持久化模式状态文件。在简短的问句中点名模式仍会启动它（`ultrawork로 해줄래?`）。询问该模式本身的问题（`What is ultrawork?`）则不会。
8. 智能体读取注入的标签，并从 `.agents/skills/{name}/SKILL.md` 加载对应的工作流文件。

### 语言分节约定 {#language-section-convention}

`.agents/hooks/core/triggers.json` 对 `keywords` 和 `informationalPatterns` 使用按语言分节的结构：

| 分节 | 行为 |
|----------|----------|
| `*` | 通用。用于英语内容（通用语）以及真正跨语言的标记，例如工作流名 `"ultrawork"`。 |
| `en` | 英语。功能上等同于 `*`。 |
| `ko`、`ja`、`zh`、`es`、`fr`、`de`、`pt`、`ru`、`nl`、`pl` | 特定语言的措辞。 |

所有区段始终加载：用户会用自己习惯的语言输入提示，而 `.agents/oma-config.yaml` 中的 `language` 设置只控制响应语言。用某种语言写成的关键词，只能匹配含有该种文字的提示，因此合并所有区段不会在无关的提示上触发。

单词边界只取决于关键词本身，与 `language` 无关：ASCII 关键词只匹配完整单词（所以“work”不会匹配“network”，“ulw”不会匹配更长的标识符），而含有非 ASCII 文本的关键词按子串匹配，因为 CJK 的助词会直接附着在词上（“디버그해줘”）。如果这样的关键词以 ASCII 单词开头，那一侧仍保留边界：“work 모드”不会在“network 모드”中被找到。

### 信息性模式过滤 {#informational-pattern-filtering}

`.agents/hooks/core/triggers.json` 的 `informationalPatterns` 部分定义表示提问而非命令的短语。系统会在每个潜在工作流匹配项周围 60 个字符的窗口内检查这些短语：

| 分节 | 模式示例 |
|---------|----------|
| `*`（通用英语） | “what is”、“what are”、“how to”、“how does”、“how do”、“should we”、“should i”、“could we”、“would you”、“what if”、“what about”、“why build”、“false positive”、“trigger when”、“auto-trigger” |
| `ko` | “뭐야”、“무엇”、“어떻게”、“설명해”、“알려줘”、“트리거”、“발동”、“메타”、“왜 만들”、“어떻게 만들”、“어떨까”、“한다면”、“할까요” |
| `ja` | “とは”、“って何”、“どうやって”、“説明して” |
| `zh` | “是什么”、“什么是”、“怎么”、“解释” |

如果输入同时匹配显式模式名称和信息性模式，信息性模式优先，不触发工作流。正是这一点阻止了以下提示：

- `"what is ultrawork?"`：`*` 中的 `what is` 会阻止 `ultrawork` 关键词。
- `"ultrawork 트리거 해주면 되나요?"`：`ko` 中的 `트리거` 会阻止 `ultrawork` 关键词。

### 关键词钩子不会打开的工作流 {#workflows-the-keyword-hook-does-not-open}

除 `oma-mode`、`ultrawork` 和 `work` 之外，每个工作流都从其斜杠命令启动。流程文件位于 `.agents/skills/{name}/SKILL.md`（带有 `disable-model-invocation: true` 和 `metadata.oma-kind: workflow`）。`/explain` 保持仅限斜杠调用，因为“explain”是日常词语。同一文件中的技能关键词提示是独立的，仍会注入技能上下文。

---

## 持久化模式机制 {#persistent-mode-mechanics}

### 状态文件 {#state-files}

持久化工作流（oma-mode、ultrawork、work）在被显式调用时会在 `.agents/state/` 中创建状态文件（参见[持久化工作流](#persistent-workflows)）：

```text
.agents/state/
├── oma-mode-state-{sessionId}.json
├── ultrawork-state-{sessionId}.json
└── work-state-{sessionId}.json
```

`{sessionId}` 是宿主会话 ID，因此并发会话不会共用同一个文件。文件记录工作流名称、会话 ID、激活时间、最近活动时间和强化次数；执行 `oma goal set` 后还会记录目标契约。阶段进度保存在 `session-ultrawork-*.md` 等记忆文件中，不在这里。

### 强化 {#reinforcement}

持久化工作流活跃时，`persistent-mode.ts` 钩子会阻止停止，并以 `[OMA PERSISTENT MODE: {workflow-name}]` 回应：重新阅读工作流，从第一个没有结果的步骤继续。在没有你的消息的情况下阻止 5 次后，它会允许会话停止，并把该工作流记录为失败。

会话处于等待状态时，它既不阻止也不计数：会话的子智能体或后台命令仍在运行，会话为自己设置了一次性唤醒，你让它等待，或者会话[在 Orca 中](./parallel-execution.md#inside-orca)运行，那里的每个 worker 都是独立的会话。

### 目标契约（可选的停止关卡和预算） {#goal-contract-optional-stop-gate--budget}

`oma goal set` 会为活跃的持久化工作流附加机械完成契约：

- `--gate typecheck|test|lint`：Stop 钩子只有在对应 `package.json` 脚本通过后才允许会话结束（以 argv 数组运行，不使用 shell；设计上拒绝自由格式命令）。失败时会用输出末尾阻塞；失败和超时会计入强化限制，因此失败的关卡不会永久阻塞会话。关卡一旦通过，无论工作流进行到哪一步都会结束，因此请在接近尾声时再设置。`/work` 和 `/ultrawork` 会在最后一步用 `typecheck` 或 `lint` 设置关卡，前提是项目有该脚本且脚本能通过。
- `--budget-minutes <n>`：从激活时起计算墙钟预算。超时会停用工作流，允许诚实地部分停止，并记录在会话事件轨迹中。
- `--end partial|failed --reason <text>`：结束一次因达到上限或缺少权限而没有完成的运行。下一次停止时会直接结束工作流，不运行关卡，并连同原因记录为失败。`/work` 和 `/ultrawork` 会在最后一步这样做。

在关卡通过或 `--end` 结束工作流之前，钩子会询问一次该运行尚未记录的决策，例如某轮审查的结论。哪些决策是必需的，可以从运行回执看出。到下一次停止时仍然缺少的决策，会以 `decision.missing` 记入会话的事件日志。

没有契约时，持久化模式仍按上文运行，契约是可选项。参见 [CLI 命令参考](../cli-interfaces/commands.md#goal-set) 中的 `goal set`。

### 停用 {#deactivation}

要停用持久化工作流，用户发送“停止”、“取消”、“workflow done”，或任何受支持语言中的相同说法，可以单独发送，也可以附带最后一步（“停下来，提交代码”）。“Stop the dev server”是别的请求，工作流会保持活动。“等一下”、“wait”、“pause”只会让它停到下一条消息为止。停用会：

1. 从 `.agents/state/` 删除状态文件。
2. 重新允许会话停止。
3. 返回普通操作。

当所有步骤完成且最终关卡通过时，工作流也可以自然结束。配置了 `goal set` 关卡时，关卡通过会自动停用工作流。

---

## 典型工作流序列 {#typical-workflow-sequences}

| 目标 | 序列 |
|------|----------|
| 单领域功能 | 描述任务 → 相关技能 → 实现 → 针对性验证 |
| 把目标从头到尾交出去 | `/oma-mode` → 选择路由 → 持续到完成条件成立 → 报告 |
| 复杂多领域项目 | `/work` → PM 规划 → 在授权范围内审查 → 启动智能体 → QA 审查 → 修复问题 → 报告 |
| 执行已确定的计划 | `/plan` → 任务分解 → `/work` → 解析依赖关系 → 启动独立任务 → 逐任务验证 → 报告 |
| 最高质量交付 | `/ultrawork` → PLAN（计划 + 2 次审查）→ IMPL → VERIFY（3 次审查）→ REFINE（3 次审查 + 清理）→ SHIP（2 次审查）；只运行变更需要的审查 |
| Bug 调查 | `/debug` → 复现 → 根本原因 → 最小修复 → 回归测试 → 类似模式扫描 |
| 设计到实现的流水线 | `/brainstorm` → 设计文档 → `/plan` → 任务分解 → `/work` → 并行实现 → `/review` → `/scm` |
| 新代码库设置 | `/deepinit` → AGENTS.md |

---

## 另请参阅 {#see-also}

- [并行执行](./parallel-execution.md)：`oma agent spawn` 和监控
- [项目结构](./project-structure.md)：工作流状态和记忆文件的存放位置
- [`oma goal set`](../cli-interfaces/commands.md#goal-set)：持久化工作流的停止关卡和预算
- [多智能体项目指南](../guide/multi-agent-project.md)
- [故障排除](../guide/troubleshooting.md)
- [术语表](../getting-started/glossary.md)
