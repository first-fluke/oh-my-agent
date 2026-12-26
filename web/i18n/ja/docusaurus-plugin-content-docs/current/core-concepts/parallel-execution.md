---
title: 並列実行
description: 現行の CLI 構文、タスクファイル、インラインモード、ワークスペース分離、モデルとベンダーの解決、モニタリング、セッション ID、復旧パターンを使って OMA のディスパッチロールを並列実行する方法を説明します。
---

# 並列実行

oh-my-agent は複数の専門エージェントを並列で実行します。たとえば、バックエンド、フロントエンド、モバイルの各エージェントがアプリケーションの別々の部分を担当し、オーケストレーターが永続化された実行状態と受領記録を使って調整します。

---

## oma agent spawn: 単一エージェントのスポーン {#agentspawn-single-agent-spawning}

### 基本構文

```bash
oma agent spawn <agent-id> <prompt> <session-id> [options]
```

### パラメーター

| パラメーター | 必須 | 説明 |
|-----------|----------|-------------|
| `agent-id` | Yes | 正規のディスパッチロール：`architecture`、`design`、`qa`、`judge`、`pm`、`engineer`、`backend`、`frontend`、`mobile`、`db`、`debug`、`refactor`、`docs`、`tf-infra`、`explore` |
| `prompt` | Yes | タスクの説明（引用符で囲んだ文字列またはプロンプトファイルのパス） |
| `session-id` | Yes | 同じ機能に取り組むエージェントをグループ化します。形式は `YYYYMMDD-HHmmss` または任意の一意な文字列です。 |
| `options` | No | 下のオプション表を参照してください。 |

### オプション

| フラグ | 短縮形 | 説明 |
|------|-------|-------------|
| `--workspace <path>` | `-w` | エージェントの作業ディレクトリです。エージェントが変更できるのはこのディレクトリ内のファイルだけです。 |
| `--vendor <vendor>` | | このスポーンに使う CLI ベンダーを上書きします（`antigravity`、`claude`、`codex`、`cursor`、`opencode`、`qwen`、`grok`、`pi`）。 |
| `--resumed-from <run-id>` | | 直前の実行に基づく証拠チェーンへリトライをリンクします。 |
| `--fallback-vendors <vendors>` | | プライマリが実行できない場合に使う、順序付きのカンマ区切りベンダーフォールバックです。 |
| `--task-id <id>` | | セッションプランのタスク ID にスポーンを関連付けます。 |
| `--isolation <mode>` | | `worktree` を指定すると、一時 OMA ワークツリー領域に新しい Git ワークツリーを作成します。エージェントの変更は未コミットのままワークツリーに残るため、レビューしてからコミットとマージ、または破棄ができます。 |
| `--read-only` | | レビュー担当者向けです。エージェントはファイルを一切変更せず、その応答がレポートとして保存されます。 |
| `--edit-only` | | ファイル編集だけを許可します。エージェントはコマンドを実行しないため、親プロセスがチェックを実行します。こうしたモードがないベンダーは起動を拒否します。 |
| `--model-id <id>` | | 対象 CLI が期待する表記のモデルで実行します。このスポーンでは設定済みのプラン（effort やプロバイダールートを含む）を置き換えます。 |

`--read-only`、`--edit-only`、および指定なしの 3 つがスポーンの権限レベルです。どちらも指定しない場合、エージェントはベンダーの自動承認フラグ付きで実行されます。

| ベンダー | `--edit-only` が渡す引数 | 効果 |
|----------|--------------------------|------|
| Claude Code | `--disallowedTools Bash --permission-mode acceptEdits` | 編集は適用され、シェルは使えません |
| Grok | `--permission-mode acceptEdits --allow Edit --allow Write` | 編集は適用され、シェルは拒否されます |
| Antigravity | `--mode accept-edits` | 編集は適用され、シェルは拒否されます |
| Qwen Code | `--approval-mode auto-edit` | 編集は適用され、シェルは使えません。信頼されていないフォルダーでは Qwen がモードをリセットします |
| Kiro | `--trust-tools=fs_read,fs_write` | 編集は適用され、シェルは拒否されます |
| Codex | `--sandbox workspace-write` | Codex にはツール単位の制限がないため、シェルはサンドボックス内で動き、書き込みはワークスペース内に限られ、ネットワークは無効になります |
| pi | `--exclude-tools bash,powershell` | シェルツールが除外されます |
| Cursor, OpenCode, Kilo, Kimi | (なし) | `vendors.<id>.edit_only_flag` で制限を指定しない限り拒否されます |

先頭 6 行は 2026-11-16 にインストール済みの CLI で確認しました（Claude Code 2.1.325、Grok 1.0.77、agy 1.5.9、Qwen Code 0.27.1、kiro-cli 3.2.1、Codex 0.167.1）。Cursor は `--sandbox enabled` の有無にかかわらず `--force` なしでシェルツールが動いたため拒否されます。各ベンダー固有のユーザー許可ルールはこれらのフラグに加えて引き続き適用されます。

