---
title: "Lệnh CLI"
description: "Tham chiếu đầy đủ cho mọi lệnh CLI của oh-my-agent, gồm cú pháp, tùy chọn và ví dụ theo từng nhóm."
---

# Lệnh CLI

Sau khi cài đặt toàn cục (`bun install --global oh-my-agent`), dùng `oma` hoặc `oh-my-agent`. Để dùng một lần mà không cần cài đặt, chạy `npx oh-my-agent`.

Có thể đặt biến môi trường `OH_MY_AG_OUTPUT_FORMAT` thành `json` để JSON trở thành đầu ra mặc định trên các lệnh dùng chung tùy chọn `--json` / `--output`. Một `--output text` tường minh vẫn được ưu tiên.

Nếu một lệnh thất bại với `Unknown command`, `Unexpected argument` hoặc `Removed option`, xem [Cách viết đã bị loại bỏ](#aliases) trên trang này; với các sự cố về cài đặt, hook và runtime, xem [Khắc phục sự cố](../guide/troubleshooting.md).

## Bắt đầu từ một task

Chọn lệnh nhỏ nhất đủ để trả lời câu hỏi của bạn. Mỗi lệnh bên dưới in ra một đường dẫn hoặc báo cáo mà bạn có thể kiểm tra trước khi chuyển sang bước tiếp theo.

| Tác vụ | Bắt đầu tại đây | Kết quả mong đợi |
|:-----|:-----------|:----------------|
| Cài đặt hoặc sửa chữa một project | `oma install` rồi `oma doctor` | Các tài nguyên đã cài đặt và một báo cáo sức khỏe; dùng `oma doctor --profile` khi câu hỏi liên quan đến việc phân giải model. |
| Tìm một lệnh hoặc tùy chọn từ agent | `oma describe` hoặc `oma describe "image generate"` | JSON mô tả đối số, tùy chọn và các lệnh lồng nhau. |
| Tạo ảnh | `oma image generate "<prompt>" --output json` | Đường dẫn ảnh và một manifest trong `.agents/results/images/`. |
| Lập kế hoạch hoặc render video | `oma video generate "<brief>" --dry-run` | Một run directory chứa các artifact lập kế hoạch; chỉ compose và render sau khi composition đã được author. |
| Tạo speech hoặc transcribe audio | `oma voice say "<text>" --profile <name>` hoặc `oma voice transcribe <file>` | File WAV hoặc transcript Markdown, mỗi loại kèm manifest, trong `.agents/results/voice/`. |
| Tạo một code explainer tương tác | `/explain` | Một artifact HTML tự chứa (self-contained) đã được validate trong `.agents/results/explain/`. |
| Kiểm tra một HTML explainer | `oma explain validate <file>` | Kiểm tra mang tính tất định đối với file HTML tự chứa. |
| Nghiên cứu tín hiệu cộng đồng | `oma market detect-trap "<topic>"` | Một kết quả preflight; chỉ tiếp tục với `oma market resolve --output json` và lần chạy upstream khi preflight pass. |
| Chuyển đổi hoặc kiểm tra một bài báo khoa học | `oma scholar search "<query>"` | Kết quả tìm kiếm từ Knows, OpenAlex hoặc Semantic Scholar; lấy sidecar bằng `oma scholar get`. |
| Xây dựng một slide deck | `oma slide create --output-dir <dir>` | Một working directory có thể author, validate, bundle và export. |
| Rà soát drift của tài liệu | `oma docs verify --json` | Một báo cáo có cấu trúc về các tham chiếu hỏng và reference index được tạo lại. |
| Lên lịch một agent định kỳ | `oma schedule create backend "<task>" --every 2h --dry-run` | Biểu thức cron đã resolve; không có gì được đăng ký cho đến khi bạn chạy lại mà không có `--dry-run`. |
| Kiểm tra chất lượng skill | `oma skill lint` hoặc `oma skill audit` | Các báo cáo offline; xem [Chọn lệnh skill](#choosing-a-skill-command) trước khi dùng bất kỳ lệnh nào gọi model. |

Các tên chuẩn bên dưới lấy từ `oma describe`. Chỉ các đường dẫn phân tách bằng dấu cách này được chấp nhận: các cách viết cũ như `slide new`, `slide viewer`, `image list-vendors`, `video list-providers`, dạng dấu hai chấm như `agent:spawn`, và các tên ngắn `viz`, `s`, `img` đều thất bại với `Unknown command` hoặc `Unexpected argument`. Xem [Bí danh và cách viết đã bị loại bỏ](#aliases).

## Bề mặt lệnh hiện tại

Dùng `--help` của từng nhóm hoặc `oma describe <path>` để xem cú pháp đối số chính xác; [Tùy chọn CLI](./options.md) chứa toàn bộ ma trận flag của registry.

| Nhóm | Đường dẫn đã đăng ký |
|:-------|:-----------------|
| `install` | `install` |
| `describe` | `describe` |
| `uninstall` | `uninstall` |
| `update` | `update`, `update mcp` |
| `link` | `link` |
| `intel` | `intel`, `intel suggest` |
| `market` | `market`, `market detect-trap`, `market resolve`, `market update`, `market run` |
| `doctor` | `doctor` |
| `profile` | `profile`, `profile list`, `profile show`, `profile create`, `profile use`, `profile run` |
| `home` | `home`, `home migrate` |
| `retro` | `retro` |
| `code` | `code`, `code install`, `code check`, `code hotspots` |
| `test-smells` | `test-smells` |
| `recap` | `recap` |
| `docs` | `docs`, `docs migrate`, `docs verify`, `docs sync`, `docs i18n`, `docs lint` |
| `emit` | `emit` |
| `cleanup` | `cleanup` |
| `verify` | `verify`, `verify agent`, `verify judge`, `verify reviews` |
| `vault` | `vault`, `vault store`, `vault get`, `vault list`, `vault delete` |
| `star` | `star` |
| `visualize` | `visualize` |
| `search` | `search`, `search providers`, `search web`, `search fetch`, `search meta`, `search media`, `search archive`, `search trust`, `search code`, `search doctor`, `search api`, `search api fetch`, `search api search`, `search rss`, `search rss fetch`, `search rss google` |
| `slide` | `slide`, `slide validate`, `slide bundle`, `slide edit`, `slide doctor`, `slide create`, `slide preview`, `slide export`, `slide export pdf`, `slide export png`, `slide export pptx`, `slide import`, `slide import pptx`, `slide asset`, `slide asset fetch-video`, `slide style`, `slide style list`, `slide style preview`, `slide style get` |
| `scholar` | `scholar`, `scholar search`, `scholar resolve`, `scholar get`, `scholar cite`, `scholar lint` |
| `image` | `image`, `image generate`, `image edit`, `image doctor`, `image vendor`, `image vendor list` |
| `video` | `video`, `video generate`, `video doctor`, `video compose`, `video render`, `video provider`, `video provider list` |
| `voice` | `voice`, `voice say`, `voice transcribe` |
| `explain` | `explain`, `explain render`, `explain lint`, `explain patch`, `explain components`, `explain validate` |
| `help` | `help` |
| `version` | `version` |
| `auth` | `auth`, `auth status` |
| `hook` | `hook`, `hook run`, `hook probe` |
| `state` | `state`, `state emit`, `state migrate`, `state get`, `state list`, `state repair`, `state verify`, `state decisions`, `state decisions list`, `state inject-log`, `state inject-log list`, `state inject-log get`, `state summary`, `state sync-views`, `state trajectory`, `state activate`, `state archive`, `state purge` |
| `goal` | `goal`, `goal set`, `goal status`, `goal cycle` |
| `run` | `run`, `run worktrees`, `run merge` |
| `stack` | `stack`, `stack detect` |
| `stats` | `stats`, `stats get`, `stats reset` |
| `agent` | `agent`, `agent board`, `agent context`, `agent resume`, `agent begin`, `agent verify`, `agent finish`, `agent restore`, `agent spawn`, `agent status`, `agent batch`, `agent review` |
| `model` | `model`, `model check`, `model probe`, `model propose` |
| `memory` | `memory`, `memory keys`, `memory init`, `memory setup`, `memory daemon`, `memory daemon status`, `memory daemon start`, `memory daemon stop`, `memory daemon restart`, `memory service`, `memory service install`, `memory service uninstall`, `memory status`, `memory retry`, `memory retry drain`, `memory hub`, `memory hub scope`, `memory hub sync`, `memory hub serve`, `memory import`, `memory maintain`, `memory maintain backup`, `memory maintain prune`, `memory maintain vacuum`, `memory gc`, `memory upgrade` |
| `skill` | `skill`, `skill audit`, `skill lint`, `skill eval` |
| `schedule` | `schedule`, `schedule create`, `schedule list`, `schedule delete`, `schedule run`, `schedule sync` |

Các process khác của OMA gọi một vài entry point nội bộ (`hook script`, `hook cli-update`, `schedule inspect`). Chúng vẫn chạy, nhưng help và `oma describe` ẩn chúng đi; bạn không cần chạy chúng bằng tay.

Khi một lệnh chuyển các đối số còn lại cho một công cụ khác, registry cố ý để ngỏ các tùy chọn của lệnh đó. Điều này áp dụng cho `market run` và `profile run`; hãy đọc help của upstream đã resolve trước khi chạy một thao tác làm thay đổi dữ liệu hoặc có truy cập mạng.

---

## Thiết lập và cài đặt

### install

`oma` không kèm đối số sẽ khởi chạy installer runtime tương tác. `oma install` là dạng tường minh và nhận một skill preset cùng các tùy chọn chọn provider. Để tải instruction tạm thời cho một task, dùng [Chọn cách thiết lập](../getting-started/choose-setup.md).

```bash
oma
oma install
oma install --preset frontend --yes
oma install --web-search native --code-intelligence gortex --semantic-memory agentmemory
oma install --code-intelligence serena
```

| Tùy chọn | Giá trị chấp nhận |
|:-------|:----------------|
| `--preset <name>` | Preset cài đặt theo vai trò (`all`, `engineer`, `researcher` hoặc `marketing`) hoặc preset cũ chỉ gồm skill (`frontend`, `research`, `fullstack` và các [skill preset có tên](../getting-started/installation.md#presets) khác). Chọn Custom từng skill dùng menu tương tác. |
| `--web-search <provider>` | `native`, `brave` |
| `--code-intelligence <provider>` | `oma-code`, `gortex`, `serena` |
| `--semantic-memory <provider>` | `agentmemory`, `honcho`, `none` |
| `--honcho-url <url>` | Origin của Honcho API (mặc định cho kết nối mới: `http://127.0.0.1:8000`) |
| `--honcho-workspace <id>` | ID workspace Honcho (mặc định cho kết nối mới: `oma`) |

Khi bị bỏ qua, `--web-search`, `--code-intelligence` và `--semantic-memory` giữ nguyên lựa chọn provider đã lưu. `--honcho-url` và `--honcho-workspace` cấu hình một kết nối Honcho mới khi provider đó được chọn. Flag gốc `-y, --yes` bỏ qua các prompt và dùng giá trị mặc định; `--global` nhắm tới `$OMA_HOME/.agents/` (mặc định `~/.oma/.agents/`). Bản cài đặt project vẫn ở `<cwd>/.agents/` ngay cả khi đã đặt `OMA_HOME`.

`--preset` được ưu tiên hơn prompt chọn preset tương tác và mặc định `all` khi không giám sát. Tên không xác định, giá trị rỗng và `custom` bị từ chối trước khi cài đặt. Một gói vai trò điền sẵn danh sách skill, lựa chọn MCP trình duyệt DevTools và provider code-intelligence, đồng thời được lưu ở cấp cao nhất dưới khóa `preset:` trong `.agents/oma-config.yaml`; mỗi giá trị điền sẵn vẫn có thể thay đổi ở prompt riêng của nó. Tên cũ chỉ gồm skill chỉ chọn nội dung skill. Không lớp nào lọc file dùng chung, định nghĩa workflow/agent hay hook, và cả hai đều giữ các skill đã cài khác. [Phụ thuộc workflow](../getting-started/installation.md#workflows-that-need-skills-outside-a-preset) vì vậy có thể khác bundle đã chọn.

**Hoạt động:**
1. Chạy các bước di chuyển dữ liệu không yêu cầu chọn nhà cung cấp.
2. Ở chế độ tương tác, phát hiện các công cụ agent khác và hỏi có gỡ chúng không (mặc định: giữ). `--yes`, `OMA_YES` và cài đặt CI giữ chúng; `oma update` không đề nghị gỡ.
3. Dùng `--preset` khi được cung cấp; nếu không, hỏi preset cài đặt trước ở chế độ tương tác (các skill điền sẵn có thể tinh chỉnh hoặc thay thế qua chọn Custom) và dùng lại `preset:` đã lưu khi cài đặt lại không giám sát. Lần thiết lập mới không giám sát mà không có `--preset` sẽ cài mọi skill.
4. Nếu chọn backend, hỏi biến thể ngôn ngữ (Python, Node.js, Rust, Other).
5. Hỏi cần cấu hình những CLI tool nào.
6. Tải tarball mới nhất từ registry.
7. Cài đặt tài nguyên dùng chung, workflow, config và các skill đã chọn.
8. Cài đặt vendor adaptation cho các vendor đã chọn. Xem [tác động của cài đặt](../getting-started/installation.md#what-the-installer-also-does-by-default) cho thay đổi ở project và cấp HOME.
9. Tạo symlink CLI.
10. Đề xuất git config **toàn cục** được khuyến nghị (cần xác nhận để opt-in):
    - `rerere.enabled=true` — tái sử dụng cách giải quyết merge conflict khi nhiều agent cùng làm việc
    - `init.defaultBranch=main` — branch mặc định nhất quán cho repo mới
    - Bỏ qua hoàn toàn khi dùng `--yes` / CI (thay vào đó in gợi ý sửa thủ công)
11. Đề xuất cấu hình MCP khi phù hợp.
12. Đề nghị star repo trên GitHub nếu `gh` đã được xác thực.

Tóm tắt cuối liệt kê các skill đã chọn và kiểm tra manifest skill được tham chiếu bằng các file thực sự có mặt, gồm skill được giữ lại và nhánh có điều kiện. Nó báo các tham chiếu skill của workflow/agent bị thiếu hoặc không đọc được và chỉ tới lệnh doctor cho root cài đặt đó. Đây là độ phủ manifest tĩnh; nội dung resource, tool, provider và việc thực thi không được xác minh.

**Ví dụ:**
```bash
cd /path/to/my-project
oma install --preset frontend
# Confirm the remaining runtime and provider choices
```

### doctor

Kiểm tra sức khỏe cho các bản cài đặt CLI, cấu hình MCP và trạng thái skill.

```text
oma doctor [--json] [--output <format>] [--profile]
```

**Tùy chọn:**

| Flag | Mô tả |
|:-----|:-----------|
| `--json` | Xuất dạng JSON. Lệnh thoát với mã `1` khi số `issues` trong báo cáo lớn hơn 0. |
| `--output <format>` | Định dạng đầu ra (`text` hoặc `json`) |
| `--profile` | Hiển thị ma trận sức khỏe của profile. Cho biết model slug đã phân giải, CLI và trạng thái xác thực của từng agent dựa trên `model_preset` đang hoạt động và các override `agents:`. Xem [Cấu hình model theo từng agent](../guide/per-agent-models.md). |

**Kiểm tra:**
- Cài đặt CLI: `claude`, `codex`, `qwen`, `agy`, `grok`, `kiro-cli`, `kimi` và `pi` (phiên bản và đường dẫn). CLI bị thiếu chỉ tính là vấn đề khi `vendors:` trong `oma-config.yaml` có liệt kê nó.
- Trạng thái xác thực của từng CLI.
- Cấu hình MCP của từng CLI đã cài: file đầu tiên mà host đọc và có khai báo server, project trước rồi đến user.
- Skill đã cài: những skill nào đang có và trạng thái của chúng.
- Thư mục memory store: sự tồn tại và số lượng file của `.agents/state/memories/` (project cũ hơn fallback về đường dẫn legacy `.serena/memories/`).
- Marker cài đặt kép (project so với global) và các cảnh báo liên quan.
- Git config **toàn cục** được khuyến nghị (`gitRecommended` trong JSON):
  - `rerere.enabled=true`
  - `init.defaultBranch=main`
  - Mỗi chỗ không khớp được tính vào tổng số issue (`issues` trong JSON)
- Tệp ngữ cảnh vendor của project (block OMA trong `AGENTS.md` khi đã cài Codex, Qwen hoặc Claude Code ≥ 2.1.277).
- AgentMemory, tình trạng state/hooks, các ngôn ngữ mà `oma-code` trả lời được và các bộ đếm issue liên quan.
- Skill và workflow của các vendor có trong `vendors` (`hostSkills` trong JSON): những gì còn thiếu trong thư mục mà từng vendor đọc, tức là `.agents/skills` với hầu hết vendor và thư mục riêng với Claude Code, Hermes và Kiro. Mỗi thư mục còn thiếu được tính vào tổng số issue, và `oma link` bổ sung phần thiếu.
- Các mục cũ trong thư mục vendor: link và file mà oma đã ghi, dù vendor đó có được chọn hay không. Những mục có workflow hoặc skill không còn tồn tại trong `.agents/` (`danglingWrappers` trong JSON) mở một file không tồn tại, và mỗi mục được tính vào tổng số issue. Những mục hiển thị một skill hoặc workflow lần thứ hai (`secondEntries` trong JSON) chỉ là thông báo. `oma link` xóa cả hai.
- Link mà Git đã ghi thành file văn bản (`linkTexts` trong JSON), như trên Windows khi chưa bật Developer Mode: vendor không tìm thấy gì ở đó, và OMA giữ nguyên file. Báo cáo nêu tên các link đó và các lệnh giúp khắc phục; xem [Xử lý sự cố](../guide/troubleshooting.md#find-your-error). Tất cả cộng lại được tính là một issue.
- Skill đã ngừng phát hành (`retiredSkills` trong JSON): các skill oma đã cài mà bản phát hành này không còn cung cấp. Chúng được giữ lại vì không có gì trên đĩa cho biết bạn đã sửa chúng hay chưa, và báo cáo in lệnh để xóa từng skill. Đây là thông báo, không được tính là issue.
- Skill bị liệt kê hai lần (`pluginDuplicates` trong JSON): plugin oh-my-agent của Claude Code hoặc Codex đang bật trong khi `oma install` cũng cài các skill đó cho dự án hoặc cho bạn. Báo cáo nêu tên các skill và cách tắt plugin cho dự án này. Không có gì bị tắt, và điều này không tính là vấn đề.
- Báo cáo trong Codex (`codexReports` trong JSON): dự án dùng Codex, nhưng cấu hình Codex của bạn giữ `.agents/results` và `.agents/state` ở chế độ chỉ đọc. Báo cáo nêu trang có thiết lập đó, [Quyền của Codex](../guide/codex-permissions.md). Điều này không tính là vấn đề.

**Tự sửa chữa:** Nếu phát hiện thiếu skill, `doctor` đề xuất cài đặt chúng theo cách tương tác. Nếu git config được khuyến nghị bị thiếu hoặc sai, lệnh đề xuất cùng các bản sửa toàn cục dạng opt-in mà install/update sử dụng. Khi không có terminal, hoặc với `CI=true` hay `OMA_YES=1`, lệnh không hỏi gì và báo các mục này kèm command sửa từng mục.

**Ví dụ:**
```bash
# Interactive text output
oma doctor

# JSON output for CI pipelines
oma doctor --json

# Pipe to jq for specific checks
oma doctor --json | jq '.clis[] | select(.installed == false)'

# Inspect the profile resolution matrix
oma doctor --profile
```

### update

Cập nhật skill lên phiên bản mới nhất từ registry.

```text
oma update [-f, --force] [--with-new-skills] [--ci] [-y, --yes] [--all] [--vendor <vendors>] [--preset <name>]
```

**Tùy chọn:**

| Flag | Mô tả |
|:-----|:-----------|
| `-f, --force` | Ghi đè các file config do người dùng tùy chỉnh (`oma-config.yaml`, `mcp.json`) |
| `--with-new-skills` | Cài đặt các skill mới có trong bản phát hành này; nếu không có flag này, preset cài đặt đã lưu sẽ quyết định (`all` giữ các skill mới, các gói vai trò tuyển chọn thì không), còn lại chỉ làm mới các skill đã cài. |
| `--ci` | Chạy ở chế độ CI không tương tác (bỏ qua prompt, đầu ra văn bản thuần) |
| `-y, --yes` | Bỏ qua prompt. Phạm vi vendor không đổi: chỉ các thư mục vendor đã tồn tại được cập nhật, trừ khi truyền `--all` hoặc `--vendor`. |
| `--allow-downgrade` | Thay các asset đã cài mới hơn bằng bản phát hành của CLI cũ này. Nếu không có cờ này, `oma update` trước tiên cập nhật CLI rồi dừng, hoặc thoát với lỗi và lệnh cần chạy mà không ghi asset (chế độ tương tác có thể hỏi xác nhận thay vào đó). |
| `--all` | Tạo/cập nhật mọi vendor được hỗ trợ ở phạm vi project. |
| `--vendor <vendors>` | Tạo/cập nhật các vendor cụ thể. Nhận danh sách phân tách bằng dấu phẩy, chẳng hạn `claude,qwen`. |
| `--preset <name>` | Preset cài đặt để áp dụng lại và lưu (`all`, `engineer`, `researcher` hoặc `marketing`). Nếu không có, `preset:` đã lưu quyết định chính sách skill mới. Cũng được chấp nhận dưới dạng `oma update mcp --preset <name>`, áp dụng lại lựa chọn trình duyệt mặc định của gói. |

**Hoạt động:**
1. Lấy phiên bản của CLI đang chạy làm release cần cài (`bunx oh-my-agent@25.9.0 update` cài 25.9.0).
2. So sánh với phiên bản cục bộ trong `.agents/skills/_version.json`.
3. Thoát nếu đã ở phiên bản mới nhất.
4. Tải asset `agent-skills.tar.gz` của release đó và kiểm tra checksum trước khi giải nén. Release không có asset này sẽ dừng lần chạy.
5. Giữ nguyên các file do người dùng tùy chỉnh (trừ khi dùng `--force`).
6. Sao chép các file mới đè lên `.agents/`.
7. Khôi phục các file đã giữ lại.
8. Cập nhật vendor adaptation và làm mới symlink. Theo mặc định, bước này chỉ động đến các thư mục vendor đã tồn tại trong project. Cũng ở bước này, các wrapper của oma có workflow hoặc skill không còn tồn tại trong `.agents/` sẽ bị xóa khỏi mọi thư mục vendor, kể cả vendor không được chọn và thư mục `.gemini/` đã ngừng hỗ trợ. Việc dọn dẹp này cũng chạy khi bản cài đặt đã là mới nhất.
9. Đề xuất git config **toàn cục** được khuyến nghị (cùng cơ chế opt-in như install: `rerere.enabled`, `init.defaultBranch`). Bỏ qua khi dùng `--yes` / `--ci` hoặc khi không có terminal.

**Ví dụ:**
```bash
# Standard update (preserves config)
oma update

# Force update (resets all config to defaults)
oma update --force

# CI mode (no prompts, no spinners)
oma update --ci

# CI mode with force
oma update --ci --force

# Update existing vendors without prompts
oma update --yes

# Create/update every supported project-scoped vendor
oma update --all

# Create/update only Claude and Qwen integrations
oma update --vendor claude,qwen

# Also refresh browser MCP selections
oma update mcp --ci
```

`oma update mcp` có các tùy chọn `--yes`, `--ci`, `--all`, `--vendor <vendors>` và `--preset <name>` riêng. Lệnh này chọn các browser MCP server được hỗ trợ (Aside, Chrome DevTools hoặc Firefox DevTools), hoặc ego lite CLI, cho các vendor phạm vi project đã chọn. Lệnh này cũng đồng bộ mục MCP cho `providers.code_intelligence`.

### uninstall

Xem trước hoặc gỡ bỏ các file do OMA sở hữu khỏi install root đã chọn:

```bash
oma uninstall --dry-run
oma uninstall --yes
```

`--dry-run` liệt kê những gì sẽ bị gỡ mà không thay đổi file. `--yes` bỏ qua prompt xác nhận. Lệnh giữ lại `oma-config.yaml`, `mcp.json` cùng các skill, agent, workflow và rule do bạn viết.

Trong các thư mục host, lệnh gỡ các hook, plugin, agent và rule do OMA tạo ra, các mục MCP khởi chạy `oma`, và khối OMA trong `AGENTS.md`. Các mục của riêng bạn trong cùng các file đó được giữ nguyên; bản xem trước đánh dấu những file như vậy bằng `~`. Các thiết lập khác mà OMA đã thêm như quyền, `env`, browser MCP server, các dòng `.gitignore` và `.githooks/` cũng được giữ nguyên.

Dịch vụ AgentMemory, `oma-code` và các timer mà các phiên bản cũ hơn thiết lập cho Serena phục vụ mọi dự án trên máy, nên chỉ `oma uninstall --global` mới gỡ chúng.

Nếu bản xem trước có một file bạn vẫn cần, hãy dừng lại và giữ đầu ra dry-run để rà soát.

### link

Tạo lại các file vendor-native từ source of truth `.agents/` mà không cần cài đặt lại.

```text
oma link [vendors...] [--dry-run] [--global]
```

`--dry-run` xem trước những gì sẽ được ghi mà không thay đổi file.

**Ví dụ:**

```bash
# Preview the files link would write
oma link --dry-run

# Regenerate all configured vendors
oma link

# Regenerate only Claude and Codex files
oma link claude codex

# Regenerate the global install (~/.oma/.agents/) from any directory
oma link opencode --global
```

Không có `--global`, link nhắm tới `<cwd>/.agents/`; khi có, link nhắm tới `~/.oma/.agents/` (hoặc `$OMA_HOME/.agents/`). `OMA_HOME` không thay đổi đích của project. Xem [Cài đặt toàn cục](../guide/global-install.md).

**Hoạt động:**
1. Dựng lại các file agent vendor-native từ `.agents/agents/`
2. Làm mới hook và setting cục bộ cho các vendor đã chọn
3. Tạo lại block tích hợp `AGENTS.md` cho mọi vendor đã cấu hình, bao gồm cả Claude Code. `CLAUDE.md` và `GEMINI.md` không bao giờ được tạo hoặc nhận block OMA. Claude Code ≥ 2.1.277 hỗ trợ đọc `AGENTS.md` trực tiếp nhưng bỏ qua nó bất cứ khi nào tồn tại `CLAUDE.md`, vì vậy khi có `CLAUDE.md` do user sở hữu, link sẽ thêm một dòng import `@AGENTS.md` duy nhất; `oma update` cũng gỡ block OMA legacy khỏi `CLAUDE.md` khi phát hiện version đó, hoặc khi `vendors` không có `claude`
4. Liên kết từng workflow vào `.agents/skills`, thư mục mà hầu hết vendor đọc. Claude Code, Hermes và Kiro không đọc thư mục này, nên lệnh đặt link tới các skill và workflow vào thư mục riêng của chúng và tạo thư mục nếu chưa có. Thư mục của Hermes nằm trong HOME của bạn và chỉ được tạo khi `vendors` có Hermes.
5. Xóa các mục cũ của oma khỏi mọi thư mục vendor, không chỉ những vendor đang được link: link và file được tạo mà workflow hoặc skill không còn tồn tại, và tất cả các mục nếu vendor tự đọc `.agents/skills`. File do bạn viết hoặc đã sửa được giữ nguyên. Nếu file đó vẫn dẫn tới một workflow không còn tồn tại, một thông báo sẽ nêu tên file. `--dry-run` liệt kê những gì sẽ bị xóa
6. Ghi mỗi server có địa chỉ (`url`) trong `.agents/mcp.json` vào file MCP của từng vendor, theo dạng mà vendor đó yêu cầu, và cho biết nơi đăng nhập. Vendor giữ nguyên server đã có cùng tên; Cursor và Antigravity theo file dùng chung. Server mà OMA đã sao chép sang Claude Code, Cursor hoặc Antigravity sẽ bị gỡ khi rời khỏi file dùng chung, trừ khi bạn đã sửa mục của nó. Server có header hoặc địa chỉ chứa khóa hoặc tham chiếu sẽ không được ghi sang vendor nào khác; link nêu tên các vendor chưa có server đó

Dùng lệnh này sau khi sửa `.agents/agents/`, `.agents/skills/`, `.agents/rules/`, `.agents/mcp.json` hoặc định nghĩa hook.

**Hành vi model:**
- Native dispatch cùng vendor dùng model được định nghĩa trong file agent vendor đã tạo.
- Fallback dispatch bên ngoài dùng `default_model` của từng vendor từ `.agents/skills/oma-orchestration/config/cli-config.yaml`.

**Hành vi dispatch:**
- Nếu vendor đích khớp với runtime hiện tại và runtime đó hỗ trợ native role agent, OMA dùng native dispatch.
- Nếu không, OMA fallback về `oma agent spawn`.

### Cấu hình lại một bản cài đặt có sẵn {#setup-workflow}

Không có workflow `/setup`. Để thay đổi một project đã cài, hãy chạy lại `oma install`, hoặc dùng `oma update mcp` để chọn browser MCP server. Kiểm tra việc phân giải model theo từng agent bằng `oma doctor --profile`; các model pin theo từng agent nằm dưới `agents:` trong `.agents/oma-config.yaml` ([Cấu hình model theo từng agent](../guide/per-agent-models.md)).

---

## Giám sát và số liệu

### stats

Xem số liệu năng suất.

```text
oma stats get [--json] [--output <format>]
oma stats reset [--json] [--output <format>]
```

**Tùy chọn:**

| Flag | Mô tả |
|:-----|:-----------|
| `--json` | Xuất dạng JSON |
| `--output <format>` | Định dạng đầu ra (`text` hoặc `json`) |

**Số liệu được theo dõi:**
- Số session
- Skill đã dùng (kèm tần suất)
- Task đã hoàn thành
- Tổng thời gian session
- Số file thay đổi, số dòng thêm, số dòng xóa
- Timestamp cập nhật gần nhất

**Telemetry chi phí** (tổng hợp từ mọi file `session-cost-*.md` trong `.agents/state/memories/`):
- Token đã ghi, trong đó usage native thực tế được tách khỏi ước lượng theo độ dài prompt
- Tổng số lần spawn
- Spawn đã giữ chỗ và các run có coverage usage native không đầy đủ
- USD ước tính theo bảng đơn giá từng vendor; ước tính này tách khỏi số token thực tế
- Phân tích theo từng vendor (token · spawn · USD)

Ước tính USD không phải số tiền chính xác theo hóa đơn. Cấu hình `session.quota_cap` trong `.agents/oma-config.yaml` để chặn lần spawn tiếp theo khi token usage đã ghi hoặc số lần spawn chạm giới hạn. Usage native bị thiếu vẫn giữ một ước tính rõ ràng, và các child đang chạy không bị ngắt. Xem [Session quota caps](../guide/configuration-reference.md#session-quota-caps).

Số liệu được lưu trong `.agents/state/metrics.json`; file legacy `.serena/metrics.json` được đọc nếu có. Dữ liệu được thu thập từ thống kê git và các file memory.

**Ví dụ:**
```bash
# View current metrics
oma stats get

# JSON output
oma stats get --json

# Reset all metrics
oma stats reset
```

### recap

Tóm tắt lịch sử hội thoại với các công cụ AI qua các session Claude, Codex, Antigravity, Qwen, Cursor và Grok.

```text
oma recap [--window <period>] [--date <date>] [--since <date>] [--until <date>] [--tool <tools>] [--top <n>] [--sort <metric>] [--mermaid] [--graph] [--json] [--output <format>]
```

**Tùy chọn:**

| Flag | Mô tả | Mặc định |
|:-----|:-----------|:--------|
| `--window <period>` | Khoảng thời gian: `1d`, `3d`, `7d`, `2w`, `30d` | `1d` |
| `--date <date>` | Ngày cụ thể (`YYYY-MM-DD`); được ưu tiên hơn `--window` | |
| `--since <date>` | Ngày đầu của kỳ (`YYYY-MM-DD`); không dùng cùng `--window` hay `--date` | |
| `--until <date>` | Ngày cuối của kỳ, tính cả ngày đó (`YYYY-MM-DD`); cần `--since` | hôm nay |
| `--tool <tools>` | Bộ lọc phân tách bằng dấu phẩy: `grok,claude,codex,qwen,cursor,antigravity` | tất cả |
| `--top <n>` | Hiển thị N project/chủ đề hàng đầu | |
| `--sort <metric>` | Sắp xếp theo `count` hoặc `duration` | `count` |
| `--mermaid` | Xuất dạng biểu đồ Gantt của Mermaid | |
| `--graph` | Mở đồ thị tương tác trong trình duyệt | |
| `--json` / `--output <format>` | Đầu ra machine-readable | `text` |

**Ví dụ:**

```bash
oma recap                                     # Today (1d)
oma recap --window 7d                         # 7 ngày gần nhất
oma recap --date 2026-04-20 --tool grok,claude
oma recap --window 7d --mermaid > week.mmd
oma recap --window 30d --graph                # Interactive browser graph
oma recap --since 2026-04-13 --until 2026-04-19  # One week, both days included
```

### retro

Retrospective kỹ thuật với số liệu và xu hướng.

```text
oma retro [window] [--json] [--output <format>] [--compare]
```

**Đối số:**

| Đối số | Mô tả | Mặc định |
|:---------|:-----------|:--------|
| `window` | Khoảng thời gian `<n>h`, `<n>d` hoặc `<n>w` (ví dụ `24h`, `7d`, `2w`). Không chấp nhận đơn vị tháng; hãy dùng `30d`. | 7 ngày gần nhất |

**Tùy chọn:**

| Flag | Mô tả |
|:-----|:-----------|
| `--json` | Xuất dạng JSON |
| `--output <format>` | Định dạng đầu ra (`text` hoặc `json`) |
| `--compare` | So sánh khoảng thời gian hiện tại với khoảng trước đó có cùng độ dài |

**Hiển thị:**
- Tóm tắt ngắn gọn có thể chia sẻ ngay (số liệu trên một dòng)
- Bảng tóm tắt (commit, file thay đổi, dòng thêm/xóa, contributor)
- Xu hướng so với lần retro trước (nếu có snapshot trước đó)
- Bảng xếp hạng contributor
- Phân bố thời gian commit (histogram theo giờ)
- Các session làm việc
- Phân tích theo loại commit (feat, fix, chore, v.v.)
- Hotspot (các file thay đổi nhiều nhất)

Trong một bản clone một phần (`git clone --filter=blob:none`), số dòng được bỏ qua (`null` trong JSON), vì Git sẽ phải tải nội dung file cũ để đếm.

**Ví dụ:**
```bash
# Last 7 days (default)
oma retro

# Last 30 days
oma retro 30d

# Last 2 weeks
oma retro 2w

# Compare with previous period
oma retro 7d --compare

# JSON for automation
oma retro 7d --json
```

---

## Global home, session và local profile {#global-home-sessions-and-local-profiles}

### home migrate

Sao chép các định nghĩa toàn cục và metadata runtime do OMA sở hữu vào home hợp nhất:

```bash
oma home migrate --dry-run --json
oma home migrate --json
oma schedule sync
```

`OMA_HOME` chọn storage root toàn cục, mặc định là `~/.oma`. Các định nghĩa
dùng `.agents/` của nó; schedule dùng `schedule/`; chỉ mục tên key của vault
dùng `state/`. Profile storage dùng `u/` trừ khi `OMA_STATE_HOME` chọn tường minh
một profile root khác.

Quá trình migrate giữ nguyên nội dung gốc, bỏ qua các bản sao giống hệt, hợp nhất tên
key của vault và báo cáo xung đột tại đích hoặc dữ liệu đang được sử dụng. Các thư mục
skill do OMA sở hữu đã được xác minh có thể được lưu trữ trong `$OMA_HOME/backup/legacy-global-skills/`
trước khi các đường dẫn khám phá cũ của chúng trở thành managed link trỏ tới bản sao đã migrate.
Skill của người dùng và link ngoại lai được giữ nguyên tại chỗ. Lệnh không di chuyển
thông tin xác thực của vendor, secret trong OS Keychain hay dữ liệu memory bên ngoài. Install/update
toàn cục tự động chạy quá trình migrate này. Việc đăng ký job với OS là riêng biệt:
chạy `oma schedule sync` sau khi migrate nếu có schedule.

### state list

Liệt kê các session workflow OMA của project hiện tại. Chế độ khám phá toàn cục tường minh
liệt kê session trên nhiều project trong local profile đã chọn:

```bash
oma state list
oma state list --all-projects --json
oma state list --all-projects --project /path/to/project
oma state list --all-projects --search migration
```

`--all-projects` chỉ đọc. Không thể kết hợp nó với việc kích hoạt session hoặc
các thao tác bảo trì. Việc đọc và ghi session thông thường vẫn giữ phạm vi project của chúng.
Session legacy của các repository khác phải được migrate sang home storage trước
thì mới xuất hiện trong danh sách tổng hợp.

### profile

Quản lý các local storage profile trong `~/.oma/u/<slot>/`. Slot là
số nguyên thập phân không âm; chúng tách biệt với model preset và
tài khoản đăng nhập của provider.

```bash
oma profile list --json
oma profile create 1
oma profile show
eval "$(oma profile use 1 --shell zsh)"
oma profile show
oma profile run 1 -- oma state list --all-projects --json
```

`profile use` in ra lệnh kích hoạt cho shell; eval kết quả đó sẽ đặt `OMA_PROFILE` trong
shell hiện tại. Khi chạy riêng, lệnh không sửa shell cha, không thay đổi
các ứng dụng đang chạy và không lưu một giá trị mặc định riêng cho CLI. Các lệnh CLI
và vendor hook được khởi chạy từ shell đã kích hoạt sẽ kế thừa cùng profile đó.
Mặc định là profile `0`; storage theo `OMA_HOME` (mặc định `~/.oma`). Một `OMA_STATE_HOME` tường minh chỉ ghi đè profile storage.
`profile run <slot> -- <command> [args...]` chỉ chọn profile cho riêng lệnh
đó và các tiến trình con của nó. Dấu phân cách giữ các tùy chọn của lệnh con như `--help`
và `--json` gắn với lệnh con.

---

## Quản lý agent

### agent spawn

Spawn một tiến trình subagent.

```text
oma agent spawn <agent-id> <prompt> <session-id> [--vendor <vendor>] [-w <workspace>] [--isolation <mode>]
```

**Đối số:**

| Đối số | Bắt buộc | Mô tả |
|:---------|:---------|:-----------|
| `agent-id` | Có | Loại agent. Một trong: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore` |
| `prompt` | Có | Mô tả task. Có thể là văn bản inline hoặc đường dẫn tới một file. |
| `session-id` | Có | Định danh session, ví dụ `20260324-143000` hoặc `sid` của một lần chạy workflow |

**Tùy chọn:**

| Flag | Mô tả |
|:-----|:-----------|
| `--vendor <vendor>` | Ghi đè CLI vendor: `antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok`, `pi` |
| `-w, --workspace <path>` | Thư mục làm việc của agent. Nếu bỏ qua hoặc đặt là `.`, dùng thư mục thông dụng đầu tiên của vai trò có tồn tại, ví dụ `apps/web`; nếu không có thì dùng thư mục hiện tại. |
| `--resumed-from <run-id>` | Liên kết một lần retry với run ID trước đó. |
| `--task-id <id>` | Task ID trong session plan. Mặc định là agent ID. |
| `--isolation <mode>` | Chế độ cô lập cho từng lần spawn. Hiện hỗ trợ `worktree`: tạo một git worktree mới tại `${tmpdir}/oma-worktrees/{sessionId}/{agentId}` trên branch `oma/{sessionId}/{agentId}` và chạy agent ở đó. Worktree được giữ lại sau khi thoát, với các thay đổi chưa commit của agent; các lệnh để review, commit, merge hoặc discard được in ra (không tự động merge). |
| `--read-only` | Dành cho reviewer: agent không thay đổi file nào, và tin nhắn cuối cùng của nó được lưu thành báo cáo trong `.agents/results/`. `claude`, `codex`, `grok` và `qwen` khởi chạy với các tùy chọn của [`agent review`](#agent-review); phần đó cũng cho biết agent như vậy làm được gì và cần phiên bản nào. `pi` khởi chạy không có các tool chỉnh sửa và shell. Mọi vendor khác cần `read_only_flag` trong cấu hình và bị từ chối nếu không có. |
| `--fallback-vendors <vendors>` | Opt-in một chuỗi có thứ tự, phân tách bằng dấu phẩy, gồm tối đa ba CLI vendor đã cấu hình. Việc tiếp tục yêu cầu một lỗi quota/rate-limit/tạm thời được nhận diện và một checkpoint safe-handoff mới. |
| `--no-recheck` | Bỏ qua việc chạy các kiểm tra còn thiếu hoặc đã cũ khi hoàn tất lượt chạy. Nếu không có tùy chọn này, tiến trình cha sẽ chạy chúng bằng quyền của bạn bên ngoài sandbox của agent. |

**Thứ tự phân giải vendor:** flag `--vendor` > override `agents:` trong `oma-config.yaml` > mặc định agent của `model_preset` đang hoạt động.

**Phân giải prompt:** Nếu đối số prompt là đường dẫn tới một file tồn tại, nội dung file được dùng làm prompt. Nếu không, đối số được dùng làm văn bản inline. Execution policy, result contract và phần chỉ vendor đó cần được tự động nối thêm vào.

**Mã thoát:**

| Mã | Ý nghĩa |
|:-----|:--------|
| `0` | Run record kết thúc với trạng thái `completed`. |
| `3` | Tiến trình vendor thoát với mã 0, nhưng run không kết thúc thành một run `completed` đã được xác minh (ví dụ `partial`, `blocked` hoặc `failed`), và một event `blocker.raised` với mã `spawn.incomplete-result` được ghi lại. Cũng được trả về khi một vendor kế nhiệm trong `--fallback-vendors` không thể khởi động. Đừng coi lần spawn đó là đã hoàn tất. Lý do và đường dẫn của file kết quả được in ra. |
| `130` | Bị ngắt (Ctrl+C hoặc SIGTERM). |
| khác | Bản thân tiến trình vendor thất bại; exit code của nó được chuyển tiếp nguyên vẹn. |

Xem [Kết quả agent và resume](../guide/agent-results-and-resume.md) để biết run record và claim quyết định trạng thái `completed`.

**Ví dụ:**
```bash
# Inline prompt, auto-detect workspace
oma agent spawn backend "Implement /api/users CRUD endpoint" 20260324-143000

# Prompt from file, explicit workspace
oma agent spawn frontend ./prompts/dashboard.md 20260324-143000 -w ./apps/web

# Override vendor to Claude
oma agent spawn backend "Implement auth" 20260324-143000 --vendor claude -w ./api

# Allow a prepared task handoff to another configured vendor
oma agent spawn backend "Implement auth" 20260324-143000 --vendor claude --fallback-vendors codex,qwen -w ./api

# Mobile agent with auto-detected workspace
oma agent spawn mobile "Add biometric login" 20260324-143000

# Run inside an isolated git worktree (useful for hypothesis spawns or
# when parallel agents would touch shared files)
oma agent spawn backend "Try a Drizzle-based rewrite" 20260324-143000 --isolation worktree
```

**Failover vendor:** các candidate fallback phải có vendor entry trong
cấu hình CLI đã cài. Mỗi attempt dùng cấu hình model của vendor đích
và đi qua các kiểm tra quota session hiện có. Proxy multi-provider `pi`
bị loại khỏi tính năng vendor fallback ban đầu này.
Không có credential provider bổ sung hay route API trả phí nào được tạo.

Khi bật failover, task nhận hướng dẫn chuẩn bị một
safe-handoff record riêng cho run trong `.agents/results/`. Run kế nhiệm đọc
record đó và kiểm tra workspace trước khi tiếp tục phần việc còn lại.
Hết quota mà không có checkpoint dùng được sẽ dừng lại với một record
needs-review. Việc hủy, lỗi task thông thường và run đã hoàn tất không khởi động
attempt khác. `--read-only` không miễn yêu cầu checkpoint.

Session event ghi lại lý do chuyển đổi cùng vendor nguồn/đích; mỗi
attempt có run identity riêng và run kế nhiệm liên kết tới run trước đó.
Điều này áp dụng cho các subprocess do `oma agent spawn` khởi chạy; nó không
tự động chuyển một cuộc hội thoại tương tác đang diễn ra trong ứng dụng của vendor.
Bỏ qua `--fallback-vendors` sẽ giữ cách thực thi một vendor thông thường.

### agent status

Kiểm tra trạng thái của một hoặc nhiều subagent.

```text
oma agent status <session-id> [agent-ids...] [--project-root <path>]
```

**Đối số:**

| Đối số | Bắt buộc | Mô tả |
|:---------|:---------|:-----------|
| `session-id` | Có | Session ID cần kiểm tra |
| `agent-ids` | Không | Danh sách agent ID phân tách bằng dấu cách. Nếu bỏ qua, không có đầu ra. |

**Tùy chọn:**

| Flag | Mô tả | Mặc định |
|:-----|:-----------|:--------|
| `--project-root <path>` | Project có run record, memory và file PID được kiểm tra | Thư mục hiện tại |

**Giá trị trạng thái:**
- `running`, `completed`, `partial`, `blocked`, `failed`: trạng thái của run record mới nhất cho agent đó trong session. `running` cũng xuất hiện trong lúc OMA chạy các kiểm tra còn thiếu hoặc đã cũ của một claim ở cuối `finish` và `spawn`. Một record `running` mà tiến trình runner đã biến mất được báo là `failed`. Tên ngắn và tên dài của một role (`backend`, `backend-engineer`) tìm thấy cùng các run.
- `stale`: run được ghi là `completed`, nhưng evidence của nó không còn hợp lệ.
- `legacy-<status>`, `unverified`, `legacy-completed`: đọc từ một file `result-<agent>.md` cũ hơn hoặc một file trạng thái tạm thời khi không có run record.
- `running` / `crashed` từ một file PID: tiến trình còn sống, hoặc đã biến mất.
- `not-found`: không tìm thấy run record, file kết quả, file trạng thái hay file PID nào.

**Định dạng đầu ra:** Mỗi agent một dòng: `{agent-id}:{status}`

**Ví dụ:**
```bash
# Check specific agents
oma agent status 20260324-143000 backend frontend

# Output:
# backend:running
# frontend:completed

# Check another project
oma agent status 20260324-143000 qa --project-root /path/to/project
```

### agent review

Chạy code review bằng một AI CLI bên ngoài (codex, claude, qwen hoặc grok).

```text
oma agent review [--vendor <vendor>] [-p <prompt>] [-w <path>] [--no-uncommitted]
```

**Tùy chọn:**

| Flag | Mô tả |
|:-----|:-----------|
| `--vendor <vendor>` | CLI vendor cần dùng: `codex`, `claude`, `qwen` hoặc `grok`. Mặc định là `codex` khi vendor phân giải từ config không được hỗ trợ. |
| `-p, --prompt <prompt>` | Prompt review tùy chỉnh. Nếu bỏ qua, prompt code review mặc định được dùng. |
| `-w, --workspace <path>` | Đường dẫn cần review. Mặc định là thư mục làm việc hiện tại. |
| `--no-uncommitted` | Chỉ review các thay đổi đã commit: những commit mà branch mặc định chưa có, hoặc commit cuối cùng nếu không có commit nào như vậy. |

**Hoạt động:**
- Chạy trong một session mới, hoặc trong session được chỉ định bằng `--session-id`.
- Với `codex`: dùng lệnh con native `codex review`.
- Với `claude`, `qwen` và `grok`: tạo một yêu cầu review dựa trên prompt và gọi CLI với prompt review đó.
- Theo mặc định, review các thay đổi chưa commit trong thư mục làm việc, kể cả những file mà Git chưa theo dõi.
- Với `--no-uncommitted`, review các commit được tạo từ khi branch tách khỏi branch mặc định (`origin/HEAD`, nếu không có thì `main` hoặc `master`). Khi không có commit nào như vậy, ví dụ trên branch mặc định sau khi push, review commit cuối cùng. Các thay đổi chưa commit được bỏ qua.

**Reviewer được làm gì:**

Một lần review không thay đổi file nào. Mỗi CLI chạy ở chế độ hẹp nhất mà vẫn đọc được toàn bộ repository và chạy `git diff`, `git show`, `git log`, `git status` mà không cần hỏi. `auto_approve_flag` của vendor không bao giờ được dùng. Phiên bản cũ hơn phiên bản trong bảng bị từ chối kèm thông báo lỗi.

| Vendor | Từ phiên bản | Điều ngăn việc ghi |
|:-----|:-----|:-----------|
| `codex` | 0.163.0 | Sandbox chỉ đọc, bất kể cài đặt của Codex. App và plugin bị tắt. |
| `claude` | 2.1.323 | Không có tool chỉnh sửa. Lệnh chạy trong sandbox của Claude Code, nơi repository chỉ đọc và mạng bị chặn. |
| `qwen` | 0.21.5 | Chế độ plan không có tool chỉnh sửa, trong đó chỉ các lệnh đọc được chạy. |
| `grok` | 1.0.114 | Sandbox chỉ đọc. Không có tool chỉnh sửa. Đây là phiên bản trên npm, được Grok từ trình cài đặt in ra là `public`. |

- Reviewer chỉ có thể dùng các MCP tool chỉ đọc của `oma-code`. Khi chọn `gortex` hoặc `serena`, reviewer tìm kiếm bằng `rg`, `grep` và `find`.
- Trên Linux, sandbox của `claude` cần `bubblewrap` và `socat`, còn sandbox của `grok` cần `bubblewrap`. Thiếu `bubblewrap`, Grok không khởi động. Claude Code báo rằng sandbox đang tắt, rồi chỉ chạy các lệnh đọc và những lệnh mà cài đặt của người dùng cho phép.
- Trên Windows, `claude` và `grok` không có sandbox như vậy: lệnh mà cài đặt của người dùng cho phép vẫn có thể thay đổi file. OMA thông báo điều này khi bắt đầu review.
- Còn hai lỗ hổng. Claude Code chạy một lệnh bên ngoài sandbox khi cài đặt của người dùng nêu lệnh đó trong `sandbox.excludedCommands` và một rule cho phép nó. Trên Linux, một lệnh của Grok vẫn có thể thay đổi quyền truy cập của file.
- Grok kết thúc review ở lệnh đầu tiên cần hỏi, ví dụ lệnh ghi vào file bằng `>`. Khi đó OMA báo rằng review chưa hoàn tất và thoát với mã thoát 1.

**Ví dụ:**
```bash
# Review uncommitted changes with default vendor
oma agent review

# Review with codex (uses native codex review command)
oma agent review --vendor codex

# Review with claude using a custom prompt
oma agent review --vendor claude -p "Focus on security vulnerabilities and input validation"

# Review a specific path
oma agent review -w ./apps/api

# Review only committed changes (skip working tree)
oma agent review --no-uncommitted

# Review committed changes in a specific workspace with qwen
oma agent review --vendor qwen -w ./apps/web --no-uncommitted
```

### goal set

Gắn một goal contract vào workflow liên tục đang hoạt động (oma-mode, ultrawork, work). Contract được Stop hook của chế độ liên tục thực thi một cách cơ học — việc hoàn tất không còn phụ thuộc vào phán đoán của model.

```text
oma goal set [--workflow <name>] [--session-id <id>] [--gate <keyword>] [--budget-minutes <n>] [--end <status> --reason <text>] [--description <text>]
```

Truyền ít nhất một trong các tùy chọn `--gate`, `--budget-minutes`, `--end` hoặc `--description`; nếu không, lệnh thất bại với `Nothing to set`. Xem [Workflow liên tục](../getting-started/glossary.md#persistent-workflow) và [Stop gate](../getting-started/glossary.md#stop-gate) trong bảng thuật ngữ.

**Tùy chọn:**

| Flag | Mô tả |
|:-----|:-----------|
| `--gate <keyword>` | Stop gate xác định: `typecheck`, `test` hoặc `lint`. Ánh xạ tới script cùng tên trong package.json, chạy dưới dạng mảng argv không qua shell. Khi được đặt, Stop hook chỉ cho phép workflow kết thúc **khi script này pass**; nếu thất bại, hook chặn lại kèm phần cuối của đầu ra để agent biết cần sửa gì. Lệnh dạng tự do bị từ chối — giá trị gate nằm trong một state file mà agent có thể ghi, nên thực thi chuỗi tùy ý từ đó sẽ vượt qua lớp phân quyền. |
| `--budget-minutes <n>` | Ngân sách thời gian thực tính từ lúc kích hoạt workflow. Khi vượt quá, Stop hook vô hiệu hóa workflow và cho phép dừng giữa chừng một cách trung thực (verdict do máy xác định, được ghi là `gate.failed` với `gate: "budget"` trên session event trail). |
| `--end <status>`, `--reason <text>` | Kết thúc một lần chạy chưa hoàn thành với `partial` hoặc `failed` và nêu điều gì đã kết thúc nó. Lần dừng tiếp theo kết thúc workflow mà không chạy gate, kể cả bên trong Orca, và ghi nhận là thất bại kèm lý do. Một lần chạy đã hoàn thành thì được chứng minh bằng `--gate`. |
| `--description <text>` | Mô tả mục tiêu cho người đọc. Chỉ mang tính thông tin. |
| `--workflow <name>` | Workflow đích khi có nhiều workflow liên tục đang hoạt động. |
| `--session-id <id>` | Lần chạy cần áp dụng: session ID của nó, hoặc hậu tố vendor session ID của state file. Bắt buộc với `--end` và khi có nhiều workflow liên tục đang hoạt động. |

**Ghi chú hành vi:**
- Gate pass → workflow bị vô hiệu hóa, `gate.passed` được phát ra và việc dừng được cho phép.
- Mỗi lần chạy gate có ngân sách 25 giây (`OMA_GATE_TIMEOUT_MS` chỉ có thể giảm mức này). Gate thất bại và timeout đều được tính vào giới hạn reinforcement (5), nên một gate luôn đỏ không thể chặn việc dừng mãi mãi. Chỉ nên dùng `--gate test` khi script `test` hoàn tất trong phạm vi ngân sách đó một cách thoải mái.
- Trong khi session chờ subagent hoặc lệnh chạy nền của nó, và luôn luôn khi ở [bên trong Orca](../core-concepts/parallel-execution.md#inside-orca), việc dừng được cho phép và gate không chạy. `--budget-minutes` vẫn được tính.
- Trước khi một gate đã pass hoặc `--end` kết thúc workflow, Stop hook hỏi một lần về các quyết định bắt buộc mà lần chạy chưa ghi. [`state verify`](#state) cho thấy cùng danh sách đó.
- Không có goal contract, chế độ liên tục hoạt động y như trước (chỉ có reinforcement prompt) — contract hoàn toàn là opt-in.

**Ví dụ:**
```bash
# Near the end of /ultrawork: the session may end only when typecheck passes
oma goal set --gate typecheck

# Bound an autonomous run: stop honestly after 2 hours even if incomplete
oma goal set --workflow ultrawork --budget-minutes 120

# A limit ended the run before it was complete
oma goal set --session-id 20261225-101500 --end partial --reason "no review round is left"
```

### goal cycle

Cho biết một review có được thực hiện thêm lần nữa hay không. Mỗi thay đổi có hai vòng review, và việc sửa cần đến vòng thứ hai. Câu trả lời lấy từ biên nhận run của review đó: không ai phải đếm, và việc hỏi không thay đổi gì. `/work`, `/ultrawork` và `/review` hỏi trước khi cho sửa một phát hiện.

```text
oma goal cycle --session-id <id> --task-id <id> [--max <n>]
```

**Tùy chọn:**

| Flag | Mô tả |
|:-----|:-----------|
| `--session-id <id>` | Session mà review chạy trong đó; với `/ultrawork` và `/review`, đó là `{sessionId}-reviews`. Bắt buộc. |
| `--task-id <id>` | Task ID của review. Bắt buộc. |
| `--max <n>` | Số vòng review mà thay đổi được phép có. Mặc định: `2`. |

**Ghi chú hành vi:**
- Mỗi run hoàn tất của review là một vòng. Run bị gián đoạn thì không tính, nhưng sau 3 lần thử (hoặc `max_attempts` của plan) cũng không còn vòng nào.
- Session mới tiếp tục plan (`lineage_id`) không đếm lại từ đầu.

**Mã thoát:** `0` khi có thể bắt đầu thêm một vòng; `3` khi không còn vòng nào; `1` khi không có câu trả lời, ví dụ vì plan không có task đó.

**Ví dụ:**
```bash
oma goal cycle --session-id 20261225-101500-reviews --task-id verify
# Review round 2/2 may start: 1 finished, 1 of 3 attempts used.
```

### run worktrees

Cho mỗi task của một plan một thư mục và một branch riêng, để các agent có thể làm việc cùng lúc mà không đụng vào file của nhau. Mọi task có thể bắt đầu ngay đều được một thư mục. Hãy chạy lại lệnh sau mỗi lần `oma run merge`.

```text
oma run worktrees --session-id <id> [--task-id <ids...>]
```

**Tùy chọn:**

| Flag | Mô tả |
|:-----|:-----------|
| `--session-id <id>` | Session của plan `.agents/results/plan-{sessionId}.json`. Bắt buộc. |
| `--task-id <ids...>` | Chỉ các task này, kể cả khi kết quả của chúng đã được merge và cần sửa. |

**Ghi chú hành vi:**
- Thư mục nằm cạnh repository, `{repository}-{sessionId}-{taskId}`, trên branch `oma/{sessionId}/{taskId}`, và bắt đầu từ commit cuối của branch bạn đang dùng. Thư mục không có các thay đổi chưa commit; lệnh sẽ nêu tên chúng.
- Thư mục có plan và những gì Git bỏ qua trong `docs/plans/` và `.agents/results/api-contracts/`, nhưng không có package đã cài và không có file `.env`.
- Các vai trò `qa`, `design`, `judge` và `explore` không sửa file nên không có thư mục. Task thất bại giữ lại thư mục cho lần thử tiếp theo.

### run merge

Commit những gì các task đã xong để lại trong thư mục của chúng, merge chúng vào branch hiện tại của bạn theo thứ tự phụ thuộc, rồi chạy các kiểm tra của plan trên kết quả.

```text
oma run merge --session-id <id> [--yes]
```

**Tùy chọn:**

| Flag | Mô tả |
|:-----|:-----------|
| `--session-id <id>` | Session của plan. Bắt buộc. |
| `-y, --yes` | Ghi các commit mà không hỏi. Agent chỉ được dùng tùy chọn này khi bạn đã đồng ý. Nếu không có nó, lệnh cho thấy sẽ làm gì rồi hỏi; khi không có terminal, lệnh không thay đổi gì và thoát với mã `1`. |

**Ghi chú hành vi:**
- Các worktree do `oma agent spawn --isolation worktree`, Claude Code hoặc Orca tạo cũng được merge: run của một task cho biết task đó đã làm việc ở đâu.
- Tiêu đề của task trở thành commit message. Các commit mang danh tính Git của bạn, đi qua Git hook của dự án và `scm.merge_invariants`, và chỉ có dòng đồng tác giả khi `scm.co_author` yêu cầu. Không có gì được push.
- Lệnh dừng trước commit đầu tiên và nêu tên file khi thay đổi của chính bạn chưa được commit, khi một file mới tồn tại ở cả hai phía, hoặc khi một task để lại thứ có vẻ là secret hay một file nằm ngoài `scope` của nó.
- Conflict được để mở trong thư mục của bạn. Hãy giải quyết, commit, rồi chạy lại lệnh: lệnh tiếp tục với các task còn lại. Hoặc hủy merge bằng `git merge --abort`.
- Báo cáo, plan và hợp đồng do agent viết được sao chép vào dự án. Sau khi merge, thư mục do `oma run worktrees` tạo sẽ bị xóa, trừ khi có file bị Git bỏ qua chỉ tồn tại ở đó.

**Mã thoát:** `0` khi mọi công việc đã xong được merge và mọi kiểm tra đều đạt; `1` khi còn việc dang dở, ví dụ task chưa xong, conflict hoặc kiểm tra thất bại.

**Ví dụ:**
```bash
oma run worktrees --session-id 20261225-101500
# task-1  backend   created  /projects/shop-20261225-101500-task-1  on oma/20261225-101500/task-1
# task-2  frontend  waits for task-1
oma agent spawn backend "Build the login API" 20261225-101500 --task-id task-1 -w ../shop-20261225-101500-task-1
oma run merge --session-id 20261225-101500
```

---

## Agent theo lịch {#scheduled-agents}

### Vòng đời của schedule {#schedule-lifecycle}

Một scheduled job lần lượt đi qua các lệnh bên dưới. Chính OS scheduler, chứ không phải một tiến trình `oma` đang chạy, kích hoạt mỗi lần chạy.

```mermaid
flowchart TD
  create["oma schedule create"] --> dry{"--dry-run?"}
  dry -->|yes| preview["Print the resolved cron; write nothing"]
  dry -->|no| rounded{"--every rounded without --accept-rounded?"}
  rounded -->|yes| refuse["Fail and ask for --accept-rounded"]
  rounded -->|no| envfile["Write the optional --env file"]
  envfile --> osjob["Register OS job dev.oma.sch_ID"]
  osjob --> manifest["Write the manifest entry"]
  manifest --> fire["OS scheduler runs: oma schedule run ID"]
  fire --> expired{"Recurring job past --expires-after?"}
  expired -->|yes| remove["Remove the job"]
  expired -->|no| spawn["oma agent spawn, 1-hour timeout"]
  spawn --> runlog["Write run log and update lastFiredAt"]
  runlog --> once{"--once job that exited 0?"}
  once -->|yes| remove
  once -->|no| fire
```

| Giai đoạn | Kích hoạt bởi | Điều gì xảy ra | Được ghi tại |
|:------|:-------------|:-------------|:------------|
| Xem trước | `schedule create ... --dry-run` | Resolve cron expression và in mọi ghi chú làm tròn của `--every` | chỉ stdout |
| Đăng ký | `schedule create` | Ghi file `--env` khi được yêu cầu, đăng ký OS job, rồi ghi manifest entry | OS scheduler; `~/.oma/schedule/schedules.json`; `~/.oma/schedule/env/<id>` |
| Kích hoạt | OS scheduler | Chạy `oma schedule run <id>`; một job lặp lại đã vượt quá tuổi `--expires-after` sẽ bị xóa thay vì được chạy | — |
| Chạy | `schedule run` | Chạy `oma agent spawn` cho job với timeout 1 giờ | `~/.oma/schedule/runs/<id>/` |
| Ghi nhận | `schedule run` | Cập nhật `lastFiredAt`; chỉ xóa job `--once` sau một lần chạy thoát với mã 0 | manifest |
| Kiểm tra và sửa chữa | `schedule list`, `schedule sync` | So sánh manifest với OS scheduler và sửa drift | — |
| Xóa | `schedule delete <id>` | Xóa job khỏi manifest và OS scheduler | — |

`~/.oma` là `OMA_HOME` mặc định. Với các triệu chứng như một job không bao giờ kích hoạt, xem [Khắc phục sự cố](../guide/troubleshooting.md).

### schedule create

Đăng ký một scheduled agent job. Bắt buộc phải có đúng một trong `--cron` hoặc `--every`.

```text
oma schedule create <agent-id> <prompt> (--cron <expr> | --every <phrase>) [--vendor <vendor>] [-w <path>] [--once] [--expires-after <duration>] [--env <KEY1,KEY2>] [--dry-run] [--accept-rounded]
```

**Đối số:**

| Đối số | Bắt buộc | Mô tả |
|:---------|:---------|:-----------|
| `agent-id` | Có | Agent ID được truyền cho `oma agent spawn` khi job kích hoạt, ví dụ `backend`, `frontend`, `qa`, hoặc một alias file agent như `qa-reviewer`. Giá trị này không được validate cho đến khi job kích hoạt. |
| `prompt` | Có | Mô tả task được truyền cho agent khi job kích hoạt |

**Tùy chọn:**

| Flag | Mô tả |
|:-----|:-----------|
| `--cron "<expr>"` | Cron expression 5 trường (ví dụ `"0 9 * * *"`). Loại trừ lẫn nhau với `--every`. |
| `--every "<phrase>"` | Interval ngôn ngữ tự nhiên: `5m`, `2h`, `1d`, `every 20m`, `every 5 minutes`. Một giá trị không phải là bước cron gọn (ví dụ `7m`) sẽ được làm tròn, và job **không** được đăng ký trừ khi bạn thêm `--accept-rounded`. Loại trừ lẫn nhau với `--cron`. |
| `--vendor <vendor>` | Ghi đè CLI vendor truyền cho `oma agent spawn`: `antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok`, `pi`. Mặc định tự động phát hiện. |
| `-w, --workspace <path>` | Thư mục làm việc của agent. Mặc định là thư mục hiện tại lúc đăng ký. |
| `--once` | Chế độ một lần: kích hoạt một lần, rồi tự xóa sau một lần chạy thành công. |
| `--expires-after <duration>` | Xóa một job lặp lại ở lần kích hoạt đầu tiên sau khi job đạt tuổi này. Chỉ định số ngày nguyên với đơn vị `d`, ví dụ `30d`; `0` nghĩa là vô thời hạn. Một số trần như `30`, và các giá trị như `12h` hoặc `2w`, đều bị từ chối. |
| `--env <KEY1,KEY2>` | Capture các env var được nêu tên vào `~/.oma/schedule/env/<id>` (0600) để inject lúc chạy. Chỉ các key được liệt kê mới được capture; không bao giờ dump toàn bộ env. |
| `--dry-run` | In cron đã resolve và mọi ghi chú làm tròn mà không tạo OS job, manifest entry hay file env. |
| `--accept-rounded` | Đăng ký một interval mà `--every` đã làm tròn, sau khi đã xem lại bản xem trước. |

**Hoạt động:**
1. Parse và validate cron expression (hoặc chuyển phrase `--every` thành cron). Với `--dry-run`, lệnh dừng tại đây.
2. Với `--env`, ghi các biến được liệt kê vào `~/.oma/schedule/env/<id>`.
3. Đăng ký job với OS scheduler: launchd trên macOS; trên Linux là một systemd timer `--user`, hoặc crontab của người dùng khi không có systemd; Task Scheduler (`schtasks`) trên Windows; crontab trên các hệ POSIX khác. OS job gọi `oma schedule run <id>` theo interval đã cấu hình.
4. Ghi job vào `~/.oma/schedule/schedules.json` (global manifest, permission 0600).

**Ví dụ:**
```bash
# Exact cron: weekdays at 9 AM
oma schedule create qa-reviewer "Run QA review on latest changes" --cron "0 9 * * 1-5"

# Natural language: every 2 hours
oma schedule create backend "Check for slow queries" --every "2h"

# One-shot, pinned vendor and workspace
oma schedule create pm "Generate sprint plan" --cron "0 9 * * 1" --once --vendor claude -w /path/to/project

# Capture specific env vars for the job
oma schedule create backend "Sync external data" --cron "0 * * * *" --env SYNC_API_KEY,SYNC_TARGET_URL

# Expire a recurring job after 30 days
oma schedule create backend "Check for slow queries" --every "2h" --expires-after 30d

# Preview a rounded interval, then register it
oma schedule create backend "Check logs" --every 7m --dry-run
oma schedule create backend "Check logs" --every 7m --accept-rounded
```

Bản xem trước cho `--every 7m` in ra:

```text
Preview: requested interval resolves to */6 * * * *
Note: Requested every 7m -- 7 is not a divisor of 60; rounded to every 6m (*/6 * * * *).
Preview only: no OS job, manifest entry, or env file was written.
```

Xem [hướng dẫn Scheduled Agents](../guide/scheduled-agents.md) để biết toàn bộ quy trình từng bước.

### schedule list

Liệt kê mọi scheduled job trên tất cả project, nhóm theo project, kèm trạng thái drift so với OS.

```text
oma schedule list [--json] [--output <format>]
```

**Tùy chọn:**

| Flag | Mô tả |
|:-----|:-----------|
| `--json` | Xuất dạng JSON |
| `--output <format>` | Định dạng đầu ra (`text` hoặc `json`) |

**Trạng thái drift:**

| Trạng thái | Ý nghĩa | Cách sửa |
|:------|:--------|:-------|
| `synced` | Manifest entry và OS job khớp nhau | — |
| `stale` | Registration trong OS gọi một lệnh mà CLI hiện tại không còn chấp nhận | `oma schedule sync` (`oma update` cũng làm việc này) |
| `missing-in-os` | Một manifest entry không có OS job | `oma schedule sync` |
| `orphan-in-os` | OS có một job không có trong manifest | `oma schedule sync --prune` |

**Ví dụ:**
```bash
oma schedule list
oma schedule list --json | jq '.jobs[] | select(.drift != "synced")'
```

### schedule delete

Xóa một scheduled job khỏi cả manifest lẫn OS scheduler.

```text
oma schedule delete <id>
```

**Đối số:**

| Đối số | Bắt buộc | Mô tả |
|:---------|:---------|:-----------|
| `id` | Có | Job ID lấy từ `schedule list` (định dạng: `sch_` theo sau là 12 ký tự từ `a-z` và `2-7`) |

**Ví dụ:**
```bash
oma schedule delete sch_k7d2mq4xa3pz
```

### schedule run

Thực thi một scheduled job theo ID. Đây là entry point được OS scheduler gọi khi đến giờ chạy. Thông thường không gọi thủ công, nhưng có thể dùng để debug một job.

```text
oma schedule run <id>
```

**Hoạt động:**
1. Tra cứu `<id>` trong manifest (thoát với mã khác 0 nếu không tìm thấy).
2. Xóa một job lặp lại đã vượt quá tuổi `--expires-after`, thay vì chạy nó.
3. Nạp các env var đã capture từ `~/.oma/schedule/env/<id>` và inject chúng.
4. Gọi `oma agent spawn <agentId> <prompt> schedule-<id>-<epoch-ms> [--vendor <vendor>] --workspace <workspace>` với timeout 1 giờ. `--vendor` chỉ được truyền khi job có giá trị này.
5. Ghi kết quả vào `~/.oma/schedule/runs/<id>/<timestamp>.md`.
6. Cập nhật `lastFiredAt` trong manifest. Một job `--once` chỉ bị xóa sau một lần chạy thoát với mã 0; một job một lần bị thất bại sẽ kích hoạt lại vào thời điểm khớp tiếp theo.
7. Báo lỗi rõ ràng khi xác thực hết hạn: thoát với mã khác 0 và in `re-auth required: <vendor>` ra stderr. Các lỗi khác cũng thoát với mã khác 0. Không bao giờ âm thầm báo thành công.

**Ví dụ:**
```bash
# Invoke manually to debug a job
oma schedule run sch_k7d2mq4xa3pz
```

### schedule sync

Đồng bộ lại manifest với OS scheduler. Sửa drift sau khi migrate hệ thống hoặc reset OS scheduler.

```text
oma schedule sync [--prune]
```

**Tùy chọn:**

| Flag | Mô tả |
|:-----|:-----------|
| `--prune` | Đồng thời xóa các OS job không có trong manifest (orphan-in-os). Không có `--prune`, các job mồ côi chỉ được báo cáo chứ không bị xóa. |

**Ví dụ:**
```bash
# Repair missing-in-os jobs
oma schedule sync

# Repair missing-in-os AND remove orphans
oma schedule sync --prune
```

---

## Quản lý memory

### memory init

Khởi tạo schema cho coordination memory store.

```text
oma memory init [--json] [--output <format>] [--force]
```

**Tùy chọn:**

| Flag | Mô tả |
|:-----|:-----------|
| `--json` | Xuất dạng JSON |
| `--output <format>` | Định dạng đầu ra (`text` hoặc `json`) |
| `--force` | Ghi đè các file schema trống hoặc đã tồn tại |

**Hoạt động:** Tạo cấu trúc thư mục `.agents/state/memories/` với các file schema ban đầu mà agent và workflow dùng để đọc và ghi coordination state.

**Ví dụ:**
```bash
# Initialize memory
oma memory init

# Force overwrite existing schema
oma memory init --force
```

---

## Tích hợp và tiện ích

### auth status

Kiểm tra trạng thái xác thực của tất cả CLI được hỗ trợ.

```text
oma auth status [--json] [--output <format>]
```

**Tùy chọn:**

| Flag | Mô tả |
|:-----|:-----------|
| `--json` | Xuất dạng JSON |
| `--output <format>` | Định dạng đầu ra (`text` hoặc `json`) |

**Kiểm tra:** GitHub CLI (`gh`), Claude CLI, Codex CLI, Command Code, Cursor CLI, Qwen CLI, Antigravity CLI (`agy`), Grok, Kimi Code CLI, Kiro CLI, pi và OpenCode CLI. `--json` in một giá trị boolean cho mỗi key, ví dụ `{ "github": true, "claude": true, "codex": false, ... }`.

**Ví dụ:**
```bash
oma auth status
oma auth status --json
```

### stack detect

Liệt kê các phần backend, frontend và mobile của dự án dựa trên manifest. Lệnh chỉ đọc: các tệp mà Git theo dõi hoặc không bỏ qua, không gồm thư mục phụ thuộc và thư mục build. `/stack-set` bắt đầu bằng lệnh này.

```text
oma stack detect [dir] [--json] [--output <format>]
```

Không có `dir` thì lệnh đọc thư mục gốc của dự án. Mỗi phần có `path`, `language`, `framework`, `skill` (skill có `stack/` mô tả phần đó), `from` (các tệp cho ra câu trả lời) và `details` (phiên bản và thư viện). Thư mục không có một câu trả lời rõ ràng được liệt kê trong `unsure` kèm lý do, ví dụ khi `package.json` và `pyproject.toml` nằm cạnh nhau.

**Ví dụ:**
```bash
oma stack detect --json
```

### verify

Xác minh đầu ra của subagent theo các tiêu chí mong đợi.

```text
oma verify agent <agent-type> [-w <workspace>] [--session-id <id>] [--task-id <id>] [--run-id <id>] [--json] [--output <format>]
oma verify judge --session-id <id> [--iteration <n>] [--no-emit] [--json] [--output <format>]
oma verify reviews --session-id <id> [--no-emit] [--json] [--output <format>]
```

**Đối số của `verify agent`:**

| Đối số | Bắt buộc | Mô tả |
|:---------|:---------|:-----------|
| `agent-type` | Có | Một vai trò: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore`, hoặc tên đầy đủ của agent (`db-engineer`) |

**Tùy chọn:**

| Flag | Mô tả | Mặc định |
|:-----|:-----------|:--------|
| `-w, --workspace <path>` | Đường dẫn workspace cần xác minh | Thư mục hiện tại |
| `--session-id <id>` | Chọn session plan và các báo cáo | |
| `--task-id <id>` | Chọn phạm vi và báo cáo của một task; cần session ID hoặc run ID | |
| `--run-id <id>` | Chọn chính xác báo cáo của run; suy ra session/task từ receipt cục bộ của nó | |
| `--json` | Xuất dạng JSON | |
| `--output <format>` | Định dạng đầu ra (`text` hoặc `json`) | |

**Hoạt động:** Chạy các kiểm tra đã cấu hình cho loại agent đã chỉ định, bao gồm test, kiểm tra tĩnh và việc tuân thủ phạm vi. Các kiểm tra code của workspace vẫn kiểm tra workspace khi một task hoặc run được chọn.

Khi có nhiều session plan hoặc run receipt khớp, việc xác minh thất bại và yêu cầu một định danh tường minh thay vì chọn file theo tên. Một run mới chưa có báo cáo không thể dùng lại báo cáo của run trước đó. `--run-id` kiểm tra agent và workspace của receipt trước khi dùng session/task của nó. Không có receipt cục bộ, hãy cung cấp cả ba ID. Báo cáo TDD legacy không có phạm vi chỉ được chấp nhận với plan legacy `.agents/plan.json`.

`verify judge` là cổng judge của `/oma-mode`. Lệnh chỉ đọc artifact và thoát với `0` khi `.agents/results/result-judge-{sessionId}-iter{N}.md` được gắn, bằng hash nội dung, với một biên nhận run `judge` (hoặc `qa-reviewer`) đã hoàn tất trong session `{sessionId}-judge` có fingerprint workspace vẫn khớp, hoặc khi file session ghi `judge-inline-fallback at iteration {N}`. Lệnh kiểm tra vòng lặp mới nhất trừ khi `--iteration` chỉ rõ một vòng, và thoát với `1` kèm lý do và cách khắc phục trong trường hợp ngược lại — kể cả với mọi vòng sau vòng thứ năm, giới hạn của `/oma-mode` — đồng thời thêm một sự kiện `gate.failed` vào session đang hoạt động trừ khi đặt `--no-emit`. Mỗi dòng `warning:` đều không chặn: một dòng báo judge nội tuyến, dòng khác báo judge dùng chung vendor và model với bên triển khai.

`verify reviews` là cổng kiểm tra review của `/ultrawork`. Lệnh đọc `.agents/results/reviews-{sessionId}.json`, bản ghi các review cần làm, và biên nhận các lượt chạy. Lệnh chỉ thoát với `0` khi mỗi review cần làm (`plan`, `verify`, `refine`, `flow`, `release`) có một lượt chạy `qa-reviewer` đã xong với task id đó trong phiên `{sessionId}-reviews`. `verify` luôn phải làm, review nào cũng cần mục ghi kèm lý do, và lượt chạy mới nhất của một review được tính. Biên nhận không ghi agent, nên không phát hiện được một agent tự bắt đầu và kết thúc nhiều lượt chạy. Khi thất bại, một sự kiện `gate.failed` được thêm vào phiên đang hoạt động, trừ khi dùng `--no-emit`.

Đường dẫn đã đăng ký là `verify agent`; cách viết top-level cũ `oma verify <agent-type>` bị từ chối với `Unexpected argument`.

**Kiểm tra chung (mọi loại agent):**
- **Kiểm tra phạm vi**: Đọc phạm vi task trong `.agents/results/plan-{sessionId}.json` ở thư mục gốc dự án, kể cả khi `--workspace` là thư mục con hoặc một worktree riêng. Thất bại khi có file trong `git diff`, hoặc file mới chưa được theo dõi, nằm ngoài phạm vi của agent. Không tính file của task khác trong cùng kế hoạch, file mới có từ trước kế hoạch và file của chính OMA.
- **Bằng chứng TDD**: Yêu cầu báo cáo đã chọn của mỗi task áp dụng phải chứa chính xác task ID của nó và các mục `red:` và `green:` riêng, không rỗng. Báo cáo từ session khác hoặc lần retry khác không thể thay thế báo cáo đã chọn.
- **Secret hardcode**: Quét các file `.py`, `.ts`, `.tsx`, `.js`, `.dart` để tìm các mẫu như `password = "..."`, `api_key = "..."` (loại trừ file test/ví dụ). Chỉ đọc các file mà Git theo dõi hoặc không bỏ qua.
- **Test Smells**: Phân tích cú pháp các file test mà working tree thay đổi so với `HEAD` (cùng các file chưa được theo dõi) và thất bại với những test luôn pass bất kể code làm gì. Không có gì được thực thi. JS/TS (`*.test.*`, `*.spec.*`, `__tests__/`) được phân tích bằng `oxc-parser`: không có assertion (`JS001`), test bị focus (`JS002`), test bị bỏ qua (`JS003`), trùng tiêu đề (`JS004`), trùng hook (`JS005`), promise trôi nổi (`JS006`), assertion hiển nhiên đúng (`JS007`). Python (`test_*.py`, `*_test.py`) được phân tích bằng `ast` của thư viện chuẩn qua `uv run --no-project python`, dự phòng bằng `python3`: không có assertion (`TS001`), assertion chỉ nằm trong `if`/`for`/`while`/`except` (`TS002`), nuốt ngoại lệ (`TS003`), bỏ qua vô điều kiện hoặc `xfail` không chặt (`TS004`), mệnh đề hiển nhiên đúng (`TS005`). Một test chỉ kiểm tra không bị crash sẽ nêu rõ điều đó trong tiêu đề hoặc comment (`smoke`, `does not throw`); mọi trường hợp cố ý khác dùng `test-smell: ignore[CODE] <reason>` trong comment ở dòng được báo cáo hoặc dòng ngay trên. Bị bỏ qua khi không có file test nào thay đổi; cảnh báo khi không thể phân tích một file test đã thay đổi. `--json` liệt kê mọi phát hiện trong `details`.
- **Comment TODO/FIXME**: Đếm các comment `TODO`, `FIXME`, `HACK`, `XXX` (cảnh báo nếu tìm thấy).

**Kiểm tra riêng theo agent:**

<!-- Stack manifests in this table are optional outputs of /stack-set, not shipped files. -->
<!-- oma-docs:ignore-start -->
| Loại agent | Kiểm tra bổ sung |
|:-----------|:-----------------|
| `backend` | Kiểm tra cú pháp, tìm chỗ có thể bị SQL injection (với Python dùng quy tắc `S608` của ruff qua `uvx`, còn lại dùng mẫu văn bản) và test, tất cả lấy từ các lệnh `verify` trong `.agents/skills/oma-backend/stack/stack.yaml` (do `/stack-set` tạo). Bị bỏ qua khi không có file này |
| `frontend` | Kiểm tra cú pháp và test theo các lệnh `verify` trong `.agents/skills/oma-frontend/stack/stack.yaml` (hoặc `.agents/skills/angular-developer/stack/stack.yaml` khi skill đó đã được cài); không có file này thì biên dịch TypeScript (`tsc --noEmit`) và test frontend (`vitest`). Luôn chạy: phát hiện inline style (`style={{`, chỉ cảnh báo), việc dùng kiểu `any` (thất bại nếu > 3) |
| `mobile` | Kiểm tra cú pháp và test theo các lệnh `verify` trong `.agents/skills/oma-mobile/stack/stack.yaml`; không có file này thì phân tích Flutter/Dart (`flutter analyze` hoặc `dart analyze`) và test Flutter (`flutter test`) |
| `engineer` | Các kiểm tra `backend`, `frontend` và `mobile` của từng miền mà thay đổi chạm tới: các miền có skill được task trong plan nêu tên (`oma-backend`, `oma-frontend`, `oma-mobile`), hoặc khi không có plan hay không nêu tên thì là các phần do `oma stack detect` chỉ ra có chứa file đã đổi. Mỗi kiểm tra ghi rõ miền của nó, miền không có file đổi thì bỏ qua |
| `qa` | Thất bại khi session không có báo cáo QA (`.agents/results/result-qa-*.md`) hoặc báo cáo không nêu kết luận (`PASS`, `WARNING`, `FAIL`, `NOT_ASSESSED`) |
| `debug` | Chạy test Python hoặc test frontend tùy theo loại project phát hiện được |
| `pm` | Xác thực rằng `.agents/results/plan-{sessionId}.json` tồn tại và là JSON hợp lệ |
| `refactor` | Cảnh báo khi một file test đã có từ trước bị sửa hoặc xóa |
| `db` | Thất bại khi một migration mới của Alembic, Prisma Migrate, SQLx hoặc sea-orm-migration không có cách quay lại và cũng không có comment `irreversible: <reason>` |
| `docs` | Thất bại khi tài liệu do task này sửa có tham chiếu hỏng, theo cách `oma docs verify` phát hiện |
| `tf-infra` | `terraform fmt -check` trên các file đã sửa và `terraform validate` trên module của chúng; bỏ qua khi thiếu terraform hoặc chưa `terraform init` |
| `architecture` | Cảnh báo về file bị sửa ngoài `docs/decisions/` và `.agents/results/` |
| vai trò khác | Chỉ các kiểm tra chung |
<!-- oma-docs:ignore-end -->

`stack.yaml` được đọc từ workspace, nếu không có thì từ thư mục gốc của dự án. Các lệnh trong đó chạy tại thư mục chứa `.agents/` đó, hoặc tại `verify.cwd` bên dưới, ví dụ một phần của monorepo.

Các kiểm tra của `engineer`, `refactor`, `db`, `docs`, `tf-infra` và `architecture` xem những gì vai trò đó đã sửa kể từ khi plan được viết, gồm cả commit; nếu không có plan thì xem phần chưa commit. File thuộc phạm vi của task khác được để cho task đó.

**Định dạng đầu ra:**
Mỗi kiểm tra báo `PASS`, `FAIL`, `WARN` hoặc `SKIP` kèm thông báo chi tiết. Kết quả tổng thể là `ok: true` chỉ khi không có kiểm tra nào thất bại.

**Ví dụ:**
```bash
# Verify backend output in default workspace
oma verify agent backend

# Verify frontend in specific workspace
oma verify agent frontend -w ./apps/web

# JSON output for CI
oma verify agent backend --json

# Verify one run's scope and evidence
oma verify agent backend --run-id run-123 --json

# Check that the /oma-mode judge ran as an independent run
oma verify judge --session-id 20260101-120000

# Check that each due /ultrawork review ran as a run of its own
oma verify reviews --session-id 20260101-120000
```

### hook run {#hook}

Dispatch một vendor hook event qua entry point hook duy nhất của oma. Đây là ABI chuẩn được wrapper `oma-hook.sh` do mỗi vendor tạo ra gọi tới. Cũng có thể dùng trực tiếp lệnh này để debug hoặc test handler chain một cách cô lập.

```text
oma hook run --vendor <v> --event <nativeEvent> [--matcher <tool>]
```

**Tùy chọn:**

| Flag | Bắt buộc | Mô tả |
|:-----|:---------|:-----------|
| `--vendor <v>` | Có | Định danh vendor. Một trong: `antigravity`, `claude`, `codex`, `commandcode`, `cursor`, `grok`, `kimi`, `kiro` hoặc `qwen`. |
| `--event <e>` | Có | Tên native hook event như đã đăng ký trong setting của vendor (ví dụ `UserPromptSubmit`, `PreToolUse`, `Stop`) |
| `--matcher <m>` | Không | Tên tool / matcher tùy chọn được chuyển tiếp từ hook registration (ví dụ `Bash`) |
| `--raw` | Không | In kết quả handler dưới dạng JSON. Các bridge trong process dùng tùy chọn này; khi đó `--vendor` cũng nhận `pi`, `opencode` và `kilo` |

**Contract của stdin / stdout:**
- **stdin**: JSON payload dạng vendor-native (cùng object mà vendor truyền cho các hook process).
- **stdout**: JSON theo dialect của vendor (hoặc văn bản thuần với prompt của kiro) khi có handler kích hoạt; rỗng khi không handler nào tạo đầu ra.
- **exit code**: luôn là `0` (fail-open — lỗi được ghi ra stderr và agent không bao giờ bị chặn).

**Luồng dữ liệu runtime:**

```mermaid
flowchart TD
  fire["Vendor fires oma-hook.sh --vendor claude --event UserPromptSubmit"] --> stdin["stdin: vendor JSON payload with prompt, cwd, sessionId"]
  stdin --> resolve["Resolve the handler chain from the route table built into the CLI (source: .agents/hooks/variants/claude.json)"]
  resolve --> run["Run in-process: keyword-detector, state-boundary, skill-injector, code-intelligence-primer"]
  run --> merge["Merge results: context concatenates; pre_tool last mutate wins; stop any block wins"]
  merge --> emit["Emit vendor dialect JSON on stdout"]
  emit --> exit["Exit 0"]
```

**Debug handler chain một cách cô lập:**

```bash
# Test what keyword-detector injects for a given prompt (Claude)
echo '{"prompt":"ultrawork the auth feature","cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Test a Bash pre_tool block (Claude): scm-guard denies staging a likely-secret file
echo '{"tool_name":"Bash","tool_input":{"command":"git add .env"},"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event PreToolUse --matcher Bash

# Test persistent-mode Stop enforcement (Codex)
echo '{"cwd":"/path/to/project"}' \
  | oma hook run --vendor codex --event Stop

# Test Antigravity prompt-time injection (agy fires PreInvocation)
echo '{"prompt":"brainstorm","cwd":"/path/to/project"}' \
  | oma hook run --vendor antigravity --event PreInvocation
```

Stdout rỗng nghĩa là chain không làm gì (no-op) với event đó. Một tên event mà route table của vendor không đăng ký (ví dụ `BeforeTool` với `antigravity`) sẽ chạy một chain rỗng và không in gì. Một JSON object trên stdout là vendor dialect mà agent session sẽ nhận.

**Ghi chú phạm vi:**
- Các entry `statusLine`/hud không được định tuyến qua `oma hook run` (phần hiển thị hot-path vẫn đi theo đường `bun` trực tiếp).
- Khi cả cài đặt project và global cùng đăng ký một event, bản global không làm gì trong `oma hook run`; hook của project xử lý event đó.

Xem `apps/cli/commands/hook/command.ts` để biết cách triển khai router và `apps/cli/commands/hook/probe/` để xem ma trận tương thích theo từng vendor.

**Ví dụ:**
```bash
# Inspect Claude keyword-detection output for a real prompt
echo '{"prompt":"plan the new checkout feature","cwd":"'$(pwd)'"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Verify a Qwen Stop event fires the persistent-mode block
echo '{"cwd":"'$(pwd)'"}' | oma hook run --vendor qwen --event Stop

# Check Antigravity hook output format
echo '{"prompt":"brainstorm","cwd":"'$(pwd)'"}' \
  | oma hook run --vendor antigravity --event PreInvocation
```

`oma hook script --vendor <v> --script <name>` chạy một hook handler đã cài qua memory adapter của CLI.

---

### hook probe

Thăm dò khả năng tương thích hook theo từng vendor và in ma trận coverage.

```text
oma hook probe [--vendor <list>] [--output <fmt>] [--hooks-dir <dir>]
```

**Tùy chọn:**

| Flag | Mô tả | Mặc định |
|:-----|:-----------|:--------|
| `--vendor <list>` | Các vendor cần probe, phân tách bằng dấu phẩy | `claude,codex,cursor,grok,kimi,kiro,qwen,antigravity` |
| `--output <fmt>` | Định dạng đầu ra: `text`, `md` hoặc `json` | `text` |
| `--hooks-dir <dir>` | Ghi đè thư mục `.agents/hooks/core` | Tự động phát hiện |

**Kiểm tra:** Với mỗi vendor, kiểm tra xem các core hook script (`keyword-detector`, `persistent-mode`, v.v.) có mặt hay không và variant JSON có ánh xạ event đúng tới handler chain hay không. Exit code là `1` nếu bất kỳ vendor nào báo trạng thái `failed`.

**Ví dụ:**
```bash
# Text matrix for all vendors
oma hook probe

# Markdown matrix (useful in CI PR comments)
oma hook probe --output md

# JSON for programmatic consumption
oma hook probe --output json | jq '.results[] | select(.status == "failed")'

# Probe a subset of vendors
oma hook probe --vendor claude,codex,antigravity
```

---

### vault

Quản lý API key và các secret khác trong keychain của OS (macOS Keychain, Linux Secret Service hoặc Windows Credential Manager), dựa trên `@napi-rs/keyring`. Giá trị không bao giờ xuất hiện trong shell history hay file môi trường; chỉ tên key được theo dõi trong `~/.oma/state/vault-index.json` để `oma vault list` có thể liệt kê mà không làm lộ giá trị secret.

```text
oma vault store <name> [--value <value>]
oma vault get <name>
oma vault list [--json]
oma vault delete <name>
```

**Lệnh con:**

| Lệnh con | Mô tả |
|:------------|:-----------|
| `store <name>` | Hỏi giá trị secret (nhập ẩn) và ghi nó dưới tên `name` trong keychain của OS. `--value <value>` nhận giá trị inline cho trường hợp không tương tác (hiển thị trong shell history; nên dùng prompt). |
| `get <name>` | In giá trị đã lưu ra stdout mà không trang trí gì thêm để có thể dùng trong shell: `export ANTHROPIC_API_KEY=$(oma vault get anthropic)`. Thoát với mã `2` khi key không tồn tại. |
| `list` | Liệt kê tên các key đã lưu kèm timestamp `createdAt`. Giá trị không bao giờ được hiển thị. |
| `delete <name>` | Xóa secret khỏi keychain và index. Cách viết cũ `vault rm` bị từ chối. |

**Quy tắc đặt tên key:** 1-64 ký tự thuộc `[A-Za-z0-9._-]`. Ví dụ: `anthropic`, `openai-prod`, `github_pat`, `sentry.dsn`.

**Dependency native:** Native module `@napi-rs/keyring` được nạp lazy; nếu nạp thất bại (ví dụ Linux headless không có `libsecret` hoặc `gnome-keyring`), lệnh báo một lỗi rõ ràng kèm gợi ý cài đặt thay vì âm thầm fallback.

**Ví dụ:**
```bash
# Store with a hidden interactive prompt
oma vault store anthropic

# Non-interactive (note: value is visible in shell history)
oma vault store openai --value sk-test-...

# Use in a shell pipeline
export ANTHROPIC_API_KEY=$(oma vault get anthropic)
oma agent spawn backend "Refactor /api/auth" 20260517-150000

# List entries (names only)
oma vault list

# Remove
oma vault delete anthropic
```

### cleanup

Dọn dẹp các tiến trình subagent mồ côi và file tạm.

```text
oma cleanup [--dry-run] [--json] [--output <format>]
```

**Tùy chọn:**

| Flag | Mô tả |
|:-----|:-----------|
| `--dry-run` | Hiển thị những gì sẽ được dọn mà không thay đổi gì |
| `--json` | Xuất dạng JSON |
| `--output <format>` | Định dạng đầu ra (`text` hoặc `json`) |

**Dọn dẹp:**
- Các file `subagent-*.pid` mồ côi trong thư mục tạm của OS (`os.tmpdir()`: thường là `/tmp` trên Linux, `$TMPDIR` trên macOS, `%TEMP%` trên Windows).
- Các file `subagent-*.log` mồ côi trong cùng thư mục đó.

**Ví dụ:**
```bash
# Preview what would be cleaned
oma cleanup --dry-run

# Clean up
oma cleanup

# JSON output for automation
oma cleanup --json
```

### code

Thiết lập `oma-code`, chương trình trả lời các câu hỏi của agent về code, và dùng nó để kiểm tra một Dart package.

```text
oma code install
oma code check [--project <path>] [--dart-sdk <path>] [--timeout <duration>] [--staged]
```

**Lệnh con:**

| Lệnh | Mô tả |
|:--------|:-----------|
| `code install` | Tải `oma-code` của phiên bản OMA này vào `$OMA_HOME/tools/oma-code/` (mặc định `~/.oma/tools/oma-code/`) và kiểm tra bằng SHA-256 của nó. `oma install` và `oma update` cũng làm như vậy. |
| `code check` | Phân tích một Dart package bằng Dart SDK của project, ví dụ trong một Git hook. `--project` mặc định là `apps/mobile`; `--timeout` (mặc định `60s`) áp dụng cho từng câu hỏi; `--staged` từ chối các input khác với Git index. |

`oma-code` trả lời được những gì và cho ngôn ngữ nào: [Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md#oma-code).

### code hotspots

Xếp hạng các file mã nguồn thay đổi thường xuyên và phức tạp: những ứng viên đầu tiên để refactor.

```text
oma code hotspots [path] [--limit <n>] [--json] [--output <format>]
```

**Đối số:**

| Đối số | Mô tả | Mặc định |
|:---------|:-----------|:--------|
| `path` | Thư mục có các file được xếp hạng | Thư mục hiện tại |

**Tùy chọn:**

| Flag | Mô tả |
|:-----|:-----------|
| `--limit <n>` | Số file được in ra (mặc định: `30`) |
| `--json` | Xuất dạng JSON |
| `--output <format>` | Định dạng đầu ra (`text` hoặc `json`) |

**Hiển thị:** với mỗi file là `changes` (số commit trong một năm qua), `complexity` (tổng độ phức tạp cyclomatic của mọi hàm) và `score` (tích của hai giá trị), từ điểm cao nhất xuống. Lệnh đo 300 file mã nguồn thay đổi nhiều nhất.

Cần có [lizard](https://github.com/terryyin/lizard): `uv tool install lizard` hoặc `pip install lizard`.

**Ví dụ:**
```bash
oma code hotspots --limit 4
```

```text
score  changes  complexity  file
12328       67         184  apps/cli/commands/update/run.ts
11250       45         250  apps/cli/__tests__/hooks-keyword-detector.test.ts
10192       49         208  apps/cli/commands/update/update-global.test.ts
10040       20         502  apps/cli/commands/skills/eval.test.ts
```

### visualize

Trực quan hóa cấu trúc project dưới dạng đồ thị phụ thuộc.

```text
oma visualize [--focus <node-or-path>] [--affected <paths...>] [--json] [--output <format>]
```

**Tùy chọn:**

| Flag | Mô tả |
|:-----|:-----------|
| `--focus <node-or-path>` | Chỉ chọn các tham chiếu mà node hoặc đường dẫn đó cần (theo bắc cầu) |
| `--affected <paths...>` | Tìm các định nghĩa, workflow và kiểm tra bị ảnh hưởng bởi thay đổi ở các đường dẫn này |
| `--json` | Xuất dạng JSON |
| `--output <format>` | Định dạng đầu ra (`text` hoặc `json`) |

**Hoạt động:** Phân tích cấu trúc project và tạo đồ thị phụ thuộc thể hiện quan hệ giữa skill, agent, workflow và tài nguyên dùng chung.

**Ví dụ:**
```bash
oma visualize
oma visualize --json
```

### search

Các primitive tìm kiếm cơ học bao gồm fetch, metadata, RSS, media, code và chấm điểm độ tin cậy. Hầu hết các lệnh con xuất JSON ra stdout (in đẹp với `--pretty`); `rss google` in ra một URL.

```text
oma search <subcommand> ...
```

**Lệnh con:**

| Lệnh con | Mục đích |
|:-----------|:--------|
| `fetch <url>` | Fetch URL qua pipeline strategy tự leo thang (api → probe → impersonate → browser → archive) |
| `api fetch <url>` | Fetch qua platform API handler khớp với URL (strategy đầu tiên mà `fetch` thử) |
| `api search <query>` | Tìm kiếm từ khóa dạng fan-out trên các nền tảng có hỗ trợ (`--platforms <list>`) |
| `meta <url>` | Trích xuất metadata OGP / JSON-LD / Schema.org |
| `rss fetch <url>` | Phát hiện và parse feed RSS / Atom |
| `rss google <query>` | Tạo URL RSS của Google News cho một truy vấn (`--locale`, mặc định `en-US`) |
| `web <query>` | Tìm kiếm bằng web provider đã chọn (`--provider`, `--limit`, `--timeout`) |
| `providers` | Liệt kê các provider đã đăng ký mà không gửi request mạng |
| `media <url>` | Trích xuất metadata media qua `yt-dlp` (1858 trang) |
| `archive <url>` | Fetch qua fallback AMP / archive.today / Wayback |
| `trust <domain>` | Xác định mức / điểm tin cậy của một domain |
| `code <query>` | Tìm code qua `gh` (GitHub) hoặc `glab` (GitLab) |
| `doctor` | Kiểm tra dependency (Chrome, `python3` + `curl_cffi`, `yt-dlp`, `gh`) |

**Tùy chọn chung cho các lệnh con nhận URL/query:**

| Flag | Mô tả | Mặc định |
|:-----|:-----------|:--------|
| `--timeout <duration>` | Timeout cho mỗi strategy, ví dụ `15s` (không được `trust` hoặc `code` chấp nhận) | `15s` (`30s` với `media`) |
| `--locale <value>` | Header `Accept-Language` | `en-US,en;q=0.9` |
| `--pretty` | In đẹp đầu ra JSON | `false` |

**Tùy chọn bổ sung của `fetch`:**

| Flag | Mô tả |
|:-----|:-----------|
| `--only <strategies>` | Các strategy cần chạy, phân tách bằng dấu phẩy (`api,probe,impersonate,browser,archive`) |
| `--skip <strategies>` | Các strategy cần bỏ qua, phân tách bằng dấu phẩy |
| `--include-archive` | Thêm strategy archive làm fallback cuối cùng |

**Tùy chọn bổ sung của `media`:**

| Flag | Mô tả |
|:-----|:-----------|
| `--subs` | Ghi phụ đề |
| `--sub-lang <list>` | Ngôn ngữ phụ đề, phân tách bằng dấu phẩy (mặc định: `en`) |
| `--format <spec>` | Format spec của yt-dlp |

**Tùy chọn bổ sung của `code`:**

| Flag | Mô tả | Mặc định |
|:-----|:-----------|:--------|
| `--host <github\|gitlab>` | Máy chủ | `github` |
| `--language <lang>` | Bộ lọc ngôn ngữ | |
| `--repo <owner/repo>` | Giới hạn theo kho lưu trữ | |
| `--limit <n>` | Số kết quả tối đa | `20` |

**Mã thoát:** `0` ok, `1` error, `2` blocked, `3` not-found, `4` invalid-input, `5` auth-required, `6` timeout.

**Ví dụ:**

```bash
# Auto-escalating fetch
oma search fetch https://example.com/article --pretty

# Force a single strategy
oma search fetch https://example.com --only browser

# Cross-platform keyword search via API handlers
oma search api search "RAG patterns" --platforms hackernews,reddit

# Find a repo's trust score
oma search trust github.com

# Code search (defaults to GitHub)
oma search code "useEffect cleanup" --language ts --limit 10

# Verify your local dependencies
oma search doctor
```

Registry cũng cung cấp các helper khám phá tường minh sau:

```bash
# Inspect which providers are registered without making a network request
oma search providers --json

# Use the selected web provider with bounded output
oma search web "latest browser automation" --limit 10 --timeout 30s --pretty

# Fetch metadata and feeds directly
oma search meta https://example.com/article --pretty
oma search media https://example.com/video --subs --sub-lang en --pretty
oma search archive https://example.com/article --pretty

# Platform API and RSS routes
oma search api fetch https://example.com/article --pretty
oma search api search "RAG patterns" --platforms hackernews,reddit --pretty
oma search rss fetch https://example.com/feed.xml --pretty
oma search rss google "browser automation"
```

`search` xuất JSON ngay cả khi không có `--json` (ngoại trừ `rss google`, lệnh này in ra một URL). `--pretty` chỉ thay đổi cách trình bày; nó không thay đổi schema kết quả. `search web` nhận `--provider`, `--limit`, `--timeout`, `--json` và `--pretty`. Nếu một strategy bị chặn hoặc thiếu dependency, hãy dùng bảng exit code ở trên và chạy lại `oma search doctor` trước khi đổi strategy.

### image

Tạo ảnh AI bằng vendor bạn đã đăng nhập, hoặc bằng nhiều vendor để so sánh.

```text
oma image <subcommand> ...
```

**Lệnh con:**

| Lệnh con | Mục đích |
|:-----------|:--------|
| `generate <prompt...>` | Tạo ảnh qua `codex` (gói ChatGPT của bạn), `antigravity` (CLI `agy`, miễn phí khi đăng nhập Gemini Code Assist) hoặc `pollinations` (API key, trả từ số dư pollen) |
| `edit <picture> <change...>` | Sửa một chi tiết trong ảnh bằng `codex` hoặc `antigravity`; ảnh gốc giữ nguyên |
| `doctor` | Cho biết từng vendor đã sẵn sàng chưa, làm được gì và một ảnh tốn bao nhiêu |
| `vendor list` | Liệt kê các vendor đã đăng ký và các model được hỗ trợ |

**Tùy chọn của `image generate`:**

| Flag | Mô tả | Mặc định |
|:-----|:-----------|:--------|
| `--vendor <name>` | `auto` (vendor sẵn sàng đầu tiên) \| `codex` \| `antigravity` \| `pollinations` \| `all` (so sánh) | `image.default_vendor`, nếu không có thì `auto` |
| `--size <size>` | Bất kỳ `WxH` nào có cạnh chia hết cho 16, trong khoảng 16–3840 và tỷ lệ khung hình 1:3–3:1; cũng chấp nhận `auto`. | `1024x1024` |
| `--quality <level>` | `low` \| `medium` \| `high` \| `auto` | `auto` |
| `-n, --count <n>` | Số lượng ảnh (1..5) | `1` |
| `--output-dir <path>` | Thư mục đầu ra | `.agents/results/images/{timestamp}-{shortid}/` (hậu tố `-compare` với `--vendor all`) |
| `--allow-external-output` | Cho phép đường dẫn đầu ra nằm ngoài `$PWD` | `false` |
| `--model <name>` | Model của vendor `pollinations`; `codex` và `antigravity` tự chọn model. | `flux` |
| `--timeout <duration>` | Timeout cho mỗi ảnh | `180s` |
| `-r, --reference <path>` | Ảnh tham chiếu; có thể lặp lại flag hoặc phân tách bằng dấu phẩy. `codex` nhận tối đa 5, `antigravity` tối đa 3, `pollinations` không nhận. Mỗi ảnh là PNG/JPEG/GIF/WebP ≤5MB (được xác thực bằng magic byte). | |
| `-y, --yes` | Bỏ qua bước xác nhận chi phí | `false` |
| `--no-prompt-in-manifest` | Lưu SHA256 của prompt thay vì văn bản gốc | `false` |
| `--dry-run` | In kế hoạch và ước tính chi phí; không thực thi | `false` |
| `--output <format>` | Định dạng đầu ra của CLI: `text` \| `json` | `text` |

Mỗi lần chạy ghi một `manifest.json` bên cạnh các ảnh đã tạo, ghi lại vendor, model, prompt (hoặc hash), kích thước, chất lượng và chi phí. Không file nào bị thay thế: trong thư mục đã có file này, nó ghi `manifest-2.json`, `manifest-3.json`, v.v. và in ra đường dẫn.

**Tuỳ chọn của `image edit`:** `--vendor auto|codex|antigravity` (`auto` dùng `codex`, sau đó `antigravity`), `--output-dir`, `--allow-external-output`, `--timeout`, `-y`, `--no-prompt-in-manifest`, `--dry-run` và `--output`, như `generate`. Kết quả được lưu thành `<name>-edit.<ext>` mà không thay thế file nào; `pollinations` và `--vendor all` bị từ chối với exit code 4. Vendor vẽ lại toàn bộ ảnh và chọn kích thước, định dạng; xem [Sửa ảnh](../guide/image-generation.md#editing-a-picture).

**Ví dụ:**

```bash
# Needs at least one authenticated vendor: POLLINATIONS_API_KEY (free key),
# a Codex login, or a signed-in agy. Check first with: oma image doctor
oma image generate "minimalist sunrise over mountains"

# Specific vendor + size + count, skip cost prompt
oma image generate "logo concept" --vendor codex --size 1024x1024 -n 3 -y

# All vendors in parallel for comparison
oma image generate "cat astronaut" --vendor all

# Cost estimate without spending
oma image generate "test prompt" --dry-run

# Use a reference image to guide style / subject (codex or antigravity)
oma image generate "same otter in dramatic lighting" --vendor codex -r ~/Downloads/otter.jpeg

# Multiple references (repeatable or comma-separated)
oma image generate "blend these styles" --vendor antigravity -r a.png -r b.png
oma image generate "blend these styles" --vendor antigravity -r a.png,b.png

# Sửa một chi tiết trong ảnh; cup.png giữ nguyên, out/cup-edit.png là file mới
oma image edit cup.png "make only the background light gray" --output-dir out

# Per-vendor doctor check
oma image doctor --output json
```

### video

Lập kế hoạch, author và render video short-form, explainer và demo. `generate` tạo brief, script, render spec và run manifest; cần có composition và compositor hoạt động trước khi render được một MP4 thật.

```text
oma video generate "three ways to reduce build times" --mode shorts --dry-run --output json
oma video generate "product walkthrough" --mode demo --polish --capture ./capture.mp4 --output json
oma video doctor --output json
oma video provider list --output json
oma video compose <runDir> --output json
oma video render <runDir> --output json
```

`generate` nhận `--mode shorts|explainer|demo`, `--aspect`, `--locale`, `--captions`, `--visual`, `--voice`, `--music`, `--duration`, `--compositor hyperframes|mpt`, `--capture`, `--source file|web`, `--url`, `--device`, `--ready-selector`, `--show-cursor`, `--polish`, `--capture-timeout` và `--capture-stop duration:<seconds>|selector:<css>`. Demo dùng bản ghi do bạn cung cấp qua `--capture`; `--source file` là mặc định, còn `--source web --url <url>` chỉ thêm URL làm ngữ cảnh (CLI không mở hay ghi hình browser). `--polish` đưa capture qua composition `Demo`, nơi thông tin cá nhân được che; không có nó thì MP4 output là capture thô, chưa che. `--visual stock` chọn provider Pexels khi key của nó đã được đặt, còn visual dạng slide cần `visual.ref` trong script trỏ tới một thư mục deck có sẵn. `--output-dir` chọn run root, `--allow-external-output` cho phép path nằm ngoài `$PWD`, `--max-usd` đặt trần chi phí, `-y, --yes` bỏ qua bước xác nhận chi phí, `--seed` cố định input planning, `--timeout` giới hạn thời gian của mỗi lần gọi provider visual và music, `--script` inject một `script.json` do agent viết và `--no-brief-in-manifest` lưu hash của brief thay vì nội dung brief. `--dry-run` dừng sau bước planning. `--output text|json` điều khiển CLI envelope. `--force` tạo lại mọi ảnh; khi không có cờ này, ảnh của lần chạy trước được giữ lại nếu yêu cầu không thay đổi.

`doctor` kiểm tra toolchain HyperFrames/MPT đã cache và nhận `--install`, `--upgrade`, `--install-mpt` và `--install-strudel`. `provider list` báo availability và trạng thái key của provider. `compose` scaffold hoặc làm mới composition của run và báo authoring contract; `render` chạy lint, render và probe output. Thiếu compositor, composition hoặc dependency của toolchain đều là lỗi. Đường `OMA_VIDEO_MOCK=1` chỉ dành cho test là chế độ placeholder duy nhất; một lần chạy bình thường không bao giờ thay thế bằng MP4 là file text hay file rất nhỏ.

Output JSON thành công chứa `runDir`, `manifestPath`, `scriptPath` và `renderSpecPath`; manifest ghi lại các provider đã chọn, input và asset đã tạo. Sau `compose`, hãy author composition đã sinh theo `AUTHORING.md` của nó, rồi chạy lại `render`. Nếu thiếu provider key, chạy `oma video doctor`; nếu một lần chạy demo dừng lại kèm hướng dẫn ghi hình, hãy cung cấp bản ghi bằng `--capture`; nếu render thất bại, sửa các diagnostics của composition trước khi thử lại.

### voice

Biến văn bản thành file WAV, hoặc file audio thành transcript, bằng ứng dụng Voicebox cục bộ hoặc backend VoiceStudio (`voice.backend`).

```text
oma voice say "The build is ready for review." --profile narrator --output-file done.wav
oma voice transcribe standup.m4a --output-file standup.md --language en
```

`say` nhận `--profile`, `--output-file`, `--language`, `--engine`, `--force` và `--no-manifest`. Không có `--profile` thì lấy `voice.asset_profile`; `--language` và `--engine` chỉ có tác dụng với Voicebox, và lệnh không phát gì. `transcribe` nhận `--output-file`, `--language`, `--model` và `--force`. Không có `--output-file` thì kết quả vào một thư mục mới trong `.agents/results/voice/`. Cả hai ghi `manifest.json` và giữ file có sẵn trừ khi có `--force`. Voicebox từ chối khi thiếu model; VoiceStudio có thể tải trọng số của engine speech trong lần dùng đầu tiên.

### star

Star oh-my-agent trên GitHub.

```text
oma star
```

Không có tùy chọn. Yêu cầu `gh` CLI đã được cài đặt và xác thực. Star repository `first-fluke/oh-my-agent`.

**Ví dụ:**
```bash
oma star
```

### describe

Mô tả các lệnh CLI dưới dạng JSON để introspection lúc runtime.

```text
oma describe [command-path]
```

**Đối số:**

| Đối số | Bắt buộc | Mô tả |
|:---------|:---------|:-----------|
| `command-path` | Không | Lệnh cần mô tả. Nếu bỏ qua, mô tả chương trình gốc. |

**Hoạt động:** Xuất một JSON object gồm tên, mô tả, đối số, tùy chọn và lệnh con của lệnh. Được AI agent dùng để hiểu các khả năng hiện có của CLI. Đường dẫn dùng dấu cách, ví dụ `skill eval`; dạng dấu hai chấm và các cách viết đã bị loại bỏ khác trả về `Unknown command`. `--json` được chấp nhận và không thay đổi gì, vì kết quả luôn là JSON.

**Ví dụ:**
```bash
# Describe all commands
oma describe

# Describe a specific command
oma describe "agent spawn"

# Describe a subcommand
oma describe "agent status"
```

---

## Lệnh nghiên cứu và artifact

Các nhóm lệnh này hữu ích khi đầu ra là một artifact nghiên cứu, một bài trình bày hoặc một báo cáo. Phần mô tả ở đây được cố ý viết ngắn; các hướng dẫn được liên kết giải thích workflow và các lựa chọn khôi phục.

### intel suggest

Đề xuất công việc sản phẩm từ các tín hiệu thị trường và repository:

```bash
oma intel suggest --topic "developer onboarding" --target ./my-product --dry-run
oma intel suggest --config .agents/intel.yaml --json
```

`--config` cung cấp toàn bộ cấu hình. Với các lần chạy một lần, `--topic`, `--target`, `--repos`, `--since` và `--last-commits` chọn input. `--output-dir` điều khiển báo cáo cục bộ, còn `--fixture` cung cấp một JSON fixture cục bộ để review một cách xác định. `--create-issue` tạo issue trên GitHub cho các candidate được chấp nhận và yêu cầu một target đã cấu hình cùng bước xác nhận; kết hợp nó với `--base-repo <owner/name>` để chọn repository, và chỉ dùng `--yes` trong bối cảnh tự động hóa đã được phê duyệt. `--dry-run` và `--json` là các cách kiểm tra an toàn.

### market

Nhóm market ủy quyền cho engine upstream `last30days` đã resolve. Bắt đầu với gate và resolver:

```bash
TOPIC="browser automation pain points"
oma market detect-trap "$TOPIC"
oma market resolve --output json
oma market run "$TOPIC" --days 30 --emit=compact
```

`market detect-trap` trả về exit 2 kèm một cách diễn đạt lại (reframe) cho các chủ đề rơi vào keyword trap hoặc quá rộng; `--force` chỉ bỏ qua gate đó khi người dùng muốn tiếp tục một cách tường minh. `market resolve` nhận `--refresh` và `--offline`, còn `market update` cài phiên bản last30days mà OMA đã xem xét, hoặc chuyển engine đã cài sang phiên bản đó. Lệnh hỏi trước; khi không có terminal, hoặc với `--json`, nó không cài gì nếu thiếu `--yes`. `market run` chuyển các đối số còn lại cho Python engine đã resolve và thêm `--save-dir` từ `market.save_dir` khi có truyền chủ đề. Đọc [Nghiên cứu thị trường](../guide/market-research.md) trước khi chọn các flag upstream; đầu ra `--help` của nó thuộc về engine được quản lý và thay đổi theo từng bản phát hành.

### docs

Dùng nhóm docs để kiểm tra drift của tài liệu. Các lệnh này thiên về báo cáo; `sync` liệt kê các candidate cho host agent và tự nó không sửa file.

```bash
oma docs verify --json
oma docs verify --no-urls --report-file .agents/results/docs-drift.md
oma docs sync HEAD~3..HEAD --json
oma docs i18n --json --min-severity HIGH
oma docs lint --json --locales ko,ja
```

`verify` kiểm tra các tham chiếu cục bộ và tạo lại `docs/generated/doc-refs.json`; `--urls-sync` chờ lượt kiểm tra URL tùy chọn bằng `lychee`. `sync` mặc định dùng các thay đổi đã stage, sau đó là `HEAD~1..HEAD`, và phát ra các candidate `{doc, changedFiles, matchedRefs}`. `i18n` báo cáo drift về cấu trúc giữa tài liệu gốc và bản dịch, còn `lint` báo cáo các vấn đề văn phong của tài liệu đã dịch (`cjk-em-dash`, `wrong-language`, `broken-bold`). Cả hai đọc `web/docs` và các thư mục Docusaurus trong `web/i18n`; vị trí khác được khai báo bằng [`docs.i18n` trong `oma-config.yaml`](../guide/configuration-reference.md). Lượt kiểm tra không tìm thấy tài liệu nào sẽ kết thúc với lỗi. Không lệnh con nào trong số này tự động sửa tài liệu.

### slide

`oma slide` làm việc trên một working directory gồm các HTML slide fragment 1920×1080. Quy trình tối thiểu chạy được là:

```bash
oma slide create --output-dir .agents/results/slides/demo
# author slide-01.html and meta.json in that directory
oma slide validate --workspace .agents/results/slides/demo --output json
oma slide preview --workspace .agents/results/slides/demo
oma slide bundle --workspace .agents/results/slides/demo
```

Quality gate báo cáo các phát hiện về overflow, overlap và cỡ chữ. Dùng `--slide <file>` để kiểm tra một slide và `--report-file <path>` với đầu ra JSON. Chỉ export sau khi đã validate:

```text
oma slide export pdf --workspace <dir> --output-file <file>
oma slide export png --workspace <dir> --output-dir <dir> --resolution 1080p
oma slide export pptx --workspace <dir> --output-file <file>
```

Export PPTX đang ở giai đoạn thử nghiệm: chữ nằm trong các hộp văn bản phía trên ảnh của từng slide, và `--pictures-only` giữ toàn bộ chữ trong ảnh. `slide import pptx <file>`, `slide asset fetch-video <url>` và `slide style list|preview|get <slug>` đảm nhận asset đầu vào và việc khám phá style. Xem [oma-slide](../guide/content-and-research.md#slides-and-presentations) để đưa ra quyết định authoring và nắm các ràng buộc của fixed stage.

### scholar

Tìm kiếm bài báo và metadata của công trình, sau đó validate sidecar trước khi chia sẻ:

```bash
oma scholar search "vision language action" --limit 10
oma scholar resolve "Attention Is All You Need"
oma scholar get --section statements "knows:generated/reconvla/1.0.0"
oma scholar get "10.48550/arXiv.1706.03762"
oma scholar cite "10.1109/CVPR.2016.90" --style apa
oma scholar lint paper.knows.yaml
```

`search` có thể giới hạn kết quả OpenAlex bằng `--year-min` và thêm Semantic Scholar bằng `--always-fallback`. `get --section` nhận `statements`, `evidence`, `relations`, `artifacts` hoặc `citation`. `lint --lenient` hạ các tham chiếu chéo bị treo giữa các record xuống mức cảnh báo; `--fail-on-warning` khiến cảnh báo bị tính là thất bại trong CI. CLI tìm trong Knows và OpenAlex cùng lúc, chuyển sang Semantic Scholar khi OpenAlex không có kết quả, và chỉ liệt kê một lần bài có cùng tiêu đề; nó không gửi sidecar lên upstream. `cite` in tài liệu tham khảo BibTeX, APA hoặc IEEE (`--style`) cho một DOI hoặc `arXiv:<id>` từ bản ghi của cơ quan đăng ký DOI; trường không có trong bản ghi sẽ được bỏ qua.

### explain

`/explain` là quy trình soạn nội dung. CLI kết xuất bản nháp do quy trình viết ra và kiểm tra kết quả:

```bash
oma explain render draft.md
oma explain render draft.md --template doc --theme card
oma explain lint draft.md
oma explain components flow
oma explain patch .agents/results/explain/2026-09-09-change.html --panel C panel.md
oma explain validate .agents/results/explain/2026-09-09-change.html
oma explain validate --input-dir .agents/results/explain --output json --report-file .agents/results/explain/report.json
```

`render` chuyển một bản nháp Markdown (một file, hoặc stdin với `-`) thành một trang HTML độc lập, lưu tại `.agents/results/explain/{YYYY-MM-DD}-{slug}.html`; dùng `--output-file` để chọn đường dẫn khác. Bản nháp chỉ chứa nội dung: mỗi tiêu đề `## ` là một bảng, bên trong là các khối thành phần (`flow`, `sequence`, `tree`, `timeline`, `limits`, `annot`, `kv`, `callout`, `quiz`). Trình kết xuất tự tính bố cục sơ đồ, xếp các bảng thành hàng và áp dụng giao diện (`--theme blueprint|card`, `--mode auto|light|dark`). `--style off|warn|strict` đặt mức kiểm tra câu chữ; với `strict`, chỉ một cảnh báo cũng làm lệnh thất bại. `components [name]` in cú pháp của một thành phần. `patch` thay một bảng dựa trên bản nháp được nhúng trong trang. `render --template sheet|doc` chọn giữa lưới các bảng và một cột có mục lục. `lint` chỉ kiểm tra câu chữ của bản nháp, không kết xuất.

Truyền một file hoặc `--input-dir`, không truyền cả hai. Việc validate bao quát contract HTML tự chứa và báo các lỗi dạng machine-readable; nó không đánh giá độ chính xác của phần giải thích. Xem [Code Explainer](../guide/code-explainer.md).

## Kiểm tra state, model và memory

Các nhóm lệnh sau cung cấp workflow state bền vững và chẩn đoán model/provider. Ưu tiên `--dry-run` cho các thao tác kiểu dọn dẹp và `--json` khi một chương trình khác sẽ sử dụng kết quả.

### state

```text
oma state list --json
oma state list --all-projects --project /path/to/project --search migration
oma state get <session-id> --json
oma state trajectory <session-id>
oma state trajectory <session-id> --open
oma state decisions list work --json
oma state verify --workflow work --session-id <session-id> --json
oma state verify --workflow work --checkpoint remediation-choice --instance <review-round> --session-id <session-id> --json
oma state archive --older-than 90d --dry-run --json
oma state purge --older-than 90d --dry-run --json
```

`state verify --workflow <name>` liệt kê các quyết định mà một lần chạy `work`, `ultrawork` hoặc `oma-mode` đáng lẽ phải ghi nhưng chưa ghi; biên nhận run cho biết những quyết định nào là cần thiết. Với `--checkpoint` và `--instance`, lệnh kiểm tra một quyết định duy nhất của bất kỳ workflow nào; liệt kê các checkpoint của một workflow bằng `state decisions list <workflow>`. `state summary [session-id]` xuất bản tóm tắt session vào coordination store.

`state emit` ghi một [L1](../getting-started/glossary.md#l1-and-l2-memory) event với category và metadata session tường minh. Lệnh từ chối một quyết định mà workflow yêu cầu nếu thiếu `instanceId`, trường cho biết quyết định đó nói về điều gì. `state migrate` chuyển các session legacy sang profile đã chọn. `state repair` sửa các state file bị lỗi định dạng. `state decisions list` và `state inject-log list|get` kiểm tra các quyết định bắt buộc và các mục audit về injection. `state trajectory` ghép các L1 event của một session với transcript của các vendor session tương ứng. Kết quả là một bản ghi theo từng lượt gồm prompt, phản hồi của model, tool call, thời gian thực thi và lượng token sử dụng; `--open` mở bản ghi này trong web dashboard tại `/trajectory`. Transcript được đọc từ kho session riêng của từng vendor: Claude Code, Codex, Antigravity, Grok, Qwen Code, Kiro, pi, Command Code, Kimi, DeepSeek Harness và Cursor. Các biến `CLAUDE_CONFIG_DIR`, `CODEX_HOME`, `KIMI_SHARE_DIR` và `DSH_HOME` được tôn trọng. Kiro chỉ ghi thời gian cho prompt, còn Cursor không ghi thời gian lẫn kết quả tool, nên transcript của Cursor được hiển thị toàn bộ thay vì cắt theo session. Vendor không có transcript đọc được chỉ hiển thị L1 event. `state activate`, `state archive` và `state purge` là các hành động tường minh; các flag hành động dạng boolean cũ bị từ chối. Chỉ archive hoặc purge sau khi đã xem kết quả dry-run, vì các lệnh này thay đổi state cục bộ.

### model

```bash
oma model check --json
oma model check --owner openai --fail-on-drift
oma model probe openai/gpt-5 --timeout 30s --json
oma model propose --owner anthropic --json
```

`model check` so sánh registry với danh sách model trực tiếp của vendor và có thể probe các candidate mới. `model probe` thử một slug với CLI của vendor tương ứng. `model propose` xuất một patch `models:` cho `oma-config`; chỉ dùng `--write` khi bạn thực sự muốn thay đổi cấu hình. Tình trạng sẵn sàng và quota của vendor có thể khiến probe thất bại ngay cả khi entry trong registry hợp lệ.

### agent evidence commands

Các native agent run dùng một trình tự có evidence làm căn cứ:

```bash
SESSION_ID="session-$(date +%Y%m%d-%H%M%S)"
oma agent context docs --difficulty Medium
oma agent begin docs docs "$SESSION_ID" --workspace .
# Use the runId and claimPath printed by begin.
oma agent verify "<run-id>" --required
# Or record one check and its real exit code
oma agent verify "<run-id>" -- bun run test
oma agent finish "<run-id>" "<claim-path>"
# Inspect, recheck without agents, or resume a session
oma agent resume "$SESSION_ID" --dry-run
oma agent resume "$SESSION_ID" --no-agents
# Run failed checks again, for example after a service was down
oma agent resume "$SESSION_ID" --no-agents --rerun-failed
# Preview or restore delivered files that changed after a claim
oma agent restore "<run-id>" --dry-run
oma agent restore "<run-id>"
```

- `agent context`: nạp ngữ cảnh do đồ thị chọn cho vai trò.
- `agent begin`: bắt đầu một lượt chạy, in ra run ID được tạo cùng `claimPath`, và cảnh báo khi checkout này không có plan của session.
- `agent verify`: thực thi các kiểm tra cố định (`--required`), thu hẹp chúng bằng `--affected`, hoặc chạy lệnh sau `--`. Stdout chỉ in các biên nhận JSON; đầu ra của kiểm tra đi ra stderr.
- `agent finish`: ghi nhận claim và chạy các kiểm tra còn thiếu hoặc đã cũ trước khi quyết định. Lệnh từ chối tệp được ghi trước `begin` hoặc `claimPath` của lượt chạy khác và giữ lượt chạy ở trạng thái mở.
- `agent resume`: với `--dry-run`, phân loại từng tác vụ là `reused`, `ready` (với `due`: `recheck` hoặc `agent`), `running` hoặc `blocked`. Với `--no-agents`, chạy các kiểm tra lại cần thiết và quyết định mà không khởi chạy agent. `--rerun-failed` cũng chạy lại các kiểm tra đã thất bại dù không có file nào thay đổi. `--max-attempts <n>` (mặc định `3`) giới hạn số lần thử lại agent mà plan cho phép.
- `agent restore <run-id> [files...]`: đưa các tệp bàn giao về đúng từng byte từ bản sao đã lưu ở `finish`, đồng thời giữ bản sao của nội dung bị thay thế. `--dry-run` in JSON ra stdout và diff ra stderr mà không ghi tệp. Tệp có nội dung hiện tại đang được một claim đã chấp nhận khác yêu cầu sẽ được giữ nguyên trừ khi bạn nêu tên tường minh.

Truyền `--no-recheck` cho `agent finish`, `agent resume` hoặc `agent spawn` để bỏ qua các kiểm tra tự động. Ngược lại, chúng chạy bằng quyền của người gọi: bên ngoài sandbox của agent đối với `spawn`, và bên trong sandbox khi agent gốc tự gọi `finish`. `agent verify`, `agent finish`, `agent restore` và `agent resume` nhận `--project-root <path>` để nhắm tới dự án khác.

Xem [Kết quả agent và tiếp tục phiên](../guide/agent-results-and-resume.md) để biết cấu trúc của plan và claim. Các lệnh này dành cho execution contract của OMA; công việc thông thường của người dùng có thể dùng `agent spawn` hoặc `agent review` thay thế.

### memory

```bash
oma memory status --json
oma memory keys --kind connection --dry-run --json
oma memory init --json
oma memory setup --port 3111 --dry-run --json
oma memory import --source claude --since 7d --dry-run --json
oma memory gc --scope sessions --keep 20 --dry-run --json
```

`memory gc --scope` nhận `all` (mặc định), `sessions` hoặc `serena`. `--max-age <duration>` cần có đơn vị, ví dụ `50d`; `0` tắt việc dọn dẹp theo tuổi. Khi dọn session, `memory gc` cũng xóa các bản sao tệp bàn giao và ảnh chụp cây làm việc chỉ được tham chiếu bởi các lượt chạy thuộc session đã xóa (`prunedRunFiles` trong JSON); bản thân các run record vẫn được giữ lại.

`memory keys` cấu hình kết nối Honcho hoặc credential cho embedding; `--dry-run` xem trước các đích đến mà không đọc hay ghi key. `memory setup` chuẩn bị một AgentMemory endpoint và có thể tùy chọn `--install` hoặc `--start` nó. `memory daemon` và `memory service` quản lý tiến trình cục bộ hoặc việc tích hợp OS service. `memory maintain backup|prune|vacuum`, `memory retry drain`, `memory upgrade` và `memory gc` là các thao tác bảo trì; hãy kiểm tra đầu ra JSON hoặc dry-run của chúng trước khi áp dụng. Bản sao lưu chép `~/.agentmemory` và, nếu AgentMemory giữ kho dữ liệu ở thư mục khác, cả thư mục đó dưới tên `data-dir/`.

Tính năng [tiếp tục công việc trên thiết bị khác](https://github.com/first-fluke/oh-my-agent/blob/main/docs/memory-hub.md) mặc định tắt. Hãy lưu thông tin xác thực của từng thiết bị bên ngoài kho mã. `oma memory hub scope --namespace <id>` cho phép xem trước liên kết với bản checkout hiện tại, nhánh chính xác và giá trị `OMA_HANDOFF_WORK` nếu có. Trên máy chủ cổng kết nối, chạy `oma memory hub serve` phía sau proxy HTTPS riêng của tailnet. Cổng chỉ lắng nghe trên giao diện loopback. Trước khi mở CLI của nhà cung cấp khác, chạy `oma memory hub sync` để trao đổi các bản tóm tắt đã loại bỏ thông tin nhạy cảm và lưu vào bộ nhớ đệm cục bộ để tham khảo.

## Quản lý skill

### Chọn lệnh skill {#choosing-a-skill-command}

Hãy bắt đầu với các lệnh offline. Các lệnh được đánh dấu **live** gọi model qua các vendor CLI bạn đã cấu hình, việc này tốn quota hoặc tiền; hầu hết các lệnh đó in bản xem trước chi phí và yêu cầu xác nhận trừ khi bạn truyền `--yes`.

| Mục tiêu | Lệnh | Gọi model | Ghi | Điều kiện tiên quyết |
|:-----|:--------|:------------|:-------|:-------------|
| Kiểm tra mức chồng lấn description giữa các skill | `oma skill audit` | Không | Không ghi gì | Các skill đã cài |
| Lint việc soạn SKILL.md | `oma skill lint [--skill <id>]` | Không | Không ghi gì | Các skill đã cài |
| Phát lại các verdict utility đã ghi | `oma skill eval --skill <id>` (mock, mặc định) | Không | Không ghi gì | Task fixture trong `.agents/eval/<id>/` với `_rollouts/` đã ghi; cần ít nhất 5 task chấm điểm được để ra quyết định |
| Đo utility của skill | `oma skill eval --skill <id> --live [--record]` | **Live**: một arm baseline và một arm treatment cho mỗi task (lặp lại với `--trials`), cộng thêm các lần gọi judge | `_rollouts/` chỉ khi có `--record` | Task fixture |

Với kết quả "no coverage" hoặc "insufficient", xem [Khắc phục sự cố](../guide/troubleshooting.md).

### skill audit {#skills-audit}

Kiểm tra các skill đã cài để phát hiện description chồng lấn, tính tổng quát kiểu black-hole và việc routing suy giảm theo kích thước thư viện.

```text
oma skill audit [--json] [--output <format>]
```

**Tùy chọn:**

| Flag | Mô tả |
|:-----|:-----------|
| `--json` | Xuất dạng JSON cho CI/CD |
| `--output <format>` | Định dạng đầu ra (`text` hoặc `json`) |

**Kiểm tra:**
- **Độ tương đồng description theo từng cặp**: độ tương đồng cosine TF-IDF giữa mọi cặp skill đã cài. Cảnh báo khi ≥ 60%, thất bại khi ≥ 75%.
- **Phát hiện black-hole**: đánh dấu mọi skill có độ tương đồng trung bình với tất cả skill khác là một outlier dương (≥ mean + 1.5 × stddev), cho thấy description quá chung chung và có thể chiếm quyền routing.
- **Suy giảm theo kích thước thư viện**: cảnh báo khi cài hơn 60 skill (độ chính xác routing suy giảm theo hàm logarit khi thư viện lớn dần).
- **Kiểm tra độ tập trung**: cảnh báo khi một skill phình thành một bundle — hơn 20 tài liệu tham chiếu (các file `.md` ngoài `SKILL.md`, không tính các cây vendored) hoặc phần thân `SKILL.md` dài hơn 25.000 ký tự. Skill tập trung hoạt động tốt hơn bundle (SkillsBench, arXiv:2602.12670); cách sửa là tách skill, không phải xóa.

**Mã thoát:** `0` khi mọi phát hiện đều nằm trong vùng warn hoặc không có phát hiện nào; `1` khi có ít nhất một cặp nằm trong vùng fail.

**Ví dụ:**
```bash
oma skill audit
oma skill audit --json | jq '.findings'
```

### skill lint {#skills-lint}

Phát hiện authoring smell (dấu hiệu viết kém) ở từng skill: lỗi chất lượng bên trong một `SKILL.md` duy nhất, khác với `skill audit` vốn kiểm tra quan hệ *giữa* các skill. Dựa trên phân loại skill smell của arXiv:2607.01456 (hơn 99% file SKILL.md ngoài thực tế có ít nhất một smell).

```text
oma skill lint [--skill <id>] [--json] [--output <format>]
```

**Tùy chọn:**

| Flag | Mô tả |
|:-----|:-----------|
| `--skill <id>` | Lint một skill duy nhất |
| `--json` | Xuất dạng JSON cho CI/CD |
| `--output <format>` | Định dạng đầu ra (`text` hoặc `json`) |

**Dấu hiệu:**

| Dấu hiệu | Mức độ | Ý nghĩa |
|:------|:---------|:--------|
| `missing-name` | fail | `name` trong frontmatter bị thiếu hoặc rỗng |
| `missing-description` | fail | `description` trong frontmatter bị thiếu hoặc rỗng — routing phụ thuộc vào trường này |
| `weak-description` | warn | description ngắn hơn 40 ký tự — quá sơ sài để làm căn cứ routing |
| `body-too-long` | warn | phần thân SKILL.md dài hơn 500 dòng — chuyển chi tiết vào `resources/` theo cơ chế progressive disclosure |
| `template-placeholder` | warn | còn sót văn bản `{Placeholder}` bên ngoài code span |
| `broken-reference` | fail | tham chiếu tới một file `resources/`, `config/`, `scripts/` hoặc `assets/` không tồn tại |
| `verbose-description` | warn | description dài hơn 350 ký tự — chỉ giữ trong đó các trigger routing và các trường hợp loại trừ, chuyển chi tiết thao tác sang tài liệu tham chiếu |
| `malformed-frontmatter` | fail | SKILL.md không bắt đầu bằng một YAML frontmatter mapping hợp lệ |
| `invalid-directory`, `missing-skill-file`, `unreadable-skill-file` | fail | skill được chọn bằng `--skill` không phải là thư mục, không có SKILL.md, hoặc không đọc được |

**Mã thoát:** `0` khi không có dấu hiệu mức fail; `1` khi có ít nhất một dấu hiệu mức fail.

**Ví dụ:**
```bash
oma skill lint
oma skill lint --skill oma-scholar
oma skill lint --json | jq '.smells'
```

### skill eval {#skills-eval}

Đo utility của từng skill: việc load một skill có thực sự cải thiện kết quả của các held-out task hay không? Đây là phần bổ trợ về *utility* cho `skill audit` (vốn đo sự chồng lấn ranh giới giữa các description). Trong khi `audit` hỏi “hai skill có trùng nhau không?”, `eval` hỏi “skill này có giúp ích không?”

```text
oma skill eval [--skill <id>] [--mock | --live] [--record] [--yes]
               [--against <path>]
               [--task-dir <path>] [--max-tasks <n>] [--trials <n>]
               [--neg-transfer] [--routing] [--require-coverage]
               [--json] [--output <format>]
```

**Tùy chọn:**

| Flag | Mô tả |
|:-----|:-----------|
| `--skill <id>` | Skill hoặc workflow cần đánh giá (tên đơn giản, không có dấu phân cách đường dẫn). Mặc định là `_all`. |
| `--mock` | Replay các rollout đã ghi từ `_rollouts/` (mặc định; xác định, không dispatch LLM). An toàn cho CI. |
| `--live` | Dispatch agent trực tiếp — chạy hai arm (baseline và treatment) cho mỗi task qua dispatch nội bộ. In bản xem trước chi phí và hỏi xác nhận trừ khi có `--yes`. |
| `--against <path>` | Chạy thêm một `SKILL.md` khác, hoặc một thư mục chứa file đó, và so sánh hai bản văn. Cần `--live` và `--skill`. |
| `--record` | Ghi các live rollout đã capture (kể cả verdict của judge) vào `_rollouts/` để replay bằng `--mock` về sau. Chỉ có ý nghĩa khi dùng với `--live`. |
| `--yes` | Bỏ qua prompt xác nhận sau bản xem trước chi phí. Chỉ có ý nghĩa khi dùng với `--live`. |
| `--task-dir <path>` | Ghi đè thư mục task fixture (phải nằm trong workspace root). Mặc định: `.agents/eval/<skill>/`. |
| `--max-tasks <n>` | Giới hạn số task được đánh giá (áp dụng theo thứ tự sắp xếp xác định). |
| `--trials <n>` | Lặp lại mỗi arm n lần theo thứ tự xen kẽ (1–10; chỉ với `--live`). |
| `--neg-transfer` | Lấy mẫu thêm các task lân cận cùng domain để phát hiện negative transfer (tắt theo mặc định). |
| `--routing` | Đo mức kích hoạt: model sẽ load skill đã cài nào cho mỗi task (`--live` đo trực tiếp; mock phát lại bản ghi). |
| `--require-coverage` | Thoát với mã khác 0 khi tìm thấy ít hơn 5 task (tránh việc CI báo xanh một cách âm thầm). |
| `--json` | Xuất dạng JSON cho CI/CD |
| `--output <format>` | Định dạng đầu ra (`text` hoặc `json`) |

**Cách hoạt động:**

Với mỗi task fixture trong `.agents/eval/<skill>/`:
1. **Baseline arm** — task prompt được dispatch mà không load skill.
2. **Treatment arm** — `SKILL.md` được thêm vào đầu prompt rồi dispatch. Các file của skill nằm trong một thư mục mà prompt nêu tên.
3. Mỗi arm được checker của nó chấm điểm (mặc định là judge; assert hoặc regex cho các lựa chọn opt-in xác định; command cho task thay đổi một project).
4. `utilityLift = weighted_mean(treatment scores) − weighted_mean(baseline scores)`.

**Quyết định:**

| Quyết định | Điều kiện |
|:---------|:---------|
| `pass` | `utilityLift ≥ 5%` với ít nhất 2 trial, và khoảng 95% nằm trên 0 |
| `warn` | `utilityLift > 0%` nhưng chưa đủ để `pass` |
| `fail` | `utilityLift ≤ 0%` (mã thoát 1) |
| `insufficient` | Ít hơn 5 task có thể chấm điểm (mã thoát 1 chỉ khi có `--require-coverage`) |

**Chế độ khuyến nghị:** Dùng `--live` với judge checker để đo utility thực tế của skill. Dùng `--mock` để replay offline các verdict judge đã ghi hoặc để chạy các contract check `assert`/`regex` xác định.

**Chọn chế độ:** chỉ các flag quyết định chế độ. Một lần chạy là live chỉ khi truyền `--live`; replay mock là mặc định. Không có biến môi trường nào ghi đè điều này, vì vậy hãy giữ `--live` ngoài các lệnh CI.

**Mã thoát:** `0` khi pass hoặc warn; `1` khi fail hoặc insufficient kèm `--require-coverage`.

**Ví dụ:**
```bash
# Replay recorded rollouts (CI-safe)
oma skill eval --skill oma-scholar

# Live run with cost preview
oma skill eval --skill oma-scholar --live

# Live run, record results for future mock replay, skip prompt
oma skill eval --skill oma-scholar --live --record --yes

# JSON output for CI
oma skill eval --skill oma-scholar --json

# Fail CI when no tasks exist
oma skill eval --skill oma-scholar --require-coverage

# Compare a shorter text with the installed one
oma skill eval --skill oma-scholar --live --trials 3 --against drafts/oma-scholar/SKILL.md

# Limit to 10 tasks
oma skill eval --skill oma-scholar --max-tasks 10
```

Xem [hướng dẫn Đánh giá Utility của Skill](../guide/skill-eval.md) để biết định dạng fixture trong `.agents/eval/` và các loại checker.

---

### help

Hiển thị thông tin trợ giúp.

```text
oma help
```

Hiển thị toàn bộ nội dung trợ giúp với tất cả lệnh hiện có.

### version

Hiển thị số phiên bản.

```text
oma version
```

Xuất phiên bản CLI hiện tại rồi thoát.

---

## Khắc phục sự cố {#troubleshooting}

| Triệu chứng | Nguyên nhân | Cách sửa |
|:--------|:------|:----|
| `Unknown command: ... Use oma --help.` | Một alias ngắn (`viz`, `s`, `img`), một cách viết dấu hai chấm (`agent:spawn`, `memory:init`), hoặc dạng số nhiều `skills audit` / `lint` / `eval` | Dùng đường dẫn chuẩn trong [Bí danh và cách viết đã bị loại bỏ](#aliases) |
| `Unexpected argument for oma <path>. Use oma <replacement>.` | Một lệnh con đã đổi tên, chẳng hạn `vault rm`, `search api <url>` hoặc `verify backend` | `vault delete`, `search api fetch <url>`, `verify agent backend` |
| `Removed option -r. Use --project-root.` (cũng như `--root`, `--session`, `--timeout-minutes`, `--max-age-days`) | Tùy chọn đã được đổi tên | Dùng cách viết mà thông báo in ra: `--project-root`, `--session-id`, `--timeout`, `--expires-after` hoặc `--max-age` |
| `Invalid duration: 30. Include a unit, e.g. 30s or 2m.` | Một tùy chọn thời lượng như `--expires-after` hoặc `--max-age` nhận một số trần | Thêm đơn vị, ví dụ `30d` |
| `Interval was rounded. Review with --dry-run, then re-run with --accept-rounded to register it.` | Giá trị `--every` không phải là một bước cron gọn | Xem trước bằng `--dry-run`, rồi thêm `--accept-rounded` hoặc dùng `--cron` |
| `Nothing to set: pass at least one of --gate, --budget-minutes, --end, --description` | `oma goal set` được chạy mà không có contract | Thêm `--gate`, `--budget-minutes`, `--end` hoặc `--description` |

Với các sự cố về cài đặt, vendor, hook và schedule, xem [hướng dẫn Khắc phục sự cố](../guide/troubleshooting.md).

---

## Biến môi trường

| Biến | Mô tả | Dùng bởi |
|:---------|:-----------|:--------|
| `OH_MY_AG_OUTPUT_FORMAT` | Đặt thành `json` để JSON trở thành đầu ra mặc định; một `--output text` tường minh được ưu tiên | Các lệnh dùng chung tùy chọn `--json` / `--output` |
| `MEMORIES_DIR` | Ghi đè đường dẫn thư mục memories | `agent status` |
| `OMA_GATE_TIMEOUT_MS` | Giảm ngân sách 25 giây của stop gate do `oma goal set --gate` đặt | Stop hook của persistent-mode |

`oma skill eval` không có biến môi trường nào ghi đè chế độ của nó; chỉ `--live` mới khiến một lần chạy là live.

---

## Bí danh và cách viết đã bị loại bỏ {#aliases}

`oma` là alias duy nhất: đó là tên binary ngắn của `oh-my-agent`, và cả hai đều được cài cùng package.

Các cách viết cũ bị từ chối với `Unknown command`, `Unexpected argument` hoặc `Removed option`. Hãy dùng dạng chuẩn:

| Cách viết cũ | Dùng |
|:-------------|:----|
| `viz`, `s`, `img`, `vid`, `sl` | `visualize`, `search`, `image`, `video`, `slide` |
| Các dạng dấu hai chấm như `agent:spawn`, `memory:init`, `schedule:add` | `agent spawn`, `memory init`, `schedule create` |
| `skills audit`, `skills lint`, `skills eval` | `skill audit`, `skill lint`, `skill eval` |
| `verify <agent-type>` | `verify agent <agent-type>` |
| `vault rm` | `vault delete` |
| `recap --tool gemini`, `memory import --source gemini` | Không có thay thế: đã bỏ phần đọc lịch sử Gemini CLI; Antigravity có phần đọc riêng (`--tool antigravity`) |
| `bridge <url>`, `OMA_BRIDGE_URL` | Trỏ thẳng MCP client tới URL |
| `serena check`, `serena setup` | `code check`, `code install` |
| `oma-dart-check` | `oma code check` |
| `search api <url>`, `search api:search`, `search rss <url>`, `search rss:google` | `search api fetch <url>`, `search api search`, `search rss fetch <url>`, `search rss google` |
| `slide new`, `slide viewer`, `image list-vendors`, `video list-providers` | `slide create`, `slide preview`, `image vendor list`, `video provider list` |
| `-r`, `--root` | `--project-root` |
| `--session` | `--session-id` |
| `--timeout-minutes <n>` | `--timeout <duration>` |
| `--max-age-days <n>` | `--expires-after <duration>` (`schedule create`) hoặc `--max-age <duration>` (`memory gc`) |

Những gì các phiên bản cũ đã ghi vào scheduler, tệp MCP và Git hook vẫn hoạt động: `schedule:run`, `bridge`, `serena check`, `serena reap` và `serena daemon:gc` vẫn được phân giải.
