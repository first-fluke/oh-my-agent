---
title: 重要なデフォルト
description: ルーティング、モデル選択、プロバイダー、更新、テレメトリ、ブラウザー MCP、Serena トランスポート、ワークフロー復旧に影響する oh-my-agent のデフォルト設定です。
---

# 重要なデフォルト

これらのデフォルトは、インストール済みの OMA ランタイムに適用されます。`skills use` でスキルを 1 つ読み込むと、プロジェクトのフック、プロバイダー、サービスを設定せずに指示だけを渡します。その作業の進め方か、ランタイムのインストールかを選ぶには、[セットアップを選ぶ](./choose-setup.md)から始めてください。

デフォルトは、ユーザーが管理する設定を保ちながら最初のプロジェクトを使える状態にするために選ばれています。実行時に解決されるため、キーを省略した場合と空の値を明示した場合で動作が変わることがあります。ハーネスは動作するものの、期待と違う場合はここを確認してください。

## 初回実行に影響するデフォルト

| 項目 | デフォルト | 影響 | 上書き方法 |
|---|---|---|---|
| 応答言語 | 保存済みの言語。なければシステム言語。フォールバックは `en` | インストールは確認なしで言語を検出します。地域ロケールは、対応する基底言語に対応付けます。たとえば `ko_KR.UTF-8` → `ko` です。未対応のロケールは `en` を使います。ユーザーのプロンプトの言語が、この設定より優先されます。 | `.agents/oma-config.yaml` の `language` |
| モデルルーティング（[モデルプリセット](./glossary.md#model-preset)） | `auto` | 現在のランタイムのネイティブなエージェント設定を使います。不明なランタイムは、設定されていれば `agents.default.cli` にフォールバックします。 | `model_preset`、`agents.default.cli`、または `agents.<id>` |
| スキルの内容（[スキルプリセット](./glossary.md#skill-preset)） | 対話式で選択。無人セットアップでは `--preset` を指定しない限り `all` | プリセットはスキルを選びます。共有ファイル、すべてのワークフローとエージェント定義、フック、プロバイダーのセットアップは、ランタイムインストールの一部のままです。既存の他のスキルは保持します。 | `oma install --preset <name>`。[プリセットの範囲](./installation.md#presets)を参照 |
| コードインテリジェンス（[機能プロバイダー](./glossary.md#capability-provider)） | `serena` | 新規インストールでは Serena のインストールを試み、MCP 設定を接続します。 | `providers.code_intelligence: gortex` または `serena` |
| コード検索ガード | `block` | コードインテリジェンスのプロバイダーが設定されている間、PreToolUse フックがネイティブの `Grep`/`Glob` と再帰的なシェル検索（`rg`、`grep -r`、`find -name`）を拒否し、プロバイダーのツールを使うようエージェントに案内します。確認済みの除外対象、またはプロジェクト外のパスだけを対象にした検索は許可されます。フックは、プロジェクトのソースに対する迂回方法を案内しません。 | `providers.code_intelligence_guard: off` |
| ロールガード | 有効 | Claude Code と Codex では、PreToolUse フックが、レビューや調査だけを行うロールによるプロジェクトの編集と、すべてのロールによる `.agents/` の編集を拒否します。結果ファイルの書き込みは許可されます。シェルコマンドによる編集は検出できません。 | `role_guard.enabled: false` |
| 意味メモリ | `agentmemory` | インストールと更新では、正常な AgentMemory エンドポイントを再利用するか、管理対象のローカルサービスをインストールして起動します。AgentMemory のインストール、起動、またはヘルスチェックに失敗した場合、`oma install` と `oma update` は警告を表示して処理を完了します。修復するには `oma memory status` と `oma memory setup --start` を実行してください。明示したカスタムエンドポイントは置き換えずに確認だけします。 | `providers.semantic_memory: honcho` または `none`。`OMA_NO_AGENTMEMORY=1` で AgentMemory のセットアップを省略します。 |
| Web 検索 | `native` | プロバイダーを選ばない限り、ランタイムのネイティブ Web チャネルで検索します。 | `providers.web` |
| ドキュメントプロバイダー | `context7` | スキルが要求したとき、Context7 プロバイダーでドキュメントを検索します。 | `providers.docs` |
| テレメトリ | 無効 | OMA はリンク時にベンダーのオプトアウト設定を書き込みます。 | `telemetry: true` |
| CLI 自動更新 | 有効 | 無効にしない限り、CLI は更新を確認します。プロジェクトのアセットが CLI より新しい場合、フックがエージェントに伝え、CLI だけをバックグラウンドで更新します。 | `auto_update_cli: false` |
| 日付形式 | `ISO` | プロジェクトが形式を設定しない場合、日付は ISO 形式になります。 | `date_format: US` または `EU` |
| タイムゾーン | システムのタイムゾーン | `timezone` を省略すると、スケジュールと報告の時刻はホストに従います。 | `timezone: Australia/Sydney`（または別の IANA 名） |
| Serena トランスポート | `bridge` | プロジェクトごとに 1 つの Serena サーバーを共有します。bridge が唯一の経路で、セッション中にデーモンが停止しても自分で復旧します。stdio への自動フォールバックはありません。 | `serena.mode: stdio` |
| Serena 自動更新 | 有効 | 可能な場合、`oma update` がローカルの Serena ツールを更新します。 | `serena.auto_update: false` |
| Serena プロジェクト信頼 | すべてのプロジェクトを信頼 | `trusted_project_path_patterns` が欠落または空の新しい Serena 2.x 設定では、プロジェクトの `ls_specific_settings` が適用されるように OMA が `["**"]` を設定します。プロジェクトを信頼すると、その `activation_command` も許可されます。ユーザー定義のパターンが上書きされることはありません。 | `serena.trust_all_projects: false` |
| ブラウザー DevTools MCP | 未設定 | 既存のブラウザーエントリを保持します。初回の対話式インストールでは `aside` を提示します。 | `mcp.devtools_browsers: [aside]`、`[chrome]`、`[firefox]`、`[ego]`、または `[]` |
| Serena Reaper | スケジュール経路は無効 | `serena_reaper.enabled: false` のため、定期的な reap は無効です。対話式の `oma serena reap` は引き続き実行できます。 | `serena_reaper.enabled: true` と `oma serena reaper enable` |

プロバイダー名とデフォルトは、実行時ローダーとインストーラーのプロンプトから決まります。インストーラーが生成する設定ファイルには利用可能なセクションのコメントが含まれます。バージョンごとのスキーマガイドとして、そのコメントを使ってください。

## 設定の優先順位

OMA は `$OMA_HOME/.agents/`（デフォルトは `~/.oma/.agents/`）からグローバルのデフォルトを読み込みます。 その上に、最も近いプロジェクトの `.agents/` の共有設定と、そのローカルファイルを重ねます。 異なる祖先のプロジェクトルート同士はマージしません。`OMA_MODEL_PRESET` はファイルの読み込み後に `model_preset` を上書きします。 ローカル設定が無効な場合は読み込みを停止します。 各スコープでは `oma-config.local.yaml` の設定が `oma-config.yaml` より優先されます。

固定された優先順位より前に、モデルルーティングには 2 つの特別なケースがあります。

- `model_preset: auto` の場合、現在のランタイムのネイティブなエージェント／モデル設定を使います。明示的な `agents.<id>` の上書きが引き続き優先されます。不明なランタイムでは `agents.default.cli` を使えます。
- `model_preset: free`（または他の `providers.<name>` LLM プロバイダー）の場合、子のスポーンはそのゲートウェイを使います。`providers.free.default_model` がゲートウェイのモデルを選び、エージェントごとのモデル固定値を置き換えます。省略した場合は `FREELLM_MODEL`、それもなければプロバイダーのフォールバック `auto` を使います。

固定プリセットでは、実効的な優先順位は次のとおりです。

1. `agents.<id>` の明示的な上書き
2. 組み込みプリセットにあるそのロールのエントリ。プリセットに記載のないロールは、`auto` と同じくランタイムに従います

`agents.default.cli` を読み取るのは `oma agent spawn` だけです。ランタイムが不明なときにスポーンするベンダーを指定します。`custom_presets` と `agents.orchestrator` は読み取られなくなりました。設定ファイルに残っている場合は `oma doctor` がその名前を示します。

`free` プリセットは、3 つのプロバイダー設定すべてにデフォルトを提供します。`base_url` は `http://127.0.0.1:31415/v1`、`api_key_env` は `FREELLM_API_KEY`（互換エイリアスとして `FREELLMAPI_API_KEY` も使用可能）、`model` は `auto` です。選択した環境変数に有効な API キーを設定する必要があります。ベンダーへのフォールバックはありません。マシン固有にする値は `oma-config.local.yaml` に設定するか、プロセス単位の上書きに `FREELLM_BASE_URL` と `FREELLM_MODEL` を使います。

## 意外な影響があるデフォルト

`mcp.devtools_browsers` キーを省略すると、「現在のブラウザーエントリをそのままにする」という意味になります。空のリストを明示すると、照合時にブラウザーエントリが削除されます。ブラウザー MCP プロセスはエージェントセッションごとに動くため、ブラウザーを操作するタスクでだけ有効にしてください。

デフォルトの Serena `bridge` モードでは、同じプロジェクトで複数のエージェントが動く場合に、重複する言語サーバープロセスを減らせます。stdio への自動フォールバックはありません。bridge が唯一の経路で、共有デーモンがセッション中に停止した場合は bridge が代わりのデーモンを起動してセッションを再初期化します。Serena が利用できない間は、コード検索 guard はネイティブ検索をブロックしません。`stdio` はプロセスを厳密に分離したい場合の明示的なオプトアウトです。Serena は次のツール呼び出しで言語サーバーの子プロセスを自己修復します。メモリの reaper は別の仕組みなので、通常の利用で有効にする必要はありません。

Serena 2.x は新しい設定で `trusted_project_path_patterns` を空のままにするため、プロジェクトレベルの `ls_specific_settings`（OMA の Dart SDK 設定や遅延解析設定を含む）は無視されます。OMA はデフォルトですべてのプロジェクトを信頼し、キーが欠落または空のときにのみ `trusted_project_path_patterns: ["**"]` を書き込みます。既存のユーザーパターンは保持されます。信頼されたプロジェクトは `activation_command` も実行できるため、OMA に信頼の管理を任せない場合は `oma-config.yaml` で `serena.trust_all_projects: false` を設定してください。

テレメトリのデフォルトはオプトアウトです。`telemetry: true` にすると、次回のリンクまたは更新で OMA のベンダーオプトアウトエントリが削除され、テレメトリに依存するベンダー機能が再び有効になることがあります。この設定が変えるのはベンダー統合の変更であり、OMA が自身の集計用に書き込むセッションコストファイルではありません。

Serena の利用状況レポートはこれとは別で、デフォルトで無効です。OMA は自身が起動する Serena と、書き込む `stdio` の MCP エントリに `SERENA_USAGE_REPORTING=false` を設定します。レポートを続けるには、環境変数か Serena MCP エントリの `env` ブロックでこの変数を `true` にしてください（そのエントリでは `env` が優先されます）。

## 復旧方法

| 症状 | 最初に確認するもの | 復旧方法 |
|---|---|---|
| ベンダーのファイルが古い | `oma doctor` と `oma link --dry-run` | `.agents/` を編集した後に `oma link <vendor>` を実行します。SSOT はソースとして保持してください。 |
| モデルが受け付けられない | `oma doctor --profile` | `auto` に切り替えるか、組み込みプリセットを使うか、`models:` の下にモデルスラッグを定義します。 |
| Serena ツールがタイムアウトする | `oma doctor` とプロバイダーのセクション | `serena.mode: stdio` を試します。メモリ不足が原因なら、`oma serena reap --dry-run` で確認します。 |
| [永続ワークフロー](./glossary.md#persistent-workflow)が停止しない | `.agents/state/*-state.json` | `workflow done` と指示します。ワークフローが後始末しなかった場合だけ状態ファイルを確認してください。 |
| スケジュールされた reaper が何もしない | `oma doctor` の Serena Reaper セクション | `serena_reaper.enabled: true` にしてから `oma serena reaper enable` を実行します。 |
| ローカル設定で起動できない | `oma doctor` のエラーパス | ローカルオーバーレイを修正または削除します. |

[インストール](./installation.md)、[エージェント別モデル](../guide/per-agent-models.md)、または [OMA の設定セマンティクス](../guide/oma-config-semantics.md)に進んでください。ここにない問題については、[トラブルシューティング](../guide/troubleshooting.md)を参照してください。
