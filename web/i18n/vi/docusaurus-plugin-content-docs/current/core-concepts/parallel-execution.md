---
title: Thực thi song song
description: Chạy nhiều vai trò dispatch OMA song song với cú pháp CLI hiện tại, task file, chế độ inline, cô lập workspace, phân giải model và vendor, giám sát, session ID và mẫu phục hồi.
---

# Thực thi song song

oh-my-agent có thể chạy đồng thời nhiều agent chuyên biệt. Ví dụ, agent backend triển khai API, agent frontend tạo UI và agent mobile xây dựng màn hình ứng dụng; orchestrator điều phối công việc qua run state và receipt được lưu bền vững.

---

## oma agent spawn: spawn một agent {#agentspawn-single-agent-spawning}

### Cú pháp cơ bản {#basic-syntax}

```bash
oma agent spawn <agent-id> <prompt> <session-id> [options]
```

### Tham số

| Tham số | Bắt buộc | Mô tả |
|-----------|----------|-------------|
| `agent-id` | Có | Vai trò dispatch chuẩn: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra` hoặc `explore` |
| `prompt` | Có | Mô tả task (chuỗi được quote hoặc đường dẫn tới prompt file) |
| `session-id` | Có | Nhóm các agent cùng làm một tính năng. Định dạng `YYYYMMDD-HHmmss` hoặc chuỗi duy nhất bất kỳ. |
| `options` | Không | Xem bảng options bên dưới |

### Tùy chọn

| Flag | Viết tắt | Mô tả |
|------|------|-------------|
| `--workspace <path>` | `-w` | Thư mục làm việc của agent. Agent chỉ sửa file trong thư mục này. |
| `--vendor <vendor>` | | Ghi đè vendor CLI cho lần spawn này (`antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok` hoặc `pi`). |
| `--resumed-from <run-id>` |  | Liên kết lần retry với run trước đó có evidence. |
| `--fallback-vendors <vendors>` |  | Các vendor fallback theo thứ tự, phân tách bằng dấu phẩy, khi vendor chính không chạy được. |
| `--task-id <id>` |  | Gắn spawn với task ID trong session plan. |
| `--isolation <mode>` |  | `worktree` tạo git worktree mới trong thư mục worktree tạm OMA. Worktree được giữ lại cùng các thay đổi chưa commit của agent, để bạn review, commit và merge hoặc discard. |
| `--read-only` |  | Dành cho reviewer: agent không thay đổi file nào, và câu trả lời của nó được lưu thành báo cáo. |

### Ví dụ

```bash
# Spawn a backend agent with default vendor
oma agent spawn backend "Implement JWT authentication API with refresh tokens" session-01

# Spawn with workspace isolation
oma agent spawn backend "Auth API + DB migration" session-01 -w ./apps/api

# Override the CLI vendor for this specific spawn
oma agent spawn frontend "Build login form" session-01 --vendor claude -w ./apps/web

# Retry a run while preserving its evidence chain
oma agent spawn backend "Fix the payment gateway issue" session-01 --resumed-from run-123

# Use a prompt file instead of inline text
oma agent spawn backend ./prompts/auth-api.md session-01 -w ./apps/api

# Run inside an isolated git worktree (hypothesis spawn pattern)
oma agent spawn backend "Try a Drizzle-based rewrite" session-01 --isolation worktree
```

---

## Spawn song song với tiến trình nền {#parallel-spawning-with-background-processes}

Để chạy nhiều agent đồng thời, dùng các tiến trình nền của shell:

```bash
# Spawn 3 agents in parallel
oma agent spawn backend "Implement auth API" session-01 -w ./apps/api &
oma agent spawn frontend "Build login form" session-01 -w ./apps/web &
oma agent spawn mobile "Auth screens with biometrics" session-01 -w ./apps/mobile &
wait  # Block until all agents complete
```

Dấu `&` chạy mỗi agent ở background. `wait` chặn cho tới khi mọi tiến trình background hoàn tất.

### Mẫu nhận biết workspace {#workspace-aware-pattern}

Luôn gán workspace riêng khi chạy agent song song để tránh xung đột file:

```bash
# Full-stack parallel execution
oma agent spawn backend "JWT auth + DB migration" session-02 -w ./apps/api &
oma agent spawn frontend "Login + token refresh + dashboard" session-02 -w ./apps/web &
oma agent spawn mobile "Auth screens + offline token storage" session-02 -w ./apps/mobile &
wait

