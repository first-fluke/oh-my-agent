---
title: "Hướng dẫn: Tham chiếu cấu hình"
sidebar_label: Tham chiếu cấu hình
description: Các vị trí cấu hình OMA được hỗ trợ, thứ tự ưu tiên, khóa có kiểu, giá trị mặc định và quy tắc sở hữu khi cập nhật.
---

# Tham chiếu cấu hình {#configuration-reference}

OMA đọc cấu hình từ `.agents/oma-config.yaml`. Local overlay, `.agents/oma-config.local.yaml`, phù hợp cho các thiết lập theo máy không nên đưa vào file dùng chung.

Chạy lệnh này trong project có cấu hình bạn muốn kiểm tra:

```bash
oma doctor --profile
```

Kết quả mong đợi là profile đã resolve, hiển thị preset được chọn và model plan theo từng agent. Nếu lệnh báo lỗi parse, hãy sửa config layer gần nhất trước khi thay đổi thiết lập model.

## File nào được ưu tiên {#which-file-wins}

Loader đọc mặc định global từ `$OMA_HOME/.agents/` (mặc định
`~/.oma/.agents/`), sau đó đi ngược lên từ thư mục hiện tại và dừng ở
thư mục `.agents/` của project gần nhất. Trong mỗi thư mục được chọn:

1. `oma-config.yaml` cung cấp các giá trị shared.
2. Một local file (`oma-config.local.yaml`) được merge lên kết quả shared.

