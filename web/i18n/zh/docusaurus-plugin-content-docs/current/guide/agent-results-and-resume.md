---
title: "指南：Agent 结果与恢复"
sidebar_label: 结果与恢复
description: 使用可验证的声明记录 agent 工作，了解自动复检、恢复被修改的交付文件以及恢复未完成的会话。
---

# Agent 结果与恢复

OMA 将 agent 的结果视为一份证据记录，而不仅仅是进程退出码。运行记录保存任务和会话 ID、工作树哈希、检查回执、变更文件、未决项（`unresolved`）、备注（`notes`）以及交付文件的哈希。

原生 agent 可直接使用这一生命周期。工作流和 `oma agent spawn` 会创建相同的记录，并将最终收尾交给父进程。术语定义请参见词汇表中的[运行记录与声明](../getting-started/glossary.md#run-record-and-claim)、[复检](../getting-started/glossary.md#recheck)与[计划](../getting-started/glossary.md#plan)。

## 任务未被接受时 {#when-a-task-is-not-accepted}

先运行 `oma agent resume SESSION_ID --dry-run`。该命令不执行任何操作，不修改任何文件，只为会话中的每个任务给出状态和原因。根据输出决定下一步：

| 状态与原因 | 含义 | 下一步 |
| --- | --- | --- |
| `ready`, `due: "recheck"` | 有检查尚未运行、检查运行后文件或依赖项发生了变化，或仅在某个智能体的会话中失败 | 运行 `oma agent resume SESSION_ID --no-agents`。OMA 会运行检查，全部通过则声明保持有效 |
| `ready`, `TASK goes first, because its last run has left FILE changed` | 另一个任务尚未完成，并且修改了本任务交付的文件 | 运行 `oma agent resume SESSION_ID`。它会先为那个任务启动 agent；当新声明列出该文件后，本任务就会重新生效 |
| `ready`, `due: "agent"` | 工作尚未完成：检查失败、`unresolved` 列出了未决项，或 agent 出错退出 | 自行修复，或运行 `oma agent resume SESSION_ID` 启动 agent |
| `ready` or `blocked`, `... If something else than the files is the reason, ...` | 某项检查失败，且此后没有任何改动。可能是工作有误，但也可能是沙箱、登录过期或服务中断导致的 | 如果不是工作的问题，先解决原因，然后[重新运行该检查](#run-a-failed-check-again---rerun-failed)：`oma agent resume SESSION_ID --no-agents --rerun-failed` |
| `blocked`, `A current contract with retry_policy=safe is required ...` | 工作尚未完成，但由于策略为 `manual`（默认），OMA 不能启动 agent。原因的后半部分会指出具体问题 | 自行修复，或开始一次新的运行 |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... a delivered file is not what was claimed` | 检查通过，但某个交付文件已被修改，且后续没有任何声明以当前内容列出它 | [恢复文件或声明其新内容](#restore-a-changed-delivered-file) |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... its claim does not hold` | 检查通过，但声明缺少必需的决策、字段或交付文件 | 用修正后的声明开始一次新的运行 |
| `blocked`, `A dependency is blocked, failed or still running` | 该任务正在等待另一个任务 | 先解决那个任务 |
| `blocked`, `TASK has to be settled first, because ...` | 那个任务修改了本任务交付的文件。它尚未完成，且 OMA 不能为它启动 agent | [先解决那个任务](#files-that-several-tasks-write)。仅当没人继续该任务时才恢复文件 |
| `blocked`, `Attempt limit reached` | 计划的尝试次数已用完，无法开始新的运行 | 自行修复 |
| `running`，但没有人在执行它 | 原生运行尚未结束 | 用 `partial` 或 `failed` 声明结束该运行 |

**自行修复时**，修改文件后运行 `oma agent resume SESSION_ID --no-agents`。因为文件发生变化，OMA 会重新运行检查；检查通过后原声明继续有效。这不需要新声明、新运行或额外尝试次数，在 `retry_policy: "manual"` 下同样有效。

**重新运行失败的检查**适用于文件本身没有问题，但因其他原因失败的情况，例如无网络沙箱或服务中断。先解决该问题，然后运行 `oma agent resume SESSION_ID --no-agents --rerun-failed`。这同样不需要新声明、新运行或新的尝试次数。

**开始新的运行**适用于以上两种方式都无法解决的情况。已结束的运行会保留其声明。因此，当未决项已解决或原本只是备注（这次请写入 `notes`），或缺少必需决策时，需要开始新的运行。

只有带计划的会话才能恢复。没有计划时，原因会出现在 `finish` 输出的 `unresolved` 字段中。

## 生命周期一览

| 步骤 | 命令 | 记录内容 | 需保留 |
| --- | --- | --- | --- |
| 1. 契约 | 编辑 `.agents/results/plan-SESSION_ID.json` | 任务的 `acceptance_criteria` 和 `required_checks` | 会话 ID、任务 ID |
| 2. 开始 | `oma agent begin AGENT TASK SESSION_ID --workspace .` | 状态为 `running` 的运行记录 | `runId`, `claimPath` |
| 3. 上下文（可选） | `oma agent context AGENT --difficulty Medium` | 无 | 提示词上下文 |
| 4. 验证 | `oma agent verify RUN_ID --required` | 每项检查一条回执（stdout 仅输出 JSON，检查输出到 stderr） | 退出码 |
| 5. 声明 | 将 JSON 写入 `claimPath` | 声明文件 | 无 |
| 6. 结束 | `oma agent finish RUN_ID CLAIM_PATH` | 声明、OMA 运行的缺失或过期检查以及最终状态 | `status` |
| 7. 恢复 | `oma agent resume SESSION_ID --dry-run`、`--no-agents` 或不带选项 | `--dry-run` 不写入；否则写入进度报告与判定结果 | 每个任务的状态 |

`oma agent spawn` 会代为执行第 2 步和第 6 步：父进程启动运行，并在子进程退出时完成收尾（包括复检）。

```mermaid
flowchart TD
  plan["Task contract in plan-SESSION_ID.json"] --> begin["oma agent begin, or spawn"]
  begin --> running(["running"])
  running -->|"oma agent verify"| running
  running --> claim["Claim written at claimPath"]
  claim --> finish["oma agent finish, or the spawning parent"]
  finish -->|"claim says partial, open points, missing decisions, invalid claim"| partial(["partial"])
  finish -->|"claim says blocked"| blocked(["blocked"])
  finish -->|"claim says failed, non-zero exit, failed check on current files, changed contract"| failed(["failed"])
  finish -->|"claim completed, all checks passed and nothing changed"| completed(["completed"])
  finish -->|"claim completed, check missing or files changed"| recheck["OMA runs missing or outdated checks"]
  recheck -->|"all pass"| completed
  recheck -->|"a check fails"| failed
```

声明也可以直接报告 `partial`、`blocked` 或 `failed`。`finish` 绝不会提升声明状态，非零退出码会让任何运行变为 `failed`。使用 `--no-recheck` 时，没有任何回执的运行会以 `partial` 结束；有回执的运行若缺少固定检查、检查失败或早于输入变更，则会以 `failed` 结束。声明的 `inputs` 之外的变更会使其保持 `completed`，并附带 `Nobody has checked this` 提示。

## 启动原生运行 {#start-a-native-run}

先在 `.agents/results/plan-SESSION_ID.json` 中定义任务及其 `acceptance_criteria` 和 `required_checks`：

```json
{
  "tasks": [
    {
      "id": "docs",
      "agent": "docs",
      "task": "Review README.md and write a short report",
      "workspace": ".",
      "inputs": ["README.md"],
      "acceptance_criteria": [
        { "id": "diff-clean", "description": "README.md has no whitespace errors" }
      ],
      "required_checks": [
        { "id": "whitespace", "criteria": ["diff-clean"], "command": ["git", "diff", "--check", "--", "README.md"], "cwd": "." }
      ],
      "retry_policy": "manual"
    }
  ]
}
```

将任务、标准和检查替换为项目真实的验收契约。可选字段 `inputs` 将哈希范围缩小到声明的项目相对文件或目录。请列出检查读取的所有内容，包括测试、配置和依赖文件。如果不确定，省略 `inputs` 即可覆盖整棵工作树。声明目录内被 Git 忽略的文件（如 `__pycache__`）不计入变更，除非 Git 忽略了该目录中的全部内容。如果检查依赖某个被忽略的文件或目录，请显式声明它。

在项目根目录启动运行：

```bash
oma agent begin docs docs demo-1 --workspace .
```

该命令输出包含生成 UUID `runId` 和 `claimPath` 的 JSON：

```json
{
  "schemaVersion": 1,
  "runId": "492b44a0-e5db-47e9-b9b3-47f673a333d0",
  "sequence": 1,
  "taskId": "docs",
  "sessionId": "demo-1",
  "status": "running",
  "claimPath": "…/agent-runs/492b44a0-e5db-47e9-b9b3-47f673a333d0.claim.json",
  …
}
```

`begin` 会在 `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` 下创建运行记录并保存任务契约快照。如果之前已有运行处理过同一任务，`begin` 会在 stderr 输出上次遗留的待办内容。

## 加载上下文并执行任务

编辑前加载由依赖图选出的参考资料：

```bash
oma agent context docs --difficulty Medium
```

难度必须为 `Simple`、`Medium` 或 `Complex`。如果没有基于图的上下文，请修正任务定义或改用项目文档规定的原生搜索方式，不要伪造回执。

在 `begin` 记录的工作目录中执行任务。运行期间不要修改会话计划。若验收标准或必需检查有变，请在新会话 ID 下更新计划并重新开始运行。

## 记录验证

运行固定到验收契约的所有检查：

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 --required
```

`verify` 在 stdout 上仅输出 JSON：`--required` 和 `--affected` 输出回执数组，`-- <command>` 输出单条回执。检查自身的输出发送到 stderr，因此可以直接执行 `oma agent verify RUN_ID --required | jq`。

```json
[
  {
    "command": ["git", "diff", "--check", "--", "README.md"],
    "cwd": "…/proj",
    "checkId": "whitespace",
    "startedAt": "2026-12-26T18:38:39.054Z",
    "finishedAt": "2026-12-26T18:38:39.500Z",
    "exitCode": 0,
    "before": "ce140e65…",
    "after": "ce140e65…",
    "tree": {
      "before": "3a3f0841…",
      "after": "3a3f0841…"
    },
    "alone": true,
    "place": "claude"
  }
]
```

`place` 标明该检查是在哪个智能体的会话中运行的，并附带其沙箱标识，例如 `codex (CODEX_SANDBOX_NETWORK_DISABLED)`。你在自己的终端中运行检查所生成的回执没有 `place`。

你也可以记录任意单条命令：

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 -- git diff --check -- README.md
```

只有当命令和目录与固定检查完全匹配时，才计入验收标准。即使所有固定检查都通过，只要另一条命令在当前文件上失败，OMA 仍会拒绝声明。

仅当依赖图对这些路径有完整测试选择时才使用 `--affected PATH...`。同一运行中的检查按顺序执行。非零退出码视为检查失败。如果在检查期间或之后有文件变化，OMA 会在接受声明前重新运行该检查。

## 编写并完成声明

对于涉及架构、API 或迁移决策、且后续工作依赖该决策的任务，请在派发前声明 `required_decisions`：

```json
"required_decisions": [
  {
    "subject": "db.migration-strategy",
    "description": "Choose the compatibility window and rollback strategy for the account migration."
  }
]
```

遵循已有决策的任务可省略此字段。可通过 `oma state decisions list --agent db-engineer --json` 查看建议主题。

编写声明文件：

```json
{
  "status": "completed",
  "changedFiles": ["README.md"],
  "unresolved": [],
  "notes": ["src/app.js had an unrelated warning on main"],
  "artifacts": [".agents/results/report.md"]
}
```

- `status` 取值为 `completed`、`partial`、`blocked` 或 `failed`。
- `changedFiles` 列出你修改、移动或删除的每个文件。OMA 会记录它们的哈希，以便后续判断哪次运行对[多个任务共同写入的文件](#files-that-several-tasks-write)负责。
- `unresolved` 列出任务尚未满足的部分，例如未达成的标准或对自身工作的疑虑。只要 `unresolved` 非空就会阻塞声明，此时请声明 `partial`。
- `notes` 列出需要人知晓的其他信息，例如 `main` 上原有的失败或非本人修改。备注不会阻塞声明，`finish`、`resume` 和 `spawn` 都会显示它们。
- 如果必需检查无法运行，或仅因你所处的工作环境（无网络、缺少工具、未登录）而失败，请声明 `completed` 并在 `notes` 中说明。OMA 会自行运行该检查。若 `finish` 在同一个沙箱中运行，检查在那里同样会失败，本次运行暂时以 `failed` 结束。下一次[在另一处](#run-a-failed-check-again---rerun-failed)做出判定时会再运行一次。因工作本身导致的检查失败不属于此类情况。
- `artifacts` 以项目根目录相对路径列出普通文件。`finish` 会在运行记录旁保存每个不超过 10 MB 的交付文件副本。
- 仅在无可执行检查的评审中使用 `verificationSkipped`，它不能覆盖失败的检查。

将实质性决策写入可选的 `decisions` 数组：

```json
"decisions": [
  {
    "subject": "db.migration-strategy",
    "decision": "Use an expand-and-contract migration; retain the old column for one release.",
    "rationale": "Both deployed app versions must work during the rollout; rollback switches reads to the retained column.",
    "alternatives": ["Replace the column during a maintenance window"],
    "evidence": ["docs/account-migration.md"]
  }
]
```

缺少必需决策时，即使检查通过结果仍为 `partial`。其他任务或尝试中的决策不计入。

写好声明后结束原生运行：

```bash
oma agent finish 492b44a0-e5db-47e9-b9b3-47f673a333d0 …/agent-runs/492b44a0-e5db-47e9-b9b3-47f673a333d0.claim.json
```

可以使用 `begin` 输出的 `claimPath`，也可以使用运行期间新写入的其他文件名。`finish` 会拒绝以下两类文件并保持运行处于打开状态：

- 在运行开始前写入的文件；
- 另一次运行的 `claimPath`。

`finish` 会先记录声明，再运行缺失或过期的固定检查。如果超时中断了 `finish`，声明仍保存在记录中，下一次 `oma agent resume` 会从此处继续。OMA 运行这些检查期间，`oma agent status` 显示 `running`。当同一目录中有另一运行正在工作时，`finish` 会将 `inputs` 之外的变更留给下次 `resume`；此时本次运行可能以 `completed` 结束，而 `resume` 仍会返回 `ready`。

`finish` 输出运行记录，包含 `checksRun`（OMA 自行运行的检查数）和 `changed`（自声明检查以来变更的文件）。此类检查的回执带有 `"recheck": true`，记录中的 `recheck` 字段说明 OMA 接受声明的时间、原因和变更文件：

```json
{
  "runId": "42b5fa40-9d97-42f7-b63a-545de559b407",
  "status": "completed",
  "checks": [
    {
      "checkId": "whitespace",
      "exitCode": 0,
      "recheck": true,
      …
    }
  ],
  "notes": ["Could not run git diff in this sandbox"],
  "recheck": {
    "at": "2026-12-26T18:09:59.900Z",
    "because": "whitespace has not run",
    "changed": [],
    "after": "ce140e65…"
  },
  "checksRun": 1,
  "changed": []
}
```

仅当运行以 `completed` 结束时，`finish` 才以退出码 `0` 退出。

`finish` 拒绝结束由 `oma agent spawn` 启动的托管运行，该运行由父进程负责收尾。

## spawn 与原生运行的行为差异

`oma agent spawn` 会创建运行，将运行标识与声明说明注入子进程提示词，捕获子进程退出码，并在子进程退出时运行缺失或过期的固定检查。只读子进程在最后一条消息末尾输出一行 `OMA_RESULT_JSON: {...}`，父进程保存该行并将剩余内容保存为 `.agents/results/` 下的报告。被启动的 agent 失败时，其输出末尾保存在运行记录旁的 `RUN_ID.output.txt` 中。

`.agents/results/` 中的可读报告和 `.agents/state/memories/` 中的笔记便于人跟踪进度。用于复用和恢复判定的依据是 `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` 下的运行记录。在你自行启动的 Codex 会话中，请参见 [Codex 权限](./codex-permissions.md)以允许 agent 写入 `.agents/`。

## 检查与恢复会话

先在不执行任何操作的情况下查看 OMA 的判定：

```bash
oma agent resume demo-1 --dry-run
```

每个任务会被归类为 `reused`、`ready`、`running` 或 `blocked`。实际运行之后，`resume` 还会返回 `completed`（刚刚被接受）和 `failed`（新 agent 同样未提供有效证据）。对于 `ready` 任务，`due` 指明它在等待 `recheck` 还是 `agent`：

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "ready",
      "checksRun": 0,
      "changed": ["src/app.js"],
      "notes": ["src/app.js had an unrelated warning on main"],
      "reason": "A recheck is due, because src/app.js changed after whitespace ran",
      "due": "recheck",
      …
    }
  ],
  "checksRun": 0,
  "ok": false
}
```

```mermaid
flowchart TD
  task["Plan task and its latest run"] --> live{"Latest run still running, with a live or unknown process?"}
  live -->|yes| running(["running"])
  live -->|no| parent{"A dependency blocked, failed or running?"}
  parent -->|yes| blocked(["blocked"])
  parent -->|no| work{"Agent has run, ended without an error and left no open point, contract unchanged?"}
  work -->|no| safe{"retry_policy safe, replayable prompt and agent, attempts left?"}
  work -->|yes| claim{"Claim valid, says completed, and has the required decisions?"}
  claim -->|no| covered{"Every check passed, and nothing changed that they cover?"}
  covered -->|"yes: WORKFLOW_EVIDENCE_FAILURE"| blocked
  covered -->|no| safe
  claim -->|yes| stale{"Pinned check missing, failed only at another place, or a file or a dependency changed since it ran?"}
  stale -->|yes| recheck["ready (due: recheck)"]
  recheck -->|"resume runs checks: one fails"| safe
  recheck -->|"resume runs checks: all pass"| files{"Every delivered file as claimed, or named as it is now by a later accepted claim?"}
  stale -->|no| passed{"Did every check pass?"}
  passed -->|no| safe
  passed -->|yes| files
  files -->|no| unfinished{"Left like that by the last run of an unfinished task?"}
  unfinished -->|"no: WORKFLOW_EVIDENCE_FAILURE"| blocked
  unfinished -->|"yes, but a person has to settle that task"| blocked
  unfinished -->|"yes, and that task can go on"| waits(["ready (due: recheck): that task goes first"])
  files -->|yes| accepted(["completed after a recheck, otherwise reused"])
  safe -->|yes| ready(["ready (due: agent)"])
  safe -->|no| blocked
```

`resume` 的关键规则：

- **复检不需要 `retry_policy: "safe"`，也不消耗尝试次数。** 多个任务共享的检查在同一文件状态下只运行一次。
- **触发复检的条件：** 固定检查尚未运行、仅在另一处失败、声明的输入发生变化、工作树中的其他文件发生变化，或父任务产生了新的 agent 结果。通过自身复检的父任务视为最新。OMA 自己写入的文件以及检查每次运行都会重写的文件（如报告）不计入变更。
- **最终检查轮次：** 最后一个 agent 结束后，OMA 会对文件有变更的任务再执行一轮复检，然后不再运行检查并再次审视状态。只有仍然失败、文件持续变化或交付文件被改动且无后续声明列出的任务才会变为 `blocked`。
- **多个任务共同写入的文件：** 当后续被接受的声明以当前内容列出某个交付文件（如 changelog）时，该文件不视为变更。如果未完成的任务留下了改动，该任务会先运行。详见[下文](#files-that-several-tasks-write)。
- **自动重跑 agent** 需要 `retry_policy: "safe"`、可重放的提示词和 agent 以及剩余尝试次数。默认策略为 `manual`。计划的 `max_attempts` 默认为 `3`（含首次尝试）；`--max-attempts` 只能调低，不能调高。
- **退出码：** 仅当所有任务均被接受时 `resume` 才返回 `0`。`--dry-run` 始终返回 `0`。

### 只复检不启动 agent（`--no-agents`）

早晨想确认夜间工作是否仍然有效时，运行：

```bash
oma agent resume demo-1 --no-agents
```

即使已超过会话时限，`--no-agents` 仍会运行所有待执行的复检并判定每个任务，但不启动任何 agent：

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "completed",
      "checksRun": 1,
      "changed": ["src/app.js"],
      "notes": ["src/app.js had an unrelated warning on main"],
      "reason": "Accepted after a recheck, because src/app.js changed after whitespace ran",
      …
    }
  ],
  "checksRun": 1,
  "ok": true
}
```

若要按依赖顺序同时运行 `ready`（`due: "agent"`）任务：

```bash
oma agent resume demo-1
oma agent resume demo-1 --max-attempts 2
```

OMA 会向 `~/.oma/u/<profile>/projects/<project-hash>/agent-resume/` 写入进度报告，并持有会话租约以防两个协调器同时恢复同一会话。`resume` 开启的是新尝试，不会恢复中断的模型对话。恢复前请先用 `partial` 或 `failed` 声明结束中断的原生运行。

### 重新运行失败的检查（`--rerun-failed`） {#run-a-failed-check-again---rerun-failed}

即使文件完全正确，检查也可能失败：智能体的沙箱没有网络、缺少某个工具、登录已过期，或某个服务当时不可用。这种情况下修改文件无济于事。

最常见的情况由 OMA 自行处理。在智能体会话中失败的检查，会在有人于另一处做出判定时再运行一次：例如当你在自己的终端运行 `resume` 时，或当派生智能体的父进程结束本次运行时。

```json
{
  "taskId": "docs",
  "status": "ready",
  "reason": "A recheck is due, because net failed with exit code 1 in the session of codex (CODEX_SANDBOX_NETWORK_DISABLED). OMA runs net once more here",
  "due": "recheck",
  …
}
```

在同一处，检查不会再次运行。在任何智能体之外发生的失败在所有地方都是最终结论，旧版本记录的失败也是如此。因此，真正有问题的检查在每处最多只会失败一次，而通过的检查在任何地方都有效。

在所有其他情况下，请先解决原因，再要求重新运行检查：

```bash
oma agent resume demo-1 --no-agents --rerun-failed
```

随后 OMA 会重新运行所有声明中失败的检查，不论它们最初在哪里失败。若检查通过，声明继续有效，记录也会注明这是有人主动要求的。加上 `--dry-run` 可先查看会重新运行哪些检查。该选项不能与 `--no-recheck` 同时使用。

位置名称来自命令所处的环境。以下环境变量表示处于沙箱中：

| 智能体 | 环境变量 |
| --- | --- |
| Codex | `CODEX_SANDBOX`（仅 macOS）、`CODEX_SANDBOX_NETWORK_DISABLED` |
| Claude Code | `SANDBOX_RUNTIME` |
| Cursor | `CURSOR_SANDBOX` |
| Qwen Code | `SANDBOX` |

如果没有这类变量，沙箱内外对 OMA 而言属于同一处。此时请使用 `--rerun-failed`。OMA 绝不会因为位置原因而接受某项声明。

### 跳过自动复检（`--no-recheck`）

复检以调用 `finish`、`resume` 或 `spawn` 的主体权限在 agent 编写的代码上执行。`oma agent spawn` 的父进程会在 agent 沙箱外运行复检；原生 agent 自行调用 `finish` 时则在沙箱内运行。请只固定可安全重复执行的检查。

不希望 OMA 自动执行检查时，向 `finish`、`resume` 或 `spawn` 传入 `--no-recheck`：

```bash
oma agent resume demo-1 --no-agents --no-recheck
```

使用 `--no-recheck` 时，仅根据声明的 `inputs` 判断证据是否有效，并在原因中列出 `inputs` 之外无人检查过的变更文件：

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "reused",
      "checksRun": 0,
      "changed": ["src/app.js"],
      "reason": "Acceptance evidence and declared inputs remain current. Nobody has checked this: src/app.js changed after whitespace ran",
      …
    }
  ],
  "checksRun": 0,
  "ok": true
}
```

## 恢复被修改的交付文件 {#restore-a-changed-delivered-file}

当交付文件（`artifacts`）与声明不一致时，OMA 会先运行缺失或早于变更的检查。若有检查失败，说明工作未完成，需要 agent 或人继续处理。若全部通过，`resume` 会将任务标记为 `blocked`，给出 `WORKFLOW_EVIDENCE_FAILURE` 并列出文件名和两个 SHA-256 哈希。即使策略为 `retry_policy: "safe"`，OMA 也不会为此类任务启动 agent，以免覆盖人工刚做的修改。当仍有检查待运行时，`--dry-run` 返回 `ready`（`due: "recheck"`），原因中同样会列出该文件。

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "blocked",
      "reason": "WORKFLOW_EVIDENCE_FAILURE: the checks of run 492b44a0-… pass on the files as they are, but a delivered file is not what was claimed: .agents/results/report.md (SHA-256 at the claim 8bab9808…, now 25b8cd14…). …",
      …
    }
  ],
  "checksRun": 0,
  "ok": false
}
```