# After implementation, run QA (sequential; depends on implementation)
oma agent spawn qa "Review all implementations for security and accessibility" session-02 --read-only
```

---

## Cấu hình đa CLI {#multi-cli-configuration}

oh-my-agent định tuyến từng agent tới CLI phù hợp qua `model_preset` trong `.agents/oma-config.yaml`. Chọn preset có sẵn cho vendor bạn dùng và có thể override từng agent.

### Ví dụ cấu hình

```yaml
# .agents/oma-config.yaml
language: en
model_preset: mixed   # mixed: Claude for coordination, Codex for implementation/explore

# Override specific agents on top of the preset
agents:
  frontend: { model: anthropic/claude-sonnet-5-6 }
  backend:  { model: openai/gpt-6.1-terra, effort: high }
```

Các preset có sẵn: `auto`, `free`, `antigravity`, `claude`, `codex`, `qwen`, `cursor`, `kiro` và `mixed`. Xem [Cấu hình model theo từng agent](../guide/per-agent-models.md) để biết chi tiết.

### Phân giải vendor {#vendor-resolution}

Khi `oma agent spawn` quyết định CLI sẽ dùng:

| Ưu tiên | Nguồn | Ví dụ |
|----------|--------|---------|
| 1 (cao nhất) | Flag `--vendor` | `oma agent spawn backend "task" session-01 --vendor claude` |
| 2 | Override `agents:` trong `oma-config.yaml` | `agents: { backend: { model: openai/gpt-6.1-terra } }` |
| 3 | Mặc định agent của `model_preset` đang hoạt động | Tra cứu preset theo vai trò agent |

Flag `--vendor` luôn được ưu tiên. Nếu không có flag, hệ thống kiểm tra override `agents:`, rồi mặc định preset, sau đó CLI fallback đã cấu hình. Với `model_preset: auto`, setting native của runtime hiện tại cung cấp model.

---

## Bên trong Orca {#inside-orca}

Bên trong [Orca](https://github.com/stablyai/orca), oma giữ nội dung của một lần chạy (role, plan, quy tắc review và judge, biên nhận bằng chứng) còn Orca chạy các worker. Một session được tính là session Orca khi môi trường của nó có `ORCA_CLI_COMMAND` hoặc `ORCA_TERMINAL_HANDLE`, những biến Orca đặt cho mọi agent mà nó khởi chạy. Không có key cấu hình nào của oma chọn đường này.

| Hạng mục | Ngoài Orca | Bên trong Orca |
|---|---|---|
| Dispatch | Native subagent khi vendor khớp, nếu không thì `oma agent spawn` | Mọi agent là một Orca worker: `orca orchestration worker-start --agent <vendor>`, kèm `--model` và `--effort` khi cấu hình ghim model. Bất kỳ vendor nào Orca đã cài đều có thể chạy một role |
| Trạng thái task | Các file `task-board-*.md` và `progress-*.md` | Orca Task được tạo bằng `orca orchestration task-create --deps` |
| Chờ | Thông báo hoàn tất, hoặc polling `oma agent status` và các file progress | Coordinator kết thúc lượt; Orca đánh thức nó khi một worker gửi `worker_done` hoặc đặt câu hỏi. Không polling |
| Dừng sớm | Stop hook đưa workflow liên tục quay lại làm việc | Stop hook không can thiệp, vì nó không thấy được các worker. Nếu coordinator dừng quá sớm, hãy bảo nó tiếp tục |
| Bằng chứng | Biên nhận `oma agent begin`/`verify`/`finish` | Không đổi. Mỗi worker tự chạy các lệnh đó, và biên nhận ghi lại vendor của worker |
| Reviewer chỉ đọc | `oma agent spawn --read-only` | Chỉ bằng chỉ dẫn: spec của worker ghi "do not edit files" |
| Giới hạn chi phí và thời gian | `session.quota_cap`, `session.execution` | Không áp dụng. Cả hai chỉ tính các lần chạy `oma agent spawn` |
| Lịch chạy | `oma schedule` | `orca automations`; `oma schedule` in một gợi ý trỏ tới đó |

Có hai thứ vẫn dùng `oma agent spawn` bên trong Orca: worklist của `oma agent batch` và các agent dưới `model_preset: free`, vì routing FreeLLMAPI chỉ tồn tại ở đường spawn.

Agent đọc quy trình worker từ `orca skills get orchestration` lúc chạy, nên nó theo đúng phiên bản Orca đã cài. Bản thân quy tắc nằm trong `.agents/skills/_shared/core/dispatch.md`.

---

## Phương thức spawn theo vendor {#vendor-specific-spawn-methods}

Cơ chế spawn thay đổi theo IDE/CLI:

| Vendor | Cách spawn agent | Xử lý kết quả |
|--------|------------------|----------------|
| **Claude Code** | Task cùng vendor dùng Agent tool với `.claude/agents/{name}.md`; task khác vendor fallback về `oma agent spawn`. | Một thông báo cho mỗi agent |
| **Codex CLI** | Task cùng vendor dùng custom agent native từ `.codex/agents/{name}.toml`; task khác vendor fallback về `oma agent spawn`. | Output JSON |
| **Antigravity CLI/IDE** | `oma agent spawn` qua runtime `agy`; không cần subagent native tùy chỉnh | Poll receipt và result file bền vững |
| **Cursor** | Dùng integration Cursor đã tạo khi có; nếu không thì `oma agent spawn` | Poll result file |
| **OpenCode / pi** | Dùng extension bridge trong process khi được chọn; công việc khác vendor dùng `oma agent spawn` | Poll result file |
| **CLI Fallback** | `oma agent spawn {agent} {prompt} {session} -w {workspace}` | Poll result có evidence |

Khi chạy trong Claude Code, workflow gọi trực tiếp `Agent` tool:

```text
Agent(subagent_type="backend-engineer", prompt="...", run_in_background=true)
Agent(subagent_type="frontend-engineer", prompt="...", run_in_background=true)
```

Nhiều lần gọi Agent tool trong cùng message chạy song song thật sự, không chờ tuần tự.

Quy tắc dispatch áp dụng tương tự giữa các vendor:

1. Resolve `target_vendor_for_agent` từ `.agents/oma-config.yaml`
2. Nếu khớp vendor runtime hiện tại, dùng file agent native của vendor đó
3. Nếu không khớp, chỉ dùng `oma agent spawn` cho agent đó

---

## Giám sát agent {#monitoring-agents}

### Kiểm tra trạng thái từng agent {#checking-individual-agent-status}

```bash
oma agent status <session-id> <agent-id>
```

In ra `{agent-id}:{status}`, ví dụ `backend:running`.

---

## Chiến lược session ID {#session-id-strategy}

Session ID nhóm các agent cùng làm một tính năng. Thực hành tốt:

- **Một session cho mỗi tính năng:** Mọi agent làm “user authentication” dùng chung `session-auth-01`
- **Định dạng:** Dùng ID mô tả: `session-auth-01`, `session-payment-v2`, `20260324-143000`
- **Tự tạo:** `/work` dùng `sid` của hook, hoặc khi không có hook thì dùng ID theo định dạng `YYYYMMDD-HHmmss`
- **Tái sử dụng khi lặp:** Dùng cùng session ID khi spawn lại agent với tinh chỉnh

Session ID quyết định:
- File memory theo run mà agent đọc và ghi (`progress-{agentId}-{taskId}-{runId}-{sessionId}.md`, `result-{agentId}-{taskId}-{runId}-{sessionId}.md`)
- Kết quả được nhóm thế nào trong báo cáo cuối

---

## Mẹo thực thi song song {#tips-for-parallel-execution}

### Nên

1. **Khóa API contract trước.** Chạy `/plan` trước khi spawn agent triển khai để agent frontend và backend thống nhất endpoint, schema request/response và định dạng lỗi.

2. **Dùng một session ID cho mỗi tính năng.** Giữ output agent được nhóm lại.

3. **Gán workspace riêng.** Luôn dùng `-w` để cô lập agent:
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   ```

