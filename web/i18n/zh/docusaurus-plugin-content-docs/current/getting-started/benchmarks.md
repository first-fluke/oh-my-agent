---
title: 基准测试
description: 五个 Claude Code 框架基于完全相同的提示构建同一款儿童 3D 学习平台 MVP。这次试跑说明它们如何工作、花费多少，而不是哪个更好。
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
