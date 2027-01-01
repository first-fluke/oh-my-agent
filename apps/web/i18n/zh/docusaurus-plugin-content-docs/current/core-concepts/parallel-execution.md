---
title: 并行执行
description: 使用当前 CLI 语法、任务文件、内联模式、工作区隔离、模型与供应商解析、监控、会话 ID 和恢复模式并行运行多个 OMA 调度角色。
---

# 并行执行

oh-my-agent 会并行运行多个专业智能体。例如，后端、前端和移动端智能体可以分别处理应用的不同部分，由编排器通过持久化运行状态和回执协调。

---

## oma agent spawn：启动单个智能体 {#agentspawn-single-agent-spawning}

### 基本语法 {#basic-syntax}

```bash
oma agent spawn <agent-id> <prompt> <session-id> [options]
```

### 参数 {#parameters}

| 参数 | 必填 | 说明 |
|-----------|----------|-------------|
| `agent-id` | 是 | 规范调度角色：`architecture`、`design`、`qa`、`judge`、`pm`、`engineer`、`backend`、`frontend`、`mobile`、`db`、`debug`、`refactor`、`docs`、`tf-infra` 或 `explore` |
| `prompt` | 是 | 任务说明（带引号的字符串或提示文件路径） |
| `session-id` | 是 | 将处理同一功能的智能体归入同一组。格式为 `YYYYMMDD-HHmmss` 或任意唯一字符串。 |
| `options` | 否 | 参见下面的选项表 |

### 选项 {#options}

| 标志 | 短标志 | 说明 |
|------|-------|-------------|
| `--workspace <path>` | `-w` | 智能体的工作目录。智能体只能修改此目录内的文件。 |
| `--vendor <vendor>` | | 为这次启动覆盖 CLI 供应商（`antigravity`、`claude`、`codex`、`cursor`、`opencode`、`qwen`、`grok` 或 `pi`）。 |
| `--resumed-from <run-id>` |  | 将重试关联到之前有证据支持的运行。 |
| `--fallback-vendors <vendors>` |  | 主供应商无法运行时使用的、有序逗号分隔供应商回退列表。 |
| `--task-id <id>` |  | 将启动绑定到会话计划中的任务 ID。 |
| `--isolation <mode>` |  | `worktree` 会在临时 OMA 工作树目录下创建新的 Git 工作树。工作树会保留，智能体的改动尚未提交，你可以审查后提交并合并，或者丢弃。 |
| `--read-only` |  | 用于审查者：智能体不修改任何文件，其回答会保存为报告。 |
| `--edit-only` |  | 仅批准文件编辑，不做其他操作。智能体不执行命令，由父进程运行检查。不支持该模式的供应商会拒绝启动。 |
| `--model-id <id>` |  | 使用目标 CLI 所期望写法的指定模型运行。会替换本次启动已配置的方案，包括其 effort 与提供商路由。 |

`--read-only`、`--edit-only` 与两者都不传是启动的三个权限级别。两者都不传时，智能体会带上供应商的自动批准标志运行。

| 供应商 | `--edit-only` 传入参数 | 效果 |
|--------|------------------------|------|
| Claude Code | `--disallowedTools Bash --permission-mode acceptEdits` | 允许编辑，shell 不可用 |
| Grok | `--permission-mode acceptEdits --allow Edit --allow Write` | 允许编辑，shell 被拒绝 |
| Antigravity | `--mode accept-edits` | 允许编辑，shell 被拒绝 |
| Qwen Code | `--approval-mode auto-edit` | 允许编辑，shell 不可用。在不信任的文件夹中 Qwen 会重置该模式 |
| Kiro | `--trust-tools=fs_read,fs_write` | 允许编辑，shell 被拒绝 |
| Codex | `--sandbox workspace-write` | Codex 没有工具级规则：shell 在沙箱内运行，写入限于工作区，且网络关闭 |
| pi | `--exclude-tools bash,powershell` | 移除 shell 工具 |
| Cursor, OpenCode, Kilo, Kimi | （无） | 拒绝启动，除非 `vendors.<id>.edit_only_flag` 指定了限制 |

