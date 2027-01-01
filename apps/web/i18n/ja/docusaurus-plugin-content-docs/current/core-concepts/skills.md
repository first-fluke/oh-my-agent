---
title: スキル
description: OMA スキルがどのように選択され、段階的にロードされるかを説明します。SKILL.md の構成、オンデマンドリソース、共有プロトコルと条件付きプロトコル、`oma agent spawn` が注入する内容、コンテキストの計測、担当によるルーティング、スキルのヒントが表示されない場合のトラブルシューティングを扱います。
---

# スキル

[スキル](../getting-started/glossary.md#skill)は、ディスパッチロールにドメインの指針を与える構造化された知識パッケージです。実行プロトコル、技術スタックのリファレンス、コードテンプレート、エラープレイブック、品質チェックリスト、スキルが提供する例を、トークン効率を考えた 2 層アーキテクチャで整理しています。インストール済みのスキル一覧は[スキルカタログ](./agents.md#skill-catalog)を参照してください。

---

## 2 層設計

スキルは段階的にコンテキストへ入ります。選択の段階でモデルに示されるのは、パスか description だけです。スキルが選ばれると、担当の SKILL.md を全文読みます。補助ファイルは、それぞれのトリガーが当てはまったときに 1 つずつ読みます。

```mermaid
flowchart TD
    prompt["User prompt"] --> host["Host skill discovery: every SKILL.md by name, on most hosts with its description"]
    prompt --> hook["OMA skill-injector hook: keywords in triggers.json"]
    prompt --> explicit["Slash workflow or named skill"]
    hook -->|"up to 3 matches not yet suggested in this session"| hint["Advisory note with SKILL.md paths, no skill bodies"]
    host --> entry["Layer 1: owning SKILL.md, read in full"]
    hint --> entry
    explicit --> entry
    entry -->|"reference trigger applies"| ref["Layer 2: one resources/ file"]
    entry -->|"observed failure only"| playbook["resources/error-playbook.md"]
    entry -->|"condition in context-loading.md"| cond["_shared/conditional/*.md"]
```

出典：`.agents/hooks/core/skill-injector.ts`、`.agents/skills/_shared/core/skill-routing.md`、`.agents/skills/_shared/core/context-loading.md`。

### Layer 1: SKILL.md（スキルが選択されたときに読む）

すべてのスキルはルートに `SKILL.md` ファイルを持ちます。インジェクターフックが渡すのは本文ではなく **パス参照** なので、選択されていないスキルは `description` 以外のコストを消費しません。すべての `SKILL.md` は YAML フロントマターを持ち、`name` とルーティング用の `description`（スキルが何をするか、いつ使うか）を記します。本文に決まった見出しはありません。モデルが自力では知り得ないことを書きます。コマンドとファイルを伴う手順、プロジェクトの規則と決定、そして Layer 2 のファイルと、それぞれを読む根拠となる条件です。本文が 500 行を超える場合、参照が壊れている場合、プレースホルダーが残っている場合は、`oma skill lint` が報告します。

現在の `oma-frontend` のフロントマター：

```yaml
---
name: oma-frontend
description: "Implement or modify web UI in React, Next.js, or Angular. Use for components, pages, styles, forms, and frontend state or data flows."
---
```

ホストランタイムは各スキルの `description` をモデルに示すため、description はルーティング用の文として書きます。OMA のキーワードフックはこれを読みません。フックのキーワードは `.agents/hooks/core/triggers.json` にあります。

### Layer 2: resources/（オンデマンド）

`resources/` ディレクトリには、実行に必要な詳しい知識を収めます。次の場合にだけロードされます。
1. ホストまたはワークフローがスキルを選択した場合（ネイティブスキルの一致や明示的なコマンドなど）
2. 現在のタスクが、そのリファレンスのロード条件を満たす場合

このオンデマンドロードはコンテキストローディングガイド（`.agents/skills/_shared/core/context-loading.md`）が制御します。ガイドは、エントリの指示と、タスクごとに選択するリファレンスを区別します。

### `oma agent spawn` が注入する内容

CLI ディスパッチはサブエージェントのプロンプトを自分で組み立てます。そのため、サブエージェントはコントラクトと担当スキルがすでにコンテキストにある状態で始まります。

```mermaid
flowchart TD
    task["Task prompt"] --> contracts["Append execution-policy.md, result-contract.md, and what only that vendor needs"]
    contracts --> body["Append the owning SKILL.md in full"]
    body --> deferred["List the skill's other references as deferred paths"]
```

出典：`apps/cli/commands/agent/spawn-status.ts`、`apps/cli/platform/agent-config/loaders.ts`、`apps/cli/platform/context-loader.ts`。ネイティブサブエージェントは同じタスクコンテキストを `oma agent context <agent-id>` から受け取ります。ランタイムが提供していない場合は、ポリシーと結果コントラクトを自分で読みます。

---

## ファイル構造の例

```text
.agents/skills/oma-frontend/
├── SKILL.md                          ← Layer 1: read when selected
└── resources/
    ├── execution-protocol.md         ← Layer 2: step-by-step workflow
    ├── tech-stack.md                 ← Layer 2: detailed technology specs
    ├── tailwind-rules.md             ← Layer 2: Tailwind conventions
    ├── angular-rules.md              ← Layer 2: Angular-specific conventions
    ├── snippets.md                   ← Layer 2: copy-paste code patterns
    ├── error-playbook.md             ← Layer 2: error recovery procedures
    └── checklist.md                  ← Layer 2: quality verification checklist

.agents/skills/oma-backend/
├── SKILL.md
├── resources/
│   ├── execution-protocol.md
│   ├── orm-reference.md              ← Domain-specific (ORM queries, N+1, transactions)
│   ├── checklist.md
│   └── error-playbook.md
└── variants/                          ← Stack presets; an install with a chosen preset has stack/ instead
    ├── stack.schema.json
    ├── node/                          ← stack.yaml, tech-stack.md, snippets.md, api-template.ts
    ├── python/                        ← stack.yaml, tech-stack.md, snippets.md, api-template.py
    └── rust/                          ← stack.yaml, tech-stack.md, snippets.md, api-template.rs

.agents/skills/oma-mobile/
├── SKILL.md
├── resources/
│   ├── execution-protocol.md
│   ├── tech-stack.md                 ← Platform index and shared response-cache contract
│   ├── checklist.md
│   └── error-playbook.md
└── variants/                          ← Platform variants; read directly when stack/ does not exist
    ├── README.md
    ├── stack.schema.json
    ├── flutter/                       ← stack.yaml, tech-stack.md, snippets.md
    ├── kotlin-android/                ← stack.yaml, tech-stack.md, snippets.md
    ├── react-native/                  ← stack.yaml, tech-stack.md, snippets.md
    └── swift-ios/                     ← stack.yaml, tech-stack.md, snippets.md

.agents/skills/oma-design/
├── SKILL.md
└── resources/
    ├── execution-protocol.md         ← Operation scope, artifacts, and handoff
    ├── external-design-skills.md     ← Supplier selection (Interface Design, Taste, Impeccable)
    ├── product-interface-review.md   ← Post-implementation product-interface review
    ├── redesign-protocol.md          ← Preserve vs Overhaul for an existing product
    ├── design-md-spec.md             ← Creating or materially revising DESIGN.md
    ├── design-tokens.md              ← Semantic token handoff to implementation
    ├── data-grid.md                  ← Data table and grid rules
    ├── asset-strategy.md             ← Actual assets, claims, provenance, placeholders
    ├── getdesign-fetcher.md          ← Requested vendor inspiration
    ├── stitch-integration.md         ← Requested Stitch operation
    ├── checklist.md                  ← Affected-result verification
    └── error-playbook.md             ← Observed supplier or design-tool failure
```

---

## スキルごとのリソースタイプ

| リソースタイプ | ファイル名パターン | 目的 | ロードされるタイミング |
|--------------|-----------------|---------|-------------|
| **実行プロトコル** | `execution-protocol.md` | 手順型ワークフロー：Analyze -> Plan -> Implement -> Verify | 選択した操作で、コマンドやコントラクトの詳細が必要なとき |
| **技術スタック** | `tech-stack.md` | 技術仕様、バージョン、設定の詳細 | 選択したフレームワークまたはスタックの判断に関わる場合 |
| **エラープレイブック** | `error-playbook.md` | 症状から復旧までの手順。情報や権限が足りない場合は、それに依存するアクションだけを止めます | 失敗を実際に確認した後のみ |
| **チェックリスト** | `checklist.md` | ドメイン固有の品質検証 | 未解決の検証に関係するセクション |
| **スニペット** | `snippets.md` | コピーして使えるコードパターン | 実装や出力の形式になじみがない場合 |
| **例** | `examples.md` | 具体的な入出力例（oma-pm、oma-db、oma-tf-infra、oma-observability） | 実装や出力の形式になじみがない場合 |
| **バリアント** | `variants/` ディレクトリ | 言語・フレームワークごとのスタックリファレンス。Backend には `node`、`python`、`rust` があり、Mobile には `flutter`、`react-native`、`swift-ios`、`kotlin-android` があります。スキルは `stack/` があればそれを、なければ対応するバリアントを使います。`/stack-set` はバリアントを起点にプロジェクトの `stack/` を作ります。 | プロジェクトに `stack/` がないとき、または対応するスタックをセットアップするとき |
| **テンプレート** | backend のスタックリファレンスにある `api-template.*`。mobile は画面と API のパターンを `variants/<platform>/snippets.md` に置きます | 新しい API モジュールや画面のボイラープレート | そのファイルを作成するとき |
| **ドメインリファレンス** | `orm-reference.md`、`vector-db.md`、`data-grid.md` など | 特定のサブタスク向けの詳しいドメイン知識 | タスクの種類に応じて |

---

## 共有リソース（_shared/）

すべてのエージェントは `.agents/skills/_shared/` の共通基盤を共有します。リソースは 3 つのカテゴリに分かれています。

### コアリソース（`.agents/skills/_shared/core/`）

| リソース | 目的 | ロードされるタイミング |
|----------|---------|-------------|
| **`execution-policy.md`** | すべてのスキルとワークフローに適用される、承認、明確化、検証、完了のルール。 | すべての `oma agent spawn` プロンプトに注入されます。提供されていない場合はネイティブエージェントが読みます |
| **`skill-routing.md`** | タスクの成果、担当、実際の依存関係でルーティングします。必須のエージェント連鎖やターン数のクォータはありません。 | オーケストレーターとコーディネーションスキルが参照 |
| **`context-loading.md`** | 何を読むか、別のエージェントに何を渡すか、コンテキストが埋まる前に何を保存するか。 | コンテキストや引き継ぎを組み立てるとき、長いタスクで |
| **`clarification-protocol.md`** | 通常の詳細はコンテキストから解決し、重要な不足情報と承認だけを求めます。 | 要件が曖昧な場合 |
| **`code-intelligence.md`** | コード検索、ナビゲーション、影響分析には、設定済みのコードインテリジェンス機能を使います。 | コード検索またはナビゲーション |
| **`test-approach.md`** | PM のプランにあるタスクごとの `test_approach` と、`tdd` タスク向けの `TDD_EVIDENCE` ブロック。 | プランで `test_approach` が設定されたタスク |
| **`dispatch.md`** | エージェントの起動方法、渡す情報、作業を繰り返す回数、成果のマージ方法。 | 最初のエージェントを起動する前 |
| **`runtime-errors.md`** | プロバイダーの利用上限、ワークフローファイルの読み書きの失敗、繰り返しの失敗への対処。 | これらのエラーが起きたとき |
| **`anti-ai-prose.md`** | 共有の文章診断。 | 学術的な文章の監査と、翻訳スタイルのレビュー |
| **`git-signals.md`** | Git 履歴から変更頻度、作者、バグの多いファイル、推移、リバートを読み取るコマンド。 | リファクタリング対象の選定や、初めて見るリポジトリの評価 |
| **`stack-verify.schema.json`** | backend と mobile のスタックスキーマが再利用する、共有の `verify:` 定義。 | スタックスキーマの検証 |
| **`api-contracts/`** | 任意のコントラクトテンプレート。プロジェクトのスキーマを再利用します。生成されたコントラクトは、スキルのソースの外にあります。 | 境界をまたぐ作業を計画するとき |

### ランタイムリソース（`.agents/skills/_shared/runtime/`）

| リソース | 目的 |
|----------|---------|
| **`result-contract.md`** | エージェント結果の実行 ID、申告パス、完了コントラクト。すべての `oma agent spawn` プロンプトに注入されます。ネイティブエージェントは `oma agent begin`、`oma agent verify`、`oma agent finish` でこれに従います。 |
| **`memory-protocol.md`** | 実行の記録。どのファイルがあり、誰が、いつ書くかを定めます。メモリツール（read / write / edit）は設定できます。 |
| **`event-spec.md`** | ワークフローの決定を `oma state emit` で記録する方法と、その検証方法。 |

特定のベンダーだけに必要な内容（質問ツールやファイルツールの使い方など）は OMA に組み込まれています。`oma agent spawn` がプロンプトに追加し、OMA がそのベンダー向けに生成するエージェントファイルも末尾にこの内容を持ちます。

### 条件付きリソース（`.agents/skills/_shared/conditional/`）

これらは、実行中に特定の条件が満たされたときにだけロードされます。

| リソース | トリガー条件 | ロード元 |
|----------|-------------------|-----------|
| **`experiments.md`** | 別の方法をベースラインと比較するとき、同じ失敗が繰り返されるとき、教訓を残す・参照するとき、または振り返りを依頼されたとき | 必要とするエージェント（台帳はコーディネーターが管理） |
| **`diagram-engine.md`** | ワークフローが構造図（アーキテクチャ、シーケンス、データフロー、ライフサイクル）を出力しようとしている | 図を出力するワークフロー |

これらのリソースは、それぞれのトリガー条件を満たすまでロードを後回しにします。難易度だけでは注入しません。

---

## スキルが選択される仕組み {#how-skills-route-via-skill-routingmd}

スキルがコンテキストに入る経路は 3 つあります。どの経路も、それ単独ではワークフローを開始せず、委任を承認することもありません。

1. **ホストのネイティブ検出。** スキルをサポートするランタイムはインストール済みのスキルを一覧にし、モデルは依頼された成果に合う SKILL.md を読みます。ほとんどのランタイムは `.agents/skills/`（グローバルインストールでは `~/.agents/skills/`）でスキルを見つけます。Claude Code、Hermes、Kiro は、それぞれのフォルダーにあるリンクから見つけます。ほとんどのランタイムは各スキルの `name` と `description` を表示します。Codex CLI（0.176.0 以降）は既定で description を省きます。OMA は、自分が設定する Codex の構成（プロジェクトの `.codex/config.toml`、グローバルインストールではユーザーの構成）でこれを無効にします（`[features]` の `omit_skill_descriptions = false`）。自分で指定した値はそのまま残ります。
2. **OMA のキーワードヒント。** OMA がプロンプトフックをインストールしている環境では、`skill-injector` がプロンプトを `.agents/hooks/core/triggers.json` の多言語キーワードと照合します。そして、最大 3 つの SKILL.md パスを挙げた助言の `[OMA SKILLS DETECTED: ...]` ノートを追加します。「Build a login form with Tailwind CSS」の場合、キーワード `login form`、`with tailwind`、`css` が一致するので、ノートは `oma-frontend` を提案します。
3. **明示的な呼び出し。** `/plan`、`/review`、`/debug` などのスラッシュワークフロー、またはプロンプトでスキル名を指定する方法です。

### 成果による担当

範囲の決まったタスクは、1 つの担当スキルが扱います。別のスキルが固有の能力を提供する場合に限り、引き継ぎを追加します。この表は `.agents/skills/_shared/core/skill-routing.md` を反映しています。その他のドメインは、[スキルカタログ](./agents.md#skill-catalog)にあるインストール済みスキルの description から選んでください。

| 依頼された成果 | 担当スキル |
|-------------------|--------------|
| アプリケーション API、サーバー認証、サービス / データアクセスのロジック | oma-backend |
| スキーマ、マイグレーション設計、インデックス、クエリチューニング、データベース運用 | oma-db |
| Web のコンポーネント、ページ、フォーム、クライアントの状態 | oma-frontend |
| モバイルの画面、ウィジェット、プラットフォーム統合 | oma-mobile |
| システム境界、アーキテクチャのトレードオフ、ADR | oma-architecture |
| 誤った動作の診断と修正 | oma-debug |
| 正確性、セキュリティ、アクセシビリティ、パフォーマンスのレビュー | oma-qa |
| ソース、スキル、MCP サーバーの脆弱性スキャン、ペネトレーションテスト | oma-security |
| ログ、メトリクス、トレース、アラート、SLO、インシデント診断 | oma-observability |
| Terraform、クラウドリソース、IAM、CI のクラウドログイン | oma-tf-infra |
| ビジュアルシステム、DESIGN.md、リデザインの方向性 | oma-design |
| 依頼されたアイデア出しや代替案の検討 | oma-brainstorm |
| 要件、依存関係、受入基準 | oma-pm |
| 依頼されたスペシャリストの並列実行 | oma-orchestration |
| Git のブランチ、コミット、マージ、リポジトリ履歴 | oma-scm |

### スキル間の依存関係

固定の実行チェーンはありません。実際の依存関係に従って作業の順序を決めます。

- 未確定のアーキテクチャやプロダクトの判断は、それに依存する作業より先に解決します。すでに決まっている判断を、アーキテクチャ、ブレインストーミング、PM にもう一度通す必要はありません。
- 共有の API コントラクトが使える状態なら、Backend とクライアントの作業は独立して進められます。コントラクトがない場合は、関係する担当者と先にその境界を決めます。
- 独立した実装を続けながら、完成してレビューできる部分のレビューを始められます。不安定な成果物を最終的な証拠としてレビューしないでください。
- 実装中に見つかったバグは、その担当者が修正できます。診断が必要な場合にデバッグの支援を追加します。実装からデバッグへ進む必須のチェーンはありません。
- ドメインをまたぐ不具合では、証拠から失敗しているコントラクトと責任を持つ担当者を特定します。API の不一致があっても、Backend を変更すべきだとは限りません。

### スキルのヒントが表示されない場合

以下の動作はすべて `.agents/hooks/core/skill-injector.ts` に由来します。

| 症状 | 原因 | 対処 |
|---------|-------|------------|
| `[OMA SKILLS DETECTED]` ノートがまったく出ない | プロンプトが `/` で始まっている、セッションで[永続ワークフロー](../getting-started/glossary.md#persistent-workflow)が有効になっている、またはメッセージが中継されたエージェントメッセージである | 想定どおりの動作です。コンテキストはワークフローが管理します。必要ならスキル名を指定してください |
| 期待したスキルがノートにない | 一覧に出るのは上位 3 件の一致だけです（一致したキーワード 1 つにつき 10 点。より長い一致の中にあるものは数えません） | より具体的な用語を使うか、スキル名を指定してください |
| 以前に提案されたスキルが再び提案されない | SKILL.md のパスはセッションごとに 1 回だけ提案されます。`.agents/state/skill-sessions.json` の記録は、新しい提案がないまま 1 時間たつと期限切れになります | 以前の提案は引き続き有効です |
| キーワードが無視される | コードフェンス、バッククォート、ダブルクォートの中のテキストは、照合の前に取り除かれます | その用語をプレーンテキストで書いてください |
| ヒントが無関係なスキルを挙げる | 照合はキーワードベースで、助言にすぎません | 求める成果を明記してください。ノートはモデルに判断を委ねるよう指示しています |

---

## ほかのリポジトリのスキル {#skills-from-other-repositories}

OMA のスキルの一部は、作業の一部をほかのプロジェクトのスキルに任せます。たとえば、編集可能な PowerPoint ファイルには [ppt-master](https://github.com/hugohe3/ppt-master)、対話型の図には [archify](https://github.com/tt-a1i/archify) を使います。OMA はこれらのスキルのコピーを含みません。エージェントは次の順に探し、最初に見つかったものを使います。

1. ランタイムにインストール済みのコピー。バージョンは、あなたがインストールしたものです。
2. OMA が確認したバージョン。[skills CLI](https://github.com/vercel-labs/skills) が、その作業のために読み込みます。何もインストールしません。

OMA のメンテナーは各リポジトリのコミットを 1 つ読み、エージェントはまさにそのコミットを読み込みます。その後のほかのプロジェクトでの変更は、OMA のリリースが取り込むまで届きません。一覧は [`external-sources.ts`](https://github.com/first-fluke/oh-my-agent/blob/main/apps/cli/constants/external-sources.ts) にあります。

次の 3 つは扱いが異なります。

- **last30days** はインストールします。`oma market update` が、許可を求めてから、確認済みのバージョンをインストールします。[市場調査](../guide/market-research.md)を参照してください。
- **Understand-Anything** は、プラグイン全体がそろっていないと動きません。エージェントはインストール済みのものを使います。なければ、あなたの同意を得てから、確認済みのバージョンを取得してビルドします。[コード解説](../guide/code-explainer.md)を参照してください。
- **HyperFrames** は常に最新リリースを使い、スキルもそれに合わせる必要があります。`oma video doctor --install` は最新バージョンのスキルをインストールします。[動画生成](../guide/video-generation.md)を参照してください。

skills CLI は、[skills.sh](https://www.skills.sh) のセキュリティ監査で critical と評価されたスキルを拒否します。その場合、エージェントは指摘内容を見せ、あなたが同意したときだけスキルを読み込みます。`DISABLE_TELEMETRY` または `DO_NOT_TRACK` が設定されていると、skills CLI はこの確認を省きます。OMA は、oma-config の `telemetry` が `true` でない限り、Claude Code に `DISABLE_TELEMETRY` を設定します。

---

## トークン節約の計算 {#token-savings-math}

節約を主張する前に、コンテキストのコストを計測してください。`scripts/measure-skill-context.ts` が出力するシナリオ（`routed`、`simple`、`medium`、`complex`、`all`）は累積のファイルサイズ比較であり、ロードのポリシーではありません。`all` は上限にすぎません。

```bash
bun scripts/measure-skill-context.ts
bun scripts/measure-skill-context.ts --skills oma-pm,oma-backend,oma-frontend --json
oma agent context backend
```

スクリプトは UTF-8 バイト数 / 4 の推定値を報告します。`routed` はエントリのみです。`simple`、`medium`、`complex` は比較用に、想定上のプロトコル、例、スタックの各ファイルを追加します。これらの名前はスクリプトとの互換性のために残してあり、事前ロードの指示ではありません。新しいチェックアウトでは、サイズの目安としてプラットフォームのシードを 1 つ使う場合があります。すべてのプラットフォームをロードするわけではありません。

context コマンドは、実際に注入されるタスクコンテキストを表示します。内容は、`## Task context (graph-selected, approximately N tokens)` ヘッダー、担当の SKILL.md、後回しにしたリファレンスの一覧です。会話のそれ以外の部分は含まず、ホストやランタイムの指示もすべては含みません。また、`oma agent spawn` は実行ポリシー、結果コントラクト、ベンダープロトコルも追加するため、スポーンされるプロンプトはこれより大きくなります。特定のモデルでの入力トークンの総数、レイテンシ、コストを計測するには、組み立てたプロンプトか使用状況のテレメトリを使ってください。これらをリポジトリのサイズや、生成されたミラーの数から推測しないでください。

## タスクごとのリソースロード {#resource-loading-by-task}

ロードは担当スキルから始めます。グラフはリファレンスのインデックスです。隣接関係は、別のスペシャリスト、エラープレイブック、条件付きの実験ワークフローをロードする許可にはなりません。

担当の SKILL.md は全文が注入され、ほかのリファレンスは後回しのパスとして一覧に出ます。各トリガーが当てはまるときに読みます。`--difficulty` を変えても、注入されるファイルは変わりません。出力に予算超過と記すサイズ（Simple / Medium / Complex で推定 1,500 / 4,000 / 8,000 トークン）が変わるだけです。

検証は、タスクのリスクとプロジェクトの要件に従います。

## コンテキストロードのタスクマップ（エージェント別）

これらは、タスクで必要になったときに参照するリファレンスの例です。担当スキルの最新のインデックスを使い、該当するセクションだけを選択してください。

### Backend エージェント

<!-- oma-docs:ignore-start -->

| タスクの種類 | 必須リソース |
|-----------|-------------------|
| CRUD API の作成 | スタックリファレンス（`stack/` があればそれ、なければ対応する `variants/<language>/`）の `snippets.md` と `api-template.*`。既存のプロジェクトコードとあわせて使う |
| 認証 | スタックリファレンスの `snippets.md` + `tech-stack.md` |
| DB マイグレーション | スタックリファレンスの `snippets.md`。スキーマ設計は oma-db が担当 |
| パフォーマンス最適化 | `orm-reference.md` と、スキルが提供する対応する例 |
| 既存コードの変更 | プロジェクトのコードインテリジェンスプロバイダーと関連する実行リソース |

<!-- oma-docs:ignore-end -->

スタックリファレンスは補助的なもので、プロジェクトマニフェストと既存のコードが優先されます。プリセットを選んでインストールしたプロジェクトには `stack/` があり、`variants/` はありません。プラグインとソースのレイアウトには `variants/node`、`variants/python`、`variants/rust` があり、`stack/` はありません。

### Frontend エージェント

| タスクの種類 | 必須リソース |
|-----------|-------------------|
| コンポーネント作成 | snippets.md とプロジェクト既存のコンポーネントパターン |
| フォーム実装 | snippets.md（フォーム + Zod） |
| API 統合 | snippets.md（TanStack Query） |
| スタイリング | tailwind-rules.md |
| ページレイアウト | snippets.md（grid） |

### Design エージェント

| タスクの種類 | 必須リソース |
|-----------|-------------------|
| あらゆるデザイン操作 | execution-protocol.md + external-design-skills.md（サプライヤーを 1 つ選択） |
| デザインシステムの作成または改訂 | design-md-spec.md |
| 既存のサイトやアプリのリデザイン | redesign-protocol.md |
| デザイントークンの引き渡し | design-tokens.md |
| 実装後のプロダクトインターフェースのレビュー | product-interface-review.md |
| データテーブルやグリッドを中心に構成した画面 | data-grid.md |
| 画像、ブランドマーク、プレースホルダー | asset-strategy.md |
| デザイン監査または納品前の検証 | checklist.md |

### QA エージェント

| タスクの種類 | 必須リソース |
|-----------|-------------------|
| セキュリティレビュー | checklist.md（Security セクション） |
| パフォーマンスレビュー | checklist.md（Performance セクション） |
| アクセシビリティレビュー | checklist.md（Accessibility セクション） |
| 完全監査 | checklist.md（全セクション）。規格に基づくレビューが依頼された場合は iso-quality.md も |
| 定義済みメトリクスの比較 | experiments.md（条件付き） |

---

## オーケストレーターのプロンプト構成

オーケストレーターがサブエージェントのプロンプト（`oma-orchestration/resources/subagent-prompt-template.md`）を書くときは、タスクのデータだけを渡します。エージェントのロール、タスク ID、ワークスペース、許可されたパス、タスクの説明、受入基準、ロード条件付きのタスクリファレンス、重要な制約です。

- CLI ディスパッチでは、`oma agent spawn` が `execution-policy.md`、`result-contract.md`、担当の SKILL.md をすでに注入しているため、プロンプトでは繰り返しません。
- ネイティブディスパッチでは、ランタイムが提供していない場合に、それらのファイルと担当スキルのパスを渡します。
- error-playbook のセクションは失敗を実際に確認した後にだけ追加し、`runtime/memory-protocol.md` はエージェントが永続的なタスク状態を調整または再開する場合にだけ追加します。

このプロンプトでは不要なリソースを省き、タスクに使えるコンテキストを残します。

---

## セッションの証拠と振り返りレビュー

セッション記録には、重要な訂正、スコープの変更、やり直し、裁定済みのレビュー指摘を、証拠とともに残します。必要な明確化にペナルティはなく、質問、訂正、レビューの判断に点数を付けることもありません。

可能な場合は、既存のタスク結果を使ってください。設定済みのコーディネーションストアの配下に、別ファイルの `session-metrics-{sessionId}.md` を作るかどうかは任意です。失敗の繰り返しや依頼された振り返りは、学びを記録する根拠になり得ます。通常のチェックの失敗や、異議が出ている指摘が、自動的に学びになるわけではありません。過去のログは残し、新しい形式に書き換えないでください。

`oma stats` は、生産性と、記録された使用量・コストのサマリーを報告します。`oma retro` は、実際のゲート、ブロッカー、決定欠落の各イベントを提案にまとめます。どちらも、これらの Markdown 成果物をスコアに変換しません。

## タスク分解とコンテキストの復旧

依存関係と、独立して検証できる動作を軸に計画してください。固定のスプリント数、ファイル数、ターン数の見積もりは、レビューの深さや完了を決めるものではありません。テストとエラーハンドリングは、検証対象の動作と一緒に扱ってください。

停滞や有用なコンテキストの喪失を実際に確認した場合は、再開または再ディスパッチの前に、完了した作業、残りの基準、関連するパス、検証の証拠を保存してください。既存の作業を保持し、実行中の試行と重複しないようにしてください。ターン数と進捗の比率だけでは、リセットは必要ありません。

## 条件付きの計測と探索

定義済みのベースラインや実験の比較があると、計測のガイダンスが有効になります。テストや lint があるだけでは有効になりません。比較可能なメトリクスを、単位、方法、リビジョン、証拠とともに記録してください。必須の正確性チェックとセキュリティチェックは、引き続き独立しています。OMA には、デフォルトの複合的な計算式も、レターグレードのゲートも、スコアで発動するロールバックもありません。

実際の実験では、仮説、ベースラインと候補の証拠、必須のチェック、決定、担当ファイルを記録します。失敗の繰り返しは、既存の復旧予算の範囲内で別の仕組みを試す根拠になり得ます。実験の変更は分離し、無関係な編集は保持してください。統合した候補を検証してから、ゲートを再開してください。

---

## 関連ページ

- [エージェント](./agents.md)：スキルカタログ、ディスパッチロール、定義、ネイティブエージェントファイル
- [ワークフロー](./workflows.md)：スキルを読むスラッシュワークフロー
- [プロジェクト構造](./project-structure.md)：インストール後に `.agents/skills/` が置かれる場所
- [エージェントの結果と再開](../guide/agent-results-and-resume.md)：ネイティブの `oma agent begin` → `oma agent finish` のライフサイクル
- [スキル評価](../guide/skill-eval.md)
- 作成：`oma-skill-creation` スキルを使い、その後 `oma skill lint` と `oma skill audit` を実行します