4. **Giám sát tích cực.** Kiểm tra `oma agent status` để phát hiện vấn đề sớm. Agent thất bại sẽ lãng phí lượt nếu không được phát hiện nhanh.

5. **Chạy QA sau triển khai.** Spawn agent QA tuần tự sau khi mọi agent triển khai hoàn tất:
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   wait
   oma agent spawn qa "Review all changes" session-01 --read-only
   ```

6. **Lặp lại bằng spawn lại.** Nếu output agent cần tinh chỉnh, spawn lại với task gốc và ngữ cảnh sửa. Không bắt đầu session mới.

7. **Bắt đầu bằng `/oma-mode` nếu chưa chắc.** Nó chọn route từ mục tiêu của bạn. Chọn `/work` khi bạn muốn luồng do PM dẫn dắt với một lượt QA trên toàn bộ kết quả.

### Không nên

1. **Không để hai agent sửa cùng các file.** Chúng ghi đè công việc của nhau. Giao cho mỗi agent file riêng, hoặc worktree riêng: `--isolation worktree` cho một lần spawn, [`oma run worktrees` và `oma run merge`](../cli-interfaces/commands.md#run-worktrees) cho các task của một plan.

2. **Không chạy quá 3 agent cùng lúc.** Nhiều agent đồng thời hơn không phải lúc nào cũng nhanh hơn. Mỗi agent cần tài nguyên bộ nhớ và CPU; mặc định 3 phù hợp với hầu hết hệ thống.

3. **Không bỏ qua bước plan.** Spawn agent không có kế hoạch dẫn đến triển khai lệch nhau: frontend dựa trên một hình dạng API trong khi backend xây hình dạng khác.

4. **Không bỏ qua agent thất bại.** Công việc của agent thất bại chưa hoàn thành. Kiểm tra structured claim hoặc result file theo run để biết lý do, sửa prompt và spawn lại.

5. **Không trộn session ID cho công việc liên quan.** Nếu agent backend và frontend làm cùng tính năng, chúng phải dùng chung session ID để orchestrator điều phối.

---

## Ví dụ đầu cuối {#end-to-end-example}

Một workflow thực thi song song hoàn chỉnh để xây dựng tính năng xác thực người dùng:

```bash
# Step 1: Plan the feature
# (In your AI IDE, run /plan or describe the feature)
# This creates .agents/results/plan-{sessionId}.json with task breakdown