前六行已于 2026-11-16 在已安装的 CLI 上验证（Claude Code 2.1.325、Grok 1.0.77、agy 1.5.9、Qwen Code 0.27.1、kiro-cli 3.2.1、Codex 0.167.1）。Cursor 会被拒绝，因为无论是否带有 `--sandbox enabled`，其 shell 工具在没有 `--force` 时仍可运行。各供应商的用户级允许规则仍会在这些标志之外继续生效。

### 示例 {#examples}

```bash
# Spawn a backend agent with default vendor
oma agent spawn backend "Implement JWT authentication API with refresh tokens" session-01

# Spawn with workspace isolation
oma agent spawn backend "Auth API + DB migration" session-01 -w ./apps/api

# Override the CLI vendor for this specific spawn
oma agent spawn frontend "Build login form" session-01 --vendor claude -w ./apps/web

# Retry a run while preserving its evidence chain
oma agent spawn backend "Fix the payment gateway issue" session-01 --resumed-from run-123

# Use a prompt file instead of inline text
oma agent spawn backend ./prompts/auth-api.md session-01 -w ./apps/api

# Run inside an isolated git worktree (hypothesis spawn pattern)
oma agent spawn backend "Try a Drizzle-based rewrite" session-01 --isolation worktree

# Hand a task to a named vendor and model, with edits approved and nothing else
oma agent spawn docs ./prompts/translate-intro.md session-01 --vendor grok --model-id grok-4.7 --edit-only
```

---

## 使用后台进程并行启动 {#parallel-spawning-with-background-processes}

要同时运行多个智能体，可使用 shell 后台进程：

```bash
# Spawn 3 agents in parallel
oma agent spawn backend "Implement auth API" session-01 -w ./apps/api &
oma agent spawn frontend "Build login form" session-01 -w ./apps/web &
oma agent spawn mobile "Auth screens with biometrics" session-01 -w ./apps/mobile &
wait  # Block until all agents complete
```

`&` 会让每个智能体在后台运行。`wait` 会阻塞，直到所有后台进程完成。

### 工作区感知模式 {#workspace-aware-pattern}

并行运行智能体时始终分配独立工作区，以避免文件冲突：

```bash
# Full-stack parallel execution
oma agent spawn backend "JWT auth + DB migration" session-02 -w ./apps/api &
oma agent spawn frontend "Login + token refresh + dashboard" session-02 -w ./apps/web &
oma agent spawn mobile "Auth screens + offline token storage" session-02 -w ./apps/mobile &
wait

# After implementation, run QA (sequential; depends on implementation)
oma agent spawn qa "Review all implementations for security and accessibility" session-02 --read-only
```

---

## oma agent batch：工作列表每项一个会话 {#agentbatch-worklist}

当大量条目形态相同时（例如要翻译的文件或要迁移的模块），可使用批处理。每个条目是否完成由检查命令决定，而不是由智能体说了算。

```bash
oma agent batch <agent-id> <prompt-template> --items <file> --check "<command>" [options]
```

- `--items` 是每行一个条目的文件（`-` 表示从标准输入读取）。空行与 `#` 注释会被跳过，重复项会被去重。
- `--check` 是在条目完成时以 0 退出的命令。每个参数中的 `{item}` 会被替换为当前条目，命令不经过 shell 直接运行。
- `<prompt-template>` 是包含 `{item}` 的文件。每个会话都会收到渲染后的模板、检查命令以及检查当前的输出。

批处理会先对所有条目运行一次检查并跳过已通过的条目。剩余的每个条目在每次尝试时都会获得一个智能体会话，会话结束后由父进程再次运行检查。智能体正常退出本身不算完成，只有检查通过才算数。再次运行同一条命令即可继续批处理，因为检查会决定还剩哪些条目。

