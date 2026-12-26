---
title: "指南：多智能体项目"
sidebar_label: 多智能体项目
description: 协调跨前端、后端、数据库、移动端和 QA 的多个领域智能体的完整指南，从规划一直到合并。
---

# 指南：多智能体项目

## 何时使用多智能体协调 {#when-to-use-multi-agent-coordination}

功能跨越多个领域时使用多智能体协调，例如后端 API、前端 UI、数据库 schema、移动端客户端或 QA 审查，并且这些领域可以并行推进，又不修改同一批文件。

多智能体协调适用于以下场景：

- 任务涉及 2 个或更多领域（frontend、backend、mobile、db、QA、debug、pm）。
- 领域之间存在 API 契约（例如，一个 REST 端点同时被 web 和 mobile 消费）。
- 你希望并行执行以缩短实际耗时。
- 你需要在所有领域的实现完成后进行 QA 审查。

如果你的任务完全在单个领域内，直接使用特定智能体即可。

---

## 完整流程：/plan 到 /review {#the-full-sequence-plan-to-review}

推荐的多智能体工作流有四个步骤。

```mermaid
flowchart LR
  plan["/plan"] --> planFile["plan-{sessionId}.json"]
  planFile -->|"loaded by"| work["/work"]
  work -.->|"no usable plan"| plan
  work --> spawn["Agents per priority tier (Orca workers, native subagents, or oma agent spawn)"]
  spawn --> review["/review (QA)"]
```

### 步骤 1：/plan，需求和任务分解 {#step-1-plan-for-requirements-and-task-decomposition}

`/plan` 工作流内联运行（不启动子智能体），产出结构化计划。

```text
/plan
```

流程：

1. **收集需求**：PM 智能体询问目标用户、核心功能、约束和部署目标。
2. **分析技术可行性**：使用配置的代码智能提供商扫描现有代码库，以寻找可复用代码和架构模式。
3. **定义 API 契约**：设计端点契约（方法、路径、请求/响应 schema、认证和错误响应），保存到 `.agents/results/api-contracts/`（运行产物）；提交时可将持久规范提升到 `docs/plans/contracts/`。
4. **分解为任务**：将项目分解为可执行任务，每个任务包含分配的智能体、标题、验收标准、优先级层（层 1 最先运行）和依赖关系。
5. **展示计划**：展示任务、智能体、顺序和完成标准，然后继续。仅在缺少决定或授权时询问。
6. **保存计划**：将计划写入 `.agents/results/plan-{sessionId}.json`；对于 Medium 和 Complex 工作，还会在 `docs/plans/work/` 中写入跟踪文件。

输出的 `.agents/results/plan-{sessionId}.json` 是 `/work` 的输入。

### 步骤 2：/work，执行 {#step-2-work-for-execution}

```text
/work
```

1. 加载 `.agents/results/plan-{sessionId}.json`，或你指定的、目标与本次请求相同的其他计划，并说明是哪一个。没有可用计划时，用同一个会话 ID 通过 `/plan` 创建；你会在任何智能体启动前看到该计划。
2. 生成会话 ID（`YYYYMMDD-HHmmss`），或复用 `/oma-mode` 等调用方传入的 ID。
3. 选择每个任务需要的技能参考并记录任务：写入记忆目录中的 `task-board-{sessionId}.md`，在 Orca 会话中则记录为带依赖关系的 Orca Task。所选参考是协调者笔记，启动器不会强制执行。
4. 按优先级层级调度智能体（先第 1 层，再第 2 层，依此类推），同层任务并行。每个智能体获得任务描述、API 契约、上下文和所选参考。在 Orca 中每个智能体都是 Orca worker；其他情况下，供应商匹配时是原生子智能体，否则使用 `oma agent spawn`。
5. 等待智能体完成的消息。在 Orca 中，协调者结束本轮，worker 汇报或提问时由 Orca 唤醒。只有宿主不发送消息时，才以逐渐加长的间隔查询 `oma agent status`。
6. 检查每个完成的任务：带有计划必需检查的回执，用于范围、密钥和角色检查的 `oma verify agent`，以及 API 契约。然后用 `oma run merge` 合并各个 worktree 中的工作（创建第一个 worktree 之前会询问你一次），由一个 QA 智能体审查合并后的结果（OWASP Top 10、性能、无障碍、代码质量）。`WARNING` 表示只有 MEDIUM 发现，视为通过。
7. 把 CRITICAL 和 HIGH 发现发回给代码的负责方。每个任务总共有 3 次尝试，首次尝试、重试和探索假设都计算在内；每项变更有 2 轮审查。原因不明时，**探索循环**会并行尝试两种方案并保留较好的一种。达到上限时，任务会报告为 `partial` 或 `failed`。
8. 收集所有 `result-{agentId}-{taskId}-{runId}-{sessionId}.md` 文件并编译最终报告。

