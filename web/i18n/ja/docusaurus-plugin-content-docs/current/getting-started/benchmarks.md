---
title: ベンチマーク
sidebar_label: ベンチマーク
description: コードに関する 883 問に対する oma-code、Serena、Gortex の正答数・時間・メモリ比較と、5 つの Claude Code ハーネスによる MVP 構築試行の結果。
---

# ベンチマーク

5つの Claude Code ハーネスが、同一の生プロンプトから子ども向け3Dクリエイティブラーニングプラットフォームの MVP を構築しました。結果は5軸ルーブリック（機能、仕様、ビジュアル、エンジニアリング、効率）で採点しています。

**これは試行であり、順位付けではありません。** 表に載っているのは各ハーネス1ビルドで、ビルドし直せばどのスコアも変わり得ます。oh-my-agent が素の Claude Code より良い結果を出すかどうかは、まだ計測していません。

> 実行条件: `claude-opus-4-6`、effort `max`、`--max-budget-usd 20`、`--no-session-persistence`、`--setting-sources project,local`。ユーザーがログイン済みの `claude` CLI で OAuth を使い、`ANTHROPIC_API_KEY` は使いません。


---

## 比較したハーネス

| ハーネス | 仕組み |
|---|---|
| `vanilla` | プラグインやスキルを使わない素の Claude Code（ベースライン） |
| `oma` | `oh-my-agent` のソースを配置（`.agents/` + `.claude/`） |
| `omc` | `--plugin-dir` で `oh-my-claudecode` を使用 |
| `ecc` | `everything-claude-code` を `~/.claude/` にインストール |
| `superpowers` | `--plugin-dir` で `superpowers` を使用 |


---

## スコア

| ハーネス | **合計** | Func/35 | Spec/15 | Visual/20 | Eng/20 | Eff/10 |
|---|---|---|---|---|---|---|
| vanilla | 70.7 | 28.5 | 11.7 | 12 | 12.5 | 6 |
| oma | 80.6 | 32 | 13.3 | 15.3 | 15 | 5 |
| omc | 74.1 | 33.5 | 6.7 | 14.4 | 14.5 | 5 |
| ecc | 70.2 | 28.5 | 9.7 | 13 | 15 | 4 |
| superpowers | 72.9 | 30 | 9.3 | 11.6 | 14 | 8 |

### 実行コスト

| ハーネス | ターン数 | 所要時間 | コスト | ファイル数（src） |
|---|---|---|---|---|
| vanilla | 42 | 8m 56s | $2.37 | 16 |
| oma | 31 | 15m 56s | $4.04 | 21 |
| omc | 61 | 9m 02s | $1.92 | 14 |
| ecc | 79 | 10m 20s | $3.84 | 22 |
| superpowers | 39 | 8m 13s | $1.28 | 18 |


---

## ランディングページの比較

| vanilla | oma | omc | ecc | superpowers |
|---|---|---|---|---|
| ![vanilla](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/vanilla/01-landing.png) | ![oma](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/oma/01-landing.png) | ![omc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/omc/01-landing.png) | ![ecc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/ecc/01-landing.png) | ![superpowers](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/superpowers/01-landing.png) |

各画面（ワールドビルダー、AIパネル、ギャラリー、save→reload の状態）の完全な比較は [GitHub ベンチマークレポート](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks)にあります。


---

## 各軸の算出方法

| 軸 | 重み | 主なシグナル | ツール |
|---|---|---|---|
| **Functional** | 35 | build の終了コード、開発サーバーの起動（HTTP 200 ≤45s）、5つのユーザージャーニーチェック、lint、ts-clean | `pm install/build/lint`、curl、chrome-devtools MCP、`tsc --noEmit` |
| **Spec** | 15 | プロンプトに明示された13の成果物、real-API ボーナス | brace-balanced JSON extractor を使う LLM judge |
| **Visual** | 20 | アンチパターン、子ども向け UX、デザインシステムの一貫性、アクセシビリティ | スクリーンショットに対する LLM judge |
| **Engineering** | 20 | コードの幅、TS strict、最大ファイルサイズとフォルダー深度、deferred-stub マーカー、ハードコードされたキーがないこと | 静的解析（jq + grep + find） |
| **Efficiency** | 10 | 完了までのターン数、経過時間、ファイル単位のコスト | `claude -p` の結果 JSON |