| 标志 | 说明 |
|------|------|
| `--vendor <vendor>` | 所有条目使用的 CLI 供应商 |
| `--fallback-vendors <vendors>` | 当前供应商连续失败时按顺序切换的备用供应商 |
| `--model-id <id>` | 主供应商使用的模型；备用供应商使用各自的配置 |
| `--edit-only` | 仅批准文件编辑，不做其他操作 |
| `--concurrency <count>` | 同时运行的会话数（默认 3） |
| `--max-attempts <count>` | 报告失败前每个条目的最大会话数（默认 2） |
| `--dry-run` | 运行检查并报告将要派发的条目 |
| `--session-id <id>`, `--workspace <path>`, `--timeout-seconds`, `--deadline` | 与 `oma agent spawn` 含义相同 |

供应商故障是指启动以 0 和 3 以外的退出码结束，表示供应商 CLI 本身失败（配额耗尽、认证失败、崩溃）。这不会消耗尝试次数。连续发生两次供应商故障后，批处理会切换到下一个备用供应商；如果没有备用供应商，它会停止并将剩余条目标记为 `not-run`，避免把剩余列表继续喂给已耗尽的供应商。

```bash
# Fix lint errors one file per session; rerun the same command to resume
oma agent batch frontend ./prompts/fix-lint.md \
  --items ./files-with-lint-errors.txt \
  --check "bunx biome check {item}" \
  --vendor antigravity --fallback-vendors grok,claude --edit-only
```

报告写入 `.agents/results/batch-<timestamp>/report.json`，每个条目对应一项：`already-passing`、`fixed`、`failed` 或 `not-run`。只要有任意条目为 `failed` 或 `not-run`，命令就会以 1 退出。

---

## 多 CLI 配置 {#multi-cli-configuration}

oh-my-agent 通过 `.agents/oma-config.yaml` 中的 `model_preset` 将每个智能体路由到适当的 CLI。选择正在使用的供应商对应的内置预设，也可以单独覆盖智能体。

### 配置示例 {#configuration-example}

```yaml
# .agents/oma-config.yaml
language: en
model_preset: mixed   # mixed: Claude for coordination, Codex for implementation/explore

# Override specific agents on top of the preset
agents:
  frontend: { model: anthropic/claude-sonnet-5-6 }
  backend:  { model: openai/gpt-6.1-terra, effort: high }
```

内置预设：`auto`、`free`、`antigravity`、`claude`、`codex`、`qwen`、`cursor`、`kiro` 和 `mixed`。详情参见[按智能体选择模型](../guide/per-agent-models.md)。

### 供应商解析 {#vendor-resolution}

`oma agent spawn` 确定使用哪个 CLI 时，按以下优先级处理：

| 优先级 | 来源 | 示例 |
|---------|------|---------|
| 1（最高） | `--vendor` 标志 | `oma agent spawn backend "task" session-01 --vendor claude` |
| 2 | `oma-config.yaml` 中的 `agents:` 覆盖项 | `agents: { backend: { model: openai/gpt-6.1-terra } }` |
| 3 | 当前 `model_preset` 的智能体默认值 | 针对智能体角色查询预设 |

`--vendor` 标志始终优先。如果没有提供该标志，系统会依次检查 `agents:` 覆盖项、预设默认值，再检查配置的回退 CLI。使用 `model_preset: auto` 时，由当前运行时的原生设置提供模型。

---

## 在 Orca 中 {#inside-orca}

