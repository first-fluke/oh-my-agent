---
title: "指南：图表引擎（archify 和 stack-diagram）"
sidebar_label: 图表
description: "oh-my-agent 如何把结构图交给上游 tt-a1i/archify 技能（Mermaid 是文本 SSOT，也是后备方案），把技术栈海报交给 Caru-ini/stack-diagram。两者都只通过技能路由完成，没有专门的 oma 命令，也没有配置键。"
---

# 图表引擎

`/architecture`（ADR、建议、审阅）和 `/explain`（可选的 archify sidecar）都可以生成交互式图表。`/architecture` 的 Markdown 产物始终包含 **Mermaid** 块：它是持久的文本 SSOT，可以在 Git 中比较差异。`/explain` 默认绘制内联 SVG 图表。

需要交互式 HTML 图表时，oh-my-agent 使用两个上游智能体技能，方式与 `oma-slide`（`ppt-master`）和 `oma-explanation`（`Understand-Anything`）相同，**没有 `oma diagram` CLI，也没有 `diagram:` 配置键**：

- **结构图路线：[archify](https://github.com/tt-a1i/archify)**（Apache-2.0，Node ≥ 18，没有运行时依赖）：把类型化 JSON IR 转换成经过验证的交互式 HTML 图表（深色和浅色主题、平移缩放、搜索、关系追踪、PNG/SVG/WebM 导出）。
- **技术栈路线：[stack-diagram](https://github.com/Caru-ini/stack-diagram)**（MIT，Python 3.9+，获取 logo 需要网络访问）：把供应商产品组成的技术栈或基础设施拓扑转换成带官方供应商 logo 的 HTML 海报。

Mermaid 不会被移除：它始终是 Markdown 产物中的文本 SSOT。两个上游技能生成的 HTML 文件是放在产物旁边的派生文件，只链接，绝不嵌入。

---

<a id="always-the-latest-archify--nothing-to-install"></a>
## 加载上游技能 {#load-the-upstream-skills}

你不需要安装任何东西。智能体使用已为你的运行时安装的副本；对于 `archify`，还会使用 `ARCHIFY_HOME` 指定的文件夹。都没有时，它会为当前任务加载 [OMA 审阅过的版本](../core-concepts/skills.md#skills-from-other-repositories)。它读取该文件夹（`$SKILL_DIR`）中的 `SKILL.md`，并从那里运行上游脚本。

如果 skills CLI 因自身的安全审计而拒绝 `archify`，只有在你点名要求 `archify` 时，智能体才会询问你。其他情况下，你会得到 Mermaid 图表。

---

## 选择路线 {#route-selection}

共享协议位于 `.agents/skills/_shared/conditional/diagram-engine.md`：

| 信号（以最先匹配的为准） | 路线 |
|---|---|
| 提示中点名 `archify` | 结构图（`archify`） |
| 提示中只要求 Mermaid | 结构图（仅 Mermaid） |
| 提示中点名 `stack-diagram`，或要求供应商 logo | 技术栈 |
| 大多数节点是供应商的产品或服务（AWS、Vercel、Postgres、Hono 等），并且你需要技术栈、基础设施或部署拓扑 | 技术栈 |
| 边界、调用顺序、数据流、生命周期或任何 ADR 结构 | 结构图（能解析 `archify` 时用它，否则用 Mermaid） |

---

## 结构图路线（`archify` ↔ Mermaid） {#structural-route-archify--mermaid}

当某项决策改变结构时，`/architecture` 遵循以下顺序：

1. 始终先编写 Mermaid 块。
2. 按上文所述加载 `archify`。如果它不可用，或缺少 Node.js ≥ 18，则只交付 Mermaid 并说明原因。
3. 阅读 `$SKILL_DIR/SKILL.md`、匹配的 schema 和一个示例，然后按照 Mermaid 拓扑的含义编写 `<artifact-stem>.archify.json`。
4. 直接通过 `$SKILL_DIR/bin/archify.mjs` 运行 `validate` → 修复 → `deliver`，并设置 `ARCHIFY_UPDATE_CHECK_DISABLED=1`（技能不会联网查找更新）：

```bash
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" validate architecture adr-auth.archify.json --quality showcase --json
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" deliver  architecture adr-auth.archify.json adr-auth.archify.html --quality showcase --json
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" visual-check adr-auth.archify.html --json   # optional; exit 2 = no Chrome
```

5. 修复有明确上限：规格通过、触发 archify 的收敛规则、修复尝试达到 3 次 / 10 分钟（`/architecture`）或 2 次 / 5 分钟（`/explain`），或同一诊断重复出现时停止。不得为了通过检查而删除语义标签。
6. 在 Markdown 产物旁链接 HTML，绝不嵌入。

```mermaid
flowchart TD
  pick["Pick route in diagram-engine.md"] --> author["Author the Mermaid block"]
  author --> resolve{"archify skill resolves?"}
  resolve -->|no| mermaidOnly["Deliver Mermaid and report skip reason"]
  resolve -->|yes| spec["Author .archify.json from Mermaid using SKILL.md + schemas"]
  spec --> loop["validate and repair (bounded)"]
  loop -->|passes| deliver["deliver .archify.html"]
  loop -->|"bound or convergence reached"| keep["Keep Mermaid, leave .archify.json, report diagnostics"]
  deliver --> link["Link .archify.html from Markdown"]
```

### `/architecture` {#architecture}

只用于结构性决策（边界、依赖、数据流）。输出与 Markdown 产物一起放在 `docs/decisions/` 或 `.agents/results/architecture/` 下：

```text
adr-notification-service.md            # Mermaid block + "Interactive:" link
adr-notification-service.archify.json  # frozen spec (kept even on failure)
adr-notification-service.archify.html  # delivered viewer
```

### `/explain` {#explain}

这是可选功能：在提示中请求即可（`/explain 640 with archify`）。讲解器自身的契约（单个自包含文件、CSS 变量主题）不允许嵌入另一个完整 HTML 文档。因此，智能体会按照 `diagram-engine.md` 解析上游 `archify` 技能，根据讲解文档中主要的 `flow` 或 `sequence` 图表生成 `{date}-{slug}.archify.html`（以及 `.archify.json`，最多 2 次尝试 / 5 分钟），并用普通的相对锚点链接它。缺少该技能或 sidecar 失败都不会阻止讲解文档交付。

---

## 技术栈海报（`stack-diagram`） {#stack-posters-stack-diagram}

当图表是技术栈或基础设施拓扑、节点是供应商产品（AWS、Vercel、Postgres 等），并且你要求带 logo 时，`/architecture` 会走**技术栈路线**。

- 加载：如上文所述。无法加载该技能时，工作流回退到结构图路线，并明确说明。
- 输出：Markdown 产物旁的 `<artifact-stem>.stack.html`，在 Diagram 区段下以 `Stack: …` 链接。Mermaid 块仍是 SSOT。
- 仅生成 HTML。上游的 PNG 和 draw.io 文件及其截图检查需要 Playwright + Chromium；oma 绝不会安装或运行它们。
- 除非你明确要求发布，否则跳过上游的图库上传（`share.py`）。
- 上限：2 次构建尝试，总计 5 分钟；`build.py` 干净运行通过即为验收标准。

在提示中说“archify”可强制走结构图路线，说“stack-diagram”或“with logos”可强制走技术栈路线。

---

## 失败模式 {#failure-modes}

| 情况 | 结果 |
|---|---|
| 无法解析上游技能（离线、缺少 `bunx`、缺少 Node/Python） | 交付 Mermaid（或 `/explain` 的主 HTML），并报告跳过或失败的原因 |
| `archify` 的 `validate` 始终无法收敛 | Mermaid 仍是交付图表；为人工检查保留最后的 `.archify.json`，并逐字报告诊断信息 |
| `visual-check` 缺少 Chrome | 报告为 `skipped`，绝不报告为通过 |
| `stack-diagram` 的 `build.py` 在 2 次尝试或 5 分钟后仍失败 | Mermaid 仍是交付图表；源 HTML 保留在旁边，并报告最后一个错误 |

---

## 后续步骤 {#next-steps}

- [代码讲解器](./code-explainer.md)：`/explain`、它可选的 archify sidecar 以及 `Understand-Anything` 路线
- [`/architecture` 工作流](../core-concepts/workflows.md#architecture)：携带 Mermaid 块的 ADR 和审阅
- archify 上游：[tt-a1i/archify](https://github.com/tt-a1i/archify)
- stack-diagram 上游：[Caru-ini/stack-diagram](https://github.com/Caru-ini/stack-diagram)
