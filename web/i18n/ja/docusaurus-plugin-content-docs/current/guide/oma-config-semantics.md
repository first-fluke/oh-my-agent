---
title: "ガイド：oma-config.yaml の読み込み規則"
sidebar_label: 設定の読み込み
description: OMA がグローバルおよびプロジェクトの YAML 設定を読み込み、ローカル設定を適用する仕組み。
---

## 概要

OMA は `$OMA_HOME/.agents/`（デフォルトは `~/.oma/.agents/`）からグローバルのデフォルトを読み込み、
次に作業ディレクトリから親方向へたどって最も近いプロジェクトの `.agents/` を重ねます。
各スコープは次のレイヤーを持てます。

- **共有設定**: `oma-config.yaml`.
- **ローカル設定**: `oma-config.local.yaml`.

プロジェクトの共有設定とローカル設定はグローバル設定を上書きします。異なる祖先の
プロジェクトルートがマージされることはありません。最も近い `.agents/` が空でも、それはプロジェクトの
境界になります。グローバルのデフォルトがプロジェクトの識別を変えることはありません。サポートされるキーとデフォルト値については
[設定リファレンス](/docs/guide/configuration-reference)を参照してください。

## 解決の流れ

OMA はグローバルスコープと最も近いプロジェクトスコープに同じ手順を実行し、2 つの結果をマージします。

```mermaid
flowchart TD
  global["Global shared YAML"] --> globalLocal["Global local YAML"]
  globalLocal --> project["Nearest project shared YAML"]
  project --> projectLocal["Project local YAML"]
  projectLocal --> envPreset["OMA_MODEL_PRESET"]
  envPreset --> effective(["Effective configuration"])
```

プロジェクトの `.agents/` が見つからない場合、または探索がグローバルの `.agents/` ディレクトリ自体に到達した場合は、グローバルの結果だけを使います。

## 優先順位テーブル {#precedence-table}

後の行が優先されます。通常のマップは再帰的にマージします。配列、スカラー、`null` は前の値を置き換えます。

| 順序 | レイヤー | 規則 |
|:-----:|-------|------|
| 1 | グローバルの `oma-config.yaml` | OMA は共有設定を `.agents/oma-config.yaml` から読み込みます。 |
| 2 | グローバルの `oma-config.local.yaml` | ローカルファイルが無効な場合は、設定の読み込みが停止します。 |
| 3 | プロジェクトの `oma-config.yaml` | 作業ディレクトリかその上にある、最も近いプロジェクトの `.agents/` です。 |
| 4 | プロジェクトの `oma-config.local.yaml` | ローカルファイルが無効な場合は、設定の読み込みが停止します。 |
| 5 | `OMA_MODEL_PRESET` | 空でない値が、そのプロセスの `model_preset` を置き換えます。空の値はエラーです。 |

:::tip[どのファイルを編集すればよいですか？]
OMA は共有設定を `.agents/oma-config.yaml` から読み込みます。 各スコープでは `oma-config.local.yaml` の設定が `oma-config.yaml` より優先されます。 `oma doctor --profile` は、読み込んだファイルを **Configuration sources** の下に一覧表示します。
:::

プロジェクト固有の上書きでは、ローカルファイルに変更した末端の値だけを記述します。たとえば、ローカルのモデル選択を共有ファイルから分離できます。

```yaml
# .agents/oma-config.local.yaml
model_preset: claude
agents:
  backend:
    model: anthropic/claude-sonnet-5-6
```

最も近い `.agents/` ディレクトリを選べるように、コマンドはプロジェクトから実行してください。ローカルファイルが壊れている場合は明確に失敗するため、再試行する前に修正するか削除します。

## 設定を確認する

```bash
oma doctor --profile                           # loaded files, resolved preset, per-role model and CLI
```

以前の CUE 設定を移行するには `oma update` を実行します。OMA は元のファイルをバックアップし、`cue` が利用可能であれば編集済みの設定を変換します。変換に失敗した場合は元のファイルが残ります。その設定を対応する共有またはローカルの YAML ファイルに移してください。

