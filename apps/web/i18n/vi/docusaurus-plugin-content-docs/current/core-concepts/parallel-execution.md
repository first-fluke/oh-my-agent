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
| `--read-only` |  | Dành cho người rà soát: agent không sửa tệp nào và câu trả lời của nó được lưu làm báo cáo. |
| `--edit-only` |  | Chỉ phê duyệt chỉnh sửa tệp và không gì khác. Agent không chạy lệnh, nên tiến trình cha chạy các kiểm tra. Vendor không có chế độ này sẽ từ chối khởi chạy. |
| `--model-id <id>` |  | Chạy trên mô hình này, viết đúng như CLI đích yêu cầu. Thay thế kế hoạch đã cấu hình cho lượt spawn này, gồm cả effort và tuyến provider. |

`--read-only`, `--edit-only` và không dùng cờ nào là ba mức quyền của một lượt spawn. Nếu không dùng cờ nào, agent chạy với cờ tự động phê duyệt của vendor.

| Vendor | `--edit-only` truyền vào | Tác dụng |
|--------|--------------------------|----------|
| Claude Code | `--disallowedTools Bash --permission-mode acceptEdits` | Cho phép chỉnh sửa; shell không khả dụng |
| Grok | `--permission-mode acceptEdits --allow Edit --allow Write` | Cho phép chỉnh sửa; shell bị từ chối |
| Antigravity | `--mode accept-edits` | Cho phép chỉnh sửa; shell bị từ chối |
| Qwen Code | `--approval-mode auto-edit` | Cho phép chỉnh sửa; shell không khả dụng. Qwen đặt lại chế độ trong thư mục mà nó không tin cậy |
| Kiro | `--trust-tools=fs_read,fs_write` | Cho phép chỉnh sửa; shell bị từ chối |
| Codex | `--sandbox workspace-write` | Codex không có quy tắc theo từng công cụ: shell chạy trong sandbox, ghi chỉ giới hạn trong workspace và mạng bị tắt |
| pi | `--exclude-tools bash,powershell` | Gỡ bỏ các công cụ shell |
| Cursor, OpenCode, Kilo, Kimi | (không có) | Bị từ chối trừ khi `vendors.<id>.edit_only_flag` khai báo giới hạn |

Sáu hàng đầu được chạy thử với các CLI đã cài vào ngày 2026-11-16 (Claude Code 2.1.325, Grok 1.0.77, agy 1.5.9, Qwen Code 0.27.1, kiro-cli 3.2.1, Codex 0.167.1). Cursor bị từ chối vì công cụ shell của nó vẫn chạy khi không có `--force`, dù có hay không có `--sandbox enabled`. Quy tắc cho phép cấp người dùng của từng vendor vẫn áp dụng bổ sung trên các cờ này.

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

# Hand a task to a named vendor and model, with edits approved and nothing else
oma agent spawn docs ./prompts/translate-intro.md session-01 --vendor grok --model-id grok-4.7 --edit-only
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

## oma agent batch: một phiên cho mỗi mục trong danh sách {#agentbatch-worklist}

Dùng batch khi có nhiều mục cùng dạng, chẳng hạn danh sách tệp cần dịch hoặc các module cần di chuyển. Mỗi mục được coi là xong khi một lệnh xác nhận, không phải khi agent nói vậy.

```bash
oma agent batch <agent-id> <prompt-template> --items <file> --check "<command>" [options]
```

- `--items` là tệp chứa mỗi dòng một mục (`-` đọc từ stdin). Dòng trống và chú thích `#` được bỏ qua, các mục trùng bị loại bỏ.
- `--check` là lệnh thoát với mã 0 khi một mục đã xong. `{item}` được thay bằng tên mục trong mọi đối số; lệnh chạy không qua shell.
- `<prompt-template>` là tệp có chứa `{item}`. Mỗi phiên nhận mẫu đã điền, lệnh kiểm tra và đầu ra hiện tại của lệnh kiểm tra.

Batch chạy kiểm tra cho từng mục trước và bỏ qua các mục đã đạt. Mỗi mục còn lại có một phiên agent cho mỗi lần thử, và tiến trình cha chạy lại kiểm tra sau phiên đó. Agent thoát không lỗi không được tính: chỉ lệnh kiểm tra mới quyết định. Chạy lại cùng lệnh sẽ tiếp tục batch, vì lệnh kiểm tra xác định những gì còn lại.

| Cờ | Mô tả |
|----|-------|
| `--vendor <vendor>` | CLI vendor cho mọi mục |
| `--fallback-vendors <vendors>` | Các vendor chuyển sang theo thứ tự khi vendor hiện tại liên tiếp lỗi |
| `--model-id <id>` | Mô hình cho vendor chính; các vendor dự phòng dùng cấu hình riêng của chúng |
| `--edit-only` | Chỉ phê duyệt chỉnh sửa tệp và không gì khác |
| `--concurrency <count>` | Số phiên chạy đồng thời (mặc định 3) |
| `--max-attempts <count>` | Số phiên cho mỗi mục trước khi báo thất bại (mặc định 2) |
| `--dry-run` | Chạy kiểm tra và báo cáo những mục sẽ được gửi đi |
| `--session-id <id>`, `--workspace <path>`, `--timeout-seconds`, `--deadline` | Cùng ý nghĩa như trong `oma agent spawn` |

Lỗi vendor là lượt spawn thoát với mã khác 0 và 3, nghĩa là bản thân CLI của vendor bị lỗi (hết hạn mức, xác thực, sập). Lỗi này không tiêu tốn lượt thử. Sau hai lỗi vendor liên tiếp, batch chuyển sang vendor dự phòng tiếp theo; khi không còn vendor nào, batch dừng lại và báo các mục còn lại là `not-run` để không đẩy phần còn lại của danh sách vào một vendor đã cạn.

```bash
# Fix lint errors one file per session; rerun the same command to resume
oma agent batch frontend ./prompts/fix-lint.md \
  --items ./files-with-lint-errors.txt \
  --check "bunx biome check {item}" \
  --vendor antigravity --fallback-vendors grok,claude --edit-only
```

Báo cáo được ghi vào `.agents/results/batch-<timestamp>/report.json` với một mục cho mỗi phần tử: `already-passing`, `fixed`, `failed` hoặc `not-run`. Lệnh thoát với mã 1 khi có bất kỳ mục nào là `failed` hoặc `not-run`.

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