Spec と Visual の judge は、`judge-multi.sh` によりハーネスごとに3回実行され、項目ごとのスコアはラウンド間で平均されます。実装は [`benchmarks/scoring/multiaxis/`](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks/scoring/multiaxis)にあります。


---

## 留意事項

1. **superpowers のプロンプト上書き:** 非対話モードでハーネスを動かすために必要でした。`<HARD-GATE>` ブレインストーミングスキルがシングルショット実行をブロックするためです。結果は「ゲートを回避した後に superpowers ができること」を示しており、完全に同条件の比較ではありません。
2. **Spec と Visual は複数 judge、ジャーニーは単一実行:** ジャーニーの判定には稼働中の開発サーバーが必要なため、単一実行のままです。ジャーニーの差が約2ポイント未満ならノイズとして扱ってください。サンプルは各ハーネス1ビルドで、oma は4回のビルドのうち最後のものです。4回のスコアは 88.0、75.5、77.1、80.0、コストは $6.57、$8.19、$6.24、$4.04 でした。ビルドの合間に oma のスキルを変更し、最後の採点（80.6）の前にはヒーロー見出しのグラデーションを手作業で外しています。
3. **コストの正規化:** Efficiency 軸ではファイル単位のコストを使い、表の絶対コスト（$1.28〜$4.04）はスコアに反映していません。
4. **oma の lint の点は検査なしで与えられています:** oma のビルドには設定のない `next lint` スクリプトしかなく、lint は実行されていません。採点スクリプトはこの場合に 5 点満点を与えます。vanilla、ecc、superpowers は lint が実行されて失敗したため 0 点です。


---

## 再現方法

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