`/work` 是持久化工作流：会话试图提前停止时会被送回继续工作，直到运行结束或你说“workflow done”。会话在 Orca 中运行时有哪些变化，参见[在 Orca 中](../core-concepts/parallel-execution.md#inside-orca)。

### 步骤 3：agent spawn，CLI 级别的智能体管理 {#step-3-agent-spawn-for-cli-level-agent-management}

`agent spawn` 命令是工作流内部调用的底层机制。你也可以直接使用：

```bash
oma agent spawn backend "Implement user auth API with JWT" 20260324-143000 -w ./api
```

**所有标志**（`oma agent spawn --help`）：

| 标志 | 说明 |
|:-----|:-----------|
| `--vendor <vendor>` | CLI 供应商覆盖（antigravity/claude/codex/cursor/opencode/qwen/grok/pi）。覆盖本次启动的模型解析。 |
| `-w, --workspace <path>` | 智能体的工作目录。省略或设为 `.` 时，使用该角色常用文件夹中第一个存在的，例如 `apps/web`；都不存在则使用当前目录。 |
| `--task-id <id>` | 将启动绑定到会话计划中的任务；默认使用智能体 ID。 |
| `--isolation worktree` | 为启动创建 Git worktree；默认不增加隔离。 |
| `--read-only` | 用于审查者：智能体不会更改任何文件，它的回答会保存为报告。 |
| `--resumed-from <run-id>` | 将重试关联到其前一次运行。 |
| `--fallback-vendors <vendors>` | 本次启动的回退供应商链，按顺序以逗号分隔。 |

**供应商解析顺序**（首次匹配优先）：

1. 命令行上的 `--vendor` 标志
2. `oma-config.yaml` 中此智能体的 `agents:` 覆盖项
3. 当前 `model_preset` 的智能体默认值

配置详情请参见[按智能体选择模型](./per-agent-models.md)。

**默认文件夹**：不带 `-w` 时，智能体会在其常用文件夹中第一个存在的文件夹里启动，例如前端智能体的 `apps/web` 或 `frontend`。其他文件夹请用 `-w` 指定。

**提示词解析：**`<prompt>` 参数可以是内联文本或文件路径。如果路径解析为现有文件，则读取其内容作为提示词。执行策略、结果契约以及仅该供应商需要的内容会自动追加到提示词中。

### 步骤 4：/review，QA 验证 {#step-4-review-for-qa-verification}

```text
/review
```

review 工作流运行完整 QA 流水线：

1. **确定范围**：从请求中获取范围（特定文件、功能分支、PR 或整个项目）。未指定范围时，审查当前未提交和分支的变更并说明该假设；只有在没有任何依据可确定范围时才询问。
2. **自动安全检查**：运行 `npm audit`、`bandit` 或等效工具。
3. **OWASP Top 10 手动审查**：注入、认证缺陷、敏感数据、访问控制、配置错误、不安全反序列化、有漏洞的组件、日志不足。
4. **性能分析**：N+1 查询、缺失索引、无界分页、内存泄漏、不必要的重新渲染、包大小。
5. **无障碍性**：WCAG 2.2 AA，包括语义 HTML、ARIA、键盘导航、颜色对比、焦点管理。
6. **代码质量**：命名、错误处理、测试覆盖率、TypeScript strict 模式、未使用的导入、async/await 模式。
7. **报告**：发现按 CRITICAL / HIGH / MEDIUM / LOW 分类，包含 `file:line`、描述和修复代码。

对于大范围，工作流委派给 QA 智能体子智能体。使用 `--fix` 选项时，进入修复-验证循环：启动领域智能体修复 CRITICAL/HIGH 问题，重新审查，最多 2 轮。

---

## 会话 ID 策略 {#session-id-strategy}

一个会话 ID 命名整次运行：包括它的决策、笔记、计划、智能体运行记录和报告。`/work`、`/ultrawork` 和 `/oma-mode` 采用以下第一条适用的规则：

1. 调用方传入的 ID。
2. 被中断运行的 ID，在压缩之后或新会话中继续时沿用。
3. OMA 钩子为当前对话工作流报告的 `sid`，例如 `2026-12-24_24b1HUqEpKUFGmAb`。
4. 没有钩子时，使用 `YYYYMMDD-HHmmss` 格式的新 ID，例如 `20260324-143052`。

如果另一个目标已经在该 `sid` 或新 ID 下存在计划或笔记（例如同一对话中的第二次 `/work`），本次运行会追加 `-2`，再之后是 `-3`。

会话 ID 用于：

- 命名记忆文件（`session-work-{sessionId}.md`、`task-board-{sessionId}.md`）
- 通过操作系统临时目录（macOS 上为 `$TMPDIR`，Linux 上通常为 `/tmp`，Windows 上为 `%TEMP%`）中的 PID 文件跟踪智能体进程：`subagent-{session-id}-{agent-id}.pid`
- 关联同一目录中的日志文件：`subagent-{session-id}-{agent-id}.log`
- 在 `.agents/results/parallel-{timestamp}/` 中分组结果

会话 ID 在 `/work` 的步骤 1 生成，并传递给所有启动的智能体。这确保单次运行的所有智能体、日志和 PID 文件都可以追溯到同一个会话。

---

## 每领域的工作区分配 {#workspace-assignment-per-domain}

每个智能体在隔离的工作区目录中启动，以防止文件冲突。分配遵循以下规则：

### 默认文件夹

不带 `-w`（或使用 `-w .`）时，CLI 使用以下文件夹中第一个存在的：

- **frontend：** `apps/web`、`apps/frontend`、`apps/client`、`packages/web`、`packages/frontend`、`frontend`、`web`、`client`
- **backend：** `apps/api`、`apps/backend`、`apps/server`、`packages/api`、`packages/backend`、`backend`、`api`、`server`
- **mobile：** `apps/mobile`、`apps/app`、`packages/mobile`、`mobile`、`app`

如果都不匹配，智能体在当前目录（`.`）运行。

### 显式覆盖 {#explicit-override}

始终可用：

```bash
oma agent spawn frontend "Build landing page" session-id -w ./packages/web-app
```

---

## 契约优先规则 {#contract-first-rule}

API 契约是智能体之间的同步机制。契约优先规则意味着：

1. **契约在实现开始前定义。** `/plan` 工作流产出 API 契约，保存到 `.agents/results/api-contracts/`（持久规范则保存到 `docs/plans/contracts/`）。

2. **每个智能体接收其相关契约作为上下文。** 当 `/work` 在步骤 2 启动智能体时，每个智能体获得“任务描述、API 契约、相关上下文”。

3. **契约定义接口边界。** 一个契约指定：
   - HTTP 方法和路径
   - 请求体 schema（含类型）
   - 响应体 schema（含类型）
   - 认证要求
   - 错误响应格式

4. **契约违反在合并前被捕获。** `/work` 的步骤 4 使用配置的代码智能提供商验证智能体之间的 API 契约对齐。

5. **QA 审查检查契约遵守。** QA 智能体的对齐审查（ultrawork 的 VERIFY 阶段）明确将实现与计划（包括 API 契约）进行对比。

没有契约，后端智能体可能返回 `{ "user_id": 1 }`，而前端智能体消费 `{ "userId": 1 }`。契约优先规则可以防止这类集成 bug。

---

## 合并关卡：4 个条件 {#merge-gates-4-conditions}

在任何多智能体工作被视为完成之前，必须满足四个条件：

### 1. 声明的检查成功 {#1-declared-checks-succeed}

每条验收标准都有相应的检查，并且计划声明的检查全部通过。只有任务的项目关卡要求时才包含构建；结果契约会记录实际的 argv 和退出码。

### 2. 测试通过 {#2-tests-pass}

计划列为检查的测试全部通过：可能被改动破坏的现有测试，以及针对新行为的新测试。`/work` 不会自行运行其他测试。QA 智能体在代码质量审查中审查测试覆盖率。

### 3. 仅修改计划中的文件 {#3-only-planned-files-modified}

智能体不得修改其分配范围之外的文件。验证步骤检查是否只有与智能体任务相关的文件被修改。这防止智能体在共享代码中产生意外副作用。

### 4. QA 审查通过 {#4-qa-review-clear}

QA 智能体审查中没有剩余的 CRITICAL 或 HIGH 发现。MEDIUM 和 LOW 发现可以记录为未来冲刺任务，但阻塞问题必须解决。

在 ultrawork 工作流中，这些转化为显式的**阶段关卡**（PLAN_GATE、IMPL_GATE、VERIFY_GATE、REFINE_GATE、SHIP_GATE），包含清单式的标准，全部通过才能继续。

---

## 启动示例 {#spawn-examples}

### 单智能体启动 {#single-agent-spawn}

```bash
# Spawn backend agent; the vendor comes from the resolution order above
oma agent spawn backend "Implement /api/users CRUD endpoint per API contract" 20260324-143000

# Spawn frontend agent with Claude, explicit workspace
oma agent spawn frontend "Build user dashboard with React" 20260324-143000 --vendor claude -w ./apps/web

# Spawn from a prompt file
oma agent spawn backend ./prompts/auth-api.md 20260324-143000 -w ./api
```

## 应避免的反模式 {#anti-patterns-to-avoid}

### 1. 机械批准计划 {#1-rubber-stamping-the-plan}

如果没有可用计划文件，`/work` 可以通过 `/plan` 内联创建计划。你会在任何智能体启动前看到内联计划，下一步扇出遵循该计划。对于大型多领域工作，提前运行 `/plan`，以便在任何智能体启动前获得 `docs/plans/work/` 中的持久跟踪器，并有空间细化分解。

### 2. 工作区重叠 {#2-overlapping-workspaces}

将两个智能体分配到同一工作区目录。这会导致文件冲突，一个智能体的变更覆盖另一个的变更。始终使用独立工作区目录。

### 3. 缺少 API 契约 {#3-missing-api-contracts}

在未定义契约的情况下启动后端和前端智能体。它们会对数据格式、字段名称和错误处理做出不兼容的假设。

### 4. 忽略 QA 发现 {#4-ignoring-qa-findings}

将 QA 审查视为可选。CRITICAL 和 HIGH 发现代表会在生产中暴露的真实问题。工作流通过循环直到没有阻塞问题来强制处理这些发现。

### 5. 手动协调文件 {#5-manual-file-coordination}

试图手动合并智能体输出，而不是让验证和 QA 流水线处理集成。自动化流水线会捕获手动审查遗漏的问题。

### 6. 过度并行化 {#6-over-parallelization}

在层 1 任务完成前运行层 2 任务。优先级层存在是因为靠后层级的任务通常依赖靠前层级的输出。工作流会自动强制层级排序。

### 7. 跳过验证 {#7-skipping-verification}

直接使用 `agent spawn` 而不在之后记录结果契约。运行任务固定的检查并完成结构化声明；参见[智能体结果与恢复](./agent-results-and-resume.md)。工作流的验证步骤会在结果复用前捕获失败的检查和范围漂移。

---

## 跨领域集成验证 {#cross-domain-integration-validation}

所有智能体完成各自任务后，必须验证跨领域集成：

1. **API 契约对齐**：配置的代码智能提供商验证后端实现匹配前端和移动端消费的契约。

2. **类型一致性**：跨领域共享的 TypeScript 类型、Python dataclass 或 Dart 模型必须使用一致的字段名称和类型。

3. **认证流程**：如果后端实现 JWT 认证，前端必须正确在 header 中发送 token，移动应用必须适当地存储和刷新 token。

4. **错误处理**：所有 API 的消费者必须处理文档化的错误响应。如果后端返回 `{ "error": "unauthorized", "code": 401 }`，所有客户端必须处理此格式。

5. **数据库 schema 对齐**：如果数据库智能体创建了迁移，后端 ORM 模型必须精确匹配 schema。

QA 智能体的对齐审查（ultrawork 的 VERIFY 阶段、work 的步骤 6）系统性地执行此跨领域验证。

---

## 完成标准 {#when-its-done}

多智能体项目在以下条件满足时完成：

- 所有优先级层的所有智能体都已成功完成。
- 每个完成的任务都通过了必需检查和 `oma verify agent`。
- QA 审查报告零 CRITICAL 和零 HIGH 发现。
- 跨领域 API 契约对齐已确认。
- 在各个 worktree 中工作后，计划的检查在合并后的结果上也通过。
- 最终报告已写入记忆并呈现给用户。

---

## 后续步骤 {#next-steps}

- 审计或恢复结果：[结果与恢复](./agent-results-and-resume.md)
- 出现失败：[故障排查](./troubleshooting.md)
- 为每个智能体固定供应商和模型：[按智能体选择模型](./per-agent-models.md)
- [计划](../getting-started/glossary.md#plan)和[持久化工作流](../getting-started/glossary.md#persistent-workflow)等术语：[术语表](../getting-started/glossary.md)
