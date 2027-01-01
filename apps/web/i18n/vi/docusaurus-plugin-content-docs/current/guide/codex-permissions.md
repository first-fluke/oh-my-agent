---
title: "Hướng dẫn: Quyền của Codex"
sidebar_label: Quyền của Codex
description: Vì sao agent không lưu được báo cáo trong phiên Codex do bạn tự khởi động, thiết lập nào cho phép việc đó và thiết lập đó còn thay đổi những gì.
---

# Hướng dẫn: Quyền của Codex

Agent ghi báo cáo vào `.agents/results`, còn ghi chú và khóa vào `.agents/state`. Codex giữ `.agents` ở chế độ chỉ đọc. Trong phiên Codex do bạn tự khởi động, chỉ một thiết lập trong cấu hình Codex của chính bạn mới mở hai thư mục này. oh-my-agent không ghi thiết lập đó, vì nó cho Codex thêm quyền trong mọi project.

Agent do oh-my-agent khởi động, ví dụ bằng `oma agent spawn`, không cần thiết lập nào: oh-my-agent mở hai thư mục cho từng agent.

---

## Codex bảo vệ những gì

Trong project mà bạn tin cậy, agent có thể thay đổi project và các thư mục tạm, còn lệnh của agent không có mạng. `.agents`, `.codex`, `.git` và `.aws` vẫn ở chế độ chỉ đọc cùng toàn bộ nội dung bên trong. Tài liệu Codex mô tả điều này ở mục [Protected paths in writable roots](https://learn.chatgpt.com/docs/agent-approvals-security#protected-paths-in-writable-roots).

Khi chưa có thiết lập, việc agent lưu báo cáo diễn ra như sau:

| Phiên Codex | Kết quả |
|:------------|:--------|
| Tương tác | Codex hỏi bạn trước khi agent sửa một file ở đó. Lệnh shell ghi vào đó bị từ chối |
| Không hỏi: `codex exec` hoặc `approval_policy = "never"` | Việc ghi thất bại, và báo cáo chỉ nằm trong câu trả lời của agent |

---

## Thiết lập

Thêm các dòng này vào `~/.codex/config.toml`, hoặc vào `$CODEX_HOME/config.toml` nếu bạn đặt `CODEX_HOME`. `default_permissions` phải nằm phía trên `[table]` đầu tiên của file.

```toml
default_permissions = "oma"

[permissions.oma]
extends = ":workspace"

[permissions.oma.filesystem.":workspace_roots"]
".agents/results" = "write"
".agents/state" = "write"
```

Từ phiên tiếp theo, agent ghi vào hai thư mục mà không cần hỏi. Phần còn lại của `.agents` vẫn chỉ đọc, và `.codex`, `.git`, `.aws` cũng vậy. Lệnh vẫn không có mạng.

Các dòng này là một [permission profile](https://learn.chatgpt.com/docs/permissions). Codex ghi rõ profile đang ở giai đoạn beta: chúng có thể thay đổi.

---

## Thiết lập còn thay đổi những gì

Thiết lập có hiệu lực trong mọi project, không chỉ trong project dùng oh-my-agent:

- **Project mà bạn chưa quyết định có tin cậy hay không.** Khi chưa có thiết lập, Codex giữ project đó ở chế độ chỉ đọc. Khi có thiết lập, agent có thể thay đổi toàn bộ project và các thư mục tạm, trừ các thư mục được bảo vệ. Codex tương tác hỏi trước xem bạn có tin cậy thư mục không. `codex exec` không hỏi.
- **Project mà bạn đánh dấu `trust_level = "untrusted"`.** Codex vẫn hỏi trước mỗi lệnh. Lệnh được bạn cho phép khi đó cũng có thể ghi vào hai thư mục này.
- **Các thiết lập sandbox cũ của bạn.** Codex dùng profile hoặc các thiết lập cũ, không bao giờ dùng cả hai. Hãy xóa `sandbox_mode` và `[sandbox_workspace_write]` khỏi file của bạn, rồi chuyển các thư mục riêng và quyền truy cập mạng vào profile:

```toml
[permissions.oma.workspace_roots]
"~/shared" = true

[permissions.oma.network]
enabled = true
```

---

## Khi thiết lập không có tác dụng

- **Project chọn sandbox cũ.** `sandbox_mode` trong `.codex/config.toml` của một project được tin cậy sẽ tắt profile, và `--sandbox` trên dòng lệnh cũng vậy.
- **Thiếu thư mục trên Linux.** Ở đó, Codex chỉ mở một thư mục nếu nó đã tồn tại trước khi lệnh bắt đầu. `oma install`, `oma update` và `oma link` tạo cả hai thư mục trong project. Git bỏ qua chúng, nên hãy chạy `oma link` sau khi clone mới. Nếu bạn chỉ cài đặt toàn cục, hãy tự tạo chúng: `mkdir -p .agents/results .agents/state`.

`oma doctor` hiển thị một gợi ý khi project dùng Codex mà hai thư mục chưa được mở. Gợi ý không thay đổi kết quả của lệnh.

## Xem thêm

- [Codex Hook Trust](./codex-hook-trust.md): phê duyệt còn lại mà Codex cần từ bạn
- [Kết quả và Resume](./agent-results-and-resume.md): những gì agent lưu trong hai thư mục