### 使用例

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

## バックグラウンドプロセスによる並列スポーン

複数のエージェントを同時に実行するには、シェルのバックグラウンドプロセスを使います。

```bash
# Spawn 3 agents in parallel
oma agent spawn backend "Implement auth API" session-01 -w ./apps/api &
oma agent spawn frontend "Build login form" session-01 -w ./apps/web &
oma agent spawn mobile "Auth screens with biometrics" session-01 -w ./apps/mobile &
wait  # Block until all agents complete
```

`&` は各エージェントをバックグラウンドで実行します。`wait` はすべてのバックグラウンドプロセスが完了するまで待機します。

### ワークスペース対応パターン {#workspace-aware-pattern}

並列実行では、ファイル競合を防ぐために必ず別々のワークスペースを割り当てます。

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

## oma agent batch: 作業リストの項目ごとに 1 セッション {#agentbatch-worklist}

翻訳するファイル一覧や移行するモジュール群のように、同じ形の項目が多数あるときにバッチを使います。各項目の完了を決めるのはエージェントの報告ではなくチェックコマンドです。

```bash
oma agent batch <agent-id> <prompt-template> --items <file> --check "<command>" [options]
```

- `--items` は 1 行に 1 項目を書いたファイルです（`-` で標準入力を読みます）。空行と `#` コメントはスキップされ、重複は除かれます。
- `--check` は項目が完了していれば 0 で終了するコマンドです。各引数の `{item}` が項目に置換され、シェルを経由せず実行されます。
- `<prompt-template>` は `{item}` を含むファイルです。各セッションには展開後のテンプレート、チェックコマンド、現在のチェック出力が渡されます。

バッチは最初に全項目のチェックを実行し、すでに通る項目をスキップします。残った項目ごとに試行 1 回につき 1 セッションを起動し、セッション後に親プロセスがチェックを再実行します。エージェントが正常終了しただけでは完了にならず、チェック結果だけで決まります。同じコマンドをもう一度実行すると、チェック結果から残りを判断してバッチを再開します。

| フラグ | 説明 |
|--------|------|
| `--vendor <vendor>` | すべての項目に使う CLI ベンダー |
| `--fallback-vendors <vendors>` | 現在のベンダーが続けて失敗したときに順に切り替えるベンダー |
| `--model-id <id>` | プライマリベンダー用のモデル。フォールバックベンダーは独自の設定を使います |
| `--edit-only` | ファイル編集だけを許可します |
| `--concurrency <count>` | 同時に実行するセッション数（デフォルト 3） |
| `--max-attempts <count>` | 失敗と報告するまでの項目あたりセッション数（デフォルト 2） |
| `--dry-run` | チェックを実行し、何がディスパッチされるかを報告します |
| `--session-id <id>`, `--workspace <path>`, `--timeout-seconds`, `--deadline` | `oma agent spawn` と同じ意味です |

ベンダー障害とは、終了コードが 0 と 3 以外で終わるスポーンを指し、ベンダー CLI 自体が失敗したこと（クォータ切れ、認証失敗、クラッシュ）を意味します。これは試行回数を消費しません。ベンダー障害が 2 回連続すると次のフォールバックベンダーへ移り、残りがなければ停止して未処理項目を `not-run` として報告するため、枯渇したベンダーに残りのリストを流し続けることはありません。

```bash
# Fix lint errors one file per session; rerun the same command to resume
oma agent batch frontend ./prompts/fix-lint.md \
  --items ./files-with-lint-errors.txt \
  --check "bunx biome check {item}" \
  --vendor antigravity --fallback-vendors grok,claude --edit-only
```

レポートは `.agents/results/batch-<timestamp>/report.json` に書き出され、項目ごとに `already-passing`、`fixed`、`failed`、`not-run` のいずれかが記録されます。`failed` または `not-run` の項目が 1 つでもあれば終了コード 1 で終了します。

---

## マルチ CLI 設定

oh-my-agent は `.agents/oma-config.yaml` の `model_preset` に従って、各エージェントを適切な CLI にルーティングします。利用するベンダーの組み込みプリセットを選び、必要に応じて個別のエージェントを上書きします。

### 設定例

```yaml
# .agents/oma-config.yaml
language: en
model_preset: mixed   # mixed: Claude for coordination, Codex for implementation/explore

# Override specific agents on top of the preset
agents:
  frontend: { model: anthropic/claude-sonnet-5-6 }
  backend:  { model: openai/gpt-6.1-terra, effort: high }
```

組み込みプリセットは `auto`、`free`、`antigravity`、`claude`、`codex`、`qwen`、`cursor`、`kiro`、`mixed` です。詳しくは [エージェント別モデル](../guide/per-agent-models.md) を参照してください。

