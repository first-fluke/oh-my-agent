---
title: Benchmark
description: Câu trả lời đúng, thời gian và bộ nhớ của oma-code, Serena và Gortex trên 883 câu hỏi về mã nguồn, cùng thử nghiệm dựng MVP với 5 harness Claude Code.
---

# Benchmark

Năm harness Claude Code đã xây dựng cùng một MVP nền tảng học tập sáng tạo 3D dành cho trẻ em từ một raw prompt giống hệt nhau. Kết quả được chấm theo rubric 5 trục (functional, spec, visual, engineering, efficiency).

**Đây là một lần thử, không phải bảng xếp hạng.** Bảng chỉ có một lần build cho mỗi harness, và một lần build mới có thể làm thay đổi mọi điểm số. Chưa đo xem oh-my-agent có cho kết quả tốt hơn Claude Code thuần hay không.

> Điều kiện chạy: `claude-opus-4-6`, effort `max`, `--max-budget-usd 20`, `--no-session-persistence`, `--setting-sources project,local`. OAuth qua CLI `claude` đã đăng nhập của người dùng (không dùng `ANTHROPIC_API_KEY`).


---

## Các harness được so sánh

| Harness | Cơ chế |
|---|---|
| `vanilla` | Claude Code thuần, không plugin/skill (baseline) |
| `oma` | `oh-my-agent` được seed từ source (`.agents/` + `.claude/`) |
| `omc` | `oh-my-claudecode` qua `--plugin-dir` |
| `ecc` | `everything-claude-code` cài vào `~/.claude/` |
| `superpowers` | `superpowers` qua `--plugin-dir` |


---

## Điểm số

| Harness | **Tổng** | Func/35 | Spec/15 | Visual/20 | Eng/20 | Eff/10 |
|---|---|---|---|---|---|---|
| vanilla | 70.7 | 28.5 | 11.7 | 12 | 12.5 | 6 |
| oma | 80.6 | 32 | 13.3 | 15.3 | 15 | 5 |
| omc | 74.1 | 33.5 | 6.7 | 14.4 | 14.5 | 5 |
| ecc | 70.2 | 28.5 | 9.7 | 13 | 15 | 4 |
| superpowers | 72.9 | 30 | 9.3 | 11.6 | 14 | 8 |

### Hiệu quả vận hành

| Harness | Lượt | Thời lượng | Chi phí | File (src) |
|---|---|---|---|---|
| vanilla | 42 | 8m 56s | $2.37 | 16 |
| oma | 31 | 15m 56s | $4.04 | 21 |
| omc | 61 | 9m 02s | $1.92 | 14 |
| ecc | 79 | 10m 20s | $3.84 | 22 |
| superpowers | 39 | 8m 13s | $1.28 | 18 |


---

## So sánh landing page

| vanilla | oma | omc | ecc | superpowers |
|---|---|---|---|---|
| ![vanilla](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/vanilla/01-landing.png) | ![oma](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/oma/01-landing.png) | ![omc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/omc/01-landing.png) | ![ecc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/ecc/01-landing.png) | ![superpowers](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/superpowers/01-landing.png) |

So sánh đầy đủ theo từng màn hình (world builder, AI panel, gallery, trạng thái save→reload) có tại [báo cáo benchmark trên GitHub](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks).


---

## Cách tính các trục

| Trục | Trọng số | Tín hiệu chính | Công cụ |
|---|---|---|---|
| **Functional** | 35 | build exit, dev-server khởi động (HTTP 200 ≤45s), 5 kiểm tra hành trình người dùng, lint, ts-clean | `pm install/build/lint`, curl, chrome-devtools MCP, `tsc --noEmit` |
| **Spec** | 15 | 13 deliverable tường minh từ prompt, bonus real-API | LLM judge với bộ trích xuất JSON cân bằng dấu ngoặc |
| **Visual** | 20 | anti-pattern, UX thân thiện trẻ em, tính nhất quán design-system, accessibility | LLM judge trên screenshot |
| **Engineering** | 20 | độ phủ mã, TS strict, kích thước file tối đa + độ sâu thư mục, marker stub deferred, không hardcode key | phân tích tĩnh (jq + grep + find) |
| **Efficiency** | 10 | số lượt để hoàn thành, thời gian wall-clock, chi phí trên mỗi file | JSON kết quả `claude -p` |

Spec judge và visual judge chạy 3 lần cho mỗi harness qua `judge-multi.sh` và điểm từng mục được lấy trung bình qua các vòng. Phần triển khai nằm tại [`benchmarks/scoring/multiaxis/`](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks/scoring/multiaxis).


---

## Lưu ý

