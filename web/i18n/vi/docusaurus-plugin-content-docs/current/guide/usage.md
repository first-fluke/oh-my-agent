---
title: Hướng dẫn sử dụng
sidebar_label: Sử dụng OMA
description: Hướng dẫn sử dụng OMA, bao quát cách chọn task theo người đọc, ví dụ skill đơn và đa lĩnh vực, workflow, tự động phát hiện, toàn bộ 32 gói skill, thực thi CLI song song, dashboard, mặc định và phục hồi.
---

# Cách sử dụng oh-my-agent

## Bắt đầu nhanh

1. Mở project trong IDE hoặc CLI hỗ trợ AI đã chọn (Claude Code, Codex CLI, Cursor, Antigravity, OpenCode, Kimi, Kiro, Qwen hoặc host được hỗ trợ khác)
2. Host đã chọn có thể tải [skill](../getting-started/glossary.md#skill) từ `.agents/skills/`; hook đã bật thêm gợi ý skill từ từ khóa ngôn ngữ tự nhiên, và chỉ khởi động [workflow](../getting-started/glossary.md#workflow) từ lệnh slash hoặc, với năm chế độ liên tục, từ tên của chế độ đó
3. Mô tả điều bạn muốn bằng ngôn ngữ tự nhiên. Host hoặc workflow đã chọn định tuyến task tới skill phù hợp
4. Với công việc đa agent, dùng `/work` hoặc `/orchestrate`

Task đơn lĩnh vực không cần cú pháp đặc biệt. Dùng [hướng dẫn chọn skill và workflow](/docs/core-concepts/workflows#choosing-a-skill-or-workflow) để chọn giữa skill đơn, `/oma-mode`, `/work`, `/ultrawork`, `/ralph` và `/orchestrate`. Xem [Quick Start](../getting-started/quick-start.md) để setup và [Important Defaults](../getting-started/important-defaults.md) trước khi đổi provider.

## Chọn hướng dẫn

| Task của bạn | Bắt đầu với | Hướng dẫn |
|-----------|------------|-------|
| Một thay đổi trong một domain | Prompt thông thường (định tuyến skill) | [Skill đơn](./single-skill.md) |
| Tính năng trải qua API, UI, mobile hoặc database | `/work` (từng bước) hoặc `/orchestrate` (tự động) | [Dự án nhiều agent](./multi-agent-project.md) |
| Bug có thông báo lỗi | `/debug` kèm lỗi và các bước tái hiện | [Sửa lỗi](./bug-fixing.md) |
| Theo dõi agent khi đang chạy | `oma dashboard terminal` | [Giám sát dashboard](./dashboard-monitoring.md) |
| Kiểm tra hoặc resume kết quả agent | `oma agent resume SESSION_ID --dry-run` | [Agent result và resume](./agent-results-and-resume.md) |
| Tìm hoặc di trú tài liệu OMA | `oma docs migrate --dry-run` | [Bố cục artifact](./artifact-layout.md) |
| Có gì đó thất bại | `oma doctor --json` | [Khắc phục sự cố](./troubleshooting.md) |

---

## Ví dụ 1: task đơn giản

**Bạn nhập:**
```text
Create a login form component with email and password fields, client-side validation, and accessible labels using Tailwind CSS
```

**Điều xảy ra:**

1. Host định tuyến yêu cầu tới `oma-frontend` (từ khóa như “form”, “component” và “Tailwind CSS” là tín hiệu định tuyến)
2. Tầng 1 (SKILL.md) đã tải với danh tính agent, quy tắc cốt lõi và danh sách thư viện
3. Tài nguyên tầng 2 tải theo nhu cầu:
   - `execution-protocol.md`: workflow 4 bước (Analyze, Plan, Implement, Verify)
   - `snippets.md`: mẫu form và xác thực Zod, cùng mẫu component hiện có khi skill cung cấp
<!-- oma-docs:ignore-start -->
4. Agent triển khai:
   - Component React với TypeScript trong `src/features/auth/components/login-form.tsx`
   - Schema xác thực Zod trong `src/features/auth/utils/login-validation.ts`
   - Test Vitest trong `src/features/auth/utils/__tests__/login-validation.test.ts`
   - Loading skeleton trong `src/features/auth/components/skeleton/login-form-skeleton.tsx`
<!-- oma-docs:ignore-end -->
5. Agent chạy checklist: accessibility (ARIA label, HTML ngữ nghĩa, điều hướng bàn phím), viewport mobile, hiệu suất (không CLS), Error Boundary

**Kết quả mong đợi:** Component React có phạm vi rõ với TypeScript, xác thực, test và evidence accessibility khi project hỗ trợ các kiểm tra đó. Prompt và workflow đã chọn quyết định file và kiểm tra thực sự chạy.

---

## Ví dụ 2: dự án đa lĩnh vực

**Bạn nhập:**
```text
Build a TODO app with user authentication, task CRUD, and a mobile companion app
```

**Điều xảy ra:**

1. Yêu cầu này bao phủ frontend, backend và mobile. Host agent có thể dựa trên phạm vi đó để đề xuất cách điều phối.
2. Hook phát hiện từ khóa không khởi động workflow từ câu này: nó chỉ kích hoạt `orchestrate`, `ultrawork`, `work` hoặc `ralph`, và chỉ khi prompt nêu tên chế độ đó. Hook không phân loại yêu cầu thành đa lĩnh vực. Dùng lệnh tường minh để chọn workflow bạn muốn.

**Dùng `/work` (từng bước với quyền kiểm soát của người dùng):**

```text
/work Build a TODO app with user authentication, task CRUD, and a mobile app
```

3. **Bước 1, Agent PM lập kế hoạch:**
   - Xác định domain: backend (auth API, task CRUD), frontend (login, task list UI), mobile (ứng dụng Flutter)
   - Định nghĩa API contract: `POST /auth/register`, `POST /auth/login`, `POST /auth/refresh`, `GET /tasks`, `POST /tasks`, `PUT /tasks/:id`, `DELETE /tasks/:id`
   - Tạo phân rã task theo tầng ưu tiên (tầng thấp chạy trước):
     - Tầng 1: Backend auth API, Backend task CRUD API
     - Tầng 2: Frontend login/register, Frontend task list, Mobile auth screens, Mobile task list
     - Tầng 3: QA review
   - Lưu vào `.agents/results/plan-{sessionId}.json`

4. **Bước 2, Review kế hoạch:** Agent trình bày kế hoạch và tiếp tục trong phạm vi quyền hiện có, chỉ hỏi khi thiếu quyết định quan trọng hoặc cần quyền mới.

5. **Bước 3, Spawn agent theo tầng ưu tiên:**
   ```bash
   # Tier 1 (parallel). Task IDs come from .agents/results/plan-session-todo-01.json
   oma agent spawn backend "JWT auth API + task CRUD endpoints" session-todo-01 --task-id api-auth -w ./apps/api &
   oma agent spawn db "User and task schema design" session-todo-01 --task-id db-schema &
   wait

   # Tier 2 (parallel, after tier 1 completes)
   oma agent spawn frontend "Login, register, task list UI" session-todo-01 --task-id web-ui -w ./apps/web &
   oma agent spawn mobile "Auth and task screens" session-todo-01 --task-id mobile-ui -w ./apps/mobile &
   wait
   ```

   `--task-id` phải khớp với một task `id` trong plan của session; nếu không truyền, task ID mặc định là agent ID, và session có plan sẽ từ chối ID không có trong plan (`Unknown plan task`). Session ad-hoc không có plan có thể bỏ qua flag này.

6. **Bước 4, Agent QA review:**
   - Bảo mật: tuân thủ OWASP Top 10 (xác thực JWT, CSRF, kiểm tra SQL injection)
   - Hiệu suất: kiểm tra truy vấn N+1, xác minh pagination
   - Accessibility: WCAG 2.2 AA trên mọi component frontend
   - Liên domain: API contract giữa frontend, mobile và backend nhất quán

7. **Bước 5, Lặp:** Nếu QA tìm thấy vấn đề CRITICAL, spawn lại agent chịu trách nhiệm với báo cáo QA.

---

## Ví dụ 3: sửa lỗi

**Bạn nhập:**
```text
There's a bug. Clicking the save button shows "Cannot read property 'map' of undefined" in the task list
```

**Điều xảy ra:**

Với Serena, gọi `initial_instructions` để lấy ID phiên rồi truyền ID đó vào `serena_repl`.

1. `oma-debug` tự động kích hoạt (từ khóa: “bug”, “error”, “Cannot read property”)
2. **Bước 1, Thu thập:** Ghi nhận thông báo lỗi và ngữ cảnh
<!-- oma-docs:ignore-start -->
3. **Bước 2, Tái hiện:** Trong Serena REPL, `s.fs.search_for_pattern` tìm lời gọi `.map()` trong `src/features/tasks/components/task-list.tsx`
<!-- oma-docs:ignore-end -->
4. **Bước 3, Chẩn đoán:** `s.lsp.find_referencing_symbols` lần theo luồng dữ liệu:
   - Hook `useQuery` lấy task từ API
   - Component render trước khi dữ liệu đến
   - `tasks` là `undefined` trong trạng thái loading
   - Nguyên nhân gốc: thiếu kiểm tra trạng thái loading trước khi gọi `.map()`
5. **Bước 4, Đề xuất sửa:** Trình bày thay đổi tối thiểu bằng cách thêm kiểm tra loading và null guard
6. **Bước 5, Triển khai:**
   - Thêm loading skeleton trong khi fetch dữ liệu
   - Thêm null check: `tasks?.map()` hoặc return sớm khi loading
   - Viết regression test xác minh component render đúng khi `tasks` là undefined
7. **Bước 6, Quét mẫu tương tự:** `s.fs.search_for_pattern` tìm các lời gọi `.map()` khác trên mảng có thể là undefined
   - Tìm thấy 3 pattern tương tự trong `user-list.tsx`, `comment-list.tsx`, `notification-list.tsx`
   - Chủ động áp dụng cùng mẫu sửa
8. **Bước 7, Ghi tài liệu:** Ghi bug report vào `.agents/results/bugs/` với nguyên nhân gốc, bản sửa và cách phòng ngừa

---

## Ví dụ 4: design system

**Bạn nhập:**
```text
/design Define a dark, premium visual system for my B2B SaaS analytics product. English and Korean, WCAG AA.
```

**Điều xảy ra:**

1. **Tải skill:** Workflow đọc skill `oma-design` và execution protocol của nó. Skill chịu trách nhiệm chọn supplier và giữ project design contract.
2. **Xác định phạm vi và ngữ cảnh:** Yêu cầu được phân loại là tài liệu design system. Workflow đọc `DESIGN.md` hiện có, `.design-context.md` nếu có, tài liệu thương hiệu, các ngôn ngữ được hỗ trợ và UI bị ảnh hưởng, đồng thời tìm thư viện UI, file theme và token sẵn có. Với sản phẩm đã có sẵn, bước này xác định Preserve hay Overhaul trước. Workflow chỉ hỏi về lựa chọn làm thay đổi đáng kể kết quả mà yêu cầu và codebase chưa trả lời; prompt này đã nêu rõ ngôn ngữ, đối tượng người dùng và mục tiêu accessibility nên không cần bảng hỏi.
3. **Chọn hướng dẫn và thu thập tham chiếu:** Một external design skill được chọn cho thao tác này: Interface Design cho dashboard hoặc UI sản phẩm SaaS, Taste cho chỉ đạo mỹ thuật web mới khác, Impeccable cho phê bình hoặc trau chuốt UI sẵn có. Vendor seed được yêu cầu, thao tác Stitch, hướng dẫn asset hoặc quy tắc data-grid chỉ được tải khi tác vụ cần.
4. **Quyết định hướng đi:** Hướng dẫn đã chọn được áp dụng vào bằng chứng của dự án. Các phương án thay thế chỉ được trình bày khi còn lựa chọn chưa chốt làm thay đổi đáng kể kết quả; hướng đi bạn đã chọn sẵn sẽ được dùng lại. Mọi hướng đi phải nằm trong phạm vi thương hiệu, hỗ trợ font CJK cho tiếng Hàn, tương thích implementation stack hiện có, đáp ứng responsive từ viewport nhỏ nhất được hỗ trợ và đạt chuẩn WCAG AA.
5. **Tạo artifact:** `DESIGN.md` được tạo mới hoặc cập nhật với đầy đủ chín phần, gồm cả Phần 9 (Agent Prompt Guide). Các token ánh xạ vai trò ngữ nghĩa lên hệ thống token và định dạng theme sẵn có của dự án; không đưa vào cấu hình song song. Không viết mã triển khai.
6. **Xác minh và bàn giao:** Các mục checklist áp dụng được kiểm tra và nêu rõ những gì đã xem xét. Các kiểm tra cần bản triển khai đã render được chỉ định nhưng giữ trạng thái chưa chạy. Báo cáo liệt kê artifact đã giao, route đã chọn, kết quả xác minh và các giới hạn còn lại, rồi bàn giao phần triển khai cho `oma-frontend` (web) hoặc `oma-mobile` (native).

---

## Ví dụ 5: thực thi song song CLI

```bash
# Single agent for a simple task
oma agent spawn frontend "Add dark mode toggle to the header" session-ui-01

# Three agents in parallel for a full-stack feature
oma agent spawn backend "Implement notification API with WebSocket support" session-notif-01 -w ./apps/api &
oma agent spawn frontend "Build notification center with real-time updates" session-notif-01 -w ./apps/web &
oma agent spawn mobile "Add push notification screens and in-app notification list" session-notif-01 -w ./apps/mobile &
wait

# After editing .agents/agents/ or workflows, regenerate vendor-native files
oma link claude codex antigravity

# Monitor while agents work (separate terminal)
oma dashboard terminal        # Terminal UI with live table
oma dashboard web             # Web UI; prints http://127.0.0.1:9847/

# After implementation, run QA
oma agent spawn qa "Review notification feature across all platforms" session-notif-01

# Check session statistics after completion
oma stats get
```

Nếu runtime hiện tại khớp vendor đích trong `.agents/oma-config.yaml`, workflow nên ưu tiên subagent native:

- Claude Code → `.claude/agents/*.md`
- Codex CLI → `.codex/agents/*.toml`
- Qwen Code → `.qwen/agents/*.md`, được chọn thông qua `subagent_type` của Agent tool
- Antigravity CLI/IDE → `oma agent spawn` qua `agy`

Task khác vendor và `model_preset: free` dùng `oma agent spawn`. Native dispatch vẫn cần [lifecycle của result](./agent-results-and-resume.md) để ghi lại bằng chứng xác minh.

---

## Ví dụ 6: ultrawork để đạt chất lượng tối đa

**Bạn nhập:**
```text
/ultrawork Build a payment processing module with Stripe integration
```

**Điều xảy ra (5 giai đoạn, 17 bước, 12 bước review cô lập):**

**Giai đoạn 1, PLAN (Bước 1-4, Agent PM inline):**
- Bước 1: Tạo kế hoạch với phân rã task, API contract, phụ thuộc
- Bước 2: Review kế hoạch (kiểm tra đầy đủ; mọi yêu cầu đã được ánh xạ chưa?)
- Bước 3: Meta review (tự xác minh review có đủ không)
- Bước 4: Review over-engineering (tập trung MVP, không phức tạp không cần thiết)
- PLAN_GATE: Kế hoạch được ghi lại, giả định liệt kê, phạm vi được cho phép

**Giai đoạn 2, IMPL (Bước 5, Dev Agent được spawn):**
- Agent backend triển khai tích hợp Stripe (webhook, idempotency, xử lý lỗi)
- Agent frontend xây checkout flow và UI trạng thái thanh toán
- Bước 5.2: Chỉ ghi baseline khi cần một phép so sánh đo lường đã được xác định
- IMPL_GATE: Kiểm tra không sinh file đầu ra và test áp dụng đều pass, chỉ sửa file trong kế hoạch; chỉ chạy kiểm tra build khi được yêu cầu rõ

**Giai đoạn 3, VERIFY (Bước 6-8, Agent QA được spawn):**
- Bước 6: Review đồng bộ (triển khai có khớp kế hoạch không?)
- Bước 7: Review bảo mật/lỗi (OWASP, npm audit, best practice bảo mật Stripe)
- Bước 8: Review cải thiện/hồi quy (không đưa regression vào)
- VERIFY_GATE: Không CRITICAL, không HIGH, đạt các mục tiêu đo lường áp dụng của project

**Giai đoạn 4, REFINE (Bước 9-13, Agent Refactor được spawn):**
- Bước 9: Tách file (> 500 dòng) và function (> 50 dòng)
- Bước 10: Review tích hợp/tái sử dụng (loại logic trùng)
- Bước 11: Review side effect (truy vết cascade impact bằng `s.lsp.find_referencing_symbols`)
- Bước 12: Review toàn bộ thay đổi (nhất quán tên, đồng bộ style)
- Bước 13: Dọn dead code
- REFINE_GATE: Không còn hồi quy đo được chưa giải quyết, code sạch

**Giai đoạn 5, SHIP (Bước 14-17, Agent QA được spawn):**
- Bước 14: Review chất lượng mã (lint, type, coverage)
- Bước 15: Xác minh UX Flow (hành trình thanh toán end-to-end)
- Bước 16: Review vấn đề liên quan (kiểm tra cascade impact cuối)
- Bước 17: Sẵn sàng triển khai (quản lý secret, script migration, kế hoạch rollback)
- SHIP_GATE: Tất cả kiểm tra pass; kế thừa quyền hiện có. Xuất bản hoặc triển khai cần quyền cho hành động đó.

---

## Tất cả lệnh workflow

| Lệnh | Loại | Chức năng | Khi dùng |
|---------|------|-------------|-------------|
| `/oma-mode` | Liên tục | Nhận một mục tiêu, chọn route, chạy nó và tiếp tục đến khi điều kiện hoàn thành được thỏa hoặc chạm một giới hạn | Khi bạn muốn giao một mục tiêu thay vì tự chọn workflow |
| `/orchestrate` | Liên tục | Tải hoặc tạo plan, sau đó giao thực thi song song kèm giám sát và xác minh | Task độc lập phù hợp điều phối song song tự động |
| `/work` | Liên tục | PM lập plan, triển khai song song và một lượt QA trên toàn bộ kết quả, trong phạm vi được cho phép | Tính năng trải trên nhiều lĩnh vực khi bạn muốn luồng do PM dẫn dắt |
| `/ultrawork` | Liên tục | Workflow chất lượng 5 giai đoạn, 17 bước, 12 checkpoint review cô lập | Giao hàng chất lượng tối đa, mã production-critical |
| `/plan` | Không liên tục | Phân tách task do PM dẫn dắt, API contract và artifact plan trong `docs/plans/work/` (`NNN-name.md` tuần tự, trường Status theo lifecycle) | Trước công việc đa agent phức tạp; tính năng phức tạp cần theo dõi và log quyết định |
| `/brainstorm` | Không liên tục | Khám phá hướng tiếp cận với 2-3 đề xuất và một bản nháp trong `docs/decisions/` | Trước khi cam kết hướng triển khai |
| `/deepinit` | Không liên tục | Khởi tạo project đầy đủ (AGENTS.md, ARCHITECTURE.md, docs/) | Thiết lập oh-my-agent trong codebase hiện có |
| `/review` | Không liên tục | Pipeline QA: bảo mật OWASP, hiệu suất, accessibility, chất lượng code. Phạm vi lấy từ yêu cầu và mặc định là các thay đổi hiện tại | Trước khi merge code hoặc review trước triển khai |
| `/security` | Không liên tục | Quét mã nguồn ứng dụng, agent skill hoặc thành phần MCP, xác thực phát hiện và cấu hình security gate qua `oma-security`. Penetration test cho bản triển khai web thử nghiệm có phạm vi chỉ chạy trên nền tảng runtime đã qua rà soát do người dùng cung cấp | Trước release, hoặc khi thay đổi cần security scan hoặc gate |
| `/debug` | Không liên tục | Debug có cấu trúc: tái hiện, chẩn đoán, sửa, regression test, quét | Điều tra bug và error |
| `/design` | Không liên tục | Xác định phạm vi tác vụ thiết kế, chọn hướng dẫn thiết kế phù hợp và bàn giao kết quả kiểm tra, `DESIGN.md`, định hướng redesign hoặc design token qua `oma-design` | Định nghĩa hoặc review hệ thống thị giác, UI redesign, design audit |
| `/scm` | Không liên tục | Workflow SCM cho Git (branch/merge/conflict/worktree/baseline) và tạo Conventional Commit với tự động phát hiện type/scope, tách feature | Sau thay đổi code hoặc task quản lý cấu hình repository |
| `/stack-set` | Không liên tục | Tự phát hiện tech stack và tạo tham chiếu backend, frontend hoặc mobile (Swift/Kotlin/Flutter/RN) | Thiết lập quy ước code theo ngôn ngữ |
| `/architecture` | Không liên tục | Chẩn đoán kiến trúc, so sánh và ghi quyết định | Review ranh giới hoặc chọn kiến trúc |
| `/convert` | Không liên tục | Định tuyến chuyển đổi tài liệu tới skill phù hợp | Chuyển đổi file HWP/HWPX hoặc PDF |
| `/docs` | Không liên tục | Xác minh tài liệu và đề xuất sync theo diff | Kiểm tra docs theo codebase hiện tại |
| `/explain` | Không liên tục | Tạo explainer HTML offline cho thay đổi code hoặc chủ đề, xác minh bằng `oma explain validate` và mở bằng `oma explain render --open` | Giải thích diff, PR, branch, commit range hoặc một chủ đề |
| `/recap` | Không liên tục | Tóm tắt công việc qua lịch sử các tool AI được hỗ trợ | Retrospective theo ngày hoặc kỳ |
| `/schedule` | Không liên tục | Đăng ký job agent lặp lại | Recap, scan hoặc housekeeping ban đêm |
| `/video` | Không liên tục | Soạn video có thể tái lập từ script, narration và visual | Shorts, explainer và demo |
| `/ralph` | Liên tục | Alias đã ngừng khuyến nghị của `/oma-mode` | `/oma-mode` |

---

## Ví dụ tự động phát hiện

Hook từ khóa chỉ khởi động năm chế độ persistent, và chỉ khi prompt gọi đúng tên chế độ. Các workflow khác khởi động từ lệnh slash của chúng.

| Bạn nhập | Workflow phát hiện | Ngôn ngữ |
|----------|-------------------|----------|
| "Orchestrate this deployment." | `/orchestrate` | Tiếng Anh |
| "orquestar este trabajo" | `/orchestrate` | Tiếng Tây Ban Nha |
| "ultrawork this refactor" | `/ultrawork` | Tiếng Anh |
| "ulw로 고쳐줘" | `/ultrawork` | Tiếng Hàn |
| "Switch to work mode for this refactor." | `/work` | Tiếng Anh |
| "work workflow로 진행해줘" | `/work` | Tiếng Hàn |
| "ralph this task" | `/ralph` | Tiếng Anh |
| "랄프로 끝까지 해줘" | `/ralph` | Tiếng Hàn |

Các câu như "plan the authentication feature", "fix the login bug", "do everything in parallel" và "don't stop until it's done" không khởi động workflow.

**Câu hỏi thông tin được lọc:**

| Bạn nhập | Kết quả |
|----------|---------|
| "what is orchestrate?" | Không kích hoạt workflow (pattern thông tin: "what is") |
| "explain how /plan works" | Không kích hoạt workflow (pattern thông tin: "explain") |
| "어떻게 사용해?" | Không kích hoạt workflow (pattern thông tin: "어떻게") |
| "レビューとは何ですか" | Không kích hoạt workflow (pattern thông tin: "とは") |

---

## 32 skill: tham chiếu nhanh

Preset `all` của installer bám theo registry đang chạy. Bảng nhóm mọi skill hiện tại theo cách dùng chính; skill vẫn có thể phối hợp với skill khác ở ranh giới.

| Skill | Phù hợp nhất cho | Đầu ra chính |
|-------|------------------|-------------|
| **oma-academic-writing** | Soạn/sửa học thuật và review anti-AI | Prose hướng xuất bản và sửa claim/evidence |
| **oma-architecture** | Ranh giới hệ thống, đánh đổi, ADR | Báo cáo trong `.agents/results/architecture/`; decision record trong `docs/decisions/` |
| **oma-backend** | API, auth, logic server, migration | Thay đổi Router/Service/Repository và xác minh |
| **oma-brainstorm** | Ý tưởng mơ hồ và so sánh hướng tiếp cận | Bản nháp quyết định trong `docs/decisions/` |
| **oma-db** | Thiết kế schema, ERD, tuning query, capacity | Tài liệu schema, migration và kế hoạch phục hồi |
| **oma-debug** | Tái hiện bug và phân tích nguyên nhân gốc | Sửa tối thiểu, evidence hồi quy và quét pattern |
| **oma-security** | Quét bảo mật mã nguồn, agent skill và MCP; penetration test chỉ trên nền tảng runtime đã qua rà soát do người dùng cung cấp | Phát hiện đã xác thực và cấu hình scan gate |
| **oma-design** | Hệ thống thị giác, `DESIGN.md`, định hướng redesign, review thiết kế UI | Quyết định thiết kế hoặc kết quả kiểm tra, `DESIGN.md` khi hệ thống thay đổi và bàn giao triển khai |
| **oma-dev-workflow** | CI/CD, monorepo, migration, release automation | Cấu hình workflow và kiểm tra release |
| **oma-docs** | Ref hỏng và drift tài liệu | Báo cáo verify hoặc ứng viên sync theo diff |
| **oma-explanation** | Walkthrough diff, PR, branch hoặc commit; giải thích chủ đề | HTML explainer offline (Background, Intuition, Code và Quiz cho một thay đổi) |
| **oma-frontend** | Component UI, form, page, style Angular hoặc React | Thay đổi frontend và kiểm tra liên quan |
| **oma-hwp** | Chuyển đổi HWP/HWPX/HWPML | Markdown có heading, bảng, hình và link |
| **oma-image** | Tạo hình ảnh và visual | Image run tái lập với manifest |
| **oma-market** | Nghiên cứu pain point, trend, competitor, discovery | Brief nghiên cứu tuân thủ LAW với framework |
| **oma-mobile** | Flutter, React Native, Swift iOS và Kotlin Android | Màn hình mobile, state, tích hợp platform và test |
| **oma-observability** | Trace, metric, log, profile, SLO, điều tra sự cố | Khuyến nghị hoặc hướng dẫn observability theo tầng |
| **oma-orchestration** | Thực thi agent song song tự động | Plan điều phối, cập nhật memory và thu thập kết quả |
| **oma-pdf** | Chuyển đổi PDF và trích xuất có OCR | Markdown giữ thứ tự đọc, bảng, list và hình |
| **oma-pm** | Yêu cầu, phân tách task, API contract | `.agents/results/plan-{sessionId}.json` và task board |
| **oma-qa** | Review bảo mật, hiệu suất, accessibility, chất lượng | Báo cáo phát hiện với severity và evidence khắc phục |
| **oma-recap** | Retrospective công việc đa tool | Recap ngày/kỳ trong `.agents/results/recap/` |
| **oma-refactor** | Tái cấu trúc bảo toàn hành vi | Thay đổi refactor với characterization và evidence chất lượng |
| **oma-scholar** | Tìm kiếm học thuật và sidecar bài báo | Thao tác `.knows.yaml` đã xác thực |
| **oma-scm** | Branch Git, worktree, baseline, vệ sinh commit | Kế hoạch SCM hoặc output Conventional Commit |
| **oma-search** | Tài liệu bên ngoài, nguồn web, mã từ xa và đọc URL đã biết | Nguồn có trích dẫn kèm route, provider, bằng chứng và giới hạn |
| **oma-skill-creation** | Tạo và audit skill OMA | File skill SSL-lite và kết quả `oma skill audit` |
| **oma-slide** | Deck HTML và export | HTML bundle đã xác thực, PDF, PNG hoặc PPTX |
| **oma-tf-infra** | Hạ tầng Terraform, IAM, policy-as-code | Module Terraform, plan và control |
| **oma-translation** | Bản địa hóa UI, docs, marketing | Nội dung dịch giữ ngữ cảnh |
| **oma-video** | Shorts, explainer và demo | Video run tái lập với asset và manifest |
| **oma-voice** | TTS, STT và voiceover local | Artifact audio hoặc transcript kèm manifest |

---

## Thiết lập dashboard

```bash
oma dashboard terminal   # live table in this terminal; Ctrl+C to exit
oma dashboard web        # prints http://127.0.0.1:9847/; open it in a browser
```

Cả hai lệnh theo dõi `.agents/state/memories/` để lấy tiến độ và `.agents/results/` để lấy báo cáo `result-*.md` dưới thư mục hiện tại. Truyền `--project-root <path>` để theo dõi project khác. Đặt `MEMORIES_DIR` giữ dashboard ở đúng thư mục tùy chỉnh đó. Bảng agent có bốn cột:

| Cột | Nguồn |
|--------|--------|
| Agent | `task-board.md`, hoặc tên agent được phát hiện trong file memory |
| Status | Ký hiệu terminal: ● running (xanh lá), ✓ completed (cyan), ✗ failed (đỏ), ○ blocked (vàng), ◌ pending (mờ) |
| Turn | `turn: N` trong file `progress-<agent>*.md` của agent |
| Task | Nội dung task từ task board hoặc file của agent |

Bên dưới bảng, cả hai dashboard liệt kê hoạt động mới nhất từ năm file memory được sửa gần nhất. Bố cục, nguồn dữ liệu và các bước phục hồi có trong [Giám sát dashboard](./dashboard-monitoring.md).

---

## Giải thích khái niệm chính

### Progressive disclosure

Skill tải theo hai tầng để tiết kiệm token. Tầng 1 (`SKILL.md`) đi vào ngữ cảnh khi host định tuyến skill; injector truyền đường dẫn chứ không truyền nội dung. Tầng 2 (`resources/`) chỉ được đọc khi task cần; độ khó đặt ra một ngân sách mềm, không phải danh sách file. Mức tiết kiệm phụ thuộc vào skill và task, vì vậy hãy đo thay vì giả định một con số: [toán tiết kiệm token](../core-concepts/skills.md#token-savings-math) có script và giải thích các ước tính của nó bao gồm những gì.

### Tối ưu token

Ngoài progressive disclosure, oh-my-agent tối ưu token bằng:
- Dùng `s.lsp.find_symbol(..., include_body=True)` để đọc phần mã liên quan đến tác vụ.
- **Tải resource lazy:** chỉ tải playbook lỗi khi có lỗi, checklist khi xác minh
- **Nhánh theo độ khó:** task Simple bỏ qua phân tích và dùng checklist tối thiểu
- **Theo dõi tiến độ:** agent ghi file đã đọc để tránh đọc lại

### Spawn qua CLI

Khi chạy `oma agent spawn`, CLI:
1. Resolve vendor của role từ option tường minh, override agent, model preset và fallback đã cấu hình
2. Inject execution protocol theo vendor từ `.agents/skills/_shared/runtime/execution-protocols/{vendor}.md`
3. Soạn prompt agent bằng quy tắc cốt lõi SKILL.md, execution protocol và resource liên quan task
4. Spawn agent như process CLI độc lập
5. Run ghi receipt có cấu trúc tại `.agents/state/agent-runs/` và inject đường dẫn claim
6. Agent ghi structured claim; Markdown progress/result dễ đọc chỉ là bổ sung

### Project memory store

Agent phối hợp qua file bền vững tại `.agents/state/memories/` (project cũ fallback về đường dẫn legacy `.serena/memories/`). Thư mục này lưu tóm tắt session, task board, tiến độ, bài học và bản ghi thử nghiệm. Báo cáo `result-{agentId}-{taskId}-{runId}-{sessionId}.md` dễ đọc được lưu trong `.agents/results/`. Receipt và claim cấu trúc tại `.agents/state/agent-runs/` vẫn là nguồn có thẩm quyền cho CLI spawn, còn kế hoạch thực thi đóng băng nằm trong `.agents/state/agent-plans/`. Agent đọc/ghi các file này bằng tool file native; mapping tool vẫn cấu hình được trong `.agents/mcp.json → memoryConfig.tools`.

### Tài liệu và báo cáo

Dùng `docs/decisions/` cho đề xuất hướng tiếp cận và ADR, kèm trường `Status` như `draft`, `accepted` hoặc `superseded`. Thiết kế UI thuộc về `DESIGN.md`. Work plan nằm trong `docs/plans/work/`, còn API contract đã chốt nằm trong `docs/plans/contracts/`.

Báo cáo thực thi và bản nháp contract thuộc về `.agents/results/`. Khi một tài liệu trở thành tham chiếu được duy trì của dự án, hãy chuyển nó sang thư mục `docs/` phù hợp và để lại liên kết tại vị trí cũ. Xem [Bố cục artifact](./artifact-layout.md) để biết bố cục đầy đủ và các lệnh di trú.

### Workspace

<!-- oma-docs:ignore-start -->
Flag `-w` của `agent spawn` cô lập agent trong thư mục cụ thể. Điều này rất quan trọng với thực thi song song. Nếu không cô lập workspace, hai agent có thể sửa cùng file cùng lúc và tạo xung đột. Bố cục chuẩn: `./apps/api` (backend), `./apps/web` (frontend), `./apps/mobile` (mobile).
<!-- oma-docs:ignore-end -->

---

## Mẹo

1. **Viết prompt cụ thể.** "Build a TODO app with JWT auth, React frontend, Express backend, PostgreSQL" cho kết quả tốt hơn "make an app."

2. **Dùng workspace cho agent song song.** Luôn truyền `-w ./path` để ngăn xung đột file giữa các agent chạy đồng thời.

3. **Khóa API contract trước khi spawn agent triển khai.** Chạy `/plan` trước để frontend và backend thống nhất hình dạng endpoint.

4. **Giám sát tích cực.** Mở dashboard terminal để phát hiện agent thất bại sớm thay vì chờ mọi agent hoàn tất.

5. **Lặp bằng spawn lại.** Nếu output agent chưa đúng, spawn lại với task gốc và ngữ cảnh sửa. Không bắt đầu lại từ đầu.

6. **Chọn điều phối theo task.** Bắt đầu bằng skill đơn cho một domain; dùng [hướng dẫn chọn](/docs/core-concepts/workflows#choosing-a-skill-or-workflow) khi task cần phối hợp hoặc workflow chất lượng tường minh.

7. **Dùng `/brainstorm` trước `/plan` cho ý tưởng mơ hồ.** Brainstorm làm rõ ý định và hướng trước khi PM agent phân tách task.

8. **Chạy `/deepinit` trên codebase mới.** Nó tạo AGENTS.md và ARCHITECTURE.md giúp mọi agent hiểu cấu trúc project.

9. **Cấu hình `model_preset`.** Bắt đầu với `auto`, chọn preset cố định như `claude`, `antigravity`, `codex`, `qwen`, `cursor`, `kiro` hoặc `mixed`, hay dùng `free` với gateway local. Thêm override `agents:` để điều chỉnh chi tiết. Xem [Cấu hình model theo từng agent](./per-agent-models.md).

10. **Dùng `/ultrawork` khi bạn muốn toàn bộ quy trình review của nó.** Workflow 5 giai đoạn chạy 12 bước review cô lập; chỉ tải skill không chạy các kiểm tra đó.

---

## Khắc phục sự cố {#troubleshooting}

Các vấn đề thường gặp được liệt kê bên dưới. Với thông báo lỗi, lỗi run result, schedule và hook, xem [Khắc phục sự cố](./troubleshooting.md).

| Vấn đề | Nguyên nhân | Cách xử lý |
|---------|-------|-----|
| IDE không phát hiện skill | Thiếu `.agents/skills/` hoặc không có file `SKILL.md` | Chạy installer (`bunx oh-my-agent@latest`), kiểm tra symlink trong `.claude/skills/`, khởi động lại IDE |
| Không tìm thấy CLI khi spawn | CLI AI đã chọn chưa cài hoặc nằm ngoài `PATH` | Chạy `which <selected-cli>` (ví dụ `claude`, `codex`, `agy`, `qwen` hoặc `kiro-cli`), mở shell mới hoặc cài theo installation guide |
| Agent tạo code xung đột | Không cô lập workspace | Dùng workspace riêng: `-w ./apps/api`, `-w ./apps/web` |
| Dashboard hiện "No agents detected yet" | Agent chưa ghi vào memory, hoặc dashboard đang theo dõi thư mục khác | Đợi file progress đầu tiên; chạy từ project root hoặc truyền `--project-root <path>` |
| `oma dashboard web` thoát với "port 9847 is already in use" | Process khác đang giữ port | `DASHBOARD_PORT=8080 oma dashboard web` |
| Báo cáo QA có hơn 50 vấn đề | Bình thường ở lần review đầu của codebase lớn | Tập trung CRITICAL và HIGH trước. Ghi MEDIUM/LOW cho sprint tương lai. |
| Một chế độ liên tục khởi động khi bạn chỉ nhắc đến tên của nó | Prompt nêu `oma-mode`, `orchestrate`, `ultrawork`, `work mode` hoặc `ralph` ngoài câu hỏi hoặc code block | Nói "workflow done" để tắt nó. Ghi nhận false trigger để cải thiện. |
| Workflow liên tục không dừng | File trạng thái vẫn tồn tại | Nói "workflow done" trong chat hoặc xóa thủ công file trạng thái từ `.agents/state/` |
| Agent bị chặn ở clarification HIGH | Yêu cầu quá mơ hồ | Cung cấp câu trả lời cụ thể agent yêu cầu, rồi chạy lại |
| Tool MCP không hoạt động | Serena chưa cấu hình hoặc chưa chạy | Chạy `oma doctor` để xác minh cấu hình MCP |
| Agent vượt ngân sách thực thi | Task quá phức tạp cho một run | Phân tách task, dùng workflow có ranh giới rõ hoặc retry với acceptance contract hẹp hơn |
| Agent dùng sai CLI | Chưa cấu hình `model_preset` hoặc thiếu override agent | Chạy `oma install` để cấu hình hoặc đặt `model_preset` trong `oma-config.yaml`. Xem [Cấu hình model theo từng agent](./per-agent-models.md). |

---

## Bước tiếp theo

- Một thay đổi trong một domain: [Skill đơn](./single-skill.md)
- Tính năng trải qua nhiều domain: [Dự án nhiều agent](./multi-agent-project.md)
- Bug có thông báo lỗi: [Sửa lỗi](./bug-fixing.md)
- Theo dõi một run: [Giám sát dashboard](./dashboard-monitoring.md)
- Kiểm tra hoặc resume kết quả agent: [Agent result và resume](./agent-results-and-resume.md)
- Tìm hoặc di trú tài liệu OMA: [Bố cục artifact](./artifact-layout.md)
- Có gì đó thất bại: [Khắc phục sự cố](./troubleshooting.md)
- Chi tiết tích hợp project: [Hướng dẫn tích hợp](./integration.md)
- Thuật ngữ dùng trong các hướng dẫn này: [Bảng thuật ngữ](../getting-started/glossary.md)