先在不写入磁盘的情况下查看差异，原因中已包含该命令：

```bash
oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 --dry-run
```

`restore --dry-run` 在 stdout 输出 JSON，在 stderr 输出 Git 风格的 diff：

```json
{
  "runId": "492b44a0-e5db-47e9-b9b3-47f673a333d0",
  "files": [
    {
      "name": ".agents/results/report.md",
      "claimed": "8bab9808…",
      "found": "25b8cd14…",
      "asClaimed": false
    }
  ]
}
```

接下来有两种处理方式：

1. **声明时的内容正确：** 从 `finish` 时保存的副本按字节恢复文件：
   ```bash
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0
   # 或仅恢复指定文件：
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 .agents/results/report.md
   ```
   OMA 会保存被替换内容的副本并在 `replaced` 中输出路径。恢复后声明重新有效（`reused`）。如果另一条已接受的声明需要当前内容，除非显式指定文件名，否则 `restore` 会保留该文件不动并以 `1` 退出。对于超过 10 MB 的文件、旧版本记录的声明或已被 `oma memory gc` 清理的副本，OMA 没有备份，`restore` 会给出提示并以 `1` 退出。
2. **新内容正确：** 保持产品代码和计划不变，在新运行中声明该文件（`begin` / `spawn` 配合 `verify --required`，将文件列入 `artifacts`，若文件已删除则列入 `changedFiles`）。此次运行可以重写该文件；若改动了检查覆盖的其他内容则会以 `failed` 结束，若声明漏掉了该文件则会以 `partial` 结束。此次运行计入尝试次数，在该任务再次有声明被接受之前，OMA 会拒绝再次发起同类修复运行。

