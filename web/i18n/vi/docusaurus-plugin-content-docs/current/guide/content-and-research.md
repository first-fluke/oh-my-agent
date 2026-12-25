---
title: "Hướng dẫn: Workflow nội dung và nghiên cứu"
sidebar_label: Tổng quan
description: Chọn pathway oh-my-agent phù hợp, kèm prerequisite, cho trích xuất PDF, HWP và Office, voice, nghiên cứu học thuật và web, slide, hình ảnh, video, code explainer, diagram, nghiên cứu thị trường, recap, dịch thuật và viết học thuật.
---

# Workflow nội dung và nghiên cứu {#content-and-research-workflows}

Hướng dẫn này định tuyến công việc về tài liệu, âm thanh, nghiên cứu, media và thuyết trình đến capability sở hữu nó. Bắt đầu từ artifact cần tạo, sau đó dùng command hoặc skill entry point nhỏ nhất để tạo kết quả có thể review. Capability nào có hướng dẫn riêng sẽ có link ở cột cuối; phần còn lại được trình bày ngay trên trang này.

| Nhu cầu | Entry point | Prerequisite | Kết quả đầu tiên | Hướng dẫn |
|---|---|---|---|---|
| Trích xuất PDF | Skill `oma-pdf` hoặc command `uvx opendataloader-pdf` bên dưới | `uv` (cho `uvx`), Java 11+; Bun cho bản scan tiếng Hàn và tiếng Anh | Markdown, text, JSON hoặc extraction report ngắn | [bên dưới](#extract-pdf-content) |
| Trích xuất file HWP, Word, Excel hoặc PowerPoint | Skill `oma-hwp` và `bunx kordoc@latest` | Bun | Markdown hoặc JSON/chunk có cấu trúc | [bên dưới](#extract-hwp-family-documents) |
| Phát hoặc transcript audio | `/oma-voice`, `oma voice` | Ứng dụng Voicebox tại `127.0.0.1:17493`, hoặc VoiceStudio tại `127.0.0.1:3900` | Audio kèm manifest, hoặc `transcript.md` kèm manifest | [bên dưới](#generate-speech-or-transcribe-audio) |
| Tìm và xác minh paper | `oma scholar` | không có; tùy chọn `S2_API_KEY`, `OPENALEX_API_KEY` | Search result, sidecar đã fetch hoặc lint report | [bên dưới](#search-and-validate-scholarly-material) |
| Tìm kiếm web hoặc fetch một trang | Skill `oma-search`, `oma search` | tùy chọn Chrome, Python `curl_cffi`, `yt-dlp`, `gh` (kiểm tra bằng `oma search doctor`) | JSON trên stdout | [CLI Commands: search](../cli-interfaces/commands.md#search) |
| Tạo presentation | Skill `oma-slide` và `oma slide` | Chrome, hoặc `OMA_CHROME_PATH` | HTML slide đã validate và export tùy chọn | [bên dưới](#slides-and-presentations) |
| Tạo hình ảnh | Skill `oma-image`, `oma image generate` | một trong `POLLINATIONS_API_KEY`, `codex login` hoặc `agy` đã đăng nhập | Hình ảnh kèm `manifest.json` dưới `.agents/results/images/` | [Tạo hình ảnh](./image-generation.md) |
| Làm video ngắn, explainer hoặc demo | `/video`, `oma video` | Node.js 22+, FFmpeg, sau đó `oma video doctor --install` | Run directory dưới `.agents/results/videos/`; MP4 sau `oma video render` | [Tạo video](./video-generation.md) |
| Giải thích một thay đổi hoặc một chủ đề trong một trang | `/explain`, `oma explain` | git cho change mode; `gh` cho PR ref | HTML độc lập dưới `.agents/results/explain/` | [Code Explainer](./code-explainer.md) |
| Đồ thị tri thức tương tác của một codebase hoặc wiki | `/explain` (route `understand-anything`) | `.ua/knowledge-graph.json` có sẵn để truy vấn; Bun (và Node.js 22+) để build plugin | Đồ thị tri thức trong `.ua/`, hướng dẫn onboarding, diff overlay hoặc dashboard trên `127.0.0.1` | [Code Explainer](./code-explainer.md#interactive-knowledge-graphs-understand-anything-route) |
| Diagram kiến trúc tương tác | `/architecture` (route cấu trúc) | Node.js 18+ | Block Mermaid và một `.archify.html` từ upstream skill `archify` | [Diagram Engine](./diagram-engine.md) |
| Poster tech-stack kèm logo vendor | `/architecture` (stack route) | Python 3.9+, network để lấy logo | Mermaid block, kèm `.stack.html` từ upstream skill stack-diagram | [Diagram Engine](./diagram-engine.md#stack-posters-stack-diagram) |
| Nghiên cứu thị trường từ cộng đồng | Skill `oma-market`, `oma market` | Python 3.12+ | Một brief dưới `.agents/results/market/` | [Nghiên cứu thị trường](./market-research.md) |
| Tóm tắt hội thoại agent | `/recap`, `oma recap` | không có | Recap JSON từ CLI; recap Markdown theo ngày từ `/recap` | [bên dưới](#recap-agent-conversations) |
| Review hoặc sửa văn bản sản phẩm | `/unslop` | Skill `oma-unslop` | Phát hiện hoặc văn bản đã sửa | [Review văn bản](../core-concepts/workflows.md#unslop) |
| Dịch hoặc review prose đã localize | Skill `oma-translation` | không có | Text ngôn ngữ đích hoặc review có evidence | [bên dưới](#translate-or-review-localized-content) |
| Soạn hoặc audit prose học thuật | Skill `oma-academic-writing` | không có | Draft, revision hoặc compliance report kèm Claim-Evidence Map | [bên dưới](#draft-or-audit-academic-writing) |

Tên command `oma` trong trang này là public command đã đăng ký. `uvx`, `bunx` và `bun` là external conversion tool được skill sở hữu ghi nhận. Các [skill](../getting-started/glossary.md#skill) còn lại là natural-language hoặc slash-command entry point; không có command standalone `oma pdf`, `oma hwp`, `oma translation` hoặc `oma academic-writing`.

## Trích xuất nội dung PDF {#extract-pdf-content}

Dùng skill `oma-pdf` khi input là PDF và output cần cấu trúc dễ đọc cho người, LLM hoặc retrieval pipeline. Skill kiểm tra text layer trước khi chọn extraction standard hoặc tagged, còn bản scan thì chọn đường OCR.

Để kiểm tra nhanh text layer, in một khoảng page nhỏ mà không tạo output file:

```bash
uvx opendataloader-pdf "<input.pdf>" -f text --pages 1-3 --to-stdout -q
```

Để trích xuất Markdown:

```bash
OUT=".agents/results/pdf/<document>"
uvx opendataloader-pdf "<input.pdf>" --format markdown --output-dir "$OUT"
```

Với tài liệu lớn, chọn page range bằng `--pages`. Nếu text layer đọc được, giữ standard extraction. Nếu tagged structure có nhưng reading order kém, thử lại với `--use-struct-tree`; với table hỏng, thử kordoc (`--ocr-mode off`), `--table-method cluster` hoặc `--markdown-with-html` trước khi chuyển sang OCR.

Không có Java hoặc `uv`, PDF có chữ vẫn chuyển đổi được bằng kordoc. Nó có thể mất một số tiêu đề và làm lộn thứ tự chữ ở trang có nhiều cột và khung, vì vậy hãy dùng đường Java khi có thể. Giữ `--ocr-mode off`: sau khi đã tải model OCR, mặc định còn đọc cả hình và có thể mất 100 giây thay vì 1,5 giây.

```bash
bunx kordoc@latest "<input.pdf>" -o "<output.md>" --table-format gfm --ocr-mode off
```

Với PDF scan hoặc dựa trên image, hãy kiểm tra ngôn ngữ trước. kordoc đọc bản scan tiếng Hàn và tiếng Anh mà không cần server. Với chữ viết khác, nó in ra ký tự vô nghĩa mà vẫn kết thúc thành công. Văn bản tiếng Hàn mất nhiều khoảng trắng giữa các từ.

```bash
bunx kordoc@latest "<input.pdf>" -o "<output.md>" --table-format gfm --ocr-mode on
```

Với chữ viết khác, hoặc khi cần công thức và mô tả hình, khởi động server hybrid rồi chạy converter hybrid:

```bash
# Terminal 1: leave this local server running while the conversion runs.
uvx --from "opendataloader-pdf[hybrid]" opendataloader-pdf-hybrid \
  --port 5002 --force-ocr --ocr-lang "ja,en"
```

Trong terminal thứ hai, định nghĩa output directory và chạy converter:

```bash
OUT=".agents/results/pdf/<document>"
uvx opendataloader-pdf --hybrid docling-fast --hybrid-mode full \
  "<input.pdf>" --format markdown --output-dir "$OUT"
```

Artifact thành công là Markdown hoặc text file trong output directory đã chọn, kèm page count và quality note nếu có. PDF mã hóa cần bản đã unlock hoặc password. File lớn có thể cần page range và output directory riêng để các lần chạy lặp không ghi đè cùng basename. Không coi OCR guess là source fact; báo bảng không chắc chắn hoặc bị thiếu.

## Trích xuất tài liệu HWP và Office {#extract-hwp-family-documents}

Dùng `oma-hwp` cho file `.hwp`, `.hwpx`, `.hwpml`, `.docx`, `.xlsx` và `.pptx`. Skill chạy `kordoc` qua Bun và ghi mọi bảng thành bảng GFM. Skill chỉ đọc các file này, không tạo hay sửa chúng; PPTX cần làm thành slide thuộc về `oma-slide`.

```bash
OUT=".agents/results/hwp/<document>.md"
bunx kordoc@latest "<input.hwp>" -o "$OUT" --table-format gfm
```

Dùng output directory rõ ràng cho batch:

```bash
bunx kordoc@latest "./incoming/*.hwpx" -d ".agents/results/hwp" --table-format gfm
```

Output mặc định là Markdown. Để có AST có cấu trúc, dùng `bunx kordoc@latest "<input.hwp>" --format json`; để có chunk hướng retrieval, dùng `--format chunks`. Các option conversion `--dedupe-headers`, `--keep-empty-cols` và `--inline-images` điều khiển các trường hợp table và image phổ biến. Kiểm tra heading, table lồng hoặc merge, list, image, footnote và link trong result trước khi chuyển cho skill khác.

`bun` và `bunx` là prerequisite; lần chạy đầu cài khoảng 400 MB. Output rỗng có thể cho thấy nội dung là scanned image; hãy chạy lại với `--ocr-mode on`. OCR tiếng Hàn và tiếng Anh được tích hợp sẵn và tải một model khoảng 18 MB ở lần dùng đầu tiên. Với tài liệu HWP có mật khẩu, truyền mật khẩu qua `KORDOC_PASSWORD`; file Office bị khóa thì không mở được. Tài liệu bị giới hạn DRM có thể vẫn thiếu. Input PDF thuộc về `oma-pdf`.

## Tạo speech hoặc transcript audio {#generate-speech-or-transcribe-audio}

`oma voice` biến văn bản thành file WAV và file audio thành transcript, bằng ứng dụng Voicebox cục bộ hoặc backend VoiceStudio:

```bash
oma voice say "The build is ready for review." --profile narrator --output-file done.wav
oma voice transcribe ~/Downloads/standup.m4a --output-file standup.md
```

Trong agent, `/oma-voice` chọn giọng, hỏi những gì cần hỏi và chạy các lệnh này:

```text
/oma-voice "The build is ready for review."
/oma-voice --profile prof_warm_korean "다음 단계 진행 준비됐어요"
/oma-voice transcribe ~/Downloads/standup.m4a
```

Tạo speech cần voice profile; transcribe thì không. Voicebox tự chia văn bản dài, nên có thể gửi nguyên văn tối đa 50.000 ký tự. File audio được tạo mà không phát; chỉ thông báo mới được đọc thành tiếng. Transcription nhận audio tối đa 30 phút. Cả hai lệnh đều ghi manifest và, nếu không có `--output-file`, đặt kết quả trong `.agents/results/voice/`; các tùy chọn nằm ở [`oma voice`](../cli-interfaces/commands.md#voice). Chế độ notification thường nằm trong Voicebox Captures và không ghi file audio cục bộ.

Thông báo và giọng mới dùng endpoint MCP cục bộ của Voicebox, `http://127.0.0.1:17493/mcp`. Lần cấu hình đầu tiên đăng ký Voicebox với agent, và ứng dụng desktop Voicebox cung cấp voice profile. Skill phát hiện tên công cụ MCP thực tế bằng `tools/list`, rồi dùng `voicebox_speak` và `voicebox_list_profiles`. Nếu chưa có profile, hãy tạo trong Voicebox hoặc để agent thiết kế một cái (clone giọng cần sự cho phép của chủ giọng). Nếu server không sẵn sàng, hãy kiểm tra endpoint health cục bộ và khởi động lại Voicebox trước khi thử lại.

Để dùng [VoiceStudio](https://github.com/debpalash/VoiceStudio) thay thế, đặt `voice.backend` trong `.agents/oma-config.yaml` thành `voicestudio`, hoặc giữ `auto` để dùng VoiceStudio mỗi khi Voicebox không chạy. Skill tải upstream skill `voicestudio`, dùng profile ID của VoiceStudio và hỏi trước khi clone hoặc thiết kế giọng nói hay tải model. Narration của `oma video` cũng theo cùng thiết lập.

## Tìm và xác minh tài liệu học thuật {#search-and-validate-scholarly-material}

Dùng CLI `oma scholar` cho Knows sidecar và paper metadata. Search và resolve là discovery operation; `get` lấy record hoặc section đã chọn; `lint` là sharing gate.

```bash
oma scholar search "vision language action" --limit 10
oma scholar search --year-min 2024 "vision language action"
oma scholar resolve "Attention Is All You Need"
oma scholar get "10.48550/arXiv.1706.03762"
oma scholar get --section statements "knows:generated/reconvla/1.0.0"
oma scholar cite "10.1109/CVPR.2016.90" --style apa
oma scholar lint paper.knows.yaml
oma scholar lint --lenient paper.knows.yaml
oma scholar lint --fail-on-warning paper.knows.yaml
```

`search` hỏi Knows và OpenAlex cùng lúc, và hỏi Semantic Scholar khi OpenAlex không có kết quả. `--section` có thể yêu cầu `statements`, `evidence`, `relations`, `artifacts` hoặc `citation`. Dùng `--lenient` khi dangling cross-record reference được mong đợi trong local assembly; dùng `--fail-on-warning` cho strict CI gate. Search result hoặc sidecar đã fetch là evidence cho discovery, không phải claim rằng paper hỗ trợ mọi kết luận. Tạo hoặc sửa sidecar trong agent, sau đó chạy `oma scholar lint` trước khi chia sẻ. `cite` in tài liệu tham khảo BibTeX, APA hoặc IEEE (`--style`) cho một DOI hoặc `arXiv:<id>` từ bản ghi của cơ quan đăng ký DOI; trường không có trong bản ghi sẽ được bỏ qua.

Nếu remote service timeout, thử lại query rộng hơn hoặc cho phép fallback của CLI; `--always-fallback` truy vấn thêm Semantic Scholar ngay cả khi OpenAlex có kết quả. HTTP 429 từ Semantic Scholar có thể là anonymous-pool limit; thử lại sau, hoặc đặt `S2_API_KEY`. Không có key, OpenAlex cho khoảng 100 lượt tìm mỗi ngày, dùng chung cho mọi người cùng địa chỉ IP; `OPENALEX_API_KEY` miễn phí cho bạn 1.000 lượt riêng. Nếu sidecar có lỗi provenance enum, dùng `tool`, `person` hoặc `org`; nếu relation-density warning còn, chỉ thêm evidence relation được source hỗ trợ.

## Slide và presentation {#slides-and-presentations}

Dùng `oma-slide` khi deliverable là presentation có fixed stage. Authoring skill ghi HTML fragment ở 1920×1080; CLI validate geometry, bundle deck và export.

```bash
DECK_DIR=".agents/results/slides/<session-id>"
oma slide create --output-dir "$DECK_DIR"
# author slide-01.html and meta.json in "$DECK_DIR"
oma slide validate --workspace "$DECK_DIR" --output json
oma slide preview --workspace "$DECK_DIR"
oma slide bundle --workspace "$DECK_DIR"
```

Chỉ export sau khi validate:

```bash
oma slide export pdf --workspace "$DECK_DIR" --output-file "$DECK_DIR/out/deck.pdf"
oma slide export png --workspace "$DECK_DIR" --output-dir "$DECK_DIR/out/png" --resolution 1080p
oma slide export pptx --workspace "$DECK_DIR" --output-file "$DECK_DIR/out/deck.pptx"
```

Dùng `--slide <file>` cho single-slide check và `--report-file <path>` cùng JSON output khi process khác cần findings. `slide import pptx <file>` bắt đầu import workflow; `slide asset fetch-video <url>` tải video asset; `slide style list|preview|get <slug>` xem style. Validation và export cần Chrome/puppeteer; đặt `OMA_CHROME_PATH` khi executable không tự discover được. Nếu validation không hội tụ sau ba vòng auto-fix, dùng geometry finding đã báo để sửa fragment bị ảnh hưởng.

Trong PPTX, chữ nằm trong các hộp văn bản phía trên ảnh của từng slide nên bạn có thể chỉnh sửa. Một đoạn chữ ở lại trong ảnh khi hộp văn bản không thể trông giống slide: chữ bị xoay, bị cắt, bị che, có bóng, căn đều hai bên hoặc tô gradient, chữ viết từ phải sang trái, và chữ trong SVG, canvas hoặc `content` của CSS. Hình khối, biểu đồ và ký hiệu danh sách luôn là một phần của ảnh. Lệnh export cho biết bao nhiêu đoạn chữ chỉnh sửa được, bao nhiêu đoạn ở lại trong ảnh và chúng dùng font nào. Máy tính không có các font này sẽ hiển thị font khác, nên dòng chữ dài hơn hoặc xuống dòng ở chỗ khác. Hãy cài các font đó trên máy ấy, hoặc export với `--pictures-only` để giữ toàn bộ chữ trong ảnh.

### PowerPoint chỉnh sửa được (route native-pptx) {#editable-powerpoint-native-pptx-route}

Khi deliverable phải là file PowerPoint chỉnh sửa được, `oma-slide` chuyển sang route `native-pptx`. Cùng route này xử lý việc điền hoặc sửa một PPTX hiện có trong khi giữ nguyên thiết kế, biến PDF, DOCX, XLSX hoặc URL thành deck, dựng brand, style, layout hoặc deck template dùng lại, và output PPTX hoặc MP4 có narration. Deck web, animated và Canva vẫn ở route HTML phía trên.

Route chạy skill upstream [ppt-master](https://github.com/hugohe3/ppt-master) (MIT, của Hugo He) mà không sửa skill đó. `oma-slide` dùng bản đã cài cho runtime của bạn; nếu không có, nó tải [phiên bản mà OMA đã xem xét](../core-concepts/skills.md#skills-from-other-repositories) cho tác vụ.

ppt-master soạn các trang SVG và export shape DrawingML native, text box, chart và table, nên PPTX nằm trong thư mục `exports/` của project dưới `.agents/results/slides/<session-id>/`. Script Python của nó cần các package trong `requirements.txt` của skill; `oma-slide` hỏi trước khi cài chúng vào virtual environment `uv`. Nếu bạn từ chối, nó đề nghị route HTML. Ảnh AI trên route này được tạo bằng `oma-image`, còn các gate và màn hình xác nhận của ppt-master quyết định phần còn lại của luồng.

## Recap hội thoại agent {#recap-agent-conversations}

Dùng `/recap` (hoặc yêu cầu agent tạo recap) cho work summary dựa trên evidence; nó chạy `oma recap` để thu thập lịch sử. Calendar date và rolling window là hai input khác nhau:

```bash
# A calendar day
oma recap --date "$(date +%F)" --json

# A week or any range of days, both ends included
oma recap --since 2026-12-21 --until 2026-12-25 --json

# A rolling 24-hour window ending now
oma recap --json

# A rolling multi-day window, capped at 30 days
oma recap --window 7d --tool claude,codex --json
```

Các command này in ra lịch sử đã thu thập (mặc định là text trên terminal, JSON với `--json`, hoặc Mermaid gantt chart với `--mermaid`), còn `--graph` mở graph tương tác trong trình duyệt; bản thân CLI không ghi file nào. `/recap` lưu recap Markdown dưới `.agents/results/recap/`, thường là `{date}.md` cho daily recap hoặc `{start-date}~{end-date}.md` cho range. Recap nhóm theo nội dung công việc, đánh dấu riêng work được yêu cầu và đang tiến hành so với work đã hoàn tất, đồng thời ghi tool history bị thiếu. Dùng `--top` hoặc `--sort` khi report cần phạm vi hẹp hơn. Nếu CLI không khả dụng, skill có thể dùng Claude-history fallback đã ghi nhận, nhưng phải nêu rõ source coverage bị giảm.

Dùng `oma retro` cho engineering retrospective dựa trên git. Nó trả lời câu hỏi khác với conversation recap và có thể so sánh các window liền kề bằng `--compare`.

## Dịch hoặc review nội dung đã localize {#translate-or-review-localized-content}

Dùng `oma-translation` cho UI string, documentation, report, marketing copy hoặc academic prose. Gọi bằng natural language hoặc entry point skill `/oma-translation`; không có public `oma translation` command.

Đưa cho skill source, target locale, content type và cho biết đây là translation, review hay source-diff synchronization. Skill load language profile phù hợp từ resource khi có, giữ placeholder, link, Markdown structure và protected syntax, đồng thời tuân theo sibling translation và glossary của project. Với tài liệu dài hoặc review, skill cũng áp translation rubric. Nếu không có target profile, dùng shared rule và chỉ báo giới hạn đó một lần.

Với documentation, dịch stable English page sau khi anchor và command example đã ổn định. Giữ nguyên CLI name, flag, path, environment variable và code block; dịch phần giải thích xung quanh và kiểm tra structure của target page với English. Meaning nguồn mơ hồ cần được nêu rõ thay vì tự đoán.

## Soạn hoặc audit academic writing {#draft-or-audit-academic-writing}

Dùng `oma-academic-writing` cho essay, report, literature review, analysis, executive summary, conclusion và revision, viết bằng ngôn ngữ nộp bài. Chọn một mode và cung cấp rubric hoặc source constraint:

```text
Draft a literature review in draft mode from these sources. Include a Claim-Evidence Map.
Revise this section in revise mode against the quoted rubric below.
Review this draft in review mode and return the compliance report with recommended fixes.
```

`draft` trả prose, Writing Notes và Claim-Evidence Map. `revise` trả các block gốc và đã sửa cùng thay đổi cụ thể. `review` trả finding PASS/FAIL cho sentence structure, verb, hedging, specificity, anti-AI pattern, paragraph clarity, rhythm và claim-evidence alignment. Skill đọc toàn bộ draft hiện có cho revise/review, làm yếu hoặc xóa claim không được hỗ trợ và viết bằng ngôn ngữ mà bài sẽ được nộp.

Dùng `oma scholar` để discovery source và sidecar evidence trước khi soạn. Nếu thiếu citation hoặc rubric, đánh dấu claim là pending hoặc hỏi constraint còn thiếu; không lấp khoảng trống bằng source bịa. Trả prose kèm evidence map hoặc audit report để người đọc truy được các claim.

## Checklist khôi phục {#recovery-checklist}

| Triệu chứng | Hành động tiếp theo |
|---|---|
| Output rỗng hoặc sai cấu trúc | Kiểm tra input type, sau đó chọn tagged, table hoặc OCR mode cho PDF; với HWP và Office, kiểm tra Bun và chạy lại các page chỉ chứa image với `--ocr-mode on`. |
| Local skill không kết nối được | Kiểm tra local service hoặc CLI sở hữu (`Voicebox`, `Chrome`, `uvx`, `bunx`) trước khi đổi content request. |
| Research result ít thông tin | Mở rộng query, kiểm tra fallback/source status và giữ uncertainty trong report. |
| Slide export thất bại | Chạy `oma slide validate --workspace <dir> --output json`, sửa geometry hoặc font finding rồi export lại. |
| Recap nói quá mức về completion | Kiểm tra lại receipt và artifact; prompt hoặc tool invocation tự nó không phải bằng chứng hoàn tất. |
| Translation làm đổi code syntax | Khôi phục protected name và chạy lại structure check trước khi review prose. |
| Academic prose có claim không được hỗ trợ | Xóa hoặc hedge claim, thêm evidence qua scholar path và chạy lại Claim-Evidence Map. |

## Bước tiếp theo {#next-steps}

- [Tạo hình ảnh](./image-generation.md), [Tạo video](./video-generation.md), [Code Explainer](./code-explainer.md), [Diagram Engine](./diagram-engine.md) và [Nghiên cứu thị trường](./market-research.md) — hướng dẫn cho các capability trong bảng trên
- [CLI Commands](../cli-interfaces/commands.md) và [CLI Options](../cli-interfaces/options.md) — toàn bộ CLI path và option alias đã đăng ký
- [Tham chiếu cấu hình](./configuration-reference.md) — các config section `pdf`, `hwp`, `voice` và `scholar`