Kết quả shared/local của project ghi đè kết quả shared/local của global.
Khi được đặt, `OMA_MODEL_PRESET` ghi đè `model_preset` sau tất cả các file layer.
Thứ tự đầy đủ, sơ đồ luồng và cách xử lý sự cố có trong
[Configuration loading](/docs/guide/oma-config-semantics#precedence-table).

Map được merge đệ quy. Array, scalar và `null` thay thế giá trị shared. Giữ cả hai local format là lỗi. Local file malformed là lỗi nghiêm trọng để private override không bị bỏ qua âm thầm.

Các project root ở cấp tổ tiên khác nhau không được merge. Một thư mục `.agents/` rỗng của project gần nhất
vẫn xác lập ranh giới đó. Bản cài `~/.agents/` đã ngừng dùng
chỉ là input cho migration và không được đọc như fallback của project. Mặc định global không
thay đổi danh tính hay phạm vi memory của project hiện tại.

## Các khóa cấp cao nhất {#top-level-keys}

Các khóa sau được runtime schema hiện tại hoặc consumer OMA được phát hành đọc. Khóa được đánh dấu sparse là một phần có chủ ý: bỏ qua giá trị lồng nhau để giữ code default.

`oma update` và `oma doctor` liệt kê mọi khóa không nhận diện được và mọi giá trị sai kiểu cùng tệp chứa nó. OMA bỏ qua dòng đó nên lỗi chính tả không gây tác động nào khác.

| Khóa | Kiểu hoặc giá trị được chấp nhận | Mặc định khi thiếu | Mục đích |
| --- | --- | --- | --- |
| `language` | string | `en` | Ngôn ngữ phản hồi được workflow và skill dùng. Install giữ giá trị hiện có hoặc khởi tạo từ ngôn ngữ hệ thống mà không hỏi. |
| `translation_voice` | `formal`, `balanced`, `interpreter` | `balanced` trong template được phát hành | Chọn giọng cho `oma-translation`. |
| `date_format` | `ISO`, `US`, `EU` | `ISO` trong template được phát hành; bỏ qua nghĩa là không có override rõ ràng | Tùy chọn định dạng ngày. |
| `timezone` | tên IANA | múi giờ hệ thống | Thời gian được dùng trong schedule và report. |
| `auto_update_cli` | boolean | `true` | Cập nhật CLI chạy nền: ở cuối `oma update`, và từ `oma hook` khi asset của project mới hơn CLI (chỉ CLI, nhiều nhất sáu giờ một lần); opt out bằng `false`. |
| `telemetry` | boolean | `false` | Opt in telemetry của vendor dùng trong install, update và link reconciliation. |
| `vendor_auto_update` | boolean | chưa đặt | Một công tắc cho trình tự cập nhật của mọi vendor CLI đã chọn: `false` ghi opt-out cập nhật của từng vendor, `true` gỡ các opt-out mà OMA đã ghi, còn khi không có key thì cài đặt cập nhật của vendor được giữ nguyên. Xem [ghi chú](/docs/guide/oma-config-semantics#notes) để biết key của từng vendor. |
| `model_preset` | string không rỗng | `auto` trong template mới | `auto`, một model preset built-in hoặc một key `providers.<name>`. `OMA_MODEL_PRESET` ghi đè trong một process. |
| `free` | `base_url`, `api_key_env`, `model` | chưa đặt | Cách viết cũ của `providers.free` (`model` ở đó là `default_model`); vẫn được đọc, và `oma update` chuyển nó. |
| `providers` | `docs`, `web`, `code_intelligence`, `code_intelligence_guard`, `semantic_memory`; các section credential `brave`, `exa`, `honcho`; mọi `<name>` khác → object LLM provider | `context7`, `native`, `oma-code`, `block`, `agentmemory`; không có credential hay LLM provider | Chọn provider documentation, search, code-intelligence và semantic-memory, giữ tham chiếu credential của chúng, và khai báo endpoint LLM mà agent có thể được định tuyến qua. Xem [Providers](#providers). |
| `brave`, `exa`, `honcho` | như dưới `providers` | chưa đặt | Cách viết cấp cao nhất cũ của `providers.brave`, `providers.exa` và `providers.honcho`; vẫn được đọc, và `oma update` chuyển chúng. |
| `agents` | agent ID → `model`, tùy chọn `effort`, `thinking`, `memory`; `default` → `cli`, `effort`, `thinking`, `memory` | preset resolution; `default.cli` fallback về `claude` (`codex` cho route provider) | Override theo agent được áp dụng lên preset đã chọn. `effort` là `none`, `low`, `medium`, `high` hoặc `xhigh`; `memory` là `user`, `project` hoặc `local`. `agents.default` điền các field đó cho mọi role không tự đặt, và `cli` của nó (một trong `claude`, `codex`, `cursor`, `antigravity`, `qwen`, `grok`, `kimi`, `kiro`, `opencode`, `pi`) chỉ được `oma agent spawn` đọc và là vendor được dùng khi không có gì khác chọn: runtime không phát hiện được dưới `auto`, hoặc route provider sau `--vendor`, `OMA_RUNTIME_VENDOR` và runtime đã phát hiện. Model dạng `<provider>/<model-id>` định tuyến role qua LLM provider đó. |
| `models` | model slug → CLI mapping | chưa đặt | Định nghĩa model inline cho vendor CLI được hỗ trợ. `cli_model` và `supports.native_dispatch_from` chỉ được `oma agent spawn` đọc. |
| `custom_presets`, `agents.orchestrator` | bất kỳ | bị bỏ qua | Đã gỡ bỏ. Không key nào được đọc; file vẫn còn key vẫn parse như trước, và `oma doctor` nêu tên key đó. Dùng `auto` hoặc một `model_preset` built-in và đặt phần khác biệt vào `agents.<id>`. |
| `serena`, `serena_reaper` | bất kỳ | bị bỏ qua | Đã gỡ bỏ. Không key nào được đọc; file vẫn còn key vẫn parse như trước, và `oma doctor` nêu tên key đó. |
| `vendors` | `string[]` gồm vendor ID được chọn | khi thiếu: `oma link` dùng mọi vendor có thể link, `oma update` dùng các vendor đã có thư mục trong project | Chọn vendor integration mà `oma install` và `oma update` project. Capability map cho dispatch nằm trong managed orchestration config; xem [Vendor selection và dispatch metadata](#vendor-selection-and-dispatch-metadata). |
| `default_cli` | vendor ID | chưa đặt | Cách viết cũ của `agents.default.cli`; vẫn được đọc, và `oma update` chuyển nó. |
| `session.quota_cap` | `tokens`, `spawn_count`, `per_vendor: map<string, integer>` | mỗi dimension bị bỏ qua là không giới hạn | Token usage đã ghi và giới hạn spawn được kiểm tra trước `oma agent spawn` tiếp theo; native subagent và Orca worker không được tính. Xem [Session quota caps](#session-quota-caps). |
| `diagnostic_feedback` | `enabled`, `host_diagnostics`, `timeout_ms` | tự động với terminal host được hỗ trợ, `false`, `3000` | So sánh diagnostic của `oma-code` trước và sau các lần sửa file native và lệnh shell; xem [Diagnostic feedback](#diagnostic-feedback). |
| `docs` | `auto_verify`, `check_urls`, `exclude`, `i18n` | `false`, `true`, `[]`, các thư mục Docusaurus trong `web/` | Hành vi và phạm vi loại trừ khi scan của `oma docs verify`. `i18n` cho `oma docs i18n` và `oma docs lint` biết tài liệu và bản dịch nằm ở đâu, ví dụ `{ locales: [ko], paths: { docs/en: "docs/{lang}", README.md: "README.{lang}.md" } }`. |
| `mcp.devtools_browsers` | `aside`, `chrome`, `ego`, `firefox` hoặc `[]` | chưa đặt = giữ nguyên setup hiện có | Chọn Browser DevTools MCP khi reconciliation. List rỗng rõ ràng sẽ xóa browser entry đã chọn. |
| `video` | sparse map do skill sở hữu | skill default; xem [Tạo video](/docs/guide/video-generation) | Routing video, thứ tự provider, output, chi phí, limit và thiết lập refresh HyperFrames. |
| `image` | sparse map do skill sở hữu | skill default; xem [Tạo hình ảnh](/docs/guide/image-generation) | Thiết lập vendor hình ảnh, kích thước, chất lượng, output, so sánh và chi phí. |
| `voice` | `backend`, `notification_profile`, `asset_profile`, `output_dir`, `auto_notify_after_sec`, `max_tts_chars`, `max_stt_minutes` | `backend: auto`; các key khác: skill default; xem [Workflow nội dung và nghiên cứu](/docs/guide/content-and-research#generate-speech-or-transcribe-audio) | Speech backend (`auto`, `voicebox`, `voicestudio`; narration của `oma video` cũng dùng thiết lập này), profile, output và thiết lập độ dài. |
| `hwp` | `format`, `version.*`, `output.*` | skill default; xem [Workflow nội dung và nghiên cứu](/docs/guide/content-and-research#extract-hwp-family-documents) | Định dạng Kordoc, kênh version và vị trí output. |
| `pdf` | `format`, `image_output`, `image_format`, `use_struct_tree`, `ocr.*`, `output.*` | skill default; xem [Workflow nội dung và nghiên cứu](/docs/guide/content-and-research#extract-pdf-content) | Thiết lập trích xuất PDF, OCR, image và overwrite. |
| `scholar` | `base_url` | skill default; xem [Workflow nội dung và nghiên cứu](/docs/guide/content-and-research#search-and-validate-scholarly-material) | Host endpoint Knows; protocol shape do skill sở hữu. |
| `diagram` | *(đã ngừng dùng)* | — | Đã ngừng dùng: agent tự tải `archify` như một upstream skill (xem [Diagram Engine](/docs/guide/diagram-engine)). Các key hiện có bị bỏ qua. |
| `market` | `path`, `python`, `save_dir` | skill default; xem [Nghiên cứu thị trường](/docs/guide/market-research) | Pin engine last30days, interpreter và vị trí kết quả. Các khóa đã ngừng `managed`, `channel` và `check_interval_min` bị bỏ qua kèm thông báo, và `oma update` xóa chúng. |

Template được phát hành cũng có các block do consumer sở hữu. Các khóa và mặc định hiện tại:

| Block | Các khóa consumer đọc | Mặc định | Tác dụng |
|---|---|---|---|
| `memory.gc` | `keep_sessions`, `max_age_days` | giữ 100 session; dọn run artifact cũ hơn 50 ngày; `0` tắt age pruning | Mặc định cho `oma memory gc`; command flag ghi đè. `keep_sessions` cũng quyết định những bản sao tệp bàn giao và ảnh chụp cây làm việc nào được giữ lại; lượt chạy gốc không có thư mục session nên tính theo các session gần nhất. |
| `refactor_guard` | `enabled`, `max_lines` | `false`, `500` | Opt in stop-hook line-budget guard và đặt code budget theo file. |
| `role_guard` | `enabled` | `true` | Trong Claude Code và Codex, không cho các role chỉ review hoặc nghiên cứu (`qa-reviewer`, `design-reviewer`, `judge`, `research-explorer`) sửa dự án, và không cho role nào sửa `.agents/`. Hãy tắt khi agent của bạn phát triển nội dung trong `.agents/`. |
| `scm` | `conventional_commits`, `branching_strategy`, `require_pr_for_default_branch`, `co_author.*`, `forbidden_patterns`, `allowed_exceptions` | template được phát hành bật conventional commit và PR protection, cùng identity và filename list của template | Điều khiển SCM skill, commit hook và secret-pattern guard. Thay identity trong template bằng thông tin của bạn trước khi bật co-author trailer. |

Các block này được chấp nhận qua configuration passthrough và được feature hoặc workflow tương ứng diễn giải.

## Các object lồng nhau chính xác {#exact-nested-objects}

### Providers {#providers}

`providers` chọn một provider cho mỗi capability:

| Khóa | Giá trị được chấp nhận | Mặc định |
| --- | --- | --- |
| `docs` | `context7` | `context7` |
| `web` | search provider ID (chữ thường, chữ số, `_`, `-`), chẳng hạn `native` hoặc `brave` | `native` |
| `code_intelligence` | `oma-code`, `gortex`, `serena` | `oma-code` |
| `code_intelligence_guard` | `block`, `off` | `block` |
| `semantic_memory` | `agentmemory`, `honcho`, `none` | `agentmemory` |

Ba khóa dành riêng giữ section credential hoặc kết nối của một selector: `providers.brave` và `providers.exa` (`api_key_env` hoặc `api_key_vault`) cho `web`, và `providers.honcho` cho `semantic_memory` (xem [Semantic memory Honcho](#honcho-semantic-memory)). Cách viết cấp cao nhất cũ của chúng vẫn được đọc.

Mọi khóa khác dưới `providers` là một **LLM provider**: endpoint tương thích OpenAI hoặc Anthropic mà `oma agent spawn` có thể định tuyến CLI của child qua đó thay vì tài khoản riêng của CLI. Giá trị là một object:

| Field | Giá trị được chấp nhận | Bắt buộc | Mục đích |
| --- | --- | --- | --- |
| `base_url` | URL HTTP(S) tuyệt đối, không có credential, query hay fragment; `/v1` được nối thêm khi thiếu | có | Endpoint. |
| `api_key_env` | tên biến môi trường | có (trừ `free`, mặc định `FREELLM_API_KEY`) | Nơi đọc key; file không bao giờ giữ key. `base_url` cũng chỉ tùy chọn với `free` (`http://127.0.0.1:31415/v1`). |
| `transport` | `chat_completions` (mặc định), `responses`, `anthropic_messages`, `multi` | không | Wire protocol mà endpoint nói. Nó chọn CLI của child: `chat_completions` → Codex hoặc Qwen, `responses` → Codex, `anthropic_messages` → Claude, `multi` (gateway phục vụ cả ba) → Codex, Claude hoặc Qwen. |
| `default_model` | model ID | khi provider được dùng làm `model_preset` | Model mà mọi role dùng dưới `model_preset: <name>`. |

```yaml
providers:
  code_intelligence: oma-code
  exaone:
    base_url: https://api.exaone.ai/v1
    api_key_env: EXAONE_API_KEY
    transport: chat_completions
    default_model: k-exaone_v2.5
agents:
  default: { effort: medium }
  backend: { model: exaone/k-exaone_v2.5 }
```

`free` là provider built-in cho gateway FreeLLMAPI cục bộ: mọi field đều có mặc định, `FREELLM_BASE_URL` và `FREELLM_MODEL` ghi đè file, và khối `free:` cấp cao nhất cũ vẫn được đọc (`model` của nó là `default_model` ở đây); xem [LLM provider tùy chỉnh](/docs/guide/per-agent-models#custom-llm-providers).

`code_intelligence_guard` điều khiển guard tìm kiếm PreToolUse. Các lệnh tìm kiếm native chỉ nằm trong mục loại trừ provider đã xác nhận hoặc ở path ngoài project được cho phép mà không cần bypass. Guard coi các path bị git ignore là mục loại trừ; nó không suy ra dependency từ tên thư mục.

### Semantic memory Honcho {#honcho-semantic-memory}

Map `providers.honcho` (khóa cấp cao nhất `honcho` cũ, vẫn được đọc) được xác thực bởi `HonchoConfigSchema`. Tên khóa và hành vi runtime hiệu lực:

| Khóa | Hình dạng | Mặc định hoặc ràng buộc hiệu lực |
|---|---|---|
| `base_url` | URL string | `https://api.honcho.dev`; bắt buộc HTTPS trừ loopback HTTP. Credential, query string và fragment bị từ chối. |
| `workspace_id` | 1–128 chữ cái, chữ số, `_` hoặc `-` | Bắt buộc khi provider khởi động. Interactive installer seed `oma` nếu chưa có giá trị đã lưu. |
| `project_id` | string đã trim, dài 1–128 ký tự | Bỏ qua nghĩa là OMA project root hiện tại. |
| `api_key_env` | tên biến môi trường | `HONCHO_API_KEY`. Endpoint không phải loopback cần biến này hoặc `api_key_vault`. |
| `api_key_vault` | vault key name (`A-Z`, `a-z`, chữ số, `.`, `_`, `-`; dài 1–64 ký tự) | Bỏ qua nghĩa là không tra vault. Nếu có cả hai credential reference, giá trị môi trường được dùng trước. |
| `timeout_ms` | integer `100`–`30000` | `5000` millisecond. Cùng deadline áp dụng cho status hoặc memory request. |
| `max_results` | integer `1`–`50` | `8` kết quả recall. |
| `max_tokens` | integer `128`–`16000` | `2000` UTF-8 byte cho nội dung recall và context được suy ra. |
| `recall_mode` | `messages` hoặc `hybrid` | Installer ghi `messages` cho lựa chọn mới. Bỏ qua sẽ bật representation request của provider cùng message recall. |

Ví dụ, remote workspace có thể dùng secret reference mà không đặt secret trong YAML:

```yaml
providers:
  semantic_memory: honcho
honcho:
  base_url: https://honcho.example.com
  workspace_id: team
  project_id: product-docs
  api_key_vault: honcho-team
  timeout_ms: 5000
  max_results: 8
  max_tokens: 2000
  recall_mode: messages
```

Installer dùng `http://127.0.0.1:8000` làm URL ban đầu khi thiết lập Honcho tương tác hoặc không tương tác mà chưa có URL đã lưu. Installer seed đó tách biệt với runtime fallback của provider ở trên. Sau khi chọn provider, dùng `oma memory status`; workspace hoặc credential bị thiếu sẽ được báo là unavailable thay vì âm thầm chuyển sang memory provider khác.

### Session quota caps {#session-quota-caps}

`session.quota_cap` là partial map. Nó chỉ tính các lần chạy `oma agent spawn`: native subagent và Orca worker không được tính hay giới hạn. Mọi trường đều tùy chọn; trường bỏ qua giữ dimension đó không giới hạn. Giá trị phải là non-negative integer viết không có dấu phân cách `_` (YAML đọc `2_000_000` thành string, khiến dimension đó không bị giới hạn). `per_vendor` map dispatch vendor ID như `claude`, `codex` hoặc `antigravity` tới token budget:

```yaml
session:
  quota_cap:
    tokens: 2000000
    spawn_count: 30
    per_vendor:
      claude: 1500000
      codex: 500000
```

Trước một spawn, OMA kiểm tra `spawn_count`, tổng `tokens` và `per_vendor` theo thứ tự đó. Limit đạt khi usage lớn hơn hoặc bằng nó; OMA chặn spawn tiếp theo và báo dimension thắng.

OMA giữ một ước lượng input-token khi run bắt đầu. Khi có transcript native được hỗ trợ sau run, usage input, cache và output đã ghi thay ước lượng đó mà không tính thêm một spawn. Nếu không, bản ghi vẫn được ước lượng rõ từ độ dài prompt. Usage của root session đã quan sát được đánh dấu partial khi native subagent nằm ngoài phạm vi capture. Vì vậy token cap phụ thuộc vào quan sát có được; chúng không ngắt child đang chạy và không bảo đảm giới hạn billing. `spawn_count` là giới hạn dễ dự đoán nhất.

### Ngân sách thực thi session {#session-execution-budget}

Đặt `session.execution` để giới hạn thời gian đã trôi cho dispatch CLI do OMA quản lý và verification (`oma agent spawn` và các lệnh bên dưới; native subagent và Orca worker không bị giới hạn). Dùng một `timeout_seconds` dương hoặc `deadline` ISO 8601 có timezone:

```yaml
session:
  execution:
    timeout_seconds: 1800
```

Các lệnh `oma agent spawn`, `review`, `resume`, `begin` và `verify` nhận `--timeout-seconds` hoặc `--deadline`. Chuẩn bị, thực thi, retry và các check dùng chung một deadline tuyệt đối. Deadline được cấu hình, kế thừa hoặc đã lưu sớm nhất thắng; retry và resume không đặt lại đồng hồ. Bỏ `session.execution` và cả hai flag để để dimension này không giới hạn, trừ khi parent đã cung cấp deadline.

Lịch sử thực thi được giữ dưới `.agents/state/executions/`. Hủy hoặc timeout chặn thực thi tiếp theo trong session đó và ghi lý do dừng. Các điều khiển này bao quát process được khởi động qua đường CLI được quản lý. Agent native của vendor và job shell tùy ý cần cơ chế hủy của host; giới hạn CPU, RAM và storage cần hỗ trợ của provider.

CLI child được quản lý kế thừa `OMA_EXECUTION_DEADLINE`, `OMA_EXECUTION_STATE` và `OMA_EXECUTION_ID`. Path trạng thái và execution ID tạo một tham chiếu kế thừa đã gắn; ledger lạ, sai dạng hoặc không khớp bị từ chối trước khi ghi. Khi bọc một child OMA, hãy chuyển tiếp toàn bộ environment được kế thừa. Đặt các biến này không thêm việc thực thi deadline cho một chương trình không liên quan.

Khi hủy, OMA dừng nhận thêm và cố kết thúc có giới hạn phần tính toán mà nó sở hữu. Nó giữ log, kết quả, worktree và metadata tài nguyên đã đăng ký. Xóa artifact hoặc tài nguyên bên ngoài cần một yêu cầu hoặc chính sách retention rõ ràng. Việc kết thúc không thành công vẫn được nhìn thấy thay vì được báo là đã dọn sạch.

### Diagnostic feedback {#diagnostic-feedback}

Với terminal host được hỗ trợ, sau một lần sửa file native và sau một lệnh shell đã thay đổi mã nguồn, OMA hỏi `oma-code` xem error và warning nào là mới rồi đưa chúng vào phản hồi tool tiếp theo. Việc này áp dụng cho TypeScript, JavaScript, Python và Dart khi `oma-code` là code-intelligence provider hiệu lực (mặc định khi không chỉ định provider). OMA không bao giờ chạy build.

```yaml
diagnostic_feedback:
  enabled: true
  host_diagnostics: false
  timeout_ms: 3000
```

Đặt `enabled: false` để tắt phản hồi này. Đặt `host_diagnostics: true` khi host đã cung cấp diagnostic của lần sửa; Cursor và Antigravity được bỏ qua tự động. Override theo project tuân theo các layer cấu hình thông thường. Environment override là `OMA_DIAGNOSTIC_FEEDBACK`, `OMA_HOST_DIAGNOSTICS` và `OMA_DIAGNOSTIC_FEEDBACK_TIMEOUT_MS`.

Sau một lệnh shell, OMA tìm các file mã nguồn đã thay đổi kể từ lệnh trước đó, dù do `sed -i`, một script, trình định dạng, `git checkout` hay người khác làm việc trong cùng thư mục. Lần kiểm tra này tốn một lệnh `git status`, và khi không có gì thay đổi thì không hỏi thêm gì. Nó cần một kho Git và bỏ qua các thư mục có tên bắt đầu bằng dấu chấm. Khi Git chạy lâu hơn một phần sáu của `timeout_ms` (mặc định nửa giây), sẽ không có lần kiểm tra nào khác trong mười phút. OMA giữ các bản văn bản trước đó bên ngoài dự án, trong `~/.oma/u/<profile>/diagnostic-feedback/`, và xóa chúng một ngày sau phiên làm việc. Một số host không gọi hook sau lệnh thất bại; ở đó agent sẽ biết về thay đổi của mình sau lệnh tiếp theo.

Timeout bao quát mỗi hook hoàn chỉnh trước hoặc sau một công cụ và bị giới hạn 100–10.000 millisecond. Provider chậm có thể dùng timeout lớn hơn. Tra cứu thất bại hoặc hết giờ bỏ qua phản hồi và bắt đầu cooldown ngắn; nó không tính là kết quả diagnostic sạch. Baseline pre-edit thiếu hoặc cũ cũng bỏ qua phản hồi. OMA kiểm tra tối đa ba file sau một lần sửa và 50 file sau một lệnh shell, đồng thời báo tối đa tám error hoặc warning mới.

### Vendor selection và dispatch metadata {#vendor-selection-and-dispatch-metadata}

Trong `.agents/oma-config.yaml` do người dùng sở hữu, `vendors` là list integration ID được chọn:

```yaml
vendors:
  - claude
  - codex
  - pi
```

Một list chọn đúng các vendor đó, còn `vendors: []` không chọn vendor nào. Khi không có khóa `vendors`, `oma link` nhắm tới mọi vendor trong linkable-vendor registry của OMA, còn `oma update` chỉ nhắm tới các vendor đã có thư mục trong project. List điều khiển projection khi install/update; nó không phải capability map theo vendor.

Managed `.agents/skills/oma-orchestration/config/cli-config.yaml` chứa capability map đó. Mỗi entry `vendors.<id>` hỗ trợ:

| Trường | Hình dạng | Cách dùng |
|---|---|---|
| `command` | executable string | Binary cần chạy. |
| `subcommand` | string | Subcommand chèn trước option, chẳng hạn `codex exec`. |
| `prompt_flag` | string, hoặc `none`/`null` để tắt | Flag đi cùng prompt; dùng positional prompt khi tắt. |
| `auto_approve_flag` | string | Vendor permission-bypass flag cho writable run. Bị suppress ở read-only mode và không bao giờ được `oma agent review` dùng. |
| `read_only_flag` | string | Vendor read-only flag, được `oma agent spawn --read-only` dùng. Nếu thiếu, builder dùng các tùy chọn có sẵn cho `claude`, `codex`, `grok`, `pi` và `qwen`; mọi vendor khác sẽ từ chối khởi chạy. |
| `edit_only_flag` | string | Vendor flag chỉ phê duyệt việc sửa file, được `--edit-only` dùng. Nếu thiếu, builder dùng chế độ có sẵn; vendor không có chế độ đó sẽ từ chối khởi chạy. Flag phê duyệt mọi tool bị từ chối. |
| `output_format_flag` | string | Flag chọn output machine-readable. |
| `output_format` | string | Giá trị đi cùng `output_format_flag`. |
| `model_flag` | string | Flag đi cùng `default_model`. |
| `default_model` | string | Model dùng khi resolved plan không cung cấp model. |
| `isolation_env` | chuỗi `NAME=value` | Environment assignment tùy chọn; unsafe loader/interpreter key bị từ chối và `$$` được mở rộng thành process ID hiện tại. |
| `isolation_flags` | chuỗi argument kiểu shell | Isolation argument bổ sung, được tách thành token argv. |

Capability file được quản lý sẽ được OMA update tạo lại. Hãy sửa các khóa `agents` và `models` do người dùng sở hữu để chọn model; chỉ dùng capability map này khi bảo trì managed orchestration data hoặc debug vendor adapter. Object `vendors.pi` có comment trong template cũ là fallback metadata và không thay thế selected-vendor list hay managed dispatch registry.

## Các thay đổi thường gặp {#common-changes}

Chọn fixed preset cho project nhưng giữ personal override ở local.

**Shared file** (được commit):

```yaml
# .agents/oma-config.yaml
language: en
model_preset: mixed
```

**Local overlay** (bị Git ignore):

```yaml
# .agents/oma-config.local.yaml
agents:
  backend:
    model: openai/gpt-6.1-terra
    effort: high
```

Chọn rõ code-intelligence và memory provider:

```yaml
providers:
  code_intelligence: oma-code
  code_intelligence_guard: block   # off → advisory primer only, no tool denial
  semantic_memory: none
```

Giữ nguyên browser config khi update hoặc chủ động xóa:

```yaml
# Omit mcp.devtools_browsers to leave existing browser entries unchanged.
mcp:
  devtools_browsers: []
```

## Quy tắc cập nhật và sở hữu {#update-and-ownership-rules}

`.agents/oma-config.yaml` do người dùng sở hữu. `oma update` giữ nội dung hiện có và có thể thêm các top-level template key mới dưới marker `# Added by oma update`. `oma update --force` có thể thay thế user configuration và MCP configuration; chỉ dùng khi chủ động muốn reset các tùy chỉnh đó. Stack directory được giữ lại. Local overlay file vẫn là nơi riêng tư cho giá trị theo máy.

Không đặt API key trong file này. Dùng trường `api_key_env` hoặc `api_key_vault`, giữ credential thực tế trong secret store hoặc environment được tham chiếu.

Để biết chi tiết model resolution, xem [Cấu hình model theo agent](/docs/guide/per-agent-models). Để biết semantics và failure behavior của layer, xem [Ngữ nghĩa oma-config](/docs/guide/oma-config-semantics).