1. **Ghi đè prompt của superpowers** — cần thiết để harness hoạt động ở chế độ non-interactive (skill brainstorming `<HARD-GATE>` của nó chặn các lần chạy single-shot). Kết quả phản ánh "khả năng của superpowers khi gate đã được vượt qua", không phải so sánh thuần túy ngang hàng.
2. **Trung bình hóa đa judge cho spec + visual, single-run cho journey** — judge journey cần một dev server đang chạy, vì vậy phần này vẫn là single-run. Hãy coi chênh lệch journey dưới khoảng 2 điểm là nhiễu. Cỡ mẫu là 1 lần build cho mỗi harness, và với oma đó là lần cuối trong 4 lần: các lần này đạt 88.0, 75.5, 77.1 và 80.0 điểm, tốn $6.57, $8.19, $6.24 và $4.04. Skill của oma đã được sửa giữa các lần build, và một dải màu gradient trong tiêu đề hero đã được gỡ bằng tay trước lần chấm cuối (80.6).
3. **Chuẩn hóa chi phí** — trục efficiency dùng chi phí trên mỗi file; chi phí tuyệt đối ($1.28–$4.04 trong bảng) không được phản ánh vào điểm.
4. **Điểm lint của oma được cho mà không kiểm tra** — bản build của oma có script `next lint` nhưng không có cấu hình, nên lint chưa từng chạy, và phần chấm điểm cho đủ 5 điểm trong trường hợp đó. vanilla, ecc và superpowers nhận 0 vì lint của chúng đã chạy và thất bại.


---

## Tái hiện

```bash
# Run all harnesses (sequential, ~45 min, ~$15-20 in API spend)
./benchmarks/run.sh

# Multiaxis scoring per harness (5-axis, 100pt) — single judge round
for h in vanilla oma omc ecc superpowers; do
  ./benchmarks/scoring/multiaxis/score.sh \
    /tmp/oma-benchmark-<timestamp>/projects/$h \
    $h \
    /tmp/oma-benchmark-<timestamp>/results/$h.json \
    /tmp/oma-benchmark-<timestamp>/multiaxis/$h
done

# Generate the report
./benchmarks/scoring/multiaxis/build-report.sh \
  /tmp/oma-benchmark-<timestamp> \
  $(pwd)
```

