---
title: Giới thiệu
description: Tổng quan toàn diện về oh-my-agent, framework điều phối đa agent biến trợ lý lập trình AI thành đội ngũ kỹ thuật chuyên biệt với các gói skill, định nghĩa subagent, cơ chế tải skill lũy tiến và khả năng di chuyển giữa các IDE.
---

# Giới thiệu

oh-my-agent là framework điều phối đa agent dành cho IDE và công cụ CLI có AI. Thay vì dựa vào một trợ lý AI duy nhất cho mọi việc, oh-my-agent phân phối công việc qua các gói skill và các vai trò dispatch chuẩn. Các tệp định nghĩa subagent được kiểm soát trong repository, mỗi vai trò một tệp, cung cấp các persona có thể tái sử dụng cho triển khai, review, lập kế hoạch, gỡ lỗi, tài liệu, nghiên cứu và hạ tầng. `research-explorer.md` ánh xạ tới vai trò chuẩn `explore`.

OMA cung cấp các kiểm tra cơ học khi bạn gọi chúng hoặc chọn workflow có chứa chúng. `oma verify agent <agent-type>` chạy các kiểm tra cho loại agent đã chọn; `/oma-mode` thêm vòng [judge](./glossary.md#judge) trên các tiêu chí hoàn thành; Stop hook của vendor đang bật ([stop gate](./glossary.md#stop-gate)) có thể giữ workflow mở trong khi các kiểm tra đã cấu hình chạy. Chỉ tải skill không tạo thành điều kiện chấp nhận, và prompt thông thường không tự động chạy mọi cổng kiểm tra của workflow. Hãy dùng tiêu chí chấp nhận của workflow và các tệp kết quả để quyết định việc gì đã hoàn tất.

Toàn bộ hệ thống nằm trong thư mục di động `.agents/` bên trong dự án. Bạn có thể chuyển giữa Claude Code, Codex CLI, Antigravity CLI hoặc IDE, Cursor, OpenCode và các công cụ được hỗ trợ khác, còn cấu hình agent đi cùng mã nguồn.

Bắt đầu từ [Chọn cách thiết lập](./choose-setup.md): tải một skill cho một task trong agent hiện tại, chọn skill preset của runtime cho hook và workflow, hoặc cài plugin Claude Code. Việc tải skill tạm thời cung cấp instruction và file hỗ trợ; dependency của CLI, rule dự án và dịch vụ bên ngoài vẫn được nêu rõ. Cài runtime tạo [SSOT](./glossary.md#ssot) và các tích hợp vendor.

Dùng [Quick Start](./quick-start.md) cho task đầu tiên và các kiểm tra đã quan sát. `oma doctor` kiểm tra một bản cài runtime; [Các mặc định quan trọng](./important-defaults.md) giải thích provider và cấu hình của nó. Chuyển sang `/work` khi cần điều phối và các skill được tham chiếu đã được cài.

---

## Mô hình đa agent

Các trợ lý lập trình AI truyền thống thường xử lý frontend, backend, database, bảo mật và hạ tầng từ cùng một ngữ cảnh prompt. Điều đó có thể dẫn đến:

- **Pha loãng ngữ cảnh**: nạp kiến thức cho mọi domain làm lãng phí cửa sổ ngữ cảnh
- **Không rõ quyền sở hữu**: tác vụ liên domain không có ranh giới rõ ràng cho từng phần
- **Điều phối thủ công**: các tính năng phức tạp trải rộng nhiều domain cần host hoặc người dùng tự chọn các lần bàn giao

OMA gán domain cho skill và định tuyến công việc của task tới agent:

1. **Mỗi skill có một domain chính.** Skill frontend biết React/Next.js, shadcn/ui, TailwindCSS v4 và kiến trúc FSD-lite. Skill backend biết mẫu Repository-Service-Router, truy vấn tham số hóa và xác thực JWT. Các domain có thể giao nhau ở ranh giới, vì vậy hãy dùng tiêu chí chấp nhận của tác vụ để quyết định khi nào cần skill thứ hai hoặc workflow điều phối.

2. **Các agent có thể chạy song song.** Trong khi agent backend xây dựng API, agent frontend có thể làm việc trong workspace riêng. Orchestrator điều phối thông qua các tệp và receipt bền vững, gắn với từng lần chạy.

3. **Hướng dẫn chất lượng có sẵn.** Skill chứa checklist domain, playbook lỗi và quy tắc [charter](./glossary.md#charter). Charter preflight thu hẹp phạm vi trước khi viết mã; QA review chạy khi workflow đã chọn có bước đó hoặc khi bạn yêu cầu.

---

## Danh mục hiện tại: skill, định nghĩa, workflow

Danh mục tách riêng ba khái niệm dễ nhầm:

- **[Skill](./glossary.md#skill)** là các gói kiến thức domain dưới `.agents/skills/*/SKILL.md`. Chúng định tuyến từ ý định trong ngôn ngữ tự nhiên và tải tài nguyên theo từng lớp.
- **[Định nghĩa agent](./glossary.md#agent-definition)** là các tệp dưới `.agents/agents/`. Chúng cung cấp persona subagent theo vendor và tham chiếu tới một hoặc nhiều skill.
- **[Workflow](./glossary.md#workflow)** là các định nghĩa quy trình dưới `.agents/skills/<name>/SKILL.md` (`metadata.oma-kind: workflow`). `oma-mode`, `work` và `ultrawork` là workflow [liên tục](./glossary.md#persistent-workflow); các workflow còn lại chạy tới báo cáo rồi không giữ chế độ liên tục.

Các phần dưới đây giữ lại danh mục skill chi tiết. Khi tên hoặc mô tả thay đổi, frontmatter của `SKILL.md` đang chạy là nguồn có thẩm quyền.

Các tệp định nghĩa được kiểm soát bao phủ các vai trò runtime, mỗi vai trò một tệp: `research-explorer.md` ánh xạ tới `explore`, còn các tệp định nghĩa còn lại ánh xạ tới những vai trò được nêu trong [Agents](../core-concepts/agents.md).

### Ý tưởng, kiến trúc và lập kế hoạch

| Agent | Vai trò | Khả năng chính |
|-------|------|-----------------|
| **oma-brainstorm** | Khơi gợi ý tưởng theo thiết kế trước | Khám phá ý định người dùng, đề xuất 2-3 hướng với phân tích đánh đổi, tạo tài liệu thiết kế trước khi viết mã. Workflow `/brainstorm` chạy 7 bước: Context, Questions, Approaches, Design, Blind Review, Documentation (`docs/decisions/`), chuyển sang `/plan`. |
| **oma-architecture** | Chuyên gia kiến trúc hệ thống | Ranh giới module/service/quyền sở hữu, phân tích đánh đổi, tổng hợp stakeholder. Phương pháp: định tuyến chẩn đoán, so sánh design-twice, phân tích rủi ro kiểu ATAM, ưu tiên kiểu CBAM, ghi quyết định kiểu ADR. Mặc định có ý thức về chi phí. |
| **oma-pm** | Quản lý sản phẩm | Phân rã yêu cầu thành các task có ưu tiên và dependency. Định nghĩa API contract. Xuất `.agents/results/plan-{sessionId}.json` làm bàn giao cho orchestrator; orchestrator tạo và quản lý task board. Hỗ trợ khái niệm ISO 21500, khung rủi ro ISO 31000 và quản trị ISO 38500. |

### Triển khai

| Agent | Vai trò | Tech stack và tài nguyên |
|-------|------|----------------------|
| **oma-frontend** | Chuyên gia UI/UX | React, Next.js, TypeScript, TailwindCSS v4, shadcn/ui, kiến trúc FSD-lite. Thư viện: luxon (ngày tháng), ahooks hoặc @mantine/hooks (hooks), es-toolkit (tiện ích), Jotai/Zustand (client state), TanStack Query qua hook do orval tạo (server state), @tanstack/react-form + Zod (form), better-auth (auth), nuqs (state URL). Tài nguyên: `execution-protocol.md`, `tech-stack.md`, `tailwind-rules.md`, `snippets.md`, `angular-rules.md`, `error-playbook.md`, `checklist.md`. |
| **oma-backend** | Chuyên gia API và server | Kiến trúc sạch (Router-Service-Repository-Models). Không phụ thuộc stack; phát hiện Python/Node.js/Rust/Go/Java/Elixir/Ruby/.NET từ manifest dự án. Xác thực bằng JWT + Argon2id. Preset có sẵn: Python (Litestar với SQLAlchemy 2 (async) qua Advanced Alchemy, model msgspec, JWT auth tích hợp), Node.js (NestJS + Prisma, test bằng Vitest) và Rust (Axum + SQLx); dự án cài với preset FastAPI trước đây vẫn giữ FastAPI. Tài nguyên: `execution-protocol.md`, `orm-reference.md`, `checklist.md`, `error-playbook.md`, cùng tham chiếu stack (`stack/` khi có, nếu không thì `variants/<language>/` tương ứng). Hỗ trợ `/stack-set` để tạo tham chiếu `stack/` theo ngôn ngữ. |
| **oma-mobile** | Mobile đa nền tảng | Flutter, Dart, Riverpod/Bloc để quản lý state, Dio với interceptor cho lời gọi API, GoRouter để điều hướng. Kiến trúc sạch: domain-data-presentation. Material Design 3 (Android) + iOS HIG. Mục tiêu 60fps. Cũng hỗ trợ React Native, iOS native bằng Swift (SwiftUI + `@Observable` trên iOS 17+, `swift-openapi-generator` của Apple cho API client, bố cục dự án `App/Core/Features/Shared`) và Android native bằng Kotlin (Jetpack Compose, Hilt, client `*Api` được tạo qua Ktor). Tài nguyên: `execution-protocol.md`, `tech-stack.md`, `checklist.md`, `error-playbook.md`; `stack.yaml`, `tech-stack.md` và `snippets.md` của từng nền tảng (pattern màn hình, state, data-layer và API) nằm trong `variants/<platform>/`. Skill đọc `stack/` khi `/stack-set` đã tạo và variant tương ứng trong trường hợp còn lại. |
| **oma-db** | Kiến trúc database | Mô hình hóa database SQL, NoSQL và vector. Thiết kế schema (mặc định 3NF), chuẩn hóa, đánh index, transaction, quy hoạch dung lượng và chiến lược backup. Hỗ trợ thiết kế nhận biết ISO 27001/27002/22301. Tài nguyên: `execution-protocol.md`, `document-templates.md`, `anti-patterns.md`, `vector-db.md`, `migration-playbook.md`, `query-tuning.md`, `iso-controls.md`, `checklist.md`, `error-playbook.md`, `examples.md`. |

### Thiết kế

| Agent | Vai trò | Khả năng chính |
|-------|------|-----------------|
| **oma-design** | Hệ thống thị giác và định hướng thiết kế | Định nghĩa hoặc review hệ thống thị giác, `DESIGN.md` hoặc định hướng redesign: quyết định về typography, bố cục, màu sắc, chuyển động và tương tác. Xác định ý định thiết kế của dự án và tải một external design skill cho mỗi thao tác (Interface Design cho giao diện sản phẩm, Impeccable cho phê bình, audit và trau chuốt, Taste cho chỉ đạo mỹ thuật web khác); tác vụ chỉ viết tài liệu hoặc token-contract vẫn xử lý cục bộ. Giữ nguyên thương hiệu, stack và độ phủ font CJK hiện có, với WCAG AA làm mục tiêu accessibility mặc định. Chỉ hỏi về lựa chọn quan trọng chưa chốt và chỉ trình bày phương án thay thế khi còn lựa chọn mở. Không viết mã triển khai; bàn giao cho `oma-frontend` hoặc `oma-mobile`. Tùy chọn đầu vào Stitch và getdesign. Tài nguyên: `execution-protocol.md`, `external-design-skills.md`, `product-interface-review.md`, `redesign-protocol.md`, `design-md-spec.md`, `design-tokens.md`, `data-grid.md`, `asset-strategy.md`, `getdesign-fetcher.md`, `stitch-integration.md`, `checklist.md`, `error-playbook.md`. |

### Hạ tầng, DevOps và observability

| Agent | Vai trò | Khả năng chính |
|-------|------|-----------------|
| **oma-tf-infra** | Infrastructure-as-code | Terraform đa cloud (AWS, GCP, Azure, Oracle Cloud). Xác thực OIDC-first, IAM quyền tối thiểu, policy-as-code (OPA/Sentinel), tối ưu chi phí. Hỗ trợ kiểm soát AI ISO/IEC 42001, tính liên tục ISO 22301 và tài liệu kiến trúc ISO/IEC/IEEE 42010. Tài nguyên: `multi-cloud-examples.md`, `cost-optimization.md`, `policy-testing-examples.md`, `iso-42001-infra.md`, `checklist.md`. |
| **oma-dev-workflow** | Tự động hóa task monorepo | mise task runner, pipeline CI/CD, database migration, điều phối release, git hooks và xác nhận pre-commit. Cũng cấu hình các tool lint, format, typecheck theo ngôn ngữ và commitlint. Tài nguyên: `mise-basics.md`, `tooling-profiles.md`, `validation-pipeline.md`, `example-task-wiring.md` (migration, tạo API client, i18n build), `release-coordination.md`, `troubleshooting.md`. |
| **oma-observability** | Bộ định tuyến observability theo ý định | Bao phủ tín hiệu MELT+P (metrics/logs/traces/profiles/cost/audit/privacy), tinh chỉnh transport (UDP/MTU, OTLP gRPC và HTTP, topology Collector, sampling), truyền W3C Trace Context, quản lý SLO và cảnh báo burn-rate, điều tra pháp y sự cố (định vị 6 chiều), meta-observability (tự kiểm tra, đồng bộ đồng hồ, cardinality, retention). Tài nguyên tải theo trigger tương ứng; Fluentd, Fluent Bit hoặc OTel Collector được chọn dựa trên workload, plugin và yêu cầu vận hành. |

### Chất lượng và gỡ lỗi

| Agent | Vai trò | Khả năng chính |
|-------|------|-----------------|
| **oma-qa** | Đảm bảo chất lượng | Audit bảo mật (OWASP Top 10), phân tích hiệu suất, accessibility (WCAG 2.2 AA), review chất lượng mã. Mức độ: CRITICAL/HIGH/MEDIUM/LOW kèm file:line và mã khắc phục. Hỗ trợ đặc tính chất lượng ISO/IEC 25010 và tương thích kiểm thử ISO/IEC 29119. Việc quét dựa trên scanner và penetration test thuộc về `oma-security`. Tài nguyên: `execution-protocol.md`, `iso-quality.md`, `checklist.md`, `error-playbook.md`. |
| **oma-debug** | Chẩn đoán và sửa lỗi | Phương pháp tái hiện trước. Phân tích nguyên nhân gốc, sửa tối thiểu, bắt buộc kiểm thử hồi quy, quét mẫu tương tự. Dùng công cụ MCP code-intelligence (`oma-code`, Serena hoặc Gortex) để truy vết symbol. Tài nguyên: `execution-protocol.md`, `bug-report-template.md`, `error-playbook.md`. |
| **oma-refactor** | Tái cấu trúc bảo toàn hành vi | Tái cấu trúc tăng dần an toàn, có safety net từ characterization test. Nhắm hotspot (complexity × churn), chọn code smell/SATD, hoàn nguyên theo phương pháp Mikado khi thất bại, dùng expand-contract cho thay đổi có state, các bước nhỏ chỉ refactor (không trộn thay đổi hành vi). Biến đổi ưu tiên engine (IDE rename, jscodeshift/ast-grep), đo bằng `lizard` / `radon` đã cài sẵn. Khả năng đọc là tiêu chí thành công; metric chỉ là đại diện. |

### Bản địa hóa, điều phối và git

| Agent | Vai trò | Khả năng chính |
|-------|------|-----------------|
| **oma-translation** | Dịch thuật theo ngữ cảnh | Phương pháp dịch gồm bốn bước: đọc ý nghĩa và cú pháp được bảo vệ, chọn ngữ vực, tái tạo bằng ngôn ngữ đích và giữ phong cách tác giả khi phù hợp. Profile theo ngôn ngữ đích (`resources/lang/{code}.md`) chứa quy tắc ngữ vực và typography. Tài nguyên: `translation-rubric.md`, `anti-ai-patterns.md`, `style-skills.md`, `lang/{ko,ja,zh,en}.md`. |
| **oma-orchestration** | Điều phối đa agent tự động | Spawn subagent CLI song song, điều phối qua các tệp session, task-board, progress và result bền vững, đồng thời theo dõi vòng xác minh. Giới hạn: 3 agent cùng lúc, 3 lần thử cho mỗi task (lần đầu, các lần retry và giả thuyết khám phá cộng lại) và 2 vòng review cho mỗi thay đổi. Chọn các skill reference cho từng task và ghi lại dưới dạng ghi chú của coordinator. Bao gồm vòng review giữa các agent và bằng chứng session tùy chọn. Tài nguyên: `subagent-prompt-template.md`. |
| **oma-scm** | Quản lý cấu hình phần mềm (SCM) và Git | Xử lý chiến lược branch, workflow merge/rebase/conflict, worktree, baseline và theo dõi trạng thái release. Đồng thời hướng dẫn Conventional Commit với staging an toàn; trailer co-author lấy từ cấu hình hiệu lực `scm.co_author` khi được bật. |

### Tìm kiếm, hồi tưởng và xử lý tài liệu

| Agent | Vai trò | Khả năng chính |
|-------|------|-----------------|
| **oma-search** | Bộ định tuyến tìm kiếm nguồn bên ngoài | Chọn một route chính cho mỗi yêu cầu: `docs` (Context7, tìm trang chính thức khi cần), `web` (provider `native`, `brave` hoặc `exa` đã cấu hình), `code` (`oma search code` trên `gh`/`glab`), hoặc `fetch` (URL đã biết). Trả về nguồn kèm route, provider thực tế, trạng thái đã đọc nội dung, bằng chứng hỗ trợ và giới hạn; không gán điểm tin cậy dạng số. Chỉ thêm route khác khi thiếu bằng chứng cần bổ sung, và provider chỉ định gặp lỗi sẽ được báo cáo thay vì thay thế âm thầm. Flags: `--docs`, `--code`, `--web`, `--strict`, `--wide`, `--gitlab`. Điều hướng mã cục bộ dùng các công cụ mã đã cấu hình. |
| **oma-recap** | Hồi tưởng công việc đa công cụ | Phân tích lịch sử hội thoại từ Grok, Claude, Codex, Qwen, Cursor và Antigravity. Giải quyết đầu vào ngày/cửa sổ bằng ngôn ngữ tự nhiên, nhóm theo nội dung công việc (theo project đối với cửa sổ từ 3 ngày trở lên), trích xuất chủ đề, dựng tóm tắt theo ngày/kỳ và ghi lại khi CLI giới hạn cửa sổ yêu cầu ở 30 ngày. |
| **oma-hwp** | HWP và Office → Markdown | Chuyển đổi HWP/HWPX/HWPML, DOCX, XLSX và PPTX qua `bunx kordoc@latest`. Giữ tiêu đề, bảng (kể cả bảng lồng), footnote, hyperlink và hình ảnh. Ghi bảng thành bảng pipe GFM. Chỉ đọc. |
| **oma-pdf** | PDF → Markdown | Chuyển đổi tài liệu PDF qua `uvx opendataloader-pdf`. Giữ tiêu đề, bảng, danh sách, hình ảnh; bản scan tiếng Hàn và tiếng Anh dùng `kordoc`, chữ viết khác dùng chế độ hybrid OCR; cần Java 11+. |

### Viết học thuật và nghiên cứu

| Agent | Vai trò | Khả năng chính |
|-------|------|-----------------|
| **oma-academic-writing** | Văn phong học thuật cấp xuất bản | Soạn, sửa và audit essay, report, abstract, executive summary, conclusion và literature review. Áp dụng hướng dẫn cấu trúc câu (nhịp điệu, câu mở đầu, liên kết đoạn), hướng dẫn động từ (`academic-verb-guide.md`: nghĩa chính xác và độ mạnh bằng chứng), hedging khớp với bằng chứng và kiểm tra prose anti-AI. Trích dẫn ràng buộc rubric được cung cấp trước khi đánh giá, và dùng Claim-Evidence Map cùng reverse outlining. Chế độ: `draft` / `revise` / `review`. |
| **oma-scholar** | Trợ lý sidecar cho bài nghiên cứu | Tìm kiếm, tạo, xác thực, review và so sánh bài nghiên cứu qua đặc tả sidecar Knows `.knows.yaml` (v0.9.0 / `paper@1`). Truy cập claim/evidence/relation tiết kiệm token (~700 token chỉ claim so với ~10K PDF đầy đủ). `oma scholar search/resolve/get/lint` trên knows.academy và OpenAlex, dùng Semantic Scholar khi OpenAlex không có gì. Chống bịa: bỏ qua field chưa biết thay vì đoán. |

### Bảo mật

| Agent | Vai trò | Khả năng chính |
|-------|------|-----------------|
| **oma-security** | Quét và xác thực bảo mật | Quét mã nguồn ứng dụng, agent skill và thành phần MCP, xác thực phát hiện và cấu hình scan gate. Theo mặc định, agent tự đọc mã nguồn ứng dụng hoặc diff (Cloudflare `security-audit`, Deepsec hoặc Cisco AI Deep SAST khi người dùng gọi tên hoặc đồng ý chi phí), Cisco Skill Scanner kiểm tra gói agent skill và Cisco MCP Scanner kiểm tra thành phần MCP. Penetration test trong runtime không có engine mặc định: penetration test cho bản triển khai web thử nghiệm có phạm vi chỉ chạy khi có yêu cầu ARTEX rõ ràng, trên nền tảng ARTEX đã qua rà soát do người dùng cung cấp. Dùng `oma-qa` cho review chất lượng tổng quát và các skill domain để khắc phục. |

### Tài liệu và meta-tooling

| Agent | Vai trò | Khả năng chính |
|-------|------|-----------------|
| **oma-docs** | Bộ phát hiện drift tài liệu | Chế độ `verify` kiểm tra xác định `docs/**/*.md` để tìm ref hỏng (đường dẫn file, script) và thoát 0/1; chế độ `sync` liên hệ git diff với tài liệu ứng viên và tạo đề xuất patch của host-LLM để xác nhận theo từng tài liệu (không tự áp dụng). Kiểm tra URL do `lychee` đảm nhiệm; CLI phát JSON có cấu trúc, host LLM thực hiện toàn bộ tổng hợp (không gọi vendor SDK). Không sửa `.agents/`. |
| **oma-skill-creation** | Chuyên gia tạo skill | Tạo, cập nhật và audit skill OMA. Chỉ viết những gì mô hình không thể tự biết, thành một quy trình với lệnh và file thật, và nêu tên skill liền kề sẽ tiếp nhận công việc. Chạy `oma skill lint` và `oma skill audit` để phát hiện tham chiếu hỏng và mô tả trùng (cảnh báo ≥ 60%, fail ≥ 75% TF-IDF cosine). Đẩy chi tiết biến thể dài vào `resources/`. |
| **oma-explanation** | Bộ giải thích thay đổi và chủ đề | Biến diff, PR, branch hoặc khoảng commit thành explainer HTML offline tự chứa với các phần Background, Intuition, Code và Quiz, hoặc giải thích một chủ đề dưới dạng bảng trực quan một trang. Model viết bản nháp, `oma explain render` ghi trang vào `.agents/results/explain/`, `oma explain validate` kiểm tra và `oma explain render --open` mở trang đó. |

### Nghiên cứu thị trường

| Agent | Vai trò | Khả năng chính |
|-------|------|-----------------|
| **oma-market** | Tình báo tín hiệu cộng đồng | Chạy engine upstream `last30days` (Reddit với upvote và comment thực, X, transcript YouTube, TikTok, HN, Polymarket, GitHub, arXiv, Techmeme, Bluesky, web và hơn nữa) qua `oma market run`; engine được cài qua skills CLI (`oma market update`), và oma gate mọi lần chạy bằng `detect-trap`, phân loại ý định (pain / trend / competitor / discovery) và thêm các phần SWOT / Porter's 5F / PESTEL. Xuất một brief tuân thủ LAW tại `.agents/results/market/{slug}-{YYYYMMDD}.md`. |

### Media và tạo nội dung

| Agent | Vai trò | Khả năng chính |
|-------|------|-----------------|
| **oma-image** | Bộ định tuyến hình ảnh đa vendor | Dùng vendor sẵn sàng đầu tiên hoặc so sánh tất cả: Codex (qua ChatGPT OAuth, ưu tiên CLI), Antigravity (qua CLI `agy` + Gemini Code Assist) và Pollinations (API key, ảnh được trả từ số dư pollen). Giải quyết brief từ các chi tiết đã cung cấp và giá trị mặc định hợp lý, chỉ hỏi về lựa chọn quan trọng còn thiếu, tối đa 5 ảnh tham chiếu với Codex và 3 với Antigravity, guardrail chi phí (xác nhận ở mức ≥ $0.20), `manifest.json` để tái lập. Thiết lập nằm dưới `image:` trong `.agents/oma-config.yaml`. CLI: `oma image generate`, `oma image edit` (một thay đổi được mô tả trên ảnh, bằng Codex hoặc Antigravity), `oma image doctor` và `oma image vendor list`. |
| **oma-slide** | Bộ tạo deck HTML giàu animation | Tạo deck trình bày khác biệt, chống “AI slop”, trên canvas cố định 1920×1080, sau đó xác thực hình học có tính xác định, bundle thành HTML một file và xuất PDF/PNG/PPTX qua CLI `oma slide`. Preset style + template đậm, font riêng cho từng ngôn ngữ CJK, bắt buộc focus nhìn thấy, vòng validate tự sửa tối đa 3 lần. Ủy quyền hình ảnh cho `oma-image`; tùy chọn xuất/nhập Canva MCP. CLI: `oma slide create`, `oma slide style get`, `oma slide asset fetch-video`, `oma slide validate`, `oma slide bundle`, `oma slide export pdf|png|pptx`. |
| **oma-video** | Bộ định tuyến video ngắn, explainer và demo | Tạo shorts/reels (9:16), explainer (16:9) và demo do người ghi (16:9) qua CLI `oma video`. Asset bus xác định (`script.json` → `timing.json` → `render-spec.json`) cấp dữ liệu cho compositor HyperFrames được quản lý; provider asset có thể dùng fallback cục bộ, còn thiếu composition/toolchain hoặc lỗi render sẽ làm run thất bại. Visual stock được chọn bằng `--visual stock`; visual dạng slide cần `visual.ref` trỏ tới một deck có sẵn. Demo cần `--polish` để tạo video đã che thông tin cá nhân và sẵn sàng bàn giao; không có flag này thì đầu ra là capture thô. Capture của người không bao giờ tự động hóa credential. Thiết lập nằm dưới `video:` trong `.agents/oma-config.yaml`. |
| **oma-voice** | TTS và STT local-first | Dùng Voicebox hoặc VoiceStudio cục bộ qua `oma voice` cho file speech và transcript, và MCP của Voicebox cho thông báo bằng giọng nói, không gọi cloud hay tính phí mỗi lượt. TTS mặc định WAV và có thể chuyển cục bộ sang MP3. Voicebox tự chia văn bản TTS dài (tối đa 50.000 ký tự), input STT tối đa 30 phút; file speech và transcript ghi manifest. |

---

## Mô hình tiết lộ lũy tiến

oh-my-agent dùng kiến trúc skill hai lớp để tránh làm cạn cửa sổ ngữ cảnh:

**Lớp 1: SKILL.md (tải khi skill được định tuyến)**
Chứa identity của agent, điều kiện định tuyến, quy tắc cốt lõi và hướng dẫn “when to use / when NOT to use”. Đây là toàn bộ nội dung được tải khi agent chưa làm việc chủ động.

**Lớp 2: resources/ (tải theo nhu cầu)**
Chứa protocol thực thi, tham chiếu tech stack, code snippet, playbook lỗi, checklist và ví dụ. Chỉ tải khi agent được gọi cho một tác vụ, và khi đó chỉ tải tài nguyên liên quan tới loại tác vụ cụ thể (`context-loading.md` cho biết khi nào đọc từng tài nguyên).

Lượng ngữ cảnh tiết kiệm được phụ thuộc vào skill và task, vì vậy hãy đo thay vì giả định một con số. Xem [toán tiết kiệm token](../core-concepts/skills.md#token-savings-math) để biết script và phạm vi các ước tính của nó.

---

## .agents/: Nguồn sự thật duy nhất (SSOT)

Mọi thứ oh-my-agent cần đều nằm trong thư mục `.agents/`:

```text
.agents/
├── oma-config.yaml   # Shared preferences and provider/model settings
├── mcp.json          # MCP server configuration
├── skills/           # Skill and workflow directories + _shared resources
│   ├── _shared/      # Core resources used by all agents
│   ├── oma-{skill}/  # Per-skill SKILL.md + resources/variants
│   └── {workflow}/   # Workflow SKILL.md (metadata.oma-kind: workflow)
├── agents/           # Subagent definitions
├── hooks/            # Hook sources, including core/triggers.json
├── rules/            # Project rules projected into vendor files
├── results/          # Plans (plan-{sessionId}.json) and agent results
└── state/            # Active workflow state files
```

Thư mục `.claude/` chỉ là lớp tích hợp IDE. Nó chứa symlink trỏ về `.agents/`, cùng hook để phát hiện từ khóa và statusline HUD. Thư mục `.agents/state/memories/` chứa state điều phối runtime trong các session orchestration (project cũ fallback về đường dẫn legacy `.serena/memories/`).

Kiến trúc này khiến cấu hình agent của bạn:

- **Di động**: chuyển IDE mà không cần cấu hình lại
- **Được quản lý phiên bản**: commit `.agents/` cùng mã nguồn
- **Có thể chia sẻ**: thành viên trong team nhận cùng thiết lập agent

---

## IDE và công cụ CLI được hỗ trợ

oh-my-agent hoạt động với các IDE và CLI có AI đã chọn thông qua cơ chế tải skill/prompt native hoặc các tệp tích hợp được tạo:

| Công cụ | Phương thức tích hợp | Agent song song |
|------|-------------------|----------------|
| **Claude Code** | Skill native + Agent tool | Agent tool để chạy song song thực sự |
| **Antigravity CLI/IDE** | Skill tự tải; MCP setting chiếu cho `agy` | `oma agent spawn` |
| **Codex CLI** | Skill tự tải | Yêu cầu song song do model điều phối |
| **Cursor** | Skill tự tải; rule, hook và agent trong `.cursor/` | `Task` (`/agent-name`) + `oma agent spawn` |
| **OpenCode** | Skill + cầu nối plugin trong process + subagent được tạo (`.opencode/agents/`) | `oma agent spawn --vendor opencode` |
| **Kimi Code CLI** | Skill tự tải; hook trong `~/.kimi-code/`; `oma-code` MCP theo project | `oma agent spawn --vendor kimi` |

Cách spawn agent thích ứng với từng vendor được chọn thông qua phát hiện vendor và cấu hình đang hoạt động. Runtime cùng vendor có thể dùng subagent native; công việc cross-vendor fallback về `oma agent spawn`. Xem [Parallel Execution](../core-concepts/parallel-execution.md) để biết quy tắc dispatch.

---

## Luồng xử lý một yêu cầu

Keyword hook, skill injector và Stop hook chỉ chạy trên các host có bật tích hợp hook. Keyword hook và skill injector chạy lần lượt trên cùng một prompt, và context mà chúng chèn vào được gộp lại.

```mermaid
flowchart TD
  P["User prompt"] --> SL{"Starts with a /command?"}
  SL -->|yes| WF["Workflow: .agents/skills/name/SKILL.md"]
  SL -->|no| KD["Keyword hook checks triggers.json"]
  KD -->|"explicit name of oma-mode, ultrawork, or work"| CTX["Inject OMA WORKFLOW context"]
  CTX --> WF
  KD -->|"then, unless a persistent workflow is active"| SI["Skill injector adds up to 3 skill hints"]
  SI --> HOST["Host picks skills by name, most hosts also by description"]
  WF --> SK["Skills: .agents/skills/*/SKILL.md"]
  HOST --> SK
  WF --> AG["Agents: native subagent or oma agent spawn"]
  AG --> GATE["Workflow gates: verify script, QA review, oma-mode judge"]
  GATE --> STOP["Stop hook keeps a persistent workflow open until done or 'workflow done'"]
```

Nguồn: `.agents/hooks/core/keyword-detector.ts` (bỏ qua slash command, khớp tên mode tường minh), `.agents/hooks/core/skill-injector.ts`, `.agents/hooks/core/persistent-mode.ts` và các tệp workflow dưới `.agents/skills/*/SKILL.md`. Không phải workflow nào cũng có mọi cổng kiểm tra: `/work` chạy verify script, `/review` chạy QA review, còn `/oma-mode` thêm [judge](./glossary.md#judge).

---

## Hệ thống định tuyến skill

Host chọn skill dựa trên tên của các skill đã cài, và ở đa số host còn dựa trên mô tả. Bản đồ định tuyến của OMA (`.agents/skills/_shared/core/skill-routing.md`) xác định skill nào sở hữu kết quả nào; hãy định tuyến theo kết quả được yêu cầu và các dependency của nó, không chỉ dựa vào một từ khóa. Việc chọn skill không khởi động workflow và cũng không cho phép ủy quyền.

| Kết quả được yêu cầu | Skill sở hữu |
|---|---|
| API ứng dụng, auth phía server, logic service/truy cập dữ liệu | oma-backend |
| Schema, thiết kế migration, đánh index, tinh chỉnh query, vận hành database | oma-db |
| Component, trang, form web, client state | oma-frontend |
| Màn hình mobile, widget, tích hợp nền tảng | oma-mobile |
| Ranh giới hệ thống, đánh đổi kiến trúc, ADR | oma-architecture |
| Chẩn đoán và sửa hành vi sai | oma-debug |
| Review tính đúng, bảo mật, accessibility, hiệu suất | oma-qa |
| Hệ thống thị giác, DESIGN.md, định hướng redesign | oma-design |
| Ý tưởng hoặc khám phá phương án thay thế theo yêu cầu | oma-brainstorm |
| Yêu cầu, dependency, tiêu chí chấp nhận | oma-pm |
| Thực thi song song các chuyên gia theo yêu cầu | oma-orchestration |
| Git branch, commit, merge, lịch sử repository | oma-scm |

Với các domain khác, host chọn trong các skill đã cài. Công việc đa domain không có chuỗi cố định: quyết định kiến trúc hoặc sản phẩm chưa chốt sẽ được giải quyết trước, và công việc backend với client có thể chạy song song khi API contract dùng chung đã sẵn sàng.

---

## HUD statusline

Khi chạy trong Claude Code, oh-my-agent hiển thị chỉ báo trạng thái liên tục `[OMA]` trên status bar, cho biết:

- Tên model (ví dụ Opus, Sonnet)
- Mức sử dụng context với màu (xanh < 70%, vàng 70-85%, đỏ > 85%)
- State workflow đang hoạt động (nếu có workflow liên tục)

HUD được cung cấp bởi `.agents/hooks/core/hud.ts`, dùng tính năng hook `statusLine` của Claude Code.

### Command Code

Command Code không có lệnh `statusLine` tự do: hàng bên dưới ô nhập là một đối tượng `statusline` có cấu trúc trong `~/.commandcode/settings.json`, được cấu hình bằng `/statusline`. Khi OMA cài đặt hoặc liên kết Command Code, nó khởi tạo sẵn bố cục mặc định **một lần**, chỉ khi bạn chưa có `statusline` của riêng mình. Bố cục này bật các mục tích hợp tương ứng với OMA HUD: mô hình, mức dùng ngữ cảnh, nhánh Git và các huy hiệu tác vụ nền, chế độ quyền, IDE, pull request, taste và gợi ý phím tắt, cùng mô hình giai đoạn ghim bên phải và nhóm `legacy-mods`. Một `statusline` có sẵn không bao giờ bị ghi đè, các khóa cấu hình khác được giữ nguyên, và `oma uninstall` chỉ gỡ khóa này khi nó vẫn giống hệt bản khởi tạo của OMA; mọi thay đổi bạn tự cấu hình hoặc chỉnh bằng `/statusline` đều được giữ lại.

Các trường mà mục tích hợp không hiển thị được (chi phí phiên, giới hạn 5h/7d, số dòng thêm/xóa, trạng thái subagent và hàng đợi, workflow OMA đang chạy, token và nhãn `[OMA]`) sẽ cần một đoạn mod Command Code qua `cmd.ui.setStatus`. OMA chưa cung cấp đoạn này: dữ liệu thanh trạng thái của vendor chứa chi phí và giới hạn tốc độ không được truyền tới mod, còn mod `oh-my-agent-commandcode` được cài riêng bằng `cmd mods add`. Nhóm `legacy-mods` khởi tạo sẵn đã bật, nên mọi đoạn mod trong tương lai sẽ hiển thị trên hàng mà không cần đổi cấu hình.

---

## Tự động phát hiện

Một lệnh slash sẽ khởi động workflow. Với yêu cầu thông thường, hệ thống hook của oh-my-agent quét input theo các bảng từ khóa trong `.agents/hooks/core/triggers.json` (được inline vào binary `oma` và dùng chung cho mọi vendor), hỗ trợ English, Korean, Japanese, Chinese, Spanish, French, German, Portuguese, Russian, Dutch và Polish.

- **Gợi ý skill** (ví dụ “run a security audit”) → skill injector nêu tối đa ba skill phù hợp; ghi chú này mang tính tham khảo và không khởi động workflow nào
- **Workflow liên tục** (`oma-mode`, `work`, `ultrawork`) → chỉ khởi động từ văn bản thường khi prompt dùng tên tường minh của workflow đó (ví dụ `ultrawork: add rate limiting`)
- **Mọi workflow khác** → chỉ khởi động từ `/command` của nó
- **Input mang tính thông tin** (ví dụ “what is ultrawork?”) → bị lọc, không kích hoạt workflow
- **`/command` rõ ràng** → hook bỏ qua detection để tránh trùng lặp
- **Workflow liên tục đang hoạt động** đưa agent quay lại làm việc khi nó cố dừng sớm, cho tới khi bạn nói “workflow done”

Mọi hook event được gửi qua ABI chuẩn `oma hook run`: vendor gọi `oma-hook.sh --vendor <v> --event <nativeEvent>`, lệnh này chuyển tới chuỗi handler trong process và xuất dialect riêng của vendor trên stdout (luôn exit 0, fail-open).

---

## Hỗ trợ cross-vendor

oh-my-agent không chỉ giới hạn ở Claude Code. Vendor có hook dùng chung ABI `oma hook run`, còn vendor mở rộng dùng bridge trong process:

| Vendor | Phân phối hook | StatusLine |
|--------|--------------|------------|
| **Claude Code** | `oma-hook.sh --vendor claude --event UserPromptSubmit` / `PreToolUse` / `Stop` | `bun .agents/hooks/core/hud.ts` (trực tiếp, không thay đổi) |
| **Codex CLI** | `oma-hook.sh --vendor codex --event UserPromptSubmit` / `PreToolUse` / `Stop` | Không có |
| **Qwen Code** | `oma-hook.sh --vendor qwen --event UserPromptSubmit` / `PreToolUse` / `Stop` | Đường dẫn `bun` qua `ui.statusLine` |
| **Cursor** | `oma-hook.sh --vendor cursor --event beforeSubmitPrompt` / `preToolUse` / `stop`; chương trình terminal mới (Grok Build 2): như Grok | Không có |
| **Grok** | `oma-hook.sh --vendor grok --event UserPromptSubmit` / `PreToolUse` / `Stop` | Không có |
| **Kiro** | `oma-hook.sh --vendor kiro --event userPromptSubmit` / `preToolUse` / `stop` | Không có |
| **Kimi Code** | `oma-hook.sh --vendor kimi --event UserPromptSubmit` / `PreToolUse` / `Stop` (TOML `[[hooks]]` chỉ global trong `~/.kimi-code/config.toml`) | Không có |
| **Antigravity** | `.agents/hooks.json` → `oma hook script --vendor antigravity` (`PreInvocation` / `PreToolUse` / `PostToolUse` / `Stop`) | `statusLine` → `~/.gemini/antigravity-cli/settings.json` |
| **CommandCode** | `oma-hook.sh --vendor commandcode --event SessionStart` / `PostToolUse` / `Stop` | bản khởi tạo `statusline` có cấu trúc → `~/.commandcode/settings.json` (mục tích hợp; không có lệnh tự do) |
| **OpenCode** | Bridge trong process (`installOpencodePlugin`) → `oma hook run --raw` | Không có |
| **pi** | Bridge trong process (`installPiExtension`) → `oma hook run --raw` | Không có |

Thư mục `.agents/` vẫn là nguồn sự thật. Việc cài đặt link hoặc project skill, workflow, hook và định nghĩa agent vào vendor bạn chọn; khả năng khác nhau theo vendor. Subagent native cùng vendor và agent cross-vendor spawn bằng CLI đều đọc từ nguồn đó.

---

## Tiếp theo

- **[Cài đặt](./installation.md)**: Ba phương pháp cài đặt, preset, thiết lập CLI và xác minh
- **[Các agent](/docs/core-concepts/agents)**: Tìm hiểu sâu các skill, các vai trò dispatch và chính sách ủy quyền và làm rõ
- **[Skill](/docs/core-concepts/skills)**: Giải thích kiến trúc hai lớp
- **[Các workflow](/docs/core-concepts/workflows)**: Toàn bộ workflow cùng trigger và phase
- **[Hướng dẫn sử dụng](/docs/guide/usage)**: Ví dụ thực tế từ task đơn lẻ tới orchestration đầy đủ