### 多个任务共同写入的文件 {#files-that-several-tasks-write}

变更往往来自后续任务，例如连续三个任务各自向 `CHANGELOG.md` 追加一行。只要 OMA 接受了后续声明，且该声明在 `artifacts` 或 `changedFiles` 中以当前内容列出了这个文件，交付文件就不算被改动。如果那个任务移动或删除了该文件也一样。先前的任务保持已接受状态，原因会指出对该文件负责的运行：

```json
{
  "taskId": "api",
  "status": "reused",
  "reason": "Acceptance evidence and declared inputs remain current. CHANGELOG.md has changed since this claim, and run 7d1f0c9e-… of task docs has claimed it as it is now. 1 line of the claimed version is not there any more: oma agent restore 492b44a0-… --dry-run shows it",
  …
}
```

消失的行不会改变判定结果，但如果原因中提到了它们，请务必查看：后续任务可能覆盖了先前任务的工作，而检查未必能发现。

如果有人在这些声明的最后一条之后修改了文件，所有相关任务都会变为 `blocked`，一次决定即可统一解决。每条原因都会指出持有最新已接受版本的运行。你可以恢复该版本，或在其中任一任务的新运行中声明新版本。

最后一个任务也可能尚未完成：它的 agent 向 `CHANGELOG.md` 追加了一行后以 `partial` 结束，或机器断电。此时没有人对文件当前状态负责，只有该任务的下一次声明才能负责。因此只要前置任务的检查通过，`resume` 会让这个未完成任务先执行，甚至早于它所依赖的任务。前置任务以 `ready`（`due: "recheck"`）等待，原因中会指出先执行的任务。

