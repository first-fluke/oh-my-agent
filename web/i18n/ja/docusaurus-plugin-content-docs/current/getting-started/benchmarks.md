---
title: ベンチマーク
sidebar_label: ベンチマーク
description: 5つの Claude Code ハーネスが同じプロンプトから子ども向け3D学習プラットフォームの MVP を構築しました。この試行で分かるのは各ハーネスの動き方とコストで、どれが優れているかではありません。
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
