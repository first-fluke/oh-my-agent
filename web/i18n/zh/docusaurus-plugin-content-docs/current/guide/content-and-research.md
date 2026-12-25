---
title: "指南：内容与研究工作流"
sidebar_label: 概览
description: 为 PDF、HWP 和 Office 提取、语音、学术与 Web 研究、幻灯片、图像、视频、代码讲解、图表、市场研究、回顾、翻译及学术写作选择合适的 oh-my-agent 路径，并了解各自的前置条件。
---

# 内容与研究工作流

先确定需要的产物，再选择能生成可审阅结果的最小命令或技能入口。表格最后一列链接到有独立指南的能力。

| 需求 | 入口 | 前置条件 | 首个结果 | 指南 |
|---|---|---|---|---|
| 提取 PDF | `oma-pdf` 技能，或下方的 `uvx opendataloader-pdf` 命令 | `uv`（用于 `uvx`）、Java 11+；韩语和英语扫描件需要 Bun | Markdown、文本、JSON 或简短提取报告 | [见下文](#extract-pdf-content) |
| 提取 HWP、Word、Excel 或 PowerPoint 文件 | `oma-hwp` 技能和 `bunx kordoc@latest` | Bun | Markdown 或结构化 JSON/分块 | [见下文](#extract-hwp-family-documents) |
| 播放语音或转录音频 | `/oma-voice`, `oma voice` | 运行在 `127.0.0.1:17493` 上的 Voicebox 应用，或 `127.0.0.1:3900` 上的 VoiceStudio | 音频和清单，或 `transcript.md` 与清单 | [见下文](#generate-speech-or-transcribe-audio) |
| 查找并验证论文 | `oma scholar` | 无；可选 `S2_API_KEY`、`OPENALEX_API_KEY` | 搜索结果、获取的 sidecar 或 lint 报告 | [见下文](#search-and-validate-scholarly-material) |
| 搜索 Web 或获取页面 | `oma-search` 技能、`oma search` | 可选 Chrome、Python `curl_cffi`、`yt-dlp`、`gh`（用 `oma search doctor` 检查） | stdout 上的 JSON | [CLI 命令：search](../cli-interfaces/commands.md#search) |
| 制作演示文稿 | `oma-slide` 技能和 `oma slide` | Chrome，或 `OMA_CHROME_PATH` | 已验证的 HTML 幻灯片和可选导出文件 | [见下文](#slides-and-presentations) |
| 生成图像 | `oma-image` 技能、`oma image generate` | `POLLINATIONS_API_KEY`、`codex login` 或已登录的 `agy` 之一 | `.agents/results/images/` 下的图像和 `manifest.json` | [图像生成](./image-generation.md) |
| 制作短视频、讲解视频或演示视频 | `/video`、`oma video` | Node.js 22+、FFmpeg，然后运行 `oma video doctor --install` | `.agents/results/videos/` 下的运行目录；`oma video render` 后得到 MP4 | [视频生成](./video-generation.md) |
| 用一个页面讲解变更或主题 | `/explain`、`oma explain` | 变更模式需要 git；PR 引用需要 `gh` | `.agents/results/explain/` 下的自包含 HTML | [代码讲解器](./code-explainer.md) |
| 代码库或 wiki 的交互式知识图谱 | `/explain`（`understand-anything` 路线） | 查询需要已有的 `.ua/knowledge-graph.json`；构建插件需要 Bun（和 Node.js 22+） | `.ua/` 中的知识图谱、入门指南、diff 叠加层，或 `127.0.0.1` 上的仪表盘 | [代码讲解器](./code-explainer.md#interactive-knowledge-graphs-understand-anything-route) |
| 交互式架构图 | `/architecture`（结构图路线） | Node.js 18+ | Mermaid 块，以及上游 `archify` 技能生成的 `.archify.html` | [图表引擎](./diagram-engine.md) |
| 带供应商 logo 的技术栈海报 | `/architecture`（技术栈路线） | Python 3.9+，获取 logo 需要网络 | Mermaid 代码块，另有上游 stack-diagram 技能生成的 `.stack.html` | [图表引擎](./diagram-engine.md#stack-posters-stack-diagram) |
| 社区市场研究 | `oma-market` 技能、`oma market` | Python 3.12+ | `.agents/results/market/` 下的简报 | [市场研究](./market-research.md) |
| 汇总智能体对话 | `/recap`、`oma recap` | 无 | CLI 输出回顾 JSON；`/recap` 生成带日期的 Markdown 回顾 | [见下文](#recap-agent-conversations) |
| 审阅或修改产品文案 | `/unslop` | `oma-unslop` 技能 | 审阅意见或修改后的文案 | [文案审阅](../core-concepts/workflows.md#unslop) |
| 翻译或审阅本地化文本 | `oma-translation` 技能 | 无 | 目标语言文本或有证据支持的审阅结果 | [见下文](#translate-or-review-localized-content) |
| 起草或审计学术文本 | `oma-academic-writing` 技能 | 无 | 草稿、修订稿或带 Claim-Evidence Map 的合规报告 | [见下文](#draft-or-audit-academic-writing) |

本页的 `oma` 命令名称都是已注册的公共命令。`uvx`、`bunx` 和 `bun` 是由所属技能记录的外部转换工具。其余[技能](../getting-started/glossary.md#skill)通过自然语言或斜杠命令进入，没有单独的 `oma pdf`、`oma hwp`、`oma translation` 或 `oma academic-writing` 命令。

## 提取 PDF 内容 {#extract-pdf-content}

输入是 PDF，且输出需要供人、LLM 或检索管线读取的结构时，使用 `oma-pdf` 技能。技能会先探测文本层，再选择标准或标记结构提取；扫描件则选择 OCR 路径。

快速检查文本层时，打印少量页码范围，不创建输出文件：

```bash
uvx opendataloader-pdf "<input.pdf>" -f text --pages 1-3 --to-stdout -q
```

提取 Markdown：

```bash
OUT=".agents/results/pdf/<document>"
uvx opendataloader-pdf "<input.pdf>" --format markdown --output-dir "$OUT"
```

大型文档可使用 `--pages` 选择页码范围。文本层可读时，继续使用标准提取。如果存在标记结构但阅读顺序不佳，重试 `--use-struct-tree`；表格损坏时，切换到 OCR 前先尝试 kordoc (`--ocr-mode off`)、`--table-method cluster` 或 `--markdown-with-html`。

没有 Java 或 `uv` 时，带文本的 PDF 仍可用 kordoc 转换。它可能丢失部分标题，并在多栏和带框的页面上打乱文字顺序，因此可以的话请使用 Java 路径。请保留 `--ocr-mode off`：OCR 模型下载后，默认设置还会读取图片，1.5 秒可能变成 100 秒。

```bash
bunx kordoc@latest "<input.pdf>" -o "<output.md>" --table-format gfm --ocr-mode off
```

对于扫描版或基于图像的 PDF，先确认语言。kordoc 无需服务器即可读取韩语和英语扫描件。对其他文字，它会输出乱码并仍然以成功状态退出。韩语文本会丢失很多词间空格。

```bash
bunx kordoc@latest "<input.pdf>" -o "<output.md>" --table-format gfm --ocr-mode on
```

对于其他任何文字，或需要公式和图片描述时，先启动混合服务器，再运行混合转换器：

```bash
# Terminal 1: leave this local server running while the conversion runs.
uvx --from "opendataloader-pdf[hybrid]" opendataloader-pdf-hybrid \
  --port 5002 --force-ocr --ocr-lang "ja,en"
```

在第二个终端中定义输出目录并运行转换器：

```bash
OUT=".agents/results/pdf/<document>"
uvx opendataloader-pdf --hybrid docling-fast --hybrid-mode full \
  "<input.pdf>" --format markdown --output-dir "$OUT"
```

成功的产物是选定输出目录中的 Markdown 或文本文件，并附有页数和质量备注。加密 PDF 需要解锁后的副本或密码。大型文件可能需要使用不同页码范围和输出目录，以免重复运行覆盖相同的基本文件名。不要把 OCR 猜测当成源事实，应报告不确定或缺失的表格。

## 提取 HWP 和 Office 文档 {#extract-hwp-family-documents}

对 `.hwp`、`.hwpx`、`.hwpml`、`.docx`、`.xlsx` 和 `.pptx` 文件使用 `oma-hwp`。它通过 Bun 运行 `kordoc`，并把每个表格写成 GFM 管道表格。它只读取这些文件，不创建或编辑；要做成幻灯片的 PPTX 交给 `oma-slide`。

```bash
OUT=".agents/results/hwp/<document>.md"
bunx kordoc@latest "<input.hwp>" -o "$OUT" --table-format gfm
```

批量处理时使用明确的输出目录：

```bash
bunx kordoc@latest "./incoming/*.hwpx" -d ".agents/results/hwp" --table-format gfm
```

默认输出为 Markdown。需要结构化 AST 时使用 `bunx kordoc@latest "<input.hwp>" --format json`；需要面向检索的分块时使用 `--format chunks`。转换选项 `--dedupe-headers`、`--keep-empty-cols` 和 `--inline-images` 控制常见的表格和图像情况。将结果交给其他技能前，检查标题、嵌套或合并表格、列表、图像、脚注和链接。

`bun` 和 `bunx` 是前置条件；首次运行会安装约 400 MB。空输出可能表示内容是扫描图像，请加上 `--ocr-mode on` 重新运行。它内置韩语和英语 OCR，首次使用时下载约 18 MB 的模型。对于有密码保护的 HWP 文档，请通过 `KORDOC_PASSWORD` 传入密码；加锁的 Office 文件无法打开。受 DRM 限制的材料可能不完整。PDF 输入交给 `oma-pdf`。

## 生成语音或转录音频 {#generate-speech-or-transcribe-audio}

`oma voice` 通过本地 Voicebox 应用或 VoiceStudio 后端，把文本变成 WAV 文件，把音频文件变成转录稿：

```bash
oma voice say "The build is ready for review." --profile narrator --output-file done.wav
oma voice transcribe ~/Downloads/standup.m4a --output-file standup.md
```

在智能体中，`/oma-voice` 负责选择声音、询问必须询问的事项，并运行这些命令：

```text
/oma-voice "The build is ready for review."
/oma-voice --profile prof_warm_korean "다음 단계 진행 준비됐어요"
/oma-voice transcribe ~/Downloads/standup.m4a
```

生成语音需要语音配置文件，转录则不需要。长文本由 Voicebox 自行切分，因此最多 50,000 个字符可以原样发送。生成音频文件时不会播放；只有通知会朗读出来。转录接受不超过 30 分钟的音频。两个命令都会写入清单，未指定 `--output-file` 时结果放在 `.agents/results/voice/` 下；选项见 [`oma voice`](../cli-interfaces/commands.md#voice)。通知模式通常留在 Voicebox Captures 中，不会写入本地音频文件。

通知和新声音使用 Voicebox 的本地 MCP 端点 `http://127.0.0.1:17493/mcp`。首次使用时会将 Voicebox 注册到智能体，Voicebox 桌面应用提供语音配置文件。该技能通过 `tools/list` 发现实际的 MCP 工具名称，然后使用 `voicebox_speak` 和 `voicebox_list_profiles`。如果没有配置文件，请在 Voicebox 中创建一个，或让智能体设计一个（克隆声音需要声音所有者的许可）。如果服务器不可用，请检查本地健康端点，并在重试前重启 Voicebox。

如需改用 [VoiceStudio](https://github.com/debpalash/VoiceStudio)，请在 `.agents/oma-config.yaml` 中将 `voice.backend` 设为 `voicestudio`；保留 `auto` 时，Voicebox 未运行就会使用 VoiceStudio。技能会加载上游 `voicestudio` 技能，使用 VoiceStudio 配置档 ID，并在克隆或设计声音、下载模型之前先征得确认。`oma video` 旁白也遵循同一设置。

## 搜索并验证学术材料 {#search-and-validate-scholarly-material}

使用 `oma scholar` CLI 处理 Knows sidecar 和论文元数据。搜索与解析属于发现操作；`get` 获取记录或选定的部分；`lint` 是共享前的检查门槛。

```bash
oma scholar search "vision language action" --limit 10
oma scholar search --year-min 2024 "vision language action"
oma scholar resolve "Attention Is All You Need"
oma scholar get "10.48550/arXiv.1706.03762"
oma scholar get --section statements "knows:generated/reconvla/1.0.0"
oma scholar cite "10.1109/CVPR.2016.90" --style apa
oma scholar lint paper.knows.yaml
oma scholar lint --lenient paper.knows.yaml
oma scholar lint --fail-on-warning paper.knows.yaml
```

`search` 会同时查询 Knows 和 OpenAlex，OpenAlex 没有结果时再查询 Semantic Scholar。`--section` 可请求 `statements`、`evidence`、`relations`、`artifacts` 或 `citation`。本地组装期间预期存在悬空跨记录引用时使用 `--lenient`；严格 CI 门槛使用 `--fail-on-warning`。搜索结果或获取的 sidecar 只能作为发现证据，不能证明论文支持每个结论。在智能体中生成或修订 sidecar 后，再运行 `oma scholar lint`，然后分享。`cite` 根据 DOI 注册机构的记录，为 DOI 或 `arXiv:<id>` 输出 BibTeX、APA 或 IEEE 格式（`--style`）的参考文献；记录中没有的字段会省略。

如果远程服务超时，重试更宽泛的查询，或让 CLI 使用回退服务；`--always-fallback` 即使在 OpenAlex 有结果时也会查询 Semantic Scholar。Semantic Scholar 返回 429 可能是匿名池达到限制；稍后重试，或设置 `S2_API_KEY`。没有密钥时，OpenAlex 每天约可搜索 100 次，并由同一 IP 地址的所有人共享；免费的 `OPENALEX_API_KEY` 让你独享 1,000 次。如果 sidecar 出现 provenance 枚举错误，请使用 `tool`、`person` 或 `org`；如果仍有关系密度警告，只在来源确实支持时添加证据关系。

## 幻灯片与演示文稿 {#slides-and-presentations}

交付物是固定画布的演示文稿时，使用 `oma-slide`。创作技能在 1920×1080 画布中写入 HTML 片段，CLI 负责验证几何布局、打包演示文稿并导出。

```bash
DECK_DIR=".agents/results/slides/<session-id>"
oma slide create --output-dir "$DECK_DIR"
# author slide-01.html and meta.json in "$DECK_DIR"
oma slide validate --workspace "$DECK_DIR" --output json
oma slide preview --workspace "$DECK_DIR"
oma slide bundle --workspace "$DECK_DIR"
```

仅在验证后导出：

```bash
oma slide export pdf --workspace "$DECK_DIR" --output-file "$DECK_DIR/out/deck.pdf"
oma slide export png --workspace "$DECK_DIR" --output-dir "$DECK_DIR/out/png" --resolution 1080p
oma slide export pptx --workspace "$DECK_DIR" --output-file "$DECK_DIR/out/deck.pptx"
```

需要单页检查时使用 `--slide <file>`，其他进程需要结果时，将 `--report-file <path>` 与 JSON 输出配合使用。`slide import pptx <file>` 会启动导入工作流；`slide asset fetch-video <url>` 会下载视频素材；`slide style list|preview|get <slug>` 会检查样式。验证和导出需要 Chrome/puppeteer；可执行文件无法自动发现时设置 `OMA_CHROME_PATH`。如果验证经过三次自动修复仍无法收敛，请根据报告的几何问题编辑受影响的片段。

在 PPTX 中，文字以文本框的形式放在每张幻灯片的图片之上，因此可以编辑。如果文本框无法呈现与幻灯片相同的外观，文字就会留在图片中：旋转、被裁切、被遮挡、带阴影、两端对齐或渐变的文字，从右到左书写的文字，以及 SVG、canvas 或 CSS `content` 中的文字。形状、图表和列表标记始终属于图片。导出时会显示有多少段文字可以编辑、多少段留在图片中，以及这些文字使用的字体。没有这些字体的电脑会改用其他字体，因此行会变长或在别处换行。请在那台电脑上安装这些字体，或使用 `--pictures-only` 导出，让所有文字都留在图片中。

### 可编辑的 PowerPoint（native-pptx 路线） {#editable-powerpoint-native-pptx-route}

交付物必须是可编辑的 PowerPoint 文件时，`oma-slide` 切换到 `native-pptx` 路线。同一路线也负责：在保留原有设计的同时填写或编辑已有 PPTX，把 PDF、DOCX、XLSX 或 URL 转成演示文稿，构建可复用的品牌、样式、布局或演示文稿模板，以及带旁白的 PPTX 或 MP4。网页、动画和 Canva 演示文稿仍走上面的 HTML 路线。

该路线运行上游 [ppt-master](https://github.com/hugohe3/ppt-master) 技能（MIT，作者 Hugo He），并且不修改它。`oma-slide` 使用已为你的运行时安装的副本；否则为该任务加载 [OMA 审阅过的版本](../core-concepts/skills.md#skills-from-other-repositories)。

ppt-master 编写 SVG 页面，并导出原生的 DrawingML 形状、文本框、图表和表格，因此 PPTX 落在项目 `.agents/results/slides/<session-id>/` 下的 `exports/` 目录。它的 Python 脚本需要该技能 `requirements.txt` 里的包；`oma-slide` 会先询问，再把它们装进 `uv` 虚拟环境。如果你拒绝，它会改提供 HTML 路线。这条路线上的 AI 图像用 `oma-image` 生成，其余流程由 ppt-master 自己的关卡和确认界面决定。

## 回顾智能体对话 {#recap-agent-conversations}

使用 `/recap`（或请智能体做回顾）生成基于证据的工作摘要；它会运行 `oma recap` 收集历史记录。日历日期和滚动时间窗口是不同的输入：

```bash
# A calendar day
oma recap --date "$(date +%F)" --json

# A week or any range of days, both ends included
oma recap --since 2026-12-21 --until 2026-12-25 --json

# A rolling 24-hour window ending now
oma recap --json

# A rolling multi-day window, capped at 30 days
oma recap --window 7d --tool claude,codex --json
```

这些命令会打印收集到的历史记录（默认为终端文本，使用 `--json` 时为 JSON，使用 `--mermaid` 时为 Mermaid 甘特图），而 `--graph` 则改为在浏览器中打开交互式图；CLI 本身不写入任何文件。`/recap` 会把 Markdown 回顾保存在 `.agents/results/recap/` 下，通常单日回顾使用 `{date}.md`，时间范围使用 `{start-date}~{end-date}.md`。回顾按工作内容分组，分别标记已请求、进行中和已完成的工作，并记录缺失的工具历史。需要更窄范围时，使用 `--top` 或 `--sort`。如果 CLI 不可用，技能可以使用已记录的 Claude 历史回退路径，但必须说明覆盖范围缩小。

使用 `oma retro` 进行基于 Git 的工程回顾。它回答的问题不同于对话回顾，还可以通过 `--compare` 比较相邻时间窗口。

## 翻译或审阅本地化内容 {#translate-or-review-localized-content}

`oma-translation` 适用于 UI 字符串、文档、报告、营销文案或学术文本。用自然语言调用，或使用 `/oma-translation` 技能入口；没有公开的 `oma translation` 命令。

向技能提供源文本、目标区域设置、内容类型，以及任务是翻译、审阅还是源代码差异同步。技能在可用时从技能资源中加载匹配的语言配置，保留占位符、链接、Markdown 结构和受保护语法，并遵循项目现有译文和术语表。长文档或审阅还会应用翻译评分标准。如果没有目标语言配置，技能会使用共享规则，并在说明中指出这一限制。

对于文档，应在锚点和命令示例确定后翻译稳定的英文页面。CLI 名称、标志、路径、环境变量和代码块必须保持不变，只翻译周围说明，并根据英文结构验证目标页面。源文含义不明确时，应标记问题，不要默默猜测。

## 起草或审计学术写作 {#draft-or-audit-academic-writing}

使用 `oma-academic-writing` 处理论文、报告、文献综述、分析、执行摘要、结论和修订，并以提交语言写作。选择一种模式，并提供评分标准或源文本约束：

```text
Draft a literature review in draft mode from these sources. Include a Claim-Evidence Map.
Revise this section in revise mode against the quoted rubric below.
Review this draft in review mode and return the compliance report with recommended fixes.
```

`draft` 返回正文、Writing Notes 和 Claim-Evidence Map。`revise` 返回原文与修订块及具体改动。`review` 返回关于句子结构、动词、限定语、具体性、反 AI 模式、段落清晰度、节奏和 claim-evidence 对齐的 PASS/FAIL 结果。技能会完整读取现有草稿以执行 revise/review，弱化或删除缺少支持的论断，并直接用提交所要求的语言写作。

起草前使用 `oma scholar` 发现来源并获取 sidecar 证据。如果缺少引用或评分标准，将论断标为待定，或询问缺少的约束；不要用臆造来源填补空白。返回正文及其证据图或审计报告，以便读者追溯其中的论断。

## 故障恢复检查表 {#recovery-checklist}

| 症状 | 下一步 |
|---|---|
| 输出为空或结构严重损坏 | 检查输入类型，然后为 PDF 选择标记结构、表格或 OCR 模式；对于 HWP 和 Office 文件，确认 Bun，并对只有图像的页面用 `--ocr-mode on` 重新运行。 |
| 本地技能无法连接 | 修改内容请求前，检查所属本地服务或 CLI（`Voicebox`、`Chrome`、`uvx`、`bunx`）。 |
| 研究结果过少 | 扩大查询范围，检查回退或来源状态，并在报告中保留不确定性。 |
| 幻灯片导出失败 | 运行 `oma slide validate --workspace <dir> --output json`，修复几何或字体问题，然后重试导出。 |
| 回顾夸大了完成情况 | 重新检查回执和产物；单独的提示或工具调用不能证明工作已完成。 |
| 翻译改动了代码语法 | 恢复受保护名称，重新运行结构检查，然后再审阅文本质量。 |
| 学术文本包含缺少支持的论断 | 删除或弱化该论断，通过 scholar 路径补充证据，然后重新运行 Claim-Evidence Map。 |

## 后续步骤 {#next-steps}

- [图像生成](./image-generation.md)、[视频生成](./video-generation.md)、[代码讲解器](./code-explainer.md)、[图表引擎](./diagram-engine.md)和[市场研究](./market-research.md)：上表中各项能力的指南
- [CLI 命令](../cli-interfaces/commands.md)和 [CLI 选项](../cli-interfaces/options.md)：完整的已注册 CLI 路径和选项别名
- [配置参考](./configuration-reference.md)：`pdf`、`hwp`、`voice` 和 `scholar` 配置区段
