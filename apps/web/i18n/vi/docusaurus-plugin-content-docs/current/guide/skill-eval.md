---
title: "Đánh giá Utility của Skill"
sidebar_label: Đánh giá Skill
description: Cách viết eval task fixture cho oma skill eval, quy ước thư mục .agents/eval/, các checker type, chế độ chạy mock/live và cách sửa các lỗi thường gặp.
---

# Đánh giá Utility của Skill {#skill-utility-eval}

`oma skill eval` đo mức thay đổi kết quả task khi agent nạp skill; `oma skill audit` kiểm tra mức độ chồng lấn giữa mô tả của hai skill.

Thiết kế dựa trên một phát hiện của SkillLens (arXiv:2605.23899): utility của skill không phụ thuộc vào việc description có khác biệt hay không. Skill có description riêng vẫn có thể vô dụng, còn skill có description chồng lấn vẫn có thể hữu ích.

---

## Cách hoạt động {#how-it-works}

Với mỗi task fixture, command chạy hai arm:

1. **Baseline arm** — task prompt được dispatch đến agent nhưng skill bị giữ lại.
2. **Treatment arm** — `SKILL.md` được thêm vào đầu prompt, sau đó cùng task được dispatch. Các file của skill nằm trong một thư mục mà prompt nêu tên.