| 症状またはメッセージ | 原因 | 対処 |
|--------------------|-------|-----|
| `OMA_MODEL_PRESET must be non-empty` | 変数がエクスポートされているが空 | `unset OMA_MODEL_PRESET` |
| `Unknown model_preset "..."` | タイプミス、または削除された `custom_presets` キーで定義していた名前 | エラーメッセージに挙げられたプリセットを使います |
| `Legacy preset name "..." is no longer valid` | `claude-only` など、名称変更前のキー | メッセージのとおりに名前を変えるか、`oma update` を実行します |
| `[model-registry] User inline model "..." failed validation` | `models:` のエントリーが不完全または無効 | [モデルスラッグのインライン指定](/docs/guide/per-agent-models#inlining-model-slugs)を参照してください |

## デフォルト値

| キー | デフォルト | 適用条件 |
|-----|---------|--------------|
| `auto_update_cli` | `true` | 両方のファイルがないか、キーがない場合 |
| `serena.mode` | `bridge` | 両方のファイルがないか、キーがない場合 |
| `serena.auto_update` | `true` | 両方のファイルがないか、キーがない場合 |
| `telemetry` | `false` | 両方のファイルがないか、キーがない場合 |
| `vendor_auto_update` | 未設定 | 両方のファイルがないか、キーがない場合。ベンダーの更新設定はそのままにします |
| `language` | `en` | 両方のファイルがないか、キーがない場合 |
| `model_preset` | 必須 | 配布されるプロジェクトテンプレートは `auto` を使いますが、スキーマでは空でない値が必要です。 |
| `translation_voice` | `balanced` | 両方のファイルがないか、キーがない場合 |
| `timezone` | システムのタイムゾーン | 両方のファイルがないか、キーがない場合 |

## 読み込み順序の理由

ユーザー全体のデフォルトには `~/.oma/.agents/oma-config.yaml`（`OMA_HOME` を設定している場合は `<OMA_HOME>/.agents/oma-config.yaml`）を編集します。
プロジェクトの共有ファイルとローカルファイルは、無関係な祖先プロジェクトを継承することなく
これらのデフォルトを上書きします。セマンティックメモリについてプロジェクトで `none` を選択すると、
グローバルの AgentMemory の選択より優先されます。

## 注意点 {#notes}

- `oma-config.yaml` の `language` は、エージェントの応答言語を制御します。インストールは、対話でも無人でも、保存済みの値を維持します。新規インストールは `LC_ALL`、`LC_MESSAGES`、次に `LANG` を読み、どれも未設定ならランタイムのロケールに戻します。地域、文字体系、エンコーディングの接尾辞は、対応する基本言語に対応付けます。未対応のロケール、`C`、`POSIX` は `en` を使います。言語の確認プロンプトはありません。インストールと更新の警告メッセージは、システムロケール（`$LANG`）を使います。
- `auto_update_cli` はグローバルのデフォルトより先にプロジェクトの上書きを使い、どちらのスコープでも設定されていなければ有効になります。
- `telemetry`（デフォルトは `false`）は、各ベンダーのオプトアウト設定に対応します。`oma install`、`oma update`、`oma link` が設定を書き込みます。Claude では `DISABLE_TELEMETRY` と `CLAUDE_CODE_DISABLE_FEEDBACK_SURVEY`、Gemini と Qwen では `privacy.usageStatisticsEnabled`、Codex では `analytics.enabled` と `feedback.enabled`、Grok では `[features] telemetry`、Antigravity（agy）では `~/.gemini/antigravity-cli/settings.json` の `enableTelemetry` を使います。`telemetry: true` にすると、そのベンダーに対して oma が設定したオプトアウトを削除し、再びオプトインします。
- `vendor_auto_update` はデフォルトでは未設定で、その場合 oma は各ベンダーの更新設定を変更しません。`false` にすると、`oma install`、`oma update`、`oma link` が各ベンダー自身の更新オプトアウトを書き込みます。プロジェクトの設定には Claude の `env.DISABLE_AUTOUPDATER`、Codex の `check_for_update_on_startup`、Qwen の `general.enableAutoUpdate` を書きます。各 CLI のユーザー設定には、その CLI が設定ディレクトリを作成した後で、Grok の `[cli] auto_update`、Kiro の `app.disableAutoupdates`、opencode の `update`、Kilo の `autoupdate`、Kimi の `[upgrade] auto_install`、Copilot の `autoUpdate` を書きます。`true` は oma が書いたオプトアウトを取り除きます。Antigravity、Cursor、pi、Command Code、ZCode、Hermes には設定ファイルでのオプトアウトがないため、変更しません。
- `diagram` は廃止され、無視されます。`archify` と `stack-diagram` は、専用の CLI コマンドも設定セクションもなく、上流のエージェントスキルとして直接解決されるようになりました。[ダイアグラムエンジン](/docs/guide/diagram-engine)を参照してください。
- `video.hyperframes.check_interval_min` は、1 回の実行で使う HyperFrames ツールチェーンの最新バージョン確認を間引きます（`oma video compose`、`oma update`）。heygen-com/hyperframes のスキルは skills-CLI でインストールします。`oma-config.yaml` またはローカルの YAML オーバーレイで設定してください。
- `market`（`path|python|save_dir`）は、`oma market` が使うインストール済みの `last30days` エンジンを設定します。`managed|channel|check_interval_min` は非推奨で、無視されます。[市場調査](/docs/guide/market-research)を参照してください。
- 型付きランタイムスキーマは `providers`、`free`、`agents`、`models`、`vendors`、`session`、`docs` とスパースなスキルセクションを対象とします。配布テンプレートには `scm`、`memory`、`serena_reaper`、`mcp` など、利用側が所有するブロックも含まれます。これらのネストしたキーは各利用側が管理します。この一覧からキーの存在を推測せず、[設定リファレンス](/docs/guide/configuration-reference)と該当機能のガイドを参照してください。
- `oma-config.yaml` を直接編集しても問題ありません。`oma install` と `oma update` は正規表現レベルでフィールドを置き換え、管理対象でないユーザー編集済みのキー（カスタムの `agents:` オーバーライドや `session.quota_cap` など）を保持します。
- `oma update` は、配布テンプレートに定義されていて手元のファイルにないトップレベルキーを、テンプレートのデフォルト値とともに `# Added by oma update` マーカーの下へ追加します。すでに存在するキーは変更せず、既存の内容をバイト単位で保持します。意図的に削除したキーはテンプレートのデフォルト値で再び現れるため、オプトアウトする場合はキーを削除せず値を明示してください。
