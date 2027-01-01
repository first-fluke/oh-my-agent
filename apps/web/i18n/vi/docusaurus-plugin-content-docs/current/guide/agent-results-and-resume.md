---
title: "Hướng dẫn: Kết quả agent và tiếp tục phiên"
sidebar_label: Kết quả và tiếp tục
description: Ghi nhận công việc của agent bằng claim có thể kiểm chứng, hiểu cơ chế kiểm tra lại tự động, khôi phục tệp bàn giao bị thay đổi và tiếp tục các phiên chưa hoàn tất.
---

# Kết quả agent và tiếp tục phiên

OMA coi kết quả của một agent là một bản ghi bằng chứng, không chỉ là mã thoát tiến trình. Bản ghi lượt chạy lưu ID tác vụ và phiên, mã băm cây làm việc, biên nhận kiểm tra, tệp đã thay đổi, các điểm còn mở (`unresolved`), ghi chú (`notes`) và mã băm của các tệp bàn giao.

Hãy dùng trực tiếp vòng đời này cho các agent gốc. Các workflow và `oma agent spawn` tạo cùng loại bản ghi đó và để tiến trình cha thực hiện bước hoàn tất. Để xem định nghĩa, tham khảo [Bản ghi lượt chạy và claim](../getting-started/glossary.md#run-record-and-claim), [Kiểm tra lại](../getting-started/glossary.md#recheck) và [Kế hoạch](../getting-started/glossary.md#plan) trong bảng thuật ngữ.

## Khi một tác vụ không được chấp nhận {#when-a-task-is-not-accepted}

Trước hết hãy chạy `oma agent resume SESSION_ID --dry-run`. Lệnh này không chạy gì, không thay đổi gì, và trả về trạng thái cùng lý do cho từng tác vụ trong phiên. Từ đó bạn biết cần làm gì tiếp theo:

| Trạng thái và lý do | Ý nghĩa | Bước tiếp theo |
| --- | --- | --- |
| `ready`, `due: "recheck"` | Một kiểm tra chưa chạy, có tệp hay tác vụ phụ thuộc đã thay đổi sau khi kiểm tra chạy, hoặc kiểm tra chỉ thất bại trong phiên của một agent | Chạy `oma agent resume SESSION_ID --no-agents`. OMA chạy các kiểm tra, và claim vẫn có hiệu lực nếu chúng đạt |
| `ready`, `TASK goes first, because its last run has left FILE changed` | Một tác vụ khác chưa xong và đã thay đổi tệp do tác vụ này bàn giao | Chạy `oma agent resume SESSION_ID`. Lệnh khởi chạy agent cho tác vụ kia trước. Tác vụ này sẽ có hiệu lực lại khi claim mới nêu tên tệp đó |
| `ready`, `due: "agent"` | Công việc chưa xong: một kiểm tra thất bại, `unresolved` nêu một điểm mở, hoặc agent kết thúc với lỗi | Tự sửa, hoặc chạy `oma agent resume SESSION_ID` để khởi chạy agent |
| `ready` hoặc `blocked`, `... If something else than the files is the reason, ...` | Một kiểm tra đã thất bại và không có gì thay đổi kể từ đó. Công việc có thể sai, nhưng nguyên nhân cũng có thể là sandbox, phiên đăng nhập cũ hoặc dịch vụ ngừng hoạt động | Nếu không phải do công việc, hãy xử lý nguyên nhân và [chạy lại kiểm tra](#run-a-failed-check-again---rerun-failed): `oma agent resume SESSION_ID --no-agents --rerun-failed` |
| `blocked`, `A current contract with retry_policy=safe is required ...` | Công việc chưa xong và OMA không được khởi chạy agent vì chính sách là `manual` (mặc định). Phần còn lại của lý do nêu nguyên nhân | Tự sửa, hoặc bắt đầu một lượt chạy mới |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... a delivered file is not what was claimed` | Các kiểm tra đều đạt, nhưng một tệp bàn giao đã thay đổi và không có claim nào sau đó nêu đúng nội dung hiện tại của nó | [Khôi phục tệp hoặc claim nội dung mới](#restore-a-changed-delivered-file) |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... its claim does not hold` | Các kiểm tra đều đạt, nhưng claim thiếu một quyết định bắt buộc, một trường hoặc một tệp bàn giao | Bắt đầu một lượt chạy mới với claim đã sửa |
| `blocked`, `A dependency is blocked, failed or still running` | Tác vụ này đang chờ một tác vụ khác | Giải quyết tác vụ đó trước |
| `blocked`, `TASK has to be settled first, because ...` | Tác vụ đó đã sửa một tệp do tác vụ này bàn giao. Nó chưa xong và OMA không được khởi chạy agent cho nó | [Giải quyết tác vụ đó trước](#files-that-several-tasks-write). Chỉ khôi phục tệp nếu không ai tiếp tục làm tác vụ đó |
| `blocked`, `Attempt limit reached` | Số lượt thử của kế hoạch đã hết nên không thể chạy thêm lượt mới | Tự sửa |
| `running`, nhưng không ai đang chạy nó | Chưa ai kết thúc một lượt chạy gốc | Kết thúc nó bằng một claim ghi `partial` hoặc `failed` |

**Để tự sửa**, hãy chỉnh sửa các tệp rồi chạy `oma agent resume SESSION_ID --no-agents`. OMA sẽ chạy lại kiểm tra vì có tệp thay đổi, và claim cũ sẽ có hiệu lực trở lại nếu kiểm tra đạt. Cách này không cần claim mới, không cần lượt chạy mới, không tốn lượt thử, và hoạt động cả với `retry_policy: "manual"`.

**Chạy lại kiểm tra đã thất bại** khi các tệp đã đúng và nguyên nhân đến từ yếu tố khác, chẳng hạn sandbox không có mạng hoặc dịch vụ ngừng hoạt động. Hãy xử lý nguyên nhân đó rồi chạy `oma agent resume SESSION_ID --no-agents --rerun-failed`. Cách này cũng không cần claim mới, lượt chạy mới hay lần thử mới.

**Bắt đầu lượt chạy mới** khi cả hai cách trên đều không giải quyết được. Một lượt chạy đã kết thúc luôn giữ nguyên claim của nó. Vì vậy bạn cần lượt chạy mới khi một điểm mở đã được giải quyết hoặc chỉ là ghi chú (lần này hãy đưa vào `notes`), hoặc khi thiếu một quyết định bắt buộc.

Chỉ phiên có kế hoạch mới có thể tiếp tục. Nếu không có kế hoạch, lý do nằm ở trường `unresolved` trong đầu ra của `finish`.

## Tổng quan vòng đời

| Bước | Lệnh | Ghi nhận | Cần giữ lại |
| --- | --- | --- | --- |
| 1. Hợp đồng | Sửa `.agents/results/plan-SESSION_ID.json` | `acceptance_criteria` và `required_checks` của tác vụ | ID phiên, ID tác vụ |
| 2. Bắt đầu | `oma agent begin AGENT TASK SESSION_ID --workspace .` | Bản ghi lượt chạy có trạng thái `running` | `runId`, `claimPath` |
| 3. Ngữ cảnh (tùy chọn) | `oma agent context AGENT --difficulty Medium` | Không ghi gì | Ngữ cảnh prompt |
| 4. Xác minh | `oma agent verify RUN_ID --required` | Một biên nhận cho mỗi kiểm tra (JSON ra stdout, đầu ra kiểm tra ra stderr) | Mã thoát |
| 5. Claim | Ghi JSON tại `claimPath` | Tệp claim | Không |
| 6. Kết thúc | `oma agent finish RUN_ID CLAIM_PATH` | Claim, tiếp đó là các kiểm tra còn thiếu hoặc cũ mà OMA tự chạy, rồi trạng thái cuối | `status` |
| 7. Khôi phục | `oma agent resume SESSION_ID --dry-run`, `--no-agents`, hoặc không kèm cờ nào | Không ghi gì với `--dry-run`; ngược lại ghi báo cáo tiến độ và quyết định | Trạng thái từng tác vụ |

`oma agent spawn` thực hiện bước 2 và bước 6 giúp bạn: tiến trình cha bắt đầu lượt chạy và hoàn tất nó khi tiến trình con thoát, bao gồm cả kiểm tra lại nếu cần.

```mermaid
flowchart TD
  plan["Task contract in plan-SESSION_ID.json"] --> begin["oma agent begin, or spawn"]
  begin --> running(["running"])
  running -->|"oma agent verify"| running
  running --> claim["Claim written at claimPath"]
  claim --> finish["oma agent finish, or the spawning parent"]
  finish -->|"claim says partial, open points, missing decisions, invalid claim"| partial(["partial"])
  finish -->|"claim says blocked"| blocked(["blocked"])
  finish -->|"claim says failed, non-zero exit, failed check on current files, changed contract"| failed(["failed"])
  finish -->|"claim completed, all checks passed and nothing changed"| completed(["completed"])
  finish -->|"claim completed, check missing or files changed"| recheck["OMA runs missing or outdated checks"]
  recheck -->|"all pass"| completed
  recheck -->|"a check fails"| failed
```

Claim cũng có thể báo trực tiếp `partial`, `blocked` hoặc `failed`. `finish` không bao giờ nâng cấp trạng thái claim, và mã thoát khác 0 khiến mọi lượt chạy thành `failed`. Với `--no-recheck`, lượt chạy chưa có biên nhận nào sẽ kết thúc ở `partial`. Lượt chạy có biên nhận sẽ kết thúc ở `failed` khi thiếu kiểm tra cố định, kiểm tra thất bại hoặc cũ hơn lần thay đổi của đầu vào. Thay đổi ngoài phạm vi `inputs` khai báo vẫn giữ trạng thái `completed`, kèm thông báo `Nobody has checked this`.

## Bắt đầu lượt chạy gốc {#start-a-native-run}

Trước tiên, khai báo tác vụ cùng `acceptance_criteria` và `required_checks` trong `.agents/results/plan-SESSION_ID.json`:

```json
{
  "tasks": [
    {
      "id": "docs",
      "agent": "docs",
      "task": "Review README.md and write a short report",
      "workspace": ".",
      "inputs": ["README.md"],
      "acceptance_criteria": [
        { "id": "diff-clean", "description": "README.md has no whitespace errors" }
      ],
      "required_checks": [
        { "id": "whitespace", "criteria": ["diff-clean"], "command": ["git", "diff", "--check", "--", "README.md"], "cwd": "." }
      ],
      "retry_policy": "manual"
    }
  ]
}
```

Hãy thay tác vụ, tiêu chí và kiểm tra bằng hợp đồng nghiệm thu thực tế của dự án. Trường tùy chọn `inputs` thu hẹp phạm vi băm về các tệp hoặc thư mục tương đối với gốc dự án. Hãy liệt kê mọi thứ kiểm tra đọc, bao gồm cả kiểm thử, cấu hình và tệp phụ thuộc. Nếu không chắc, hãy bỏ `inputs` để tính toàn bộ cây làm việc. Các tệp bị Git bỏ qua bên trong thư mục đã khai báo không được tính (như `__pycache__`), trừ khi Git bỏ qua toàn bộ thư mục đó. Hãy khai báo tường minh tệp hoặc thư mục bị bỏ qua khi kiểm tra phụ thuộc vào nó.

Từ thư mục gốc dự án, bắt đầu lượt chạy:

```bash
oma agent begin docs docs demo-1 --workspace .
```

Lệnh in ra JSON chứa UUID `runId` được tạo và `claimPath`:

```json
{
  "schemaVersion": 1,
  "runId": "492b44a0-e5db-47e9-b9b3-47f673a333d0",
  "sequence": 1,
  "taskId": "docs",
  "sessionId": "demo-1",
  "status": "running",
  "claimPath": "…/agent-runs/492b44a0-e5db-47e9-b9b3-47f673a333d0.claim.json",
  …
}
```

`begin` tạo bản ghi lượt chạy dưới `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` và chụp nhanh hợp đồng tác vụ. Nếu một lượt chạy trước đó đã làm trên cùng tác vụ, `begin` sẽ in ra stderr những gì lượt đó còn để lại.

## Tải ngữ cảnh và thực hiện tác vụ

Tải các tài liệu tham chiếu được đồ thị chọn trước khi chỉnh sửa:

```bash
oma agent context docs --difficulty Medium
```

Độ khó phải là `Simple`, `Medium` hoặc `Complex`. Nếu không có ngữ cảnh từ đồ thị, hãy sửa định nghĩa tác vụ hoặc tiếp tục bằng cách tìm kiếm gốc đã được tài liệu hóa của dự án; không tự tạo biên nhận giả.

Thực hiện tác vụ trong không gian làm việc đã ghi bởi `begin`. Giữ nguyên kế hoạch phiên trong khi lượt chạy đang hoạt động. Nếu tiêu chí nghiệm thu hoặc kiểm tra bắt buộc thay đổi, hãy cập nhật kế hoạch dưới một ID phiên mới và bắt đầu lượt chạy mới.

## Ghi nhận xác minh

Chạy mọi kiểm tra được ghim vào hợp đồng nghiệm thu:

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 --required
```

`verify` chỉ in JSON ra stdout: một mảng biên nhận với `--required` và `--affected`, một biên nhận đơn lẻ với `-- <command>`. Đầu ra của bản thân các kiểm tra đi ra stderr, nên `oma agent verify RUN_ID --required | jq` hoạt động bình thường.

```json
[
  {
    "command": ["git", "diff", "--check", "--", "README.md"],
    "cwd": "…/proj",
    "checkId": "whitespace",
    "startedAt": "2026-12-26T18:38:39.054Z",
    "finishedAt": "2026-12-26T18:38:39.500Z",
    "exitCode": 0,
    "before": "ce140e65…",
    "after": "ce140e65…",
    "tree": {
      "before": "3a3f0841…",
      "after": "3a3f0841…"
    },
    "alone": true,
    "place": "claude"
  }
]
```

`place` nêu tên agent mà kiểm tra đã chạy trong phiên của nó, kèm dấu hiệu sandbox của agent đó, ví dụ `codex (CODEX_SANDBOX_NETWORK_DISABLED)`. Biên nhận của một kiểm tra bạn chạy trong terminal của chính mình sẽ không có `place`.

Bạn cũng có thể ghi nhận bất kỳ lệnh đơn lẻ nào:

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 -- git diff --check -- README.md
```

Lệnh chỉ được tính cho tiêu chí khi câu lệnh và thư mục khớp với một kiểm tra cố định. Một lệnh khác bị lỗi trên các tệp hiện tại sẽ khiến OMA từ chối claim, ngay cả khi mọi kiểm tra cố định đều đạt.

Chỉ dùng `--affected PATH...` khi đồ thị có danh sách kiểm thử đầy đủ cho các đường dẫn đó. Các kiểm tra chạy tuần tự trong mỗi lượt chạy. Mã thoát khác 0 là kiểm tra thất bại. Khi có tệp thay đổi trong hoặc sau khi kiểm tra chạy, OMA sẽ chạy lại kiểm tra đó trước khi chấp nhận claim.

## Viết và hoàn tất claim

Với các tác vụ đưa ra quyết định kiến trúc, API hoặc di trú dữ liệu mà công việc sau phụ thuộc vào, hãy khai báo `required_decisions` trong tác vụ trước khi điều phối:

```json
"required_decisions": [
  {
    "subject": "db.migration-strategy",
    "description": "Choose the compatibility window and rollback strategy for the account migration."
  }
]
```

Bỏ qua trường này nếu tác vụ tuân theo một quyết định đã có. Xem các chủ đề gợi ý bằng `oma state decisions list --agent db-engineer --json`.

Viết tệp claim:

```json
{
  "status": "completed",
  "changedFiles": ["README.md"],
  "unresolved": [],
  "notes": ["src/app.js had an unrelated warning on main"],
  "artifacts": [".agents/results/report.md"]
}
```

- `status` là `completed`, `partial`, `blocked` hoặc `failed`.
- `changedFiles` liệt kê mọi tệp bạn đã sửa, di chuyển hoặc xóa. OMA lưu mã băm của chúng để sau này biết lượt chạy nào chịu trách nhiệm cho [tệp mà nhiều tác vụ cùng ghi](#files-that-several-tasks-write).
- `unresolved` liệt kê những gì tác vụ còn thiếu, chẳng hạn tiêu chí chưa đạt hoặc nghi ngại về công việc của chính bạn. Bất kỳ mục nào trong `unresolved` đều chặn claim, nên hãy khai báo `partial` khi còn điểm mở.
- `notes` liệt kê những thông tin khác mà con người cần biết, như một lỗi sẵn có trên `main` hoặc thay đổi không phải do bạn làm. Ghi chú không chặn gì; `finish`, `resume` và `spawn` đều hiển thị chúng.
- Nếu một kiểm tra bắt buộc không thể chạy, hoặc chỉ thất bại do nơi bạn làm việc (không có mạng, thiếu công cụ, chưa đăng nhập), hãy khai báo `completed` và ghi rõ trong `notes`. OMA sẽ tự chạy kiểm tra đó. Nếu `finish` chạy trong cùng sandbox, kiểm tra cũng thất bại ở đó và lượt chạy tạm thời kết thúc là `failed`. Quyết định tiếp theo [ở một nơi khác](#run-a-failed-check-again---rerun-failed) sẽ chạy lại kiểm tra thêm một lần nữa. Một kiểm tra thất bại do chính công việc không thuộc trường hợp này.
- `artifacts` liệt kê các tệp thông thường theo đường dẫn từ gốc dự án. `finish` giữ một bản sao của mỗi tệp bàn giao tối đa 10 MB bên cạnh bản ghi lượt chạy.
- Chỉ dùng `verificationSkipped` cho bài rà soát không có kiểm tra thực thi; nó không bao giờ ghi đè một kiểm tra thất bại.

Đưa các quyết định quan trọng vào mảng tùy chọn `decisions`:

```json
"decisions": [
  {
    "subject": "db.migration-strategy",
    "decision": "Use an expand-and-contract migration; retain the old column for one release.",
    "rationale": "Both deployed app versions must work during the rollout; rollback switches reads to the retained column.",
    "alternatives": ["Replace the column during a maintenance window"],
    "evidence": ["docs/account-migration.md"]
  }
]
```

Thiếu quyết định bắt buộc sẽ giữ kết quả ở `partial` ngay cả khi kiểm tra đạt. Quyết định từ tác vụ khác hoặc lượt thử khác không được tính.

Hoàn tất lượt chạy gốc sau khi viết claim:

```bash
oma agent finish 492b44a0-e5db-47e9-b9b3-47f673a333d0 …/agent-runs/492b44a0-e5db-47e9-b9b3-47f673a333d0.claim.json
```

Bạn có thể dùng `claimPath` từ `begin` hoặc tên tệp khác được ghi trong lượt chạy. `finish` từ chối hai loại tệp và giữ lượt chạy ở trạng thái mở:

- tệp được ghi trước khi lượt chạy bắt đầu, và
- `claimPath` của một lượt chạy khác.

`finish` ghi nhận claim trước, sau đó chạy mọi kiểm tra cố định còn thiếu hoặc đã cũ. Nếu giới hạn thời gian ngắt `finish`, claim vẫn được lưu và lệnh `oma agent resume` tiếp theo sẽ tiếp tục từ đó. Trong lúc OMA chạy các kiểm tra này, `oma agent status` báo `running`. Khi một lượt chạy khác đang hoạt động trong cùng thư mục, `finish` để lại các thay đổi ngoài `inputs` cho lần `resume` kế tiếp. Khi đó lượt chạy có thể kết thúc là `completed` nhưng `resume` vẫn trả về `ready`.

`finish` in bản ghi lượt chạy với `checksRun` (số kiểm tra OMA tự chạy) và `changed` (các tệp đã thay đổi kể từ các kiểm tra của claim). Biên nhận của kiểm tra đó có `"recheck": true`. Mục `recheck` trong bản ghi cho biết thời điểm OMA chấp nhận claim, lý do còn mở và những tệp đã thay đổi:

```json
{
  "runId": "42b5fa40-9d97-42f7-b63a-545de559b407",
  "status": "completed",
  "checks": [
    {
      "checkId": "whitespace",
      "exitCode": 0,
      "recheck": true,
      …
    }
  ],
  "notes": ["Could not run git diff in this sandbox"],
  "recheck": {
    "at": "2026-12-26T18:09:59.900Z",
    "because": "whitespace has not run",
    "changed": [],
    "after": "ce140e65…"
  },
  "checksRun": 1,
  "changed": []
}
```

`finish` chỉ thoát với mã `0` khi lượt chạy kết thúc là `completed`.

`finish` từ chối hoàn tất lượt chạy được quản lý bởi `oma agent spawn`; tiến trình cha sở hữu lượt chạy đó.

## Hành vi giữa spawn và lượt chạy gốc

`oma agent spawn` tạo lượt chạy, chèn định danh lượt chạy cùng hướng dẫn claim vào prompt của tiến trình con, thu mã thoát của tiến trình con và chạy các kiểm tra cố định còn thiếu hoặc đã cũ khi tiến trình con kết thúc. Tiến trình con chỉ đọc kết thúc tin nhắn cuối bằng một dòng `OMA_RESULT_JSON: {...}`; tiến trình cha lưu dòng đó và lưu phần còn lại thành báo cáo trong `.agents/results/`. Khi agent được spawn thất bại, phần cuối đầu ra của nó nằm ở `RUN_ID.output.txt` bên cạnh bản ghi lượt chạy.

Các báo cáo dễ đọc trong `.agents/results/` và ghi chú trong `.agents/state/memories/` giúp con người theo dõi tiến độ. Bản ghi lượt chạy tại `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` là bằng chứng dùng để tái sử dụng và tiếp tục. Với phiên Codex do bạn tự mở, xem [Quyền Codex](./codex-permissions.md) để agent có thể ghi vào `.agents/`.

## Kiểm tra và tiếp tục một phiên

Trước hết xem OMA sẽ làm gì mà không chạy bất cứ thứ gì:

```bash
oma agent resume demo-1 --dry-run
```

Mỗi tác vụ được phân loại là `reused`, `ready`, `running` hoặc `blocked`. Sau khi đã chạy gì đó, `resume` cũng trả về `completed` (vừa được chấp nhận) và `failed` (agent mới cũng không mang lại bằng chứng hợp lệ). Với tác vụ `ready`, trường `due` cho biết nó đang chờ `recheck` hay `agent`:

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "ready",
      "checksRun": 0,
      "changed": ["src/app.js"],
      "notes": ["src/app.js had an unrelated warning on main"],
      "reason": "A recheck is due, because src/app.js changed after whitespace ran",
      "due": "recheck",
      …
    }
  ],
  "checksRun": 0,
  "ok": false
}
```

```mermaid
flowchart TD
  task["Plan task and its latest run"] --> live{"Latest run still running, with a live or unknown process?"}
  live -->|yes| running(["running"])
  live -->|no| parent{"A dependency blocked, failed or running?"}
  parent -->|yes| blocked(["blocked"])
  parent -->|no| work{"Agent has run, ended without an error and left no open point, contract unchanged?"}
  work -->|no| safe{"retry_policy safe, replayable prompt and agent, attempts left?"}
  work -->|yes| claim{"Claim valid, says completed, and has the required decisions?"}
  claim -->|no| covered{"Every check passed, and nothing changed that they cover?"}
  covered -->|"yes: WORKFLOW_EVIDENCE_FAILURE"| blocked
  covered -->|no| safe
  claim -->|yes| stale{"Pinned check missing, failed only at another place, or a file or a dependency changed since it ran?"}
  stale -->|yes| recheck["ready (due: recheck)"]
  recheck -->|"resume runs checks: one fails"| safe
  recheck -->|"resume runs checks: all pass"| files{"Every delivered file as claimed, or named as it is now by a later accepted claim?"}
  stale -->|no| passed{"Did every check pass?"}
  passed -->|no| safe
  passed -->|yes| files
  files -->|no| unfinished{"Left like that by the last run of an unfinished task?"}
  unfinished -->|"no: WORKFLOW_EVIDENCE_FAILURE"| blocked
  unfinished -->|"yes, but a person has to settle that task"| blocked
  unfinished -->|"yes, and that task can go on"| waits(["ready (due: recheck): that task goes first"])
  files -->|yes| accepted(["completed after a recheck, otherwise reused"])
  safe -->|yes| ready(["ready (due: agent)"])
  safe -->|no| blocked
```

Các quy tắc chính trong `resume`:

- **Kiểm tra lại không cần `retry_policy: "safe"` và không tốn lượt thử.** Kiểm tra dùng chung giữa nhiều tác vụ chỉ chạy một lần cho mỗi trạng thái tệp.
- **Điều gì kích hoạt kiểm tra lại:** kiểm tra cố định chưa chạy, kiểm tra chỉ thất bại ở nơi khác, đầu vào khai báo đã thay đổi, một tệp khác trong cây làm việc đã thay đổi, hoặc tác vụ cha có kết quả agent mới. Tác vụ cha đã vượt qua lần kiểm tra lại của chính nó được coi là hiện hành. Các tệp OMA tự ghi không được tính, cũng như những tệp kiểm tra ghi lại mới ở mỗi lần chạy (như báo cáo).
- **Vòng kiểm tra cuối cùng:** sau khi agent cuối hoàn tất, OMA chạy thêm một vòng kiểm tra lại cho các tác vụ có tệp thay đổi, rồi kiểm tra lại trạng thái một lần nữa mà không chạy kiểm tra. Chỉ tác vụ vẫn thất bại, có tệp tiếp tục thay đổi hoặc có tệp bàn giao bị thay đổi mà không có claim sau đó nêu tên mới trở thành `blocked`.
- **Tệp mà nhiều tác vụ cùng ghi:** một tệp bàn giao như changelog không bị coi là đã thay đổi khi có claim được chấp nhận sau đó nêu đúng nội dung hiện tại của nó. Nếu một tác vụ chưa xong để nó ở trạng thái đã sửa, tác vụ đó sẽ chạy trước. Xem [bên dưới](#files-that-several-tasks-write).
- **Tự động chạy lại agent** yêu cầu `retry_policy: "safe"`, prompt và agent có thể chạy lại, và còn lượt thử. Chính sách mặc định là `manual`. `max_attempts` của kế hoạch mặc định là `3` tính cả lượt đầu; `--max-attempts` chỉ có thể giảm chứ không thể tăng giới hạn này.
- **Mã thoát:** `resume` chỉ thoát `0` khi mọi tác vụ đều được chấp nhận. `--dry-run` luôn thoát `0`.

### Kiểm tra lại không khởi chạy agent (`--no-agents`)

Để kiểm tra vào buổi sáng xem công việc qua đêm còn hợp lệ hay không, chạy:

```bash
oma agent resume demo-1 --no-agents
```

`--no-agents` chạy mọi kiểm tra lại cần thiết và quyết định cho từng tác vụ, kể cả khi phiên đã quá giới hạn thời gian, mà không khởi chạy agent nào:

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "completed",
      "checksRun": 1,
      "changed": ["src/app.js"],
      "notes": ["src/app.js had an unrelated warning on main"],
      "reason": "Accepted after a recheck, because src/app.js changed after whitespace ran",
      …
    }
  ],
  "checksRun": 1,
  "ok": true
}
```

Để chạy cả các tác vụ `ready` (`due: "agent"`) theo thứ tự phụ thuộc:

```bash
oma agent resume demo-1
oma agent resume demo-1 --max-attempts 2
```

OMA ghi báo cáo tiến độ vào `~/.oma/u/<profile>/projects/<project-hash>/agent-resume/` và giữ khóa thuê phiên để hai điều phối viên không tiếp tục cùng một phiên cùng lúc. `resume` bắt đầu một lượt thử mới; nó không khôi phục cuộc hội thoại mô hình bị gián đoạn. Hãy kết thúc lượt chạy gốc bị gián đoạn bằng claim `partial` hoặc `failed` trước khi tiếp tục.

### Chạy lại kiểm tra đã thất bại (`--rerun-failed`) {#run-a-failed-check-again---rerun-failed}

Một kiểm tra có thể thất bại dù các tệp đã đúng: sandbox của agent không có mạng, thiếu một công cụ, phiên đăng nhập đã quá cũ hoặc một dịch vụ ngừng hoạt động. Khi đó việc sửa tệp không giúp ích gì.

OMA tự xử lý trường hợp phổ biến nhất. Một kiểm tra thất bại trong phiên của agent sẽ chạy lại thêm một lần khi ai đó quyết định ở một nơi khác: ví dụ khi bạn chạy `resume` trong terminal của mình, hoặc khi tiến trình cha của một agent được khởi chạy hoàn tất lượt chạy.

```json
{
  "taskId": "docs",
  "status": "ready",
  "reason": "A recheck is due, because net failed with exit code 1 in the session of codex (CODEX_SANDBOX_NETWORK_DISABLED). OMA runs net once more here",
  "due": "recheck",
  …
}
```

Ở cùng một nơi, kiểm tra sẽ không chạy lại. Một lỗi xảy ra bên ngoài mọi agent là kết quả cuối cùng ở mọi nơi, và lỗi được ghi nhận bởi bản phát hành cũ hơn cũng vậy. Nhờ đó, một kiểm tra thực sự sai chỉ thất bại tối đa một lần tại mỗi nơi, còn kiểm tra đã đạt thì có hiệu lực ở mọi nơi.

Trong mọi trường hợp khác, hãy xử lý nguyên nhân và yêu cầu chạy lại kiểm tra:

```bash
oma agent resume demo-1 --no-agents --rerun-failed
```

Khi đó OMA chạy lại các kiểm tra đã thất bại của mọi claim, bất kể chúng đã thất bại ở đâu. Claim vẫn có hiệu lực nếu chúng đạt, và bản ghi nêu rõ rằng có người đã yêu cầu chạy lại. Thêm `--dry-run` để xem trước đó là những kiểm tra nào. Tùy chọn này không dùng chung được với `--no-recheck`.

Tên của nơi chạy lấy từ môi trường của lệnh. Các biến sau cho biết đang ở trong sandbox:

| Agent | Các biến |
| --- | --- |
| Codex | `CODEX_SANDBOX` (chỉ trên macOS), `CODEX_SANDBOX_NETWORK_DISABLED` |
| Claude Code | `SANDBOX_RUNTIME` |
| Cursor | `CURSOR_SANDBOX` |
| Qwen Code | `SANDBOX` |

Nếu không có biến nào như vậy, bên trong và bên ngoài sandbox là cùng một nơi đối với OMA. Khi đó hãy dùng `--rerun-failed`. OMA không bao giờ chấp nhận một claim chỉ vì nơi chạy của nó.

### Bỏ qua kiểm tra lại tự động (`--no-recheck`)

Các kiểm tra lại chạy bằng quyền của người hoặc tiến trình gọi `finish`, `resume` hoặc `spawn`, trên mã do agent viết. Tiến trình cha của `oma agent spawn` chạy chúng bên ngoài sandbox của agent; khi một agent gốc tự gọi `finish`, chúng chạy bên trong sandbox của nó. Chỉ ghim các kiểm tra an toàn khi chạy lặp lại.

Truyền `--no-recheck` cho `finish`, `resume` hoặc `spawn` khi bạn không muốn OMA tự động chạy kiểm tra:

```bash
oma agent resume demo-1 --no-agents --no-recheck
```

Với `--no-recheck`, chỉ các `inputs` đã khai báo quyết định bằng chứng có còn hiệu lực hay không, và lý do sẽ nêu tên các tệp ngoài `inputs` chưa được ai kiểm tra:

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "reused",
      "checksRun": 0,
      "changed": ["src/app.js"],
      "reason": "Acceptance evidence and declared inputs remain current. Nobody has checked this: src/app.js changed after whitespace ran",
      …
    }
  ],
  "checksRun": 0,
  "ok": true
}
```

## Khôi phục tệp bàn giao bị thay đổi {#restore-a-changed-delivered-file}

Khi một tệp bàn giao (`artifacts`) khác với nội dung đã claim, OMA chạy trước các kiểm tra còn thiếu hoặc cũ hơn lần thay đổi. Nếu có kiểm tra thất bại, công việc chưa xong và agent hoặc con người phải làm lại. Nếu tất cả đều đạt, `resume` đánh dấu tác vụ là `blocked` với `WORKFLOW_EVIDENCE_FAILURE` và nêu tên tệp cùng cả hai mã băm SHA-256. OMA không khởi chạy agent cho tác vụ đó ngay cả với `retry_policy: "safe"`, để không ghi đè thay đổi con người vừa thực hiện. Khi vẫn còn kiểm tra cần chạy, `--dry-run` trả về `ready` (`due: "recheck"`) và lý do cũng nêu tên tệp.

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "blocked",
      "reason": "WORKFLOW_EVIDENCE_FAILURE: the checks of run 492b44a0-… pass on the files as they are, but a delivered file is not what was claimed: .agents/results/report.md (SHA-256 at the claim 8bab9808…, now 25b8cd14…). …",
      …
    }
  ],
  "checksRun": 0,
  "ok": false
}
```

