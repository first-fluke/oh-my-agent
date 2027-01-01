---
title: 基准测试
description: oma-code、Serena 和 Gortex 在 883 个代码问题上的正确数、耗时与内存对比，以及 5 个 Claude Code 框架的 MVP 构建试验。
---

# 基准测试

五个 Claude Code 框架从完全相同的原始提示出发，构建了同一款儿童 3D 创意学习平台 MVP。结果按 5 个维度评分（功能、规格、视觉、工程、效率）。

**这是一次试跑，不是排名。** 表中每个框架只有一次构建，重新构建可能改变每一项分数。oh-my-agent 的结果是否优于原生 Claude Code，目前尚未测量。

> 运行条件：`claude-opus-4-6`，effort `max`，`--max-budget-usd 20`，`--no-session-persistence`，`--setting-sources project,local`。通过用户已登录的 `claude` CLI 进行 OAuth 认证（不使用 `ANTHROPIC_API_KEY`）。


---

## 参与对比的框架 {#harnesses-compared}

| 框架 | 机制 |
|---|---|
| `vanilla` | 原生 Claude Code，无插件/技能（基线） |
| `oma` | `oh-my-agent` 源码注入（`.agents/` + `.claude/`） |
| `omc` | `oh-my-claudecode`，通过 `--plugin-dir` 加载 |
| `ecc` | `everything-claude-code`，安装至 `~/.claude/` |
| `superpowers` | `superpowers`，通过 `--plugin-dir` 加载 |


---

## 评分 {#scores}

| 框架 | **总分** | 功能/35 | 规格/15 | 视觉/20 | 工程/20 | 效率/10 |
|---|---|---|---|---|---|---|
| vanilla | 70.7 | 28.5 | 11.7 | 12 | 12.5 | 6 |
| oma | 80.6 | 32 | 13.3 | 15.3 | 15 | 5 |
| omc | 74.1 | 33.5 | 6.7 | 14.4 | 14.5 | 5 |
| ecc | 70.2 | 28.5 | 9.7 | 13 | 15 | 4 |
| superpowers | 72.9 | 30 | 9.3 | 11.6 | 14 | 8 |

### 运行经济性 {#run-economics}

| 框架 | 轮次 | 时长 | 成本 | 文件数（src） |
|---|---|---|---|---|
| vanilla | 42 | 8m 56s | $2.37 | 16 |
| oma | 31 | 15m 56s | $4.04 | 21 |
| omc | 61 | 9m 02s | $1.92 | 14 |
| ecc | 79 | 10m 20s | $3.84 | 22 |
| superpowers | 39 | 8m 13s | $1.28 | 18 |


---

## 着陆页对比 {#landing-page-comparison}

| vanilla | oma | omc | ecc | superpowers |
|---|---|---|---|---|
| ![vanilla](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/vanilla/01-landing.png) | ![oma](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/oma/01-landing.png) | ![omc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/omc/01-landing.png) | ![ecc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/ecc/01-landing.png) | ![superpowers](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/superpowers/01-landing.png) |

完整的逐屏对比（世界构建器、AI 面板、画廊、保存→重载状态）请见 [GitHub 基准报告](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks)。


---

## 各维度的计算方式 {#how-the-axes-are-computed}

| 维度 | 权重 | 关键信号 | 工具链 |
|---|---|---|---|
| **功能** | 35 | 构建退出码、dev 服务器启动（HTTP 200 ≤45s）、5 项用户旅程检查、lint、ts-clean | `pm install/build/lint`、curl、chrome-devtools MCP、`tsc --noEmit` |
| **规格** | 15 | 13 项明确的提示交付物、真实 API 加分项 | LLM judge + 大括号平衡的 JSON 提取器 |
| **视觉** | 20 | 反模式、儿童友好的 UX、设计系统一致性、无障碍性 | 基于截图的 LLM judge |
| **工程** | 20 | 代码广度、TS strict、最大文件大小 + 文件夹深度、deferred-stub 标记、不存在硬编码密钥 | 静态分析（jq + grep + find） |
| **效率** | 10 | 完成所需轮次、墙钟时长、文件均摊成本 | `claude -p` 结果 JSON |