### ベンダー解決

`oma agent spawn` が使用する CLI を決めるときは、次の優先順位で確認します。

| 優先度 | ソース | 例 |
|----------|--------|---------|
| 1（最高） | `--vendor` フラグ | `oma agent spawn backend "task" session-01 --vendor claude` |
| 2 | `oma-config.yaml` の `agents:` オーバーライド | `agents: { backend: { model: openai/gpt-6.1-terra } }` |
| 3 | 有効な `model_preset` のエージェントデフォルト | エージェントロールのプリセット検索 |

`--vendor` フラグが常に優先されます。フラグがない場合は、`agents:` のオーバーライド、プリセットのデフォルト、設定済みのフォールバック CLI の順に確認します。`model_preset: auto` では、現在のランタイムのネイティブ設定がモデルを決めます。

---

## Orca の中で {#inside-orca}

[Orca](https://github.com/stablyai/orca) の中では、oma が実行の中身（ロール、プラン、レビューと judge のルール、エビデンスのレシート）を保ち、Orca がワーカーを実行します。環境に `ORCA_CLI_COMMAND` または `ORCA_TERMINAL_HANDLE` があるセッションを Orca セッションとみなします。どちらも Orca が起動するすべてのエージェントに設定します。この経路を選ぶ oma の設定キーはありません。

| 項目 | Orca の外 | Orca の中 |
|---|---|---|
| ディスパッチ | ベンダーが一致すればネイティブサブエージェント、そうでなければ `oma agent spawn` | すべてのエージェントが Orca ワーカーです: `orca orchestration worker-start --agent <vendor>`。設定がモデルを固定している場合は `--model` と `--effort` を付けます。Orca にインストール済みのベンダーならどれでもロールを実行できます |
| タスクの状態 | `task-board-*.md` と `progress-*.md` ファイル | `orca orchestration task-create --deps` で作成する Orca Task |
| 待機 | 完了通知、または `oma agent status` と progress ファイルのポーリング | コーディネーターはターンを終了し、ワーカーが `worker_done` を送るか質問すると Orca が起こします。ポーリングはしません |
| 早すぎる停止 | Stop フックが永続ワークフローを作業に戻します | Stop フックは介入しません。ワーカーが見えないためです。コーディネーターが早く止まりすぎたら、続けるよう伝えてください |
| エビデンス | `oma agent begin`/`verify`/`finish` のレシート | 変わりません。各ワーカーが自分でこれらのコマンドを実行し、レシートにはワーカーのベンダーが記録されます |
| 読み取り専用レビュアー | `oma agent spawn --read-only` | 指示のみ: ワーカーの spec に「do not edit files」と書きます |
| コストと時間の上限 | `session.quota_cap`、`session.execution` | 適用されません。どちらも `oma agent spawn` の実行だけを数えます |
| スケジュール | `oma schedule` | `orca automations`。`oma schedule` はそちらを案内するヒントを出します |

Orca の中でも `oma agent spawn` のままのものが 2 つあります。`oma agent batch` のワークリストと、`model_preset: free` のエージェントです。FreeLLMAPI のルーティングは spawn 経路にしかないためです。

エージェントはワーカーの手順を実行時に `orca skills get orchestration` から読むので、インストール済みの Orca バージョンに従います。ルール本体は `.agents/skills/_shared/core/dispatch.md`にあります。

---

## ベンダー固有のスポーン方法

スポーン方法は IDE や CLI によって異なります。

| ベンダー | エージェントのスポーン方法 | 結果の処理 |
|--------|----------------------|-----------------|
| **Claude Code** | 同じベンダーのタスクでは `.claude/agents/{name}.md` を使う Agent ツール、異なるベンダーでは `oma agent spawn` にフォールバックします。 | エージェントごとの通知 |
| **Codex CLI** | 同じベンダーのタスクでは `.codex/agents/{name}.toml` のネイティブカスタムエージェント、異なるベンダーでは `oma agent spawn` にフォールバックします。 | JSON 出力 |
| **Antigravity CLI/IDE** | `agy` ランタイム経由で `oma agent spawn` を使います。ネイティブサブエージェントは不要です。 | 永続化された受領記録と結果ファイルのポーリング |
| **Cursor** | 利用可能な場合は生成済みの Cursor 統合を使い、それ以外は `oma agent spawn` を使います。 | 結果ファイルのポーリング |
| **OpenCode / pi** | 選択されている場合はインプロセス拡張ブリッジを使い、異なるベンダーの作業では `oma agent spawn` を使います。 | 結果ファイルのポーリング |
| **CLI フォールバック** | `oma agent spawn {agent} {prompt} {session} -w {workspace}` | 証拠に基づく結果のポーリング |

Claude Code 内で実行する場合、ワークフローは `Agent` ツールを直接使います。

```text
Agent(subagent_type="backend-engineer", prompt="...", run_in_background=true)
Agent(subagent_type="frontend-engineer", prompt="...", run_in_background=true)
```

同じメッセージ内の複数の Agent ツール呼び出しは、順番を待たずに真の並列として実行されます。

ベンダーが異なっても同じディスパッチ規則を使います。

1. `.agents/oma-config.yaml` から `target_vendor_for_agent` を解決します。
2. 現在のランタイムベンダーと一致する場合は、そのベンダーのネイティブエージェントファイルを使います。
3. 一致しない場合だけ、そのエージェントに `oma agent spawn` を使います。

---

## エージェントのモニタリング

### 個別エージェントの状態確認

```bash
oma agent status <session-id> <agent-id>
```

`{agent-id}:{status}` を出力します（例: `backend:running`）。

---

## セッション ID 戦略

セッション ID は、同じ機能に取り組むエージェントをグループ化します。ベストプラクティスは次のとおりです。

- **機能ごとに 1 つのセッション：** 1 つの機能に取り組むすべてのエージェントで ID を共有します。たとえば「ユーザー認証」に取り組むエージェントは、すべて `session-auth-01` を共有します。
- **説明的な ID：** `session-auth-01`、`session-payment-v2`、`20260324-143000` のような ID を使います。
- **自動生成：** `/work` はフックの `sid` を使い、フックがなければ `YYYYMMDD-HHmmss` 形式の ID を使います。
- **反復で再利用：** 修正を加えて再スポーンするときも同じセッション ID を使います。

セッション ID によって次が決まります。
- エージェントが読み書きする実行単位のメモリファイル（`progress-{agentId}-{taskId}-{runId}-{sessionId}.md`、`result-{agentId}-{taskId}-{runId}-{sessionId}.md`）
- 最終レポートでの結果のグループ化

---

## 並列実行のヒント

### すべきこと

1. **API コントラクトを先に確定する。** `/plan` を実行してから実装エージェントをスポーンし、フロントエンドとバックエンドがエンドポイント、リクエスト/レスポンススキーマ、エラー形式について合意できるようにします。

2. **機能ごとに 1 つのセッション ID を使う。** これでエージェントの出力がまとまります。

3. **別々のワークスペースを割り当てる。** 常に `-w` を使ってエージェントを分離します。
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   ```

4. **積極的にモニタリングする。** `oma agent status` を確認して問題を早く見つけます。失敗したエージェントを長時間放置するとターンを消費します。

5. **実装後に QA を実行する。** すべての実装エージェントが完了してから、QA エージェントを順番にスポーンします。
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   wait
   oma agent spawn qa "Review all changes" session-01 --read-only
   ```

6. **再スポーンで反復する。** 改善が必要な場合は、元のタスクと修正内容を添えて同じセッション ID で再スポーンします。新しいセッションは開始しません。

7. **迷ったら `/oma-mode` から始める。** 目標からルートを選びます。PM 主導で結果全体に 1 回の QA を実行する流れにしたい場合は `/work` を選びます。

### してはいけないこと

1. **2 つのエージェントに同じファイルを変更させない。** 互いの作業を上書きします。エージェントごとに担当ファイルを分けるか、専用の worktree を与えます。単発の起動には `--isolation worktree`、プランのタスクには [`oma run worktrees` と `oma run merge`](../cli-interfaces/commands.md#run-worktrees) を使います。

2. **同時に 3 つを超えるエージェントを動かさない。** 同時実行数を増やしても、必ずしも速くなるとは限りません。各エージェントにはメモリと CPU リソースが必要です。デフォルトの 3 は、ほとんどのシステムに合わせて調整されています。

3. **プランの手順を省略しない。** プランなしのスポーンは、実装の不整合につながります。フロントエンドがある API の形に合わせて構築する一方、バックエンドは別の形で構築してしまう、といった状況です。

4. **失敗したエージェントを放置しない。** 失敗したエージェントの作業は未完了です。構造化された申告または実行単位の結果ファイルで失敗理由を確認し、指示を修正して再スポーンします。

5. **関連する作業でセッション ID を混在させない。** 同じ機能のバックエンドとフロントエンドは、オーケストレーターが調整できるよう同じ ID を使います。

---

## エンドツーエンドの例

認証機能を実装する並列実行の流れは次のとおりです。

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

## 関連項目

- [エージェントの結果と再開](../guide/agent-results-and-resume.md)：受領記録、申告、`oma agent resume`
- [マルチエージェントプロジェクトガイド](../guide/multi-agent-project.md)
- [エージェント別モデル](../guide/per-agent-models.md)
- [/work ワークフロー](./workflows.md#work)
- [CLI コマンドリファレンス](../cli-interfaces/commands.md)
