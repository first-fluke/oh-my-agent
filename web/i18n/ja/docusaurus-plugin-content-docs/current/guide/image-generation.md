---
title: "ガイド：画像生成"
sidebar_label: 画像生成
description: oh-my-agentで画像を生成するための完全ガイドです。Codex、Pollinations、Gemini Code Assist経由のAntigravityによるマルチベンダーディスパッチ、リファレンス画像、画像の編集、コストガードレール、出力レイアウト、トラブルシューティング、共有呼び出しパターンを扱います。
---

# 画像生成

`oma-image`はoh-my-agentのマルチベンダー画像ルーターです。自然言語のプロンプトから画像を生成し、手元の画像の一か所を変更し、認証済みのベンダーCLIへディスパッチして、実行の監査や再実行に必要な入力とプロバイダーの選択を出力の隣にマニフェストとして書き出します。ライブプロバイダーの出力は変わる場合があります。

このスキルは、「generate an image」「create an image」「make a picture」「draw me …」「image of …」などのフレーズ、ベンダー名（`gpt-image`、`nano-banana`、`pollinations`）、または別のスキルが副作用として画像を必要とする場合（ヒーローショット、サムネイル、商品写真）にアクティベートされます。

> **TL;DR** 次のいずれか1つが必要です：`POLLINATIONS_API_KEY`（画像の料金はpollen残高から支払い）、`codex login`（ChatGPTプランを使用）、またはサインイン済みの`agy`。`oma image doctor`を実行してから、`oma image generate "<prompt>"`を実行します。画像と`manifest.json`は`.agents/results/images/{timestamp}-{shortid}/`に保存されます。

---

## 使うタイミング

