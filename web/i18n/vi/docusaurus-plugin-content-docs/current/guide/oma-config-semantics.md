---
title: "Hướng dẫn: Ngữ nghĩa oma-config.yaml"
sidebar_label: Tải cấu hình
description: Cách OMA nạp cấu hình YAML toàn cục và của dự án, sau đó áp dụng thiết lập cục bộ.
---

## Tổng quan {#overview}

OMA đọc giá trị mặc định global từ `$OMA_HOME/.agents/` (mặc định `~/.oma/.agents/`),
rồi overlay thư mục `.agents/` của project gần nhất tìm thấy phía trên thư mục làm việc.
Mỗi scope có thể có các layer sau:

- **Shared**: `oma-config.yaml`.
- **Local**: `oma-config.local.yaml`.

Thiết lập shared và local của project override thiết lập global. Các project root
ở thư mục tổ tiên khác nhau không bao giờ được merge; một `.agents/` gần nhất dù rỗng vẫn là ranh giới
project. Giá trị mặc định global không thay đổi danh tính của project. Xem
[Configuration reference](/docs/guide/configuration-reference) để biết key và giá trị mặc định được hỗ trợ.

## Luồng phân giải {#resolution-flow}

OMA chạy cùng các bước cho scope global và scope project gần nhất, rồi merge hai kết quả:

```mermaid
flowchart TD
  global["Global shared YAML"] --> globalLocal["Global local YAML"]
  globalLocal --> project["Nearest project shared YAML"]
  project --> projectLocal["Project local YAML"]
  projectLocal --> envPreset["OMA_MODEL_PRESET"]
  envPreset --> effective(["Effective configuration"])
```

Khi không tìm thấy `.agents/` của project, hoặc khi quá trình đi ngược chạm tới chính thư mục `.agents/` global, chỉ kết quả global được dùng.

## Bảng ưu tiên {#precedence-table}

Hàng sau thắng hàng trước. Map thường merge đệ quy; array, scalar và `null` thay thế giá trị trước đó.

| Thứ tự | Layer | Quy tắc |
|:-----:|-------|------|
| 1 | `oma-config.yaml` global| OMA đọc cấu hình dùng chung từ `.agents/oma-config.yaml`. |
| 2 | `oma-config.local.yaml` global| File cục bộ không hợp lệ sẽ làm dừng quá trình nạp cấu hình. |
| 3 | `oma-config.yaml` của project | `.agents/` của project gần nhất, tại hoặc phía trên thư mục làm việc. |
| 4 | `oma-config.local.yaml` của project| File cục bộ không hợp lệ sẽ làm dừng quá trình nạp cấu hình. |
| 5 | `OMA_MODEL_PRESET` | Giá trị không rỗng thay thế `model_preset` cho process đó. Giá trị rỗng là lỗi. |

:::tip[Nên sửa file nào?]
OMA đọc cấu hình dùng chung từ `.agents/oma-config.yaml`. Trong mỗi phạm vi, thiết lập trong `oma-config.local.yaml` được ưu tiên hơn `oma-config.yaml`. `oma doctor --profile` liệt kê các file nó đã load trong mục **Configuration sources**.
:::

Với override local của project, chỉ đặt leaf đã thay đổi trong file local. Ví dụ, giữ lựa chọn model local ngoài file shared:

```yaml
# .agents/oma-config.local.yaml
model_preset: claude
agents:
  backend:
    model: anthropic/claude-sonnet-5-6
```

Chạy command từ project để chọn thư mục `.agents/` gần nhất. File local malformed sẽ fail rõ ràng; sửa hoặc xóa trước khi retry.

## Kiểm tra cấu hình {#check-your-configuration}

```bash
oma doctor --profile                           # loaded files, resolved preset, per-role model and CLI
```

Chạy `oma update` để chuyển cấu hình CUE cũ. OMA sao lưu file gốc và chuyển các thiết lập đã chỉnh sửa nếu có sẵn `cue`. Nếu chuyển đổi thất bại, OMA giữ lại file cũ. Hãy chuyển các thiết lập sang file YAML dùng chung hoặc cục bộ tương ứng.