各ハーネスの詳しい説明、生スコア、スクリーンショットは [`benchmarks/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/benchmarks/README.md)で管理しています。このファイルは各実行の `multiaxis/*.json` から `build-report.sh` が生成するため、最新のスコアリング成果物と常に同期します。

---

## コードインテリジェンス（`oma-code`） {#code-intelligence-oma-code}

これは別のテストです。2026 年 12 月 27 日、TypeScript または JavaScript、Python、Dart で書かれた 9 つの公開リポジトリに対する同じ 883 問に、`oma-code 0.3.1`、Serena 2.1.0、Gortex 0.64.14 の 3 つのツールが回答しました。どのツールも事前にこれらの質問を見たことはありませんでした。各ツールへの質問は 1 回だけで、最初の回答を採用しています。Serena には Python の質問を 2 つの設定で 1 回ずつ実行し、より良い結果を採用しました。

### 正答数

| | 質問数 | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|---:|
| TypeScript, JavaScript | 291 | 288 | 277 | 214 |
| Python | 297 | 296 | 297 | 240 |
| Dart | 295 | 290 | 295 | 265 問中 223 |
| **合計** | **883** | **874** | **869** | **853 問中 677** |
| Gortex が対応していない 30 問を除いた正答率 | | 98.9% | 98.4% | 79.4% |
| エージェントが質問する頻度で種類ごとに重み付けした正答率 | | 99.2% | **99.97%** | 91.6% |
| 誤答、または明示せずに不完全だった回答 | | 9 | **7** | 98 |

`oma-code` は TypeScript と JavaScript の参照検索と定義ジャンプでリードしており、そこでは全問正解しています。Serena は Python と Dart で全問正解し、エージェントの呼び出し頻度で重み付けした場合にリードしています。全種類を合算すると両者は非常に近く、差は偶然の範囲になり得ます。エージェントの呼び出し 100 回のうち 89 回はテキスト検索で、そこは両者とも全問正解です。名前によるファイル検索が 4 回、エラー取得が 4 回あり、そこは Serena だけが全問正解しています。`oma-code` の誤答 9 件は、余分なファイルを含んだファイル一覧が 8 件と、プロジェクトのコンパイラが報告しないエラーが 1 件です。`0.3.2` でファイル一覧は修正されています。`0.3.3` でそのエラー（別のフォルダにある設定によるもの）も修正されています。

### 時間とメモリ

すべてがウォーム状態のときの 1 問あたり中央値で、括弧内は 100 問中 95 問が収まる時間です。

| | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|
| テキスト検索 | 15 ms (60 ms) | 144 ms (394 ms) | 23 ms (287 ms) |
| ファイル名検索 | 13 ms (27 ms) | 115 ms (202 ms) | 4 ms (12 ms) |
| シンボルの参照 | 38 ms (406 ms) | 234 ms (1.6 s) | 6 ms (320 ms) |
| 定義 | 21 ms (297 ms) | 140 ms (274 ms) | 16 ms (123 ms) |
| ファイルのエラー | 178 ms (2.2 s) | 1.7 s (5.1 s) | 377 ms (15 s) |

`oma-code` は質問ごとに新しいプロセスを起動し、インデックスを持たず、呼び出しの間にメモリを保持しません。他の 2 つはインデックスを持つサーバーです。別の 3 つのリポジトリで事前準備なしの状態から最初の回答を返すまで、Serena は 5〜22 s、Gortex は 16〜47 s かかり、`oma-code 0.3.0` は 0.1 s でした。終了時点でサーバーは 0.2〜2.8 GB のメモリを保持していました。

### エージェントが使ったとき

これらの質問が示すのは回答が正しいかどうかであり、エージェントがその回答でよりうまく作業できるかどうかではありません。2026 年 12 月 27 日の小さな試行でその点を確かめました。Claude Code と Sonnet 5.6 が 3 つの公開プロジェクトで 3 つのタスクを、テキスト検索のみ、`oma-code 0.3.1`、Serena 2.1.0、Gortex 0.64.14 のそれぞれで 2 回ずつ実行しました。24 回すべてがタスクを解決したため、どのツールがより多くのタスクを解けるようにするかはこの試行からは分かりません。モデルの利用料金を下げたツールもありませんでした。この料金はツールの応答速度ではなく、タスク中にモデルが読み書きするテキストの量で決まります。テキスト検索のみと比べ、`oma-code` では 1.12 倍、Serena では 1.10 倍、Gortex では 1.63 倍になりました。`oma-code` と Serena については偶然の範囲になり得ます。Gortex は試行に使った Windows マシンで変更後のエラーをほとんど報告しなかったため、別の環境では数値が異なる場合があります。

### 公平でない点や不確かな点

- 質問の作成と採点は自分たちで行いました。今後のバージョンでも同じ質問を使うため問題は公開しておらず、第三者がこのテストを再現することはまだできません。
- Serena と Gortex は文書化された複数の設定のうち最良のもので実行し、インデックスを準備済みで、通常の利用者より長い時間制限を与えました。Python では Serena を 2 つの設定で試し、Pyright では 297 問正解、`ty` では 287 問正解でした。質問の種類は Serena をツールとして使っていたエージェントの呼び出しから集めています。
- 参照、定義、エラーの正解は、各ツールが使っているエンジン自身から得ています。Serena が動かす Pyright、`tsserver`、Dart の解析サーバーが最初の正解一覧を作り、`oma-code` に内蔵されている TypeScript 7 と `ty` が TypeScript と Python について確認しました。結果が食い違った箇所はコードを読んで判断しました。
- `oma-code` は同種の先行テストのあとに修正されています。対象は `oma-code` が対応する 3 言語だけです。他の 2 つはさらに多くの言語に対応し、編集、リネーム、呼び出し追跡も行えます。
- 3 つのツールを交互に実行したわけではなく、マシンは別の作業もこなしていました。わずかな時間差には意味がありません。

すべての質問の種類、先行テスト、条件の詳細は [`crates/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/crates/README.md#benchmark) にあります。`oma-code` が答えられる内容と設定方法は [Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md#oma-code) を参照してください。
