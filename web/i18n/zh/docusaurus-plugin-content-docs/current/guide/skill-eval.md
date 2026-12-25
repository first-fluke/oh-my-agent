---
title: "技能效用评估"
sidebar_label: 技能评估
description: "说明如何为 oma skill eval 编写评估任务 fixture、使用 .agents/eval/ 目录约定、选择检查类型、使用 mock/live 执行模式，以及修复常见错误。"
---

# 技能效用评估

`oma skill eval` 比较有该技能和没有该技能时的任务结果。`oma skill audit` 检查两条技能描述是否冗余。

设计遵循 SkillLens（arXiv:2605.23899）的一项研究发现：技能效用独立于描述的独特性。一个独特的技能仍可能无用，存在重叠的技能仍可能有帮助。

---

## 工作原理 {#how-it-works}

对于每个任务 fixture，命令运行两个分支：

1. **基线分支**：将任务提示调度给一个不提供该技能的智能体。
2. **处理分支**：把 `SKILL.md` 加到提示开头，然后调度相同任务。技能的文件放在提示中指明的文件夹里。

两个分支都可以打开各自文件夹中的文件。[`--against`](#compare-two-texts) 会增加第三个分支，使用技能的另一份文本。

每个分支都由任务的检查器评分（0 = 失败，1 = 通过）。主要指标是：

```text
utilityLift = weighted_mean(treatment scores) − weighted_mean(baseline scores)
```

当 `utilityLift ≥ 5%`、每个分支至少运行两次（`--trials`），且提升的 95% 区间高于零时，技能通过。缺少其中任何一项时标记为警告，没有提升则为失败。得出结论至少需要 5 个可评分任务。

---

## 快速开始 {#a-minimal-working-fixture-set}

要得出结论，需要五个 fixture（`MIN_TASKS = 5`）。下面是虚构 `oma-scholar` 技能的最小集合。其中四个使用默认 judge；`structured-output` 使用确定性的 `assert` 检查器。

```yaml
# .agents/eval/oma-scholar/claims-only.yaml
id: claims-only
skill: oma-scholar
domain: research
prompt: "Fetch claims-only for knows:generated/reconvla/1.0.0"
rubric: "Does the answer fetch ONLY the claims via the section=statements partial fetch?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/entity-lookup.yaml
id: entity-lookup
skill: oma-scholar
domain: research
prompt: "Look up the entity knows:concept/attention-mechanism"
rubric: "Does the answer return the entity name, description, and at least one related concept?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/partial-fetch.yaml
id: partial-fetch
skill: oma-scholar
domain: research
prompt: "Fetch only the methods section of knows:generated/reconvla/1.0.0"
rubric: "Does the answer request only the methods section instead of the full paper?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/structured-output.yaml
id: structured-output
skill: oma-scholar
domain: research
prompt: "List the claims of knows:generated/reconvla/1.0.0 as JSON objects with id and statement fields"
checker:
  type: assert
  expect_contains:
    - "statement"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/edge-empty-response.yaml
id: edge-empty-response
skill: oma-scholar
domain: research
prompt: "Fetch the claims of knows:generated/does-not-exist/0.0.0"
rubric: "Does the answer report that no record exists instead of inventing claims?"
weight: 1
```

然后运行：

```bash
# Seed rollouts (local only — re-run after any SKILL.md edit)
oma skill eval --skill oma-scholar --live --record --yes

# Offline replay
oma skill eval --skill oma-scholar --json
```

实时运行会在调度前打印预览。使用这五个 fixture 时，预览显示每个任务两个分支，外加每个 judge 任务两次 judge 调用（供应商取决于你的配置）：

```text
Skill eval live run preview:
  skill: oma-scholar
  tasks: 5  trials: 1  spawns: 10 arm + 8 judge = 18 dispatches
  vendor/model: claude / claude-sonnet-5-6
  read-only: enforced (all spawns use readOnly: true)
  record: rollouts will be written to <project>/.agents/eval/oma-scholar/_rollouts/
```

每个任务只运行一次时，最多得到 `[WARN]`。要得到能够通过的结论，请加上 `--trials 3`。

接下来，按照[阅读报告](#reading-the-report)中的说明解读结果。

---

## `.agents/eval/<skill>/` 约定 {#the-agentsevalskill-convention}

将任务 fixture 放在 `.agents/eval/<skill>/` 下。此路径位于 `.agents/` 内，但位于技能目录之外，因此 `oma update` 不会覆盖用户编写的评估。

```text
.agents/eval/
└── oma-scholar/
    ├── claims-only.yaml        ← task fixture
    ├── entity-lookup.yaml
    ├── partial-fetch.yaml
    ├── structured-output.yaml
    ├── edge-empty-response.yaml
    └── _rollouts/
        └── a3f1b2c4d5e6f7a8.json   ← recorded arm outputs + judge verdicts
```

加载任务 fixture 时会跳过以 `_` 开头的文件。`_rollouts/` 子目录保存之前 `--live --record` 运行记录的输出。

---

## 任务 fixture 模式 {#task-fixture-schema}

每个 fixture 都是包含以下字段的 YAML 文件：

```yaml
id: claims-only
skill: oma-scholar
domain: research
prompt: "Fetch claims-only for knows:generated/reconvla/1.0.0"
checker:
  type: judge
  rubric: "Does the answer fetch ONLY the claims via the section=statements partial fetch?"
weight: 1
```

| 字段 | 必填 | 说明 |
|:------|:---------|:-----------|
| `id` | 是 | 此任务的唯一标识符（用于 rollout 文件名和报告） |
| `skill` | 是 | 要评估的技能（与父目录名称匹配） |
| `domain` | 是 | 用于分组和选择负迁移邻居任务的领域标签 |
| `prompt` | 是 | 调度给两个分支的任务提示 |
| `project` | 否 | 两个分支都会修改的小项目所在的文件夹（参见 [command](#command)） |
| `replace_in_skill` | 否 | 技能中的词语，以及运行期间用来替换它们的虚构词语。用于模型从公开仓库中背下来的名称：只有读过技能的智能体才能说出虚构的名称。 |
| `checker` | 否 | 如何评分分支输出。省略时默认为 `{ type: judge }`。 |
| `weight` | 是 | 加权平均分使用的相对权重（除非任务重要性不同，否则使用 `1`） |

### 检查器类型 {#checker-types}

#### judge（默认） {#judge-default}

LLM [judge](../getting-started/glossary.md#judge) 根据 rubric 评估分支输出，并返回 PASS 或 FAIL。省略 `checker` 或省略 `checker.type` 时，这是默认类型。

```yaml
checker:
  type: judge
  rubric: "Does the answer correctly cite the source and avoid hallucination?"
```

`rubric` 字段可选；省略时使用默认 rubric：“答案是否正确且完整地满足任务提示？”

为了简写，也可以将 rubric 写在顶层：

```yaml
id: minimal-fixture
skill: oma-scholar
domain: research
prompt: "What are the main claims in paper X?"
rubric: "Does the answer enumerate the main claims without adding fabricated ones?"
weight: 1
```

**重要**：在 `--mock` 模式中，judge 任务需要 `_rollouts/` 中之前记录的结论。如果任务没有已记录的结论，它会带警告从报告中排除。先运行 `--live --record` 填充 rollout。

任意检查器类型在某个分支完全缺失时也遵循相同规则：任务会被排除，而不是评分为 0。缺失数据不是失败答案，给它评分会让两个分支都变成 0，使零提升读作 `decision: "fail"`。如果排除后已评分数量低于 `MIN_TASKS`，报告会显示 `coverage: "insufficient"`。

#### assert（选择启用） {#assert-opt-in}

确定性的子串检查。用于契约、格式或工具调用验证，其中预期输出是精确值。

```yaml
checker:
  type: assert
  expect_contains:
    - "section=statements"
    - "partial_fetch=true"
```

只有当分支输出包含 `expect_contains` 中的每个字符串时才通过。

#### regex（选择启用） {#regex-opt-in}

确定性的正则匹配。需要模式而非精确字符串时使用。

```yaml
checker:
  type: regex
  pattern: "section=\\w+"
```

为防止 ReDoS，超过 200 个字符的模式评分为 0。匹配前会将输出截断到 10,000 个字符。

#### command（带项目的任务） {#command}

评分的对象是实际工作，而不是答案。智能体修改一个小项目的副本，然后由一条命令检查结果。退出码为 0 即通过。

```yaml
# .agents/eval/oma-scholar/export-claims.yaml
id: export-claims
skill: oma-scholar
domain: research
project: projects/export-claims
prompt: "The export drops claims without evidence. Fix it."
checker:
  type: command
  run: node --test hidden/
weight: 1
```

```text
.agents/eval/oma-scholar/projects/export-claims/
├── repo/       ← copied for every run and committed once
├── hidden/     ← added to the copy for the check, after the agent has finished
└── setup.sh    ← optional, runs in the copy before the agent starts
```

智能体可以在自己的副本中编辑文件和运行命令。Claude 在自带的[沙箱](https://code.claude.com/docs/en/sandboxing)中运行命令（macOS、Linux 和 WSL2），Codex 以 `workspace-write` 运行。其他 CLI 无法运行这类任务。随后的检查在你的电脑上运行，没有沙箱，因此会执行智能体编写的代码。检查可以在 `hidden/answer.md` 中读取智能体的回答。

`judge` 检查器也可以用于项目。这时 judge 还会看到所做的更改。

---

## 执行模式 {#execution-modes}

### --mock（默认） {#--mock-default}

从 `_rollouts/` 重放已记录的 rollout。完全确定性且离线，不会调用 LLM。

- 对于 `assert`/`regex` 检查器：根据记录的输出字符串计算分数。
- 对于 `judge` 检查器：重放 `--live --record` 记录的 `score` 字段。

如果 judge 任务在 `_rollouts/` 中没有记录的分数，它会从报告中排除（并打印控制台警告）。这样能让 mock 模式严格保持离线。

记录在使用前也会检查是否过期。技能文件、提示、任务/检查器契约、实际生效的 judge rubric 以及评估器协议修订版本发生变化，都会使受影响的条目失效。缺少来源信息的条目同样会被丢弃，并给出包含文件和数量的警告。如果剩余可评分任务少于 `MIN_TASKS`，运行会报告 `coverage: "insufficient"` 而不是结论。

适合 CI。

```bash
oma skill eval --skill oma-scholar
```

### --live {#--live}

以只读方式将每个分支调度到 `eval` 智能体角色的 CLI（参见[选择评估模型](#choose-the-evaluation-model)）。在[项目](#command)中，分支还可以修改文件。每个任务分支都在各自的临时工作区中运行，因此一个分支产生的文件不会影响另一个分支。进程失败、API 错误信封和 judge 失败会把该任务的这次试验在所有分支中排除在评分和记录之外；部分输出只是诊断数据。

调度前，命令会打印成本预览，其中列出任务数、分支调度数、judge 调度数，以及解析出的供应商和模型。使用 `y` 确认，或使用 `--yes` 跳过确认。

以下控制项对 CI 和覆盖率调查有帮助：

| 选项 | 作用 |
| --- | --- |
| `--against <path>` | 同时运行技能的另一份文本，并与已安装的文本比较（参见[比较两份文本](#compare-two-texts)）。 |
| `--task-dir <path>` | 从 `.agents/eval/<skill>` 之外的目录评估 fixture。 |
| `--max-tasks <n>` | 为有界实时运行限制 fixture 数量。 |
| `--trials <n>` | 将每个分支重复 `n` 次（1 到 10）。先启动的分支在各次试验之间交替，每个任务的分数取平均，报告会增加任务内方差。`--neg-transfer` 的邻居任务只运行一次。`pass` 至少需要 2 次。 |
| `--neg-transfer` | 在属于其他技能的同领域任务上测量候选技能，默认关闭。 |
| `--routing` | 测量激活情况：对每个任务，根据每个技能的 `description` 询问会加载哪个已安装技能。live 会实际测量（每个任务多一次调度）；mock 会重放在同一技能目录下录制的路由记录。 |
| `--require-coverage` | 可评分的成对任务少于五个，或所请求的负迁移检查不完整时，以非零状态退出。 |

```bash
# Preview and confirm
oma skill eval --skill oma-scholar --live

# Skip confirmation
oma skill eval --skill oma-scholar --live --yes
```

#### 选择评估模型 {#choose-the-evaluation-model}

任务分支、judge 和路由探测都解析 `eval` 智能体角色。在 `.agents/oma-config.yaml` 中固定它：

```yaml
agents:
  eval:
    model: anthropic/claude-sonnet-5-6   # task arms, judges, routing probes
```

没有 `agents.eval` 时，`eval` 角色遵循当前的 `model_preset`，在 `model_preset: auto` 下则遵循 `agents.default.cli`。只有受保护的 Claude 配置档能提供 `isolation: enforced`（参见[技能隔离](#skill-isolation-keeping-the-baseline-honest)）。

#### 比较两份文本 {#compare-two-texts}

`--against <path>` 会用技能的另一份文本把每个任务再运行一次：可以是代替 `SKILL.md` 的文件，也可以是自带 `SKILL.md` 和文件的文件夹。它需要 `--live` 和 `--skill`。报告会列出每份文本的结果和成本：

```text
  text     passed  tokens  cost/run  time/run
  none      10/21       0   $0.0551      31 s
  draft     15/21     512   $0.0557      30 s
  current   16/21   2,104   $0.0609      34 s
  draft - current: -4.8%  95% CI: [-16.4%, 6.9%]  text 75.7% shorter  (drafts/oma-scholar/SKILL.md)
```

任务来自多个领域时，每个领域单独一列。报告不会替你选择文本：区间包含零，表示这些任务看不出差异。`No room left` 表示有技能时所有任务都通过。更好的文本在那里显现不出来，因此请添加更难的任务。

#### 测量工作流 {#measure-a-workflow}

`--skill` 也接受工作流的名称，例如 `review`。它的任务放在 `.agents/eval/<workflow>/`。处理分支会得到工作流的文本，以及所有已安装的技能、工作流和角色的副本。基线分支是一个没有这些内容的智能体。

在[项目](#command)中，工作流还可以启动 `.agents/agents/` 中的角色，所有角色都使用你要测量的模型。这需要 Claude 模型，并且 `PATH` 中有 `oma`。

这里 `--against` 接受文件，不接受文件夹。`--routing` 不适用，因为工作流按名称启动。

#### 负迁移测量 {#negative-transfer-measurement}

使用 `--neg-transfer` 时，每个被选中的邻居任务会运行两次：先是不含候选的全新基线，再是注入了确切候选正文的处理分支。邻居是同一 `domain` 中属于其他技能的任务，但不包括需要 `project` 或 `replace_in_skill` 的任务。如果没有其他技能共享该领域，则改用有上限的跨领域样本（最多六个任务，分散在其他技能中），并且 `negativeTransferCoverage.scope` 报告 `cross-domain`；注入正文造成的干扰并不局限于它自己的领域；技能独占某个领域，也不能让这项检查无法进行。两个分支使用同一个评估器和各自独立的工作区。差值为处理组分数减去基线分数；负值表示候选损害了该邻居任务。实时预览包含这些额外的分支和 judge 调度。`--max-tasks` 同样会限制邻居样本，并在有任务被省略时给出警告。

使用 `--live --neg-transfer --record`，可将针对候选的比较保存到 `.agents/eval/<candidate>/_negative-transfer/<neighbor>/<body-hash>/_rollouts/` 下。mock 重放要求候选标识、正文哈希、完整的任务/检查器哈希，以及两个分支共用的比较 ID 全部匹配。邻居任务的普通评估记录不能代替这项测量。

每个 `negativeTransfer` 条目都带有 `trials`（`delta` 背后的成对比较次数）。`oma skill eval --neg-transfer` 只报告单次比较。报告包含 `negativeTransferCoverage`，其中有 `status`、`expected` 和 `scored`。未使用该标志时，状态为 `not-requested`；每个被选中的邻居都有有效的成对结果且样本非空时，状态为 `measured`；邻居数为零或任何比较缺失时，状态为 `insufficient`。空的 `negativeTransfer` 数组因此并不能证明不存在回归。当所请求的负迁移覆盖不足时，JSON 的 `ok` 为 false。

#### 技能隔离（保持基线诚实） {#skill-isolation-keeping-the-baseline-honest}

只有当**基线分支在没有目标技能的情况下运行**时，`utilityLift` 才有意义。问题在于：被调度的智能体会自动加载其运行时安装的所有技能，因此一个朴素的基线仍会加载本应被测量为“不提供”的技能，导致比较被污染（基线约等于处理组，提升约等于 0）。

为防止这种情况，`--live` 会**让两个分支各自在独立的临时工作区中运行**。受保护的 Claude 配置档会禁用自动的技能/指令发现，其文件工具也打不开运行文件夹以外的任何内容。处理分支**只**通过注入的 `SKILL.md` 和复制到它旁边的文件获得目标技能。探索性配置档使用不含目标技能的已过滤技能目录，但仅凭这一点不能证明已经隔离。

干净的工作目录会隐藏项目本地的技能发现，但运行时隔离还取决于供应商配置档。报告通过 `isolation` 字段声明经过验证的级别：

| 状态 | 含义 |
|---|---|
| `enforced` | 目标 ID 有效且没有 HOME 副本的受保护 Claude。 |
| `best-effort` | 没有受保护文本配置档的运行时、无效的目标 ID，或存在 Claude HOME 副本；隔离未经验证。 |
| `unavailable` | **hermes**，它从 HOME 读取技能（`~/.hermes/skills/oma`）；干净的 cwd 无法隐藏这些技能。打印警告，结果标记为低置信度。 |
| n/a | mock 模式，不进行实时调度。 |

其他运行时配置档仍可用于探索性评估。评估供应商遵循 `eval` 智能体角色。Codex 以 `codex exec` 在只读沙箱中运行，使用你自己的登录、模型和提供方。它仍会加载 HOME 中的指令和技能，因此其状态为 `best-effort`。

judge 在全新的临时目录中运行，并禁用 AgentMemory。judge 使用与评估分支相同的传输。judge 的供应商配置在本次运行期间保持固定。

### --live --record {#--live---record}

运行实时分支，并将捕获的输出（包括 judge 检查器任务的判定）写入 `_rollouts/<hash>.json`。文件名是任务 ID 集合的确定性 SHA-256 哈希，不使用日期或随机值。

使用此模式在自己的机器上准备 `--mock` 运行所需的数据，让重复运行保持离线。

每个条目都携带来源信息，以便之后的重放判断它是否仍适用：

| 字段 | 记录于 | 比较对象 |
|---|---|---|
| `skillBodyHash` | `treatment`、`draft` | SKILL.md 及其旁边的文件 |
| `promptHash` | 两个分支 | fixture 当前的 `prompt` |
| `taskHash` | 两个分支 | 完整任务、实际生效的检查器/默认 judge rubric，以及 `SKILL_EVAL_PROTOCOL_REVISION` |
| `runner` | 两个分支 | `eval` 角色的 CLI 和模型；有差异时会提示，但条目仍然有效 |
| `trial` | 两个分支（`--trials` > 1） | 将同一次重复中的基线和处理分支配对；单次试验时不存在 |
| `judgeResponse` | judge 任务 | judge 解包后的判定文本（有长度上限），保留它以便审计已存储的 `score` |

分支输出以答案文本记录。当供应商 CLI 返回 JSON 结果信封时，会存储并评分 `result` 字段；信封中的记账信息绝不会被 `assert`/`regex` 检查器匹配，也不会被 judge 解析器读取。

基线分支不提供技能，因此仅编辑 SKILL.md 不会使其记录失效。对任务或评估器契约的改动会使两个分支都失效。实时记录会重新运行两个分支。

早于完整任务/评估器来源信息的记录，必须用 `--live --record` 重新生成（邻居比较还要加上 `--neg-transfer`）；给旧分数补上新哈希无法验证它们。当评分器行为、judge 提示/判定解析或其他隐含的评估器行为发生变化时，请通过递增来维护 `SKILL_EVAL_PROTOCOL_REVISION`。

:::caution `_rollouts/` 仅限本地使用，请勿提交
记录只对创建它时的确切技能文件重放。编辑技能后，处理记录会在下一次 `--mock` 运行中被丢弃，因此已提交的记录会在下一次 SKILL.md 更改时过期，并为所有拉取该仓库的人产生警告。该目录已加入 gitignore，请在本地记录。
:::

```bash
oma skill eval --skill oma-scholar --live --record --yes
```

成功的实时运行后，报告包含基线和处理组计数、`utilityLift`、`coverage: "ok"`、隔离状态以及 pass/warn/fail 决策。之后的 mock 运行只会复用任务提示和处理技能文件仍然匹配的记录。

---

### 并发与调度超时 {#concurrency-and-dispatch-timeouts}

实时分支、邻居分支、judge 调用和路由探测共用一个最多包含 `OMA_SKILL_EVAL_CONCURRENCY` 个子进程的池（默认 4，最多 16）。一次试验的两个分支在各自独立的目录中先后紧接着启动，先启动的分支在各次试验之间交替，结果保持任务顺序，因此记录和分数与串行运行相同。将该变量设为 1 即可串行执行。

每个实时分支和 judge 调用会在 `OMA_SKILL_EVAL_TIMEOUT_MS`（默认 180000）到期后被终止。超时的调度会先重试一次，之后才把这次试验排除出报告，因为一次缓慢的响应是传输失败，而不是答案；第二次超时会排除这次试验。如果 fixture 确实需要长答案，请调高该限制。在项目中运行时上限为 900000（工作流为 3600000），并且不会重试，因为第一次运行已经改动了项目。

## 路由：技能会被选中吗？ {#routing-does-the-skill-get-selected}

效用提升衡量的是正文被加载之后它能做什么。供应商根据技能 frontmatter 中的 `description` 决定是否加载该技能，因此更好但从未被选中的正文并不算改进。`--routing` 会把每个任务提示，连同每个已安装技能的名称和描述，发送给同一个受保护模型，并询问它会加载哪一个技能（或 `NONE`）。选中目标技能算作一次激活；选中其他技能算作误路由；`NONE` 算作未命中。

```text
  routing: measured  activated 5/6 (83%)  misrouted 1 [oma-docs×1]  none 0  unparsed 0  catalog 33
```

JSON 报告带有 `routing`，其中包含 `status`、各项计数、`activationRate`、`misroutedTo` 和 `catalogSize`；`findings` 中的每个条目带有 `routing: target | other | none | unparsed`。使用 `--record` 时，这些选择会连同技能目录的哈希一起保存到 `_rollouts/<hash>.routing.json`。之后的 `--mock --routing` 只有在每条描述和每个任务都未改变时才会重放它们；否则 `status` 为 `stale`，且不计入任何内容。

这是通过受保护传输，对照技能目录来衡量描述。它不检验供应商自己的发现机制（受保护配置档特意禁用了它），也不衡量已加载技能的流程是否被遵循；那仍属于效用测量。

---

## 阅读报告 {#reading-the-report}

**文本输出：**

```text
Skill utility eval  (skill: oma-scholar)
  tasks: 7
  model: claude / claude-sonnet-5-6
  isolation: enforced [claude]

  baseline: 47.6%  treatment: 76.2%
  utilityLift: 28.6%  (stddev: 21.3%)
  repeatability: stable  trials: 3  lift 95% CI: [7.3%, 49.8%]  within-task stddev: 41.2%
  usage: arms 42 dispatches, 183708 in / 29610 out, $2.4360; judge 18 dispatches, $0.4194

  text     passed  tokens  cost/run  time/run
  none      10/21       0   $0.0551      31 s
  current   16/21   2,104   $0.0609      34 s

  [PASS]
  Skill shows positive utility lift ≥ 5%.

  Per-task findings:
    claims-only: baseline=0 treatment=0.667 lift=+0.667
    entity-lookup: baseline=1 treatment=1 lift=+0.000
    ...

  Thresholds: fail ≤ 0%, warn < 5%
```

**JSON 输出**（使用 `--json`）：

```json
{
  "ok": true,
  "skill": "oma-scholar",
  "taskCount": 7,
  "coverage": "ok",
  "decision": "pass",
  "baselineScore": 0.4762,
  "treatmentScore": 0.7619,
  "utilityLift": 0.2857,
  "utilityStdDev": 0.213,
  "repeatability": {
    "trials": 3,
    "liftCi95": { "lower": 0.073, "upper": 0.4985 },
    "withinTaskStdDev": 0.4124,
    "status": "stable"
  },
  "findings": [
    { "taskId": "claims-only", "baseline": 0, "treatment": 0.6667, "lift": 0.6667, "trials": 3, "liftStdDev": 0.5774, "routing": "target" }
  ],
  "texts": [
    { "text": "none", "tokens": 0, "passed": 10, "runs": 21, "domains": { "research": { "passed": 10, "runs": 21 } }, "costUsd": 0.0551, "seconds": 31 },
    { "text": "current", "tokens": 2104, "passed": 16, "runs": 21, "domains": { "research": { "passed": 16, "runs": 21 } }, "costUsd": 0.0609, "seconds": 34 }
  ],
  "models": ["claude / claude-sonnet-5-6"],
  "usage": { "status": "actual", "dispatches": 42, "inputTokens": 183708, "outputTokens": 29610, "costUsd": 2.436, "judge": { "status": "actual", "dispatches": 18, "inputTokens": 36000, "outputTokens": 90, "costUsd": 0.4194 } },
  "routing": { "status": "measured", "measured": 7, "activated": 6, "misrouted": 1, "none": 0, "unparsed": 0, "activationRate": 0.8571, "misroutedTo": { "oma-search": 1 }, "catalogSize": 33 },
  "negativeTransfer": [],
  "negativeTransferCoverage": { "status": "not-requested", "expected": 0, "scored": 0 },
  "isolation": "enforced",
  "isolationVendor": "claude"
}
```

`texts` 列出每份文本的通过次数和运行次数（也按领域列出）、以 token 计的大小（每个 token 四个字节），以及一次运行的平均成本和时间。使用 `--against` 时，`draft` 给出与已安装文本的加权差值及其 95% 区间。

`models` 给出已评分分支所用的 CLI 和模型：采用供应商报告的模型，没有报告时采用配置的模型。

`usage` 汇总供应商为已评分分支报告的用量，并单独汇总其 judge 调用的用量：调度次数、输入和输出 token（包括缓存读取和写入），以及以美元计的费用。每次调度都报告了用量时，`status` 为 `actual`；部分调度没有报告时为 `partial`；全都没有报告时为 `unknown`（Codex 这类纯文本传输不会报告任何内容）。已记录的 rollout 在每个条目中都带有 `usage` 和 `judgeUsage`，因此 mock 重放报告的是它所复用记录的费用，而不是零。

`repeatability` 把任务层面的差异与重跑差异区分开。`liftCi95` 是对各任务提升值做的成对 95% t 区间，权重与提升值本身相同（已评分任务少于两个时为 null）。`--trials` 为 2 或更大时，`withinTaskStdDev` 是各任务的试验间提升值标准差的平均值，并且只有当区间在提升值所在一侧排除零时，`status` 才为 `stable`；否则为 `unstable`。单次试验的运行会报告 `single-trial`：它可以显示提升，但不能证明这种提升可以重复出现。只有 `stable` 的提升才能 `pass`，其余最多为 `warn`。

只有当 `coverage === "ok"`、`decision === "pass"`，并且所请求的任何负迁移检查都有足够覆盖时，`ok` 才为 `true`。`isolation` 字段报告基线分支是否确实在没有目标技能的情况下运行（请参阅[技能隔离](#skill-isolation-keeping-the-baseline-honest)）；在 `--mock` 模式下，`isolation` 为 `"n/a"`。

---

## CI 集成 {#ci-integration}

```bash
# Fail the build if the skill regresses or has insufficient coverage
oma skill eval --skill oma-scholar --json --require-coverage
```

退出码：
- `0`：通过或警告
- `1`：失败，或使用 `--require-coverage` 时任务/负迁移覆盖率不足

---

## 选择实时或 mock {#choosing-live-or-mock}

对 judge 检查器使用 `--live`，测量开放式任务上的实际效用。使用 `--mock` 离线重放之前记录的 judge 判定，或运行确定性的 `assert`/`regex` 契约检查。

mock 的确定性来自于：在 `--live --record` 期间将 judge 的二元判定（PASS/FAIL）记录到 rollout 条目中，然后在后续 `--mock` 运行中重放已记录的分数，不会再次调用 LLM。

**数据外流：**`--live` 期间，judge 会将候选分支输出调度给配置的供应商评分。每次实时运行开始时都会打印一次性警告。

如果 mock 运行报告覆盖率不足，请检查警告中被丢弃或缺失的 `_rollouts` 条目，修复 fixture 或技能后再运行实时记录。

---

## 随技能发布评估任务 {#shipping-eval-tasks-with-a-skill}

技能可以通过将 fixture 放在 `.agents/eval/<skill>/` 下，来包含一组评估任务。这些是技能目录之外的用户编写文件，因此会在 `oma update` 后保留。使用 `oma-skill-creation` 创建新技能时，加入匹配的 `eval/` fixture 集，为未来作者提供验证技能效果的方法。请参阅 `.agents/skills/oma-skill-creation/SKILL.md` 了解技能创作流程。

---

## 故障排查 {#troubleshooting}

以下消息来自 `oma skill eval`。

| 消息或症状 | 原因 | 修复 |
|---|---|---|
| `[oma skill eval] skipped <file>: does not match TaskFixture schema` | fixture 缺少 `id`、`skill`、`domain`、`prompt` 或数值型 `weight`。或者 `checker.type` 不是 `judge`、`assert`、`regex` 或 `command`，或缺少 `expect_contains` 或 `pattern`。 | 补上或更正字段，例如 `weight: 1`。 |
| `Task <id> replaces "<words>", which <skill> does not contain` | 技能中已经没有这些词语。 | 更正 `replace_in_skill`。 |
| `Task <id> changes a project. Set agents.eval to a Claude or Codex model; <vendor> is not kept in its folder.` | `eval` 角色解析到了无法把智能体限制在其文件夹内的 CLI。 | 将 `agents.eval` 设置为 Claude 或 Codex 模型。 |
| `[oma skill eval] trial <n> of task <id> could not be measured: <reason>. Excluding it for every arm.` | 进程、API 调用、judge 或检查失败。 | 查看原因。该任务的其他试验仍然计入。 |
| `[oma skill eval] discarded N stale rollout entries from _rollouts/<file>: <reason>. Re-run --live --record to refresh.` | 记录之后，技能正文、提示、检查器或评估器协议发生了变化。 | 再次运行 `--live --record`。 |
| `INSUFFICIENT COVERAGE — fewer than 5 tasks found.` | 经过跳过和排除后，已评分任务少于五个。 | 修复其上方打印的警告，然后重新记录。 |
| `[oma skill eval] isolation: <status> for vendor <vendor> — baseline may be contaminated; result is low-confidence.` | `eval` 角色解析到了没有受保护配置档的供应商。 | 将 `agents.eval` 设置为 Claude 模型（参见[选择评估模型](#choose-the-evaluation-model)）。 |
| `[oma skill eval] dispatch timed out after <N>s.` | 某个分支或 judge 调用超过了 `OMA_SKILL_EVAL_TIMEOUT_MS`。 | 对需要长答案的 fixture，调高 `OMA_SKILL_EVAL_TIMEOUT_MS`。 |
| `[oma skill eval] recorded with <模型>; the eval role now runs <模型>.` | 记录之后更改了 `agents.eval` 或预设。 | 比较分数之前，重新运行 `--live --record`。 |
| `Choose either --live or --mock` | 同时传入了两个标志。 | 只传入其中一个。 |