Trước tiên hãy xem thay đổi mà không ghi gì lên đĩa. Lý do đã có sẵn lệnh:

```bash
oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 --dry-run
```

`restore --dry-run` in JSON ra stdout và diff kiểu Git ra stderr:

```json
{
  "runId": "492b44a0-e5db-47e9-b9b3-47f673a333d0",
  "files": [
    {
      "name": ".agents/results/report.md",
      "claimed": "8bab9808…",
      "found": "25b8cd14…",
      "asClaimed": false
    }
  ]
}
```

Sau đó bạn có hai hướng xử lý:

1. **Nội dung đã claim là đúng:** khôi phục tệp từng byte từ bản sao được lưu lúc `finish`:
   ```bash
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0
   # Hoặc chỉ khôi phục các tệp cụ thể:
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 .agents/results/report.md
   ```
   OMA lưu bản sao của nội dung bị thay thế và in đường dẫn của nó trong `replaced`. Sau khi khôi phục, claim có hiệu lực trở lại (`reused`). Nếu một claim được chấp nhận khác cần nội dung hiện tại, `restore` giữ nguyên tệp và thoát `1` trừ khi bạn nêu rõ tên tệp. OMA không có bản sao cho tệp lớn hơn 10 MB, claim của phiên bản cũ hơn, hoặc bản sao đã bị `oma memory gc` xóa; `restore` sẽ thông báo và thoát `1`.
