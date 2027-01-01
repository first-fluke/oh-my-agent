---
title: Các workflow
description: Tham chiếu đầy đủ cho các workflow oh-my-agent, gồm lệnh slash, chế độ liên tục và không liên tục, từ khóa trigger đa ngôn ngữ, các giai đoạn và bước, file đọc và ghi, cơ chế phát hiện tự động qua triggers.json và keyword-detector.ts, lọc mẫu thông tin và quản lý trạng thái chế độ liên tục.
---

# Các workflow

Workflow là quy trình nhiều bước có cấu trúc, được khởi động bằng lệnh slash; các chế độ liên tục cũng khởi động khi một yêu cầu thông thường gọi tên chúng. Chúng định nghĩa cách agent cộng tác trong task, từ tiện ích một giai đoạn đến cổng chất lượng phức tạp 5 giai đoạn.

Một số workflow là [liên tục](../getting-started/glossary.md#persistent-workflow): chúng duy trì trạng thái và không thể bị ngắt do vô tình. Bảng bên dưới đánh dấu chúng.

## Tổng quan các workflow {#workflows-at-a-glance}

| Workflow | Dùng cho | Liên tục |
|---|---|---|
| [`/oma-mode`](#oma-mode) | Chế độ tự chủ: nêu mục tiêu, nó chọn route, chạy và tiếp tục đến khi đạt mục tiêu | Có |
| [`/work`](#work) | Một lần build đa lĩnh vực trong một lần chạy: tải plan hoặc để PM viết plan, triển khai song song với kiểm tra theo từng task, QA review, vòng sửa lỗi | Có |
| [`/ultrawork`](#ultrawork) | Workflow chất lượng 5 phase với tối đa 10 lượt review cô lập, chỉ những lượt mà thay đổi cần | Có |
| [`/plan`](#plan) | Phân rã task do PM thực hiện, kèm dependency và API contract | Không |
| [`/brainstorm`](#brainstorm) | Ideation ưu tiên thiết kế trước khi lập plan | Không |
| [`/architecture`](#architecture) | Quyết định kiến trúc, review kiến trúc và ADR | Không |
| [`/deepinit`](#deepinit) | Viết AGENTS.md cho codebase hiện có; tài liệu harness khác khi được yêu cầu | Không |
| [`/review`](#review) | QA review: bảo mật, hiệu suất, accessibility, chất lượng mã | Không |
| [`/security`](#security) | Quét bảo mật mã nguồn, skill của agent và thành phần MCP; xác minh phát hiện; cổng CI | Không |
| [`/debug`](#debug) | Chẩn đoán và sửa bug kèm regression test | Không |
| [`/design`](#design) | Các phát hiện về design, DESIGN.md, định hướng redesign hoặc design token | Không |
| [`/scm`](#scm) | Thao tác Git và Conventional Commits | Không |
| [`/convert`](#convert) | Chuyển đổi tài liệu và media giữa các định dạng | Không |
| [`/docs`](#docs) | Phát hiện drift tài liệu và đồng bộ | Không |
| [`/recap`](#recap) | Tóm tắt công việc theo ngày hoặc giai đoạn trên các AI tool | Không |
| [`/stack-set`](#stack-set) | Tham chiếu theo stack cho một skill lĩnh vực | Không |
| [`/video`](#video) | Tạo MP4 qua skill `oma-video` | Không |
| [`/schedule`](#schedule) | Job agent định kỳ theo thời gian | Không |
| [`/unslop`](#unslop) | Rà soát hoặc viết lại nội dung giao diện, landing page hay bản nháp | Không |
| [`/explain`](#explain) | Explainer HTML tương tác cho một thay đổi code hoặc một chủ đề | Không |

Bảng trên ghi dạng mà hầu hết các host dùng. Kimi Code và Pi dùng `/skill:work`, OpenCode dùng `@work`, còn ZCode dùng `$work`. Trong Codex, hãy nêu tên workflow trong tin nhắn: “Chạy workflow work”. Xem từng host ở [Khả năng của vendor](../guide/vendor-capabilities.md).

---

## Chọn skill hoặc workflow {#choosing-a-skill-or-workflow}

Chọn theo nhu cầu điều phối và xác minh của task. Nếu đã chọn workflow, hãy làm theo workflow đó; tiếp tục workflow đang chạy trừ khi bạn chủ động hủy hoặc đổi. Với task mới chưa chọn workflow, dùng hướng dẫn sau:

| Nhu cầu của task | Lựa chọn | Ví dụ |
|---|---|---|
| Một lĩnh vực, không cần phối hợp giữa các agent | [Skill đơn](/docs/guide/single-skill) | Thêm API endpoint và kiểm thử validation |
| Một mục tiêu bạn muốn được thực hiện đến cùng mà không phải chọn workflow | `/oma-mode` | Thêm đăng nhập vào ứng dụng này và tiếp tục đến khi các kiểm tra pass |
| Nhiều lĩnh vực, được lập kế hoạch, triển khai và review trong một lần chạy | `/work` | Điều phối thay đổi API cùng các client web và mobile |
| Yêu cầu rõ ràng về quy trình chất lượng toàn diện | `/ultrawork` | Thực hiện đầy đủ các bước lập kế hoạch, triển khai, xác minh, tinh chỉnh và đánh giá mức độ sẵn sàng phát hành |

`/work` chạy các task độc lập song song. Nó tải một plan dùng được, hoặc để PM tạo plan qua `/plan` khi chưa có, nên bạn không cần chạy `/plan` trước. Nó đóng băng plan đó ở lần dispatch đầu tiên, xác minh từng task riêng, review kết quả với QA và đưa các phát hiện CRITICAL và HIGH vào vòng sửa lỗi; task hết lượt thử được báo cáo là partial hoặc failed. Khi chưa chắc, hãy bắt đầu với `/oma-mode`: nó chọn giữa các route này giúp bạn.

Tiêu chí chấp nhận và test cũng thuộc công việc dùng skill đơn. `/oma-mode` ghi nhận chúng thành tiêu chí hoàn thành và để một judge độc lập kiểm tra lại từng tiêu chí sau mỗi lần lặp. Nó có thể dừng khi còn công việc chưa hoàn thành hoặc bị chặn nếu các giới hạn của nó áp dụng.

Bảng này hướng dẫn lựa chọn, không phải bộ định tuyến workflow tự động. Agent chính có thể đề xuất cách làm phù hợp; việc đề xuất hoặc giải thích workflow không khởi chạy nó. Lệnh slash chọn workflow một cách tường minh. Khi hook phát hiện từ khóa được bật, việc khớp từ khóa hoặc mẫu đã cấu hình cũng có thể kích hoạt workflow, tùy bộ lọc câu hỏi thông tin. Bộ phát hiện không phân loại số lĩnh vực, kiểm tra kế hoạch đã sẵn sàng hay dùng bảng này làm thuật toán ưu tiên.

Việc đánh giá kế hoạch kế thừa quyền đã được cấp cho task. Agent chỉ hỏi khi thiếu quyết định quan trọng hoặc cần thực hiện hành động ngoài phạm vi đó. Đánh giá mức độ sẵn sàng phát hành không tự cấp quyền xuất bản hoặc triển khai.

---

## Các workflow liên tục {#persistent-workflows}

Workflow liên tục tiếp tục chạy cho đến khi tất cả task hoàn thành. Chúng duy trì trạng thái trong `.agents/state/`, và Stop hook đưa agent quay lại làm việc khi nó cố dừng sớm.

Chế độ liên tục chỉ bắt đầu khi có **lời gọi tường minh**: slash command của workflow (`/ultrawork`, hoặc dạng có namespace như `/oma:ultrawork`), hoặc một câu gọi workflow bằng chính tên của nó: "oma-mode", "ultrawork"/"ulw", "work mode"/"work workflow" (cả "work 모드", "oma 모드", "울트라워크"). Một câu chỉ nhắc đến tên ("Add a work mode toggle", "Delete the oma-mode state file") không khởi động gì, và mọi câu khác cũng vậy.

### /oma-mode

**Mô tả:** Chế độ tự chủ. Bạn nêu mục tiêu; nó chọn route, chạy mà không hỏi nên dùng workflow nào, và tiếp tục cho đến khi một judge độc lập đánh pass mọi tiêu chí hoàn thành hoặc chạm một giới hạn.

**Liên tục:** Có. File trạng thái: `.agents/state/oma-mode-state-{sessionId}.json`.

**Từ khóa trigger:**
| Ngôn ngữ | Từ khóa |
|----------|----------|
| Tường minh (liên tục) | "oma-mode", "oma mode", "oma 모드" |

**Các bước:**
1. **Bước 1, Đọc mục tiêu:** Xác định kết quả mong muốn, mọi lựa chọn hoặc giới hạn tường minh, và điều kiện hoàn thành được viết dưới dạng các tiêu chí hoàn thành mà mỗi tiêu chí đều kèm một kiểm tra judge có thể thực thi (kiểm tra bạn nêu tên, nếu không thì các kiểm tra suy ra từ hành vi bạn mô tả). Các tiêu chí được cố định trước khi route đầu tiên chạy.
2. **Bước 2, Chọn route:** Hàng khớp đầu tiên thắng: workflow hoặc skill được nêu tên; câu trả lời chỉ đọc cho một câu hỏi; `/debug` cho hành vi sai; `/review` cho một lượt review; `/plan` khi chỉ cần plan; workflow khác sở hữu kết quả đó; `/ultrawork` chỉ khi được yêu cầu rõ; **Open-ended** (`open-ended-protocol.md`) cho một thay đổi lớn, có độ bất định cao hoặc xuyên suốt nhiều phần mà các ẩn số khiến kế hoạch định trước không đáng tin cậy (kiểm chứng ẩn số rủi ro nhất trước, dựng khung kiểm tra trước, tách thành các đơn vị nhỏ có thể gộp độc lập); `/work` cho một thay đổi mà yêu cầu muốn có nhóm hoặc chạy song song, hoặc một agent không thể hoàn tất: quá lớn đối với context của nó, hoặc cần các chủ sở hữu riêng làm việc song song; một chủ sở hữu duy nhất cho mọi thay đổi khác: subagent chuyên trách có vai trò mang đủ các skill phụ trách, nếu không thì `engineer`, còn phiên này dành cho thay đổi mà yêu cầu đã nêu trọn vẹn hoặc khi không khởi chạy được subagent. Khi `/work` không khả dụng, thay đổi được chuyển sang skill phụ trách.
3. **Bước 3, Nêu và ghi lại:** In một dòng `Route:` và ghi lựa chọn đó thành một quyết định định tuyến. Nó không chờ xác nhận.
4. **Bước 4, Chạy:** Làm theo workflow, chuỗi open-ended hoặc skill đã chọn, không thay đổi gì. Định tuyến lại bằng một dòng `Route:` mới khi công việc hóa ra thuộc về một hàng khác. Mỗi bước hoặc đơn vị của route được sao chép nguyên tên vào danh sách task và được đánh dấu là hoàn thành, hoặc bỏ qua kèm lý do.
5. **Bước 5, Judge và tiếp tục:** Một judge được dispatch riêng với context mới sẽ thực thi kiểm tra của từng tiêu chí và ghi nhận PASS, FAIL, REGRESSED hoặc BLOCKED. Tất cả PASS sẽ kết thúc lần chạy; một tiêu chí FAIL hoặc REGRESSED bắt đầu lần lặp kế tiếp chỉ trên phần việc còn lại. Lần chạy dừng sau 5 lần lặp (`oma verify judge` đánh trượt lần sau đó), hoặc khi một route chạm ngân sách số lần thử, giới hạn chi phí hoặc deadline của chính nó; chế độ này không bao giờ khởi động route khác để vượt qua giới hạn đó. Sau mỗi lần judge, `oma verify judge` kiểm tra các artifact: báo cáo phải được gắn với một biên nhận run `judge` đã hoàn tất có bằng chứng vẫn khớp với workspace, hoặc inline fallback phải được ghi lại. Một vòng lặp không qua được bước kiểm tra này thì không được coi là đã judge.
6. **Bước 6, Báo cáo:** Các route đã đi, các thay đổi, trạng thái cuối cùng của từng tiêu chí kèm bằng chứng từ judge, và phần còn lại, được biên tập theo `anti-ai-prose.md` để câu chữ trực diện và không rườm rà. Sau đó chế độ này kết thúc chế độ liên tục để session có thể dừng. Báo cáo ghi lại mọi cảnh báo từ lần chạy `oma verify judge` cuối cùng, kể cả cảnh báo về judge dùng chung vendor và model với bên triển khai.

**Khi sử dụng:** Khi bạn muốn giao một mục tiêu thay vì tự chọn workflow. Trên các host có vòng lặp `/goal` native (như Claude Code và Codex CLI), bạn có thể điều khiển các lần thử lại bên ngoài bằng `/goal` bằng cách đặt điều kiện dừng là báo cáo judge của `/oma-mode` đánh pass mọi tiêu chí. Publishing, deployment, hành động phá hủy, chi tiêu vượt ngân sách đã nêu và build vẫn cần bạn cấp quyền.

---

### /work

**Mô tả:** Workflow của đội cho công việc đa lĩnh vực. Nó tải một plan dùng được hoặc để PM tạo plan, dispatch các chuyên gia theo tầng ưu tiên, xác minh từng task, chạy QA review và lặp lại trên các phát hiện.

**Liên tục:** Có. File trạng thái: `.agents/state/work-state-{sessionId}.json`.

**Từ khóa trigger:**
| Ngôn ngữ | Từ khóa |
|----------|----------|
| Tường minh (liên tục) | "work mode", "work workflow", "work 모드", "work 워크플로우" |

Từ trần "work" không phải là trigger — đó là từ vựng thông thường ("Does this work on Windows?"). "step by step" và các bản dịch của nó cũng không khởi động workflow này.

**Các bước:**
1. **Bước 0, Có cần cả nhóm không?** Khi một agent có thể hoàn tất thay đổi và bạn không yêu cầu cả nhóm, skill hoặc vai trò phụ trách sẽ làm. Không tạo session, plan hay ghi chú.
2. **Bước 1, Plan:** Xác định một [session ID](../guide/multi-agent-project.md#session-id-strategy) cho lần chạy: của bên gọi, của một lần chạy bị gián đoạn, `sid` của hook, hoặc tạo mới. Lấy `.agents/results/plan-{sessionId}.json`; chỉ lấy plan khác khi bạn đã nêu tên nó hoặc mục tiêu của nó là mục tiêu của yêu cầu này. Nếu không có, tạo plan qua `/plan`. Mỗi task cần có agent, tier ưu tiên, phụ thuộc và tiêu chí chấp nhận. Plan được hiển thị; chỉ hỏi về quyết định hoặc quyền còn thiếu.
3. **Bước 2, Bắt đầu:** Chọn skill reference cho từng task, ghi các task vào `task-board-{sessionId}.md` hoặc thành Orca Tasks, rồi bắt đầu mọi task đã xong phụ thuộc: là Orca worker khi ở trong Orca, là subagent native khi session này có thể khởi động cho CLI của vai trò, còn lại dùng `oma agent spawn`.
4. **Bước 3, Chờ:** Chờ thông báo agent đã xong. Chỉ khi host không gửi thông báo mới hỏi `oma agent status` với khoảng cách tăng dần.
5. **Bước 4, Kiểm tra:** Với mỗi task đã xong: receipt kèm các kiểm tra bắt buộc của plan, `oma verify agent` cho phạm vi, secret và kiểm tra theo vai trò, cùng các hợp đồng API dùng chung.
6. **Bước 5, Merge:** `oma run merge` merge kết quả từ các worktree riêng theo thứ tự phụ thuộc và kiểm tra một lần như một tổng thể. Vì việc này ghi commit vào branch của bạn, bạn được hỏi một lần, trước worktree đầu tiên. Tier tiếp theo bắt đầu từ commit đó.
7. **Bước 6, Review:** Một QA agent review kết quả đã merge về bảo mật (OWASP), hiệu năng, khả năng tiếp cận và chất lượng code. `WARNING` nghĩa là chỉ có phát hiện MEDIUM và được tính là đạt; các phát hiện được ghi vào báo cáo.
8. **Bước 7, Sửa:** Ghi lại quyết định cho từng phát hiện CRITICAL và HIGH rồi chuyển việc sửa cho bên phụ trách code. Mỗi task có tổng cộng 3 lần thử (hoặc `max_attempts`), mỗi thay đổi có 2 vòng review. `session.quota_cap` chỉ tính các lần chạy `oma agent spawn`, không tính Orca worker.
9. **Bước 8, Báo cáo:** Cập nhật tracker trong `docs/plans/work/`, tùy chọn xác minh tài liệu (`docs.auto_verify`), và liệt kê phần đã xong, xong một phần và thất bại.

```mermaid
flowchart TD
  T{"Step 0: can one agent finish it?"} -->|yes| SOLO(["Owning skill or role; no session, plan, or notes"])
  T -->|no| P["Step 1: take the plan of this request, or create it with /plan"]
  P --> D["Step 2: start every task whose dependencies are done; Orca worker, native subagent, or oma agent spawn --task-id"]
  D --> W["Step 3: wait for the message of each agent"]
  W --> C{"Step 4: receipt, oma verify agent, API contracts"}
  C -->|pass| M["Step 5: merge the worktrees of the tier, check once"]
  M -->|"tasks left"| D
  M -->|"no task left"| Q{"Step 6: one QA review of the merged result"}
  Q -->|"PASS or WARNING"| R(["Step 8: update the tracker, final report"])
  Q -->|"FAIL: CRITICAL or HIGH"| L{"Step 7: attempt and review round left?"}
  C -->|fail| L
  L -->|"yes: fix the cause, or try two hypotheses"| D
  L -->|no| STOP(["keep the results; report partial or failed"])
```

**Bên trong Orca:** khi session chạy trong [Orca](https://github.com/stablyai/orca) (môi trường có `ORCA_CLI_COMMAND` hoặc `ORCA_TERMINAL_HANDLE`), mọi agent là một Orca worker được khởi chạy bằng `orca orchestration worker-start --agent <vendor>`, trên bất kỳ vendor nào Orca đã cài. Mỗi worker ghi biên nhận `oma agent begin`/`verify`/`finish` của riêng mình, và các QA worker chỉ đọc theo chỉ dẫn. Xem [Thực thi song song](./parallel-execution.md#inside-orca).

**File đọc:** `.agents/results/plan-{sessionId}.json`, `.agents/oma-config.yaml`, file progress/result theo run và receipt run có cấu trúc.
**File ghi:** state session/task-board theo run trong memory store đã cấu hình, receipt và claim có cấu trúc, cùng báo cáo cuối.

**Khi sử dụng:** Feature trải trên nhiều lĩnh vực, hoặc chạy một plan mà `/plan` đã viết: workflow lập plan khi cần, build song song, xác minh từng task và review kết quả trong một lần chạy.

---

### /ultrawork

**Mô tả:** Workflow tập trung vào chất lượng: `/work` cộng thêm tối đa mười lượt review cô lập, chỉ những lượt mà thay đổi cần. Có 5 phase. Mỗi phase có gate phải đạt trước khi tiếp tục.

**Liên tục:** Có. File trạng thái: `.agents/state/ultrawork-state-{sessionId}.json`.

**Từ khóa trigger:**
| Ngôn ngữ | Từ khóa |
|----------|----------|
| Tường minh (liên tục) | "ultrawork", "ulw", "울트라워크" |

**Phase và review:**

| Phase | Review | Cần khi |
|---|---|---|
| **PLAN** | Tính đầy đủ, tính đơn giản | Plan có nhiều hơn một task cho công việc |
| **IMPL** | Không có; các Dev Agent làm việc song song | – |
| **VERIFY** | Đồng bộ, an toàn (OWASP), hồi quy | Luôn luôn |
| **REFINE** | Tái sử dụng, nhất quán, chất lượng (lint, type, coverage); sau đó Refactor Agent dọn code | Hơn 50 dòng thay đổi |
| **SHIP** | Luồng người dùng | Thay đổi chạm đến màn hình, route hoặc văn bản mà người dùng thấy |
| **SHIP** | Phát hành | Thay đổi chạm đến migration, secret hoặc việc triển khai |

Một subagent reviewer riêng với context mới làm các review của một hàng ([Cross-Context Review](../getting-started/glossary.md#cross-context-review-ccr)). `.agents/results/reviews-{sessionId}.json` ghi cho từng hàng là có cần hay không và vì sao. PM Agent không tự review plan của mình inline. Reviewer không tự chạy kiểm tra. Trước mỗi phase, session chạy một lần những gì reviewer cần (test và audit, sau đó là lint, type check và coverage) rồi đưa output cho họ. Trước SHIP_GATE, `oma verify reviews` kiểm tra rằng mỗi review cần làm có một lượt chạy riêng đã xong.

**Định nghĩa gate:**
- **PLAN_GATE:** Plan được ghi lại, giả định được liệt kê, phương án thay thế được cân nhắc, đã loại trừ over-engineering và phạm vi được cấp quyền.
- **IMPL_GATE:** Check và test không tạo output áp dụng đều pass, chỉ sửa file đã plan, đã ghi bằng chứng baseline cho các thí nghiệm thực sự. Chỉ chạy check build khi được yêu cầu rõ.
- **VERIFY_GATE:** Triển khai khớp yêu cầu, không có CRITICAL, không có HIGH, không hồi quy, đạt các mục tiêu đo lường áp dụng của project.
- **REFINE_GATE:** Tuân thủ các quy tắc bảo trì của project, cơ hội tích hợp đã được ghi nhận, side effect đã xác minh, code đã dọn và không còn hồi quy chưa giải quyết.
- **SHIP_GATE:** Check chất lượng pass, UX được xác minh, vấn đề liên quan được xử lý, checklist triển khai hoàn tất, đạt các mục tiêu đo lường áp dụng của project với bằng chứng mới nhất. Dùng lại quyền đã cấp; publishing hoặc deployment cần quyền riêng cho hành động đó.

**Ứng xử khi gate thất bại:**
- Quay lại bước liên quan và sửa nguyên nhân: thử lại một lần kèm các phát hiện khi đã biết nguyên nhân, hoặc thử song song hai giả thuyết khác nhau khi chưa biết.
- Giới hạn: khi PLAN thất bại, chỉ có thể sửa plan trước lần dispatch task đầu tiên (sau đó plan là bất biến). Ở mọi phase, mỗi task có tổng cộng 3 lần thử (hoặc `max_attempts`), mỗi thay đổi có 2 vòng review. `session.quota_cap` chỉ tính các lần chạy `oma agent spawn`. Khi chạm giới hạn, workflow dừng, giữ lại kết quả và báo `partial` cùng các kiểm tra vẫn thất bại.

```mermaid
flowchart TD
  S1["Write the plan JSON, cleanup included"] --> PR["plan review, when due: completeness, simplicity"]
  PR --> PG{"PLAN_GATE"}
  PG -->|"fail, before first dispatch"| S1
  PG -->|pass| S4["Implementation agents in parallel, then decide which reviews are due"]
  S4 --> IG{"IMPL_GATE"}
  IG -->|"fail: only the failed tasks"| S4
  IG -->|pass| VR["verify review, always: alignment, safety, regression"]
  VR --> VG{"VERIFY_GATE"}
  VG -->|"fail: root-cause fix"| S4
  VG -->|pass| RF["refine review, when due: reuse, consistency, quality; then the Refactor Agent"]
  RF --> RG{"REFINE_GATE"}
  RG -->|"fail: re-spawn Refactor Agent"| RF
  RG -->|"pass, or not due"| SR["flow and release reviews, when due"]
  SR --> SG{"SHIP_GATE"}
  SG -->|"fail: back to the phase of the fault"| S4
  SG -->|pass| DONE(["Final results; optional oma docs verify"])
  PG & IG & VG & RG & SG -->|"attempts or review rounds used up"| STOP(["Stop: keep the results, report partial"])
```

**Tăng cường có điều kiện:** So sánh theo chỉ số đã xác định, quyết định và bằng chứng của thí nghiệm, khám phá giả thuyết có ngân sách, và bài học dựa trên nguyên nhân có thể tái sử dụng.

**Khi sử dụng:** Quy trình review đầy đủ trước khi quyết định kết quả đã sẵn sàng phát hành chưa. Workflow ghi lại check và finding; không tự quyết định mức sẵn sàng production thay bạn.

---

## Workflow không liên tục {#non-persistent-workflows}

### /plan

**Mô tả:** Phân rã task do PM dẫn dắt. Phân tích yêu cầu, chọn tech stack, chia thành task có ưu tiên và dependency, định nghĩa API contract.

**Từ khóa trigger:** Không có. Hãy khởi động bằng `/plan`. Hook từ khóa không mở workflow này từ một câu.

**Các bước:** Thu thập yêu cầu -> phân tích khả thi kỹ thuật (MCP code analysis) -> đánh giá độ phức tạp (Simple/Medium/Complex) -> định nghĩa API contract (nếu vượt ranh giới) -> phân rã thành task -> trình bày plan -> lưu artifact plan (JSON máy đọc được + tracker Markdown cho người đọc với Medium/Complex).

**Đầu ra:** `.agents/results/plan-{sessionId}.json` và (với Medium/Complex) `docs/plans/work/{NNN}-{name}.md` có bảng task, decision log, progress notes. Vòng đời được theo dõi qua field `Status` trong header Markdown (`Active` -> `Completed`); plan không bị chuyển giữa các thư mục. Hướng tiếp cận được chọn qua `/brainstorm` được lưu tại `docs/decisions/{NNN}-{name}.md`.

**Thực thi:** Inline (không spawn subagent). `/work` sử dụng plan và cập nhật tracker một lần, khi kết thúc.

---

### /brainstorm

**Mô tả:** Ideation ưu tiên thiết kế. Khám phá ý định, làm rõ ràng buộc, đề xuất các hướng tiếp cận và tạo tài liệu thiết kế được duyệt trước khi lập plan.

**Từ khóa trigger:** Không có. Hãy khởi động bằng `/brainstorm`. Hook từ khóa không mở workflow này từ một câu.

**Các bước:** Khám phá ngữ cảnh project (MCP analysis) -> hỏi câu làm rõ (mỗi lần một câu) -> đề xuất 2-3 hướng cùng đánh đổi -> trình bày design theo từng phần (người dùng duyệt từng bước) -> vòng blind review -> lưu hướng tiếp cận đã chọn tại `docs/decisions/{NNN}-{name}.md` và cập nhật `docs/decisions/index.md` -> chuyển tiếp: gợi ý `/plan`.

**Quy tắc:** Không triển khai hoặc lập plan trước khi design được duyệt. Không xuất code. Áp dụng YAGNI.

---

### /architecture

**Mô tả:** Workflow kiến trúc phần mềm chẩn đoán vấn đề kiến trúc, chọn phương pháp phân tích phù hợp (diagnostic routing / design-twice / ATAM / CBAM / ADR), so sánh phương án, tổng hợp ý kiến stakeholder và tạo recommendation, review hoặc ADR.

**Từ khóa trigger:** Không có. Hãy khởi động bằng `/architecture`. Hook từ khóa không mở workflow này từ một câu.

**Các bước:** Định khung quyết định (kiến trúc mới / review / phân tích đánh đổi / ưu tiên đầu tư / viết ADR) -> chọn methodology qua diagnostic routing -> phân tích kiến trúc hiện tại qua `oma-code` (`code_symbols`, `code_definition`, `code_references`) -> tổng hợp ý kiến stakeholder (chỉ khi đủ cross-cutting để biện minh chi phí) -> tạo recommendation với assumption, tradeoff, risk và bước validation rõ ràng -> bàn giao cho `/plan` khi cần triển khai.

**Quy tắc:** KHÔNG viết code triển khai hoặc task plan trong workflow này. Bàn giao cho `/plan` sau quyết định kiến trúc. Dùng MCP tool xuyên suốt; không thay thế bằng đọc file thô hoặc grep.

**Khi sử dụng:** Chọn kiến trúc hệ thống, quyết định ranh giới module/service/ownership, ưu tiên refactor, viết ADR, điều tra vấn đề kiến trúc (change amplification, dependency ẩn, API khó dùng).

---

### /deepinit

**Mô tả:** Viết AGENTS.md mà một codebase hiện có cần: các lệnh, các quyết định kèm lý do và những điều bị cấm. Các tài liệu khác, như ARCHITECTURE.md hay knowledge base `docs/`, được viết khi bạn yêu cầu.

**Từ khóa trigger:** Không có. Hãy khởi động bằng `/deepinit`. Hook từ khóa không mở workflow này từ một câu.

**Các bước:** Chuẩn bị -> tìm những gì code không nói ra (lệnh, quyết định và lý do, mẫu bị cấm, điểm khác với thói quen của framework) -> viết AGENTS.md (dưới 100 dòng) -> viết các tài liệu khác được yêu cầu (ARCHITECTURE.md, AGENTS.md theo boundary, `docs/`) -> kiểm tra và báo cáo (không dead link, đúng giới hạn dòng).

**Đầu ra:** AGENTS.md. Khi được yêu cầu: ARCHITECTURE.md, các file AGENTS.md cho package monorepo và tài liệu trong `docs/` như quyết định, kế hoạch và CODE-REVIEW.md.

---

### /review

**Mô tả:** Pipeline QA review đầy đủ. Audit bảo mật (OWASP Top 10), phân tích hiệu suất, kiểm tra accessibility (WCAG 2.2 AA) và review chất lượng mã.

**Từ khóa trigger:** Không có. Hãy khởi động bằng `/review`. Hook từ khóa không mở workflow này từ một câu.

**Các bước:** Xác định phạm vi review -> check bảo mật tự động (`npm audit`, `bandit` hoặc công cụ tương đương của stack) -> review bảo mật thủ công (OWASP Top 10) -> phân tích hiệu suất -> review accessibility (WCAG 2.2 AA) -> review chất lượng mã -> lưu QA report vào `.agents/results/result-review-{sessionId}.md`.

**Phạm vi:** Phạm vi lấy từ yêu cầu: các file cụ thể, một feature branch, một PR hoặc toàn bộ project. PR hoặc branch được diff với base branch của nó. Khi không nêu phạm vi, workflow review các thay đổi chưa commit và thay đổi trên branch hiện tại, đồng thời nêu rõ giả định đó; nó chỉ hỏi khi không có gì để xác định phạm vi.

**Vòng lặp sửa-xác minh tùy chọn** (với `--fix`): Sau QA report, spawn agent lĩnh vực để sửa vấn đề CRITICAL/HIGH, chạy lại QA, tối đa 2 vòng review.

**Ủy quyền:** Với phạm vi lớn, giao việc review cho một subagent QA được spawn.

---

### /security

**Mô tả:** Chạy skill `oma-security` cho mã nguồn, skill của agent hoặc thành phần MCP. Workflow chọn engine phù hợp, ghi lại phạm vi đã kiểm tra và bằng chứng, xác minh phát hiện rồi áp dụng cổng kiểm tra CI đã cấu hình. Pentest trên một bản triển khai web thử nghiệm có phạm vi xác định chỉ chạy khi có yêu cầu ARTEX tường minh, trên một nền tảng ARTEX do bạn cung cấp và đã được rà soát.

**Điểm vào:** `/security`. Hook từ khóa không mở workflow này từ một câu. Bên trong workflow, mục tiêu và ý định quyết định cách kiểm tra. Một lần quét repository chỉ chọn mã nguồn; quét skill, MCP và runtime không được thêm vào theo ngụ ý.

**Mục tiêu và engine:**

| Mục tiêu | Engine |
|--------|--------|
| Mã nguồn | Mặc định agent đọc mã; Cloudflare `security-audit`, Vercel Deepsec hoặc Cisco AI Deep SAST khi người dùng gọi tên hoặc đồng ý chi phí |
| Gói skill của agent | Cisco Skill Scanner |
| Thành phần hoặc máy chủ MCP | Cisco MCP Scanner |
| Bản triển khai web thử nghiệm (pentest runtime) | Mặc định không có. ARTEX chỉ khi được yêu cầu tường minh, trên nền tảng ARTEX do người dùng cung cấp và đã được rà soát, trong phạm vi mục tiêu và thực thi đã được cho phép |

Kiểm thử runtime không có engine đi kèm: skill không cài đặt, build hay triển khai nền tảng ARTEX. Nếu thiếu yêu cầu ARTEX tường minh, một bản triển khai web thử nghiệm cụ thể và một nền tảng đã được rà soát, workflow nêu rõ điều kiện tiên quyết còn thiếu, ghi giai đoạn runtime là `skipped` và tiếp tục với các thao tác đã chọn khác.

Skill `security-audit` của Cloudflare là engine tùy chọn, chỉ dùng tại một commit đã rà soát; [oma-security](./agents.md#oma-security) giải thích vì sao các trình quét cảnh báo nó. Việc tái hiện cục bộ chạy trong sandbox theo quy tắc của `oma-security`.

**Các bước:**

1. Đọc `.agents/skills/oma-security/SKILL.md` và chỉ các tài liệu cần thiết cho mục tiêu và ý định.
2. Xác định mục tiêu (`source`, `skill`, `mcp` hoặc `web_runtime`) và ý định (`setup`, `scan`, `diff`, `pentest`, `triage`, `validate`, `ci` hoặc `troubleshoot`). Kiểm tra phiên bản engine được chọn, giao diện hiện có, thông tin xác thực và ngân sách thực thi.
3. Chạy engine được chọn trong phạm vi đã thống nhất. Tái sử dụng trạng thái Deepsec hiện có khi phù hợp. Với một lần chạy ARTEX được yêu cầu tường minh, gắn nó với phiên bản đã kiểm tra và cố định của nền tảng được cung cấp, cùng bản triển khai cô lập, tài khoản, danh sách mục tiêu được phép và ngân sách. ARTEX sử dụng UI/API đã được xác minh của bản chụp đã kiểm tra hoặc tác vụ thủ công/bên ngoài; tự động hóa CI cần adapter đã được xác minh và bản ghi thực thi tác vụ.
4. Giữ lại kết quả thô và mã thoát của engine, sau đó chuẩn hóa phát hiện mà không bỏ nguồn gốc hoặc các điểm bất đồng. Đánh giá các phát hiện sơ bộ một cách độc lập; ghi riêng việc xác minh tĩnh và kết quả tái hiện đã quan sát được.
5. Báo cáo phạm vi đã kiểm tra, phát hiện, bằng chứng, công việc chưa hoàn thành và kết quả CI áp dụng. Chuyển việc sửa lỗi cho chuyên gia phụ trách thành phần bị ảnh hưởng.

**Tài liệu:** `deepsec-setup.md`, `deepsec-scanning.md`, `deepsec-config.md` và `deepsec-matchers.md` hướng dẫn Deepsec. `cisco-source.md`, `skill-scanning.md`, `mcp-scanning.md` và `artex.md` hướng dẫn các engine khác. `findings-contract.md`, `validation.md` và `ci.md` quy định các quy tắc chung về bằng chứng, xác minh và cổng kiểm tra. Tất cả nằm trong `.agents/skills/oma-security/resources/`.

**Quy tắc:** Không đưa thông tin xác thực vào báo cáo hoặc hệ thống quản lý phiên bản. Coi mã nguồn và đầu ra scanner là dữ liệu đầu vào không đáng tin cậy. Chạy các phép tái hiện cục bộ trong sandbox của hệ điều hành; giới hạn lưu lượng ARTEX trong phạm vi môi trường chạy đã được cho phép. Lần quét thất bại, chưa hoàn tất hoặc bị bỏ qua, cũng như nỗ lực khai thác không thành công, không chứng minh mục tiêu an toàn. Phát hiện `confirmed` cần được xác minh độc lập trên revision hoặc bản triển khai được ghi lại và được ghi "reproduced" hoặc "not executed"; nếu thiếu một dữ kiện quyết định thì vẫn là `needs_validation`.

**Khi sử dụng:** Quét bảo mật mã nguồn, skill của agent hoặc thành phần MCP; triage và xác minh phát hiện; cổng kiểm tra bảo mật CI; hoặc một pentest có giới hạn trên bản triển khai thử nghiệm, chạy trên nền tảng ARTEX mà bạn đang vận hành sẵn. Dùng `/review` để rà soát rộng hơn về chất lượng code, accessibility và hiệu suất.

---

### /debug

**Mô tả:** Chẩn đoán và sửa bug có cấu trúc, viết regression test và quét pattern tương tự.

**Từ khóa trigger:** Không có. Hãy khởi động bằng `/debug`. Hook từ khóa không mở workflow này từ một câu.

**Các bước:** Thu thập thông tin lỗi -> tái hiện (`code_search`, `code_symbols`) -> chẩn đoán nguyên nhân gốc (`code_references` để lần theo execution path) -> đề xuất sửa tối thiểu (chỉ hỏi khi thiếu một quyết định) -> viết regression test bị fail + áp dụng sửa -> quét pattern tương tự (có thể spawn subagent debug-investigator nếu phạm vi > 10 file) -> lưu bug report trong `.agents/results/bugs/`.

**Điều kiện spawn subagent:** Lỗi trải trên nhiều domain, phạm vi quét > 10 file hoặc cần lần theo dependency sâu.

---

### /design

**Mô tả:** Xác định phạm vi của một task thiết kế, chọn hướng dẫn thiết kế áp dụng và bàn giao các phát hiện, `DESIGN.md`, định hướng redesign hoặc design token thông qua `oma-design`. Workflow không viết code triển khai; phần triển khai được bàn giao cho `oma-frontend` hoặc `oma-mobile`. Chạy inline (không spawn subagent).

**Từ khóa trigger:** Không có. Hãy khởi động bằng `/design`. Hook từ khóa không mở workflow này từ một câu.

**Các bước:**

1. **Tải skill:** Đọc `.agents/skills/oma-design/SKILL.md` và `resources/execution-protocol.md`. Skill sở hữu việc chọn supplier, design contract của project và bằng chứng bàn giao; workflow sắp xếp trình tự các thao tác của skill và không thêm quy tắc trực quan nào của riêng nó.
2. **Xác lập phạm vi và ngữ cảnh:** Phân loại kết quả được yêu cầu: các phát hiện (một lần audit), tài liệu design system, định hướng redesign hoặc token. Đọc yêu cầu, `DESIGN.md` hiện có, `.design-context.md` khi có, tài liệu thương hiệu, các ngôn ngữ được hỗ trợ và UI bị ảnh hưởng. Với site hoặc ứng dụng hiện có, tải `redesign-protocol.md` và xác lập Preserve hay Overhaul trước khi đề xuất thay đổi. Workflow chỉ hỏi về lựa chọn làm thay đổi đáng kể kết quả mà yêu cầu, các artifact và codebase không trả lời được. `.design-context.md` chỉ được tạo hoặc cập nhật khi một lượt khám phá thực chất đã góp phần vào quyết định.
3. **Chọn hướng dẫn và thu thập tham chiếu:** Chọn một supplier cho thao tác thông qua `external-design-skills.md` (Interface Design, Taste hoặc Impeccable). Task chỉ về tài liệu hoặc token contract được xử lý tại chỗ. Các đầu vào tùy chọn chỉ được tải khi task cần đến: vendor seed được yêu cầu (`getdesign-fetcher.md`), thao tác Stitch được yêu cầu (`stitch-integration.md`), hình ảnh và placeholder (`asset-strategy.md`), hoặc bề mặt xây quanh một bảng dữ liệu hay grid (`data-grid.md`). Integration không khả dụng được báo cáo là một giới hạn về bằng chứng, không bị âm thầm thay thế.
4. **Quyết định định hướng:** Áp dụng hướng dẫn đã chọn vào bằng chứng của project. Các định hướng thay thế chỉ được trình bày khi một lựa chọn chưa giải quyết ảnh hưởng đáng kể đến kết quả; định hướng và quyền đã có là đủ khi chúng trả lời được lựa chọn đó.
5. **Tạo artifact:** Với design system, tạo hoặc cập nhật `DESIGN.md` theo `design-md-spec.md`: design token nằm trong front matter (định dạng DESIGN.md của Google), sau đó là các section và Agent Prompt Guide. Token tuân theo `design-tokens.md` và ánh xạ các vai trò ngữ nghĩa vào hệ thống token và định dạng theme hiện có của project. Một lần audit trả về các phát hiện kèm vị trí đã kiểm tra, bằng chứng, tác động và khuyến nghị, và không sửa gì.
6. **Xác minh và bàn giao:** Chạy các check áp dụng trong `checklist.md` và nêu rõ những gì đã được kiểm tra. Báo cáo các artifact đã bàn giao, route đã chọn và xuất xứ của nó, kết quả xác minh và các giới hạn còn lại, rồi bàn giao phần triển khai cho `oma-frontend` (web) hoặc `oma-mobile` (native).

**Ràng buộc:** Mọi định hướng đều nằm trong thương hiệu của project, độ phủ font CJK ở nơi các ngôn ngữ đó được hỗ trợ, stack triển khai hiện có, hành vi responsive từ viewport nhỏ nhất được hỗ trợ, và WCAG AA trừ khi project đặt mục tiêu chặt hơn. Các check cần một bản triển khai đã render được nêu rõ nhưng không chạy đối với công việc chỉ có tài liệu.

---

### /scm

**Mô tả:** Tạo Conventional Commits với tự động tách commit theo tính năng.

**Từ khóa trigger:** Không có (bị loại khỏi phát hiện tự động).

**Các bước:** Phân tích thay đổi (git status, git diff) -> tách theo tính năng (nếu > 5 file thuộc scope/type khác nhau) -> xác định type (feat/fix/refactor/docs/test/chore/style/perf) -> xác định scope (module thay đổi) -> viết mô tả (thể mệnh lệnh, < 72 ký tự) -> commit ngay (không hỏi xác nhận).

**Quy tắc:** Không bao giờ dùng `git add -A`. Không bao giờ commit secret. Dùng HEREDOC cho message nhiều dòng. Chỉ thêm trailer co-author khi cấu hình `scm.co_author` có hiệu lực bật tính năng này và cung cấp đủ cả hai giá trị.

---

### /convert

**Mô tả:** Chuyển đổi file từ định dạng này sang định dạng khác, định tuyến theo loại media. **Tài liệu** (PDF qua `opendataloader-pdf`/`oma-pdf`; HWP/HWPX/HWPML/DOCX/XLSX/PPTX qua `kordoc`/`oma-hwp`) được trích xuất sang Markdown. File **hình ảnh**, **video** và **âm thanh** được transcode sang định dạng đích qua `ffmpeg` (đã được cấp sẵn cho `oma-video`).

**Từ khóa trigger:** Không có (gọi tường minh với đường dẫn file đầu vào).

**Các bước:** Xác minh đầu vào & định tuyến theo loại (tài liệu `.pdf`/`.hwp*`/`.docx`/`.xlsx`/`.pptx`; hình ảnh `.jpg`/`.png`/`.webp`/…; video `.mp4`/`.mov`/…; âm thanh `.mp3`/`.wav`/…) -> xác định định dạng đích (tài liệu mặc định = Markdown; media = `--to` tường minh) -> chuyển đổi (PDF: `uvx opendataloader-pdf`, PDF scan dùng kordoc hoặc OCR hybrid; HWP/Office: `bunx kordoc@latest --table-format gfm`; media: `ffmpeg`) -> xác minh (đọc Markdown / `ffprobe` media) -> báo cáo định dạng nguồn→đích và mọi lựa chọn chất lượng/codec.

**Quy tắc:** Định tuyến theo loại — không bao giờ chạy bộ chuyển đổi tài liệu trên file media hoặc ngược lại. Vị trí đầu ra mặc định là cùng thư mục với file đầu vào. Báo cáo lựa chọn chất lượng/codec cho media (transcode có mất mát). Không bao giờ bỏ qua bước. Ngôn ngữ phản hồi theo `.agents/oma-config.yaml`.

**Khi sử dụng:** Chuyển đổi tài liệu PDF, dòng HWP hoặc Office sang Markdown để nạp vào LLM/RAG, hoặc transcode hình ảnh (jpg→webp/png), video (mov→mp4, mp4→gif) và âm thanh (wav→mp3) giữa các định dạng.

---

### /docs

**Mô tả:** Phát hiện drift tài liệu và đồng bộ qua `oma-docs`. Chế độ verify tìm broken ref trong toàn bộ Markdown của repo (glob mặc định `**/*.{md,mdx}`); chế độ sync đề xuất patch theo từng tài liệu cho các tài liệu bị ảnh hưởng bởi một git diff. Chế độ `i18n` liệt kê các bản dịch đã cũ hoặc còn thiếu, và chế độ `lint` kiểm tra văn phong của tài liệu đã dịch. Chạy inline (không spawn subagent); mọi vendor đều gọi trực tiếp `oma docs`.

**Từ khóa trigger:** Không có. Hãy khởi động bằng `/docs`. Hook từ khóa không mở workflow này từ một câu.

**Các bước:** Xác định chế độ (mặc định `verify`; `sync` khi prompt nhắc đến sync hoặc cung cấp một git diff range; `i18n` cho bản dịch đã cũ hoặc còn thiếu; `lint` cho văn phong của tài liệu đã dịch) -> preflight (`command -v oma`; với sync, xác nhận diff dùng được, nếu không thì dùng `HEAD~1..HEAD`) -> Verify: `oma docs verify --json` (exit `0` là sạch, `1` là có broken ref), Sync: `oma docs sync --json` theo range, i18n: `oma docs i18n --json` hoặc lint: `oma docs lint --json` -> tổng hợp phát hiện theo host-LLM contract (verify: nhóm theo CRITICAL/HIGH/MEDIUM/LOW kèm cách sửa cụ thể; sync: soạn patch unified-diff tối thiểu) -> quyết định từng patch sync trước: yêu cầu cập nhật tài liệu bao gồm các patch trong phạm vi của nó; với các patch khác và những lựa chọn còn mở thì hỏi (`[y] apply [n] skip [d] show diff [s] show full proposal`) -> ghi một quyết định cho cả lần chạy, apply các patch và tạo lại index một lần qua `oma docs verify --json` -> báo cáo chế độ, số lượng theo loại và trỏ tới `docs/generated/doc-refs.json` / `url-drift.json`.

**Quy tắc:** Chỉ apply một patch sync khi yêu cầu bao gồm nó hoặc người dùng đồng ý. Chế độ `i18n` và `lint` chỉ báo cáo: bản dịch được sửa qua `oma-translation`, và chỉ khi được phép chỉnh sửa. Không bao giờ sửa `.agents/` (SSOT). Nếu thiếu `oma docs`, in gợi ý cài đặt và thoát — không fallback sang grep thủ công.

**File đọc:** Markdown mục tiêu (`**/*.{md,mdx}` hoặc glob được yêu cầu), `git diff` cho `changedFiles` của sync.
**File ghi:** `docs/generated/doc-refs.json` (luôn được verify tạo lại), `docs/generated/url-drift.json` (khi chạy kiểm tra URL), các patch tài liệu được duyệt (trong sync).

**Khi sử dụng:** Kiểm tra tài liệu còn khớp với codebase hay không (đường dẫn file, lệnh CLI, config key, biến môi trường bị hỏng), hoặc đề xuất patch tài liệu sau một thay đổi code.

---

### /recap

**Mô tả:** Tóm tắt công việc theo ngày hoặc giai đoạn qua `oma-recap`. Xác định ngày hoặc khoảng thời gian từ ngôn ngữ tự nhiên, gọi `oma recap --json` trên lịch sử của nhiều AI tool (Grok, Claude, Codex, Qwen, Cursor, Antigravity), giao việc phân tích chủ đề và định dạng Markdown cho skill, rồi báo cáo TL;DR cùng path đã lưu. Chạy inline (không spawn subagent); mọi vendor đều gọi trực tiếp `oma recap`.

**Từ khóa trigger:** Không có. Hãy khởi động bằng `/recap`. Hook từ khóa không mở workflow này từ một câu.

**Các bước:** Xác định chế độ và khoảng thời gian (mặc định `daily` với hôm nay; `period` cho kỳ theo lịch như "this week" hoặc kỳ trượt như "지난 7일") -> chỉ trích bộ lọc `--tool` khi người dùng nêu rõ tên tool (`grok, claude, codex, qwen, cursor, antigravity`) -> chạy `oma recap --json` (daily: `--date YYYY-MM-DD`; kỳ theo lịch hoặc khoảng ngày: `--since` / `--until`; kỳ trượt: `--window 7d` / `30d`) -> tổng hợp và lưu theo contract của skill (ngưỡng chủ đề 15 phút, template theo ngày hoặc nhiều ngày) -> báo cáo TL;DR 3 gạch đầu dòng và path đã lưu.

**Quy tắc:** Không bao giờ sửa `.agents/` (SSOT). Không bao giờ tự dịch thuật ngữ kỹ thuật (tên project, tên tool, CLI flag) trong recap đã lưu. Không bịa recap khi không có nguồn nào.

**File đọc:** Lịch sử hội thoại của AI tool (qua `oma recap`).
**File ghi:** `.agents/results/recap/{date}.md` hoặc `.agents/results/recap/{start}~{end}.md`.

**Khi sử dụng:** Tóm tắt những gì bạn đã làm trên các AI tool trong một ngày hoặc một giai đoạn (tuần/tháng), có thể lọc theo tool cụ thể.

---

### /stack-set

**Mô tả:** Tự phát hiện tech stack của project và tạo tham chiếu theo ngôn ngữ cho skill lĩnh vực được xác định. Manifest backend được định tuyến tới `oma-backend`; stack mobile (Swift/iOS qua `Package.swift`/`.xcodeproj`, Kotlin/Android qua `settings.gradle.kts`, Flutter qua `pubspec.yaml`, React Native qua `package.json` + react-native) được định tuyến tới `oma-mobile`; manifest frontend (Angular, Next.js, React, Vue, Svelte) được định tuyến tới `oma-frontend`. Khi phát hiện nhiều hơn một lĩnh vực và yêu cầu không nêu tên lĩnh vực nào, workflow hỏi bạn muốn cấu hình cái nào.

**Từ khóa trigger:** Không có (bị loại khỏi phát hiện tự động).

<!-- oma-docs:ignore-start -->
**Các bước:** Phát hiện (`oma stack detect --json` đọc manifest của mọi thư mục) -> trình bày (hiển thị từng phần và chỉ hỏi về chỗ chưa chắc) -> tạo (`stack/stack.yaml`, `stack/tech-stack.md`, `stack/snippets.md` với 8 pattern bắt buộc, và với backend là `stack/api-template.*`; stack mobile giữ snippet API service hoặc repository trong `stack/snippets.md`) -> xác minh.
<!-- oma-docs:ignore-end -->

**Đầu ra:** Các file trong thư mục `stack/` của skill lĩnh vực được xác định (ví dụ `.agents/skills/oma-backend/stack/` hoặc `.agents/skills/oma-mobile/stack/`). Không sửa SKILL.md hoặc `resources/`.

---

### /video

**Mô tả:** Điều khiển skill `oma-video` từ đầu đến cuối: brief → script → narration → visuals → captions → render-spec → compositor HyperFrames được quản lý (hoặc MoneyPrinterTurbo). Workflow tạo một run directory có thể tái lập và chỉ xuất `.mp4` thật sau khi kiểm tra compositor và ffprobe đều pass. Cấu hình provider không bắt buộc key đối với các fallback asset được hỗ trợ; lỗi compositor hoặc toolchain vẫn là một run thất bại. Chạy inline (không spawn subagent).

**Từ khóa trigger:** Không có. Hãy khởi động bằng `/video`. Hook từ khóa không mở workflow này từ một câu.

**Các bước:**
1. **Xác định brief và mode:** Chọn `shorts` (9:16), `explainer` (16:9) hoặc `demo` (bản ghi màn hình do người quay, cung cấp qua `--capture`); áp dụng mặc định của mode, có thể ghi đè bằng flag.
2. **Soạn script:** Agent viết scene và narration rồi truyền vào bằng `--script <path>`. Không có file này, CLI dựng một outline xác định từ brief. CLI không gọi LLM nào.
3. **Tổng hợp asset:** Narration qua `oma-voice`, visuals mặc định qua `oma-image`, căn caption không cần key, và với `demo` là bản ghi của người quay đã được nạp vào. Frame `oma-slide` chỉ được dùng cho scene có `visual.ref` trỏ tới một thư mục deck có sẵn; visual stock (Pexels) được dùng với `--visual stock` khi key của nó đã được đặt. `--source web --url` chỉ thêm ngữ cảnh URL; CLI không mở hay ghi hình browser. Mỗi provider đều lùi về một fallback xác định.
4. **Dựng render-spec:** Ghi `render-spec.json` (ranh giới tính xác định) cùng asset vào run directory.
5. **Render:** Spawn project HyperFrames được quản lý (hoặc MoneyPrinterTurbo) làm subprocess. Lỗi compositor hoặc toolchain thông thường làm run thất bại; placeholder xác định chỉ có qua đường mock/test tường minh (`OMA_VIDEO_MOCK=1`). Một run `demo` cần `--polish` để đưa capture qua composition `Demo`, nơi thông tin cá nhân được che; không có nó thì MP4 output là capture thô, chưa che.

**Đầu ra:** Một run directory tại `.agents/results/videos/{timestamp}-{shortid}-{mode}/` gồm `script.json`, `render-spec.json`, `timing.json`, `captions.{srt,vtt}`, `audio/`, `visuals/`, `{composition}.mp4` và `manifest.json`. Xem [hướng dẫn tạo video](../guide/video-generation.md).

---

### /schedule

**Mô tả:** Đăng ký và quản lý job agent theo thời gian qua các lệnh `oma schedule <action>`. Job nằm trong registry toàn cục (`~/.oma/schedule/`) và được kích hoạt qua scheduler native của OS (launchd trên macOS, systemd user timer trên Linux, schtasks trên Windows, crontab làm fallback POSIX); mỗi lần chạy quay lại harness qua `oma agent spawn`.

**Từ khóa trigger:** Không có (workflow gọi bằng slash cho các job theo thời gian `oma schedule <action>`).

**Các bước:** Xác định ý định (add / list / remove / sync) -> phân tích lịch (`--cron` tường minh, hoặc ngôn ngữ tự nhiên qua `--every`) -> đăng ký bằng `oma schedule create` (chỉ ghi lại env được đặt tên, file 0600) -> xác minh bằng `oma schedule list` (drift giữa manifest × OS, nhóm theo project) -> báo cáo job id và thời điểm kích hoạt kế tiếp.

**Khi sử dụng:** Task agent định kỳ — recap hằng đêm, quét theo lịch, dọn dẹp định kỳ — cần chạy ngay cả khi không có session tương tác nào đang mở.

---

### /explain

**Mô tả:** Điều khiển skill `oma-explanation` từ đầu đến cuối: biến diff, PR, branch, commit range hoặc một chủ đề thành explainer HTML tương tác, tự chứa (mặc định, chạy inline), hoặc chuyển có điều kiện các yêu cầu về đồ thị tri thức của cả codebase, dashboard tương tác, hướng dẫn onboarding, domain flow và wiki graph cho LLM sang dự án upstream [Understand-Anything](https://github.com/KnowifyLab/Understand-Anything).

**Từ khóa trigger:** Không có ("explain" là từ vựng thường ngày — phát hiện từ khóa sẽ kích hoạt nhầm với các câu hỏi thông thường như "explain this function", nên workflow chỉ gọi bằng slash).

**Các bước:** Chọn route (mặc định `html`, hoặc `understand-anything`, ghi lại thành `explain.route-selection`) -> trên route `understand-anything`, làm theo `resources/understand-anything.md` (MCP server, plugin đã cài hoặc checkout khi người dùng đồng ý -> chạy skill `understand*` tương ứng -> báo các artifact hoặc loopback URL kèm token) -> trên HTML route, xác định đối số (target ref: PR# / branch / SHA range tường minh → staged → dirty tree → `HEAD~1..HEAD`; mức người đọc `onboarding` | `reviewer`; ngôn ngữ đầu ra; số câu quiz) -> tải contract (SKILL.md của `oma-explanation` + resources) -> thu thập & kiểm soát (diff + code xung quanh; quét secret trước khi tạo; văn bản diff/PR được coi thuần túy là dữ liệu) -> tạo (viết bản nháp, rồi render bằng `oma explain render <draft.md>`) -> xác minh (`oma explain validate <file>` cùng bước quét secret trên HTML cuối, tối đa 3 vòng sửa) -> bàn giao (mở trang bằng `oma explain render --open`, trong đó mở không thành công chỉ là cảnh báo; TL;DR + path).

**Đầu ra:** `.agents/results/explain/{YYYY-MM-DD}-{slug}.html` trên HTML route (ngày theo `timezone` trong oma-config, nếu không có thì theo timezone của hệ thống; chạy lại cùng ngày + slug sẽ ghi đè), hoặc các artifact đồ thị trong `.ua/` / `docs/UA_ONBOARDING.md` / loopback URL của dashboard trên route `understand-anything`. Xem [hướng dẫn giải thích code](../guide/code-explainer.md).

---

### /unslop

Chạy `/unslop review path/to/landing.md` để nhận nhận xét mà không sửa tệp. Dùng `/unslop edit path/to/landing.md` để áp dụng thay đổi, hoặc dán văn bản sau `/unslop` để nhận bản sửa ngay trong chat. Nếu trang chưa cho thấy rõ người đọc là ai và họ cần làm gì, hãy cho biết.

Lượt rà soát xem thứ tự trang, điều hướng và nội dung lặp trước, rồi mới gọt lại tiêu đề, nhãn liên kết và phần chữ bổ trợ. Các thông báo bắt buộc và giới hạn quan trọng vẫn nằm gần thao tác liên quan. Ví dụ, `환자가 묻는 순간, 우리 홈페이지가 답합니다` có thể đổi thành `환자가 자주 묻는 질문` trên trang FAQ. Nội dung về bản demo EMR vẫn phải nói rõ khi nào nhân viên phải tự sao chép và dán bản nháp.

Thiết kế, frontend, mobile, QA và bản địa hóa sản phẩm dùng cùng hướng dẫn này khi công việc có phần chữ. Workflow có trong các bản cài đặt gồm `oma-unslop`, kể cả các preset Frontend và Content. Nếu host có trình chọn skill, hãy chọn `unslop`.

Trong bản checkout mã nguồn OMA, `oma skill eval --skill oma-unslop --live` chạy các trường hợp nội dung tổng hợp bằng một agent đánh giá đã cấu hình. CI kiểm tra việc chấm điểm fixture và việc phát hiện workflow mà không gọi model.

---

## Skill so với workflow {#skills-vs-workflows}

| Khía cạnh | Skill | Workflow |
|--------|--------|-----------|
| **Là gì** | Chuyên môn agent (agent biết gì) | Quy trình điều phối (agent làm việc cùng nhau thế nào) |
| **Vị trí** | `.agents/skills/oma-{name}/` | `.agents/skills/{name}/SKILL.md` (`metadata.oma-kind: workflow`) |
| **Kích hoạt** | Host so khớp tên skill, và ở đa số host cả mô tả; skill injector có thể thêm gợi ý | Lệnh slash. `oma-mode`, `ultrawork` và `work` cũng khởi động khi một câu gọi chế độ bằng tên của nó |
| **Phạm vi** | Thực thi đơn lĩnh vực | Nhiều bước, thường đa agent |
| **Ví dụ** | "Build a React component" | "Plan the feature -> build -> review -> commit" |

---

## Phát hiện tự động: cách hoạt động {#auto-detection-how-it-works}

### Hệ thống hook {#the-hook-system}

oh-my-agent dùng hook `UserPromptSubmit` chạy trước khi mỗi tin nhắn người dùng được xử lý. Setting của vendor đăng ký một entry duy nhất `<hookDir>/oma-hook.sh --vendor <v> --event <e>` định tuyến vào `oma hook run`, nơi chuỗi handler chạy trong process. Chuỗi này gồm:

1. **`triggers.json`** (`.agents/hooks/core/triggers.json`, được inline vào binary `oma`): Bảng `workflows` chỉ định tuyến theo từ khóa cho `oma-mode`, `ultrawork` và `work`, và chỉ theo tên tường minh của từng chế độ. Gợi ý từ khóa của skill nằm trong cùng file.

2. **`keyword-detector.ts`** (`.agents/hooks/core/keyword-detector.ts`): Logic TypeScript tìm các tên đó trong đầu vào người dùng và đưa ngữ cảnh kích hoạt workflow vào. `workflow-call.ts` bên cạnh phân biệt lời gọi một chế độ với việc chỉ nhắc đến tên của nó.

3. **`persistent-mode.ts`** (`.agents/hooks/core/persistent-mode.ts`): Chạy ở `Stop` và áp dụng thực thi workflow liên tục: khi còn file trạng thái đang hoạt động, nó đưa agent quay lại làm việc.

### Luồng phát hiện {#detection-flow}

1. Người dùng nhập prompt
2. Hook kiểm tra xem prompt có bắt đầu bằng một `/command` hay không (nếu có, bỏ qua việc đưa từ khóa vào; chính lệnh đó tải workflow). Slash command của workflow liên tục vẫn ghi file trạng thái của chế độ đó
3. Hook làm sạch đầu vào (loại bỏ code block, chuỗi trích dẫn, các khối system-echo đã dán) rồi quét các danh sách keyword của `workflows` trong `.agents/hooks/core/triggers.json`. Các danh sách đó chỉ chứa tên tường minh của `oma-mode`, `ultrawork` và `work`.
4. Nếu tìm thấy khớp, kiểm tra xem đầu vào có khớp các mẫu thông tin hay không
5. Nếu mang tính thông tin (ví dụ: "what is ultrawork?"), lọc ra (không workflow nào được kích hoạt)
6. Nếu câu gọi chế độ ("use ultrawork for this", "work 모드로 고쳐줘"), đưa `[OMA WORKFLOW: {workflow-name}]` vào và yêu cầu agent khởi động workflow đó ngay. Một câu chỉ nhắc đến tên ("ultrawork is slow", "Add a work mode toggle") không kích hoạt gì. Khi nhiều tên cùng được gọi, tên dài nhất thắng, sau đó đến tên xuất hiện trước
7. Chính lời gọi đó ghi file trạng thái chế độ liên tục. Gọi tên chế độ trong một câu hỏi ngắn vẫn khởi động nó (`ultrawork로 해줄래?`). Một câu hỏi về chế độ đó (`What is ultrawork?`) thì không
8. Agent đọc tag được đưa vào và tải file workflow tương ứng từ `.agents/skills/{name}/SKILL.md`

### Quy ước section ngôn ngữ {#language-section-convention}

`.agents/hooks/core/triggers.json` dùng cấu trúc section theo ngôn ngữ cho `keywords` và `informationalPatterns`:

| Phần | Hành vi |
|---------|----------|
| `*` | Chung. Dùng cho nội dung tiếng Anh (ngôn ngữ chung) và token thực sự xuyên ngôn ngữ (ví dụ tên workflow `"ultrawork"`). |
| `en` | Tiếng Anh. Tương đương về chức năng với `*`. |
| `ko`, `ja`, `zh`, `es`, `fr`, `de`, `pt`, `ru`, `nl`, `pl` | Cách diễn đạt theo ngôn ngữ. |

Mọi section đều luôn được tải: người dùng viết prompt bằng ngôn ngữ họ nghĩ, và cài đặt `language` trong `.agents/oma-config.yaml` chỉ điều khiển ngôn ngữ phản hồi. Một keyword viết bằng một ngôn ngữ chỉ có thể khớp với prompt chứa đúng chữ viết đó, nên việc gộp mọi section không thể kích hoạt nhầm trên các prompt không liên quan.

Ranh giới từ chỉ phụ thuộc vào chính keyword, không bao giờ phụ thuộc vào `language`: keyword ASCII chỉ khớp nguyên từ (nên "work" không khớp "network", và "ulw" không khớp một định danh dài hơn), còn keyword chứa văn bản không phải ASCII khớp như chuỗi con vì trợ từ CJK gắn trực tiếp vào từ ("디버그해줘"). Nếu một keyword như vậy bắt đầu bằng một từ ASCII, phía đó vẫn giữ ranh giới: "work 모드" không được tìm thấy trong "network 모드".

### Lọc mẫu thông tin {#informational-pattern-filtering}

Section `informationalPatterns` của `.agents/hooks/core/triggers.json` định nghĩa các cụm từ cho thấy đó là câu hỏi thay vì lệnh. Chúng được kiểm tra trong cửa sổ 60 ký tự xung quanh mỗi khớp workflow tiềm năng:

| Phần | Ví dụ pattern |
|---------|----------------------|
| `*` (chung, tiếng Anh) | "what is", "what are", "how to", "how does", "how do", "should we", "should i", "could we", "would you", "what if", "what about", "why build", "false positive", "trigger when", "auto-trigger" |
| `ko` | "뭐야", "무엇", "어떻게", "설명해", "알려줘", "트리거", "발동", "메타", "왜 만들", "어떻게 만들", "어떨까", "한다면", "할까요" |
| `ja` | "とは", "って何", "どうやって", "説明して" |
| `zh` | "是什么", "什么是", "怎么", "解释" |

Nếu đầu vào khớp cả một tên chế độ tường minh và mẫu thông tin, mẫu thông tin được ưu tiên và không workflow nào được kích hoạt. Đây là cơ chế chặn các prompt như:
- `"what is ultrawork?"`: `what is` trong `*` chặn keyword `ultrawork`
- `"ultrawork 트리거 해주면 되나요?"`: `트리거` trong `ko` chặn keyword `ultrawork`

### Workflow mà hook từ khóa không mở {#workflows-the-keyword-hook-does-not-open}

Mọi workflow ngoài `oma-mode`, `ultrawork` và `work` đều khởi động từ slash command của nó. File quy trình nằm tại `.agents/skills/{name}/SKILL.md` (với `disable-model-invocation: true` và `metadata.oma-kind: workflow`). `/explain` vẫn chỉ gọi bằng slash vì "explain" là từ vựng thường ngày. Gợi ý từ khóa của skill trong cùng file là phần riêng biệt và vẫn đưa ngữ cảnh skill vào.

---

## Cơ chế chế độ liên tục {#persistent-mode-mechanics}

### File trạng thái {#state-files}

Workflow liên tục (oma-mode, ultrawork, work) tạo file trạng thái trong `.agents/state/` khi được gọi tường minh (xem [Các workflow liên tục](#persistent-workflows)):

```text
.agents/state/
├── oma-mode-state-{sessionId}.json
├── ultrawork-state-{sessionId}.json
└── work-state-{sessionId}.json
```

`{sessionId}` là session ID của host, nên các session chạy đồng thời không dùng chung file. Mỗi file ghi tên workflow, session ID, thời điểm kích hoạt, hoạt động gần nhất và số lần tăng cường, cùng goal contract sau khi chạy `oma goal set`. Tiến độ phase được lưu trong các file memory như `session-ultrawork-*.md`, không phải ở đây.

### Tăng cường {#reinforcement}

Trong khi workflow liên tục đang hoạt động, hook `persistent-mode.ts` chặn việc dừng và trả lời bằng `[OMA PERSISTENT MODE: {workflow-name}]`: đọc lại workflow và tiếp tục ở bước đầu tiên chưa có kết quả. Sau 5 lần chặn mà không có tin nhắn nào của bạn, nó cho session dừng và ghi nhận workflow là thất bại.

Nó không chặn và không đếm trong khi session đang chờ: subagent hoặc lệnh chạy nền của session còn đang chạy, session đã tự hẹn một lần đánh thức, bạn đã bảo nó đợi, hoặc session chạy [bên trong Orca](./parallel-execution.md#inside-orca), nơi mỗi worker là một session riêng.

### Goal contract (stop gate tùy chọn + ngân sách) {#goal-contract-optional-stop-gate--budget}

`oma goal set` gắn một contract hoàn thành cơ học vào workflow liên tục đang hoạt động:

- `--gate typecheck|test|lint`: Stop hook cho phép session kết thúc **chỉ khi script package.json đó pass** (chạy dưới dạng mảng argv, không qua shell; lệnh tự do bị từ chối theo thiết kế). Khi thất bại, hook chặn và hiển thị phần cuối của output; các lần thất bại và timeout được tính vào giới hạn tăng cường nên gate đỏ không thể chặn mãi mãi. Gate pass sẽ kết thúc workflow dù đang ở bước nào, vì vậy hãy đặt gate gần cuối. `/work` và `/ultrawork` làm việc đó ở bước cuối với `typecheck` hoặc `lint`, khi project có script đó và script pass.
- `--budget-minutes <n>`: ngân sách thời gian thực tính từ lúc kích hoạt. Vượt ngân sách sẽ vô hiệu hóa workflow và cho phép dừng một phần một cách trung thực, được ghi vào chuỗi event của session.
- `--end partial|failed --reason <text>`: kết thúc một lần chạy bị dừng trước khi hoàn thành vì chạm giới hạn hoặc thiếu quyền. Lần dừng tiếp theo kết thúc workflow mà không chạy gate và ghi nhận là thất bại kèm lý do. `/work` và `/ultrawork` làm việc đó ở bước cuối.

Trước khi một gate đã pass hoặc `--end` kết thúc workflow, hook hỏi một lần về các quyết định mà lần chạy chưa ghi, chẳng hạn verdict của một vòng review. Biên nhận run cho biết những quyết định nào là cần thiết. Những gì vẫn còn thiếu ở lần dừng tiếp theo được ghi vào event log của session dưới dạng `decision.missing`.

Không có contract, chế độ liên tục hoạt động như mô tả ở trên — contract là tùy chọn bật thêm. Xem `goal set` trong [tham chiếu lệnh CLI](../cli-interfaces/commands.md#goal-set).

### Vô hiệu hóa {#deactivation}

Để vô hiệu hóa workflow liên tục, người dùng gửi "stop", "cancel", "workflow done" hoặc câu tương đương trong bất kỳ ngôn ngữ được hỗ trợ nào, đứng một mình hoặc kèm một bước cuối ("stop and commit"). "Stop the dev server" yêu cầu việc khác nên workflow vẫn hoạt động. "Wait", "hold on" hoặc "pause" chỉ tạm dừng cho đến tin nhắn tiếp theo. Khi vô hiệu hóa:
1. Xóa file trạng thái khỏi `.agents/state/`
2. Cho phép session dừng trở lại
3. Trở về hoạt động bình thường

Workflow cũng có thể kết thúc tự nhiên khi mọi bước hoàn tất và gate cuối cùng pass. Khi đã cấu hình gate bằng `goal set`, việc gate đó pass sẽ tự động vô hiệu hóa workflow.

---

## Chuỗi workflow điển hình {#typical-workflow-sequences}

| Mục tiêu | Chuỗi |
|------|----------|
| Tính năng đơn lĩnh vực | Mô tả task → skill liên quan → triển khai → xác minh tập trung |
| Một mục tiêu được giao trọn từ đầu đến cuối | `/oma-mode` → chọn route → tiếp tục đến khi điều kiện hoàn thành được thỏa → báo cáo |
| Dự án đa lĩnh vực phức tạp | `/work` → PM lập plan → review trong phạm vi được cấp quyền → spawn agent → QA review → sửa vấn đề → báo cáo |
| Chạy một plan đã chốt | `/plan` → phân rã task → `/work` → giải quyết dependency → spawn task độc lập → xác minh từng task → báo cáo |
| Phân phối chất lượng tối đa | `/ultrawork` → PLAN (plan + 2 review) → IMPL → VERIFY (3 review) → REFINE (3 review + dọn dẹp) → SHIP (2 review); chỉ chạy những review mà thay đổi cần |
| Điều tra lỗi | `/debug` → tái hiện → nguyên nhân gốc → sửa tối thiểu → regression test → quét pattern tương tự |
| Pipeline từ thiết kế đến triển khai | `/brainstorm` → tài liệu design → `/plan` → phân rã task → `/work` → triển khai song song → `/review` → `/scm` |
| Khởi tạo codebase mới | `/deepinit` → AGENTS.md |

---

## Xem thêm {#see-also}

- [Thực thi song song](./parallel-execution.md): `oma agent spawn` và giám sát
- [Cấu trúc dự án](./project-structure.md): nơi lưu trạng thái workflow và file memory
- [`oma goal set`](../cli-interfaces/commands.md#goal-set): stop gate và ngân sách cho workflow liên tục
- [Hướng dẫn dự án đa agent](../guide/multi-agent-project.md)
- [Khắc phục sự cố](../guide/troubleshooting.md)
- [Bảng thuật ngữ](../getting-started/glossary.md)
