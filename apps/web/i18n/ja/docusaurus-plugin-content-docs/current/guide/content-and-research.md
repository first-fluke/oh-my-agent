---
title: "ガイド：コンテンツとリサーチのワークフロー"
sidebar_label: 概要
description: PDF、HWP、Office の抽出、音声、学術リサーチと Web リサーチ、スライド、画像、動画、コード解説、ダイアグラム、市場調査、作業回顧、翻訳、アカデミックライティングに適した oh-my-agent の経路を、その前提条件とともに選びます。
---

# コンテンツとリサーチのワークフロー

まず必要な成果物を決め、それをレビューできる形で作る最小のコマンドまたはスキルを選びます。個別のガイドがある機能は「ガイド」列から参照できます。

| 必要なもの | 入口 | 前提条件 | 最初の結果 | ガイド |
|---|---|---|---|---|
| PDF を抽出する | `oma-pdf` スキル、または下記の `uvx opendataloader-pdf` コマンド | `uv`（`uvx` 用）、Java 11+、韓国語と英語のスキャンには Bun | Markdown、テキスト、JSON、または短い抽出レポート | [下記](#extract-pdf-content) |
| HWP、Word、Excel、PowerPoint を抽出する | `oma-hwp` スキルと `bunx kordoc@latest` | Bun | Markdown または構造化 JSON／チャンク | [下記](#extract-hwp-family-documents) |
| 音声を合成または文字起こしする | `/oma-voice`, `oma voice` | `127.0.0.1:17493` で動作する Voicebox アプリ、または `127.0.0.1:3900` の VoiceStudio | マニフェスト付きの音声、またはマニフェスト付きの `transcript.md` | [下記](#generate-speech-or-transcribe-audio) |
| 論文を探して検証する | `oma scholar` | なし。任意で `S2_API_KEY`、`OPENALEX_API_KEY` | 検索結果、取得したサイドカー、または lint レポート | [下記](#search-and-validate-scholarly-material) |
| Web を検索する、またはページを取得する | `oma-search` スキル、`oma search` | 任意で Chrome、Python の `curl_cffi`、`yt-dlp`、`gh`（`oma search doctor` で確認） | 標準出力の JSON | [CLI コマンド：search](../cli-interfaces/commands.md#search) |
| プレゼンテーションを作る | `oma-slide` スキルと `oma slide` | Chrome、または `OMA_CHROME_PATH` | 検証済み HTML スライドと任意のエクスポート | [下記](#slides-and-presentations) |
| 画像を生成する | `oma-image` スキル、`oma image generate` | `POLLINATIONS_API_KEY`、`codex login`、サインイン済みの `agy` のいずれか | `.agents/results/images/` 配下の画像と `manifest.json` | [画像生成](./image-generation.md) |
| ショート、解説、デモの動画を作る | `/video`、`oma video` | Node.js 22 以降、FFmpeg、その後 `oma video doctor --install` | `.agents/results/videos/` 配下の実行ディレクトリ。`oma video render` の後は MP4 | [動画生成](./video-generation.md) |
| 変更やトピックを 1 ページで解説する | `/explain`、`oma explain` | 変更モードには git、PR 参照には `gh` | `.agents/results/explain/` 配下の自己完結型 HTML | [コード解説](./code-explainer.md) |
| コードベースや Wiki のインタラクティブなナレッジグラフ | `/explain`（`understand-anything` 経路） | 質問には既存の `.ua/knowledge-graph.json`、プラグインのビルドには Bun（と Node.js 22 以降） | `.ua/` 配下のナレッジグラフ、オンボーディングガイド、diff オーバーレイ、または `127.0.0.1` のダッシュボード | [コード解説](./code-explainer.md#interactive-knowledge-graphs-understand-anything-route) |
| インタラクティブなアーキテクチャ図 | `/architecture`（構造図の経路） | Node.js 18 以降 | Mermaid ブロック。上流の `archify` スキルによる `.archify.html` も | [ダイアグラムエンジン](./diagram-engine.md) |
| ベンダーロゴ付きの技術スタックポスター | `/architecture`（スタック経路） | Python 3.9 以降、ロゴ取得のためのネットワーク | Mermaid ブロック。上流の stack-diagram スキルによる `.stack.html` も | [ダイアグラムエンジン](./diagram-engine.md#stack-posters-stack-diagram) |
| コミュニティの市場調査 | `oma-market` スキル、`oma market` | Python 3.12 以降 | `.agents/results/market/` 配下のブリーフ | [市場調査](./market-research.md) |
| エージェントの会話を要約する | `/recap`、`oma recap` | なし | CLI からは回顧の JSON、`/recap` からは日付付き Markdown 回顧 | [下記](#recap-agent-conversations) |
| プロダクトの文章をレビューまたは修正する | `/unslop` | `oma-unslop` スキル | 指摘、または修正した文章 | [文章レビュー](../core-concepts/workflows.md#unslop) |
| ローカライズ文を翻訳またはレビューする | `oma-translation` スキル | なし | 対象言語の文章、または証拠に基づくレビュー | [下記](#translate-or-review-localized-content) |
| アカデミックライティングを下書きまたは監査する | `oma-academic-writing` スキル | なし | 主張と証拠の対応表を含む下書き、改稿、または適合性レポート | [下記](#draft-or-audit-academic-writing) |

このページの `oma` コマンド名は登録済みの公開コマンドです。`uvx`、`bunx`、`bun` は所有するスキルが記載する外部変換ツールです。それ以外の[スキル](../getting-started/glossary.md#skill)は自然言語またはスラッシュコマンドの入口です。独立した `oma pdf`、`oma hwp`、`oma translation`、`oma academic-writing` コマンドはありません。

## PDF の内容を抽出する {#extract-pdf-content}

入力が PDF で、人、LLM、検索パイプラインが読める構造を必要とする場合は `oma-pdf` スキルを使います。スキルはテキストレイヤーを確認してから、標準かタグ付きの抽出を選び、スキャンなら OCR の経路を選びます。

小さなページ範囲を出力ファイルなしで確認するには、次を実行します。

```bash
uvx opendataloader-pdf "<input.pdf>" -f text --pages 1-3 --to-stdout -q
```

Markdown の抽出には次を使います。

```bash
OUT=".agents/results/pdf/<document>"
uvx opendataloader-pdf "<input.pdf>" --format markdown --output-dir "$OUT"
```

大きな文書では `--pages` で範囲を選びます。テキストレイヤーが読める場合は標準抽出を続けます。タグ付き構造があるものの読み順が悪い場合は `--use-struct-tree` で再試行します。表が壊れる場合は OCR に切り替える前に kordoc (`--ocr-mode off`)、`--table-method cluster` または `--markdown-with-html` を試してください。

Java や `uv` がなくても、テキスト PDF は kordoc で変換できます。見出しが一部失われたり、複数の段や囲みがあるページで文章の順序が乱れたりすることがあるため、可能なら Java の経路を使ってください。`--ocr-mode off` は外さないでください。OCR モデルのダウンロード後は、既定値が画像も読み取るため、1.5 秒が 100 秒になることがあります。

```bash
bunx kordoc@latest "<input.pdf>" -o "<output.md>" --table-format gfm --ocr-mode off
```

スキャンまたは画像ベースの PDF では、先に言語を確認します。kordoc はサーバーなしで韓国語と英語のスキャンを読み取ります。ほかの文字では意味のない文字列を出力しながら、正常終了します。韓国語の文章は単語間の空白が多く失われます。

```bash
bunx kordoc@latest "<input.pdf>" -o "<output.md>" --table-format gfm --ocr-mode on
```

ほかの文字の場合や、数式・画像の説明が必要な場合は、ハイブリッドサーバーを起動してからハイブリッドコンバーターを実行します。

```bash
# Terminal 1: leave this local server running while the conversion runs.
uvx --from "opendataloader-pdf[hybrid]" opendataloader-pdf-hybrid \
  --port 5002 --force-ocr --ocr-lang "ja,en"
```

2 つ目のターミナルで、出力ディレクトリを定義してコンバーターを実行します。

```bash
OUT=".agents/results/pdf/<document>"
uvx opendataloader-pdf --hybrid docling-fast --hybrid-mode full \
  "<input.pdf>" --format markdown --output-dir "$OUT"
```

成功した成果物は、選択した出力ディレクトリの Markdown またはテキストファイルです。ページ数と品質に関する注意も添えられます。暗号化された PDF には、ロックを解除したコピーまたはパスワードが必要です。大きなファイルではページ範囲と出力ディレクトリを分け、繰り返しの実行が同じベース名を上書きしないようにします。OCR の推測を原文の事実として扱わず、不確実または欠落した表を報告してください。

## HWP と Office の文書を抽出する {#extract-hwp-family-documents}

`.hwp`、`.hwpx`、`.hwpml`、`.docx`、`.xlsx`、`.pptx` ファイルには `oma-hwp` を使います。Bun 経由で `kordoc` を実行し、すべての表を GFM のパイプ表として書き出します。これらのファイルは読み取るだけで、作成や編集はしません。デッキにする PPTX は `oma-slide` が担当します。

```bash
OUT=".agents/results/hwp/<document>.md"
bunx kordoc@latest "<input.hwp>" -o "$OUT" --table-format gfm
```

バッチでは明示的な出力ディレクトリを使います。

```bash
bunx kordoc@latest "./incoming/*.hwpx" -d ".agents/results/hwp" --table-format gfm
```

デフォルトの出力は Markdown です。構造化 AST には `bunx kordoc@latest "<input.hwp>" --format json` を使い、検索向けのチャンクには `--format chunks` を使います。`--dedupe-headers`、`--keep-empty-cols`、`--inline-images` は一般的な表と画像のケースを制御します。別のスキルへ渡す前に、見出し、ネストまたは結合された表、リスト、画像、脚注、リンクを結果で確認してください。

`bun` と `bunx` は前提条件で、初回の実行時に約 400 MB をインストールします。出力が空なら、画像だけの内容である可能性があります。`--ocr-mode on` を付けて再実行してください。韓国語と英語の OCR が組み込まれており、初回だけ約 18 MB のモデルをダウンロードします。パスワードで保護された HWP 文書は、パスワードを `KORDOC_PASSWORD` で渡します。ロックされた Office ファイルは開けません。DRM で制限された資料は不完全なままになることがあります。PDF は `oma-pdf` に渡します。

## 音声を生成または文字起こしする {#generate-speech-or-transcribe-audio}

`oma voice` は、ローカルの Voicebox アプリまたは VoiceStudio バックエンドを使って、テキストを WAV ファイルに、音声ファイルを文字起こしにします。

```bash
oma voice say "The build is ready for review." --profile narrator --output-file done.wav
oma voice transcribe ~/Downloads/standup.m4a --output-file standup.md
```

エージェントでは `/oma-voice` が声を選び、必要なことを確認してから、これらのコマンドを実行します。

```text
/oma-voice "The build is ready for review."
/oma-voice --profile prof_warm_korean "다음 단계 진행 준비됐어요"
/oma-voice transcribe ~/Downloads/standup.m4a
```

音声の生成には音声プロファイルが必要ですが、文字起こしには不要です。長い文章は Voicebox が分割するため、50,000 文字まではそのまま送れます。音声ファイルは再生せずに生成され、読み上げられるのは通知だけです。文字起こしは30分までの音声を受け付けます。どちらのコマンドもマニフェストを書き出し、`--output-file` がなければ結果を `.agents/results/voice/` の下に置きます。オプションは [`oma voice`](../cli-interfaces/commands.md#voice) を参照してください。通知モードは通常 Voicebox Captures に残り、ローカル音声ファイルを書き出しません。

通知と新しい声の作成には、Voicebox のローカル MCP エンドポイント `http://127.0.0.1:17493/mcp` を使います。初回設定で Voicebox をエージェントに登録し、Voicebox デスクトップアプリが音声プロファイルを提供します。スキルは `tools/list` で実際の MCP ツール名を確認してから `voicebox_speak` と `voicebox_list_profiles` を使います。プロファイルがない場合は、Voicebox で作成するかエージェントに設計させます（声のクローンには本人の許可が必要です）。サーバーが利用できない場合は、再試行の前にローカルのヘルスエンドポイントを確認して Voicebox を再起動してください。

代わりに [VoiceStudio](https://github.com/debpalash/VoiceStudio) を使う場合は、`.agents/oma-config.yaml` の `voice.backend` を `voicestudio` に設定します。`auto` のままにすると、Voicebox が起動していないときに VoiceStudio を使います。スキルは upstream の `voicestudio` スキルを読み込み、VoiceStudio のプロファイル ID を使い、声のクローンや設計、モデルのダウンロードの前に確認します。`oma video` のナレーションも同じ設定に従います。

## 学術資料を検索して検証する {#search-and-validate-scholarly-material}

Knows のサイドカーと論文メタデータには `oma scholar` CLI を使います。`search` と `resolve` は発見操作、`get` はレコードまたは選択したセクションの取得、`lint` は共有前のゲートです。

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

`search` は Knows と OpenAlex を同時に検索し、OpenAlex に結果がないときは Semantic Scholar にも問い合わせます。`--section` では `statements`、`evidence`、`relations`、`artifacts`、`citation` を要求できます。ローカル構築中にレコード間の参照が切れていることが予想される場合は `--lenient` を使い、厳格な CI ゲートには `--fail-on-warning` を使います。検索結果または取得したサイドカーは発見の証拠であり、論文がすべての結論を支持するという主張ではありません。エージェントでサイドカーを生成または修正し、共有前に `oma scholar lint` を実行します。`cite` は DOI または `arXiv:<id>` の参考文献を、その DOI 登録機関のレコードから BibTeX、APA、IEEE（`--style`）で出力します。レコードにない項目は省きます。

リモートサービスがタイムアウトした場合は、より広いクエリで再試行するか、CLI のフォールバックを許可します。`--always-fallback` を付けると、OpenAlex に結果がある場合でも Semantic Scholar に問い合わせます。Semantic Scholar の 429 は匿名プールの上限である可能性があるため、後で再試行するか `S2_API_KEY` を設定します。キーがない場合、OpenAlex の検索は 1 日約 100 回で、同じ IP アドレスの利用者全員で共有します。無料の `OPENALEX_API_KEY` があれば自分専用の 1,000 回になります。サイドカーで `provenance` の enum エラーが出た場合は `tool`、`person`、`org` のいずれかを使います。`relation-density` の警告が残る場合は、ソースが支持する場所にだけ対応する証拠関係を追加します。

## スライドとプレゼンテーション {#slides-and-presentations}

固定ステージのプレゼンテーションには `oma-slide` を使います。作成スキルは 1920×1080 の HTML フラグメントを書き込み、CLI がジオメトリを検証してデッキをバンドルし、エクスポートします。

```bash
DECK_DIR=".agents/results/slides/<session-id>"
oma slide create --output-dir "$DECK_DIR"
# author slide-01.html and meta.json in "$DECK_DIR"
oma slide validate --workspace "$DECK_DIR" --output json
oma slide preview --workspace "$DECK_DIR"
oma slide bundle --workspace "$DECK_DIR"
```

検証後にだけエクスポートします。

```bash
oma slide export pdf --workspace "$DECK_DIR" --output-file "$DECK_DIR/out/deck.pdf"
oma slide export png --workspace "$DECK_DIR" --output-dir "$DECK_DIR/out/png" --resolution 1080p
oma slide export pptx --workspace "$DECK_DIR" --output-file "$DECK_DIR/out/deck.pptx"
```

1 枚だけ確認するには `--slide <file>` を使い、別のプロセスが結果を必要とする JSON 出力には `--report-file <path>` を使います。`slide import pptx <file>` はインポートワークフローを開始し、`slide asset fetch-video <url>` は動画アセットをダウンロードします。`slide style list|preview|get <slug>` はスタイルを確認します。検証とエクスポートには Chrome／puppeteer が必要です。実行ファイルを検出できない場合は `OMA_CHROME_PATH` を設定します。3 回の自動修正で検証が収束しない場合は、表示されたジオメトリの問題を使って該当フラグメントを編集します。

PPTX では、各スライドの画像の上にテキストボックスとして文字が置かれるため、文字を編集できます。テキストボックスにするとスライドと見た目が変わる文字は、画像に残ります。回転した文字、切れた文字、隠れた文字、影・両端揃え・グラデーションの付いた文字、右から左に書く文字、SVG・canvas・CSS の `content` にある文字がこれに当たります。図形、グラフ、リストの記号は常に画像の一部です。エクスポートは、編集できるテキストの数、画像に残ったテキストの数、使われているフォントを表示します。これらのフォントがないコンピューターでは別のフォントで表示されるため、行が長くなったり、別の位置で改行されたりします。そのコンピューターにフォントをインストールするか、すべての文字を画像に残す `--pictures-only` でエクスポートしてください。

### 編集可能な PowerPoint（native-pptx ルート） {#editable-powerpoint-native-pptx-route}

成果物が編集可能な PowerPoint ファイルでなければならないとき、`oma-slide` は `native-pptx` ルートに切り替えます。同じルートは、既存の PPTX のデザインを保ったまま記入または編集すること、PDF、DOCX、XLSX、URL をデッキにすること、再利用できるブランド、スタイル、レイアウト、デッキテンプレートを作ること、ナレーション付きの PPTX または MP4 を出力することも扱います。Web、アニメーション、Canva のデッキは、上の HTML ルートのままです。

このルートは、上流の [ppt-master](https://github.com/hugohe3/ppt-master) スキル（MIT、Hugo He）を変更せずに実行します。`oma-slide` は、ランタイムにインストール済みのコピーを使います。なければ、その作業のために [OMA が確認したバージョン](../core-concepts/skills.md#skills-from-other-repositories)を読み込みます。

ppt-master は SVG ページを作成し、ネイティブの DrawingML 図形、テキストボックス、チャート、表を書き出します。PPTX は、`.agents/results/slides/<session-id>/` 配下のプロジェクトの `exports/` フォルダーに置かれます。Python スクリプトには、スキルの `requirements.txt` にあるパッケージが必要です。`oma-slide` は、それらを `uv` の仮想環境へインストールする前に確認します。断った場合は、代わりに HTML ルートを提案します。このルートの AI 画像は `oma-image` で生成します。残りの流れは、ppt-master 自身のゲートと確認画面が決めます。

## エージェントの会話を回顧する {#recap-agent-conversations}

証拠に基づく作業サマリーには `/recap` を使います（またはエージェントに回顧を依頼します）。履歴の収集には `oma recap` が実行されます。カレンダー日とローリング期間は別の入力です。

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

これらのコマンドは収集した履歴を出力します（デフォルトはターミナルのテキスト、`--json` で JSON、`--mermaid` で Mermaid のガントチャート）。`--graph` は代わりにブラウザーでインタラクティブなグラフを開きます。CLI 自体はファイルを書き込みません。`/recap` は Markdown の回顧を `.agents/results/recap/` に保存します。通常、日次回顧なら `{date}.md`、期間なら `{start-date}~{end-date}.md` です。回顧は作業内容でグループ化し、依頼済み・進行中の作業を完了済みと区別し、ツール履歴の不足を記録します。より狭いレポートが必要なら `--top` または `--sort` を使います。CLI が使えない場合は、スキルが記載された Claude 履歴のフォールバックを使えますが、ソースのカバレッジが減ることを報告してください。

`oma retro` は git ベースのエンジニアリング回顧に使います。会話回顧とは別の問いに答え、`--compare` で隣接する期間を比較できます。

## ローカライズ文を翻訳またはレビューする {#translate-or-review-localized-content}

UI 文字列、ドキュメント、レポート、マーケティング文、アカデミックライティングには `oma-translation` を使います。自然言語または `/oma-translation` スキルの入口で呼び出します。公開された `oma translation` コマンドはありません。

ソース、対象ロケール、コンテンツ種別、翻訳・レビュー・ソース差分同期のどれかをスキルに渡します。利用できる言語プロファイルから 1 つを読み込み、プレースホルダー、リンク、Markdown 構造、保護構文を保持します。プロジェクトの同じディレクトリの翻訳と用語集にも従います。長い文書やレビューには翻訳ルーブリックを適用します。対象プロファイルがない場合は共有ルールを使い、その制限を 1 回報告します。

ドキュメントでは、アンカーとコマンド例が確定した英語ページを翻訳します。CLI 名、フラグ、パス、環境変数、コードブロックは正確に保ち、周囲の説明を翻訳して、対象ページの構造を英語と比較します。ソースの意味が曖昧なら、勝手に推測せずフラグを立ててください。

## アカデミックライティングを下書きまたは監査する {#draft-or-audit-academic-writing}

エッセイ、レポート、文献レビュー、分析、エグゼクティブサマリー、結論、改稿には `oma-academic-writing` を使い、提出する言語で書きます。モードを 1 つ選び、ルーブリックまたはソースの制約を指定します。

```text
Draft a literature review in draft mode from these sources. Include a Claim-Evidence Map.
Revise this section in revise mode against the quoted rubric below.
Review this draft in review mode and return the compliance report with recommended fixes.
```

`draft` は文章、執筆ノート、主張と証拠の対応表を返します。`revise` は原文と改稿ブロックに加えて具体的な変更を返します。`review` は文構造、動詞、ヘッジ、具体性、アンチ AI パターン、段落の明瞭さ、リズム、主張と証拠の整合について PASS／FAIL の所見を返します。スキルは改稿またはレビューで既存の下書きを全文読み、根拠のない主張を弱めるか削除し、提出に使う言語で書きます。

下書き前のソース発見とサイドカーの証拠には `oma scholar` を使います。引用またはルーブリックがない場合は主張を保留と記録するか、不足する制約を尋ねてください。空白を架空のソースで埋めてはいけません。役に立つ完了成果物は、一般的に「洗練」しただけで追跡できない文章ではなく、証拠マップまたは監査レポートを伴う文章です。

## 復旧チェックリスト

| 症状 | 次の操作 |
|---|---|
| 出力が空、または構造が壊れている | 入力種別を確認し、PDF ではタグ付き、表、OCR のモードを選びます。HWP と Office のファイルでは Bun を確認し、画像だけのページは `--ocr-mode on` で再実行します。 |
| ローカルスキルが接続できない | 内容の依頼を変える前に、所有するローカルサービスまたは CLI（`Voicebox`、`Chrome`、`uvx`、`bunx`）を確認します。 |
| リサーチ結果が薄い | クエリを広げ、フォールバック／ソースの状態を確認し、不確実性をレポートに残します。 |
| スライドのエクスポートが失敗する | `oma slide validate --workspace <dir> --output json` を実行し、ジオメトリまたはフォントの所見を修正してからエクスポートします。 |
| 回顧が完了を過大評価する | 受領記録と成果物を再確認します。プロンプトやツール呼び出しだけでは完了の証拠になりません。 |
| 翻訳でコード構文が変わった | 保護された名前を復元し、構造チェックを再実行してから文章をレビューします。 |
| アカデミック文章に根拠のない主張がある | 主張を削除またはヘッジし、scholar の経路で証拠を加えて主張と証拠の対応表を再実行します。 |

## 次のステップ

- [画像生成](./image-generation.md)、[動画生成](./video-generation.md)、[コード解説](./code-explainer.md)、[ダイアグラムエンジン](./diagram-engine.md)、[市場調査](./market-research.md)：上の表にある機能のガイド
- [CLI コマンド](../cli-interfaces/commands.md)と [CLI オプション](../cli-interfaces/options.md)：登録済み CLI の完全なパスとオプションの別名
- [設定リファレンス](./configuration-reference.md)：`pdf`、`hwp`、`voice`、`scholar` の設定セクション