新 agent 的提示词会列出上次运行留下的改动文件，`oma agent begin` 也会在 stderr 输出相同信息。除非 agent 恢复了原声明内容，否则新声明必须列出这些文件；两者皆未做到时，先前任务会以 `blocked` 结束。如果 OMA 不能为该未完成任务启动 agent（例如策略为 `manual`），先前任务同样会处于 `blocked`。解决那个任务后，它们就会重新生效。

`.agents/results/` 下的报告仅属于各自运行，因此那里的改动始终需要人工决定。

## 恢复示例

| 情况 | 操作 | 预期结果 |
| --- | --- | --- |
| 必需检查未运行或输入发生变化 | 运行 `oma agent finish` 或 `oma agent resume SESSION_ID --no-agents`。 | OMA 运行缺失或过期的检查。通过后声明保持有效，无需启动 agent。 |
| 必需检查失败 | `finish` 之前：修复文件并重新运行 `oma agent verify RUN_ID --required`。`finish` 之后：修复文件并运行 `oma agent resume SESSION_ID --no-agents`。 | 因文件发生变化，OMA 重新运行检查。通过后无需新声明或新运行，原声明继续有效。 |
| 检查因沙箱、登录过期或服务中断而失败 | 先解决该问题，然后运行 `oma agent resume SESSION_ID --no-agents --rerun-failed`。 | OMA 会在相同文件上重新运行失败的检查。通过后无需新声明或新运行，原声明继续有效。 |
| 声明后交付文件被修改 | 先带 `--dry-run` 运行原因中的 `oma agent restore` 命令，或在新运行中声明新内容。 | 恢复后声明重新变为 `reused`；新运行则会声明新内容。 |
| 进程在写入声明前终止 | 原生运行：用 `partial` 或 `failed` 声明结束它。spawn 运行：无需操作，`resume` 会发现进程已退出。然后运行 `oma agent resume SESSION_ID --dry-run`。 | `safe` 任务为 `ready`（`due: "agent"`）；`manual` 任务为 `blocked`。 |
| 依赖任务产生了新的 agent 结果 | 运行 `oma agent resume SESSION_ID --no-agents`（或不带 `--no-agents`）。 | 下游任务会先复检，仅当检查失败时才启动 agent。 |
| 计划契约发生变化 | 待计划稳定后启动新会话和新运行。 | 新运行保存新契约快照，不会复用旧证据。 |
| 任务需要决策 | 记录为 `blocked` 或将未决项写入 `unresolved`。 | `manual` 任务保持 `blocked`。对于 `safe` 任务，`oma agent resume` 会启动 agent，请先决策或使用 `--no-agents`。 |

## 下一步

- `begin`、`verify`、`finish`、`restore` 和 `resume` 的错误消息：[故障排除](./troubleshooting.md#find-your-error)
- 解析错误、缺少厂商工具、定时任务与过期评估数据：[故障排除](./troubleshooting.md)
- 定义包含任务契约的计划：[多 Agent 项目](./multi-agent-project.md)
