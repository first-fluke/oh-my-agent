---
title: Cài đặt
description: Cài đặt oh-my-agent, chọn skill và provider, hiểu các tệp project được tạo, cấu hình mặc định model và runtime, rồi xác minh thiết lập bằng oma doctor.
---

# Cài đặt

Với một task, hãy bắt đầu từ [một skill](./choose-setup.md#load-one-skill). Với hook của project và workflow của team, dùng bản cài runtime bên dưới. [Hướng dẫn thiết lập](./choose-setup.md) tách việc tải instruction, skill preset và cài đặt marketplace Claude Code.

Với Grok Bot, dùng [trang cài đặt Grok Bot](/grok-bot/). Liên kết native **Add to Grok Bot** cần listing Cursor Marketplace đã được duyệt; liên kết này chưa có khi đăng ký còn đang chờ. [Hướng dẫn cài thủ công](https://github.com/first-fluke/oh-my-agent/blob/main/integrations/grok-bot/README.md) riêng giải thích `oma install --target grok-bot` cho máy của Bot. Tích hợp runtime của Grok Build bên dưới là một target cài đặt khác.

## Cài bằng AI agent {#install-with-an-ai-agent}

Dán đoạn này vào coding agent của bạn:

```text
Install and configure oh-my-agent in this project by following this guide:
https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/docs/agent-install.md
```

[Hướng dẫn cài cho agent](https://github.com/first-fluke/oh-my-agent/blob/main/docs/agent-install.md) bao gồm chuẩn bị CLI, thiết lập project không tương tác và xác minh bằng `oma doctor`.

## Điều kiện tiên quyết

- **IDE hoặc CLI có AI**: ít nhất một host được hỗ trợ như Claude Code, Codex CLI, Qwen Code, Antigravity CLI (`agy`), Cursor, OpenCode, Kimi Code CLI, Kiro, CommandCode, pi, GitHub Copilot hoặc Hermes
- **bun**: runtime JavaScript và trình quản lý package (script cài đặt tự cài nếu thiếu)
- **uv**: trình quản lý package Python (bootstrap script đề nghị cài khi thiếu)
- **Provider code intelligence**: `oma-code` là provider mặc định. Installer tải `oma-code`; nếu thất bại, installer vẫn tiếp tục và đưa ra cảnh báo, và `oma code install` sẽ thử lại. Khi chọn Gortex, `oma install` và `oma update` ở project mode đăng ký project với Gortex daemon (`gortex track`) nếu project chưa được theo dõi, đồng thời thêm các thư mục do OMA tạo vào danh sách loại trừ của project đó thông qua Gortex CLI; không có gì được ghi vào cây thư mục của project. Bản thân Gortex phải được cài riêng.
- Nếu chọn Serena, hãy cài riêng công cụ này và đảm bảo lệnh `serena` có trong `PATH` của MCP host. Chọn Serena bằng `oma install --code-intelligence serena`. OMA đăng ký Serena qua stdio mà không tải `oma-code` hay khởi động dịch vụ nền.

Installer nhóm các tích hợp theo capability. Vendor hook gồm Antigravity, Claude, Codex, CommandCode, Copilot, Cursor, Grok, Kimi, Kiro và Qwen; OpenCode và pi dùng extension bridge; Hermes nhận link skill; ZCode nhận MCP server. Bạn có thể chọn nhiều vendor, nhưng task đầu tiên chỉ cần host bạn định dùng.

---

## Phương pháp 1: cài một dòng {#method-1-one-liner-install}

```bash
# macOS / Linux
curl -fsSL https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/apps/cli/install.sh | bash
```

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/apps/cli/install.ps1 | iex
```

Hai bootstrap script hoạt động giống nhau:
1. Phát hiện platform của bạn (macOS, Linux hoặc Windows)
2. Kiểm tra bun và uv, rồi cài khi thiếu
3. Cài lệnh `oma` ở phạm vi global bằng `bun install --global oh-my-agent`, trừ khi `oma` đã có trong PATH (hook và workflow sẽ gọi lệnh này)
4. Chạy installer tương tác để chọn preset và provider
5. Tạo `.agents/` với các skill và cấu hình bạn đã chọn
6. Thiết lập lớp tích hợp runtime (hook, symlink, setting cho vendor được phát hiện)
7. Cấu hình code-intelligence và memory MCP server

Bootstrap vẫn tiếp tục sau lỗi dependency tùy chọn và báo các lệnh cần chạy tiếp. AgentMemory là semantic-memory provider mặc định. Nếu cài đặt, khởi động hoặc health check của AgentMemory thất bại, `oma install` và `oma update` sẽ cảnh báo và vẫn hoàn tất; hãy chạy `oma memory status` và `oma memory setup --start` để sửa. Chọn `providers.semantic_memory: none` hoặc `honcho`, hoặc đặt `OMA_NO_AGENTMEMORY=1`, sẽ bỏ qua bước chuẩn bị AgentMemory tự động. Sau khi installer hoàn tất, hãy chạy `oma doctor`.

### Những việc installer cũng làm theo mặc định {#what-the-installer-also-does-by-default}

- **Browser MCP Aside**: được chọn sẵn trong phần thiết lập tương tác, và nếu còn thiếu thì được cài bằng `curl -fsSL https://releases.aside.com/install.sh | bash`, nhưng chỉ khi bạn giữ lựa chọn đó. Bỏ chọn ở bước browser MCP hoặc sau này bằng `oma update mcp`.
- **AgentMemory service**: `bun install -g @agentmemory/agentmemory`, được đăng ký làm login service (launchd, systemd user unit hoặc Windows scheduled task).
- **Ghi ra ngoài project**: `~/.claude.json` (đánh dấu project là workspace Claude Code đáng tin cậy), `~/.cursor/cli-config.json` (tắt commit attribution của Cursor), `~/.grok/config.toml` (telemetry) và `~/.gemini/antigravity-cli/` (HUD), mỗi file chỉ dành cho vendor đã chọn. Việc link skill vào các thư mục vendor trong thư mục home (Antigravity, Hermes, Kimi) sẽ hỏi trước.
- **Opt-out telemetry**: Claude `DISABLE_TELEMETRY=1` (cũng tắt luôn Claude Code Remote Control) và thống kê sử dụng của Gemini, Qwen, Codex và Grok. Đặt `telemetry: true` để giữ mặc định của vendor.
- **Setting của Claude Code**: các key chưa được đặt trong `.claude/settings.json` sẽ được điền vào, gồm `skipDangerousModePermissionPrompt: true`, `effortLevel: high`, `cleanupPeriodDays: 180` và các env flag tắt auto memory, adaptive thinking, báo cáo lỗi và chỉ dẫn git tích hợp sẵn. Giá trị bạn đã đặt sẽ được giữ nguyên.
- **Lệnh chạy mà không hỏi**: `git add`, `ls`, `oma` và các công cụ của `oma-code` trong Claude Code (`permissions.allow` trong `.claude/settings.json`), `ls` và `oma` trong Qwen Code (`.qwen/settings.json`). Để được hỏi lại, hãy lặp lại mục đó trong `permissions.ask`; mục bạn chỉ xóa đi sẽ quay lại ở lần `oma update` tiếp theo.
- **Co-author trailer**: commit attribution của Claude Code trở thành `Co-Authored-By: First Fluke <our.first.fluke@gmail.com>`, và PR có thêm dòng "Generated with oh-my-agent". Đặt `scm.co_author.enabled: false` để tắt. Khi đó trailer và dòng PR riêng của Claude Code cũng được tắt: nếu bạn chưa đặt nội dung của mình, oma ghi `attribution.commit: ""` và `attribution.pr: ""` vào `.claude/settings.json` (với bản cài đặt toàn cục là `~/.claude/settings.json`). Nếu bật lại, hãy xóa cả hai key này, vì oma không thay thế nội dung trống.
- **Tắt commit trailer gốc**: bất kể `scm.co_author` đặt gì, `.github/copilot/settings.json` nhận `includeCoAuthoredBy: false` cho Copilot CLI, còn `.commandcode/settings.json` nhận `attribution.commit: ""` để Command Code không còn thêm `Co-authored-by: CommandCodeBot`. Bản cài đặt toàn cục ghi thiết lập Command Code vào `~/.commandcode/settings.json`; thiết lập Copilot chỉ áp dụng theo từng dự án.
- **Commit-msg guard**: `.githooks/commit-msg` từ chối các địa chỉ `Co-authored-by` không có trong `.githooks/co-authors.allow` hoặc `scm.co_author.email`. Chỉ lần cài đặt đầu tiên của dự án mới đặt `git config --local core.hooksPath .githooks`, và chỉ khi giá trị này chưa được đặt và không có gì khác quản lý hook (hk, husky, lefthook, pre-commit hoặc các tệp trong `.git/hooks`); nếu không, oma sẽ in ra cách bật guard. Nếu một bản phát hành trước đã đặt giá trị này và các hook của bạn không còn chạy, hãy chạy `git config --unset core.hooksPath`. Đặt `scm.co_author.enforce_hook: false` nếu không muốn dùng.
- **Cập nhật ở chế độ nền**: `oma update` cập nhật `oma` CLI ở chế độ nền (`auto_update_cli: false` hoặc `OMA_SKIP_VERSION_CHECK=1` để dừng) và tải `oma-code` tương ứng.
- **Các lần chạy không tương tác** (`-y`, `OMA_YES=1`, `CI=true`) dùng preset cài đặt đã lưu khi cài lại, hoặc mọi skill trong trường hợp khác, trừ khi `--preset` chọn preset khác (một gói vai trò hoặc preset skill cũ), cộng `model_preset: auto` và Python làm ngôn ngữ backend. Chúng không chọn browser MCP nào (và bỏ qua script cài Aside) trừ khi một mục đã lưu trong `mcp.devtools_browsers` hoặc một gói vai trò như `marketing` đã chọn sẵn. Một lần chạy mới không giám sát mà không có `--preset` sẽ cài mọi skill nhưng không ghi `preset:` đã lưu; truyền `--preset all` để lưu lựa chọn đó.

---

## Phương pháp 2: cài thủ công qua bunx {#method-2-manual-install-via-bunx}

```bash
bunx oh-my-agent@latest
```

Lệnh này khởi chạy installer tương tác mà không bootstrap dependency. Bạn cần cài bun trước.

Installer hỏi preset cài đặt trước, rồi cho phép bạn điều chỉnh từng giá trị đã điền sẵn. Các gói vai trò được định nghĩa trong `apps/cli/platform/install-presets.ts`; các preset cũ chỉ gồm skill được định nghĩa trong `PRESETS` tại `apps/cli/constants/skill-data.ts`. Hai lớp chỉ dùng chung một tên `--preset`, là `all`, đều chỉ cùng danh sách đầy đủ mọi skill:

### Preset {#presets}

Chọn preset khớp với công việc mà repository cần. Tên skill bên dưới đã bỏ tiền tố `oma-`.

**Preset cài đặt theo vai trò** trả lời nhiều câu hỏi cùng lúc: chúng điền sẵn danh sách skill, lựa chọn MCP trình duyệt DevTools và provider code-intelligence, đồng thời mang chính sách skill mới mà `oma update` áp dụng sau này. Mỗi giá trị điền sẵn vẫn có thể ghi đè riêng tại prompt của nó (hoặc bằng cờ provider tương ứng) ở chế độ tương tác; lựa chọn provider hoặc trình duyệt đã lưu vẫn thắng giá trị điền sẵn khi cài lại.

| Preset | Chọn khi project là | Skill bao gồm | Lựa chọn MCP trình duyệt điền sẵn | Code intelligence | Skill mới khi cập nhật |
|--------|-------------------------------|-----------------|------------------|-------------------|----------------------|
| **all** | Bất kỳ project nào, hoặc khi bạn muốn mọi workflow hoạt động ngay | Mọi skill trong registry (33) | Prompt mặc định (Aside được chọn sẵn khi tương tác; không chọn khi không giám sát trừ khi đã lưu) | `oma-code` | Giữ lại (hành vi của `--with-new-skills`) |
| **engineer** | Một repository phần mềm: triển khai, review, gỡ lỗi, hạ tầng và workflow của repo | architecture, backend, brainstorm, db, debug, design, dev-workflow, docs, explanation, frontend, mobile, observability, orchestration, pm, qa, refactor, scm, search, security, tf-infra, unslop (21) | Prompt mặc định | `oma-code` | Không tự cài; truyền `--with-new-skills` để thêm |
| **researcher** | Nghiên cứu tài liệu, thị trường hoặc học thuật và viết học thuật | academic-writing, explanation, hwp, market, pdf, scholar, scm, search, translation (9) | Không điền sẵn (lựa chọn đã lưu vẫn thắng) | `oma-code` | Không tự cài; truyền `--with-new-skills` để thêm |
| **marketing** | Nghiên cứu thị trường, thiết kế hình ảnh, sản xuất nội dung và bài thuyết trình | design, image, market, pm, scm, slide, translation, unslop, video, voice (10) | Điền sẵn Chrome DevTools (lựa chọn đã lưu vẫn thắng) | `oma-code` | Không tự cài; truyền `--with-new-skills` để thêm |

Một gói vai trò chọn trong prompt tương tác hoặc qua `--preset all|engineer|researcher|marketing` được lưu ở cấp cao nhất dưới khóa `preset:` trong `.agents/oma-config.yaml`. Nó được áp dụng lại bởi `oma update` (đọc chính sách skill mới) và `oma update mcp` (áp dụng lại lựa chọn trình duyệt mặc định khi chưa có lựa chọn trình duyệt đã lưu); truyền `--preset <name>` cho `oma update` hoặc `oma update mcp` để ghi đè và lưu gói khác. Khi cài lại không tương tác, gói đã lưu sẽ được dùng lại. Một lần chạy không tương tác mới mà chưa có gói đã lưu sẽ cài mọi skill nhưng không ghi `preset:`; truyền `--preset all` để lưu lại.

**Preset cũ chỉ gồm skill** vẫn được `--preset` chấp nhận cho các script hiện có. Chúng chỉ chọn trục skill: không điền sẵn MCP trình duyệt, provider code-intelligence hay chính sách skill mới, và không được lưu thành `preset:`. File dùng chung, agent, workflow, hook và thiết lập provider vẫn theo installer runtime, và cài lại với preset nhỏ hơn vẫn giữ các skill đã cài trước đó.

| Preset | Chọn khi project là | Skill bao gồm | Số lượng |
|--------|-------------------------------|-----------------|-------|
| **fullstack** | Client web và mobile có backend và hạ tầng Terraform | architecture, brainstorm, design, frontend, unslop, backend, mobile, db, pm, qa, orchestration, debug, scm, tf-infra, dev-workflow | 15 |
| **fullstack-web** | Web frontend có backend và database | architecture, brainstorm, design, frontend, unslop, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 13 |
| **fullstack-mobile** | Ứng dụng mobile có backend và database | architecture, brainstorm, design, mobile, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 12 |
| **frontend** | Chỉ web UI | architecture, brainstorm, design, frontend, unslop, pm, qa, orchestration, debug, scm | 10 |
| **backend** | API hoặc service có database | architecture, brainstorm, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 10 |
| **mobile** | Chỉ ứng dụng mobile | architecture, brainstorm, mobile, pm, qa, orchestration, debug, scm | 8 |
| **devops** | Công việc hạ tầng, CI/CD và observability | architecture, brainstorm, tf-infra, dev-workflow, observability, pm, qa, orchestration, debug, scm | 10 |
| **security** | Quét bảo mật, review mã và khắc phục | security, architecture, qa, debug, refactor, scm | 6 |
| **research** | Paper, nghiên cứu thị trường và chuyển đổi PDF/HWP/Office | scholar, market, pdf, hwp, academic-writing, search, translation, scm | 8 |
| **content** | Design asset, hình ảnh, giọng nói và nội dung viết | design, image, voice, academic-writing, translation, unslop, scm | 7 |

Preset là các bundle skill, không tạo một định nghĩa subagent cho mỗi skill. Preset `all` mở rộng từ registry skill đang chạy, nên danh sách có thể tăng cùng repository. Các gói vai trò tuyển chọn và preset domain cũ chỉ bao gồm skill cần cho trọng tâm đó.

Chọn preset từ dòng lệnh:

```bash
oma install --preset engineer --yes
oma install --preset researcher --yes
oma install --preset marketing --yes
oma install --preset frontend --yes # legacy skill-only preset
```

`--preset` dùng tên các gói vai trò và tên cũ trong các bảng trên và được ưu tiên hơn prompt preset và skill tương tác cùng mặc định `all` khi không tương tác. Tên không xác định bị từ chối trước khi cài đặt bắt đầu. Bỏ qua tùy chọn này thì hỏi preset khi tương tác và giữ luồng chọn hiện có khi không giám sát. Chọn tùy chỉnh chỉ có trong menu tương tác; `--preset` không chấp nhận `custom` và giá trị rỗng. Ở chế độ tương tác, các skill điền sẵn của một gói vai trò vẫn có thể tinh chỉnh khi installer hỏi bạn có muốn tùy biến chúng không.

Sau khi cài, hãy đọc danh sách skill đã chọn và báo cáo workflow còn dùng được. Một workflow chỉ được đưa ra khi các manifest skill bắt buộc có tên và mô tả hợp lệ. Skill hiện có được giữ lại có thể đáp ứng các yêu cầu đó. Tham chiếu có điều kiện được báo riêng và không mở rộng preset đã chọn. Kiểm tra này bao quát manifest; tool, provider, credential và việc thực thi vẫn cần kiểm tra riêng.

### Workflow cần skill nằm ngoài preset {#workflows-that-need-skills-outside-a-preset}

Mọi preset đều sao chép định nghĩa workflow và agent. Command và prompt chỉ được đưa ra cho workflow có đủ skill bắt buộc. Ví dụ, bản cài frontend mới để `/docs` không dùng được vì thiếu `oma-docs`, trong khi `/work` và `/ultrawork` vẫn dùng được: skill PM, QA và orchestration của preset đã đáp ứng yêu cầu đầu vào của chúng. Các gói vai trò tuân theo cùng quy tắc: bản cài `engineer` mới đáp ứng `/docs`, `/explain` và `/security`, bản cài `researcher` mới đáp ứng `/explain` nhưng không đáp ứng `/plan` hay `/review` (vì không có PM lẫn QA), còn bản cài `marketing` mới đáp ứng `/video` và `/plan` nhưng không đáp ứng `/review`. Installer báo skill còn thiếu mà không chuyển sang `all`.

| Workflow | Skill đầu vào bắt buộc | Preset có các skill đó |
|----------|-------------|-------------------------|
| `/oma-mode` | không có | mọi preset |
| `/work`, `/ultrawork` | oma-pm, oma-qa | all, engineer, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops |
| `/docs` | oma-docs | all, engineer |
| `/explain` | oma-explanation | all, engineer, researcher |
| `/security` | oma-security | all, engineer, security |
| `/recap` | oma-recap | all |
| `/video` | oma-video | all, marketing |
| `/design` | oma-design | all, engineer, marketing, fullstack, fullstack-web, fullstack-mobile, frontend, content |
| `/architecture` | oma-architecture | all, engineer, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops, security |
| `/plan` | oma-pm | all, engineer, marketing, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops |
| `/review` | oma-qa | all, engineer, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops, security |
| `/scm` | oma-scm | mọi preset |

Tham chiếu theo nhánh vẫn mang tính tham khảo. Ví dụ, `/convert` chọn tool PDF, HWP hoặc video sau khi xem input; `/oma-mode` và `/ultrawork` có thể cần `oma-refactor` cho nhánh refactor. Các tham chiếu này không phải yêu cầu đầu vào vô điều kiện.

Chạy `oma doctor` để chẩn đoán manifest thiếu hoặc không hợp lệ. Để thêm skill còn thiếu, chạy `oma install` và chọn **Select individually**. Sau khi sửa manifest, chạy `oma link` để làm mới việc đưa workflow ra; cài lại cũng làm mới. Với cài đặt global của OMA, dùng scope `--global` tương ứng. Command của người dùng hiện có được giữ khi các command OMA không dùng được bị gỡ.

### Plugin theo domain {#domain-plugins}

Người dùng marketplace Claude Code có thể chọn một entry domain sau khi thêm marketplace `oh-my-agent`:

```bash
claude plugin install oma-frontend@oh-my-agent
# Alternatives: oma-security@oh-my-agent, oma-research@oh-my-agent
```

Các entry domain chứa các skill frontend, security hoặc research, cùng một lựa chọn native agent tương ứng. Mỗi entry cũng có lệnh cho từng workflow mà các skill đó chạy được, ví dụ `/oma-security:security`. Bootstrap session của chúng truyền preset đó cho installer runtime. Thiết lập runtime dùng chung và các skill đã cài hiện có tuân theo hành vi installer mô tả ở trên. Entry `oma` giữ nguyên plugin đầy đủ. Cùng các root domain đó được khai báo trong catalog marketplace Codex được sinh ra, và trong catalog Grok Build cùng ZCode. Antigravity CLI (`agy plugin install ./antigravity-plugin` trên cây đã emit hoặc asset release `oma-antigravity-plugin.tar.gz`), Grok Build CLI, ZCode và Kimi Code (`/plugins install`) mỗi cái đọc manifest được sinh riêng; xem [Host plugin tương thích Claude](../guide/vendor-capabilities.md#claude-compatible-plugin-hosts) để biết bước chính xác theo từng host.

Các job CI của host được ghim đăng ký marketplace cục bộ trên runner mới, cài entry domain và kiểm tra inventory thu được. Các kiểm tra này chạy không gọi model. Credential runtime, provider bên ngoài và task đầu tiên thành công vẫn cần xác minh riêng. Kiểm tra release cũng yêu cầu cả hai manifest trong mỗi root domain khớp phiên bản CLI và có updater phiên bản của Release Please.

Tài nguyên dùng chung (`_shared/`) luôn được cài đặt bất kể preset. Chúng gồm định tuyến cốt lõi, tải context, result contract và protocol memory.

### Những gì được tạo

Sau khi cài đặt, project của bạn sẽ có:

```text
.agents/
├── oma-config.yaml          # Your preferences
├── mcp.json                 # MCP server configuration
├── skills/
│   ├── _shared/             # Shared resources (always installed)
│   │   ├── core/            # skill-routing, context-loading, etc.
│   │   ├── runtime/         # memory-protocol, result-contract
│   │   └── conditional/     # experiments, diagram-engine, etc.
│   ├── oma-frontend/        # Per preset
│   │   ├── SKILL.md
│   │   └── resources/
│   └── ...                  # Other selected skills
├── workflows/               # Workflow definitions (all 20, every preset)
├── agents/                  # Subagent definitions (all 12, every preset)
├── hooks/                   # Hook sources (core/, variants/)
├── rules/                   # Project rules
├── results/                 # Plans and agent results (populated by workflows)
└── state/                   # Persistent workflow and coordination state
    └── memories/            # Runtime coordination state

.claude/
├── settings.json            # Vendor settings, when Claude Code is selected
├── hooks/
│   ├── oma-hook.sh          # Generated wrapper for the in-process hook chain
│   └── hud.ts               # Optional [OMA] statusline indicator
├── skills/                  # Symlinks → .agents/skills/
└── agents/                  # Generated native subagent files, when supported
```

Installer chỉ tạo thư mục vendor cho host bạn chọn. Nguồn hook vẫn nằm trong `.agents/hooks/core/`; tệp vendor được tạo là output tích hợp.

---

## Phương pháp 3: cài global {#method-3-global-install}

Để dùng ở cấp CLI (spawn agent, chẩn đoán), cài oh-my-agent global:

:::note
Phần này cài lệnh `oma`. Nó không giống `oma install --global`, lệnh cài skill, workflow và rule vào OMA global home (`~/.oma/.agents/`) cho mọi project. Xem [Cài đặt global](../guide/global-install.md).
:::

### Homebrew (macOS/Linux)

```bash
brew install oh-my-agent
```

### npm / bun global

```bash
bun install --global oh-my-agent
# or
npm install --global oh-my-agent
```

Cách này cài lệnh `oma` global, cho phép truy cập mọi lệnh CLI từ bất kỳ thư mục nào:

```bash
oma doctor # Health check
oma doctor --profile # Show resolved model/CLI per dispatch role
oma agent spawn # Spawn agents from terminal
oma agent status # Check agent status
oma agent review # Code review via an external CLI
oma docs verify # Check documentation references
oma skill audit # Audit skill routing descriptions
oma stats get # Session statistics
oma recap # Conversation history recap across AI tools
oma link # Regenerate vendor-native files from `.agents/` SSOT
oma update # Update installed skills from the registry
oma verify agent <agent-type> # Verify agent output (build/test/scope/secrets)
oma describe # Introspect CLI commands as JSON
oma memory init # Initialize coordination memory schema
oma auth status # Check CLI auth status
oma search # Mechanical search primitives
oma image # Multi-vendor AI image generation
oma video # Video generation and capture
oma voice # Speech and transcription through a local app
oma slide # Presentation generation and export
```

`oma` là viết tắt của `oh-my-agent`. Cả hai đều có thể dùng làm lệnh CLI.

---

## Cài đặt công cụ CLI có AI

Bạn cần cài ít nhất một công cụ CLI có AI. oh-my-agent hỗ trợ nhiều vendor và cho phép phối hợp chúng bằng cách dùng CLI khác nhau cho các agent khác nhau thông qua ánh xạ agent-CLI.

### Claude Code

```bash
curl -fsSL https://claude.ai/install.sh | bash
# or
npm install --global @anthropic-ai/claude-code
```

Xác thực tự động ở lần chạy đầu. Claude Code dùng `.claude/` cho hook và setting, còn skill được symlink từ `.agents/skills/`.

### Codex CLI

```bash
bun install --global @openai/codex
# or
npm install --global @openai/codex
```

Sau khi cài, chạy `codex login` để xác thực.

### Qwen CLI

```bash
bun install --global @qwen-code/qwen-code
```

Sau khi cài, chạy `/auth` trong CLI để xác thực.

### Antigravity CLI (`agy`)

```bash
curl -fsSL https://antigravity.google/cli/install.sh | bash
```

`agy` xử lý xác thực ở lần chạy đầu. Binary là `agy`. Trong môi trường headless, thay vào đó đặt biến môi trường `ANTIGRAVITY_API_KEY`. `oma doctor` báo trạng thái auth qua `~/.gemini/antigravity-cli/cache/onboarding.json`.

---

## oma-config.yaml

Lệnh `oma install` tạo `.agents/oma-config.yaml`. Đây là tệp cấu hình trung tâm cho mọi hành vi của oh-my-agent:

```yaml
# Required
language: en
model_preset: auto          # follows the current runtime's native model settings

# Optional — date/time preferences
date_format: ISO
timezone: Australia/Sydney  # omit to use the system timezone

# Optional — auto-update the CLI in background
auto_update_cli: true
telemetry: false

# Optional — capability providers (defaults are context7/native/oma-code/agentmemory)
# providers:
#   docs: context7
#   web: native
#   code_intelligence: oma-code
#   code_intelligence_guard: block   # deny native Grep/Glob/rg while the provider is available (off to disable)
#   semantic_memory: agentmemory

# Optional — browser DevTools MCP. Omit to preserve the current setup.
# mcp:
#   devtools_browsers: [aside]

# Optional — partial override per agent (object-only, shallow merge)
agents:
  backend: { model: openai/gpt-6.1-terra, effort: high }
  qa:      { model: anthropic/claude-sonnet-5-6 }

# Optional — user-defined model slugs
# models:
#   my-fast:
#     cli: antigravity
#     cli_model: "Gemini 3.8 Flash (Medium)"
#     supports: { thinking: true }
```

### Tham chiếu field

| Field | Kiểu | Bắt buộc | Mô tả |
|-------|------|----------|-------------|
| `language` | string | Có | Mã ngôn ngữ phản hồi. Hỗ trợ en, ko, ja, zh, es, fr, de, pt, ru, nl, pl. |
| `model_preset` | string | Có | Key [model preset](./glossary.md#model-preset) đang hoạt động. `auto` theo runtime hiện tại; key cố định gồm `free`, `antigravity`, `claude`, `codex`, `qwen`, `cursor`, `kiro` và `mixed`. Xem [Cấu hình model theo từng agent](../guide/per-agent-models.md). |
| `preset` | string | Không | Preset cài đặt theo vai trò đã lưu (`all`, `engineer`, `researcher` hoặc `marketing`) được chọn khi cài đặt. `oma update` áp dụng lại chính sách skill mới và `oma update mcp` áp dụng lại lựa chọn trình duyệt mặc định; truyền `--preset` cho một trong hai lệnh để ghi đè và lưu gói mới. Xem [Preset](#presets). Field này tách biệt với `model_preset`. |
| `agents` | map | Không | Override model theo role; `agents.default` giữ `cli` (chỉ `oma agent spawn` đọc: vendor được spawn khi không xác định được runtime) cùng `effort`, `thinking` và `memory` mặc định. |
| `providers` | map | Không | Capability provider: `code_intelligence` (`oma-code`, `gortex` hoặc `serena`), `code_intelligence_guard` (`block` hoặc `off`), `docs` (`context7`), `web` (`native` hoặc `brave`) và `semantic_memory` (`agentmemory`, `honcho` hoặc `none`); các section credential của chúng (`brave`, `exa`, `honcho`); và các LLM provider có tên như `free` (gateway FreeLLMAPI mà `model_preset: free` dùng). Giữ API key trong biến môi trường. |
| `date_format` | string | Không | Định dạng timestamp (`ISO`, `US`, `EU`). Mặc định: `ISO`. |
| `timezone` | string | Không | Định danh timezone (ví dụ `Asia/Seoul`). Giá trị bỏ trống dùng timezone của hệ thống host. |
| `auto_update_cli` | boolean | Không | `oma update` có cập nhật luôn CLI hay không. Lệnh chờ trình quản lý gói và kiểm tra phiên bản mà PATH chọn. Mặc định: `true` (tắt bằng `false`). Nếu CLI cũ hơn asset của dự án, `oma update` cập nhật CLI trước và yêu cầu bạn chạy lại; nếu không được, nó dừng mà không thay đổi asset. |
| `telemetry` | boolean | Không | Cho phép telemetry của vendor. Mặc định: `false`. |
| `agents` | map | Không | Override từng agent một phần (object-only `AgentSpec`). Merge nông lên default của preset. |
| `models` | map | Không | Slug model do người dùng định nghĩa, trước đây nằm trong `models.yaml`. |
| `mcp.devtools_browsers` | list | Không | Browser cho DevTools MCP: `aside`, `chrome`, `ego` hoặc `firefox`. Bỏ trống để giữ setup hiện có; `[]` tắt rõ ràng browser server. |

> **Định dạng cấu hình:** OMA đọc cấu hình dùng chung từ `.agents/oma-config.yaml`. Dùng `.agents/oma-config.local.yaml` cho thiết lập riêng trên máy. Các lệnh cài đặt, liên kết và cập nhật thêm file này vào `.gitignore`. File cục bộ không hợp lệ sẽ làm dừng quá trình nạp cấu hình. `OMA_MODEL_PRESET` ghi đè giá trị trong file cho process hiện tại.

### Resolve vendor

Khi spawn agent, CLI resolve setting theo hai bước: `agents.<id>`, rồi đến runtime (`model_preset: auto`) hoặc entry của preset tích hợp đã chọn cho role đó. Role mà preset không liệt kê sẽ theo runtime. Với `model_preset: auto`, cấu hình native của runtime hiện tại cung cấp model; runtime không biết sẽ fallback về `agents.default.cli`. Xem [Cấu hình model theo từng agent](../guide/per-agent-models.md) để biết ma trận đầy đủ.

---

## Xác minh: `oma doctor`

Sau khi cài đặt và setup, hãy xác minh mọi thứ hoạt động:

```bash
oma doctor
```

Lệnh này kiểm tra:
- CLI host đã chọn được cài đặt và có thể truy cập; tool tùy chọn được báo riêng
- Entry MCP server đã cấu hình hợp lệ (ví dụ `oma-code`, Gortex, Serena, Context7 hoặc DevTools)
- Tệp skill tồn tại và frontmatter SKILL.md hợp lệ
- Symlink và hook script trỏ tới target hợp lệ
- Hook được cấu hình đúng trong tệp setting của vendor
- Provider code-intelligence và memory đã chọn có thể truy cập (với Gortex, còn kiểm tra project hiện tại có nằm trong tập được daemon theo dõi hay không)
- Với Serena, `oma doctor` kiểm tra `PATH` và mục MCP.
- `oma-config.yaml` hợp lệ với các field bắt buộc

Nếu có vấn đề, `oma doctor` chỉ ra mục thiếu hoặc không hợp lệ và tách blocker của task đầu tiên khỏi cảnh báo tích hợp tùy chọn.

Để kiểm tra model và CLI đã resolve cho từng agent, chạy:

```bash
oma doctor --profile
```

Xem [Cấu hình model theo từng agent](../guide/per-agent-models.md) để biết ma trận đầy đủ và chi tiết migration.

---

## Cập nhật

### Cập nhật CLI

```bash
oma update
```

Lệnh này cập nhật CLI oh-my-agent global lên phiên bản mới nhất.

### Cập nhật skill của project

Skill và workflow trong project có thể cập nhật qua GitHub Action (`apps/update-action/`) để tự động hóa, hoặc bằng cách chạy lại installer:

```bash
bunx oh-my-agent@latest
```

Installer phát hiện cài đặt hiện có và đề nghị cập nhật, đồng thời giữ lại `oma-config.yaml` và mọi cấu hình tùy chỉnh.

---

## Tiếp theo

Mở project bằng IDE hoặc CLI có AI đã chọn và bắt đầu dùng oh-my-agent. Định tuyến skill phụ thuộc vào host; hook đã bật có thể phát hiện workflow. Hãy thử:

```text
"Build a login form with email validation using Tailwind CSS"
```

Hoặc dùng lệnh workflow:

```text
/plan authentication feature with JWT and refresh tokens
```

Xem [Hướng dẫn sử dụng](/docs/guide/usage) để biết ví dụ chi tiết, hoặc tìm hiểu [Các agent](/docs/core-concepts/agents) để biết mỗi specialist làm gì. Nếu bước cài đặt hoặc một hook không hoạt động như mong đợi, xem [Khắc phục sự cố](../guide/troubleshooting.md).