规格与视觉 judge 通过 `judge-multi.sh` 在每个框架上运行 3 轮，逐项分数取多轮平均。实现位于 [`benchmarks/scoring/multiaxis/`](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks/scoring/multiaxis)。


---

## 注意事项 {#caveats}

1. **superpowers 的提示覆盖**：这是该框架在非交互模式下正常运作的必要条件（其 `<HARD-GATE>` 头脑风暴技能会阻断单次运行）。其结果反映的是“绕过该关卡后 superpowers 能做到什么”，并非纯粹的同等条件对比。
2. **规格与视觉采用多 judge 平均，用户旅程仅单轮**：用户旅程 judge 需要一个运行中的 dev 服务器，因此保持单轮。约 2 分以内的旅程差距可视为噪声。每个框架的样本量为 1 次构建，其中 oma 取的是 4 次构建中的最后一次：4 次得分依次为 88.0、75.5、77.1 和 80.0，成本为 $6.57、$8.19、$6.24 和 $4.04。这几次构建之间修改过 oma 的技能，最后一次评分（80.6）之前还手工去掉了首屏标题的渐变。
3. **成本归一化**：效率维度采用文件均摊成本计算，绝对成本（表中为 $1.28 至 $4.04）并未反映在最终分数中。
4. **oma 的 lint 分数是未经检查直接给的**：它的构建只有一个没有配置的 `next lint` 脚本，lint 从未运行，而评分脚本在这种情况下会给满 5 分。vanilla、ecc 和 superpowers 得 0 分，因为它们的 lint 运行了但没有通过。


---

## 复现 {#reproduce}

```bash
# Run all harnesses (sequential, ~45 min, ~$15-20 in API spend)
./benchmarks/run.sh

# Multiaxis scoring per harness (5-axis, 100pt) — single judge round
for h in vanilla oma omc ecc superpowers; do
  ./benchmarks/scoring/multiaxis/score.sh \
    /tmp/oma-benchmark-<timestamp>/projects/$h \
    $h \
    /tmp/oma-benchmark-<timestamp>/results/$h.json \
    /tmp/oma-benchmark-<timestamp>/multiaxis/$h
done

# Generate the report
./benchmarks/scoring/multiaxis/build-report.sh \
  /tmp/oma-benchmark-<timestamp> \
  $(pwd)
```