Phần tường thuật đầy đủ theo từng harness, điểm thô và screenshot được duy trì tại [`benchmarks/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/benchmarks/README.md) — file đó được tạo bởi `build-report.sh` từ `multiaxis/*.json` của mỗi lần chạy, vì vậy nó luôn đồng bộ với artifact chấm điểm mới nhất.

---

## Phân tích mã nguồn (`oma-code`) {#code-intelligence-oma-code}

Đây là một bài kiểm tra riêng. Ngày 27 tháng 12 năm 2026, ba công cụ đã trả lời cùng 883 câu hỏi về chín kho mã nguồn công khai viết bằng TypeScript hoặc JavaScript, Python và Dart: `oma-code 0.3.1`, Serena 2.1.0 và Gortex 0.64.14. Không công cụ nào từng thấy trước bất kỳ câu hỏi nào trong số này. Mỗi công cụ chỉ được hỏi một lần và câu trả lời đầu tiên được tính. Với Python, Serena được hỏi trong hai cách thiết lập, mỗi cách một lần, và kết quả tốt hơn được tính.

### Câu trả lời đúng

| | Đã hỏi | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|---:|
| TypeScript, JavaScript | 291 | 288 | 277 | 214 |
| Python | 297 | 296 | 297 | 240 |
| Dart | 295 | 290 | 295 | 223 trên 265 |
| **Tất cả** | **883** | **874** | **869** | **677 trên 853** |
| Đúng, không tính 30 câu hỏi Gortex không hỗ trợ | | 98.9% | 98.4% | 79.4% |
| Đúng, khi mỗi loại được tính theo tần suất agent thường hỏi | | 99.2% | **99.97%** | 91.6% |
| Sai, hoặc thiếu mà không báo | | 9 | **7** | 98 |

`oma-code` dẫn đầu ở TypeScript và JavaScript, trong mục tìm nơi sử dụng và định nghĩa, nơi nó đúng toàn bộ. Serena đúng toàn bộ ở Python và Dart, và dẫn đầu khi mỗi loại câu hỏi được tính theo tần suất agent hỏi. Tính trên mọi loại, hai công cụ sát nhau đến mức chênh lệch có thể chỉ là ngẫu nhiên. Trong 100 lượt gọi của agent, 89 lượt tìm văn bản và ở đó cả hai đều đúng toàn bộ. 4 lượt tìm tệp theo tên và 4 lượt tìm lỗi, và ở đó chỉ Serena đúng toàn bộ. Chín câu trả lời sai của `oma-code` gồm tám danh sách tệp có dư vài tệp và một lỗi mà trình biên dịch của dự án không báo. `0.3.2` đã sửa các danh sách này. `0.3.3` đã sửa lỗi đó, vốn bắt nguồn từ một cấu hình ở thư mục khác.

### Thời gian và bộ nhớ

Trung vị cho một câu hỏi khi mọi thứ đã ấm, và trong ngoặc là mức mà 95 trên 100 câu hỏi nằm dưới.

| | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|
| Tìm văn bản | 15 ms (60 ms) | 144 ms (394 ms) | 23 ms (287 ms) |
| Tìm tệp theo tên | 13 ms (27 ms) | 115 ms (202 ms) | 4 ms (12 ms) |
| Nơi sử dụng biểu tượng | 38 ms (406 ms) | 234 ms (1.6 s) | 6 ms (320 ms) |
| Định nghĩa | 21 ms (297 ms) | 140 ms (274 ms) | 16 ms (123 ms) |
| Lỗi của một tệp | 178 ms (2.2 s) | 1.7 s (5.1 s) | 377 ms (15 s) |

`oma-code` mở tiến trình mới cho mỗi câu hỏi, không có chỉ mục và không giữ bộ nhớ giữa các lần gọi. Hai công cụ còn lại là máy chủ có chỉ mục. Trên ba kho mã nguồn khác khi chưa chuẩn bị gì, Serena trả lời lần đầu sau 5 đến 22 s, Gortex sau 16 đến 47 s, còn `oma-code 0.3.0` sau 0.1 s. Đến cuối bài kiểm tra, các máy chủ giữ từ 0.2 đến 2.8 GB bộ nhớ.

### Khi giao cho agent sử dụng

Những câu hỏi trên chỉ cho thấy câu trả lời có đúng hay không, chứ không cho thấy agent có làm việc tốt hơn nhờ nó hay không. Một thử nghiệm nhỏ vào ngày 27 tháng 12 năm 2026 đã xem xét điều đó: Claude Code cùng Sonnet 5.6 thực hiện ba tác vụ trên ba dự án công khai, mỗi tác vụ chạy hai lần chỉ với tìm văn bản, với `oma-code 0.3.1`, với Serena 2.1.0 và với Gortex 0.64.14. Cả 24 lượt chạy đều giải quyết được tác vụ của mình, nên thử nghiệm này không cho biết công cụ nào giúp giải được nhiều hơn. Cũng không công cụ nào giảm được chi phí trả cho mô hình. Mức phí này đến từ lượng văn bản mà mô hình đọc và viết trong một tác vụ, không phải từ tốc độ trả lời của công cụ. So với chỉ tìm văn bản, mức phí này bằng 1.12 lần với `oma-code`, 1.10 lần với Serena và 1.63 lần với Gortex. Với `oma-code` và Serena, mức chênh lệch này có thể là ngẫu nhiên. Trên máy Windows dùng để thử nghiệm, Gortex hầu như không bao giờ báo lỗi sau khi có thay đổi, nên con số của nó có thể khác ở môi trường khác.

### Những điểm chưa công bằng hoặc chưa chắc chắn

- Chính chúng tôi viết câu hỏi và chấm câu trả lời. Bộ câu hỏi chưa được công bố vì các phiên bản sau sẽ được hỏi lại, nên chưa ai khác có thể lặp lại bài kiểm tra này.
- Serena và Gortex chạy ở cách thiết lập tốt nhất trong số các cách có tài liệu, với chỉ mục đã sẵn sàng và giới hạn thời gian dài hơn mức người dùng thường có. Với Python, Serena được hỏi ở hai cách thiết lập: dùng Pyright đúng 297 câu, dùng `ty` đúng 287 câu. Các loại câu hỏi lấy từ các agent dùng Serena làm công cụ.
- Đáp án cho nơi sử dụng, định nghĩa và lỗi đến từ chính các engine mà các công cụ dùng. Pyright, `tsserver` và máy chủ phân tích Dart do Serena chạy tạo ra danh sách đầu tiên. TypeScript 7 và `ty` tích hợp trong `oma-code` kiểm tra lại cho TypeScript và Python. Ở chỗ khác nhau, chúng tôi đọc trực tiếp mã nguồn.
- `oma-code` đã được sửa sau một bài kiểm tra trước đó cùng loại. Chỉ ba ngôn ngữ nó hỗ trợ được đưa vào câu hỏi. Hai công cụ kia hỗ trợ nhiều ngôn ngữ hơn, đồng thời còn sửa mã, đổi tên và lần theo lời gọi.
- Ba công cụ không chạy luân phiên và máy tính khi đó còn chạy việc khác. Chênh lệch thời gian nhỏ không mang ý nghĩa.

Mọi loại câu hỏi, bài kiểm tra trước và điều kiện chạy: [`crates/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/crates/README.md#benchmark). Những gì `oma-code` trả lời được và cách thiết lập: [Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md#oma-code).