- 画像、イラスト、商品写真、コンセプトアート、ヒーローまたはランディング向けビジュアルを生成する
- 同じプロンプトを複数モデルで横並びに比較する（`--vendor all`）
- 既存画像の一か所を変更する（[`oma image edit`](#editing-a-picture)）
- omaスキルをロードする任意のランタイム（Claude Code、Codex CLI、Antigravity、Cursorなど）の中でアセットを作成する
- 別のスキル（design、marketing、docs）から共有インフラとして画像パイプラインを呼び出す

## 使わないタイミング

- マスク、切り抜き、合成、または他のすべてのピクセルをそのまま残す必要がある変更（画像エディターを使う）
- 動画や音声を生成する（スコープ外）
- 構造化データからインラインSVGまたはベクターを合成する（テンプレートスキルを使う）
- 単純なリサイズまたは形式変換を行う（生成パイプラインではなく画像ライブラリを使う）

---

## ベンダーの概要

このスキルはCLIファーストです。ベンダーのネイティブCLIが画像のrawバイトを返せる場合は、直接APIキーを使うよりサブプロセス経路を優先します。

| ベンダー | 戦略 | モデル | トリガー | コスト |
|---|---|---|---|---|
| `pollinations` | Direct HTTP | `flux`（デフォルト）、`zimage`、`klein`、`kontext`。購入したpollenのみ：`gptimage`、`gptimage-large`、`qwen-image`、`wan-image`、`gpt-image-2` | `POLLINATIONS_API_KEY`を設定（無料登録：[https://enter.pollinations.ai](https://enter.pollinations.ai)） | pollen残高から支払い（1 pollen = 1ドル）。1枚あたり`flux`は0.002、`zimage`は0.004、その他は約0.005〜0.04 |
| `codex` | `codex exec`経由のCLIファースト（ChatGPT OAuth） | モデルはCodexが内部で選択 | `codex login`（APIキー不要） | ChatGPTプランの利用上限に含まれる。FreeプランではCodexで画像を生成できない |
| `antigravity` | Gemini Code Assistサブスクリプション上の`agy` CLI | モデルは`agy`が内部で選択 | `agy`をインストールしてサインイン | Code Assist経由の画像ごとの追加料金なし |

`--vendor`による実行ベンダーの選び方：

| `--vendor` | 実行されるベンダー | 出力フォルダー | 終了コード5になる条件 |
|---|---|---|---|
| `auto`（デフォルト） | `codex`、`antigravity`、`pollinations`の順で最初に使えるベンダー。失敗したときだけ次のベンダー | `{timestamp}-{shortid}/` | 正常なベンダーが1つもない |
| `all` | 有効なすべてのベンダー | 2つ以上実行された場合は`{timestamp}-{shortid}-compare/` | 要求したベンダーのいずれかが正常でない |
| `codex`、`pollinations`、`antigravity` | 指定したベンダー | `{timestamp}-{shortid}/` | そのベンダーが正常でない |

組み込みのベンダーモードは`auto`です。1つのベンダーが画像を作成し、そのベンダーが失敗したとき（たとえば`agy`にサインインしていない場合）だけ次のベンダーに進みます。ベンダーを比較するには`--vendor all`を使います。常に同じベンダーを使うには、`.agents/oma-config.yaml`で`image.default_vendor`を設定します。Pollinationsのキーは無料ですが、画像の料金は1枚ごとにpollen残高から支払われます。CodexとAntigravityにはそれぞれのサインインが必要です。有料の見積もりにはコスト確認ガードレールが適用されます。

---

## クイックスタート

最初に生成する前に、どのプロバイダーを利用できるか確認し、対応する方法のいずれかで認証します。`oma image doctor`は、各プロバイダーでできること（リファレンス画像、サイズ、モデルの選択）と画像1枚の料金も表示します。`--output json`では、各プロバイダーに`health`と並んで`capabilities`と`cost`のフィールドがあります。

```bash
oma image doctor

# Pollinations: create a free account and export its key.
export POLLINATIONS_API_KEY="<pollinations-key>"

# Or authenticate an alternative provider instead.
codex login
# Sign in to Gemini Code Assist for `agy` when using --vendor antigravity.
```

```bash
# Uses the first ready vendor: codex, antigravity, then pollinations.
oma image generate "minimalist sunrise over mountains"

# Choose the vendor yourself.
oma image generate "minimalist sunrise over mountains" --vendor pollinations

# Run all configured vendors; every selected vendor must be healthy or the command stops.
oma image generate "cat astronaut" --vendor all

# Specific vendor + size + count, skip cost prompt
oma image generate "logo concept" --vendor codex --size 1024x1024 -n 3 -y

# Cost estimate without spending
oma image generate "test prompt" --dry-run

# List registered vendors and their default model (supported models: oma image doctor)
oma image vendor list
```

テキストモードの実行が成功すると、次のような進捗が表示されます（パスは例です）。

```text
[oma image] using: pollinations
[oma image] pollinations generating... 5s
[oma image] pollinations ok (7.4s) -> /path/to/project/.agents/results/images/20261014-101500-ab12cd/pollinations-flux-ab12cd.jpg
[oma image] manifest: /path/to/project/.agents/results/images/20261014-101500-ab12cd/manifest.json
```

---

## スキルとして使う

`oma-image`は自然言語で自動アクティベートされるスキルですが、明示的に呼び出すこともできます。エントリーポイントは3つあります。

### 1. 自然言語（自動アクティベーション）

omaスキルをロードする任意のランタイム（Claude Code、Codex CLI、Antigravity、Cursorなど）で、画像を説明するだけで構いません。「generate an image」「make a picture」「draw me …」「image of …」などのフレーズでスキルがアクティベートされます。説明文でスキルを照合するランタイムでは、「concept art」や「hero shot」のような依頼でも選ばれる場合があります。

CLIフラグを覚える必要はありません。自然な言葉で伝えると、スキルが適切なオプションへ変換します。

| ユーザーの発話 | スキルが推測するフラグ |
|---|---|
| 「Codex を使う」 / 「flux を使う」 | `--vendor codex` / `--vendor pollinations` |
| 「ベンダー間で比較」 / 「並べて比較」 | `--vendor all` |
| 「縦長」 / 「横長」 / 「1024×1536」 | `--size 1024x1536` / `--size 1536x1024` |
| 「高品質」 / 「下書き」 | `--quality high` / `--quality low` |
| 「3 種類のバリエーション」 / 「3 つ」 | `-n 3` |
| 「./hero に保存」 / 「docs/assets に出力」 | `--output-dir <dir>` |
| 添付画像 + 「同じカワウソを夜の場面で」 | `-r <attached path>` |
| 添付画像 + 「看板を OPEN に変えて」 | `oma image edit <attached path>` |
| 「コストだけ見積もる」 / 「dry run」 | `--dry-run` |

例：

> 「ランディングページのヒーロー用に、山々の上に昇るミニマルな朝日を、横長・高品質で生成して。」
> 「セラミックマグの商品写真をすべてのベンダーで比較して。各3バリエーション。」
> 「この写真のカワウソを使って、Codexでドラマチックな夜の場面を作って。」（リファレンス画像を添付）

エージェントは[ブリーフを解決](#clarification-protocol)し、不足をデフォルトで補ってから、推測したフラグで`oma image generate`を呼び出します。正確なフラグ値を指定したい場合はスラッシュコマンドを使います。

### 2. 明示的なスラッシュコマンド

```text
/oma-image a red apple on white background
/oma-image --vendor all --size 1536x1024 jeju coastline at sunset
/oma-image -n 3 --quality high --output-dir ./hero "minimalist dashboard hero illustration"
```

`--vendor`、`-n`、`--size`、`-r`、`--dry-run`、`…`を含むすべてのCLIフラグがスラッシュコマンドで機能し、同じ`oma image generate`パイプラインへ転送されます。

### 3. 別のスキルから（共有インフラ）

別のスキル（design、marketing、docs）は、JSON出力で共有インフラとしてパイプラインを呼び出します。

```bash
oma image generate "<prompt>" --output json
```

`--output json`では、標準出力は1つのJSONオブジェクト`{exitCode, manifestPath, runs}`です。`runs`の各エントリーには、ベンダー、ステータス、出力ファイルが含まれます。完全な記録は`manifestPath`を読んでください。`--dry-run`はプランの前にテキストヘッダー`[oma image] dry-run plan:`を出力するため、解析する際はその行を読み飛ばします。

---

## CLIリファレンス

```bash
oma image generate "<prompt>"
  [--vendor auto|codex|pollinations|antigravity|all]
  [-n 1..5]
  [--size WxH|auto]
  [--quality low|medium|high|auto]
  [--output-dir <dir>] [--allow-external-output]
  [-r <path>]...
  [--timeout <duration>] [-y] [--no-prompt-in-manifest]
  [--dry-run] [--output text|json]

oma image edit <picture> "<what to change>"
  [--vendor auto|codex|antigravity]
  [--output-dir <dir>] [--allow-external-output]
  [--timeout <duration>] [-y] [--no-prompt-in-manifest]
  [--dry-run] [--output text|json]

oma image doctor
oma image vendor list
```

### 主なフラグ

| フラグ | 用途 |
|---|---|
| `--vendor <name>` | `auto`、`pollinations`、`codex`、`antigravity`、`all`のいずれか。`all`では、要求したすべてのベンダーが正常である必要があります（strict）。デフォルトは`image.default_vendor`、未設定なら`auto`です。 |
| `-n, --count <n>` | ベンダーごとの画像枚数。1〜5（実時間の上限）。デフォルトは1です。 |
| `--size <size>` | `WxH`（各辺は16〜3840の16の倍数、アスペクト比は1:3〜3:1。例：`512x512`、`1024x1024`、`1024x1536`、`1536x1024`）または`auto`。デフォルトは`1024x1024`です。 |
| `--quality <level>` | `low`、`medium`、`high`、`auto`（デフォルト）のいずれか。 |
| `--output-dir <dir>` | 出力ディレクトリ。ファイルはこのディレクトリへ直接保存されます。デフォルトは`.agents/results/images/{timestamp}-{shortid}/`です。`$PWD`外のパスには`--allow-external-output`が必要です。 |
| `--allow-external-output` | `$PWD`外の出力ディレクトリを許可します。 |
| `--model <name>` | `pollinations`ベンダーのモデル（例：`--vendor pollinations --model zimage`）。`codex`と`antigravity`は自分でモデルを選ぶため無視します。 |
| `-r, --reference <path>` | リファレンス画像（PNG/JPEG/GIF/WebP、各5MB以下）。繰り返し指定またはカンマ区切りで指定できます。`codex`は最大5枚、`antigravity`は最大3枚で、`pollinations`は受け付けません。 |
| `-y, --yes` | `$0.20`以上と見積もられる実行で、コスト確認プロンプトをスキップします。`OMA_IMAGE_YES=1`でも指定できます。 |
| `--no-prompt-in-manifest` | `manifest.json`にプロンプトの生テキストではなくSHA-256を保存します。 |
| `--dry-run` | 実費を発生させず、計画とコスト見積もりを表示します。 |
| `--output text\|json` | CLIの出力形式。JSONは他のスキルとの統合インターフェースです。 |
| `--timeout <duration>` | 画像ごとのタイムアウトです。デフォルトは180秒です。 |

---

## リファレンス画像

スタイル、被写体の同一性、構図を指定するために、リファレンス画像を添付できます。名前で指定したプロバイダーが受け付ける枚数が足りない、またはまったく受け付けない場合は、終了コード4で拒否されます。`--vendor auto`はそのプロバイダーを除外します。

```bash
oma image generate -r ~/Downloads/otter.jpeg "same otter in dramatic lighting" --vendor codex
oma image generate -r a.png -r b.png "blend these styles" --vendor antigravity
oma image generate -r a.png,b.png "blend these styles" --vendor antigravity
```

| ベンダー | リファレンス対応 | 方法 |
|---|---|---|
| `codex` | 最大5枚 | `codex exec`に`-i <path>`を渡す |
| `antigravity` | 最大3枚 | リファレンスを実行ごとのディレクトリにコピーし、`agy`にアクセス権を付与する |
| `pollinations` | 非対応 | 終了コード4で拒否（URLホスティングが必要） |

### 添付画像の保存場所

- **Claude Code**：`~/.claude/image-cache/<session>/N.png`。システムメッセージに`[Image: source: <path>]`として表示されます。セッション単位の場所なので、後で再利用する場合は永続的な場所へコピーします。
- **Antigravity**：ワークスペースのアップロードディレクトリ（IDEに正確なパスが表示されます）
- **ホストとしてのCodex CLI**：明示的に渡す必要があります。会話内の添付ファイルは転送されません。

ユーザーが画像を添付し、それを基に新しい画像を依頼した場合、呼び出し元のエージェントは散文で説明せず、`--reference <path>`で転送しなければなりません。画像そのものを変えたい場合は、そのパスを`oma image edit`に渡します。ローカルCLIが`--reference`に対応していない場合は、`oma update`を実行して再試行します。

---

## 画像を編集する {#editing-a-picture}

`oma image edit` は手元の画像の一か所を変更します。`codex` と `antigravity` が対応しています。`pollinations` は対応しておらず、何も実行される前に終了コード 4 で拒否されます。

```bash
oma image edit cup.png "make only the background light gray, keep the cup" --output-dir out
oma image edit banner.png "change 40% to 60%" --vendor antigravity
```

結果は `<name>-edit.<ext>`（次からは `-edit-2` など）として `manifest.json` とともに保存されます。元の画像と既にあるファイルはそのまま残ります。コマンドは結果と元画像のサイズと形式、そして指定した変更以外に異なる点を表示します。`--output json` では `source`、`result`、`differences` の各フィールドです。

ベンダーは渡された画像をもとに画像全体を描き直します。描画したポスターと静物写真での試験では、レイアウト、物、文字は保たれ、色と細かな粒状感はわずかに変化しました。サイズと形式はベンダーが決めます。Codex は約 1.6 メガピクセルの PNG、Antigravity は約 1 メガピクセルの JPEG を返したため、大きな写真は小さくなって戻ります。顔や、一度に複数の変更は試していません。結果を使う前に2枚を見比べてください。

`--vendor auto` は `codex`、次に `antigravity` を使います。編集は1つのベンダーが行うため、`--vendor all` は拒否されます。既定のベンダーが `all` の場合、`edit` は `auto` と同じように動きます。その他のオプションは `generate` と同じです。

---

## 出力レイアウト

デフォルトでは、各実行は`.agents/results/images/`の下にタイムスタンプとハッシュの接尾辞を付けたフォルダーを作って書き出します。`--output-dir`を指定すると、ファイルはそのディレクトリへ直接保存されます。

```text
.agents/results/images/
├── 20260424-143052-ab12cd/                 # one vendor ran
│   ├── pollinations-flux-ab12cd.jpg        # -1, -2, ... suffixes when -n > 1
│   └── manifest.json
└── 20260424-143122-7z9kqw-compare/         # --vendor all
    ├── codex-7z9kqw.png                    # no model segment: Codex picks the model
    ├── pollinations-flux-7z9kqw.jpg
    ├── antigravity-7z9kqw.jpg              # no model segment: agy picks the model
    └── manifest.json
```

`manifest.json`にはベンダー、モデル、プロンプト（またはそのSHA-256）、サイズ、品質、コストが記録されるため、リクエストを監査して再実行できます。ライブプロバイダーが返すピクセルを同一にするものではありません。Pollinations の場合は、各画像のシードも記録します。実行で置き換えることはありません。Web アプリの `public/` のように、すでに `manifest.json` があるフォルダーでは `manifest-2.json`、`manifest-3.json` のように書き出し、そのパスを表示します。

---

## コスト、安全性、キャンセル

1. **コストガードレール：** `$0.20`以上と見積もられる実行では確認を求めます。対話型ターミナルがない場合は、`--yes`を案内するメッセージとともに終了コード1で終了します。`-y`または`OMA_IMAGE_YES=1`で省略できます。`auto`では、どのベンダーが画像を作ることになるか決まっていないため、使えるベンダーのうち最も高いものの料金で見積もります。
2. **パスの安全性：** `$PWD`外の出力パスには、予期しない書き込みを防ぐため`--allow-external-output`が必要です。
3. **キャンセル可能：** `Ctrl+C`（SIGINT/SIGTERM）で、実行中のすべてのプロバイダー呼び出しとオーケストレーターを中止します。
4. **安定した実行記録**：画像の隣には必ずマニフェストを書き出し、既存のファイルは上書きしません。
5. **最大`n` = 5：** クォータではなく、経過時間の上限です。
6. **終了コード：** `oma search fetch`と同じです。`0`はok、`1`はgeneral、`2`はsafety、`3`はnot-found、`4`はinvalid-input、`5`はauth-required、`6`はtimeoutです。

---

## エージェントがブリーフを解決する方法 {#clarification-protocol}

エージェントはユーザーの発言をそのまま使い、不足している設定、スタイル、ライティング、アスペクト比は妥当なクリエイティブのデフォルトで補います。質問するのは、欠けている選択が結果を大きく変える場合だけです。生成を依頼された後は、拡張したプロンプトの承認を待って止まることはありません。明示された言い回し、画像内のテキスト、リファレンスの意図は指定どおりに保ちます。

| ユーザーの発話 | 結果 |
|---|---|
| 「赤いリンゴ」 | すぐに生成します。設定、スタイル、ライティング、サイズはエージェントが補います |
| 「赤いリンゴをフラットなベクターアイコンで、512x512」 | 指定したスタイルとサイズをそのまま使います |
| 「ホームページ用に何か」 | 結果が変わるため、被写体について1つだけ質問します |

プロバイダーへ実際に送信された内容は、`manifest.json`の`prompt`フィールドで確認できます（`--no-prompt-in-manifest`を指定した場合はSHA-256として保存されます）。

---

## 設定

- **プロジェクト設定：** `.agents/oma-config.yaml`の`image:`セクション。同梱デフォルトはCLI側にあるため、変更するキーだけを書きます。
- **環境変数：**
  - `OMA_IMAGE_DEFAULT_VENDOR`：プロジェクト設定の`image.default_vendor`を上書きします。`--vendor`は両方より優先されます
  - `OMA_IMAGE_DEFAULT_OUT`：デフォルト出力ディレクトリを上書きします
  - `OMA_IMAGE_YES`：`1`でコスト確認をバイパスします
  - `POLLINATIONS_API_KEY`：pollinationsベンダーで必須です（無料登録）

---

## トラブルシューティング

| 症状 | 想定原因 | 対処 |
|---|---|---|
| 終了コード`5`（auth-required） | 選択したベンダーが認証されていない | `oma image doctor`でログインが必要なベンダーを確認します。その後、`codex login`、`agy`へのサインイン、または`POLLINATIONS_API_KEY`の設定を行います。 |
| `--reference`で終了コード`4` | プロバイダーが受け付ける枚数を超えている（`pollinations`は0枚）、またはファイルが大きすぎるか形式が正しくない | 画像を減らすか、`--vendor codex`に切り替えます。各リファレンスは5MB以下で、PNG/JPEG/GIF/WebPである必要があります。 |
| `--reference`が認識されない | ローカルCLIが古い | `oma update`を実行して再試行します。散文による説明にフォールバックしないでください。 |
| コスト確認が自動化を止める | 実行見積もりが`$0.20`以上 | `-y`を渡すか`OMA_IMAGE_YES=1`を設定します。より安いベンダーを使う方法もあります。`pollinations`の`flux`は1枚0.002 pollenです。 |
| `--vendor all`がすぐに中止される | 要求したベンダーの1つが正常でない（strictモード） | 不足しているベンダーをインストールまたはサインインするか、特定の`--vendor`を選択します。 |
| 出力が予期しないディレクトリに書き込まれる | デフォルトが`.agents/results/images/{timestamp}-{shortid}/`である | `--output-dir <dir>`を渡します。`$PWD`外のパスには`--allow-external-output`が必要です。 |
| `--out path "…" is outside $PWD. Use --allow-external-out to override.`（終了コード1） | `--output-dir`がプロジェクトの外を指している | `--allow-external-output`を付けて再実行するか（メッセージには古いフラグ名が表示されたままです）、プロジェクト内のディレクトリを選びます。 |
| 複数のベンダーが実行され、フォルダー名が`-compare`で終わる | `--vendor all`を指定したか、`all`がデフォルトベンダーに設定されている | 1つのベンダーだけを実行するには`--vendor`を1つ渡します。 |
| Antigravityがヘルスチェック後に失敗する | `agy --version`はインストールを証明するだけで、サインインは確認しない | Gemini Code Assistにサインインしてから、`oma image doctor`と`--vendor antigravity`で再試行します。 |

---

## 次のステップ

- [動画生成](./video-generation.md)：`oma-video`は`oma-image`をビジュアルプロバイダーとして再利用します
- [コンテンツとリサーチのワークフロー](./content-and-research.md)：その他のコンテンツ機能とその前提条件
- [スキル](../core-concepts/skills.md)：`oma-image`を動かす2層スキルアーキテクチャ
- [CLIコマンド：image](../cli-interfaces/commands.md#image)：`oma image`コマンドの完全なリファレンス
- [CLIオプション](../cli-interfaces/options.md)：グローバルオプションの一覧
