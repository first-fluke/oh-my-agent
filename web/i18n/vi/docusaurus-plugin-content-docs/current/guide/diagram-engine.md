---
title: "Hướng dẫn: Diagram Engine (archify và stack-diagram)"
sidebar_label: Diagrams
description: "Cách oh-my-agent chuyển diagram cấu trúc sang upstream skill tt-a1i/archify (với Mermaid là SSOT dạng văn bản và phương án dự phòng) và poster tech-stack sang Caru-ini/stack-diagram — cả hai chỉ qua skill routing, không có command oma riêng và không có config key."
---

# Diagram Engine {#diagram-engine}

`/architecture` (ADR, recommendation, review) và `/explain` (archify sidecar tùy chọn) có thể tạo diagram tương tác. Artifact của `/architecture` luôn có block **Mermaid** trong Markdown: đó là SSOT dạng văn bản, bền lâu và so sánh được trong Git. Theo mặc định, `/explain` vẽ diagram inline SVG.

Khi cần một diagram HTML tương tác, oh-my-agent dùng hai upstream agent skill theo cùng pattern với `oma-slide` (`ppt-master`) và `oma-explanation` (`Understand-Anything`) — **không có CLI `oma diagram` và không có config key `diagram:`**:

- **Route cấu trúc — [archify](https://github.com/tt-a1i/archify)** (Apache-2.0, Node ≥ 18, không có runtime dependency): biến typed JSON IR thành diagram HTML tương tác đã được validate (theme sáng/tối, pan-zoom, search, relationship tracing, export PNG/SVG/WebM).
- **Stack route — [stack-diagram](https://github.com/Caru-ini/stack-diagram)** (MIT, Python 3.9+, cần network để lấy logo): biến stack sản phẩm của vendor hoặc topology hạ tầng thành poster HTML với logo chính thức của vendor.

Mermaid không bao giờ bị bỏ: nó vẫn là SSOT dạng văn bản trong các Markdown artifact. File HTML từ cả hai upstream skill là file dẫn xuất nằm cạnh artifact — được link, không bao giờ embed.

---

<a id="always-the-latest-archify--nothing-to-install"></a>
## Tải upstream skill {#load-the-upstream-skills}

Bạn không phải cài gì. Agent dùng bản đã cài cho runtime của bạn và, với `archify`, cả thư mục mà `ARCHIFY_HOME` trỏ tới. Nếu không có, agent tải cho tác vụ đó [phiên bản mà OMA đã xem xét](../core-concepts/skills.md#skills-from-other-repositories). Agent đọc `SKILL.md` trong thư mục đó (`$SKILL_DIR`) và chạy các script upstream từ đó.

Khi skills CLI từ chối `archify` vì security audit của nó, agent chỉ hỏi bạn nếu chính bạn đã nêu tên `archify`. Trong các trường hợp khác, bạn nhận được diagram Mermaid.

---

## Chọn route {#route-selection}

Protocol dùng chung nằm trong `.agents/skills/_shared/conditional/diagram-engine.md`:

| Tín hiệu (khớp đầu tiên được chọn) | Route |
|---|---|
| Prompt nêu tên `archify` | cấu trúc (`archify`) |
| Prompt chỉ yêu cầu Mermaid | cấu trúc (chỉ Mermaid) |
| Prompt nêu tên `stack-diagram` hoặc yêu cầu logo vendor | stack |
| Phần lớn node là sản phẩm hoặc dịch vụ của vendor (AWS, Vercel, Postgres, Hono, …) và bạn muốn topology stack, hạ tầng hoặc triển khai | stack |
| Boundary, thứ tự gọi, data flow, vòng đời hoặc bất kỳ cấu trúc ADR nào | cấu trúc (`archify` khi resolve được, nếu không thì Mermaid) |

---

## Route cấu trúc (`archify` ↔ Mermaid) {#structural-route-archify--mermaid}

`/architecture` theo sequence sau khi một quyết định làm thay đổi cấu trúc:

1. Luôn viết block Mermaid trước.
2. Tải `archify` như mô tả ở trên. Nếu không có `archify` hoặc thiếu Node.js ≥ 18, chỉ giao Mermaid và nêu lý do.
3. Đọc `$SKILL_DIR/SKILL.md`, schema tương ứng và một example, rồi viết `<artifact-stem>.archify.json` theo ý nghĩa của topology Mermaid.
4. Chạy `validate` → repair → `deliver` trực tiếp qua `$SKILL_DIR/bin/archify.mjs` với `ARCHIFY_UPDATE_CHECK_DISABLED=1` (skill không tìm bản cập nhật trên mạng):

```bash
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" validate architecture adr-auth.archify.json --quality showcase --json
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" deliver  architecture adr-auth.archify.json adr-auth.archify.html --quality showcase --json
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" visual-check adr-auth.archify.html --json   # optional; exit 2 = no Chrome
```

5. Repair có giới hạn: dừng khi spec pass, khi convergence rule của archify kích hoạt, sau 3 lần repair / 10 phút (`/architecture`) hoặc 2 lần / 5 phút (`/explain`), hoặc khi cùng một diagnostic lặp lại. Không bao giờ xóa semantic label chỉ để pass.
6. Link HTML cạnh Markdown artifact — không bao giờ embed.

```mermaid
flowchart TD
  pick["Pick route in diagram-engine.md"] --> author["Author the Mermaid block"]
  author --> resolve{"archify skill resolves?"}
  resolve -->|no| mermaidOnly["Deliver Mermaid and report skip reason"]
  resolve -->|yes| spec["Author .archify.json from Mermaid using SKILL.md + schemas"]
  spec --> loop["validate and repair (bounded)"]
  loop -->|passes| deliver["deliver .archify.html"]
  loop -->|"bound or convergence reached"| keep["Keep Mermaid, leave .archify.json, report diagnostics"]
  deliver --> link["Link .archify.html from Markdown"]
```

### `/architecture` {#architecture}

Chỉ dùng cho quyết định về cấu trúc (boundary, dependency, data flow). Output cạnh Markdown artifact dưới `docs/decisions/` hoặc `.agents/results/architecture/`:

```text
adr-notification-service.md            # Mermaid block + "Interactive:" link
adr-notification-service.archify.json  # frozen spec (kept even on failure)
adr-notification-service.archify.html  # delivered viewer
```

### `/explain` {#explain}

Tùy chọn: hãy yêu cầu trong prompt (`/explain 640 with archify`). Contract riêng của explainer (single self-contained file, CSS-variable theming) không cho embed một HTML document đầy đủ thứ hai. Vì vậy agent resolve upstream skill `archify` theo `diagram-engine.md`, tạo `{date}-{slug}.archify.html` (+ `.archify.json`) từ diagram `flow` hoặc `sequence` chính của explainer (tối đa 2 lần / 5 phút) và link nó bằng một relative anchor thường. Thiếu skill hoặc sidecar thất bại không bao giờ chặn explainer.

---

## Stack poster (`stack-diagram`) {#stack-posters-stack-diagram}

Khi diagram là tech-stack hoặc topology hạ tầng mà các node là sản phẩm của vendor (AWS, Vercel, Postgres, …) và bạn yêu cầu logo, `/architecture` đi theo **stack route**.

- Tải: như mô tả ở trên. Nếu không tải được skill, workflow fallback về route cấu trúc và nói rõ điều đó.
- Output: `<artifact-stem>.stack.html` cạnh Markdown artifact, được link dưới section Diagram dưới dạng `Stack: …`. Block Mermaid vẫn là SSOT.
- Chỉ HTML. File PNG và draw.io của upstream cùng screenshot check của nó cần Playwright + Chromium; oma không bao giờ cài hoặc chạy chúng.
- Gallery upload của upstream (`share.py`) bị bỏ qua trừ khi bạn yêu cầu publish một cách rõ ràng.
- Giới hạn: 2 lần build, tổng cộng 5 phút; một lần chạy `build.py` sạch là tiêu chí chấp nhận.

Viết "archify" trong prompt để buộc dùng route cấu trúc, hoặc "stack-diagram" / "with logos" để buộc dùng stack route.

---

## Failure mode {#failure-modes}

| Tình huống | Kết quả |
|---|---|
| Không resolve được upstream skill (offline, thiếu `bunx`, thiếu Node/Python) | Mermaid (hoặc HTML chính của `/explain`) được giao, và lý do bỏ qua hoặc thất bại được báo |
| `validate` của `archify` không hội tụ | Mermaid vẫn là diagram được giao; `.archify.json` cuối để lại cho người; diagnostics được báo nguyên văn |
| Thiếu Chrome cho `visual-check` | Báo `skipped`, không bao giờ coi là pass |
| `build.py` của `stack-diagram` thất bại sau 2 lần hoặc 5 phút | Mermaid vẫn là diagram được giao; file HTML nguồn được để lại bên cạnh; lỗi cuối cùng được báo |

---

## Bước tiếp theo {#next-steps}

- [Code Explainer](./code-explainer.md) — `/explain`, archify sidecar tùy chọn của nó và route `Understand-Anything`
- [`/architecture` workflow](../core-concepts/workflows.md#architecture) — ADR và review chứa block Mermaid
- archify upstream: [tt-a1i/archify](https://github.com/tt-a1i/archify)
- stack-diagram upstream: [Caru-ini/stack-diagram](https://github.com/Caru-ini/stack-diagram)
