---
title: Các agent
description: Tham chiếu cho danh mục skill của OMA (được tạo từ SKILL.md), các vai trò dispatch, định nghĩa agent và các bản chiếu native của chúng, quy tắc theo từng skill, ủy quyền và làm rõ, quy tắc phạm vi, chiến lược workspace, vòng lặp review của điều phối và bộ nhớ runtime.
---

# Các agent

OMA tách [skill](../getting-started/glossary.md#skill), vai trò dispatch và [định nghĩa agent](../getting-started/glossary.md#agent-definition). Skill định tuyến và tải hướng dẫn theo lĩnh vực; vai trò chuẩn là danh tính runtime dùng để điều phối; định nghĩa đã lưu trong repository cung cấp cho subagent một persona native theo vendor. Các lớp này chồng lấn có chủ đích, vì vậy hãy dựa vào ranh giới task và tiêu chí chấp nhận để quyết định một skill đã đủ hay chưa.

---

## Danh mục skill {#skill-catalog}

Bảng này là danh sách chính thức các skill đã cài đặt. Bảng được `cli/scripts/generate-skill-catalog.mjs` tạo từ frontmatter của mỗi `.agents/skills/<name>/SKILL.md`; chạy script với `--check` để phát hiện drift. Phần `## References` trong SKILL.md của mỗi skill liệt kê các file tài nguyên và thời điểm cần đọc chúng.

<!-- oma:generated skill-catalog:start -->
<!-- Generated from SKILL.md frontmatter under .agents/skills by cli/scripts/generate-skill-catalog.mjs. Do not edit this block by hand. -->

| Skill | Use it for |
|---|---|
| [`oma-academic-writing`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-academic-writing/SKILL.md) | Draft and revise academic prose against a rubric, evidence, and citation requirements. Use for essays, reports, literature reviews, or academic style audits. |
| [`oma-architecture`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-architecture/SKILL.md) | Evaluate system boundaries and architectural tradeoffs. Use for architecture decisions, design reviews, and ADRs. |
| [`oma-backend`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-backend/SKILL.md) | Implement server APIs, authentication, and application data access. Schema modeling and query tuning use oma-db. |
| [`oma-brainstorm`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-brainstorm/SKILL.md) | Explore goals, constraints, and alternative approaches before choosing a design. Use when the user requests ideation or design exploration. |
| [`oma-db`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-db/SKILL.md) | Design schemas and migrations, tune queries, or plan vector retrieval and database operations. Application API implementation uses oma-backend. |
| [`oma-debug`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-debug/SKILL.md) | Diagnose a reproducible failure, fix its cause, and verify the regression. Use for crashes, incorrect behavior, and failing tests. |
| [`oma-design`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-design/SKILL.md) | Define or review a visual system, DESIGN.md, or redesign direction. Use for typography, layout, color, motion, and interaction design decisions. |
| [`oma-dev-workflow`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-dev-workflow/SKILL.md) | Configure development tasks, git hooks, CI/CD, or release automation. Use when creating or fixing a repository development workflow. |
| [`oma-docs`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-docs/SKILL.md) | Check documentation references, sync docs to code changes, and detect translation drift. Use for documentation maintenance in a repository. |
| [`oma-explanation`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-explanation/SKILL.md) | Create an offline HTML explanation of a code change (diff, PR, branch) or topic, or route codebase knowledge-graph, interactive dashboard, onboarding, domain-flow, and wiki-graph requests to Understand-Anything. |
| [`oma-frontend`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-frontend/SKILL.md) | Implement or modify web UI in React, Next.js, or Angular. Use for components, pages, styles, forms, and frontend state or data flows. |
| [`oma-hwp`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-hwp/SKILL.md) | Read HWP, HWPX, HWPML, DOCX, XLSX, and PPTX files as Markdown with kordoc: text, tables, images. Reads only, never creates or edits these files; a PPTX that is to become a deck belongs to oma-slide. |
| [`oma-image`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-image/SKILL.md) | Generate raster images, reference-guided variations, or one described change to a picture through the OMA image CLI. Use for image assets or vendor comparisons; masks, crops, and resizing use an editor. |
| [`oma-market`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-market/SKILL.md) | Research customer pain points, trends, and competitors through the OMA market engine. Use for market discovery or voice-of-customer analysis. |
| [`oma-mobile`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-mobile/SKILL.md) | Implement Flutter, React Native, native Swift, or native Kotlin Android apps. Use for mobile screens, widgets, platform integrations, and application data flows. |
| [`oma-observability`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-observability/SKILL.md) | Design or troubleshoot telemetry, SLOs, and incident diagnostics. Route to the relevant signal, system boundary, or vendor guide. |
| [`oma-orchestration`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-orchestration/SKILL.md) | Dispatch and supervise parallel specialist agents with durable task state. Use for automated multi-agent execution, to coordinate agents step by step, or to hand a task to a named vendor or model. |
| [`oma-pdf`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-pdf/SKILL.md) | Extract PDF text, headings, tables, and images into Markdown with opendataloader-pdf; Korean and English scans with kordoc. Use for PDF parsing, not PDF layout creation. |
| [`oma-pm`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-pm/SKILL.md) | Turn product requirements into scoped tasks with dependencies and acceptance criteria. Use for implementation planning and prioritization. |
| [`oma-qa`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-qa/SKILL.md) | Review changes for correctness, security, accessibility, and performance. Use for scoped quality reviews or verification plans; bug fixes use oma-debug. |
| [`oma-recap`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-recap/SKILL.md) | Summarize AI conversation histories for a specified date or period. Use for daily work recaps and cross-tool activity summaries. |
| [`oma-refactor`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-refactor/SKILL.md) | Restructure existing code while preserving observable behavior. Use for targeted technical debt or hotspot work with characterization tests. |
| [`oma-scholar`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-scholar/SKILL.md) | Search academic literature and generate, validate, or compare Knows paper sidecars. Use for claim/evidence analysis and literature synthesis. |
| [`oma-scm`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-scm/SKILL.md) | Manage Git branches, merges, conflicts, commits, and release baselines. Use for repository history and change-management operations. |
| [`oma-search`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-search/SKILL.md) | Find external documentation, web sources, or remote code with citations. Local code navigation uses the configured code tools. |
| [`oma-security`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-security/SKILL.md) | Check application source, agent skills, MCP components, leaked keys, packages, and images for security problems, validate findings, and configure scan gates. Penetration tests of a scoped web test deployment run only on a user-supplied, reviewed runtime platform. Use oma-qa for broad quality reviews and domain skills for remediation. |
| [`oma-skill-creation`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-skill-creation/SKILL.md) | Create or revise OMA skills and their references. Use for skill routing, execution contracts, conditional loading, and authoring validation. |
| [`oma-slide`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-slide/SKILL.md) | Create, import, revise, or export presentation decks through the OMA slide CLI or the ppt-master route. Use for HTML slides, editable PPTX, and PDF, PNG, or PPTX deck delivery. |
| [`oma-tf-infra`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-tf-infra/SKILL.md) | Create or review Terraform infrastructure and plans. Use for cloud resources, IAM, networking, state management, and infrastructure changes. |
| [`oma-translation`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-translation/SKILL.md) | Translate or revise localized UI strings and prose while preserving meaning, terminology, placeholders, and structure. |
| [`oma-unslop`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-unslop/SKILL.md) | Review or tighten copy for product screens, landing pages, and prose. Check page hierarchy, repetitive phrasing, and defensive copy against the audience and next action. |
| [`oma-video`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-video/SKILL.md) | Create videos through the OMA video CLI, or analyze and edit existing clips with media tools. Use for frame extraction, visual analysis, silence cuts, dubbing assembly, sound effects, scripts, and composition; audio-only work uses oma-voice. |
| [`oma-voice`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-voice/SKILL.md) | Generate or transcribe speech with Voicebox or VoiceStudio, or process existing audio locally. Use for narration, transcripts, timed speech, and loudness conversion; video editing uses oma-video. |
<!-- oma:generated skill-catalog:end -->

---

## Vai trò dispatch {#dispatch-roles}

Runtime điều phối theo vai trò chuẩn. Mỗi vai trò có đúng một định nghĩa đã lưu trong `.agents/agents/`, với frontmatter `skills:` nêu tên các skill mà nó tải. Skill được liệt kê đầu tiên sở hữu task.

| Vai trò | File định nghĩa | Cũng chấp nhận | Skill |
|------|-----------------|---------------|--------|
| `pm` | `pm-planner.md` | `pm-planner` | oma-pm |
| `architecture` | `architecture-reviewer.md` | `architecture-reviewer` | oma-architecture |
| `design` | `design-reviewer.md` | `design-reviewer` | oma-design |
| `qa` | `qa-reviewer.md` | `qa-reviewer` | oma-qa |
| `judge` | `judge.md` | | không có: `/oma-mode` giao cho nó `judge-protocol.md` |
| `engineer` | `engineer.md` | | không có: bản giao việc nêu tên chúng |
| `backend` | `backend-engineer.md` | `backend-engineer` | oma-backend |
| `frontend` | `frontend-engineer.md` | `frontend-engineer` | oma-frontend, oma-design |
| `mobile` | `mobile-engineer.md` | `mobile-engineer` | oma-mobile |
| `db` | `db-engineer.md` | `db-engineer` | oma-db |
| `debug` | `debug-investigator.md` | `debug-investigator` | oma-debug |
| `refactor` | `refactor-engineer.md` | `refactor-engineer` | oma-refactor |
| `docs` | `docs-curator.md` | `docs-curator` | oma-docs |
| `tf-infra` | `tf-infra-engineer.md` | `tf-infra-engineer` | oma-tf-infra |
| `explore` | `research-explorer.md` | `research-explorer`, `explorer` | oma-search, oma-market, oma-scholar |

Hậu tố `-agent` ở cuối cũng được chấp nhận (`qa-agent` được phân giải thành `qa`).

### File agent native {#native-agent-files}

Các định nghĩa agent trong `.agents/agents/` là nguồn sự thật. OMA chiếu chúng thành file native theo vendor cho các runtime hỗ trợ subagent tùy chỉnh:

| Runtime | File agent native |
|---------|--------------------|
| Claude Code | `.claude/agents/<name>.md` |
| Codex CLI | `.codex/agents/<name>.toml` |
| Cursor | `.cursor/agents/`, và `.grok/agents/` cho chương trình terminal mới (Grok Build 2) |
| OpenCode | `.opencode/agents/` |
| Kiro | `.kiro/agents/` |
| Grok | `.grok/agents/` |
| CommandCode | `.commandcode/agents/` |
| Qwen Code | `.qwen/agents/` |

pi không có hệ thống file agent, nên `oma agent spawn` chèn trực tiếp persona của định nghĩa vào prompt. Các file được tạo sẽ được làm mới bởi `oma link`, `oma install` và `oma update`.

### Cách một vai trò được điều phối {#how-a-role-is-dispatched}

Khi workflow ánh xạ agent vào cùng vendor với runtime hiện tại, nó dùng file agent native của runtime đó trước tiên. Task khác vendor sẽ dự phòng bằng `oma agent spawn`.

```mermaid
flowchart TD
    task["Agent task"] --> resolve["Resolve the target vendor from oma-config"]
    resolve --> free{"model_preset: free?"}
    free -->|yes| spawn["oma agent spawn"]
    free -->|no| same{"Target vendor is the current runtime and a native path is verified?"}
    same -->|yes| native["Native subagent file"]
    same -->|no| spawn
```

> **Điều phối model theo agent:** vendor, model và mức effort của mỗi vai trò lấy từ `.agents/oma-config.yaml`. Với `model_preset: auto`, mặc định cho các bản cài mới, các vai trò không có ghi đè `agents:` sẽ theo thiết lập agent và model native của runtime hiện tại; `model_preset: free` luôn điều phối qua `oma agent spawn`. Xem [Model theo agent](../guide/per-agent-models.md) để biết chi tiết cấu hình và dùng [`oma doctor --profile`](../cli-interfaces/commands.md#doctor) để kiểm tra ma trận đang hoạt động.

---

## Phân loại skill {#agent-categories}

| Phân loại | Skill | Trách nhiệm |
|----------|--------|---------------|
| **Ý tưởng** | oma-brainstorm | Khám phá ý tưởng, đề xuất hướng tiếp cận, tạo tài liệu thiết kế |
| **Kiến trúc** | oma-architecture | Ranh giới hệ thống/module/dịch vụ, phân tích kiểu ADR/ATAM/CBAM, ghi chép đánh đổi |
| **Lập kế hoạch** | oma-pm | Phân tách yêu cầu, chia task, API contract, gán ưu tiên |
| **Triển khai** | oma-frontend, oma-backend, oma-mobile, oma-db | Viết mã trong các lĩnh vực tương ứng |
| **Thiết kế** | oma-design | Design system, DESIGN.md, token, typography, màu sắc, chuyển động, accessibility |
| **Hạ tầng** | oma-tf-infra | Cung cấp Terraform đa cloud, IAM, tối ưu chi phí, policy-as-code |
| **DevOps** | oma-dev-workflow | mise task runner, CI/CD, migration, phối hợp release, tự động hóa monorepo |
| **Observability** | oma-observability | Pipeline observability, định tuyến truy vết, tín hiệu MELT+P (metrics/logs/traces/profiles/cost/audit/privacy), quản lý SLO, điều tra sự cố, tinh chỉnh transport |
| **Chất lượng** | oma-qa | Kiểm tra bảo mật (OWASP), hiệu suất, accessibility (WCAG), đánh giá chất lượng mã |
| **Gỡ lỗi** | oma-debug | Tái hiện lỗi, phân tích nguyên nhân gốc, sửa tối thiểu, test hồi quy |
| **Bản địa hóa** | oma-translation | Dịch thuật nhận biết ngữ cảnh, bảo toàn giọng điệu, phong cách và thuật ngữ lĩnh vực |
| **Điều phối** | oma-orchestration | Điều phối đa agent tự động; quy tắc điều phối dùng chung và điều phối thủ công từng bước |
| **Git** | oma-scm | Tạo Conventional Commits, tách commit theo tính năng |
| **Tìm kiếm & Truy xuất** | oma-search | Bộ định tuyến tìm kiếm cho các nguồn bên ngoài, kèm trích dẫn (tài liệu Context7, các provider web, mã từ xa qua `gh`/`glab`, fetch URL đã biết) |
| **Hồi tưởng** | oma-recap | Phân tích lịch sử hội thoại đa công cụ và tóm tắt công việc theo chủ đề |
| **Xử lý tài liệu** | oma-hwp, oma-pdf | Chuyển đổi HWP, Office (DOCX/XLSX/PPTX) và PDF sang Markdown để nạp vào LLM/RAG |
| **Tài liệu** | oma-docs | Bảo trì tài liệu: tham chiếu hỏng, tài liệu bị ảnh hưởng bởi diff, drift bản dịch và lint tài liệu đã dịch |
| **Giải thích** | oma-explanation | Bản giải thích HTML ngoại tuyến cho một thay đổi mã (diff, PR, branch, commit range) hoặc cho một chủ đề, hệ thống hay câu hỏi |
| **Viết học thuật** | oma-academic-writing, oma-scholar | Soạn thảo và audit văn phong học thuật chuẩn xuất bản; nghiên cứu, tìm kiếm và peer review bằng sidecar Knows |
| **Bảo mật** | oma-security | Quét mã nguồn ứng dụng, gói skill của agent và thành phần MCP (rà soát bằng cách đọc mã, trình quét Cisco; Deepsec hoặc Cloudflare `security-audit` khi được yêu cầu), với xác thực phát hiện độc lập và cổng CI; penetration test trên một bản triển khai web thử nghiệm có phạm vi xác định chỉ chạy trên nền tảng ARTEX do người dùng cung cấp và đã được rà soát |
| **Tái cấu trúc** | oma-refactor | Tái cấu trúc tăng dần bảo toàn hành vi, nhắm hotspot, có safety net bằng characterization test và các bước nhỏ chỉ refactor |
| **Nghiên cứu thị trường** | oma-market | Nghiên cứu pain point, xu hướng, đối thủ và discovery từ tín hiệu cộng đồng với khung SWOT/Porter's 5F/PESTEL tự bật theo ý định |
| **Soạn skill** | oma-skill-creation | Tạo và kiểm tra skill OMA |
| **Tạo media** | oma-image, oma-slide, oma-video, oma-voice | Tạo ảnh AI, deck trình chiếu HTML và PPTX chỉnh sửa được, video short/explainer/demo và TTS/STT cục bộ |

---

## Tham chiếu chi tiết agent {#detailed-agent-reference}

Các bản tóm tắt này giải thích lĩnh vực và quy tắc chính của từng skill. SKILL.md của chính skill là nguồn sự thật: phần `## References` của nó liệt kê các file tài nguyên và điều kiện để đọc từng file, nên trang này không sao chép các danh sách đó.

### oma-brainstorm

**Lĩnh vực:** Khám phá ý tưởng ưu tiên thiết kế trước khi lập kế hoạch hoặc triển khai.

**Khi nào sử dụng:** Khám phá ý tưởng tính năng mới, hiểu ý định người dùng, so sánh hướng tiếp cận. Sử dụng trước `/plan` cho các yêu cầu phức tạp hoặc mơ hồ.

**Khi nào KHÔNG sử dụng:** Yêu cầu rõ ràng (chuyển sang oma-pm), triển khai (chuyển sang agent lĩnh vực), đánh giá mã (chuyển sang oma-qa).

**Quy tắc cốt lõi:**
- Không triển khai hoặc lập kế hoạch trước khi thiết kế được duyệt
- Mỗi lần một câu hỏi làm rõ (không hỏi hàng loạt)
- So sánh hai hoặc ba hướng tiếp cận khả thi khi các phương án giúp ích cho quyết định; nếu ràng buộc để lại ít hơn, hãy giải thích lý do thay vì bịa thêm phương án
- Trình bày thiết kế từng phần, chỉ giải quyết các lựa chọn quan trọng còn mở
- YAGNI: chỉ thiết kế những gì cần thiết

**Quy trình:** Workflow `/brainstorm` chạy 7 bước: Ngữ cảnh, Câu hỏi, Hướng tiếp cận (có thể khởi đầu bằng TRIZ-lite), Thiết kế, Review mù, Tài liệu (lưu vào `docs/decisions/`), Chuyển sang `/plan`.

---

### oma-architecture

**Lĩnh vực:** Kiến trúc phần mềm/hệ thống, bao gồm ranh giới module và dịch vụ, phân tích đánh đổi, tổng hợp các bên liên quan và ghi chép quyết định.

**Khi nào sử dụng:** Lựa chọn hoặc đánh giá kiến trúc hệ thống, xác định ranh giới module/dịch vụ/sở hữu, so sánh các phương án kiến trúc với đánh đổi rõ ràng, điều tra các vấn đề kiến trúc (khuếch đại thay đổi, phụ thuộc ẩn, API vụng về), ưu tiên các khoản đầu tư kiến trúc hoặc tái cấu trúc, viết khuyến nghị kiến trúc hoặc ADR.

**Khi nào KHÔNG sử dụng:** Hệ thống trực quan/thiết kế (dùng oma-design), lập kế hoạch tính năng và phân tách task (dùng oma-pm), triển khai Terraform (dùng oma-tf-infra), chẩn đoán lỗi (dùng oma-debug), đánh giá bảo mật/hiệu suất/accessibility (dùng oma-qa).

**Phương pháp luận:** Định tuyến chẩn đoán, so sánh design-twice, phân tích rủi ro kiểu ATAM, ưu tiên kiểu CBAM, ghi chép quyết định kiểu ADR.

**Quy tắc cốt lõi:**
- Chẩn đoán vấn đề kiến trúc trước khi chọn phương pháp
- Sử dụng phương pháp nhẹ nhất đủ cho quyết định hiện tại
- Phân biệt thiết kế kiến trúc với thiết kế UI/trực quan và với triển khai Terraform
- Chỉ tham vấn các agent bên liên quan khi quyết định đủ xuyên suốt để biện minh chi phí
- Chất lượng khuyến nghị quan trọng hơn vở kịch đồng thuận: tham vấn rộng, quyết định rõ ràng
- Mỗi khuyến nghị phải nêu giả định, đánh đổi, rủi ro và các bước xác thực
- Luôn ý thức chi phí mặc định: chi phí triển khai, chi phí vận hành, độ phức tạp nhóm, chi phí thay đổi trong tương lai

---

### oma-pm

**Lĩnh vực:** Quản lý sản phẩm, bao gồm phân tích yêu cầu, phân tách task và API contract.

**Khi nào sử dụng:** Chia nhỏ tính năng phức tạp, xác định tính khả thi, ưu tiên công việc, định nghĩa API contract.

**Quy tắc cốt lõi:**
- Thiết kế API-first: định nghĩa contract trước task triển khai
- Mỗi task có: agent, tiêu đề, tiêu chí chấp nhận, ưu tiên, phụ thuộc
- Tối thiểu hóa phụ thuộc để tối đa thực thi song song
- Bảo mật và kiểm thử là phần của mọi task (không phải giai đoạn riêng)
- Task phải hoàn thành được bởi một agent duy nhất
- Xuất JSON plan làm bản bàn giao cho orchestrator; orchestrator tạo và sở hữu task board

**Đầu ra:** `.agents/results/plan-{sessionId}.json` với các tier ưu tiên dạng số (`1` = độc lập, tier thấp hơn chạy trước), cùng báo cáo theo phạm vi run `result-{agentId}-{taskId}-{runId}-{sessionId}.md` trong memory store đã cấu hình.

---

### oma-frontend

**Lĩnh vực:** Web UI bằng React/Next.js hoặc Angular với TypeScript. Dự án React dùng FSD-lite; dự án Angular tuân theo `resources/angular-rules.md`.

**Khi nào sử dụng:** Xây dựng giao diện người dùng, component, logic client-side, styling, xác thực form, tích hợp API.

**Tech stack:**
- React + Next.js (Server Components mặc định, Client Components cho tương tác)
- TypeScript (strict)
- TailwindCSS v4 + shadcn/ui (primitive chỉ đọc, mở rộng qua cva/wrapper)
- FSD-lite: root `src/` + feature `src/features/*/` (không import chéo giữa feature)

**Thư viện (dự án React/Next.js):**
| Mục đích | Thư viện |
|---------|---------|
| Ngày tháng | luxon |
| Styling | TailwindCSS v4 + shadcn/ui |
| Hook | ahooks hoặc @mantine/hooks |
| Tiện ích | es-toolkit |
| Kiểu | type-fest |
| State URL | nuqs |
| State server | TanStack Query (hook do orval tạo khi có spec OpenAPI) |
| State client | Jotai hoặc Zustand, chọn theo ý định, không có mặc định (giảm thiểu sử dụng) |
| Form | @tanstack/react-form + Zod |
| Xác thực | better-auth |
| Animation | motion (`motion/react`) cho dự án mới |

**Quy tắc cốt lõi:**
- shadcn/ui trước, mở rộng qua cva, không bao giờ sửa trực tiếp `components/ui/*`
- Ánh xạ 1:1 design token (không bao giờ hardcode màu)
- Request proxy: giữ nguyên quy ước `proxy.ts` hiện có của Next.js 16+; kiểm tra phiên bản đã cài và routing trước khi đề xuất đổi tên thành `middleware.ts`
- Theo dõi toàn bộ đường đi của giá trị qua các tệp, từ component sở hữu đến component đọc giá trị: đi qua từ 3 ranh giới component trở lên thông qua các component trung gian chỉ chuyển tiếp giá trị là prop drilling. Chọn chiến lược đầu tiên phù hợp: (1) đọc state server từ TanStack Query hoặc state URL từ nuqs ngay tại nơi sử dụng; (2) kết hợp component qua `children` hoặc slot; (3) chỉ khi cách đó không phù hợp mới dùng Jotai atom hoặc Zustand của dự án cho state client thực sự cần chia sẻ. Không chuyển state server/URL vào store client hay yêu cầu áp dụng cả ba chiến lược.
- Import tuyệt đối với `@/` bắt buộc
- Mục tiêu FCP < 1s
- Breakpoint responsive: 320px, 768px, 1024px, 1440px

**Checklist cổng chất lượng:**
- Accessibility: ARIA label, heading ngữ nghĩa, điều hướng bàn phím
- Mobile: xác minh trên viewport mobile
- Hiệu suất: không CLS, tải nhanh
- Khả năng phục hồi: Error Boundary và Loading Skeleton
- Test: logic được bao phủ bởi Vitest
- Chất lượng: typecheck và lint pass

---

### oma-backend

**Lĩnh vực:** API, logic server-side, xác thực, thao tác database.

**Khi nào sử dụng:** REST/GraphQL API, mã truy cập dữ liệu và migration mà một thay đổi API cần đến, xác thực, logic nghiệp vụ server, background job.

**Khi nào KHÔNG sử dụng:** Mô hình hóa schema, thiết kế index và tối ưu truy vấn (dùng oma-db), UI frontend (dùng oma-frontend), mã mobile (dùng oma-mobile).

**Kiến trúc:** Router (HTTP) -> Service (Logic nghiệp vụ) -> Repository (Truy cập dữ liệu) -> Models.

**Phát hiện stack:** Trước tiên đọc manifest dự án (pyproject.toml, package.json, Cargo.toml, go.mod, v.v.) và mã hiện có để xác định ngôn ngữ và framework. Tham chiếu stack chỉ mang tính bổ trợ: `stack/` khi có, nếu không thì `variants/<language>/` tương ứng. Một dự án đã cài với preset đã chọn có `stack/` và không có `variants/`; bố cục plugin và bố cục source có `variants/` và không có `stack/`. Nếu không trường hợp nào áp dụng, agent hỏi người dùng hoặc gợi ý `/stack-set`.

**Preset đi kèm:** Python (Litestar với SQLAlchemy 2 (async) thông qua Advanced Alchemy, model msgspec, xác thực JWT tích hợp sẵn), Node.js (NestJS + Prisma, test bằng Vitest) và Rust (Axum + SQLx). Dự án được cài bằng preset FastAPI trước đây vẫn giữ FastAPI. Các mặc định này chỉ áp dụng khi dự án đích chưa có lựa chọn đã xác lập; một chỉnh sửa có phạm vi không cho phép chuyển đổi stack.

**Quy tắc cốt lõi:**
- Kiến trúc sạch: không có logic nghiệp vụ trong route handler
- Tất cả đầu vào được xác thực bằng thư viện xác thực của dự án
- Chỉ dùng truy vấn tham số hóa (không bao giờ nội suy chuỗi trong SQL)
- JWT + Argon2id cho xác thực (bcrypt chỉ chấp nhận để tương thích legacy); giới hạn tốc độ các endpoint xác thực
- Async khi được hỗ trợ; chú thích kiểu trên tất cả signature
- Exception tùy chỉnh qua module lỗi tập trung
- Chiến lược tải ORM tường minh, ranh giới transaction, vòng đời an toàn
- Lệnh xác minh được chọn từ dự án (ưu tiên block `verify:` của `stack/stack.yaml`) và chỉ chạy khi người dùng hoặc workflow đang hoạt động yêu cầu; các kiểm tra chưa chạy sẽ được báo cáo

<!-- oma-docs:ignore-start -->
Tham chiếu stack chứa `stack.yaml` (khai báo có cấu trúc và contract `verify:` mà `oma verify agent backend` chạy), `tech-stack.md`, `snippets.md` và `api-template.*`. `/stack-set` tạo một `stack/` riêng cho dự án từ codebase đã phát hiện.
<!-- oma-docs:ignore-end -->

---

### oma-mobile

**Lĩnh vực:** Ứng dụng mobile đa nền tảng và native (Flutter, React Native, iOS native bằng Swift và Android native bằng Kotlin).

**Khi nào sử dụng:** Ứng dụng mobile native (iOS + Android), mẫu UI đặc thù mobile, tính năng nền tảng (camera, GPS, push notification), kiến trúc offline-first; ứng dụng iOS native bằng Swift dùng SwiftUI và `swift-openapi-generator`.

**Kiến trúc:** Clean Architecture: domain -> data -> presentation. Với Swift iOS: bố cục dự án `App/Core/Features/Shared`. Với Kotlin Android: `app/{ui,data,di}` + `api-client`. Logic nghiệp vụ không bao giờ nằm trong widget, view hay composable.

**Tech stack:**
- Flutter/Dart: Riverpod/Bloc (quản lý state), Dio với interceptor (API), GoRouter (điều hướng), Material Design 3 (Android) + iOS HIG.
- React Native: Zustand + TanStack Query (state), axios đứng sau các hook TanStack Query (API).
- iOS native bằng Swift (iOS 17+): SwiftUI + `@Observable` (Observation framework), `swift-openapi-generator` của Apple cho API client, bố cục `App/Core/Features/Shared`.
- Android native bằng Kotlin (API 26+): Jetpack Compose + Material 3, `@HiltViewModel` + `StateFlow`, client OpenAPI Generator (`kotlin` / `jvm-ktor`) chạy trên Ktor với engine OkHttp được inject, bố cục `app/{ui,data,di}` + `api-client`.

**Quy tắc cốt lõi:**
- Quản lý state theo giải pháp của variant (Flutter: Riverpod/Bloc; React Native: Zustand + TanStack Query; Swift: `@MainActor @Observable`; Kotlin: `@HiltViewModel` + `StateFlow`); không dùng setState thô hay state tùy tiện cho logic phức tạp
- Giải phóng tài nguyên theo vòng đời của nền tảng: controller Flutter trong `dispose()`, cleanup của effect trong React Native, `.task {}` có cấu trúc của Swift, `viewModelScope` của Kotlin
- Dùng transport của nền tảng kèm interception cho auth/retry/logging; xử lý offline một cách graceful
- Mục tiêu 60fps; bao phủ mọi nền tảng mà ứng dụng phát hành
- Secret chỉ nằm trong secure storage (flutter_secure_storage, Keychain, react-native-keychain, storage dựa trên Android Keystore)
- E2E cho các luồng người dùng quan trọng: Maestro (Flutter, React Native, Kotlin) hoặc XCUITest (Swift native)
- Test và kiểm tra E2E chỉ chạy khi người dùng hoặc workflow đang hoạt động yêu cầu; build chỉ chạy khi có yêu cầu tường minh
- Swift: dùng `@Observable` thay cho `ObservableObject` trên iOS 17+; tạo API client từ spec OpenAPI bằng `swift-openapi-generator`
- Kotlin: gọi `*Api` đã sinh cho các endpoint có trong spec; Ktor là lớp không phụ thuộc engine, nên engine OkHttp được inject tại nơi tạo client và `MockEngine` thay thế nó trong test

**Variant nền tảng:** `variants/` cung cấp `flutter/`, `react-native/`, `swift-ios/` và `kotlin-android/`, mỗi thư mục có `stack.yaml`, `tech-stack.md` và `snippets.md` (các mẫu cho data layer, state, screen và test, bao gồm snippet API service hoặc repository), cùng `stack.schema.json` dùng chung. Agent dùng `stack/` khi nó tồn tại, nếu không thì đọc trực tiếp `variants/<platform>/` tương ứng; `/stack-set` ghi `stack/` từ dự án đã phát hiện, lấy variant làm seed. Skill được cài mà không chọn variant vẫn giữ thư mục `variants/` của nó.

---

### oma-db

**Lĩnh vực:** Kiến trúc database trên SQL, NoSQL và vector database.

**Khi nào sử dụng:** Thiết kế schema, ERD, chuẩn hóa, đánh index, transaction, quy hoạch dung lượng, chiến lược backup, thiết kế migration, kiến trúc vector DB/RAG, đánh giá anti-pattern, thiết kế nhận biết tuân thủ (ISO 27001/27002/22301).

**Quy trình mặc định:** Khám phá (xác định entity, mẫu truy cập, khối lượng) -> Thiết kế (schema, constraint, transaction) -> Tối ưu (index, phân vùng, lưu trữ, anti-pattern).

**Quy tắc cốt lõi:**
- Chọn mô hình trước, engine sau
- Mặc định 3NF cho relational; tài liệu đánh đổi BASE cho distributed
- Tài liệu cả ba tầng schema: external, conceptual, internal
- Tính toàn vẹn là ưu tiên hàng đầu: entity, domain, referential, business-rule
- Đồng thời không bao giờ ngầm định: xác định ranh giới transaction và mức cô lập
- Vector DB là hạ tầng truy xuất, không phải nguồn dữ liệu gốc
- Không bao giờ coi tìm kiếm vector là thay thế trực tiếp cho tìm kiếm từ vựng

**Sản phẩm bắt buộc:** Tóm tắt schema external, schema conceptual, schema internal, bảng tiêu chuẩn dữ liệu, thuật ngữ, ước tính dung lượng, chiến lược backup/phục hồi. Cho vector/RAG: chính sách phiên bản embedding, chính sách chunking, chiến lược truy xuất hybrid.

---

### oma-design

**Lĩnh vực:** Hệ thống trực quan, `DESIGN.md` và định hướng redesign: các quyết định về typography, bố cục, màu sắc, chuyển động và thiết kế tương tác.

**Khi nào sử dụng:** Định nghĩa hoặc chỉnh sửa một hệ thống trực quan hay một định hướng thiết kế đáng kể, review UI hiện có hoặc tinh chỉnh một định hướng đã chọn, trích xuất quyết định thiết kế từ UI hiện có, ảnh chụp màn hình hoặc tài liệu tham chiếu được cung cấp.

**Khi nào KHÔNG sử dụng:** Triển khai UI ứng dụng hoặc xuất token theo framework cụ thể (dùng oma-frontend hoặc oma-mobile), lập kế hoạch phạm vi sản phẩm (dùng oma-pm), tạo ảnh (dùng oma-image), review tổng quát về tính đúng đắn hoặc bảo mật (dùng oma-qa hoặc oma-security).

**Chọn supplier:** Skill xác định ý định thiết kế của dự án và tải một skill thiết kế bên ngoài cho mỗi thao tác thông qua `resources/external-design-skills.md`:

| Thao tác | Supplier |
|-----------|----------|
| Định hướng trực quan cho dashboard, admin panel, UI sản phẩm SaaS hoặc công cụ nội bộ | Interface Design |
| Review sau triển khai về phân cấp, mật độ, tính nhất quán hoặc độ hoàn thiện của giao diện sản phẩm | Interface Design `design-review` |
| Các trường hợp khác: phê bình UI hiện có, audit accessibility hoặc kỹ thuật, đánh bóng, hoặc trích xuất hệ thống | Impeccable |
| Các trường hợp khác: art direction web mới hoặc một đợt làm mới trực quan được ủy quyền | Taste |
| Task chỉ về tài liệu hoặc token contract, không cần phán đoán trực quan mới | Xử lý tại chỗ |

**Quy trình:** Kiểm tra UI, các artifact thiết kế và brief, đồng thời xác lập phạm vi, nền tảng, stack hiện hành, ngôn ngữ, việc giữ gìn thương hiệu và cách xác minh -> chọn và tải supplier -> áp dụng kết quả vào quyết định hoặc artifact được yêu cầu -> kiểm tra kết quả bị ảnh hưởng bằng `resources/checklist.md` và bàn giao phần triển khai cho chuyên gia frontend hoặc mobile.

**Quy tắc cốt lõi:**
- Dùng lại `.design-context.md` và `DESIGN.md` khi có; chỉ cập nhật `DESIGN.md` khi hệ thống trực quan thay đổi, và chỉ tạo `.design-context.md` khi một lượt khám phá thực chất góp phần vào quyết định
- Một chỉnh sửa có phạm vi dùng lại UI và token bị ảnh hưởng; nó không cần tài liệu khám phá
- Với site hoặc ứng dụng hiện có, tuân theo `resources/redesign-protocol.md` và phân loại Preserve hay Overhaul trước khi đề xuất
- Giữ nguyên thương hiệu, nội dung, URL, điều hướng, form contract, analytics và văn bản pháp lý hiện có trong phạm vi được ủy quyền
- Giữ font hiện hành khi phù hợp; với ko/ja/zh, xác minh độ phủ glyph, fallback, ngắt dòng và metric dễ đọc
- WCAG AA là mục tiêu accessibility mặc định, hoặc mục tiêu chặt hơn của dự án; các yêu cầu về responsive, reduced-motion và nền tảng được chuyển tiếp sang supplier đã chọn
- Dùng asset và tuyên bố thực tế của dự án; gắn nhãn cho concept và placeholder
- Giữ nguyên stack triển khai hiện có; chuyên gia triển khai sở hữu CSS, Tailwind, cú pháp thư viện component và dependency
- Thao tác chỉ review thì luôn ở chế độ chỉ đọc
- Chỉ hỏi về lựa chọn quan trọng còn chưa giải quyết; supplier được yêu cầu tường minh mà không khả dụng thì được báo cáo, không bị thay thế

**Đầu ra:** Quyết định thiết kế, các phát hiện hoặc bản bàn giao triển khai được yêu cầu, kèm bằng chứng quan sát được, supplier và thao tác đã chọn, cùng các giới hạn về khả năng hoặc xác minh. `DESIGN.md` và `.design-context.md` chỉ được ghi khi các điều kiện trên áp dụng. Stitch và getdesign là đầu vào tùy chọn.

---

### oma-tf-infra

**Lĩnh vực:** Infrastructure-as-code với Terraform, đa cloud.

**Khi nào sử dụng:** Cung cấp trên AWS/GCP/Azure/Oracle Cloud, cấu hình Terraform, xác thực CI/CD (OIDC), CDN/load balancer/storage/networking, quản lý state, hạ tầng tuân thủ ISO.

**Phát hiện cloud:** Đọc provider Terraform và prefix resource (`google_*` = GCP, `aws_*` = AWS, `azurerm_*` = Azure, `oci_*` = Oracle Cloud). Bao gồm bảng ánh xạ resource đa cloud đầy đủ.

**Quy tắc cốt lõi:**
- Không phụ thuộc provider: phát hiện cloud từ ngữ cảnh dự án
- Remote state với versioning và locking
- OIDC-first cho xác thực CI/CD
- Luôn plan trước apply
- IAM quyền tối thiểu
- Tag mọi thứ (Environment, Project, Owner, CostCenter)
- Không secret trong mã
- Pin phiên bản tất cả provider và module
- Không auto-approve trong production

---

### oma-dev-workflow

**Lĩnh vực:** Tự động hóa task monorepo và CI/CD.

**Khi nào sử dụng:** Chạy dev server, thực thi lint/format/typecheck xuyên app, database migration, tạo API, build i18n, build production, tối ưu CI/CD, xác thực pre-commit, và cấu hình các công cụ lint, format và typecheck theo từng ngôn ngữ, lint Dockerfile và commitlint.

**Quy tắc cốt lõi:**
- Dùng task `mise run` thay vì lệnh package manager trực tiếp; tìm chúng bằng `mise tasks --all` và đọc định nghĩa của task chưa quen trước khi chạy
- Chạy lint và test trên phạm vi thay đổi; CI nên bỏ qua app không thay đổi
- Xác thực commit message bằng commitlint thông qua hook `commit-msg` được cấp phát cục bộ; không bao giờ tải package từ một Git hook
- Giữ các task kiểm tra không làm thay đổi file: cung cấp `lint`, `format:check` và `typecheck`, và tách riêng `format` có sửa file
- Một lần xác thực bị bỏ qua không phải là pass; checker không chạy được thì được báo cáo là chưa hoàn tất, không bị thay bằng placeholder hay một lần build
- Ưu tiên test hermetic; test cần Docker hoặc dịch vụ bên ngoài thuộc về một task integration opt-in riêng, nằm ngoài các hook mặc định và các cổng CI bắt buộc
- Không bao giờ hardcode secret trong `mise.toml`; không bao giờ chạy task phá hủy khi chưa có xác nhận

**Tài nguyên:** `mise-basics.md`, `tooling-profiles.md`, `validation-pipeline.md`, `example-task-wiring.md` (migration, hạ tầng Docker cục bộ tùy chọn, tạo API client, build i18n), `release-coordination.md` và `troubleshooting.md`, mỗi file được tải theo trigger đã nêu của nó.

---

### oma-observability

**Lĩnh vực:** Router observability và truy vết dựa trên ý định, xuyên suốt các tầng, ranh giới và tín hiệu.

**Khi nào sử dụng:**
- Thiết lập pipeline: OTel SDK + Collector + backend của nhà cung cấp
- Truy vết xuyên ranh giới service và domain: W3C propagator, baggage, đa tenant, đa cloud
- Tinh chỉnh transport: ngưỡng UDP/MTU, OTLP gRPC vs HTTP, topology Collector DaemonSet vs sidecar, công thức sampling
- Điều tra pháp y sự cố: định vị 6 chiều (code / service / layer / host / region / infra)
- Lựa chọn danh mục nhà cung cấp: OSS full-stack vs SaaS thương mại vs chuyên gia cardinality cao vs chuyên gia profiling
- Observability-as-code: dashboard Grafana Jsonnet, PrometheusRule CRD, OpenSLO YAML, alert SLO burn-rate
- Meta-observability: sức khỏe tự thân pipeline, lệch đồng hồ, guardrail cardinality, ma trận lưu giữ
- Bao phủ tín hiệu MELT+P: metrics, logs, traces, profiles, cost, audit, privacy
- Lời gọi tới mô hình ngôn ngữ: thời gian phản hồi, token và lỗi, không ghi lại prompt và câu trả lời
- Di chuyển pipeline log được đánh giá dựa trên mức hỗ trợ upstream hiện tại và yêu cầu của dự án

**Khi nào KHÔNG sử dụng:** Phiên bản prompt, đánh giá và điểm chất lượng của ứng dụng LLM (dùng Langfuse, Arize Phoenix, LangSmith, Braintrust), lineage pipeline dữ liệu (OpenLineage + Marquez, dbt test, Airflow lineage), telemetry tầng vật lý IoT / datacenter (Nlyte, Sunbird, Device42), điều phối chaos engineering (Chaos Mesh, Litmus, Gremlin, ChaosToolkit), hạ tầng GPU / TPU (NVIDIA DCGM Exporter), chuỗi cung ứng phần mềm (sigstore, in-toto, SLSA), quy trình phản ứng sự cố / paging (PagerDuty, Jira Service Management, Grafana Cloud IRM), kiểm tra toàn bộ gói tin TLS, quét bảo mật hoặc penetration testing (dùng oma-security; skill này chỉ bao phủ telemetry bảo mật), thiết lập một nhà cung cấp duy nhất đã được skill riêng của họ bao phủ.

**Quy tắc cốt lõi:**
- Phân loại ý định trước khi định tuyến: setup | migrate | investigate | alert | trace | tune | route
- Tải tài nguyên theo trigger của chúng: execution protocol, một hướng dẫn duy nhất mà tuyến ý định chọn, rồi hướng dẫn về tầng, ranh giới, tín hiệu hoặc transport chỉ khi có trigger tương ứng. Không tham chiếu nào bắt buộc phải tải trước
- Chỉ dùng `resources/vendor-categories.md` khi cần chọn danh mục hoặc ủy quyền cho nhà cung cấp; ủy quyền cho skill thuộc sở hữu nhà cung cấp thay vì trùng lặp tài liệu nhà cung cấp
- Tải đúng một hướng dẫn transport khớp với vấn đề quan sát được: UDP/MTU, giao thức OTLP, topology Collector hoặc sampling
- Trước khi tuyên bố một thiết lập hoàn tất, xác minh sức khỏe pipeline, đồng bộ đồng hồ, giới hạn cardinality và lưu giữ theo yêu cầu của dự án, và ghi lại các kiểm tra không chạy được
- Xác minh mức hỗ trợ upstream hiện tại, độ ổn định của attribute và hướng dẫn di chuyển từ tài liệu chính thức và trạng thái CNCF khi chúng ảnh hưởng đến khuyến nghị. Các file tài nguyên không ghim phiên bản spec theo từng file; `resources/standards.md` chứa phát biểu duy nhất về tính cập nhật của spec và semconv
- W3C Trace Context làm propagator mặc định, kèm chuyển đổi theo cloud từ `resources/boundaries/cross-application.md` khi cần
- Áp dụng che PII và kiểm soát baggage nhận biết sampling tại điểm thu thập; kiểm tra các yêu cầu về lưu giữ, xóa và audit cho hệ thống đích
- Bàn giao cấu hình hoạt động được hoặc các đề xuất được gắn nhãn rõ ràng; scaffold và các kiểm tra chưa xác minh không được tính là thiết lập hoàn tất

Các hướng dẫn bao quát bốn tầng (L3, L4, mesh, L7), bốn ranh giới (multi-tenant, cross-application, SLO, release) và bảy tín hiệu (metrics, logs, traces, profiles, cost, audit, privacy).

---

### oma-qa

**Lĩnh vực:** Đảm bảo chất lượng, bao gồm bảo mật, hiệu suất, accessibility và chất lượng mã.

**Khi nào sử dụng:** Đánh giá cuối trước triển khai, kiểm tra bảo mật, phân tích hiệu suất, tuân thủ accessibility, phân tích độ bao phủ test.

**Khi nào KHÔNG sử dụng:** Quét bằng trình quét, penetration test, xác thực phát hiện hoặc cổng CI bảo mật (dùng oma-security), triển khai ban đầu và tính năng mới (dùng các agent lĩnh vực).

**Thứ tự đánh giá:** bảo mật và tính đúng đắn, hiệu suất, accessibility, chất lượng mã. Báo cáo được sắp xếp theo mức độ nghiêm trọng, bất kể thuộc mảng nào.

**Mức độ nghiêm trọng:**
- **CRITICAL**: Vi phạm bảo mật, rủi ro mất dữ liệu
- **HIGH**: Chặn phát hành
- **MEDIUM**: Sửa sprint này
- **LOW**: Backlog

**Quy tắc cốt lõi:**
- Mỗi phát hiện phải có file:line, mô tả và cách sửa
- Chọn các kiểm tra tự động phù hợp với stack đã phát hiện và phạm vi review (ví dụ audit dependency, phân tích bảo mật tĩnh hoặc audit hiệu suất runtime); review tĩnh khi công cụ hoặc mục tiêu không khả dụng
- Chạy các lệnh lint, test và coverage của dự án khi yêu cầu review hoặc workflow đang hoạt động cần bằng chứng đó; nếu không, báo cáo là chưa chạy
- Mỗi phát hiện về lỗi phải tái hiện được; giả thuyết và các kiểm tra không khả dụng được ghi nhận là lỗ hổng xác minh, và không cấp PASS khi các kiểm tra bắt buộc vẫn chưa được xác minh
- Phát hiện bảo mật ở đây là phát hiện từ code review; candidate từ trình quét, bằng chứng khai thác và các trạng thái xử lý `confirmed` / `needs_validation` thuộc về oma-security
- Cung cấp mã khắc phục, không chỉ mô tả
- Với test Vitest, pytest và Dart (`package:test`, `flutter_test`), chạy kiểm tra test smell (`resources/test-smell-audit.md`) khi `oma-code` là provider code intelligence. Công cụ báo cáo general fixture, eager test, lazy test, dependent test, verbose test, overcommented test, complex snapshot kèm tệp, symbol và bằng chứng, và với Dart còn báo cáo các test smell mà không lint Dart nào phát hiện (thiếu assertion, assertion có điều kiện, assertion thừa, xử lý ngoại lệ bằng try/catch, chờ theo thời gian cố định, skip không có lý do, tên trùng lặp, test rỗng, `debugPrint`); các phát hiện được sửa trong test, không bị ẩn đi

---

### oma-debug

**Lĩnh vực:** Chẩn đoán và sửa lỗi.

**Khi nào sử dụng:** Lỗi do người dùng báo, crash, vấn đề hiệu suất, lỗi gián đoạn, race condition, lỗi hồi quy.

**Phương pháp:** Tái hiện trước, sau đó chẩn đoán. Không bao giờ đoán mò cách sửa.

**Quy tắc cốt lõi:**
- Xác định nguyên nhân gốc, không chỉ triệu chứng
- Sửa tối thiểu: chỉ thay đổi những gì cần thiết
- Mỗi bản sửa đều có test hồi quy. Khi người dùng hoặc workflow đang hoạt động yêu cầu kiểm tra, chạy nó cùng kiểm tra thất bại ban đầu (đỏ trước khi sửa, xanh sau khi sửa); nếu không, đưa ra các lệnh và báo cáo là chưa chạy
- Chỉ chạy các bộ test rộng hơn khi người dùng hoặc workflow đang hoạt động yêu cầu; nếu không, báo cáo là chưa chạy
- Tìm mẫu tương tự ở nơi khác
- Viết báo cáo lỗi trong `.agents/results/bugs/` khi người dùng hoặc workflow đang hoạt động yêu cầu, hoặc khi lỗi ở mức CRITICAL/HIGH (mẫu: `resources/bug-report-template.md`)

**Công cụ code intelligence (`oma-code`, Serena hoặc Gortex) sử dụng:**
- `code_symbols`, `find_symbol` hoặc điều hướng symbol bằng Gortex: định vị hàm
- `code_references`, `find_referencing_symbols` hoặc phân tích tác động bằng Gortex: tìm tất cả nơi sử dụng
- `code_search`, `search_for_pattern` hoặc tìm kiếm bằng Gortex: tìm các vấn đề tương tự

---

### oma-translation

**Lĩnh vực:** Dịch thuật đa ngôn ngữ nhận biết ngữ cảnh.

**Khi nào sử dụng:** Dịch chuỗi UI, tài liệu, copy marketing, đánh giá bản dịch hiện có, tạo thuật ngữ.

**Phương pháp dịch:** Bốn bước: đọc ý nghĩa và cú pháp cần bảo toàn, chọn phong cách, tái tạo bằng ngôn ngữ đích, và giữ phong cách tác giả ở những chỗ cần giữ. Mức xác minh tương xứng với rủi ro của nội dung: cú pháp cần bảo toàn và cấu trúc luôn được kiểm tra; nội dung thực chất và chế độ review còn dùng thêm rubric (độ tự nhiên, độ chính xác, phong cách, thuật ngữ, tính toàn vẹn kỹ thuật).

**Quy tắc cốt lõi:**
- Quét file locale hiện có trước để khớp quy ước
- Dịch ý nghĩa, không dịch từ
- Bảo toàn hàm ý cảm xúc
- Không bao giờ tạo bản dịch từ-cho-từ
- Không trộn phong cách trong một bài
- Bảo toàn thuật ngữ đặc thù lĩnh vực nguyên trạng

---

### oma-orchestration

**Lĩnh vực:** Điều phối đa agent tự động qua spawn CLI.

**Khi nào sử dụng:** Tính năng phức tạp cần nhiều agent song song, thực thi tự động, triển khai fullstack.

**Giới hạn:** 3 agent cùng lúc, 3 lần thử cho mỗi task và 2 vòng review cho mỗi thay đổi. Các giới hạn nằm trong `.agents/skills/_shared/core/dispatch.md`. Model, vendor và ngân sách lấy từ cấu hình dự án.

**Quy trình:** các bước của [`/work`](./workflows.md#work): lập plan → bắt đầu → chờ → kiểm tra → merge → review → sửa → báo cáo.

**Tham chiếu của task:** Mỗi task được so khớp với mô tả của các skill đã cài, và coordinator chọn các tham chiếu mà task cần. Một skill khớp với độ tin cậy cao là đủ; tập này chỉ mở rộng khi việc phân loại chưa chắc chắn hoặc một phụ thuộc đòi hỏi lĩnh vực khác. Lựa chọn và lý do của nó được ghi trong task board dưới dạng ghi chú của coordinator; launcher không cưỡng chế chúng.

**Vòng lặp review giữa agent:** xem [Luồng điều phối](#orchestration-flow) để biết các bước kiểm tra và giới hạn.

**Bằng chứng session:** Ghi lại các sửa chữa đáng kể và các phát hiện review đã được phân xử khi hữu ích, kèm nguyên nhân, tác động và cách xác minh. Không áp dụng điểm phạt hay việc tạm dừng do điểm số kích hoạt.

---

### oma-scm

**Lĩnh vực:** Quản lý cấu hình phần mềm (SCM) và Git, bao gồm branching, merge, worktree, baseline, sẵn sàng cho audit và Conventional Commits.

**Khi nào sử dụng:** Sau khi thay đổi mã (`/scm`), xung đột merge, chiến lược branch, release/tag hoặc bất kỳ câu hỏi CM nào về repo.

**Loại commit:** feat, fix, docs, style, refactor, perf, test, chore, build, ci, revert.

**Quy trình (commit):** Phân tích thay đổi → Tách theo tính năng khi cần → type → scope → mô tả (mệnh lệnh, dưới 72 ký tự, chữ thường, không dấu chấm cuối) → commit với đường dẫn tường minh.

**Quy tắc:**
- Không dùng `git add -A` hoặc `git add .` khi chưa được ủy quyền rõ ràng
- Không bao giờ commit file secret
- Luôn chỉ định file khi staging
- Ghi message vào một file và commit bằng `git commit -F <message-file>`
- Không viết lại lịch sử dùng chung khi chưa được ủy quyền rõ ràng; dùng `--force-with-lease`, không bao giờ dùng `--force` thuần
- Trailer co-author chỉ được thêm khi cấu hình `scm.co_author` hiệu lực bật nó và cung cấp tên cùng email.

---

### oma-search

**Lĩnh vực:** Bộ định tuyến tìm kiếm cho các nguồn bên ngoài. Nó chọn kênh mà yêu cầu cần và trả về các nguồn kèm bằng chứng hỗ trợ và các giới hạn truy xuất.

**Tuyến:**

| Tuyến | Thực thi | Phạm vi |
|-------|-----------|-------|
| `docs` | Phân giải thư viện và truy vấn qua Context7; tìm site chính thức khi cần | Tài liệu chính thức trong các ràng buộc phiên bản được yêu cầu |
| `web` | `providers.web` đã cấu hình: công cụ của runtime cho `native`, một CLI adapter cho `brave` hoặc `exa` | Tìm các URL liên quan đến truy vấn |
| `code` | `oma search code` qua code host đã chọn (`gh` hoặc `glab`) | Các kết quả triển khai từ xa khớp trong ràng buộc về host và repository |
| `fetch` | Một trình đọc URL khả dụng hoặc `oma search fetch <url>` | Đọc một URL đã được cung cấp hoặc đã tìm thấy |

**Khi nào sử dụng:** Tài liệu thư viện, nghiên cứu web, tìm kiếm mã từ xa, đọc URL đã biết, và các yêu cầu cần chọn kênh nguồn bên ngoài. Các skill khác dùng nó để lấy nguồn bên ngoài.

**Khi nào KHÔNG sử dụng:** Khám phá mã chỉ cục bộ (dùng trực tiếp code intelligence đã cấu hình), phân tích lịch sử Git hoặc blame (dùng oma-scm), phân tích kiến trúc (dùng oma-architecture).

**Quy tắc cốt lõi:**
- `--docs`, `--code` hoặc `--web` tường minh sẽ chọn tuyến; nếu không, skill chọn một tuyến chính và chỉ dùng `resources/intent-rules.md` khi lựa chọn chưa rõ ràng
- Chỉ thêm tuyến khác khi khoảng trống bằng chứng còn lại cần đến; skill không tỏa ra nhiều tuyến theo mặc định
- `--strict` yêu cầu nguồn sơ cấp hoặc chính thức phù hợp, có nội dung hỗ trợ đã được kiểm tra; `--wide` bao gồm kết quả rộng hơn kèm các hạn chế của chúng; `--gitlab` chọn GitLab làm code host
- Kết quả mang theo URL nguồn hoặc tham chiếu file, tuyến, provider thực tế, loại nguồn, trạng thái đã đọc nội dung, bằng chứng hỗ trợ và các hạn chế đáng kể
- Snippet và đoạn trích từ tìm kiếm là bằng chứng hạn chế; các nguồn chưa đọc được chỉ rõ
- Không tạo điểm tin cậy giả: tên provider hay nhãn miền không xác minh được một tuyên bố cụ thể. `oma search trust <domain>` là công cụ chẩn đoán miền tùy chọn, và `resources/source-provenance.md` áp dụng khi cần diễn giải xuất xứ
- Provider web không khả dụng, chưa xác thực hoặc bị giới hạn tốc độ sẽ được báo cáo; lựa chọn provider tường minh không bị âm thầm thay bằng tìm kiếm native
- Tìm kiếm không có URL ứng viên nào thì được tinh chỉnh trong các ràng buộc ban đầu hoặc được báo cáo là không có kết quả; việc truy xuất URL không thay thế cho kết quả tìm kiếm còn thiếu
- Khi không nguồn nào đáp ứng `--strict`, khoảng trống đó được báo cáo; một tập kết quả rộng hơn không thỏa mãn yêu cầu strict
- Không có gì được cài tự động: không provider, không browser, không dependency

---

### oma-recap

**Lĩnh vực:** Phân tích lịch sử hội thoại qua nhiều công cụ AI (Claude, Codex, Antigravity, Qwen, Cursor, Grok) với tóm tắt công việc theo chủ đề hàng ngày/theo kỳ.

**Khi nào sử dụng:** Tóm tắt một ngày hoặc kỳ hoạt động làm việc, hiểu luồng công việc qua nhiều công cụ AI, phân tích mẫu chuyển đổi công cụ giữa các session, chuẩn bị standup hàng ngày / retro hàng tuần / nhật ký công việc.

**Khi nào KHÔNG sử dụng:** Hồi tưởng thay đổi mã dựa trên commit Git (dùng `oma retro`), giám sát agent theo thời gian thực (dùng `oma agent status`), chỉ số năng suất (dùng `oma stats get`).

**Quy trình:**
1. Phân giải ngày hoặc cửa sổ thời gian từ đầu vào ngôn ngữ tự nhiên (today, yesterday, last Monday, ngày cụ thể)
2. Lấy dữ liệu hội thoại bằng `oma recap --date YYYY-MM-DD --json` cho một ngày lịch, dùng `--since YYYY-MM-DD --until YYYY-MM-DD` thay cho `--date` với một kỳ theo lịch như tuần này hoặc một khoảng ngày, hoặc `oma recap --window 7d --json` cho cửa sổ trượt (`1d`, `3d`, `7d`, `2w`, `30d`); thu hẹp bằng `--tool`
3. Nhóm theo nội dung (dự án và chủ đề), không theo công cụ; cửa sổ từ 3 ngày trở lên được nhóm theo dự án thay vì theo ngày
4. Trích xuất chủ đề (tính năng đã làm, lỗi đã sửa, công cụ đã khám phá)
5. Render tóm tắt theo chủ đề hàng ngày/theo kỳ

---

### oma-hwp

**Lĩnh vực:** Chuyển đổi HWP / HWPX / HWPML (trình xử lý văn bản Hàn Quốc) và DOCX / XLSX / PPTX sang Markdown bằng `kordoc`.

**Khi nào sử dụng:** Chuyển đổi tài liệu HWP (`.hwp`, `.hwpx`, `.hwpml`) và Office (`.docx`, `.xlsx`, `.pptx`) sang Markdown, chuẩn bị tài liệu chính phủ/doanh nghiệp Hàn Quốc cho ngữ cảnh LLM hoặc RAG, trích xuất nội dung có cấu trúc (bảng, tiêu đề, danh sách, hình ảnh, chú thích, hyperlink) từ các file này.

**Khi nào KHÔNG sử dụng:** File PDF (dùng oma-pdf), tạo/chỉnh sửa các file này (ngoài phạm vi), PPTX cần làm thành slide (dùng oma-slide), file đã là văn bản (dùng công cụ Read trực tiếp).

**Quy tắc cốt lõi:**
- Sử dụng `bunx kordoc@latest` để chạy (không cần cài đặt); luôn truyền `@latest` hoặc phiên bản cố định
- Định dạng đầu ra mặc định là Markdown
- Nếu không chỉ định thư mục đầu ra, kết quả xuất ra cùng thư mục với đầu vào
- kordoc xử lý bảo toàn cấu trúc (tiêu đề, bảng, bảng lồng nhau, chú thích, hyperlink, hình ảnh)
- Phòng vệ bảo mật (ZIP bomb, XXE, SSRF, XSS) do kordoc cung cấp; đừng thêm cơ chế tự chế
- Với HWP có mật khẩu, hỏi mật khẩu; báo rõ cho người dùng khi file bị khóa DRM
- Ghi bảng thành bảng pipe GFM bằng `--table-format gfm`

---

### oma-pdf

**Lĩnh vực:** Chuyển đổi PDF sang Markdown bằng `opendataloader-pdf`; bản scan tiếng Hàn và tiếng Anh bằng `kordoc`.

**Khi nào sử dụng:** Chuyển đổi tài liệu PDF sang Markdown cho ngữ cảnh LLM hoặc RAG, trích xuất nội dung có cấu trúc (bảng, tiêu đề, danh sách) từ PDF, chuẩn bị dữ liệu PDF để AI tiêu thụ.

**Khi nào KHÔNG sử dụng:** Tạo/sinh PDF (dùng công cụ tài liệu phù hợp), chỉnh sửa PDF đã có (ngoài phạm vi), đọc đơn giản file đã là văn bản (dùng công cụ Read trực tiếp).

**Quy tắc cốt lõi:**
- Sử dụng `uvx opendataloader-pdf` để chạy; cần `uv` và Java 11 trở lên. Nếu thiếu, PDF có chữ được chuyển bằng `kordoc`, có thể mất tiêu đề và thứ tự đọc của trang nhiều cột
- Định dạng đầu ra mặc định là Markdown
- Nếu không chỉ định thư mục đầu ra, kết quả xuất ra cùng thư mục với PDF đầu vào
- Bảo toàn cấu trúc tài liệu (tiêu đề, bảng, danh sách, hình ảnh)
- Với PDF quét, kiểm tra ngôn ngữ trước: tiếng Hàn và tiếng Anh dùng `kordoc --ocr-mode on`, chữ viết khác dùng chế độ lai
- Xác thực Markdown đầu ra có thể đọc và có cấu trúc tốt
- Báo cáo mọi vấn đề chuyển đổi (bảng thiếu, văn bản lỗi) cho người dùng

---

### oma-academic-writing

**Lĩnh vực:** Văn phong học thuật chuẩn xuất bản, bằng ngôn ngữ nộp bài: soạn thảo, chỉnh sửa và audit bài luận, báo cáo, phần phân tích, tóm tắt điều hành, kết luận và tổng quan tài liệu.

**Khi nào sử dụng:** Soạn hoặc chỉnh sửa báo cáo/bài luận/phần phân tích học thuật, viết tóm tắt điều hành, kết luận hoặc tổng quan tài liệu, viết lại văn phong nghe như AI thành văn phong học thuật tự nhiên, đánh bóng bản nháp theo tiêu chí hạng cao (HD, A, top-band), rà soát độ đa dạng câu, chất lượng động từ, hedging và tuân thủ anti-AI.

**Khi nào KHÔNG sử dụng:** Dịch thuật (dùng oma-translation), tìm nguồn / thu thập trích dẫn / tìm kiếm tài liệu (dùng oma-scholar), tài liệu mã / README / văn bản tham chiếu API (dùng skill lĩnh vực tương ứng), copy không trang trọng hoặc marketing.

**Chế độ:** `draft` (heading + prose + Writing Notes + Claim-Evidence Map), `revise` (bản gốc + bản sửa + danh sách thay đổi), `review` (báo cáo tuân thủ PASS/FAIL về cấu trúc câu, chất lượng động từ, anti-AI, tính cụ thể, hedging, độ rõ đoạn, nhịp điệu và liên kết claim-evidence).

**Quy tắc cốt lõi:**
- Trích dẫn các ràng buộc rubric được cung cấp trước khi đánh giá mức tuân thủ; khi không có rubric, giải thích các phát hiện theo phạm vi được yêu cầu thay vì tự đặt ra tiêu chí
- Mọi câu phải kiểm chứng được; không bịa dữ liệu, thống kê hoặc trích dẫn
- Chọn động từ theo nghĩa chính xác và mức bằng chứng hỗ trợ (`resources/academic-verb-guide.md`); giữ động từ thông dụng khi nó chính xác và tự nhiên
- Rà soát cấu trúc lặp lại và độ dài câu trong ngữ cảnh (`resources/sentence-structure-reference.md`); thay đổi nhịp điệu ở chỗ giúp rõ ràng hơn, không đặt hạn mức theo kiểu câu
- Mức độ hedge phải khớp độ mạnh của bằng chứng theo `resources/hedging-guide.md`, bao gồm các giới hạn của nó đối với từ nhấn mạnh và dấu hiệu ý kiến ngôi thứ nhất
- Mỗi claim ánh xạ tới bằng chứng trong Claim-Evidence Map; làm yếu hoặc bỏ claim không có bằng chứng

**Quy trình:** 6 bước: READ rubric/bản nháp và trích dẫn ràng buộc, PLAN đoạn theo Topic-Support-Conclude, DRAFT theo hướng dẫn về câu, động từ và hedging, AUDIT theo checklist anti-AI, REVERSE-OUTLINE và lập Claim-Evidence Map, POLISH (liên kết, tính cụ thể, số từ, nhịp điệu, biến thiên độ dài đoạn).

---

### oma-security

**Lĩnh vực:** Quét và xác thực bảo mật cho mã nguồn ứng dụng, gói skill của agent và thành phần MCP. Penetration test trên một bản triển khai web thử nghiệm có phạm vi xác định chỉ chạy trên nền tảng runtime do người dùng cung cấp và đã được rà soát.

**Khi nào sử dụng:** Quét repository hoặc diff mã nguồn; kiểm tra một gói skill hoặc một MCP server hay cấu hình; chạy penetration test runtime có giới hạn trên một bản triển khai thử nghiệm cụ thể, được ủy quyền, trên một nền tảng runtime mà bạn cung cấp và đã rà soát; xác thực các candidate từ trình quét; cấu hình cổng CI theo engine; khắc phục sự cố credential, độ bao phủ, matcher, quota hoặc trạng thái có thể resume của trình quét.

**Khi nào KHÔNG sử dụng:** Review tổng quát về tính đúng đắn, hiệu suất, accessibility hoặc chất lượng (dùng oma-qa), so sánh hoặc nghiên cứu công cụ mà không thực thi (dùng oma-search), quyết định kiến trúc bảo mật (dùng oma-architecture), khắc phục trong mã sản phẩm (dùng oma-debug hoặc skill backend/frontend/mobile/hạ tầng sở hữu).

**Engine mặc định theo mục tiêu:**

| Mục tiêu | Engine mặc định |
|--------|----------------|
| Mã nguồn ứng dụng hoặc diff mã nguồn | Agent đọc mã (Cloudflare `security-audit`, Deepsec hoặc Cisco AI Deep SAST khi người dùng gọi tên hoặc đồng ý chi phí) |
| Thư mục hoặc gói skill của agent | Cisco Skill Scanner |
| Mã nguồn, cấu hình hoặc server MCP | Cisco MCP Scanner |
| Bản triển khai web thử nghiệm (`web_runtime`, `pentest`) | Mặc định không có. ARTEX chỉ khi được yêu cầu tường minh, trên nền tảng do người dùng cung cấp và đã được rà soát |
| Tái hiện cục bộ có giới hạn | Quy tắc sandbox của skill (không mạng bên ngoài) |

**Cloudflare `security-audit` (tùy chọn):** chỉ dùng khi người dùng gọi tên hoặc đồng ý chi phí, để rà soát một thay đổi hoặc kiểm toán toàn bộ. Snyk và Socket đều cảnh báo skill này, và công cụ `skills` từ chối tải nó. Snyk xếp rủi ro cao vì chỉ dẫn của nó yêu cầu người rà soát tìm khóa viết cứng trong mã (giá trị có thể đến được mô hình), đọc văn bản do người đóng góp viết và thay đổi cài đặt khi chuẩn bị chương trình agent OMP. Socket xếp mức nghiêm trọng mà không liệt kê cảnh báo nào, và lý do không được công bố. Vì vậy OMA lấy nó bằng `git` tại đúng một commit có chỉ dẫn và script đã được đọc trước; commit mới hơn chỉ được dùng sau khi đã có người đọc phần thay đổi.

**Quy tắc cốt lõi:**
- Một lần quét repository chung chỉ chọn mã nguồn; quét skill, MCP và runtime không được thêm vào theo ngụ ý
- Kiểm thử runtime không có engine đi kèm hay mặc định. Một yêu cầu runtime hoặc mã nguồn kèm runtime không chọn ARTEX theo ngụ ý, và skill không cài đặt, build hay triển khai nền tảng ARTEX. Nếu thiếu yêu cầu ARTEX tường minh, một bản triển khai web thử nghiệm cụ thể và một nền tảng đã được rà soát, giai đoạn runtime được ghi là `skipped` và các thao tác đã chọn khác vẫn tiếp tục
- Kết quả thất bại hoặc rỗng không bao giờ tự động chọn engine, model hoặc trình phân tích có phí khác
- Giữ nguyên và resume trạng thái `.deepsec/` hiện có; không bao giờ khởi tạo lại để xóa một lần chạy thất bại hoặc nhiễu
- Khóa hoặc công cụ đã cài không đồng nghĩa với ủy quyền cho các lần gọi có phí hay phạm vi rộng hơn; dùng lại ủy quyền hiện có theo execution policy dùng chung
- Mỗi candidate duy nhất được chuyển cho một verifier mới không phải là bên phát hiện ra nó; `confirmed` nghĩa là verifier đó đã đọc mã và đồng ý, được ghi "not executed" cho đến khi một lần chạy tái hiện được
- Không kết quả nào chứng minh một mục tiêu là an toàn; cổng không thể pass khi các kiểm tra bắt buộc vẫn chưa hoàn tất

**Đầu ra:** mỗi lần gọi một thư mục `.agents/results/security/<run-id>/` với `run.json`, `findings.json` và `report.md` (cùng `runtime.json` cho web runtime và `gate.json` cho CI).

---

### oma-docs

**Lĩnh vực:** Bảo trì tài liệu với bốn chế độ: `verify` (tham chiếu hỏng; tạo lại `docs/generated/doc-refs.json`), `sync` (tài liệu tham chiếu các file đã thay đổi trong một diff), `i18n` (drift bản dịch) và `lint` (vấn đề văn phong trong tài liệu đã dịch).

**Khi nào sử dụng:** Sau refactor, đổi tên hoặc xóa file để tìm tham chiếu cũ trong tài liệu; trước release để xác nhận command CLI, đường dẫn file và config key vẫn tồn tại; sau một git diff lớn để tìm tài liệu tham chiếu các file đã đổi; kiểm tra drift bản dịch định kỳ.

**Khi nào KHÔNG sử dụng:** Nghiên cứu mã nguồn chung (dùng oma-search), triển khai ứng dụng (dùng specialist sở hữu), dịch văn bản đã biết (dùng oma-translation).

**Quy tắc cốt lõi:**
- Yêu cầu chỉ review sẽ tạo ra đề xuất; một yêu cầu chỉnh sửa có phạm vi đã có sẵn cho phép áp dụng các sửa đổi đó mà không cần phê duyệt lại từng file
- CLI xuất dữ liệu có cấu trúc; host LLM thực hiện tổng hợp và soạn patch. Không bịa phát hiện CLI và không gọi API LLM của vendor từ CLI docs
- File chứa secret (`.env*`, private key, credential) không bao giờ xuất hiện trong báo cáo diff hoặc patch
- Tôn trọng các khối ignore, `oma-docs: skip` và các loại trừ đã cấu hình
- Việc kiểm tra URL được giao cho `lychee` (tùy chọn); hook workflow chỉ chạy khi bật `docs.auto_verify` và chỉ cảnh báo

**Quy trình:** `oma docs verify --json`, `oma docs sync <range> --json`, `oma docs i18n --json` hoặc `oma docs lint --json` → kiểm tra kết quả có cấu trúc → xác minh từng sửa đổi với mã hiện tại → áp dụng các sửa đổi được ủy quyền → chạy lại các kiểm tra bị ảnh hưởng. `verify` thoát với mã 0 khi sạch và 1 khi tìm thấy tham chiếu hỏng.

---

### oma-explanation

**Lĩnh vực:** Bản giải thích HTML ngoại tuyến, tự chứa, với hai chế độ: chế độ thay đổi (một diff, PR, branch hoặc commit range, gồm bối cảnh, trực giác, walkthrough mã và quiz năm câu hỏi) và chế độ chủ đề (một khái niệm, hệ thống hoặc câu hỏi dưới dạng trang trực quan một trang), cùng với route có điều kiện `understand-anything` sang dự án upstream [KnowifyLab/Understand-Anything](https://github.com/KnowifyLab/Understand-Anything) cho đồ thị tri thức của cả codebase, dashboard tương tác, hướng dẫn onboarding, domain flow và wiki graph cho LLM.

**Khi nào sử dụng:** Giải thích diff, pull request, branch hoặc commit range, hoặc một chủ đề, hệ thống hay câu hỏi, dưới dạng một trang HTML chạy được ngoại tuyến; hoặc khám phá một codebase, lĩnh vực nghiệp vụ hay wiki cho LLM dưới dạng đồ thị tri thức tương tác có dashboard.

**Quy trình:** Chọn HTML route mặc định hoặc route có điều kiện `understand-anything` (ghi lại thành `explain.route-selection`). Trên HTML route, model viết bản nháp Markdown, `oma explain render` ghi `.agents/results/explain/{YYYY-MM-DD}-{slug}.html`, `oma explain validate` kiểm tra file đó (tối đa 3 vòng sửa) và `oma explain render --open` mở nó. Trên route `understand-anything`, `resources/understand-anything.md` chọn một MCP server đã kết nối, một plugin đã cài hoặc checkout của phiên bản đã xem xét, yêu cầu sự đồng ý trước khi clone, build và tải viewer, rồi chạy upstream skill `understand*` tương ứng. Skill được kích hoạt bằng `/explain`, bằng cách nêu tên skill hoặc qua ủy quyền; các gợi ý skill mang tính tham khảo chỉ phản ứng với những cụm từ dành riêng cho explainer.

**Khi nào KHÔNG sử dụng:** Trang tài liệu thông thường, triển khai feature trực tiếp hoặc slide deck (dùng `oma-slide` cho presentation).

---

### oma-image

**Lĩnh vực:** Tạo ảnh AI bằng vendor sẵn sàng đầu tiên, hoặc bằng tất cả để so sánh: Codex và Antigravity (`agy`), hai vendor tự chọn model, và Pollinations.

**Khi nào sử dụng:** Tạo ảnh, asset trực quan, minh họa, ảnh sản phẩm, concept art hoặc mockup; so sánh output giữa nhiều model ảnh cho cùng prompt; tạo ảnh từ prompt trong workflow editor.

**Khi nào KHÔNG sử dụng:** Chỉnh sửa ảnh có sẵn hoặc xử lý ảnh, tạo video/audio (dùng oma-video / oma-voice), dựng vector/SVG inline từ dữ liệu có cấu trúc, resize hoặc chuyển định dạng asset đơn giản.

**Quy tắc cốt lõi:**
- Xác định brief: dùng các chi tiết được cung cấp và các mặc định sáng tạo hợp lý, và chỉ hỏi khi một lựa chọn còn thiếu làm thay đổi đáng kể kết quả. Prompt mở rộng không cần phê duyệt riêng khi việc tạo ảnh đã được ủy quyền
- Một vendor cho mỗi yêu cầu: `auto` dùng vendor sẵn sàng đầu tiên và chỉ chuyển sang vendor tiếp theo khi lỗi; `--vendor all` để so sánh, khi đó mọi vendor phải khả dụng
- Chốt chi phí: xác nhận trước run có chi phí ước tính ≥ $0.20 (`--yes`/`OMA_IMAGE_YES=1` bỏ qua); `antigravity` không tính phí từng ảnh, `pollinations` trả từ số dư pollen
- An toàn path: output ngoài `$PWD` cần `--allow-external-output`; `n` tối đa = 5
- Output có ghi nhận: mọi run ghi `manifest.json` cạnh ảnh với prompt, vendor/model, input và metadata artifact. Đây là dữ liệu tái lập, không hứa hẹn ảnh giống hệt từng pixel.
- Tự chuyển tiếp ảnh tham chiếu đính kèm qua `--reference <path>` (codex/antigravity)
- Thiết lập của dự án nằm dưới `image:` trong `.agents/oma-config.yaml`; các mặc định đi kèm nằm trong CLI

**Quy trình:** PREPARE (xác định brief, chọn vendor) → ACQUIRE (xác thực auth, reference, output path) → ACT (`oma image generate`) → VERIFY (manifest, file, exit code) → FINALIZE (path output và cảnh báo).

---

### oma-market

**Lĩnh vực:** Nghiên cứu thị trường từ tín hiệu cộng đồng: trích xuất pain point, phát hiện xu hướng, định vị đối thủ và discovery. Research chạy trên engine upstream [`last30days`](https://github.com/mvanhorn/last30days-skill) (Reddit, X, YouTube, TikTok, Instagram, HN, Polymarket, GitHub, arXiv, Techmeme, Digg, LinkedIn, StockTwits, Bluesky, web và nhiều nguồn khác), được cài như một skill thông qua skills CLI.

**Khi nào sử dụng:** Trích xuất pain point thực từ bài đăng cộng đồng, phát hiện xu hướng theo cửa sổ 7/30/90/180 ngày, phân tích cảm nhận đối thủ và định vị SWOT / Porter's 5F, discovery mở (`--discover`), nghiên cứu người / công ty / ticker, tín hiệu tuyển dụng, drill follow-up.

**Khi nào KHÔNG sử dụng:** Nghiên cứu web chung không có khung thị trường (dùng trực tiếp oma-search), tài liệu học thuật (dùng oma-scholar), dashboard trực tiếp hoặc giám sát theo lịch (bọc skill này bằng `oma schedule <action>`).

**Quy tắc cốt lõi:**
- detect-trap trước: không chạy engine nếu chưa preflight (`--force` chỉ sau khi người dùng xác nhận lại rõ ràng)
- Một engine, được cài như một skill: `oma market resolve` đọc bản cài qua skills CLI (hoặc một bản pin); `oma market update` cài phiên bản mà OMA đã xem xét, hoặc chuyển engine đã cài sang phiên bản đó, sau khi người dùng đồng ý
- Tuân thủ nguyên văn `SKILL.md` của engine đã resolve; thay thế duy nhất là dùng `oma market run <args>` thay cho lệnh raw `python3 scripts/last30days.py`
- Không chỉ WebSearch: không có engine, không có Python 3.12+ hoặc exit khác 0 → dừng và báo cáo
- Chỉ bật keyed sources qua setup wizard upstream với sự đồng ý của người dùng; source bị bỏ qua vẫn hiện ở footer
- Framework chỉ trích dẫn cluster của engine. Badge của engine là dòng đầu tiên; brief ứng viên được ghi trước, sau đó upstream LAWs và phần tự kiểm tra `resources/output-laws.md` phải pass trên file đã ghi trước khi bàn giao
- Mỗi run chỉ một brief tại `.agents/results/market/{topic-slug}-{YYYYMMDD}.md`; framework tự bật theo ý định (pain/trend → SWOT, competitor → SWOT + Porter's 5F, discovery → SWOT + PESTEL)

**Quy trình:** detect-trap → `oma market resolve` → đọc SKILL.md upstream → bước pre-research upstream (setup wizard, phân giải handle/subreddit, kế hoạch query) → `oma market run … --emit=compact` → tổng hợp theo OUTPUT CONTRACT upstream → thêm các phần framework vào giữa phần thân của engine và footer của engine → ghi file → tự kiểm tra file đã ghi, sửa và kiểm tra lại.

---

### oma-refactor

**Lĩnh vực:** Tái cấu trúc bảo toàn hành vi: tái tổ chức tăng dần an toàn với định vị code smell / SATD / hotspot, safety net bằng characterization test và các bước nhỏ chỉ refactor.

**Khi nào sử dụng:** Tái cấu trúc trên file/module cụ thể (extract, move, rename, decompose, căn chỉnh idiom), refactor chuẩn bị trước feature, cứu code legacy/brownfield (khám phá seam + characterization test), chọn mục tiêu theo hotspot (churn × complexity), audit xem code đã an toàn để refactor chưa.

**Khi nào KHÔNG sử dụng:** Sửa bug hoặc hành vi thất bại (dùng oma-debug; refactor không được đổi hành vi), audit bảo mật/hiệu suất/accessibility (dùng oma-qa), thiết kế hệ thống / ranh giới module / ADR (dùng oma-architecture), thiết kế hoặc cơ chế migration schema DB (dùng oma-db), chia commit / staging (dùng oma-scm), tối ưu hiệu suất là mục tiêu chính.

**Quy tắc cốt lõi:**
- Bảo toàn hành vi: consumer contract (nhận biết Hyrum) là bất khả xâm phạm; tuning chỉ là hệ quả, không phải mục tiêu
- Có thể kiểm chứng: không tái cấu trúc khi thiếu net; nếu safety net thiếu/yếu, trước tiên viết characterization (golden-master) test thành một bước riêng
- Tăng dần: mỗi bước một transformation có tên; thất bại lặp lại thì dùng Mikado (ghi prerequisite, chỉ hoàn tác bước này, đệ quy)
- Tách biệt (hai vai): không trộn thay đổi hành vi vào một bước refactor; chỉ commit (mỗi bước một `refactor:`) khi bạn yêu cầu
- Kinh tế: khả năng đọc là mục tiêu chính; không refactor code sắp xóa hoặc code lạnh ít churn
- Lệch convention cần route ADR của oma-architecture, không sửa cục bộ; mọi metric chỉ là proxy (Goodhart)

**Quy trình:** PREPARE (phân loại green/brownfield, gate kích thước sẵn có của dự án nếu có, xếp hạng hotspot) → ACQUIRE (đọc code bằng symbol tool, thu metric + tín hiệu git) → REASON (lập chuỗi transformation nguyên tử / expand-contract) → ACT (một transformation engine-first) → VERIFY (chạy lại test không đổi, hoặc hoàn tác bước đó bằng Mikado; lúc bắt đầu hỏi một lần xem có được chạy test không, nếu không được đồng ý thì vẫn làm tiếp và báo cáo từng bước là chưa được xác minh) → FINALIZE (delta metric + kết luận khả năng đọc).

---

### oma-scholar

**Lĩnh vực:** Trợ lý nghiên cứu học thuật dùng spec sidecar Knows `.knows.yaml`: tạo, xác thực, review, truy vấn và so sánh sidecar bài báo có cấu trúc, cùng fetch từ knows.academy.

**Khi nào sử dụng:** Đọc paper tiết kiệm token qua sidecar (~700 token chỉ claim so với ~10K PDF đầy đủ), tạo `.knows.yaml` từ bản nháp/LaTeX/ghi chú, xác thực cấu trúc sidecar trước khi chia sẻ, tạo peer review dưới dạng sidecar, truy vấn hoặc tóm tắt sidecar có sẵn, so sánh cấu trúc hai paper, tìm kiếm/fetch từ knows.academy.

**Khi nào KHÔNG sử dụng:** Tìm web chung hoặc nội dung không học thuật (dùng oma-search), dịch paper (dùng oma-translation), chỉ phân tích PDF không có sidecar (dùng oma-pdf), workflow peer review đầy đủ có hệ thống editor.

**Chế độ:** Generate, Validate, Review, Analyze, Compare, Remote (search/fetch).

**Quy tắc cốt lõi:**
- Spec đích là profile v0.9.0 / `paper@1`; host LLM tạo sidecar (không bao giờ shell out tới external LLM SDK)
- Chống bịa: nếu DOI/venue/year không hiển thị trong nguồn, bỏ hẳn key; không viết `doi: TODO` hoặc đoán
- Hình dạng field tuân theo chính xác `resources/sidecar-spec.md`: tên field, một object `provenance.actor` duy nhất, enum đóng, số không đặt trong quote và ID kebab-case có prefix
- Quy tắc tạo cục bộ và lint bám theo tính tương thích với production, không phải toàn bộ schema v0.9 chuẩn; `resources/canonical-delta.md` trình bày phần khác biệt khi import hoặc lint một bản ghi của bên thứ ba
- Claim có bằng chứng dùng `supported_by`; định nghĩa và câu hỏi mở có thể giữ neo vào nguồn. `oma scholar lint` cảnh báo khi dưới 1.5 relation trên mỗi statement, nhưng tỷ lệ này là chỉ số chẩn đoán, không phải hạn mức
- Xác thực trước khi chia sẻ (`oma scholar lint`); dùng `--lenient` cho sidecar bên thứ ba
- knows.academy và OpenAlex được tìm cùng lúc nên paper cũ/không phải 2026 cũng được tìm thấy; proxy API công khai không cần auth

**Quy trình:** PREPARE (mode + source) → ACQUIRE (metadata, section hoặc text cục bộ) → REASON (trích claim/evidence/relation) → ACT (generate/lint/review/analyze/compare/fetch) → VERIFY (schema, enum, ID, relation) → FINALIZE (sidecar/report/summary cùng caveat).

---

### oma-skill-creation

**Lĩnh vực:** Soạn và kiểm tra skill OMA.

**Khi nào sử dụng:** Tạo skill mới trong `.agents/skills/{name}/SKILL.md`, chỉnh sửa skill hiện có, audit xem skill đủ chi tiết về định tuyến/thực thi/xác thực/khôi phục chưa, quyết định nội dung nào nằm trong `SKILL.md` và nội dung nào nằm trong `resources/`.

**Khi nào KHÔNG sử dụng:** Cài skill bên thứ ba vào `$CODEX_HOME/skills` (bên ngoài), tạo plugin bundle Codex (bên ngoài), viết plan dự án chung không liên quan soạn skill (dùng oma-pm), sửa trực tiếp code sản phẩm/hạ tầng/frontend/backend/mobile (dùng skill chuyên gia tương ứng).

**Quy tắc cốt lõi:**
- Chỉ viết những gì mô hình không thể tự biết: đường dẫn, lệnh, ký hiệu đánh dấu, thiết lập, quyết định của dự án; không có tiêu đề cố định
- Giữ YAML frontmatter có `name` và `description` rõ ràng; chạy `oma skill audit` sau khi sửa description (cảnh báo ≥ 60%, fail ≥ 75% TF-IDF cosine collision)
- Nêu tên skill liền kề sẽ tiếp nhận công việc
- Viết đúng một quy trình theo thứ tự thực thi, kèm file, lệnh và đầu ra thật
- Đưa chi tiết dài hoặc hiếm dùng vào `resources/` và nêu tên mỗi file một lần, kèm trường hợp cần đến nó; không tạo README/changelog/install docs trong skill

**Quy trình:** đọc skill và những gì nó tải → viết `name` và `description` → viết một quy trình kèm các nhánh và lỗi → chuyển chi tiết dài vào `resources/` → chạy `oma skill lint` và `oma skill audit` → báo cáo thay đổi và những điểm còn mở.

---

### oma-slide

**Lĩnh vực:** Tạo deck trình chiếu HTML giàu animation trên stage cố định 1920×1080, với validate/bundle/export xác định sang PDF/PNG/PPTX qua CLI `oma slide`, cùng một route `native-pptx` tạo file PowerPoint chỉnh sửa được thông qua skill upstream [ppt-master](https://github.com/hugohe3/ppt-master).

**Khi nào sử dụng:** Tạo presentation mới từ topic hoặc outline, nâng cấp hoặc định dạng lại deck có sẵn, tạo HTML theo slide với animation và thẩm mỹ design-doctrine, export deck sang PDF/PNG/PPTX, áp dụng style preset có tên, export sang hoặc import từ Canva. Dùng route `native-pptx` cho PPTX chỉnh sửa được, điền hoặc chỉnh sửa một PPTX có sẵn mà vẫn giữ thiết kế của nó, chuyển một tài liệu thành deck PPTX, template tái sử dụng, hoặc PPTX/MP4 có lời dẫn.

**Khi nào KHÔNG sử dụng:** Tạo tài liệu thường không có slide, chỉ tạo ảnh (dùng trực tiếp oma-image), định nghĩa brand/design system (dùng oma-design), thao tác CLI xác định (validate/bundle/export) không có generation (gọi trực tiếp CLI `oma slide`).

**Quy tắc cốt lõi:**
- Skill soạn HTML; CLI xử lý mọi phần còn lại (scaffold, validate, bundle, export)
- Chỉ dùng asset cục bộ: không dùng URL từ xa trong `<img src>`/`<video src>`, chỉ `./assets/<file>`
- CJK → bắt buộc dùng font của ngôn ngữ trên slide: Pretendard cho tiếng Hàn, Pretendard JP hoặc Noto Sans JP cho tiếng Nhật, Noto Sans SC hoặc TC cho tiếng Trung
- Focus state hiển thị và cấu trúc slide chuẩn trên mỗi slide: `oma slide validate` đo từng `.slide` bên trong `.deck-stage` như khung 1920×1080, không có opt-out theo từng slide hay từng phần tử
- Tối đa 3 vòng auto-fix khi validate, sau đó đưa diff cho người dùng
- Giao việc tạo ảnh cho oma-image; Canva MCP là tùy chọn và chỉ tự cấp khi người dùng đồng ý rõ ràng
- `native-pptx`: tải ppt-master ([bản đã cài hoặc phiên bản đã xem xét](./skills.md#skills-from-other-repositories)), không bao giờ sửa nó, chỉ cài các package Python của nó khi có sự đồng ý, và tuân theo các gate riêng của nó

**CLI:** `oma slide create` (scaffold workspace), `oma slide style get` (in ra một style), `oma slide asset fetch-video` (tải video), `oma slide import pptx`, `oma slide validate`, `oma slide bundle`, `oma slide export pdf|png|pptx`, `oma slide edit` và `oma slide doctor`.

**Quy trình:** 7 giai đoạn: DETECT (route + mode), DISCOVER (dùng lại mục đích, đối tượng khán giả, số slide và asset được cung cấp; chỉ một câu hỏi gộp cho những lựa chọn còn thiếu có ảnh hưởng đáng kể đến deck), STYLE (style được cung cấp, quy ước của deck hiện có hoặc một preset phù hợp; 3 preview trực tiếp chỉ khi có yêu cầu khám phá style hoặc khi định hướng là một lựa chọn quan trọng còn mở), GENERATE (`slide-NN.html` ở 1920×1080), VALIDATE (`oma slide validate`, ≤3 vòng auto-fix), REVIEW (viewer + bbox editor tùy chọn), DELIVER (`bundle` + export PDF/PNG/PPTX tùy chọn).

---

### oma-video

**Lĩnh vực:** Tạo video qua CLI `oma video`, cùng phân tích và chỉnh sửa clip có sẵn bằng các công cụ media cục bộ.

**Khi nào sử dụng:** Tạo video short và explainer, làm demo từ file `--capture` do người quay, render lại một run có sẵn, trích xuất frame, phân tích các đối tượng nhìn thấy, loại bỏ khoảng lặng và ghép clip lồng tiếng.

**Khi nào KHÔNG sử dụng:** Một ảnh tĩnh đơn (oma-image), slide deck (oma-slide), xử lý chỉ audio hoặc tạo/transcribe speech (oma-voice), dịch lời nói (oma-translation), hoặc livestream.

**Quy tắc cốt lõi:**
- Chuyển công việc trên clip có sẵn sang tham chiếu media-processing trước khi chọn creation mode/provider; các thao tác này dùng công cụ đã cài, không phải một generation mode mới của CLI
- Cấu hình provider có thể không cần key cho fallback asset được hỗ trợ. Provider stock (Pexels) chỉ được dùng với `--visual stock` cùng env key của nó; nếu không, visual là ảnh tĩnh `oma-image` không cần key. Compositor failure không bao giờ được thay bằng fallback video
- Frame `oma-slide` chỉ được dùng cho scene có `visual.ref` là một thư mục deck có sẵn; provider không tạo deck, và scene thiếu thư mục đó sẽ nhận ảnh tĩnh `oma-image`
- Việc tạo video dùng chốt chi phí ở mức ≥ `$0.20` (`--yes`/`OMA_VIDEO_YES=1` cho công việc có phí đã được ủy quyền) và giới hạn duration 180s / 40 scene; các thiết lập này nằm dưới `video:` trong `.agents/oma-config.yaml`
- Input render được ghi trong `render-spec.json`, asset, seed và Pretendard nhúng; `OMA_VIDEO_MOCK=1` là test harness cho golden fixture, không phải output bàn giao cho người dùng
- Capture demo do con người thực hiện; `--source web --url` cung cấp ngữ cảnh, không bắt đầu ghi hình và không tự động hóa đăng nhập. Che token trong URL ở log/manifest
- Demo cần `--polish` để đưa capture qua composition `Demo`, nơi thông tin cá nhân được che. Không có `--polish`, MP4 output là capture thô, chưa che, chỉ được bàn giao sau khi bước kiểm tra thông tin cá nhân không tìm thấy gì cần che
- An toàn path (`--allow-external-output` cho output ngoài `$PWD`)

**Quy trình:** PREPARE (mode/aspect/locale; nêu các mặc định đã suy ra và chỉ hỏi khi câu trả lời làm thay đổi kết quả) → ACQUIRE (thăm dò availability provider, xác thực capture path, kiểm tra chi phí) → ACT (script → voice ∥ visuals ∥ captions → render-spec → render) → VERIFY (schema, hash manifest, exit code, mp4) → FINALIZE (run-dir + path mp4 + cảnh báo coverage).

Clip có sẵn dùng việc kiểm tra stream/PTS của nguồn, tiêu chí chọn frame hoặc cắt tường minh, và một timeline chỉnh sửa audio/video chung. Bộ phát hiện speech và bộ phát hiện biên độ có thể cho kết quả khác nhau; hãy giải quyết các khoảng đang tranh chấp dựa trên nội dung được yêu cầu thay vì tăng số lần cắt. Lồng tiếng có thể sao chép hình ảnh đã mã hóa gốc trong khi thay audio của nó.

---

### oma-voice

**Lĩnh vực:** Tạo/transcribe speech cục bộ qua Voicebox hoặc VoiceStudio, cùng chuyển đổi audio có sẵn, khớp thời lượng và xử lý loudness bằng FFmpeg.

**Khi nào sử dụng:** Tạo audio notification ngắn khi agent hoàn tất task hoặc bị chặn, tạo voiceover/narration/audio asset (mp3 hoặc wav), transcribe file audio cục bộ (mp3, wav, m4a, webm, flac) thành Markdown, so sánh voice profile bằng cách chạy lại cùng text với các profile id khác nhau.

Cũng dùng để khớp speech có sẵn vào một khoảng thời gian được yêu cầu, resample, chuyển đổi kênh và các loudness profile được yêu cầu. Việc đặt vào video vẫn thuộc về oma-video.

**Khi nào KHÔNG sử dụng:** Cloud TTS hoặc voice đa ngôn ngữ fidelity cao trên cloud, dictation microphone terminal thời gian thực (dùng hotkey dictation của Voicebox), clone giọng nói khi chủ giọng chưa cho phép, video/music/sound design.

**Quy tắc cốt lõi:**
- File speech và transcript được tạo bằng `oma voice say` và `oma voice transcribe` qua Voicebox hoặc VoiceStudio (`voice.backend`); xử lý audio có sẵn không cần backend, profile hay model
- Chỉ TTS mới cần profile; transcribe và xử lý file cục bộ không cần
- Giới hạn độ dài: thông báo bằng giọng nói bị cắt ở 240 ký tự; một file speech nhận tối đa 50.000 ký tự với Voicebox (tự chia văn bản dài), và 4.096 ký tự mỗi lần gọi với VoiceStudio; STT 30 phút
- Minh bạch khi tự gọi: notification chỉ chạy khi task vượt `auto_notify_after_sec` (mặc định 60s); luôn thông báo ý định trong một dòng
- Output path được yêu cầu tường minh đồng nghĩa với ủy quyền cho đích đó; hãy làm rõ khi việc thay thế các file không liên quan còn mơ hồ. Lần gọi bị ngắt không ghi output dở dang
- Audio/transcript được lưu đều kèm manifest; việc xử lý ghi lại dữ liệu nguồn/thao tác thực, không bịa generation id

**Quy trình:** PREPARE (xác thực text/audio/language/path/profile) → ACQUIRE (hỏi một lần nếu thiếu tín hiệu) → ACT (file qua `oma voice say` hoặc `oma voice transcribe`, thông báo bằng giọng nói qua MCP `voicebox_speak`) → VERIFY (audio/transcript tồn tại) → FINALIZE (báo cáo path).

Yêu cầu trên file có sẵn được chuyển sang xử lý cục bộ trước chuỗi này. Giữ nguyên audio gốc, suy ra mục tiêu tempo và loudness từ yêu cầu bàn giao, và tách các phép đo kỹ thuật khỏi độ tự nhiên của speech chưa được đánh giá.

---

## Ủy quyền và làm rõ {#charter-preflight-charter_check}

Agent không xuất một khối preflight cố định. Mọi file agent mà OMA ghi vào project đều chỉ tới `.agents/skills/_shared/core/execution-policy.md` và `.agents/skills/_shared/runtime/result-contract.md`, và `oma agent spawn` chèn cả hai vào prompt của mỗi subagent.

| Tình huống | Agent làm gì |
|-----------|---------------------|
| Mục tiêu và ủy quyền đã rõ; còn các chi tiết thường lệ | Dùng quy ước của repository, nêu các giả định có hệ quả và tiếp tục |
| Một lựa chọn ưu tiên có thể cải thiện kết quả | Hỏi một câu tùy chọn ngắn gọn và tiếp tục công việc độc lập |
| Thông tin còn thiếu làm thay đổi đáng kể tính đúng đắn hoặc phạm vi | Hỏi câu hỏi cụ thể và chỉ tạm dừng phần việc phụ thuộc |
| Một hành động cần ủy quyền chưa được cấp | Chuẩn bị kết quả có thể review, giải thích hành động rồi hỏi |

Subagent được spawn không thể hỏi trực tiếp người dùng. Nó báo cáo chính xác dữ kiện còn thiếu cùng mọi công việc độc lập đã hoàn tất trong một kết quả `blocked` hoặc `partial` có cấu trúc, và coordinator sẽ trả lời từ ngữ cảnh sẵn có hoặc hỏi người dùng. Xem `.agents/skills/_shared/core/clarification-protocol.md`.

---

## Tải skill {#two-layer-skill-loading}

Agent đọc toàn bộ SKILL.md sở hữu của mình và đọc từng file `resources/` một, chỉ khi task đáp ứng trigger đã nêu của file đó: các phần checklist cho phần xác minh chưa giải quyết và error playbook chỉ sau khi quan sát thấy lỗi. Xem [Skill](./skills.md) để biết mô hình tải và [Tải tài nguyên theo task](./skills.md#resource-loading-by-task).

---

## Thực thi theo phạm vi {#scoped-execution}

Agent hoạt động trong ranh giới lĩnh vực nghiêm ngặt:

- Agent frontend sẽ không sửa mã backend
- Agent backend sẽ không chạm vào component UI
- Agent DB sẽ không triển khai endpoint API
- Agent tài liệu hóa phụ thuộc ngoài phạm vi cho agent khác

Khi phát hiện task thuộc lĩnh vực khác trong quá trình thực thi, agent ghi nhận trong file kết quả như mục escalation, thay vì cố xử lý.

---

## Chiến lược workspace {#workspace-strategy}

Cho dự án đa agent, workspace riêng biệt ngăn xung đột file:

```text
./apps/api → backend agent workspace
./apps/web → frontend agent workspace
./apps/mobile → mobile agent workspace
```

Workspace được chỉ định bằng flag `-w` khi spawn agent:

```bash
oma agent spawn backend "Implement auth API" session-01 -w ./apps/api
oma agent spawn frontend "Build login form" session-01 -w ./apps/web
```

`-w` là tùy chọn; workspace được tự động phát hiện khi bỏ qua. Dùng `--task-id` để mỗi run khớp với task trong plan, `--isolation worktree` để mỗi lần spawn có git worktree riêng, và `--read-only` cho một lượt review, để nó không thay đổi file nào:

```bash
oma agent spawn backend prompts/auth-api.md session-01 --task-id task-2 --isolation worktree
oma agent spawn qa prompts/review.md session-01 --task-id task-5 --read-only
```

---

## Luồng điều phối {#orchestration-flow}

Khi chạy workflow đa agent (`/work`):

1. **Agent PM** phân tách yêu cầu thành task với các tier ưu tiên dạng số (`1` = không phụ thuộc; tier thấp hơn chạy trước), phụ thuộc và tiêu chí chấp nhận. Plan hợp lệ hiện có sẽ được dùng lại
2. **Session được khởi tạo**: session ID được tạo, tham chiếu theo từng task được chọn, và `session-work-{sessionId}.md` cùng `task-board-{sessionId}.md` được tạo trong memory store đã cấu hình
3. **Task tier 1** bắt đầu song song (tối đa 3 agent đồng thời)
4. **Chờ**: coordinator chờ thông báo agent đã xong. Chỉ khi host không gửi thông báo, nó mới hỏi `oma agent status` với khoảng cách tăng dần
5. **Các tier sau** bắt đầu khi phụ thuộc của chúng hoàn thành
6. **Kiểm tra, merge, review**: từng kết quả được kiểm tra, công việc được merge, và kết quả đã merge được review một lần (xem bên dưới)
7. **Kết quả được thu thập** từ các file kết quả theo phạm vi run và claim có cấu trúc
8. **Báo cáo cuối** với tóm tắt session, file thay đổi, vấn đề còn lại

### Vòng lặp review giữa agent {#agent-to-agent-review-loop}

Mỗi task đã xong được kiểm tra trước: receipt kèm các kiểm tra bắt buộc của plan, rồi `oma verify agent` cho phạm vi, secret và kiểm tra theo vai trò. Các kiểm tra này mang tính cơ học. Chất lượng thiết kế và tiêu chí chấp nhận được đánh giá trong một lần QA review trên kết quả đã merge, vì agent thường đánh giá quá cao kết quả của chính mình. Phát hiện CRITICAL và HIGH quay về bên phụ trách code; phát hiện MEDIUM được ghi vào báo cáo.

Các giới hạn nằm trong `.agents/skills/_shared/core/dispatch.md`. Mỗi task có 3 lần thử, tính cả retry và giả thuyết khám phá: `oma agent begin` và `oma agent spawn` từ chối lần tiếp theo. Mỗi thay đổi có 2 vòng review, do [`oma goal cycle`](../cli-interfaces/commands.md#goal-cycle) đếm; sau đó lần chạy báo cáo cho bạn. Khi chạm giới hạn, nó giữ lại kết quả và các kiểm tra thất bại rồi báo cáo `partial` hoặc `failed`. [`/work`](./workflows.md#work) trình bày các bước bằng sơ đồ.

---

## Định nghĩa agent {#agent-definitions}

`.agents/agents/` chứa các định nghĩa subagent đã lưu trong repository và là nguồn sự thật, mỗi file cho một vai trò trong bảng [Vai trò dispatch](#dispatch-roles). Mỗi file thiết lập danh tính và `skills:` của agent, nội dung mà báo cáo cần có, cùng các quy tắc lĩnh vực; một số file bổ sung tóm tắt kiến trúc hoặc quy trình. OMA kết thúc mỗi file được ghi vào project từ các định nghĩa này bằng dòng chỉ tới execution policy và result contract dùng chung. Chúng được dùng khi spawn subagent qua Task/Agent tool (Claude Code) hoặc CLI, và OMA chiếu chúng thành [file agent native](#native-agent-files) cho từng runtime.

---

## Trạng thái runtime (memory store của dự án) {#runtime-state-project-memory-store}

Trong session điều phối, agent phối hợp qua các file bộ nhớ chia sẻ trong `.agents/state/memories/` (dự án cũ dùng fallback về đường dẫn legacy `.serena/memories/`). Thay đổi đường dẫn hoặc tên công cụ bằng `memoryConfig` trong `.agents/mcp.json`, không phải `.mcp.json` ở root repo, vốn là danh sách MCP server của Claude Code:

| File | Chủ sở hữu | Mục đích | Khác |
|------|-------|---------|--------|
| `session-{workflow}-{sessionId}.md` | Orchestrator | Session ID, trạng thái, thời gian bắt đầu, theo dõi giai đoạn | Chỉ đọc |
| `task-board-{sessionId}.md` | Orchestrator | Phân công task, ưu tiên, cập nhật trạng thái | Chỉ đọc |
| `progress-{agentId}-{taskId}-{runId}-{sessionId}.md` | Run đó | Một mục khi có thay đổi: một phần đã xong, một trở ngại, một cách làm khác | Orchestrator đọc |
| `.agents/results/result-{agentId}-{taskId}-{runId}-{sessionId}.md` | Run đó | Kết quả cuối: trạng thái (completed/failed), tóm tắt, file thay đổi, checklist tiêu chí chấp nhận | Orchestrator đọc |
| `session-metrics-{sessionId}.md` | Orchestrator | Bằng chứng session tùy chọn: sửa chữa đáng kể, làm lại, phát hiện review đã được phân xử | QA đọc |
| `lessons-{sessionId}.md` | Orchestrator | Bài học có bằng chứng cho session | Tất cả đọc |
| `experiment-ledger-{sessionId}.md` | Orchestrator/QA | Bằng chứng cho các thí nghiệm thực sự | Tất cả đọc |

Công cụ bộ nhớ có thể cấu hình. Mặc định agent đọc và ghi trực tiếp các file phối hợp này bằng công cụ file native (`Read`, `Write`, `Edit`), nhưng có thể cấu hình công cụ tùy chỉnh và base path tùy chỉnh trong `.agents/mcp.json`:

```json
{
  "memoryConfig": {
    "provider": "file",
    "basePath": ".agents/state/memories",
    "tools": {
      "read": "Read",
      "write": "Write",
      "edit": "Edit"
    }
  }
}
```

---

## Liên quan {#related}

- [Skill](./skills.md): cách một skill được chọn và cách tài nguyên của nó được tải
- [Workflow](./workflows.md): các slash workflow đọc skill
- [Thực thi song song](./parallel-execution.md)
- [Kết quả agent và resume](../guide/agent-results-and-resume.md): vòng đời `oma agent begin` → `oma agent verify` → `oma agent finish`
- [Model theo agent](../guide/per-agent-models.md)