在 [Orca](https://github.com/stablyai/orca) 中，oma 保留一次运行的内容（角色、计划、审查与 judge 规则、证据回执），由 Orca 运行 worker。环境中有 `ORCA_CLI_COMMAND` 或 `ORCA_TERMINAL_HANDLE` 的会话即视为 Orca 会话，Orca 会为它启动的每个智能体设置这两个变量。没有任何 oma 配置键用来选择这条路径。

| 项目 | Orca 之外 | Orca 之中 |
|---|---|---|
| 调度 | 供应商匹配时使用原生子智能体，否则使用 `oma agent spawn` | 每个智能体都是一个 Orca worker：`orca orchestration worker-start --agent <vendor>`，配置固定了模型时带上 `--model` 和 `--effort`。Orca 已安装的任何供应商都可以运行角色 |
| 任务状态 | `task-board-*.md` 和 `progress-*.md` 文件 | 用 `orca orchestration task-create --deps` 创建的 Orca Task |
| 等待 | 完成通知，或轮询 `oma agent status` 和进度文件 | 协调者结束本轮；worker 发送 `worker_done` 或提问时，Orca 会唤醒它。不轮询 |
| 过早停止 | Stop 钩子让持久化工作流继续工作 | Stop 钩子不介入，因为它看不到这些 worker。如果协调者停得太早，请让它继续 |
| 证据 | `oma agent begin`/`verify`/`finish` 回执 | 不变。每个 worker 自己运行这些命令，回执记录该 worker 的供应商 |
| 只读审查者 | `oma agent spawn --read-only` | 仅靠指令：worker 的 spec 写明“do not edit files” |
| 成本和时间上限 | `session.quota_cap`、`session.execution` | 不适用。两者都只统计 `oma agent spawn` 运行 |
| 定时任务 | `oma schedule` | `orca automations`；`oma schedule` 会打印一条指向它的提示 |

在 Orca 中仍有两种情况使用 `oma agent spawn`：`oma agent batch` 工作列表，以及 `model_preset: free` 下的智能体，因为 FreeLLMAPI 路由只存在于 spawn 路径中。

智能体在运行时从 `orca skills get orchestration` 读取 worker 流程，因此会跟随已安装的 Orca 版本。规则本身位于 `.agents/skills/_shared/core/dispatch.md`。

---

## 供应商特定的启动方式 {#vendor-specific-spawn-methods}

启动机制取决于 IDE 或 CLI：

| 供应商 | 智能体启动方式 | 结果处理 |
|--------|----------------|---------|
| **Claude Code** | 同供应商任务使用带有 `.claude/agents/{name}.md` 的 Agent 工具；跨供应商任务回退到 `oma agent spawn`。 | 每个智能体一条通知 |
| **Codex CLI** | 同供应商任务使用 `.codex/agents/{name}.toml` 中的原生自定义智能体；跨供应商任务回退到 `oma agent spawn`。 | JSON 输出 |
| **Antigravity CLI/IDE** | 通过 `agy` 运行时使用 `oma agent spawn`；不要求自定义原生子智能体。 | 持久化回执和结果文件轮询 |
| **Cursor** | 在可用时使用生成的 Cursor 集成，否则使用 `oma agent spawn`。 | 轮询结果文件 |
| **OpenCode / pi** | 选中时使用进程内扩展桥；跨供应商工作使用 `oma agent spawn`。 | 轮询结果文件 |
| **CLI 回退** | `oma agent spawn {agent} {prompt} {session} -w {workspace}` | 有证据支持的结果轮询 |

在 Claude Code 中运行时，工作流直接使用 `Agent` 工具：

```text
Agent(subagent_type="backend-engineer", prompt="...", run_in_background=true)
Agent(subagent_type="frontend-engineer", prompt="...", run_in_background=true)
```

同一消息中的多次 Agent 工具调用会真正并行执行，不会按顺序等待。

所有供应商都遵循相同的调度规则：

1. 从 `.agents/oma-config.yaml` 解析 `target_vendor_for_agent`
2. 如果它与当前运行时供应商相同，使用该供应商的原生智能体文件
3. 如果不同，仅对该智能体使用 `oma agent spawn`

---

## 监控智能体 {#monitoring-agents}

### 检查单个智能体状态 {#checking-individual-agent-status}

```bash
oma agent status <session-id> <agent-id>
```

输出 `{agent-id}:{status}`，例如 `backend:running`。

---

## 会话 ID 策略 {#session-id-strategy}

会话 ID 将处理同一功能的智能体归入一组。建议：

- **每个功能使用一个会话**：处理“用户身份验证”的所有智能体共用 `session-auth-01`
- **格式**：使用描述性 ID，例如 `session-auth-01`、`session-payment-v2`、`20260324-143000`
- **自动生成**：`/work` 使用钩子的 `sid`，没有钩子时生成 `YYYYMMDD-HHmmss` 格式的 ID
- **迭代复用**：使用相同会话 ID 重新启动需要改进的智能体

会话 ID 决定：

- 智能体读写哪些运行范围内的记忆文件（`progress-{agentId}-{taskId}-{runId}-{sessionId}.md`、`result-{agentId}-{taskId}-{runId}-{sessionId}.md`）
- 最终报告如何归组结果

---

## 并行执行技巧 {#tips-for-parallel-execution}

### 应该做 {#do}

1. **先锁定 API 契约**。启动实现智能体前运行 `/plan`，让前端和后端智能体对端点、请求与响应模式以及错误格式达成一致。

2. **每个功能使用一个会话 ID**。这样可以让智能体输出归在一起。

3. **分配独立工作区**。始终使用 `-w` 隔离智能体：
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   ```

4. **主动监控**。查看 `oma agent status`，尽早发现问题。未被及时发现的失败智能体会浪费回合。

5. **实现完成后运行 QA**。所有实现智能体结束后按顺序启动 QA 智能体：
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   wait
   oma agent spawn qa "Review all changes" session-01 --read-only
   ```

6. **通过重新启动进行迭代**。如果智能体输出需要改进，带上原始任务和修正上下文重新启动。不要创建新会话。

7. **不确定时从 `/oma-mode` 开始**。它会根据你的目标选定路由。想要由 PM 主导、并对整体结果做一轮 QA 的流程时，选 `/work`。

### 不应该做 {#do-not}

1. **不要让两个智能体修改相同的文件。** 它们会互相覆盖。给每个智能体分配各自的文件，或者独立的 worktree：单次启动用 `--isolation worktree`，计划中的任务用 [`oma run worktrees` 和 `oma run merge`](../cli-interfaces/commands.md#run-worktrees)。

2. **不要同时运行超过 3 个智能体**。更多并发不一定更快。每个智能体都需要内存和 CPU，默认值 3 适合大多数系统。

3. **不要跳过计划步骤**。没有计划就启动智能体，会导致实现错位，例如前端和后端使用不同的 API 形状。

4. **不要忽略失败的智能体**。失败智能体的工作不完整。检查其结构化声明或运行范围内的结果文件，修正提示后重新启动。

5. **不要为相关工作混用会话 ID**。如果后端和前端处理同一功能，必须共用会话 ID，以便编排器协调。

---

## 端到端示例 {#end-to-end-example}

一个用户身份验证功能的完整并行执行工作流：

```bash
# Step 1: Plan the feature
# (In your AI IDE, run /plan or describe the feature)
# This creates .agents/results/plan-{sessionId}.json with task breakdown

# Step 2: Spawn implementation agents in parallel
oma agent spawn backend "Implement JWT auth API with registration, login, refresh, and logout endpoints. Use Argon2id for password hashing. Follow the API contract in .agents/results/api-contracts/" session-auth-01 -w ./apps/api &
oma agent spawn frontend "Build login and registration forms with email validation, password strength indicator, and error handling. Use the API contract for endpoint integration." session-auth-01 -w ./apps/web &
oma agent spawn mobile "Create auth screens (login, register, forgot password) with biometric login support and secure token storage." session-auth-01 -w ./apps/mobile &

# Step 3: Wait for all implementation agents
# (monitor them from a second terminal; see the block below)
wait

# Step 4: Run QA review
oma agent spawn qa "Review all auth implementations across backend, frontend, and mobile for OWASP Top 10 compliance, accessibility, and cross-domain consistency." session-auth-01 --read-only

# Step 5: If QA finds issues, re-spawn specific agents with fixes
oma agent spawn backend "Fix: QA found missing rate limiting on login endpoint and SQL injection risk in user search. Apply fixes per QA report." session-auth-01 -w ./apps/api

# Step 6: Re-run QA to verify fixes
oma agent spawn qa "Re-review backend auth after fixes." session-auth-01 --read-only
```

---

## 另请参阅 {#see-also}

- [智能体结果与恢复](../guide/agent-results-and-resume.md)：运行回执、声明和 `oma agent resume`
- [多智能体项目指南](../guide/multi-agent-project.md)
- [按智能体选择模型](../guide/per-agent-models.md)
- [/work 工作流](./workflows.md#work)
- [CLI 命令参考](../cli-interfaces/commands.md)