| Triệu chứng hoặc thông báo | Nguyên nhân | Cách sửa |
|--------------------|-------|-----|
| `OMA_MODEL_PRESET must be non-empty` | Biến được export nhưng rỗng | `unset OMA_MODEL_PRESET` |
| `Unknown model_preset "..."` | Gõ sai, hoặc tên được định nghĩa dưới key `custom_presets` đã bị gỡ bỏ | Dùng preset có tên trong thông báo lỗi |
| `Legacy preset name "..." is no longer valid` | Key từ trước khi đổi tên, như `claude-only` | Đổi tên theo thông báo, hoặc chạy `oma update` |
| `[model-registry] User inline model "..." failed validation` | Entry `models:` thiếu hoặc không hợp lệ | Xem [Inline model slug](/docs/guide/per-agent-models#inlining-model-slugs) |

## Giá trị mặc định {#default-values}

| Key | Mặc định | Khi áp dụng |
|-----|---------|--------------|
| `auto_update_cli` | `true` | Cả hai file vắng hoặc thiếu key |
| `telemetry` | `false` | Cả hai file vắng hoặc thiếu key |
| `vendor_auto_update` | chưa đặt | Cả hai file vắng hoặc thiếu key; khi đó cài đặt cập nhật của vendor được giữ nguyên |
| `language` | `en` | Cả hai file vắng hoặc thiếu key |
| `model_preset` | Bắt buộc | Template project đã ship dùng `auto`; schema yêu cầu giá trị không rỗng. |
| `translation_voice` | `balanced` | Cả hai file vắng hoặc thiếu key |
| `timezone` | Múi giờ hệ thống | Cả hai file vắng hoặc thiếu key |

## Lý do thứ tự đọc {#read-order-rationale}

Sửa `~/.oma/.agents/oma-config.yaml` (khi đặt `OMA_HOME`: `<OMA_HOME>/.agents/oma-config.yaml`)
cho giá trị mặc định cấp user. File shared/local của project override các giá trị mặc định đó
mà không kế thừa các project tổ tiên không liên quan. Lựa chọn `none` của project
cho semantic memory override lựa chọn AgentMemory global.

## Ghi chú {#notes}

- `language` trong `oma-config.yaml` điều khiển ngôn ngữ phản hồi của agent. Khi cài đặt lại, giá trị đã lưu được giữ nguyên ở cả chế độ tương tác và tự động. Lần cài đặt mới đọc `LC_ALL`, `LC_MESSAGES`, rồi đến `LANG`, và dùng locale runtime nếu không có biến nào được đặt. Hậu tố vùng, chữ viết và bảng mã được ánh xạ về ngôn ngữ gốc được hỗ trợ; các locale không hỗ trợ, `C` và `POSIX` dùng `en`. Không có câu hỏi chọn ngôn ngữ. Cảnh báo khi cài đặt hoặc cập nhật dùng locale hệ thống (`$LANG`).
- `auto_update_cli` dùng override của project trước giá trị mặc định global, và mặc định bật khi không scope nào đặt nó.
- `telemetry` (mặc định `false`) ánh xạ tới opt-out riêng của từng vendor, được `oma install` / `oma update` / `oma link` ghi ra: Claude dùng `DISABLE_TELEMETRY` và `CLAUDE_CODE_DISABLE_FEEDBACK_SURVEY`; Gemini/Qwen dùng `privacy.usageStatisticsEnabled`; Codex dùng `analytics.enabled` và `feedback.enabled`; Grok dùng `[features] telemetry`; Antigravity (agy) dùng `enableTelemetry` trong `~/.gemini/antigravity-cli/settings.json`. Đặt `telemetry: true` để opt in lại bằng cách bỏ opt-out của oma cho vendor đó.
- `vendor_auto_update` mặc định chưa đặt, và khi đó oma giữ nguyên cài đặt cập nhật của từng vendor. `false` khiến `oma install` / `oma update` / `oma link` ghi opt-out cập nhật riêng của vendor: Claude `env.DISABLE_AUTOUPDATER`, Codex `check_for_update_on_startup` và Qwen `general.enableAutoUpdate` trong config của project; Grok `[cli] auto_update`, Kiro `app.disableAutoupdates`, opencode `update`, Kilo `autoupdate`, Kimi `[upgrade] auto_install` và Copilot `autoUpdate` trong config người dùng của từng CLI, khi CLI đó đã tạo thư mục config. `true` gỡ các opt-out mà oma đã ghi. Antigravity, Cursor, pi, Command Code, ZCode và Hermes không có opt-out trong file config nên không bị thay đổi.
- `diagram` đã ngừng dùng và bị bỏ qua: `archify` và `stack-diagram` giờ được resolve trực tiếp như các upstream agent skill, không có lệnh CLI riêng và không có phần cấu hình. Xem [Diagram Engine](/docs/guide/diagram-engine).
- `video.hyperframes.check_interval_min` giới hạn tần suất check latest-version cho HyperFrames toolchain và heygen-com/hyperframes theo từng run (`oma video compose`, `oma update`).
- `market` (`path|python|save_dir`) cấu hình engine `last30days` đã cài phía sau `oma market`; `managed|channel|check_interval_min` đã lỗi thời và bị bỏ qua. Xem [Market Research](/docs/guide/market-research).
- Typed runtime schema bao phủ `providers`, `free`, `agents`, `models`, `vendors`, `session`, `docs` và các sparse skill section. Template đã ship cũng có block thuộc consumer như `scm`, `memory` và `mcp`; consumer của block đó sở hữu nested key. Không suy ra key chỉ từ danh sách này; dùng [Configuration reference](/docs/guide/configuration-reference) và feature guide tương ứng.
- Sửa trực tiếp `oma-config.yaml` là an toàn. `oma install` và `oma update` dùng thay thế field ở mức regex, giữ các key user đã sửa mà chúng không quản lý, như override `agents:` tùy biến và `session.quota_cap`.
- `oma update` còn thêm top-level key mà template đã ship có nhưng file của bạn thiếu, dùng template default và marker `# Added by oma update`. Key đã có không bao giờ bị sửa, nội dung hiện tại vẫn byte-identical. Key bạn cố ý xóa sẽ xuất hiện lại với default; hãy đặt giá trị rõ ràng thay vì xóa để opt out.
