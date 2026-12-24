---
title: Các mặc định quan trọng
description: Các mặc định của oh-my-agent ảnh hưởng đến routing, chọn model, provider, cập nhật, telemetry, browser MCP, Serena transport và khôi phục workflow.
---

# Các mặc định quan trọng

Các mặc định này áp dụng cho runtime OMA đã cài. Tải một skill bằng `skills use` chỉ cung cấp instruction, không cấu hình hook, provider hay service của project. Bắt đầu từ [Chọn cách thiết lập](./choose-setup.md) để chọn đường task đó hoặc một bản cài runtime.

Các mặc định được chọn để dự án đầu tiên có thể sử dụng ngay mà vẫn giữ ổn định cấu hình do người dùng sở hữu. Chúng được resolve trong runtime, vì vậy khóa bị bỏ qua có thể hoạt động khác với giá trị rỗng được ghi rõ. Hãy bắt đầu ở đây khi harness hoạt động nhưng hành vi khác với dự kiến.

## Các mặc định ảnh hưởng đến lần chạy đầu tiên

| Phạm vi | Mặc định | Hệ quả | Ghi đè |
|---|---|---|---|
| Ngôn ngữ phản hồi | Ngôn ngữ đã lưu, nếu không thì ngôn ngữ hệ thống; fallback `en` | Install phát hiện ngôn ngữ mà không hỏi. Locale vùng ánh xạ sang ngôn ngữ cơ sở được hỗ trợ, chẳng hạn `ko_KR.UTF-8` → `ko`; locale không được hỗ trợ dùng `en`. Ngôn ngữ trong prompt của người dùng được ưu tiên hơn thiết lập này. | `language` trong `.agents/oma-config.yaml` |
| Model routing ([model preset](./glossary.md#model-preset)) | `auto` | Dùng cấu hình agent native của runtime hiện tại. Runtime không xác định fallback sang `agents.default.cli` khi key đó đã được đặt. | `model_preset`, `agents.default.cli` hoặc `agents.<id>` |
| Nội dung skill ([skill preset](./glossary.md#skill-preset)) | Chọn tương tác; `all` cho thiết lập không giám sát trừ khi có `--preset` | Một preset chọn skill. File dùng chung, mọi định nghĩa workflow và agent, hook và thiết lập provider vẫn thuộc bản cài runtime; các skill hiện có khác được giữ lại. | `oma install --preset <name>`; xem [giới hạn preset](./installation.md#presets) |
| Code intelligence ([capability provider](./glossary.md#capability-provider)) | `serena` | Cài đặt mới cố gắng cài Serena và kết nối cấu hình MCP của nó. | `providers.code_intelligence: gortex` hoặc `serena` |
| Code-search guard | `block` | Khi đã cấu hình provider code intelligence, hook PreToolUse từ chối `Grep`/`Glob` native và việc tìm kiếm shell đệ quy (`rg`, `grep -r`, `find -name`), đồng thời hướng agent sang các tool của provider. Các lệnh tìm kiếm chỉ nằm trong mục loại trừ đã được xác nhận hoặc ở path ngoài project thì được cho phép. Hook không quảng bá cách bypass đối với source của project. | `providers.code_intelligence_guard: off` |
| Role guard | bật | Trong Claude Code và Codex, hook PreToolUse từ chối việc các role chỉ review hoặc nghiên cứu sửa dự án, và việc bất kỳ role nào sửa `.agents/`. Các file kết quả của chúng được phép. Chỉnh sửa qua lệnh shell không bị phát hiện. | `role_guard.enabled: false` |
| Semantic memory | `agentmemory` | Install và update tái sử dụng endpoint AgentMemory đang hoạt động tốt, hoặc cài đặt và khởi động service local được quản lý. Nếu cài đặt, khởi động hoặc health check của AgentMemory thất bại, `oma install` và `oma update` sẽ cảnh báo và vẫn hoàn tất; hãy chạy `oma memory status` và `oma memory setup --start` để sửa. Endpoint tùy chỉnh được chỉ định rõ sẽ được kiểm tra mà không bị thay thế. | `providers.semantic_memory: honcho` hoặc `none`; `OMA_NO_AGENTMEMORY=1` bỏ qua thiết lập AgentMemory. |
| Web search | `native` | Search dùng kênh web native của runtime trừ khi chọn provider khác. | `providers.web` |
| Documentation provider | `context7` | Tra cứu documentation dùng Context7 khi skill yêu cầu. | `providers.docs` |
| Telemetry | tắt | OMA ghi thiết lập opt-out của vendor khi linking. | `telemetry: true` |
| CLI auto-update | bật | CLI kiểm tra cập nhật trừ khi tắt. Khi asset của dự án mới hơn CLI, hook báo cho agent và chỉ cập nhật CLI ở chế độ nền. | `auto_update_cli: false` |
| Định dạng ngày | `ISO` | Ngày dùng định dạng kiểu ISO khi project không đặt format. | `date_format: US` hoặc `EU` |
| Múi giờ | múi giờ hệ thống | Thời gian lập lịch và báo cáo theo host khi bỏ qua `timezone`. | `timezone: Australia/Sydney` (hoặc tên IANA khác) |
| Serena transport | `bridge` | Các session dùng chung một Serena server theo project. Bridge là đường đi duy nhất: nó tự khởi động lại daemon chết giữa session, và không có fallback tự động sang stdio. | `serena.mode: stdio` |
| Serena auto-update | bật | `oma update` nâng cấp Serena cục bộ khi có thể. | `serena.auto_update: false` |
| Tin cậy project Serena | tin cậy mọi project | Trên cấu hình Serena 2.x mới, nơi `trusted_project_path_patterns` bị thiếu hoặc rỗng, OMA đặt `["**"]` để `ls_specific_settings` của project được áp dụng. Tin cậy một project cũng cho phép `activation_command` của nó; các pattern do người dùng định nghĩa không bao giờ bị ghi đè. | `serena.trust_all_projects: false` |
| Browser DevTools MCP | chưa đặt | Giữ các browser entry hiện có; thiết lập tương tác mới đề xuất `aside`. | `mcp.devtools_browsers: [aside]`, `[chrome]`, `[firefox]`, `[ego]` hoặc `[]` |
| Serena Reaper | scheduled path tắt | `serena_reaper.enabled: false` giữ việc reap định kỳ không hoạt động. `oma serena reap` tương tác vẫn chạy. | `serena_reaper.enabled: true` cùng `oma serena reaper enable` |

Tên và mặc định của provider đến từ runtime loader và installer prompt. File config do installer tạo có comment cho các section khả dụng; dùng các comment đó làm hướng dẫn schema theo phiên bản.

## Thứ tự ưu tiên cấu hình

OMA tải mặc định global từ `$OMA_HOME/.agents/` (mặc định `~/.oma/.agents/`), rồi phủ lên trên cấu hình dùng chung `.agents/` của project gần nhất cùng file local của nó. Các project root ở cấp tổ tiên khác nhau không được merge. `OMA_MODEL_PRESET` ghi đè `model_preset` sau khi load file. Cấu hình local không hợp lệ sẽ dừng việc load. Trong mỗi phạm vi, thiết lập trong `oma-config.local.yaml` được ưu tiên hơn `oma-config.yaml`.

Model routing có hai trường hợp đặc biệt trước thứ tự preset cố định:

- Với `model_preset: auto`, dùng cấu hình agent và model native của runtime hiện tại. Ghi đè rõ `agents.<id>` vẫn được ưu tiên; runtime không xác định có thể dùng `agents.default.cli`.
- Với `model_preset: free` (hoặc LLM provider `providers.<name>` khác), child spawn dùng gateway đó. `providers.free.default_model` chọn model của gateway và thay thế các pin model theo agent; khi bỏ qua, dùng `FREELLM_MODEL` hoặc fallback `auto` của provider.

Với preset cố định, thứ tự hiệu lực là:

1. Ghi đè rõ `agents.<id>`.
2. Entry của preset built-in cho role đó. Role mà preset không liệt kê sẽ theo runtime, giống như với `auto`.

`agents.default.cli` chỉ được `oma agent spawn` đọc: nó chỉ ra vendor được spawn khi không xác định được runtime. `custom_presets` và `agents.orchestrator` không còn được đọc; `oma doctor` nêu tên chúng khi file cấu hình vẫn còn chứa.

Preset `free` cung cấp mặc định cho cả ba thiết lập provider: `base_url` là `http://127.0.0.1:31415/v1`, `api_key_env` là `FREELLM_API_KEY` (chấp nhận `FREELLMAPI_API_KEY` như alias tương thích), và `model` là `auto`. Vẫn cần API key sử dụng được trong biến môi trường đã chọn; không có vendor fallback. Đặt các giá trị này trong `oma-config.local.yaml` khi chúng chỉ nên thuộc máy local, hoặc dùng `FREELLM_BASE_URL` và `FREELLM_MODEL` để ghi đè theo process.

## Các mặc định có hệ quả dễ gây bất ngờ

Khóa `mcp.devtools_browsers` bị bỏ qua có nghĩa là “giữ nguyên browser entry hiện tại”. List rỗng ghi rõ sẽ xóa browser entry khi reconciliation. Browser MCP process chạy theo từng agent session, vì vậy chỉ bật khi task điều khiển trình duyệt.

Chế độ Serena `bridge` mặc định giảm các language-server process trùng lặp khi nhiều agent làm việc trong một project. Không có fallback tự động sang stdio: bridge là đường đi duy nhất và tự phục hồi — khi daemon dùng chung chết giữa session, bridge khởi động daemon thay thế và khởi tạo lại session, và khi Serena không khả dụng thì guard tìm kiếm mã nguồn không còn chặn tìm kiếm native. `stdio` vẫn là lựa chọn tường minh khi cần process isolation nghiêm ngặt. Serena tự sửa các language-server child ở tool call tiếp theo; memory reaper là thành phần riêng và không cần bật cho việc dùng bình thường.

Serena 2.x để `trusted_project_path_patterns` rỗng trong cấu hình mới, nghĩa là `ls_specific_settings` ở cấp project (bao gồm các thiết lập Dart SDK và lazy analysis của OMA) bị bỏ qua. OMA mặc định tin cậy mọi project bằng cách chỉ ghi `trusted_project_path_patterns: ["**"]` khi khóa bị thiếu hoặc rỗng; các pattern hiện có của người dùng được giữ nguyên. Vì project được tin cậy cũng có thể chạy `activation_command`, hãy đặt `serena.trust_all_projects: false` trong `oma-config.yaml` nếu bạn không muốn OMA quản lý việc tin cậy.

Thiết lập telemetry mặc định là opt-out. Đặt `telemetry: true` sẽ xóa các vendor opt-out entry của OMA ở lần link/update tiếp theo, có thể bật lại các vendor feature phụ thuộc telemetry. Thiết lập này điều khiển thay đổi tích hợp vendor; nó không thay đổi các session-cost file OMA ghi cho việc hạch toán riêng.

Báo cáo sử dụng của Serena là thiết lập riêng và mặc định tắt: OMA đặt `SERENA_USAGE_REPORTING=false` cho Serena mà nó khởi động và trong các mục MCP `stdio` mà nó ghi. Để giữ báo cáo, hãy đặt biến này thành `true` trong môi trường của bạn, hoặc trong khối `env` của mục MCP Serena, khối này được ưu tiên tại đó.

## Đường dẫn khôi phục

| Triệu chứng | Kiểm tra trước | Khôi phục |
|---|---|---|
| Vendor file đã cũ | `oma doctor` và `oma link --dry-run` | Chạy `oma link <vendor>` sau khi sửa `.agents/`; giữ SSOT làm nguồn. |
| Model không được chấp nhận | `oma doctor --profile` | Chuyển sang `auto`, dùng built-in preset hoặc định nghĩa model slug dưới `models:`. |
| Serena tool timeout | `oma doctor` và provider section | Thử `serena.mode: stdio`; nếu vấn đề là memory pressure, xem trước bằng `oma serena reap --dry-run`. |
| [Workflow liên tục](./glossary.md#persistent-workflow) không dừng | `.agents/state/*-state.json` | Nói `workflow done`; chỉ kiểm tra state file khi workflow không tự dọn dẹp. |
| Scheduled reaper không làm gì | Phần Serena Reaper của `oma doctor` | Đặt `serena_reaper.enabled: true`, rồi chạy `oma serena reaper enable`. |
| Local config làm startup lỗi | Đường dẫn lỗi của `oma doctor` | Sửa hoặc xóa local overlay. |

Tiếp tục với [Cài đặt](./installation.md), [Model theo agent](../guide/per-agent-models.md) hoặc [Ngữ nghĩa oma-config](../guide/oma-config-semantics.md). Với các vấn đề không có ở đây, xem [Troubleshooting](../guide/troubleshooting.md).