2. **Nội dung mới là đúng:** giữ nguyên mã sản phẩm và kế hoạch, rồi claim tệp mới trong một lượt chạy mới (`begin` / `spawn` kèm `verify --required`, và liệt kê tệp trong `artifacts`, hoặc trong `changedFiles` nếu tệp đã bị xóa). Lượt chạy này có thể ghi lại tệp đó. Nó kết thúc `failed` nếu thay đổi bất kỳ thứ gì khác thuộc phạm vi kiểm tra, và `partial` nếu claim bỏ sót tệp đó. Lượt này tính là một lượt thử, và OMA từ chối lượt tương tự khác cho đến khi một claim của tác vụ được chấp nhận trở lại.

### Tệp mà nhiều tác vụ cùng ghi {#files-that-several-tasks-write}

Thường thì một tác vụ sau đó là nguyên nhân của thay đổi, ví dụ khi ba tác vụ nối tiếp nhau cùng thêm một dòng vào `CHANGELOG.md`. Một tệp bàn giao không bị coi là đã thay đổi khi OMA đã chấp nhận một claim sau đó nêu đúng nội dung hiện tại của nó trong `artifacts` hoặc `changedFiles`. Điều tương tự áp dụng khi tác vụ đó đã di chuyển hoặc xóa tệp. Tác vụ trước vẫn được chấp nhận, và lý do nêu lượt chạy đứng tên cho tệp:

```json
{
  "taskId": "api",
  "status": "reused",
  "reason": "Acceptance evidence and declared inputs remain current. CHANGELOG.md has changed since this claim, and run 7d1f0c9e-… of task docs has claimed it as it is now. 1 line of the claimed version is not there any more: oma agent restore 492b44a0-… --dry-run shows it",
  …
}
```

Những dòng bị mất không tự quyết định kết quả. Nhưng hãy kiểm tra khi lý do nhắc đến chúng: tác vụ sau có thể đã ghi đè công việc của tác vụ trước, và kiểm tra không phải lúc nào cũng phát hiện ra điều đó.

Nếu ai đó sửa tệp sau claim cuối cùng trong chuỗi này, tất cả các tác vụ đó đều trở thành `blocked`, và một quyết định duy nhất giải quyết cho tất cả. Mỗi lý do đều nêu lượt chạy giữ phiên bản được chấp nhận gần nhất. Hãy khôi phục phiên bản đó hoặc claim phiên bản mới trong một lượt chạy mới của bất kỳ tác vụ nào trong số đó.

Tác vụ cuối cùng trong chuỗi cũng có thể chưa xong: agent của nó đã thêm một dòng vào `CHANGELOG.md`, rồi lượt chạy kết thúc `partial` hoặc máy bị tắt. Không ai đứng tên cho trạng thái hiện tại của tệp, và chỉ claim tiếp theo của tác vụ đó mới làm được. Vì vậy `resume` cho nó chạy trước, ngay cả trước các tác vụ mà nó phụ thuộc, miễn là các kiểm tra của chúng đạt. Chúng chờ ở trạng thái `ready` (`due: "recheck"`), và lý do nêu tên tác vụ đi trước.