每个框架的完整叙述、原始分数和截图都维护在 [`benchmarks/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/benchmarks/README.md)。该文件由 `build-report.sh` 基于每次运行的 `multiaxis/*.json` 生成，因此始终与最新的评分产物保持同步。

---

## 代码智能（`oma-code`） {#code-intelligence-oma-code}

这是一项单独测试。2026 年 12 月 27 日，三个工具回答了针对 9 个 TypeScript 或 JavaScript、Python 和 Dart 公开仓库的同一批 883 个问题：`oma-code 0.3.1`、Serena 2.1.0 和 Gortex 0.64.14。没有任何工具事先见过这些问题。每个工具只问一次，以首次回答为准。Serena 在两种配置下各回答了一次 Python 问题，取表现更好的一次。

### 正确回答

| | 提问数 | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|---:|
| TypeScript, JavaScript | 291 | 288 | 277 | 214 |
| Python | 297 | 296 | 297 | 240 |
| Dart | 295 | 290 | 295 | 265 题中 223 |
| **全部** | **883** | **874** | **869** | **853 题中 677** |
| 正确率（不含 Gortex 不支持的 30 题） | | 98.9% | 98.4% | 79.4% |
| 按智能体实际提问频率加权的正确率 | | 99.2% | **99.97%** | 91.6% |
| 错误，或未说明的不完整回答 | | 9 | **7** | 98 |

`oma-code` 在 TypeScript 和 JavaScript 的引用查找与定义跳转上领先，这部分全部答对。Serena 在 Python 和 Dart 上全部答对，且按智能体提问频率加权后领先。综合全部题型来看，两者非常接近，差距可能只是偶然。在智能体的 100 次调用中，有 89 次是文本搜索，这部分两者全对；4 次按名称找文件、4 次查错误，这两部分只有 Serena 全对。`oma-code` 的 9 个错误回答包括 8 个多列了若干文件的文件列表，以及 1 个项目编译器并不报告的错误。`0.3.2` 已修复这些列表问题。`0.3.3` 已修复这个来自另一文件夹配置的错误。

### 耗时与内存

所有工具预热后的单题中位数，括号内为 100 次中 95 次所低于的时间。

| | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|
| 文本搜索 | 15 ms (60 ms) | 144 ms (394 ms) | 23 ms (287 ms) |
| 按名查找文件 | 13 ms (27 ms) | 115 ms (202 ms) | 4 ms (12 ms) |
| 符号引用 | 38 ms (406 ms) | 234 ms (1.6 s) | 6 ms (320 ms) |
| 定义 | 21 ms (297 ms) | 140 ms (274 ms) | 16 ms (123 ms) |
| 文件错误 | 178 ms (2.2 s) | 1.7 s (5.1 s) | 377 ms (15 s) |

`oma-code` 每次提问都启动新进程，没有索引，两次调用之间也不占用内存。另外两个则是带索引的服务器。在另外三个仓库上，不做任何预热时，Serena 在 5 到 22 s 后给出首次回答，Gortex 在 16 到 47 s 后给出，而 `oma-code 0.3.0` 只需 0.1 s。测试结束时，服务器占用了 0.2 到 2.8 GB 内存。

### 交给智能体使用时

这些问题只能说明答案是否正确，不能说明智能体借助它能否把活干得更好。2026 年 12 月 27 日的一项小试验考察了这一点：Claude Code 搭配 Sonnet 5.6 在三个公开项目中完成了三项任务，分别仅用文本搜索、使用 `oma-code 0.3.1`、使用 Serena 2.1.0 和使用 Gortex 0.64.14 各跑了两次。全部 24 次运行都解决了各自的任务，因此这项试验无法说明哪个工具能帮助解决更多任务。也没有任何工具降低模型的费用。这项费用取决于模型在任务中读写了多少文本，而不是工具回答得有多快。与仅用文本搜索相比，`oma-code` 的费用是其 1.12 倍，Serena 是 1.10 倍，Gortex 是 1.63 倍。对 `oma-code` 和 Serena 来说，这可能只是偶然。在试验所用的 Windows 电脑上，Gortex 在改动后几乎从不报告错误，因此它的数字在其他环境下可能会不同。

### 不公平或不确定的地方

- 问题由我们自己编写，答案也由我们自己评判。问题尚未公开，因为后续版本还会继续回答这批问题，所以其他人目前还无法复现这项测试。
- Serena 和 Gortex 运行在若干有文档记录的配置中表现最好的一种，索引已提前建好，超时限制也比普通用户更宽。Python 方面对 Serena 测试了两种配置：使用 Pyright 答对 297 题，使用 `ty` 答对 287 题。问题类型来自以 Serena 为工具的智能体。
- 引用、定义和错误的参考答案来自工具本身所用的引擎。Serena 运行的 Pyright、`tsserver` 和 Dart 分析服务器给出了第一份清单；`oma-code` 内置的 TypeScript 7 和 `ty` 对 TypeScript 和 Python 进行了核对。两者有分歧的地方，我们直接读了代码。
- `oma-code` 在此前一次同类测试后做过修复。测试只覆盖了它支持的三种语言。另外两个工具支持更多语言，而且还能编辑代码、重命名和追踪调用。
- 三个工具不是交替提问的，测试期间电脑也在跑其他任务。微小的时间差异没有意义。

全部问题类型、前一次测试及测试条件：[`crates/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/crates/README.md#benchmark)。`oma-code` 能回答什么以及如何配置：[Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md#oma-code)。