# Step 2: Spawn implementation agents in parallel
oma agent spawn backend "Implement JWT auth API with registration, login, refresh, and logout endpoints. Use Argon2id for password hashing. Follow the API contract in .agents/results/api-contracts/" session-auth-01 -w ./apps/api &
oma agent spawn frontend "Build login and registration forms with email validation, password strength indicator, and error handling. Use the API contract for endpoint integration." session-auth-01 -w ./apps/web &
oma agent spawn mobile "Create auth screens (login, register, forgot password) with biometric login support and secure token storage." session-auth-01 -w ./apps/mobile &

# Step 3: Wait for all implementation agents
# (monitor them from a second terminal; see the block below)
wait

# Step 4: Run QA review
oma agent spawn qa "Review all auth implementations across backend, frontend, and mobile for OWASP Top 10 compliance, accessibility, and cross-domain consistency." session-auth-01 --read-only

# Step 5: If QA finds issues, re-spawn specific agents with fixes
oma agent spawn backend "Fix: QA found missing rate limiting on login endpoint and SQL injection risk in user search. Apply fixes per QA report." session-auth-01 -w ./apps/api

# Step 6: Re-run QA to verify fixes
oma agent spawn qa "Re-review backend auth after fixes." session-auth-01 --read-only
```

---

## Xem thêm {#see-also}

- [Kết quả agent và resume](../guide/agent-results-and-resume.md): run receipt, claim và `oma agent resume`
- [Hướng dẫn dự án đa agent](../guide/multi-agent-project.md)
- [Model theo từng agent](../guide/per-agent-models.md)
- [Workflow /work](./workflows.md#work)
- [Tham chiếu lệnh CLI](../cli-interfaces/commands.md)