Prompt của agent mới sẽ liệt kê các tệp mà lượt chạy cuối để lại ở trạng thái đã sửa, và `oma agent begin` cũng in điều tương tự ra stderr. Claim mới phải nêu các tệp này, trừ khi agent khôi phục lại nội dung đã claim. Nếu không làm cả hai, các tác vụ trước sẽ kết thúc ở `blocked`. Chúng cũng bị `blocked` khi OMA không được khởi chạy agent cho tác vụ chưa xong, ví dụ vì chính sách là `manual`. Khi đó hãy hoàn tất tác vụ kia, và chúng sẽ có hiệu lực trở lại.

Báo cáo trong `.agents/results/` chỉ thuộc về riêng lượt chạy của nó, nên thay đổi tại đó luôn cần một quyết định.

## Ví dụ khôi phục

| Tình huống | Hành động | Kết quả mong đợi |
| --- | --- | --- |
| Kiểm tra bắt buộc chưa chạy hoặc đầu vào thay đổi | Chạy `oma agent finish` hoặc `oma agent resume SESSION_ID --no-agents`. | OMA chạy các kiểm tra còn thiếu hoặc cũ. Nếu đạt, claim vẫn giữ hiệu lực mà không cần khởi chạy agent. |
| Kiểm tra bắt buộc thất bại | Trước `finish`: sửa tệp rồi chạy lại `oma agent verify RUN_ID --required`. Sau `finish`: sửa tệp rồi chạy `oma agent resume SESSION_ID --no-agents`. | OMA chạy lại kiểm tra vì có tệp thay đổi. Claim vẫn giữ hiệu lực nếu đạt, không cần claim mới hay lượt chạy mới. |
| Kiểm tra thất bại do sandbox, phiên đăng nhập cũ hoặc dịch vụ ngừng hoạt động | Xử lý nguyên nhân đó rồi chạy `oma agent resume SESSION_ID --no-agents --rerun-failed`. | OMA chạy lại các kiểm tra đã thất bại trên cùng các tệp đó. Claim vẫn giữ hiệu lực nếu đạt, không cần claim mới hay lượt chạy mới. |
| Tệp bàn giao thay đổi sau claim | Chạy lệnh `oma agent restore` trong lý do, trước tiên với `--dry-run`, hoặc claim nội dung mới trong lượt chạy mới. | Khôi phục giúp claim quay lại `reused`; lượt chạy mới claim nội dung mới. |
| Tiến trình dừng trước khi viết claim | Lượt chạy gốc: kết thúc bằng claim `partial` hoặc `failed`. Lượt chạy spawn: không cần làm gì, `resume` nhận biết tiến trình đã dừng. Sau đó chạy `oma agent resume SESSION_ID --dry-run`. | Tác vụ `safe` là `ready` (`due: "agent"`); tác vụ `manual` là `blocked`. |
| Tác vụ phụ thuộc có kết quả agent mới | Chạy `oma agent resume SESSION_ID --no-agents` (hoặc không kèm `--no-agents`). | Các tác vụ phụ thuộc được kiểm tra lại trước; agent chỉ chạy nếu một kiểm tra thất bại. |
| Hợp đồng kế hoạch thay đổi | Bắt đầu phiên mới và lượt chạy mới sau khi kế hoạch ổn định. | Lượt chạy mới chụp nhanh hợp đồng mới; bằng chứng cũ không được tái sử dụng. |
| Tác vụ cần một quyết định | Ghi nhận là `blocked` hoặc liệt kê điểm mở trong `unresolved`. | Tác vụ `manual` vẫn `blocked`. Với tác vụ `safe`, `oma agent resume` sẽ khởi chạy agent, nên hãy quyết định trước hoặc dùng `--no-agents`. |

## Bước tiếp theo

- Thông báo lỗi từ `begin`, `verify`, `finish`, `restore` và `resume`: [Xử lý sự cố](./troubleshooting.md#find-your-error)
- Lỗi phân tích cú pháp, thiếu công cụ nhà cung cấp, lịch chạy và dữ liệu đánh giá cũ: [Xử lý sự cố](./troubleshooting.md)
- Định nghĩa kế hoạch với hợp đồng tác vụ: [Dự án đa tác nhân](./multi-agent-project.md)
