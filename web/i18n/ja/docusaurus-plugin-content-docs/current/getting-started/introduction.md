---
title: はじめに
sidebar_label: はじめに
description: スキルパッケージ、サブエージェント定義、段階的なスキル読み込み、IDEをまたぐ可搬性を備え、AIコーディングアシスタントを専門的なエンジニアリングチームに変える oh-my-agent の概要です。
---

# はじめに

oh-my-agent は、AI 搭載 IDE と CLI ツール向けのマルチエージェント・オーケストレーションフレームワークです。1つの AI アシスタントにすべてを任せるのではなく、スキルパッケージと標準ディスパッチロールに作業を振り分けます。リポジトリ内のサブエージェント定義ファイルが、ロールごとに 1 つずつ、実装、レビュー、計画、デバッグ、ドキュメント、リサーチ、インフラの役割を再利用できる形で提供します。`research-explorer.md` は標準の `explore` ロールに対応します。

OMA は、明示的に呼び出したとき、またはそのチェックを含むワークフローを選んだときに機械的なチェックを実行します。`oma verify agent <agent-type>` は選択したエージェント種別のチェックを実行し、`/oma-mode` は完了基準に対する [judge](./glossary.md#judge) ループを追加します。有効なベンダーの Stop フック（[停止ゲート](./glossary.md#stop-gate)）は、設定されたチェックが実行される間、ワークフローを継続できます。スキルを読み込んだだけでは受入は成立せず、通常のプロンプトだけで全ワークフローのゲートが自動実行されるわけでもありません。ワークフローの受入基準と生成されたファイルを使って、完了を判断してください。

システム全体は、プロジェクト内の可搬な `.agents/` ディレクトリに保存されます。Claude Code、Codex CLI、Antigravity CLI または IDE、Cursor、OpenCode など、サポート対象のツールを切り替えても、エージェント設定はコードと一緒に移動します。

まずは [セットアップを選ぶ](./choose-setup.md) から始めてください。いまのエージェントでタスク用にスキルを 1 つ読み込むか、フックとワークフロー用にランタイムのスキルプリセットを選ぶか、Claude Code プラグインをインストールします。一時的なスキルの読み込みが渡すのは、指示と補助ファイルです。CLI、プロジェクトルール、外部サービスの依存は、明示されたままです。ランタイムのインストールは、[SSOT](./glossary.md#ssot) とベンダー統合を作ります。

最初のタスクと、実際に観察したチェックは [クイックスタート](./quick-start.md) を使います。`oma doctor` はランタイムのインストールを確認します。[重要なデフォルト](./important-defaults.md) は、そのプロバイダーと設定を説明します。調整が必要で、参照するスキルがインストール済みなら、`/work` に進みます。

---

## マルチエージェントパラダイム

従来の AI コーディングアシスタントは、フロントエンド、バックエンド、データベース、セキュリティ、インフラを1つのプロンプトコンテキストで扱うことが多くあります。その結果、次の問題が起こります。

- **コンテキストの希薄化:** すべてのドメインの知識を読み込むと、コンテキストウィンドウを消費します。
- **担当範囲が不明確:** 複数ドメインにまたがるタスクで、各部分の境界が決まりません。
- **手動調整:** 複雑な機能では、ホストやユーザーが引き継ぎの順序を決める必要があります。

OMA はスキルにドメインを割り当て、タスクをエージェントへ振り分けます。

1. **各スキルには主なドメインがあります。** フロントエンドスキルは React/Next.js、shadcn/ui、TailwindCSS v4、FSD-lite アーキテクチャを扱います。バックエンドスキルは Repository-Service-Router パターン、パラメーター化クエリ、JWT 認証を扱います。ドメインの境界では重なりもあるため、2つ目のスキルや調整ワークフローが必要かどうかは、タスクの受入基準で判断してください。
2. **エージェントは並列で実行できます。** バックエンドエージェントが API を構築している間、フロントエンドエージェントは自分のワークスペースで作業できます。オーケストレーターは、実行単位で残るファイルと受領記録を通じて調整します。
3. **品質に関するガイダンスが組み込まれています。** スキルにはドメイン別のチェックリスト、エラー対応手順、[チャーター](./glossary.md#charter)規則があります。チャータープリフライトでコードを書く前に範囲を絞り、選択したワークフローに含まれる場合、または依頼した場合に QA レビューを実行します。

---

## 現在のカタログ: スキル、定義、ワークフロー

カタログでは、混同しやすい3つを分けています。

- [**スキル**](./glossary.md#skill)は `.agents/skills/*/SKILL.md` にあるドメイン知識パッケージです。自然言語の意図からルーティングし、リソースを段階的に読み込みます。
- [**エージェント定義**](./glossary.md#agent-definition)は `.agents/agents/` にあるファイルです。ベンダーのネイティブなサブエージェント人格を提供し、1つ以上のスキルを参照します。
- [**ワークフロー**](./glossary.md#workflow)は `.agents/skills/<name>/SKILL.md`（`metadata.oma-kind: workflow`）にあるプロセス定義です。`oma-mode`、`work`、`ultrawork` が[永続的](./glossary.md#persistent-workflow)で、残りはレポートまで実行して永続モードを維持しません。

以下では詳細なスキルカタログを保持します。名前や説明が変わった場合は、各 `SKILL.md` のフロントマターが最新の基準です。

リポジトリ内の定義ファイルは、ロールごとに 1 ファイルでランタイムロールをカバーします。`research-explorer.md` は `explore` に対応し、その他の定義ファイルは [エージェント](../core-concepts/agents.md)に掲載したロールに対応します。

### アイデア出し、アーキテクチャ、計画

| エージェント | 役割 | 主な機能 |
|-------|------|-----------------|
| **oma-brainstorm** | デザインファーストのアイデア出し | ユーザーの意図を探り、トレードオフ付きで2〜3の案を出し、コードを書く前にデザインドキュメントを作成します。`/brainstorm` ワークフローは Context、Questions、Approaches、Design、Blind Review、Documentation（`docs/decisions/`）、`/plan` への移行の7段階で進みます。 |
| **oma-architecture** | システムアーキテクチャスペシャリスト | モジュール、サービス、所有権の境界、トレードオフ分析、ステークホルダーの統合を扱います。診断ルーティング、design-twice 比較、ATAM 型のリスク分析、CBAM 型の優先順位付け、ADR 型の意思決定記録を使い、デフォルトでコストも考慮します。 |
| **oma-pm** | プロダクトマネージャー | 要件を依存関係付きの優先タスクに分解し、API コントラクトを定義します。オーケストレーターへのハンドオフとして `.agents/results/plan-{sessionId}.json` を出力し、タスクボードの作成と管理はオーケストレーターが担います。ISO 21500 の概念、ISO 31000 のリスク整理、ISO 38500 のガバナンスに対応します。 |

### 実装

| エージェント | 役割 | 技術スタックとリソース |
|-------|------|----------------------|
| **oma-frontend** | UI/UX スペシャリスト | React、Next.js、TypeScript、TailwindCSS v4、shadcn/ui、FSD-lite アーキテクチャ。ライブラリは luxon（日時）、ahooks または @mantine/hooks（フック）、es-toolkit（ユーティリティ）、Jotai/Zustand（クライアント状態）、orval が生成するフック経由の TanStack Query（サーバー状態）、@tanstack/react-form + Zod（フォーム）、better-auth（認証）、nuqs（URL 状態）です。リソースは `execution-protocol.md`、`tech-stack.md`、`tailwind-rules.md`、`snippets.md`、`angular-rules.md`、`error-playbook.md`、`checklist.md` です。 |
| **oma-backend** | API とサーバーのスペシャリスト | クリーンアーキテクチャ（Router-Service-Repository-Models）。スタックに依存せず、プロジェクトのマニフェストから Python/Node.js/Rust/Go/Java/Elixir/Ruby/.NET を検出します。認証には JWT + Argon2id を使います。同梱プリセットは Python（Advanced Alchemy 経由の SQLAlchemy 2 非同期、msgspec モデル、組み込み JWT 認証を備えた Litestar）、Node.js（NestJS + Prisma、Vitest でテスト）、Rust（Axum + SQLx）です。以前の FastAPI プリセットで導入したプロジェクトでは FastAPI を維持します。リソースは `execution-protocol.md`、`orm-reference.md`、`checklist.md`、`error-playbook.md` に加え、スタックリファレンス（`stack/` があればそれを使い、なければ対応する `variants/<language>/`）です。`/stack-set` で言語別の `stack/` リファレンスを生成できます。 |
| **oma-mobile** | クロスプラットフォームモバイル | 状態管理に Flutter、Dart、Riverpod/Bloc、API 呼び出しに interceptors 付き Dio、ナビゲーションに GoRouter を使います。クリーンアーキテクチャは domain-data-presentation です。Material Design 3（Android）と iOS HIG、60fps を目標にします。React Native、Swift ネイティブ iOS（iOS 17以降の SwiftUI + `@Observable`、API クライアントに Apple `swift-openapi-generator`、`App/Core/Features/Shared` 構成）、Kotlin ネイティブ Android（Jetpack Compose、Hilt、Ktor 上の生成 `*Api` クライアント）にも対応します。リソースは `execution-protocol.md`、`tech-stack.md`、`checklist.md`、`error-playbook.md` で、各プラットフォームの `stack.yaml`、`tech-stack.md`、`snippets.md`（画面、状態、データ層、API パターン）は `variants/<platform>/` に置かれます。`/stack-set` で生成された場合は `stack/` を、それ以外は対応するバリアントを読み込みます。 |
| **oma-db** | データベースアーキテクチャ | SQL、NoSQL、ベクトルデータベースのモデリングを扱います。スキーマ設計（デフォルトは3NF）、正規化、インデックス、トランザクション、キャパシティプランニング、バックアップ戦略を扱い、ISO 27001/27002/22301 を考慮した設計に対応します。リソースは `execution-protocol.md`、`document-templates.md`、`anti-patterns.md`、`vector-db.md`、`migration-playbook.md`、`query-tuning.md`、`iso-controls.md`、`checklist.md`、`error-playbook.md`、`examples.md` です。 |

### デザイン

| エージェント | 役割 | 主な機能 |
|-------|------|-----------------|
| **oma-design** | ビジュアルシステムとデザイン方針 | ビジュアルシステム、`DESIGN.md`、リデザイン方針（タイポグラフィ、レイアウト、カラー、モーション、インタラクションの設計判断）を定義またはレビューします。プロジェクトのデザイン意図を整理し、作業ごとに外部デザインスキルを1つ読み込みます（プロダクト UI には Interface Design、講評・監査・仕上げには Impeccable、その他の Web アートディレクションには Taste）。ドキュメントのみやトークン規約のタスクはローカルで完結します。既存のブランド、スタック、CJK フォント対応を維持し、アクセシビリティ目標のデフォルトは WCAG AA です。未確定の重要な選択についてのみ質問し、選択肢が開かれている場合のみ別案を提示します。実装コードは書かず、`oma-frontend` または `oma-mobile` に引き継ぎます。Stitch および getdesign の入力は任意です。リソースは `execution-protocol.md`、`external-design-skills.md`、`product-interface-review.md`、`redesign-protocol.md`、`design-md-spec.md`、`design-tokens.md`、`data-grid.md`、`asset-strategy.md`、`getdesign-fetcher.md`、`stitch-integration.md`、`checklist.md`、`error-playbook.md` です。 |

### インフラストラクチャ、DevOps、オブザーバビリティ

| エージェント | 役割 | 主な機能 |
|-------|------|-----------------|
| **oma-tf-infra** | Infrastructure as Code | AWS、GCP、Azure、Oracle Cloud を対象とするマルチクラウド Terraform。OIDC を優先する認証、最小権限 IAM、Policy as Code（OPA/Sentinel）、コスト最適化を扱います。ISO/IEC 42001 の AI 制御、ISO 22301 の継続性、ISO/IEC/IEEE 42010 のアーキテクチャドキュメントに対応します。リソースは `multi-cloud-examples.md`、`cost-optimization.md`、`policy-testing-examples.md`、`iso-42001-infra.md`、`checklist.md` です。 |
| **oma-dev-workflow** | モノレポのタスク自動化 | mise タスクランナー、CI/CD パイプライン、データベースマイグレーション、リリース調整、Git フック、pre-commit 検証を扱います。言語別の lint、format、typecheck ツールおよび commitlint の設定も行います。リソースは `mise-basics.md`、`tooling-profiles.md`、`validation-pipeline.md`、`example-task-wiring.md`（マイグレーション、API クライアント生成、i18n ビルド）、`release-coordination.md`、`troubleshooting.md` です。 |
| **oma-observability** | インテントベースのオブザーバビリティルーター | MELT+P シグナル（metrics/logs/traces/profiles/cost/audit/privacy）のカバレッジ、トランスポート調整（UDP/MTU、OTLP gRPC と HTTP、Collector トポロジー、サンプリング）、W3C Trace Context の伝播、SLO 管理と burn-rate アラート、インシデントフォレンジクス（6次元の局在化）、メタオブザーバビリティ（自己健全性、時刻同期、カーディナリティ、保持期間）を扱います。リソースはトリガーに応じて読み込まれ、ワークロード、プラグイン、運用要件に基づいて Fluentd、Fluent Bit、または OTel Collector を選択します。 |

### 品質とデバッグ

| エージェント | 役割 | 主な機能 |
|-------|------|-----------------|
| **oma-qa** | 品質保証 | OWASP Top 10 のセキュリティ監査、パフォーマンス分析、WCAG 2.2 AA のアクセシビリティ、コード品質レビューを行います。CRITICAL/HIGH/MEDIUM/LOW の重要度に `file:line` と修正コードを添付します。ISO/IEC 25010 の品質特性と ISO/IEC 29119 のテスト整合性に対応します。スキャナーによるスキャンやペネトレーションテストは `oma-security` が担当します。リソースは `execution-protocol.md`、`iso-quality.md`、`checklist.md`、`error-playbook.md` です。 |
| **oma-debug** | バグの診断と修正 | 再現を先に行います。根本原因分析、最小限の修正、必須の回帰テスト、類似パターンの検索を含みます。シンボル追跡にはコードインテリジェンス MCP ツール（`oma-code`、Serena または Gortex）を使います。リソースは `execution-protocol.md`、`bug-report-template.md`、`error-playbook.md` です。 |
| **oma-refactor** | 挙動を保ったリファクタリング | 特性テストの安全網で段階的な再構成を確認します。ホットスポット（複雑度 × 変更頻度）の特定、コードスメル/SATD の選択、失敗時の Mikado 法による復元、状態を持つ変更の expand-contract、挙動の変更を混ぜない小さなリファクタリングのステップを扱います。IDE のリネームや jscodeshift/ast-grep を使うエンジン優先の変換と、インストール済みの `lizard` / `radon` による指標を使います。成功基準は読みやすさであり、指標は代理値です。 |

### ローカライゼーション、調整、Git

| エージェント | 役割 | 主な機能 |
|-------|------|-----------------|
| **oma-translation** | コンテキストに応じた翻訳 | 翻訳方法は、意味と保護対象の構文を読む、レジスターを選ぶ、ターゲット言語で再構成する、必要な場合は著者の文体を保つ、の4段階です。ターゲット言語別プロファイル（`resources/lang/{code}.md`）にレジスターとタイポグラフィの規則があります。リソースは `translation-rubric.md`、`anti-ai-patterns.md`、`style-skills.md`、`lang/{ko,ja,zh,en}.md` です。 |
| **oma-orchestration** | 自動マルチエージェントコーディネーター | CLI サブエージェントを並列起動し、セッション、タスクボード、進捗、結果の永続ファイルで調整し、検証ループを監視します。上限は、同時に 3 エージェント、タスクごとに 3 回の試行（初回、再試行、探索仮説の合計）、変更ごとに 2 ラウンドのレビューです。タスク単位のスキル参照を選択し、コーディネーターのメモとして記録します。エージェント間レビューと任意のセッションの証拠も含みます。リソースは `subagent-prompt-template.md` です。 |
| **oma-scm** | ソフトウェア構成管理（SCM）と Git | ブランチ、merge/rebase/conflict、ワークツリー、ベースライン、リリース状態を扱います。安全なステージング付きの Conventional Commit メッセージも案内し、co-author の末尾情報は有効な `scm.co_author` 設定から取得します。 |

### 検索、レトロスペクティブ、ドキュメント処理

| エージェント | 役割 | 主な機能 |
|-------|------|-----------------|
| **oma-search** | 外部ソースの検索ルーター | リクエストごとに主ルートを1つ選択します。`docs`（Context7、必要に応じて公式サイト探索）、`web`（設定済みの `native`、`brave`、`exa` プロバイダー）、`code`（`gh`/`glab` 上の `oma search code`）、`fetch`（既知の URL）のいずれかです。ルート、実際のプロバイダー、本文の読み取り状況、裏付けとなる証拠、制約事項を添えてソースを返し、数値による信頼スコアは付けません。別のルートは証拠の不足を補う必要がある場合のみ追加し、明示的に指定したプロバイダーが失敗した場合は黙って置き換えずに報告します。フラグは `--docs`、`--code`、`--web`、`--strict`、`--wide`、`--gitlab` です。ローカルのコード探索には、設定済みのコードツールを使います。 |
| **oma-recap** | ツール横断の作業レトロスペクティブ | Grok、Claude、Codex、Qwen、Cursor、Antigravity の会話履歴を分析します。自然言語の日付や期間を解決し、作業内容ごと（3日以上の期間ではプロジェクトごと）にグループ化し、テーマを抽出し、日次や期間のサマリーをレンダリングします。CLI が要求された期間を30日で上限設定した場合も記録します。 |
| **oma-hwp** | HWP・Office → Markdown | `bunx kordoc@latest` で HWP/HWPX/HWPML、DOCX、XLSX、PPTX を変換します。見出し、ネストした表、脚注、ハイパーリンク、画像を保持し、表は GFM のパイプ表として書き出します。読み取り専用です。 |
| **oma-pdf** | PDF → Markdown | `uvx opendataloader-pdf` で PDF を変換します。見出し、表、リスト、画像を保持し、韓国語と英語のスキャンは `kordoc`、ほかの文字は OCR ハイブリッドモードを使い、Java 11 以降が必要です。 |

### 学術・リサーチ執筆

| エージェント | 役割 | 主な機能 |
|-------|------|-----------------|
| **oma-academic-writing** | 出版品質の学術文章 | エッセイ、レポート、アブストラクト、エグゼクティブサマリー、結論、文献レビューを執筆、改稿、監査します。文構造の指針（リズム、書き出し、段落の一貫性）、動詞の指針（`academic-verb-guide.md`: 正確な意味と根拠の強さ）、証拠の強さに合わせたヘッジ表現、アンチ AI 文体監査を適用します。判断前に与えられたルーブリックの制約を引用し、Claim-Evidence Map と逆向きアウトラインを使います。モードは `draft` / `revise` / `review` です。 |
| **oma-scholar** | 研究論文のサイドカー | Knows の `.knows.yaml` サイドカー仕様（v0.9.0 / `paper@1`）で学術論文を検索、生成、検証、レビュー、比較します。主張だけなら約700トークン、PDF 全体なら約10Kトークンで取得でき、`oma scholar search/resolve/get/lint` は knows.academy と OpenAlex を検索し、OpenAlex に結果がなければ Semantic Scholar を使います。捏造防止のため、未知のフィールドは推測せず省略します。 |

### セキュリティ

| エージェント | 役割 | 主な機能 |
|-------|------|-----------------|
| **oma-security** | セキュリティスキャンと検証 | アプリケーションのソース、エージェントスキル、MCP コンポーネントをスキャンし、指摘を検証してスキャンゲートを設定します。デフォルトでは、アプリケーションのソースや差分はエージェント自身が読み（Cloudflare `security-audit`、Deepsec や Cisco AI Deep SAST は、ユーザーが名指しするか費用に同意した場合に使います）、エージェントスキルのパッケージは Cisco Skill Scanner、MCP コンポーネントは Cisco MCP Scanner で確認します。ランタイムのペネトレーションテストにデフォルトエンジンはなく、スコープを限定した Web テスト環境へのペネトレーションテストは、レビュー済みのユーザー提供 ARTEX プラットフォーム上で ARTEX を明示的に要求した場合にのみ実行します。幅広い品質レビューには `oma-qa` を、修正にはドメインスキルを使います。 |

### ドキュメントとメタツール

| エージェント | 役割 | 主な機能 |
|-------|------|-----------------|
| **oma-docs** | ドキュメントの整合性検出 | `verify` モードは `docs/**/*.md` の壊れた参照（ファイルパス、スクリプト）を決定論的に確認し、0/1 を終了コードとして返します。`sync` モードは Git の差分を候補ドキュメントに対応付け、ホスト LLM によるパッチ案をドキュメントごとに確認してから適用します（自動適用はしません）。URL 確認は `lychee` に委ねます。CLI は構造化 JSON を出力し、ホスト LLM がすべての整理を担います（ベンダー SDK は呼び出しません）。`.agents/` は変更しません。 |
| **oma-skill-creation** | スキル作成スペシャリスト | OMA スキルを作成、更新、監査します。モデルが自力では知り得ないことだけを、実在するコマンドとファイルを使った 1 つの手順として書き、引き継ぎ先となる隣接スキルを挙げます。`oma skill lint` と `oma skill audit` で壊れた参照と説明の衝突を検出します。TF-IDF コサイン類似度は警告が60%以上、失敗が75%以上です。長い variant の詳細は `resources/` に移します。 |
| **oma-explanation** | 変更とトピックの解説 | 差分、PR、ブランチ、コミット範囲を Background、Intuition、Code、Quiz を含む自己完結型オフライン HTML の解説にまとめたり、トピックを1ページ構成のビジュアルシートとして説明したりします。モデルが下書きを作成し、`oma explain render` が `.agents/results/explain/` 配下にページを書き出し、`oma explain validate` が検証し、`oma explain render --open` がページを開きます。 |

### 市場調査

| エージェント | 役割 | 主な機能 |
|-------|------|-----------------|
| **oma-market** | コミュニティシグナル分析 | 上流の `last30days` エンジン（実際の投票数とコメント付きの Reddit、X、YouTube の文字起こし、TikTok、HN、Polymarket、GitHub、arXiv、Techmeme、Bluesky、Web など）を `oma market run` で実行します。エンジンは skills CLI でインストールします（`oma market update`）。oma は各実行を `detect-trap` でゲートし、意図（pain / trend / competitor / discovery）を分類し、SWOT / Porter's 5F / PESTEL のセクションを追加します。LAW に準拠したブリーフを 1 つ、`.agents/results/market/{slug}-{YYYYMMDD}.md` に出力します。 |

### メディアとコンテンツ生成

| エージェント | 役割 | 主な機能 |
|-------|------|-----------------|
| **oma-image** | マルチベンダー画像ルーター | 最初に使えるベンダーを使うか、すべてのベンダーを比較します。対象は Codex（ChatGPT OAuth 経由、CLI 優先）、Antigravity（`agy` CLI + Gemini Code Assist 経由）、Pollinations（API キー、画像の料金は pollen 残高から支払い）です。提供された情報と妥当なデフォルトからブリーフを確定して重要な未決定事項がある場合のみ質問し、Codexで最大5枚、Antigravityで最大3枚の参照画像、0.20ドル以上でのコスト確認ガードレール、再現用の `manifest.json` を備えます。設定は `.agents/oma-config.yaml` の `image:` に置かれます。CLI は `oma image generate`、`oma image edit`（Codex か Antigravity で画像を指示どおりに一か所変更）、`oma image doctor`、`oma image vendor list` です。 |
| **oma-slide** | アニメーション付き HTML デッキ生成 | 固定 1920×1080 ステージで、アンチ「AI スロップ」の差別化されたプレゼンデッキを作成し、ジオメトリを決定論的に検証して単一ファイルの HTML にまとめ、`oma slide` CLI で PDF/PNG/PPTX に出力します。スタイルプリセットと大胆なテンプレート、CJK の言語ごとのフォント、可視フォーカス必須、最大3回の自動修正検証ループを使います。画像は `oma-image` に委ね、Canva MCP のエクスポート・インポートは任意です。CLI は `oma slide create`、`oma slide style get`、`oma slide asset fetch-video`、`oma slide validate`、`oma slide bundle`、`oma slide export pdf|png|pptx` です。 |
| **oma-video** | ショート、解説、デモのルーター | `oma video` CLI でショート/リール（9:16）、解説（16:9）、人が録画するデモ（16:9）を作成します。決定論的なアセットバス（`script.json` → `timing.json` → `render-spec.json`）が、管理対象の HyperFrames コンポジターに入力されます。アセットプロバイダーはローカルのフォールバックを使う場合がありますが、コンポジションやツールチェーンの不足、レンダーエラーがあれば実行は失敗します。ストック映像は `--visual stock` で指定でき、スライドビジュアルには既存デッキを指す `visual.ref` が必要です。デモではマスク付きの納品用動画を得るために `--polish` が必要で、指定しない場合は生のキャプチャが出力されます。人によるキャプチャで認証情報を自動入力することはありません。設定は `.agents/oma-config.yaml` の `video:` に置かれます。 |
| **oma-voice** | ローカル優先の TTS と STT | 音声ファイルと文字起こしは `oma voice` 経由でローカルの Voicebox か VoiceStudio を、読み上げ通知は Voicebox の MCP を使い、クラウド呼び出しや1回ごとの料金はかかりません。TTS は WAV がデフォルトで、ローカルで MP3 に変換できます。長い TTS テキスト（50,000 文字まで）は Voicebox が分割し、STT は30分までで、音声ファイルと文字起こしはマニフェストを書き出します。 |

---

## 段階的開示モデル

oh-my-agent は、コンテキストウィンドウの枯渇を防ぐために2層のスキルアーキテクチャを使います。

**レイヤー1: SKILL.md（スキルがルーティングされたときに読み込み）**
エージェントの役割、ルーティング条件、コアルール、「使う場合／使わない場合」のガイダンスを含みます。エージェントが作業していないときに読み込まれるのは、この層です。

**レイヤー2: resources/（オンデマンド）**
実行プロトコル、技術スタックのリファレンス、コードスニペット、エラー対応手順、チェックリスト、例を含みます。エージェントがタスクに呼び出されたときに、タスクの種類に関係するリソースだけが読み込まれます（読むタイミングは `context-loading.md` にあります）。

どれだけコンテキストを節約できるかはスキルとタスクによって変わるため、数値を前提にせず測定してください。スクリプトと、その推定値が何を含むかは[トークン節約の計算](../core-concepts/skills.md#token-savings-math)を参照してください。

---

## `.agents/`: 単一の信頼できるソース（SSOT）

oh-my-agent に必要なものはすべて `.agents/` ディレクトリにあります。

```text
.agents/
├── oma-config.yaml   # Shared preferences and provider/model settings
├── mcp.json          # MCP server configuration
├── skills/           # Skill and workflow directories + _shared resources
│   ├── _shared/      # Core resources used by all agents
│   ├── oma-{skill}/  # Per-skill SKILL.md + resources/variants
│   └── {workflow}/   # Workflow SKILL.md (metadata.oma-kind: workflow)
├── agents/           # Subagent definitions
├── hooks/            # Hook sources, including core/triggers.json
├── rules/            # Project rules projected into vendor files
├── results/          # Plans (plan-{sessionId}.json) and agent results
└── state/            # Active workflow state files
```

`.claude/` ディレクトリは IDE 統合層としてだけ存在します。`.agents/` を指すシンボリックリンク、キーワード検出と HUD ステータスラインのフックを含みます。`.agents/state/memories/` はオーケストレーション中のランタイム調整状態を保存し、古いプロジェクトでは従来の `.serena/memories/` にフォールバックします。

この構成により、エージェント設定は次の性質を持ちます。
- **可搬:** IDE を切り替えても再設定は不要です。
- **バージョン管理可能:** `.agents/` をコードと一緒にコミットできます。
- **共有可能:** チームメンバーが同じエージェント設定を取得できます。

---

## サポートされる IDE と CLI ツール

oh-my-agent は、ネイティブのスキル／プロンプト読み込みまたは生成された統合ファイルを通じて、選択した AI 搭載 IDE と CLI で動作します。

| ツール | 統合方法 | 並列エージェント |
|---|---|---|
| **Claude Code** | ネイティブスキル + Agent tool | 真の並列処理には Agent tool |
| **Antigravity CLI/IDE** | スキルを自動読み込み。`agy` 用に MCP 設定を展開 | `oma agent spawn` |
| **Codex CLI** | スキルを自動読み込み | モデルを介した並列リクエスト |
| **Cursor** | スキルを自動読み込み。ルール、フック、エージェントは `.cursor/` | `Task` (`/agent-name`) + `oma agent spawn` |
| **OpenCode** | スキル + インプロセスプラグインブリッジ + 生成されたサブエージェント（`.opencode/agents/`） | `oma agent spawn --vendor opencode` |
| **Kimi Code CLI** | スキルを自動読み込み。フックは `~/.kimi-code/`、`oma-code` MCP はプロジェクト単位 | `oma agent spawn --vendor kimi` |

エージェントのスポーン方法は、ベンダー検出と有効な設定に応じて変わります。同じベンダーのランタイムではネイティブサブエージェントを使うことがあり、異なるベンダーでは `oma agent spawn` にフォールバックします。ディスパッチ規則は[並列実行](../core-concepts/parallel-execution.md)を参照してください。

---

## リクエストの流れ

キーワードフック、スキルインジェクター、Stop フックは、フック統合が有効なホストでだけ動作します。キーワードフックとスキルインジェクターは同じプロンプトに対して順番に実行され、それぞれが注入したコンテキストは結合されます。

```mermaid
flowchart TD
  P["User prompt"] --> SL{"Starts with a /command?"}
  SL -->|yes| WF["Workflow: .agents/skills/name/SKILL.md"]
  SL -->|no| KD["Keyword hook checks triggers.json"]
  KD -->|"explicit name of oma-mode, ultrawork, or work"| CTX["Inject OMA WORKFLOW context"]
  CTX --> WF
  KD -->|"then, unless a persistent workflow is active"| SI["Skill injector adds up to 3 skill hints"]
  SI --> HOST["Host picks skills by name, most hosts also by description"]
  WF --> SK["Skills: .agents/skills/*/SKILL.md"]
  HOST --> SK
  WF --> AG["Agents: native subagent or oma agent spawn"]
  AG --> GATE["Workflow gates: verify script, QA review, oma-mode judge"]
  GATE --> STOP["Stop hook keeps a persistent workflow open until done or 'workflow done'"]
```

出典：`.agents/hooks/core/keyword-detector.ts`（スラッシュコマンドのスキップ、明示的なモード名の照合）、`.agents/hooks/core/skill-injector.ts`、`.agents/hooks/core/persistent-mode.ts`、および `.agents/skills/*/SKILL.md` 配下のワークフローファイル。すべてのワークフローがすべてのゲートを持つわけではありません。`/work` は検証スクリプトを、`/review` は QA レビューを実行し、`/oma-mode` は [judge](./glossary.md#judge) を追加します。

---

## スキルルーティングシステム

ホストは、インストール済みスキルの名前（ほとんどのホストでは説明も）からスキルを選びます。OMA のルーティングマップ（`.agents/skills/_shared/core/skill-routing.md`）は、どのスキルがどの成果を担当するかを定義します。キーワードだけで判断せず、求められている成果とその依存関係でルーティングしてください。スキルを選んでも、ワークフローが開始されたり委任が承認されたりするわけではありません。

| 求められている成果 | 担当スキル |
|---|---|
| アプリケーション API、サーバー認証、サービス/データアクセスのロジック | oma-backend |
| スキーマ、マイグレーション設計、インデックス、クエリ調整、データベース運用 | oma-db |
| Web コンポーネント、ページ、フォーム、クライアント状態 | oma-frontend |
| モバイル画面、ウィジェット、プラットフォーム統合 | oma-mobile |
| システム境界、アーキテクチャのトレードオフ、ADR | oma-architecture |
| 誤った挙動の診断と修正 | oma-debug |
| 正確性、セキュリティ、アクセシビリティ、パフォーマンスのレビュー | oma-qa |
| ビジュアルシステム、DESIGN.md、再設計の方向性 | oma-design |
| 依頼されたアイデア出しや代替案の検討 | oma-brainstorm |
| 要件、依存関係、受入基準 | oma-pm |
| 依頼された専門エージェントの並列実行 | oma-orchestration |
| Git ブランチ、コミット、マージ、リポジトリ履歴 | oma-scm |

その他のドメインでは、ホストがインストール済みスキルから選びます。複数ドメインの作業に固定の順序はありません。未確定のアーキテクチャや製品の判断を先に解決し、共有する API コントラクトが使える状態になれば、バックエンドとクライアントの作業は並列に進められます。

---

## HUD ステータスライン

Claude Code で実行すると、oh-my-agent はステータスバーに `[OMA]` のステータスインジケーターを表示します。次を表示します。

- モデル名（例: Opus、Sonnet）
- 色分けされたコンテキスト使用率（緑 < 70%、黄 70〜85%、赤 > 85%）
- 永続ワークフローが実行中の場合は、その状態

HUD は Claude Code の `statusLine` フック機能を使う `.agents/hooks/core/hud.ts` で動作します。

### Command Code

Command Code には自由形式の `statusLine` コマンドがありません。入力欄の下の行は `~/.commandcode/settings.json` の構造化された `statusline` オブジェクトで、`/statusline` から設定します。OMA は Command Code のインストールまたはリンク時に、自分の `statusline` がまだない場合に限って**1 回だけ**デフォルトのレイアウトを初期設定します。OMA HUD に対応する組み込み項目（モデル、使用コンテキスト、Git ブランチ、およびバックグラウンドタスク・権限モード・IDE・プルリクエスト・taste・ショートカットヒントの各バッジ）と、右端に固定するフェーズモデルおよび `legacy-mods` グループを有効にします。既存の `statusline` は上書きせず、無関係な設定キーも保持します。`oma uninstall` がキーを削除するのは、内容が OMA の初期設定と完全に一致したままの場合だけで、自分で設定したり `/statusline` で変更したりした内容はそのまま残ります。

組み込み項目では表示できない情報（セッションコスト、5h/7d のレート上限、追加・削除行数、サブエージェントやキューの状態、実行中の OMA ワークフロー、トークン数、`[OMA]` ラベル）には、`cmd.ui.setStatus` を使う Command Code の mod セグメントが必要です。OMA はまだそのセグメントを同梱していません。コストやレート上限を含むベンダーのステータスラインデータは mod に渡されず、`oh-my-agent-commandcode` mod も `cmd mods add` で別途インストールするためです。初期設定の `legacy-mods` グループは有効になっているので、将来 mod セグメントが追加されても設定を変更せずに表示されます。

---

## 自動検出

ワークフローを起動するのはスラッシュコマンドです。通常のリクエストでは、oh-my-agent のフックシステムが `.agents/hooks/core/triggers.json`（`oma` バイナリにインライン化され、すべてのベンダーで共有されます）のキーワードテーブルに対して入力をスキャンします。対応言語は英語、韓国語、日本語、中国語、スペイン語、フランス語、ドイツ語、ポルトガル語、ロシア語、オランダ語、ポーランド語です。

- **スキルヒント**（例: 「run a security audit」）→ スキルインジェクターが一致するスキルを最大3つ挙げます。この注記は参考情報であり、ワークフローは開始しません
- **永続ワークフロー**（`oma-mode`、`work`、`ultrawork`）→ 通常のテキストからは、プロンプトにワークフローの明示的な名前が含まれる場合のみ開始します（例: `ultrawork: add rate limiting`）
- **その他のワークフロー** → 該当する `/command` からのみ開始します
- **情報を尋ねる入力**（例: 「ultrawork とは？」）→ フィルターリングされ、ワークフローは起動しません
- **明示的な `/command`** → 重複を避けるため、フックは検出をスキップします
- **実行中の永続ワークフロー** → 「workflow done」と言うまで、エージェントが早めに止まろうとすると作業に戻します

すべてのフックイベントは `oma hook run` の標準 ABI を通ります。ベンダーは `oma-hook.sh --vendor <v> --event <nativeEvent>` を起動し、インプロセスのハンドラーチェーンへ渡してベンダー固有の形式を標準出力に出します（常に終了コード0で、失敗時もエージェントを止めません）。

---

## クロスベンダーサポート

oh-my-agent は Claude Code に限定されません。フック対応ベンダーは同じ `oma hook run` ABI を共有し、拡張ベンダーはインプロセスブリッジを使います。

| ベンダー | フックの配送 | StatusLine |
|--------|--------------|------------|
| **Claude Code** | `oma-hook.sh --vendor claude --event UserPromptSubmit` / `PreToolUse` / `Stop` | `bun .agents/hooks/core/hud.ts`（直接実行、変更なし） |
| **Codex CLI** | `oma-hook.sh --vendor codex --event UserPromptSubmit` / `PreToolUse` / `Stop` | なし |
| **Qwen Code** | `oma-hook.sh --vendor qwen --event UserPromptSubmit` / `PreToolUse` / `Stop` | `ui.statusLine` 経由の `bun` パス |
| **Cursor** | `oma-hook.sh --vendor cursor --event beforeSubmitPrompt` / `preToolUse` / `stop`。新しいターミナル版（Grok Build 2）は Grok と同じ | なし |
| **Grok** | `oma-hook.sh --vendor grok --event UserPromptSubmit` / `PreToolUse` / `Stop` | なし |
| **Kiro** | `oma-hook.sh --vendor kiro --event userPromptSubmit` / `preToolUse` / `stop` | なし |
| **Kimi Code** | `oma-hook.sh --vendor kimi --event UserPromptSubmit` / `PreToolUse` / `Stop`（`~/.kimi-code/config.toml` のグローバル専用 `[[hooks]]`） | なし |
| **Antigravity** | `.agents/hooks.json` → `oma hook script --vendor antigravity` (`PreInvocation` / `PreToolUse` / `PostToolUse` / `Stop`) | `statusLine` → `~/.gemini/antigravity-cli/settings.json` |
| **CommandCode** | `oma-hook.sh --vendor commandcode --event SessionStart` / `PostToolUse` / `Stop` | 構造化 `statusline` 初期設定 → `~/.commandcode/settings.json`（組み込み項目。自由コマンドなし） |
| **OpenCode** | インプロセスブリッジ（`installOpencodePlugin`） → `oma hook run --raw` | なし |
| **pi** | インプロセスブリッジ（`installPiExtension`） → `oma hook run --raw` | なし |

`.agents/` ディレクトリが引き続き SSOT です。インストールは、選択したベンダーにスキル、ワークフロー、フック、エージェント定義をリンクまたは投影します。利用できる機能はベンダーによって異なります。同じベンダーのネイティブサブエージェントも、CLI で起動した異なるベンダーのエージェントも、同じソースを読みます。

---

## 次のステップ

- **[インストール](./installation.md):** 3つのインストール方法、プリセット、CLI 設定、検証
- **[エージェント](/docs/core-concepts/agents):** スキル、ディスパッチロール、承認と明確化のポリシーの詳細
- **[スキル](/docs/core-concepts/skills):** 2層アーキテクチャの説明
- **[ワークフロー](/docs/core-concepts/workflows):** トリガーとフェーズを含むすべてのワークフロー
- **[使い方ガイド](/docs/guide/usage):** 単一タスクから完全なオーケストレーションまでの実例
