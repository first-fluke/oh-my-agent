---
title: "ガイド: エージェント結果と再開"
sidebar_label: 結果と再開
description: 検証可能なクレームでエージェントの作業を記録し、自動再チェック、変更された成果物ファイルの復元、未完了セッションの再開方法を解説します。
---

# エージェント結果と再開

OMA はエージェントの結果を単なるプロセスの終了コードではなく、証跡レコードとして扱います。実行レコードにはタスク ID、セッション ID、作業ツリーのハッシュ、チェックのレシート、変更ファイル、未解決項目（`unresolved`）、メモ（`notes`）、納品ファイルのハッシュが記録されます。

ネイティブエージェントを直接実行する場合はこのライフサイクルを使ってください。ワークフローと `oma agent spawn` は同じレコードを作成し、最後の確定処理を親プロセスに任せます。用語の定義は用語集の [実行レコードとクレーム](../getting-started/glossary.md#run-record-and-claim)、[再チェック](../getting-started/glossary.md#recheck)、[計画](../getting-started/glossary.md#plan) を参照してください。

## タスクが受け入れられないとき {#when-a-task-is-not-accepted}

まず `oma agent resume SESSION_ID --dry-run` を実行してください。何も実行せず、何も変更せず、セッション内の各タスクのステータスと理由を表示します。その内容に応じて次の手順を選びます。

| ステータスと理由 | 意味 | 次の手順 |
| --- | --- | --- |
| `ready`, `due: "recheck"` | チェックが未実行、実行後にファイルか依存先が変更された、またはエージェントのセッション内でのみ失敗した | `oma agent resume SESSION_ID --no-agents` を実行します。OMA がチェックを実行し、通ればクレームが有効になります |
| `ready`, `TASK goes first, because its last run has left FILE changed` | 別のタスクが未完了で、このタスクが納品したファイルを変更した | `oma agent resume SESSION_ID` を実行します。まずそのタスクのエージェントが起動し、新しいクレームがそのファイルを名指しするとこのタスクも再び有効になります |
| `ready`, `due: "agent"` | 作業が完了していない（チェック失敗、`unresolved` に未解決項目がある、またはエージェントがエラー終了した） | 自分で修正するか、`oma agent resume SESSION_ID` でエージェントを起動します |
| `ready` または `blocked`, `... If something else than the files is the reason, ...` | チェックが失敗し、その後何も変わっていない。作業に誤りがある場合もあるが、サンドボックス、古いログイン、停止していたサービスが原因の場合もある | 作業の問題でなければ原因を解消し、[チェックを再実行](#run-a-failed-check-again---rerun-failed)します：`oma agent resume SESSION_ID --no-agents --rerun-failed` |
| `blocked`, `A current contract with retry_policy=safe is required ...` | 作業が完了していないが、ポリシーが `manual`（既定）のため OMA はエージェントを起動できない。理由の続きに原因が示される | 自分で修正するか、新しい実行を開始します |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... a delivered file is not what was claimed` | チェックは通るが納品ファイルが変更されており、現在の内容を名指しする後続のクレームがない | [ファイルを復元するか、新しい内容をクレームする](#restore-a-changed-delivered-file) |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... its claim does not hold` | チェックは通るが、クレームに必須の決定、フィールド、または納品ファイルが欠けている | 修正したクレームで新しい実行を 1 回開始します |
| `blocked`, `A dependency is blocked, failed or still running` | このタスクは別のタスクを待っている | 先にそのタスクを解決します |
| `blocked`, `TASK has to be settled first, because ...` | そのタスクがこのタスクの納品ファイルを変更した。未完了であり、OMA はエージェントを起動できない | [先にそのタスクを解決します](#files-that-several-tasks-write)。誰も続行しない場合のみファイルを復元してください |
| `blocked`, `Attempt limit reached` | 計画の試行上限を使い切ったため、新しい実行はできない | 自分で修正します |
| `running` だが誰も作業していない | ネイティブ実行が終了されていない | `partial` または `failed` のクレームで終了します |

**自分で修正する場合**は、ファイルを直してから `oma agent resume SESSION_ID --no-agents` を実行してください。ファイルが変わったため OMA がチェックを再実行し、通れば元のクレームがそのまま有効になります。新しいクレーム、新しい実行、試行回数の消費はいずれも不要で、`retry_policy: "manual"` でも使えます。

**失敗したチェックを再実行する**のは、ファイルは正しいのにネットワークなしのサンドボックスや停止していたサービスなど別の要因が原因だった場合です。それを解消してから `oma agent resume SESSION_ID --no-agents --rerun-failed` を実行します。この場合も新しいクレーム、新しい実行、追加の試行は不要です。

**新しい実行を開始する**のは、どちらでも解決できない場合です。終了済みの実行はクレームを保持します。したがって、未解決項目が解消したか単なる備考だった場合（今度は `notes` に入れてください）、または必須の決定が欠けている場合は、新しい実行が必要です。

再開できるのは計画を持つセッションだけです。計画がない場合、理由は `finish` 出力の `unresolved` に示されます。

## ライフサイクルの概要

| ステップ | コマンド | 記録される内容 | 控えておくもの |
| --- | --- | --- | --- |
| 1. 契約 | `.agents/results/plan-SESSION_ID.json` を編集 | タスクの `acceptance_criteria` と `required_checks` | セッション ID、タスク ID |
| 2. 開始 | `oma agent begin AGENT TASK SESSION_ID --workspace .` | ステータス `running` の実行レコード | `runId`, `claimPath` |
| 3. コンテキスト（任意） | `oma agent context AGENT --difficulty Medium` | なし | プロンプト用コンテキスト |
| 4. 検証 | `oma agent verify RUN_ID --required` | チェックごとにレシート 1 件（stdout は JSON のみ、チェック出力は stderr） | 終了コード |
| 5. クレーム | `claimPath` に JSON を書き込む | クレームファイル | なし |
| 6. 終了 | `oma agent finish RUN_ID CLAIM_PATH` | クレーム、OMA が実行する未実行・古いチェック、最終ステータス | `status` |
| 7. 復旧 | `oma agent resume SESSION_ID --dry-run`、`--no-agents`、またはオプションなし | `--dry-run` ではなし。それ以外は進捗レポートと判定結果 | タスクごとのステータス |

`oma agent spawn` はステップ 2 と 6 を代行します。親プロセスが実行を開始し、子プロセスの終了時に再チェックを含めて確定します。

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

クレームが直接 `partial`、`blocked`、`failed` を報告することもできます。`finish` はクレームのステータスを格上げせず、終了コードが 0 以外ならどの実行も `failed` になります。`--no-recheck` を付けると、レシートが 1 件もない実行は `partial` で終わります。レシートがある実行は、固定チェックが欠けているか失敗したか入力変更より古い場合に `failed` で終わります。宣言した `inputs` の外での変更は、`Nobody has checked this` というメッセージ付きで `completed` のまま残ります。

## ネイティブ実行を開始する {#start-a-native-run}

まず `.agents/results/plan-SESSION_ID.json` にタスク、`acceptance_criteria`、`required_checks` を定義します。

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

タスク、基準、チェックはプロジェクトの実際の受け入れ契約に置き換えてください。任意の `inputs` はハッシュ対象をプロジェクト相対のファイルやフォルダーに絞ります。テスト、設定、依存関係ファイルを含め、チェックが読むものをすべて列挙してください。迷う場合は `inputs` を省略すればツリー全体が対象になります。宣言したフォルダー内で Git が無視するファイル（`__pycache__` など）は対象外ですが、フォルダー内のすべてが Git に無視される場合は例外です。無視対象のファイルやフォルダーにチェックが依存する場合は明示的に宣言してください。

プロジェクトルートから実行を開始します。

```bash
oma agent begin docs docs demo-1 --workspace .
```

生成された UUID の `runId` と `claimPath` を含む JSON が出力されます。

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

`begin` は `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` 配下に実行レコードを作成し、タスク契約のスナップショットを保存します。以前の実行が同じタスクで作業していた場合、`begin` は残っている作業内容を stderr に出力します。

## コンテキストを読み込んでタスクを実行する

編集前にグラフで選択された参照を読み込みます。

```bash
oma agent context docs --difficulty Medium
```

難易度は `Simple`、`Medium`、`Complex` のいずれかです。グラフベースのコンテキストがない場合は、タスク定義を修正するかプロジェクトで定められたネイティブ検索手順を使ってください。レシートを捏造してはいけません。

`begin` で記録されたワークスペースでタスクを実行します。実行中はセッション計画を変更しないでください。受け入れ基準や必須チェックが変わる場合は、新しいセッション ID で計画を更新してから新しい実行を開始します。

## 検証を記録する

受け入れ契約に固定されたすべてのチェックを実行します。

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 --required
```

`verify` は stdout に JSON のみを出力します（`--required` と `--affected` ではレシートの配列、`-- <command>` では単一のレシート）。チェック自体の出力は stderr に送られるため、`oma agent verify RUN_ID --required | jq` がそのまま使えます。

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

`place` はチェックが実行されたセッションのエージェント名とサンドボックスの印を示します（例：`codex (CODEX_SANDBOX_NETWORK_DISABLED)`）。自分のターミナルで実行したチェックのレシートには `place` が付きません。

任意の単一コマンドを記録することもできます。

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 -- git diff --check -- README.md
```

コマンドとフォルダーが固定チェックと一致する場合にのみ、受け入れ基準の証跡として扱われます。別のコマンドであっても現在のファイルで失敗すると、すべての固定チェックが通っていても OMA はクレームを拒否します。

`--affected PATH...` は、グラフがそれらのパスに対する完全なテスト選択を持つ場合にのみ使ってください。チェックは実行ごとに直列で動作します。終了コードが 0 以外なら失敗です。チェック中またはチェック後にファイルが変更された場合、OMA はクレームを受け入れる前にチェックを再実行します。

## クレームを書いて終了する

後続作業が依存するアーキテクチャ、API、マイグレーションなどの決定を行うタスクでは、ディスパッチ前にタスクへ `required_decisions` を宣言します。

```json
"required_decisions": [
  {
    "subject": "db.migration-strategy",
    "description": "Choose the compatibility window and rollback strategy for the account migration."
  }
]
```

既存の決定に従うタスクではこのフィールドを省略します。推奨テーマ一覧は `oma state decisions list --agent db-engineer --json` で確認できます。

クレームファイルを作成します。

```json
{
  "status": "completed",
  "changedFiles": ["README.md"],
  "unresolved": [],
  "notes": ["src/app.js had an unrelated warning on main"],
  "artifacts": [".agents/results/report.md"]
}
```

- `status` は `completed`、`partial`、`blocked`、`failed` のいずれかです。
- `changedFiles` には変更、移動、削除したすべてのファイルを列挙します。OMA がハッシュを記録し、後から[複数タスクが書き込むファイル](#files-that-several-tasks-write)の担当実行を判定できるようにします。
- `unresolved` には未達の基準や自身の作業への懸念など、タスクにまだ不足している点を記載します。1 件でも入っているとクレームがブロックされるため、未解決があるときは `partial` を宣言してください。
- `notes` には `main` 上の既存の失敗や自分の変更ではない箇所など、人が知っておくべき補足を記載します。メモはブロック要因にならず、`finish`、`resume`、`spawn` で表示されます。
- 必須チェックを実行できなかった場合、または作業場所の事情（ネットワークなし、ツール不足、未ログイン）だけで失敗した場合は、`completed` を宣言して理由を `notes` に書きます。OMA 自身がチェックを実行します。`finish` が同じサンドボックス内で動く場合はそこでも失敗し、いったん実行は `failed` で終わります。[別の場所での](#run-a-failed-check-again---rerun-failed)次の判定でもう一度実行されます。作業内容のせいで失敗するチェックはこれに該当しません。
- `artifacts` にはプロジェクトルートからの相対パスで通常ファイルを列挙します。`finish` は 10 MB 以下の各納品ファイルのコピーを実行レコードの横に保存します。
- `verificationSkipped` は実行可能なチェックがないレビューにのみ使ってください。失敗したチェックを上書きすることはできません。

重要な決定は任意の `decisions` 配列に含めます。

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

必須の決定が欠けていると、チェックが通っても結果は `partial` のままです。別のタスクや別の試行の決定はカウントされません。

クレームを書いたらネイティブ実行を終了します。

```bash
oma agent finish 492b44a0-e5db-47e9-b9b3-47f673a333d0 …/agent-runs/492b44a0-e5db-47e9-b9b3-47f673a333d0.claim.json
```

`begin` が返した `claimPath` でも、実行中に書き込んだ別のファイル名でも使えます。`finish` は次の 2 種類のファイルを拒否し、実行を開いたままにします。

- 実行開始前に書き込まれたファイル
- 別の実行の `claimPath`

`finish` はまずクレームを記録し、続いて未実行または古い固定チェックを実行します。時間制限で `finish` が中断されてもクレームは記録に残り、次の `oma agent resume` がそこから続けます。OMA がチェックを実行している間、`oma agent status` は `running` を返します。同じフォルダーで別の実行が動作中の場合、`finish` は `inputs` 外の変更を次の `resume` に委ねます。そのため実行が `completed` で終わっても、`resume` が `ready` を返すことがあります。

`finish` は、OMA 自身が実行したチェック数 `checksRun` と、クレームのチェック以降に変更されたファイル一覧 `changed` を含む実行レコードを出力します。そのチェックのレシートには `"recheck": true` が付き、レコード内の `recheck` に承認時刻、未解決だった理由、変更ファイルが記録されます。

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

`finish` は実行が `completed` で終わった場合にのみ終了コード `0` で終了します。

`oma agent spawn` で開始された管理実行は親プロセスが所有するため、`finish` では終了できません。

## spawn とネイティブ実行の挙動

`oma agent spawn` は実行を作成し、実行 ID とクレーム手順を子プロンプトに注入して、子プロセスの終了コードを回収したうえで未実行または古い固定チェックを実行します。読み取り専用の子プロセスは最後のメッセージ末尾に `OMA_RESULT_JSON: {...}` を 1 行出力し、親がそれを保存して残りを `.agents/results/` のレポートとして保存します。spawn されたエージェントが失敗した場合、出力末尾は実行レコード横の `RUN_ID.output.txt` に残ります。

`.agents/results/` のレポートや `.agents/state/memories/` のメモは人が進捗を追うためのものです。再利用や再開の判断根拠は `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` の実行レコードです。自分で起動した Codex セッションで `.agents/` へ書き込めるようにするには、[Codex の権限](./codex-permissions.md) を参照してください。

## セッションの確認と再開

まず何も実行せずに OMA の判断を確認します。

```bash
oma agent resume demo-1 --dry-run
```

各タスクは `reused`、`ready`、`running`、`blocked` のいずれかに分類されます。実際に何かを実行した後は、`completed`（今承認された）や `failed`（新しいエージェントも有効な証跡を出せなかった）も返します。`ready` タスクでは `due` が `recheck` 待ちか `agent` 待ちかを示します。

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

`resume` の主なルールは次のとおりです。

- **再チェックには `retry_policy: "safe"` が不要で、試行回数も消費しません。** 複数タスクで共有するチェックは同じファイル状態につき 1 回だけ実行されます。
- **再チェックが起きる条件:** 固定チェックが未実行、別の場所でのみ失敗した、宣言した入力が変更された、作業ツリーの別ファイルが変更された、または親タスクに新しいエージェント結果がある。自身の再チェックを通った親タスクは最新とみなされます。OMA 自身が書くファイルや、レポートのようにチェックのたびに書き直されるファイルは変更に数えません。
- **最終チェックラウンド:** 最後のエージェント終了後、ファイルが変わったタスクに対してもう 1 回再チェックを行い、その後にチェックを実行せず再度確認します。それでも失敗するタスク、ファイルが変わり続けるタスク、後続クレームなしに納品ファイルが変更されたタスクだけが `blocked` になります。
- **複数タスクが書き込むファイル:** チェンジログのような納品ファイルは、現在の内容を名指しする後続の承認済みクレームがあれば変更とみなされません。未完了タスクが変更したまま残している場合はそのタスクが先になります。[後述](#files-that-several-tasks-write)を参照してください。
- **自動エージェント再実行**には `retry_policy: "safe"`、再実行可能なプロンプトとエージェント、残りの試行回数が必要です。既定ポリシーは `manual` です。計画の `max_attempts` の既定値は初回を含め `3` で、`--max-attempts` で減らすことはできますが増やすことはできません。
- **終了コード:** `resume` はすべてのタスクが受け入れられた場合にのみ `0` で終了します。`--dry-run` は常に `0` で終了します。

### エージェントを起動せず再チェックだけ行う（`--no-agents`）

夜間の作業が朝もそのまま通用するか確認するには次を実行します。

```bash
oma agent resume demo-1 --no-agents
```

`--no-agents` はセッションの制限時間を過ぎた後でも、エージェントを起動せずに必要な再チェックをすべて実行して各タスクを判定します。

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

`ready`（`due: "agent"`）タスクも依存順に実行するにはオプションなしで実行します。

```bash
oma agent resume demo-1
oma agent resume demo-1 --max-attempts 2
```

OMA は `~/.oma/u/<profile>/projects/<project-hash>/agent-resume/` に進捗レポートを書き、セッションリースを保持して 2 つのコーディネーターが同じセッションを同時に再開しないようにします。`resume` は新しい試行を開始するものであり、中断したモデル会話を復元するものではありません。中断したネイティブ実行は再開前に `partial` または `failed` のクレームで終了してください。

### 失敗したチェックを再実行する（`--rerun-failed`） {#run-a-failed-check-again---rerun-failed}

ファイルが正しくてもチェックは失敗することがあります。エージェントのサンドボックスにネットワークがない、ツールがない、ログインが古い、サービスが停止していた、といった場合です。このときはファイルを変更しても解決しません。

最もよくあるケースは OMA 自身が処理します。エージェントのセッション内で失敗したチェックは、別の場所から判定するとき（たとえば自分のターミナルで `resume` を実行するときや、起動したエージェントの親プロセスが実行を完了するとき）にもう一度実行されます。

```json
{
  "taskId": "docs",
  "status": "ready",
  "reason": "A recheck is due, because net failed with exit code 1 in the session of codex (CODEX_SANDBOX_NETWORK_DISABLED). OMA runs net once more here",
  "due": "recheck",
  …
}
```

同じ場所ではチェックを再実行しません。どのエージェントにも属さない場所での失敗はどこでも最終結果とみなされ、古いリリースで記録された失敗も同様です。したがって本当に誤りのあるチェックは各場所で最大 1 回しか失敗せず、通ったチェックはどこでも有効です。

それ以外のケースでは、原因を解消してからチェックの再実行を求めます。

```bash
oma agent resume demo-1 --no-agents --rerun-failed
```

OMA はどこで失敗したかにかかわらず、すべてのクレームの失敗したチェックを再実行します。通ればクレームは有効になり、記録には再実行を求めた旨が残ります。対象となるチェックを先に確認するには `--dry-run` を付けます。このオプションは `--no-recheck` と併用できません。

場所の名前はコマンドの環境から決まります。以下の環境変数がサンドボックスを示します。

| エージェント | 環境変数 |
| --- | --- |
| Codex | `CODEX_SANDBOX`（macOS のみ）、`CODEX_SANDBOX_NETWORK_DISABLED` |
| Claude Code | `SANDBOX_RUNTIME` |
| Cursor | `CURSOR_SANDBOX` |
| Qwen Code | `SANDBOX` |

こうした変数がない場合、OMA にとってサンドボックスの内側と外側は同じ場所です。その場合は `--rerun-failed` を使ってください。OMA が場所を理由にクレームを受け入れることは決してありません。

### 自動再チェックをスキップする（`--no-recheck`）

再チェックは、エージェントが書いたコード上で `finish`、`resume`、`spawn` を実行する主体の権限で動作します。`oma agent spawn` の親はエージェントのサンドボックス外で実行し、ネイティブエージェントが自分で `finish` を呼ぶ場合はそのサンドボックス内で実行します。繰り返し実行しても安全なチェックだけを固定してください。

OMA に自動チェックを実行させたくない場合は、`finish`、`resume`、`spawn` に `--no-recheck` を渡します。

```bash
oma agent resume demo-1 --no-agents --no-recheck
```

`--no-recheck` では宣言した `inputs` のみで証跡の有効性を判断し、`inputs` 外で変更されて誰も確認していないファイルが理由に列挙されます。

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

## 変更された納品ファイルを復元する {#restore-a-changed-delivered-file}

納品ファイル（`artifacts`）がクレーム時と異なる場合、OMA はまず未実行または変更より古いチェックを実行します。失敗すれば作業は未完了であり、エージェントか人がやり直す必要があります。すべて通ると、`resume` はタスクを `WORKFLOW_EVIDENCE_FAILURE` の `blocked` にし、ファイル名と両方の SHA-256 ハッシュを表示します。人が直したばかりのファイルを上書きしないよう、`retry_policy: "safe"` でもエージェントは起動しません。チェックが未実施の間は `--dry-run` が `ready`（`due: "recheck"`）を返し、理由にファイル名も含まれます。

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

まず何も書き込まずに変更点を確認します。コマンドは理由の中に記載されています。

```bash
oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 --dry-run
```

`restore --dry-run` は stdout に JSON、stderr に Git 形式の diff を出力します。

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

次に 2 つの選択肢から選びます。

1. **クレーム時の内容が正しい場合:** `finish` 時に保存されたコピーからファイルをバイト単位で復元します。
   ```bash
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0
   # 特定のファイルだけを復元する場合:
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 .agents/results/report.md
   ```
   OMA は置き換える前のコピーを保存し、そのパスを `replaced` に出力します。復元するとクレームは再び有効（`reused`）になります。別の承認済みクレームが現在の内容を必要としている場合、明示的にファイル名を指定しない限り `restore` はそのファイルを変更せず終了コード `1` で終了します。10 MB を超えるファイル、古いリリースで記録されたクレーム、または `oma memory gc` で削除済みのコピーは存在しないため、`restore` はその旨を伝えて終了コード `1` で終了します。
2. **新しい内容が正しい場合:** プロダクトコードと計画はそのままにし、新しい実行（`begin` / `spawn` と `verify --required`、およびファイルを `artifacts` に記載、削除済みなら `changedFiles` に記載）で新しいファイルをクレームします。この実行はファイルを書き直すことができます。チェック対象の他のファイルを変更すると `failed`、クレームからそのファイルを漏らすと `partial` になります。試行 1 回として数えられ、そのタスクのクレームが再び受け入れられるまで同種の実行は拒否されます。

### 複数タスクが書き込むファイル {#files-that-several-tasks-write}

3 つのタスクが順に `CHANGELOG.md` へ 1 行ずつ追記する場合のように、後続タスクが変更の原因であることはよくあります。OMA が現在の内容を `artifacts` または `changedFiles` で名指しする後続のクレームを受け入れていれば、納品ファイルは変更とみなされません。そのタスクがファイルを移動または削除した場合も同じです。前のタスクは承認されたまま残り、理由にそのファイルを担当する実行が示されます。

```json
{
  "taskId": "api",
  "status": "reused",
  "reason": "Acceptance evidence and declared inputs remain current. CHANGELOG.md has changed since this claim, and run 7d1f0c9e-… of task docs has claimed it as it is now. 1 line of the claimed version is not there any more: oma agent restore 492b44a0-… --dry-run shows it",
  …
}
```

消えた行があっても判定自体は変わりません。ただし理由に書かれていたら確認してください。後続タスクが前のタスクの作業を上書きしている可能性があり、チェックだけでは気づけないことがあります。

最後のクレームの後に誰かがそのファイルを変更すると、関係するタスクはすべて `blocked` になり、1 回の判断でまとめて解決できます。各理由には最後に承認された版を持つ実行が示されます。その版を復元するか、いずれかのタスクの新しい実行で新しい版をクレームしてください。

最後のタスクが未完了の場合もあります。エージェントが `CHANGELOG.md` に 1 行足した後、`partial` で終わったりマシンが落ちたりした場合です。現在のファイルを保証する実行がまだなく、そのタスクの次のクレームだけが保証できます。そのため `resume` は依存先タスクのチェックが通る限り、その未完了タスクを先に実行します。前のタスクは `ready`（`due: "recheck"`）で待機し、理由に先に行うタスクが示されます。

新しいエージェントのプロンプトには直前の実行が変更したまま残したファイルが列挙され、`oma agent begin` も同じ内容を stderr に出力します。新しいクレームでは、クレーム時の内容へ戻さない限りそれらのファイルを列挙する必要があります。どちらもしないと前のタスクは `blocked` で終わります。未完了タスクが `manual` などで OMA がエージェントを起動できない場合も `blocked` になります。そのタスクを完了させれば再び有効になります。

`.agents/results/` 内のレポートはその実行固有のものであるため、変更があれば常に判断が必要です。

## 復旧の例

| 状況 | 対応 | 期待される結果 |
| --- | --- | --- |
| 必須チェックが未実行、または入力が変更された | `oma agent finish` または `oma agent resume SESSION_ID --no-agents` を実行します。 | OMA が未実行または古いチェックを実行します。通ればエージェントを起動せずにクレームが維持されます。 |
| 必須チェックが失敗した | `finish` 前：ファイルを直して `oma agent verify RUN_ID --required` を再実行します。`finish` 後：ファイルを直して `oma agent resume SESSION_ID --no-agents` を実行します。 | ファイルが変わったため OMA がチェックを再実行します。通れば新しいクレームも新しい実行も不要でクレームが維持されます。 |
| サンドボックス、古いログイン、または停止していたサービスが原因でチェックが失敗した | それを解消してから `oma agent resume SESSION_ID --no-agents --rerun-failed` を実行します。 | OMA が同じファイル上で失敗したチェックを再実行します。通れば新しいクレームも新しい実行も不要でクレームが維持されます。 |
| クレーム後に納品ファイルが変更された | 理由にある `oma agent restore` コマンドをまず `--dry-run` 付きで実行するか、新しい実行で新しい内容をクレームします。 | 復元するとクレームは再び `reused` になり、新しい実行は新しい内容をクレームします。 |
| クレームを書く前にプロセスが終了した | ネイティブ実行：`partial` または `failed` のクレームで終了します。spawn 実行：操作は不要で、`resume` がプロセス終了を検知します。その後 `oma agent resume SESSION_ID --dry-run` を実行します。 | `safe` タスクは `ready`（`due: "agent"`）、`manual` タスクは `blocked` になります。 |
| 依存先に新しいエージェント結果がある | `oma agent resume SESSION_ID --no-agents`（またはオプションなし）を実行します。 | 依存元タスクはまず再チェックされ、チェックが失敗したときだけエージェントが起動します。 |
| 計画の契約が変更された | 計画が確定した後、新しいセッションと新しい実行を開始します。 | 新しい実行が新しい契約をスナップショットし、古い証跡は再利用されません。 |
| タスクに判断が必要 | `blocked` として記録するか、未解決項目を `unresolved` に記載します。 | `manual` タスクは `blocked` のまま残ります。`safe` タスクでは `oma agent resume` がエージェントを起動するため、先に判断するか `--no-agents` を使ってください。 |

## 次のステップ

- `begin`、`verify`、`finish`、`restore`、`resume` のエラーメッセージ：[トラブルシューティング](./troubleshooting.md#find-your-error)
- パースエラー、ベンダーツール不足、スケジュール、古い評価データ：[トラブルシューティング](./troubleshooting.md)
- タスク契約を含む計画の定義：[マルチエージェントプロジェクト](./multi-agent-project.md)