Cả hai arm đều có thể mở file trong thư mục riêng của mình. [`--against`](#compare-two-texts) thêm một arm thứ ba dùng bản văn khác của skill.

Mỗi arm được checker của task chấm điểm (0 = fail, 1 = pass). Metric chính là:

```text
utilityLift = weighted_mean(treatment scores) − weighted_mean(baseline scores)
```

Skill pass khi `utilityLift ≥ 5%`, mỗi arm đã chạy ít nhất hai lần (`--trials`) và khoảng 95% của lift nằm trên 0. Thiếu một trong các điều kiện này thì cảnh báo; không có lift thì fail. Cần ít nhất 5 task có thể chấm để đưa ra verdict.

---

## Bắt đầu nhanh {#a-minimal-working-fixture-set}

Cần năm fixture để có verdict (`MIN_TASKS = 5`). Đây là bộ tối thiểu cho skill `oma-scholar` giả định. Bốn fixture dùng judge mặc định; `structured-output` dùng checker `assert` deterministic.

```yaml
# .agents/eval/oma-scholar/claims-only.yaml
id: claims-only
skill: oma-scholar
domain: research
prompt: "Fetch claims-only for knows:generated/reconvla/1.0.0"
rubric: "Does the answer fetch ONLY the claims via the section=statements partial fetch?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/entity-lookup.yaml
id: entity-lookup
skill: oma-scholar
domain: research
prompt: "Look up the entity knows:concept/attention-mechanism"
rubric: "Does the answer return the entity name, description, and at least one related concept?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/partial-fetch.yaml
id: partial-fetch
skill: oma-scholar
domain: research
prompt: "Fetch only the methods section of knows:generated/reconvla/1.0.0"
rubric: "Does the answer request only the methods section instead of the full paper?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/structured-output.yaml
id: structured-output
skill: oma-scholar
domain: research
prompt: "List the claims of knows:generated/reconvla/1.0.0 as JSON objects with id and statement fields"
checker:
  type: assert
  expect_contains:
    - "statement"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/edge-empty-response.yaml
id: edge-empty-response
skill: oma-scholar
domain: research
prompt: "Fetch the claims of knows:generated/does-not-exist/0.0.0"
rubric: "Does the answer report that no record exists instead of inventing claims?"
weight: 1
```

Sau đó chạy:

```bash
# Seed rollouts (local only — re-run after any SKILL.md edit)
oma skill eval --skill oma-scholar --live --record --yes

# Offline replay
oma skill eval --skill oma-scholar --json
```

Live run in một preview trước khi dispatch. Với năm fixture này, preview hiển thị hai arm cho mỗi task cộng hai judge call cho mỗi judge task (vendor tùy thuộc vào cấu hình của bạn):

```text
Skill eval live run preview:
  skill: oma-scholar
  tasks: 5  trials: 1  spawns: 10 arm + 8 judge = 18 dispatches
  vendor/model: claude / claude-sonnet-5-6
  read-only: enforced (all spawns use readOnly: true)
  record: rollouts will be written to <project>/.agents/eval/oma-scholar/_rollouts/
```

Mỗi task chỉ chạy một lần thì tối đa là `[WARN]`. Thêm `--trials 3` để verdict có thể pass.

Tiếp theo, đọc kết quả như mô tả trong [Đọc report](#reading-the-report). Các phần sau phần này là tài liệu tham khảo.

---

## Quy ước `.agents/eval/<skill>/` {#the-agents-eval-skill-convention}

Đặt task fixture dưới `.agents/eval/<skill>/`. Path này nằm trong `.agents/` nhưng bên ngoài chính skill directory, nên tồn tại qua `oma update` mà không ghi đè eval do người dùng viết.

```text
.agents/eval/
└── oma-scholar/
    ├── claims-only.yaml        ← task fixture
    ├── entity-lookup.yaml
    ├── partial-fetch.yaml
    ├── structured-output.yaml
    ├── edge-empty-response.yaml
    └── _rollouts/
        └── a3f1b2c4d5e6f7a8.json   ← recorded arm outputs + judge verdicts
```

File bắt đầu bằng `_` bị bỏ qua khi load task fixture. Thư mục `_rollouts/` chứa output đã ghi từ các lần chạy `--live --record` trước.

---

## Schema của task fixture {#task-fixture-schema}

Mỗi fixture là YAML file với các trường sau:

```yaml
id: claims-only
skill: oma-scholar
domain: research
prompt: "Fetch claims-only for knows:generated/reconvla/1.0.0"
checker:
  type: judge
  rubric: "Does the answer fetch ONLY the claims via the section=statements partial fetch?"
weight: 1
```

| Trường | Bắt buộc | Mô tả |
|:------|:---------|:-----------|
| `id` | Có | ID duy nhất của task (dùng trong tên rollout file và report) |
| `skill` | Có | Skill được đánh giá (khớp tên parent directory) |
| `domain` | Có | Domain label dùng để nhóm và chọn các neighbor task cho negative-transfer |
| `prompt` | Có | Task prompt được dispatch cho cả hai arm |
| `project` | Không | Thư mục chứa một project nhỏ mà cả hai arm thay đổi (xem [command](#command)) |
| `replace_in_skill` | Không | Các từ trong skill, mỗi từ kèm một từ bịa ra thay chỗ nó trong lúc chạy. Dùng cho những tên mà model thuộc lòng từ một repository công khai: chỉ agent đã đọc skill mới nêu được tên bịa. |
| `checker` | Không | Cách chấm agent output. Mặc định là `{ type: judge }` nếu bỏ qua. |
| `weight` | Có | Trọng số tương đối cho weighted mean (dùng `1` nếu task không quan trọng hơn) |

### Các checker type {#checker-types}

#### judge (mặc định) {#judge-default}

Một LLM [judge](../getting-started/glossary.md#judge) đánh giá agent output theo rubric và trả về PASS hoặc FAIL. Đây là mặc định khi bỏ qua `checker` hoặc không có `checker.type`.

```yaml
checker:
  type: judge
  rubric: "Does the answer correctly cite the source and avoid hallucination?"
```

Trường `rubric` là tùy chọn; nếu bỏ qua, rubric mặc định là: "Does the answer correctly and completely satisfy the task prompt?"

Cũng có thể viết rubric ở top level cho ngắn:

```yaml
id: minimal-fixture
skill: oma-scholar
domain: research
prompt: "What are the main claims in paper X?"
rubric: "Does the answer enumerate the main claims without adding fabricated ones?"
weight: 1
```

**Quan trọng:** Trong `--mock` mode, judge task cần verdict đã ghi trước trong `_rollouts/`. Nếu task không có verdict đã ghi, task bị loại khỏi report kèm cảnh báo. Chạy `--live --record` để tạo rollout trước.

Quy tắc này cũng áp dụng cho mọi checker type khi thiếu hoàn toàn một arm: task bị loại thay vì chấm 0. Dữ liệu thiếu không đồng nghĩa với câu trả lời thất bại. Nếu chấm nó là 0, cả hai arm đều thành 0 và zero lift sẽ hiện là `decision: "fail"`. Nếu loại task làm số task đã chấm thấp hơn `MIN_TASKS`, report hiển thị `coverage: "insufficient"`.

#### assert (opt-in) {#assert-opt-in}

Substring check xác định. Dùng cho contract, format hoặc tool-call cần output chính xác.

```yaml
checker:
  type: assert
  expect_contains:
    - "section=statements"
    - "partial_fetch=true"
```

Pass khi mọi string trong `expect_contains` đều có trong agent output.

#### regex (opt-in) {#regex-opt-in}

Regex match opt-in.

```yaml
checker:
  type: regex
  pattern: "section=\\w+"
```

Pattern dài hơn 200 ký tự được chấm 0 (biện pháp ngăn ReDoS). Output bị cắt còn 10.000 ký tự trước khi match.

#### command (task có project) {#command}

Chấm công việc thay vì câu trả lời. Agent thay đổi bản sao của một project nhỏ, sau đó một lệnh kiểm tra kết quả. Exit code 0 là đạt.

```yaml
# .agents/eval/oma-scholar/export-claims.yaml
id: export-claims
skill: oma-scholar
domain: research
project: projects/export-claims
prompt: "The export drops claims without evidence. Fix it."
checker:
  type: command
  run: node --test hidden/
weight: 1
```

```text
.agents/eval/oma-scholar/projects/export-claims/
├── repo/       ← copied for every run and committed once
├── hidden/     ← added to the copy for the check, after the agent has finished
└── setup.sh    ← optional, runs in the copy before the agent starts
```

Agent được sửa file và chạy lệnh trong bản sao của mình. Claude chạy lệnh trong [sandbox](https://code.claude.com/docs/en/sandboxing) của nó (macOS, Linux và WSL2), Codex chạy ở `workspace-write`. Các CLI khác không chạy được những task này. Sau đó, bước kiểm tra chạy trên máy của bạn mà không có sandbox, nên nó thực thi code do agent viết. Câu trả lời của agent nằm trong `hidden/answer.md`.

Checker `judge` cũng dùng được với project. Khi đó judge thấy cả các thay đổi.

---

## Các chế độ thực thi {#execution-modes}

### `--mock` (mặc định) {#mock-default}

Replay rollout đã ghi từ `_rollouts/`. Chế độ này hoàn toàn xác định, chạy offline và không gọi LLM.

- Với checker `assert`/`regex`: score được tính từ output string đã ghi.
- Với checker `judge`: replay trường `score` được ghi bởi `--live --record`.

Nếu judge task không có score đã ghi trong `_rollouts/`, task bị loại khỏi report (kèm cảnh báo). Điều này giữ mock mode hoàn toàn offline.

Recording cũng được kiểm tra độ cũ trước khi dùng. File của skill, prompt, task/checker contract, judge rubric hiệu lực và evaluator protocol revision bị thay đổi sẽ làm các entry bị ảnh hưởng mất hiệu lực. Provenance bị thiếu cũng bị loại kèm cảnh báo nêu file và số lượng. Khi còn ít hơn `MIN_TASKS` task có thể chấm, run báo `coverage: "insufficient"` thay vì verdict.

An toàn cho CI.

```bash
oma skill eval --skill oma-scholar
```

### `--live` {#live}

Dispatch mỗi arm ở chế độ read-only tới CLI của agent role `eval` (xem [Chọn model cho evaluation](#choose-the-evaluation-model)). Trong một [project](#command), arm cũng được phép thay đổi file. Mỗi task arm chạy trong workspace tạm riêng của nó, nên file do một arm tạo ra không ảnh hưởng arm khác. Process failure, API error envelope và judge failure loại trial đó của task khỏi việc chấm và ghi, cho mọi arm; partial output là dữ liệu diagnostic.

Trước khi dispatch, command in cost preview gồm số task, số arm dispatch, số judge dispatch, cùng vendor và model đã resolve. Xác nhận bằng `y` hoặc bỏ qua bằng `--yes`.

Các control khác hữu ích trong CI và điều tra coverage:

| Option | Tác dụng |
| --- | --- |
| `--against <path>` | Chạy thêm một bản văn khác của skill và so sánh với bản đã cài (xem [So sánh hai bản văn](#compare-two-texts)). |
| `--task-dir <path>` | Đánh giá fixture từ directory khác `.agents/eval/<skill>`. |
| `--max-tasks <n>` | Giới hạn số fixture cho live run có phạm vi. |
| `--trials <n>` | Lặp lại mỗi arm `n` lần (1-10). Arm được khởi động trước luân phiên giữa các trial, score theo task được lấy trung bình, và report có thêm within-task variance. Neighbor task từ `--neg-transfer` chỉ chạy một lần. `pass` cần ít nhất 2. |
| `--neg-transfer` | Đo candidate skill trên các task cùng domain thuộc skill khác; mặc định tắt. |
| `--routing` | Đo activation: với mỗi task, hỏi skill đã cài nào sẽ được load dựa trên `description` của mọi skill. Live đo trực tiếp (thêm một dispatch cho mỗi task); mock replay một routing recording được tạo dưới cùng catalog. |
| `--require-coverage` | Thoát non-zero khi còn dưới năm paired task có thể chấm, hoặc một negative-transfer check được yêu cầu chưa hoàn tất. |

```bash
# Preview and confirm
oma skill eval --skill oma-scholar --live

# Skip confirmation
oma skill eval --skill oma-scholar --live --yes
```

#### Chọn model cho evaluation {#choose-the-evaluation-model}

Task arm, judge và routing probe resolve agent role `eval`. Pin nó trong `.agents/oma-config.yaml`:

```yaml
agents:
  eval:
    model: anthropic/claude-sonnet-5-6   # task arms, judges, routing probes
```

Khi không có `agents.eval`, role `eval` theo `model_preset` đang hoạt động, hoặc `agents.default.cli` khi dùng `model_preset: auto`. Chỉ protected profile của Claude cung cấp `isolation: enforced` (xem [Skill isolation](#skill-isolation-keeping-the-baseline-honest)).

#### So sánh hai bản văn {#compare-two-texts}

`--against <path>` chạy mỗi task lần thứ ba với một bản văn khác của skill: một file thay cho `SKILL.md`, hoặc một thư mục có `SKILL.md` và các file riêng. Tùy chọn này cần `--live` và `--skill`. Report khi đó cho thấy mỗi bản văn đạt được gì và tốn bao nhiêu:

```text
  text     passed  tokens  cost/run  time/run
  none      10/21       0   $0.0551      31 s
  draft     15/21     512   $0.0557      30 s
  current   16/21   2,104   $0.0609      34 s
  draft - current: -4.8%  95% CI: [-16.4%, 6.9%]  text 75.7% shorter  (drafts/oma-scholar/SKILL.md)
```

Task thuộc nhiều domain có một cột cho mỗi domain. Report không chọn bản văn nào: khoảng chứa số 0 nghĩa là các task này không cho thấy khác biệt. `No room left` nghĩa là mọi task đều đạt khi có skill. Một bản văn tốt hơn không thể thể hiện ở đó, vì vậy hãy thêm task khó hơn.

#### Đo một workflow {#measure-a-workflow}

`--skill` cũng nhận tên của một workflow, ví dụ `review`. Các task của nó nằm trong `.agents/eval/<workflow>/`. Treatment arm nhận bản văn của workflow và một bản sao của mọi skill, workflow và vai trò đã cài đặt. Baseline arm là một agent duy nhất không có chúng.

Trong một [project](#command), workflow còn có thể khởi chạy các vai trò trong `.agents/agents/`, tất cả đều dùng model mà bạn đo. Việc này cần một model Claude và `oma` trong `PATH`.

Ở đây `--against` nhận một file, không nhận thư mục. `--routing` không áp dụng, vì workflow được khởi chạy bằng tên.

#### Đo negative transfer {#negative-transfer-measurement}

Với `--neg-transfer`, mỗi neighbor task được chọn chạy hai lần: một baseline mới không có candidate, sau đó một treatment với đúng candidate body được inject. Neighbor là các task của skill khác trong cùng `domain`, trừ những task cần `project` hoặc `replace_in_skill`. Khi không có skill nào khác dùng chung domain, một mẫu cross-domain có giới hạn (tối đa sáu task, trải đều trên các skill khác) được dùng thay thế và `negativeTransferCoverage.scope` báo `cross-domain`; sự can thiệp của một body được inject không bị giới hạn trong domain của chính nó, và một domain duy nhất không được khiến check này trở nên bất khả thi. Cả hai arm dùng cùng evaluator và các workspace riêng biệt. Delta là treatment score trừ baseline score; giá trị âm nghĩa là candidate đã gây hại cho neighbor task đó. Live preview bao gồm các arm và judge dispatch bổ sung này. `--max-tasks` cũng giới hạn mẫu neighbor, kèm cảnh báo khi có task bị bỏ qua.

Dùng `--live --neg-transfer --record` để lưu các so sánh riêng cho candidate dưới `.agents/eval/<candidate>/_negative-transfer/<neighbor>/<body-hash>/_rollouts/`. Mock replay yêu cầu candidate identity, body hash và full task/checker hash khớp, cùng một comparison ID chung cho cả hai arm. Các recording đánh giá thông thường của một neighbor không thể thay thế cho phép đo này.

Mỗi entry `negativeTransfer` mang `trials` (số so sánh ghép cặp đằng sau `delta`). `oma skill eval --neg-transfer` báo so sánh đơn lẻ. Report gồm `negativeTransferCoverage` với `status`, `expected` và `scored`. Status là `not-requested` khi không có flag, `measured` khi mọi neighbor được chọn đều có kết quả ghép cặp hợp lệ và mẫu không rỗng, và `insufficient` khi không có neighbor nào hoặc thiếu bất kỳ so sánh nào. Vì vậy, một mảng `negativeTransfer` rỗng không xác lập rằng không có regression. JSON `ok` là false khi negative-transfer coverage được yêu cầu không đủ.

#### Skill isolation (giữ baseline trung thực) {#skill-isolation-keeping-the-baseline-honest}

`utilityLift` chỉ có ý nghĩa nếu **baseline arm chạy không có target skill**. Vấn đề là agent được dispatch tự động load mọi skill đã cài trong runtime, nên baseline ngây thơ vẫn lấy skill mà nó đáng ra phải không có — làm nhiễm so sánh (baseline ≈ treatment, lift ≈ 0).

Để ngăn điều này, `--live` chạy **cả hai arm trong các workspace tạm riêng biệt**. Protected profile của Claude tắt việc tự động tìm skill/instruction, và các tool đọc file của nó không mở gì ngoài thư mục của lần chạy. Treatment nhận target **chỉ** qua `SKILL.md` được inject và các file được sao chép bên cạnh. Exploratory profile dùng một skills directory đã lọc bỏ target, nhưng riêng điều đó không chứng minh được isolation.

Working directory sạch che việc tìm skill cục bộ của project, nhưng runtime isolation còn phụ thuộc vào vendor profile. Report cho biết mức đã xác minh qua `isolation`:

| Status | Ý nghĩa |
|---|---|
| `enforced` | Protected Claude với target ID hợp lệ và không có bản copy ở HOME. |
| `best-effort` | Một runtime không có protected text profile, target ID không hợp lệ, hoặc có bản copy HOME của Claude; isolation không được xác minh. |
| `unavailable` | **hermes**, đọc skill của nó trong HOME (`~/.hermes/skills/oma`); cwd sạch không thể che chúng. In cảnh báo và đánh dấu kết quả độ tin cậy thấp. |
| n/a | Mock mode — không dispatch live. |

Các runtime profile khác vẫn dùng được cho exploratory evaluation. Eval vendor theo agent role `eval`. Codex chạy dưới dạng `codex exec` trong sandbox chỉ đọc với login, model và provider của bạn. Nó vẫn nạp instruction và skill từ HOME, nên trạng thái là `best-effort`.

Judge chạy trong các thư mục tạm mới với AgentMemory bị tắt. Chúng dùng cùng transport với các evaluation arm. Cấu hình judge vendor được cố định trong suốt run.

### `--live --record` {#live-record}

Chạy live arm và ghi output đã capture (kể cả judge verdict cho judge-checker task) vào `_rollouts/<hash>.json`. Tên file là SHA-256 hash xác định của tập task ID, không dựa trên ngày hoặc giá trị ngẫu nhiên.

Dùng cách này để seed `--mock` run trên máy của bạn để các lần chạy lặp lại vẫn offline.

Mỗi entry có provenance để replay sau này biết nó còn áp dụng không:

| Trường | Ghi trên | So sánh với |
|---|---|---|
| `skillBodyHash` | `treatment`, `draft` | `SKILL.md` và các file bên cạnh |
| `promptHash` | cả hai arm | `prompt` hiện tại của fixture |
| `taskHash` | cả hai arm | toàn bộ task, checker hiệu lực/default judge rubric, và `SKILL_EVAL_PROTOCOL_REVISION` |
| `runner` | cả hai arm | CLI và model của role `eval`; nếu khác thì có thông báo, nhưng entry vẫn hợp lệ |
| `trial` | cả hai arm (`--trials` > 1) | ghép baseline và treatment của một lần lặp; không có khi chỉ một trial |
| `judgeResponse` | judge task | văn bản verdict đã unwrap của judge (có giới hạn), được giữ để `score` đã lưu có thể được audit |

Arm output được ghi dưới dạng văn bản câu trả lời. Khi một vendor CLI trả về JSON result envelope, field `result` được lưu và chấm; phần envelope bookkeeping không bao giờ bị checker `assert`/`regex` khớp hay bị judge parser đọc.

Baseline arm giữ skill lại, nên chỉ sửa `SKILL.md` không làm recording của nó mất hiệu lực. Thay đổi task hoặc evaluator contract làm cả hai arm mất hiệu lực. Live recording chạy lại cả hai arm.

Recording có từ trước khi có full task/evaluator provenance phải được tạo lại bằng `--live --record` (và `--neg-transfer` cho so sánh neighbor); thêm hash mới vào score cũ không thể xác minh chúng. Hãy duy trì `SKILL_EVAL_PROTOCOL_REVISION` bằng cách tăng nó khi hành vi của scorer, judge prompt/verdict parsing hoặc hành vi evaluator ngầm khác thay đổi.

:::caution `_rollouts/` chỉ local — không commit
Recording chỉ replay được với đúng các file của skill đã tạo ra nó. Sửa skill sẽ loại treatment recording trong lần `--mock` tiếp theo, nên recording đã commit sẽ cũ sau thay đổi `SKILL.md` và phát cảnh báo cho mọi người pull về. Directory này được gitignore; chỉ record local.
:::

```bash
oma skill eval --skill oma-scholar --live --record --yes
```

Sau live run thành công, report gồm baseline và treatment count, `utilityLift`, `coverage: "ok"`, isolation status và decision pass/warn/fail. Mock run về sau chỉ dùng recording có task prompt và các file của treatment skill còn khớp.

---

### Concurrency và dispatch timeout {#concurrency-and-dispatch-timeouts}

Live arm, neighbor arm, judge call và routing probe dùng chung một pool gồm `OMA_SKILL_EVAL_CONCURRENCY` subprocess (mặc định 4, tối đa 16). Hai arm của một trial khởi động liền nhau trong các directory riêng biệt, với arm được khởi động trước luân phiên giữa các trial, và kết quả giữ nguyên thứ tự task, nên recording và score giống hệt một lần chạy tuần tự. Đặt biến này bằng 1 để chạy tuần tự.

Mỗi live arm và judge call bị kill sau `OMA_SKILL_EVAL_TIMEOUT_MS` (mặc định 180000). Một dispatch bị timeout được retry một lần trước khi trial bị loại khỏi report, vì một phản hồi chậm là lỗi transport chứ không phải một câu trả lời; lần timeout thứ hai sẽ loại trial đó. Hãy nâng giới hạn cho những fixture thực sự cần câu trả lời dài. Một lần chạy trong project có 900000, với workflow là 3600000, và không được thử lại, vì lần đầu đã thay đổi project.

## Routing: skill có được chọn không? {#routing-does-the-skill-get-selected}

Utility lift đo những gì body làm được khi đã được load. Vendor quyết định có load một skill hay không dựa trên `description` trong frontmatter của nó, nên một body tốt hơn nhưng không bao giờ được chọn thì không phải là một cải thiện. `--routing` gửi từng task prompt, cùng tên và description của mọi skill đã cài, tới cùng protected model và yêu cầu nó nêu skill duy nhất mà nó sẽ load (hoặc `NONE`). Target được chọn là một activation; skill khác là một misroute; `NONE` là một miss.

```text
  routing: measured  activated 5/6 (83%)  misrouted 1 [oma-docs×1]  none 0  unparsed 0  catalog 33
```

JSON report mang `routing` với `status`, các count, `activationRate`, `misroutedTo` và `catalogSize`; mỗi finding mang `routing: target | other | none | unparsed`. Với `--record`, các lựa chọn được lưu vào `_rollouts/<hash>.routing.json` cùng hash của catalog. Một `--mock --routing` về sau chỉ replay chúng khi mọi description và task không đổi; nếu không, `status` là `stale` và không có gì được đếm.

Phép đo này đánh giá description so với catalog qua protected transport. Nó không thực thi cơ chế discovery riêng của vendor, thứ mà protected profile cố ý tắt, và không đo xem procedure của skill đã load có được tuân theo hay không; đó vẫn là phép đo utility.

---

## Đọc report {#reading-the-report}

**Text output:**

```text
Skill utility eval  (skill: oma-scholar)
  tasks: 7
  model: claude / claude-sonnet-5-6
  isolation: enforced [claude]

  baseline: 47.6%  treatment: 76.2%
  utilityLift: 28.6%  (stddev: 21.3%)
  repeatability: stable  trials: 3  lift 95% CI: [7.3%, 49.8%]  within-task stddev: 41.2%
  usage: arms 42 dispatches, 183708 in / 29610 out, $2.4360; judge 18 dispatches, $0.4194

  text     passed  tokens  cost/run  time/run
  none      10/21       0   $0.0551      31 s
  current   16/21   2,104   $0.0609      34 s

  [PASS]
  Skill shows positive utility lift ≥ 5%.

  Per-task findings:
    claims-only: baseline=0 treatment=0.667 lift=+0.667
    entity-lookup: baseline=1 treatment=1 lift=+0.000
    ...

  Thresholds: fail ≤ 0%, warn < 5%
```

**JSON output** (qua `--json`):

```json
{
  "ok": true,
  "skill": "oma-scholar",
  "taskCount": 7,
  "coverage": "ok",
  "decision": "pass",
  "baselineScore": 0.4762,
  "treatmentScore": 0.7619,
  "utilityLift": 0.2857,
  "utilityStdDev": 0.213,
  "repeatability": {
    "trials": 3,
    "liftCi95": { "lower": 0.073, "upper": 0.4985 },
    "withinTaskStdDev": 0.4124,
    "status": "stable"
  },
  "findings": [
    { "taskId": "claims-only", "baseline": 0, "treatment": 0.6667, "lift": 0.6667, "trials": 3, "liftStdDev": 0.5774, "routing": "target" }
  ],
  "texts": [
    { "text": "none", "tokens": 0, "passed": 10, "runs": 21, "domains": { "research": { "passed": 10, "runs": 21 } }, "costUsd": 0.0551, "seconds": 31 },
    { "text": "current", "tokens": 2104, "passed": 16, "runs": 21, "domains": { "research": { "passed": 16, "runs": 21 } }, "costUsd": 0.0609, "seconds": 34 }
  ],
  "models": ["claude / claude-sonnet-5-6"],
  "usage": { "status": "actual", "dispatches": 42, "inputTokens": 183708, "outputTokens": 29610, "costUsd": 2.436, "judge": { "status": "actual", "dispatches": 18, "inputTokens": 36000, "outputTokens": 90, "costUsd": 0.4194 } },
  "routing": { "status": "measured", "measured": 7, "activated": 6, "misrouted": 1, "none": 0, "unparsed": 0, "activationRate": 0.8571, "misroutedTo": { "oma-search": 1 }, "catalogSize": 33 },
  "negativeTransfer": [],
  "negativeTransferCoverage": { "status": "not-requested", "expected": 0, "scored": 0 },
  "isolation": "enforced",
  "isolationVendor": "claude"
}
```

`texts` liệt kê mỗi bản văn với số lần đạt và số lần chạy (cả theo domain), kích thước tính bằng token (mỗi token bốn byte), cùng chi phí và thời gian trung bình của một lần chạy. Khi có `--against`, `draft` chứa chênh lệch có trọng số so với bản đã cài và khoảng 95% của nó.

`models` nêu CLI và model của các scored arm: model mà vendor báo cáo, nếu không có thì model trong cấu hình.

`usage` cộng những gì vendor báo cáo cho các scored arm và, tách riêng, cho các judge call của chúng: số dispatch, input và output token (kể cả cache read và write), và chi phí USD. `status` là `actual` khi mọi dispatch đều báo usage, `partial` khi một số không báo, và `unknown` khi không dispatch nào báo (một text-only transport như Codex không báo gì). Rollout đã ghi mang `usage` và `judgeUsage` cho mỗi entry, nên một mock replay báo chi phí của recording mà nó tái sử dụng thay vì bằng không.

`repeatability` tách biến thiên ở mức task khỏi biến thiên giữa các lần chạy lại. `liftCi95` là t-interval 95% ghép cặp trên các lift theo task, có trọng số như chính lift (null khi dưới hai task được chấm). Với `--trials` từ hai trở lên, `withinTaskStdDev` là độ lệch chuẩn trung bình theo task của lift theo trial, và `status` là `stable` chỉ khi khoảng loại trừ số 0 ở phía của lift; nếu không thì nó là `unstable`. Một run một trial báo `single-trial`: nó có thể cho thấy lift, nhưng không thể cho thấy lift đó lặp lại. Chỉ lift `stable` mới có thể `pass`; các trường hợp khác tối đa là `warn`.

`ok` là `true` chỉ khi `coverage === "ok"`, `decision === "pass"` và mọi negative-transfer check được yêu cầu đều có coverage đủ. Trường `isolation` báo baseline arm có thực sự chạy không có target skill hay không (xem [Skill isolation](#skill-isolation-keeping-the-baseline-honest)); `isolation` là `"n/a"` trong `--mock` mode.

---

## Tích hợp CI {#ci-integration}

```bash
# Fail the build if the skill regresses or has insufficient coverage
oma skill eval --skill oma-scholar --json --require-coverage
```

Exit code:
- `0` — pass hoặc warn
- `1` — fail, hoặc coverage task/negative-transfer không đủ với `--require-coverage`

---

## Chọn live hay mock {#choosing-live-or-mock}

Dùng `--live` với judge checker để đo utility thực tế trên task mở. Dùng `--mock` để replay judge verdict đã record trước đó offline hoặc chạy deterministic `assert`/`regex` contract check.

Mock determinism được giữ bằng cách ghi binary verdict (PASS/FAIL) của judge vào rollout entry trong `--live --record`, rồi replay score đã ghi trong các lần `--mock` sau — không gọi LLM lại.

**Data egress:** Trong `--live`, judge dispatch output của candidate arm đến vendor đã cấu hình để chấm. Cảnh báo một lần được in khi bắt đầu mỗi live run.

Nếu mock run báo coverage không đủ, kiểm tra cảnh báo về `_rollouts` entry bị loại hoặc thiếu, sau đó chạy live recording pass sau khi sửa fixture hoặc skill.

---

## Phân phối eval task cùng skill {#shipping-eval-tasks-with-a-skill}

Skill có thể kèm task set bằng cách đặt fixture tại `.agents/eval/<skill>/`. Đây là file do người dùng sở hữu bên ngoài skill directory, nên tồn tại qua `oma update`. Khi tạo skill mới bằng `oma-skill-creation`, thêm bộ fixture `eval/` tương ứng để tác giả sau này có cách xác minh tác động của skill. Xem `.agents/skills/oma-skill-creation/SKILL.md` để biết workflow soạn skill.

---

## Khắc phục sự cố {#troubleshooting}

Các thông báo này đến từ `oma skill eval`.

| Thông báo hoặc triệu chứng | Nguyên nhân | Cách sửa |
|---|---|---|
| `[oma skill eval] skipped <file>: does not match TaskFixture schema` | Fixture thiếu `id`, `skill`, `domain`, `prompt` hoặc `weight` dạng số. Hoặc `checker.type` không phải `judge`, `assert`, `regex` hay `command`, hoặc thiếu `expect_contains` hay `pattern`. | Thêm hoặc sửa trường, ví dụ `weight: 1`. |
| `Task <id> replaces "<words>", which <skill> does not contain` | Skill không còn chứa những từ này. | Sửa `replace_in_skill`. |
| `Task <id> changes a project. Set agents.eval to a Claude or Codex model; <vendor> is not kept in its folder.` | Vai trò `eval` trỏ tới một CLI không giữ agent trong thư mục của nó. | Đặt `agents.eval` thành một model Claude hoặc Codex. |
| `[oma skill eval] trial <n> of task <id> could not be measured: <reason>. Excluding it for every arm.` | Một process, một lệnh gọi API, một judge hoặc một bước kiểm tra bị lỗi. | Đọc lý do. Các trial khác của task vẫn được tính. |
| `[oma skill eval] discarded N stale rollout entries from _rollouts/<file>: <reason>. Re-run --live --record to refresh.` | Skill body, prompt, checker hoặc evaluator protocol đã thay đổi kể từ lúc ghi. | Chạy lại `--live --record`. |
| `INSUFFICIENT COVERAGE — fewer than 5 tasks found.` | Có ít hơn năm task được chấm sau khi bỏ qua và loại trừ. | Sửa các cảnh báo được in phía trên thông báo này, rồi ghi lại. |
| `[oma skill eval] isolation: <status> for vendor <vendor> — baseline may be contaminated; result is low-confidence.` | Role `eval` resolve tới một vendor không có protected profile. | Đặt `agents.eval` thành một model Claude (xem [Chọn model cho evaluation](#choose-the-evaluation-model)). |
| `[oma skill eval] dispatch timed out after <N>s.` | Một arm hoặc judge call vượt quá `OMA_SKILL_EVAL_TIMEOUT_MS`. | Nâng `OMA_SKILL_EVAL_TIMEOUT_MS` cho các fixture cần câu trả lời dài. |
| `[oma skill eval] recorded with <model>; the eval role now runs <model>.` | `agents.eval` hoặc preset đã đổi sau khi ghi. | Chạy lại `--live --record` trước khi so sánh score. |
| `Choose either --live or --mock` | Đã truyền cả hai flag. | Chỉ truyền một trong hai. |
