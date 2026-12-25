---
title: "ガイド：ダイアグラムエンジン（archify と stack-diagram）"
sidebar_label: ダイアグラム
description: "oh-my-agent が構造図を上流の tt-a1i/archify スキルに（Mermaid をテキストの SSOT 兼フォールバックとして）、技術スタックポスターを Caru-ini/stack-diagram に振り分ける仕組みを説明します。どちらもスキルのルーティングだけで動き、専用の oma コマンドも設定キーもありません。"
---

# ダイアグラムエンジン

`/architecture`（ADR、推奨、レビュー）と `/explain`（オプトインの archify サイドカー）は、インタラクティブな図を出力できます。`/architecture` の成果物には、Markdown の **Mermaid** ブロックが必ず含まれます。これが長く残り、git で差分を確認できるテキストの SSOT です。`/explain` はデフォルトでインライン SVG 図を描きます。

インタラクティブな HTML 図が必要な場合、oh-my-agent は 2 つの上流エージェントスキルを使います。`oma-slide`（`ppt-master`）や `oma-explanation`（`Understand-Anything`）と同じスキルルーティングの方式で、**`oma diagram` コマンドも `diagram:` 設定キーもありません**。

- **構造図の経路：[archify](https://github.com/tt-a1i/archify)**（Apache-2.0、Node ≥ 18、ランタイム依存なし）：型付きの JSON IR を、インタラクティブで検証済みの HTML 図に変換します（ダーク／ライトテーマ、パンとズーム、検索、関係の追跡、PNG／SVG／WebM エクスポート）。
- **スタック経路：[stack-diagram](https://github.com/Caru-ini/stack-diagram)**（MIT、Python 3.9 以降、ロゴ取得のためのネットワークアクセス）：ベンダー製品のスタックやインフラのトポロジーを、公式ベンダーロゴ付きの HTML ポスターに変換します。

Mermaid がなくなることはありません。Markdown 成果物に残るテキストの SSOT です。2 つの上流スキルが出力する HTML は、隣に置かれる派生ファイルです。リンクするだけで、埋め込むことはありません。

---

<a id="always-the-latest-archify--nothing-to-install"></a>
## 上流スキルの読み込み {#load-the-upstream-skills}

インストール作業は不要です。エージェントは、使用中のランタイムにインストール済みのコピーを使います。`archify` の場合は `ARCHIFY_HOME` のフォルダーも対象です。どちらもなければ、そのタスク用に [OMA が確認したバージョン](../core-concepts/skills.md#skills-from-other-repositories)を読み込みます。そのフォルダー（`$SKILL_DIR`）の `SKILL.md` を読み、上流のスクリプトをそこから実行します。

skills CLI がセキュリティ監査を理由に `archify` を拒否した場合、エージェントが確認を求めるのは、あなたが `archify` を名指ししたときだけです。それ以外では Mermaid 図を受け取ります。

---

## 経路の選択 {#route-selection}

共有プロトコルは `.agents/skills/_shared/conditional/diagram-engine.md` にあります。

| シグナル（最初に一致したものを採用） | 経路 |
|---|---|
| プロンプトが `archify` を名指ししている | 構造図（`archify`） |
| プロンプトが Mermaid だけを求めている | 構造図（Mermaid のみ） |
| プロンプトが `stack-diagram` を名指ししている、またはベンダーロゴを求めている | スタック |
| ノードの大半がベンダーの製品やサービス（AWS、Vercel、Postgres、Hono など）で、スタック、インフラ、デプロイのトポロジーを求めている | スタック |
| 境界、呼び出し順、データフロー、ライフサイクル、または ADR の構造全般 | 構造図（解決できれば `archify`、できなければ Mermaid） |

---

## 構造図の経路（`archify` ↔ Mermaid） {#structural-route-archify--mermaid}

意思決定によって構造が変わる場合、`/architecture` は次の順序に従います。

1. Mermaid ブロックを最初に作成します（常に行います）。
2. 上記のとおり `archify` を読み込みます。利用できない場合や Node.js ≥ 18 がない場合は、Mermaid だけを配信し、理由を報告します。
3. `$SKILL_DIR/SKILL.md`、対応するスキーマ、例を 1 つ読み、Mermaid のトポロジーの意味に沿って `<artifact-stem>.archify.json` を作成します。
4. `$SKILL_DIR/bin/archify.mjs` に対し、`ARCHIFY_UPDATE_CHECK_DISABLED=1` を付けて `validate` → 修復 → `deliver` を直接実行します（スキルがオンラインで更新を確認しなくなります）。

```bash
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" validate architecture adr-auth.archify.json --quality showcase --json
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" deliver  architecture adr-auth.archify.json adr-auth.archify.html --quality showcase --json
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" visual-check adr-auth.archify.html --json   # optional; exit 2 = no Chrome
```

5. 修復には上限があります。仕様が検証を通ったとき、archify の収束ルールが発動したとき、修復を 3 回試すか 10 分が経過したとき（`/architecture`）、2 回試すか 5 分が経過したとき（`/explain`）、または同じ診断が繰り返されたときに停止します。意味のあるラベルを、通過させるためだけに削除することはありません。
6. Markdown 成果物の隣にある HTML をリンクします。埋め込むことはありません。

```mermaid
flowchart TD
  pick["Pick route in diagram-engine.md"] --> author["Author the Mermaid block"]
  author --> resolve{"archify skill resolves?"}
  resolve -->|no| mermaidOnly["Deliver Mermaid and report skip reason"]
  resolve -->|yes| spec["Author .archify.json from Mermaid using SKILL.md + schemas"]
  spec --> loop["validate and repair (bounded)"]
  loop -->|passes| deliver["deliver .archify.html"]
  loop -->|"bound or convergence reached"| keep["Keep Mermaid, leave .archify.json, report diagnostics"]
  deliver --> link["Link .archify.html from Markdown"]
```

### `/architecture` {#architecture}

境界、依存関係、データフローなど、構造上の意思決定だけに使います。Markdown 成果物の隣の `docs/decisions/` または `.agents/results/architecture/` に出力します。

```text
adr-notification-service.md            # Mermaid block + "Interactive:" link
adr-notification-service.archify.json  # frozen spec (kept even on failure)
adr-notification-service.archify.html  # delivered viewer
```

### `/explain` {#explain}

プロンプトで依頼したときだけのオプトインです（`/explain 640 with archify`）。解説ページ自身のコントラクト（CSS 変数でテーマを切り替える、自己完結した 1 つのファイル）では、別の完全な HTML ドキュメントを埋め込めません。そのためエージェントは `diagram-engine.md` に従って上流の `archify` スキルを解決し、解説ページの主要な `flow` または `sequence` 図から `{date}-{slug}.archify.html`（と `.archify.json`）を作成し（上限は 2 回または 5 分）、通常の相対アンカーでリンクします。スキルがない場合やサイドカーが失敗した場合でも、解説ページが止まることはありません。

---

## スタックポスター（`stack-diagram`） {#stack-posters-stack-diagram}

図がベンダー製品（AWS、Vercel、Postgres など）をノードとする技術スタックやインフラのトポロジーで、ロゴを依頼した場合、`/architecture` は**スタック経路**を取ります。

- 読み込み：上記のとおりです。スキルを読み込めない場合、ワークフローは構造図の経路にフォールバックし、その旨を報告します。
- 出力：Markdown 成果物の隣の `<artifact-stem>.stack.html`。Diagram セクションの下に `Stack: …` としてリンクされます。Mermaid ブロックが SSOT のままです。
- HTML のみです。上流の PNG と draw.io の出力、およびスクリーンショット確認には Playwright と Chromium が必要ですが、oma はそれらをインストールも実行もしません。
- 上流のギャラリーへのアップロード（`share.py`）は、明示的に公開を依頼しない限りスキップします。
- 上限：ビルド試行 2 回、合計 5 分。`build.py` が正常に完了することが受け入れ条件です。

プロンプトで「archify」と言えば構造図の経路を、「stack-diagram」または「with logos」と言えばスタック経路を強制できます。

---

## 失敗時の動作 {#failure-modes}

| 状況 | 結果 |
|---|---|
| 上流スキルを解決できない（オフライン、`bunx` がない、Node／Python がない） | Mermaid（`/explain` では本体の HTML）を配信し、スキップまたは失敗の理由を報告します |
| `archify` の `validate` が収束しない | Mermaid を配信する図として残します。最後の `.archify.json` は人間向けに残し、診断をそのまま報告します |
| `visual-check` に Chrome がない | `skipped` と報告します。pass にはしません |
| `stack-diagram` の `build.py` が 2 回の試行または 5 分で成功しない | Mermaid を配信する図として残します。HTML のソースは隣に残し、最後のエラーを報告します |

---

## 次のステップ {#next-steps}

- [コード解説](./code-explainer.md)。`/explain`、オプトインの archify サイドカー、`Understand-Anything` 経路の説明です
- [`/architecture` ワークフロー](../core-concepts/workflows.md#architecture)。Mermaid ブロックを含む ADR とレビューです
- archify 上流：[tt-a1i/archify](https://github.com/tt-a1i/archify)
- stack-diagram 上流：[Caru-ini/stack-diagram](https://github.com/Caru-ini/stack-diagram)
