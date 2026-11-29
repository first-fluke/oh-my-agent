---
title: 使い方ガイド
sidebar_label: OMAの使い方
description: 読者が先にタスクを選ぶための手順、単一スキルとマルチドメインの例、ワークフロー、自動検出、32 個のスキルパッケージ、CLI による並列実行、ダッシュボード、デフォルト、復旧を説明します。
---

# oh-my-agent の使い方

## クイックスタート

1. 対応する AI 搭載 IDE または CLI（Claude Code、Codex CLI、Cursor、Antigravity、OpenCode、Kimi、Kiro、Qwen など）でプロジェクトを開きます。
2. 選択したホストは `.agents/skills/` から[スキル](../getting-started/glossary.md#skill)をロードできます。有効なフックは自然言語のキーワードからスキルヒントを追加し、[ワークフロー](../getting-started/glossary.md#workflow)はスラッシュコマンド、または 5 つの永続モードの場合はその名前からのみ開始します。
3. やりたいことを自然言語で説明します。ホストまたは選択したワークフローがタスクを適切なスキルへルーティングします。
4. 複数のエージェントを使う場合は `/work` または `/orchestrate` を使います。

単一ドメインのタスクに特別な構文は必要ありません。[スキルとワークフローの選択ガイド](/docs/core-concepts/workflows#choosing-a-skill-or-workflow)で、単一スキル、`/oma-mode`、`/work`、`/orchestrate`、`/ultrawork`、`/ralph` のどれを選ぶか確認してください。セットアップは[クイックスタート](../getting-started/quick-start.md)を、プロバイダーを変更する前の確認事項は[重要なデフォルト](../getting-started/important-defaults.md)を参照してください。

## ガイドを選ぶ

| やりたいこと | 始め方 | ガイド |
|-----------|------------|-------|
| 1 つのドメインで 1 つの変更 | 通常のプロンプト（スキルルーティング） | [単一スキル](./single-skill.md) |
| API、UI、モバイル、データベースにまたがる機能 | `/work`（段階的）または `/orchestrate`（自動） | [マルチエージェントプロジェクト](./multi-agent-project.md) |
| エラーメッセージが出ているバグ | `/debug` とエラー内容、再現手順 | [バグ修正](./bug-fixing.md) |
| 実行中のエージェントを見守る | `oma dashboard terminal` | [ダッシュボード監視](./dashboard-monitoring.md) |
| エージェントの結果を監査または再開する | `oma agent resume SESSION_ID --dry-run` | [結果と再開](./agent-results-and-resume.md) |
| OMA ドキュメントの検索や移行 | `oma docs migrate --dry-run` | [成果物の配置](./artifact-layout.md) |
| 何かが失敗した | `oma doctor --json` | [トラブルシューティング](./troubleshooting.md) |

---

## 例 1：単純な単一タスク

**入力例：**
```text
Create a login form component with email and password fields, client-side validation, and accessible labels using Tailwind CSS
```

**実行されること：**

1. ホストが「form」「component」「Tailwind CSS」などのキーワードを手がかりに、リクエストを `oma-frontend` へルーティングします。
2. Layer 1（SKILL.md）にはエージェントの識別情報、コアルール、ライブラリ一覧がすでにロードされています。
3. Layer 2 のリソースがオンデマンドでロードされます。
   - `execution-protocol.md`：4 ステップのワークフロー（Analyze、Plan、Implement、Verify）
   - `snippets.md`：フォームと Zod のバリデーションパターン。スキルが提供する場合は既存コンポーネントのパターンも含む
<!-- oma-docs:ignore-start -->
4. エージェントが実装します。
   - TypeScript の React コンポーネント：`src/features/auth/components/login-form.tsx`
   - Zod のバリデーションスキーマ：`src/features/auth/utils/login-validation.ts`
   - Vitest テスト：`src/features/auth/utils/__tests__/login-validation.test.ts`
   - ローディングスケルトン：`src/features/auth/components/skeleton/login-form-skeleton.tsx`
<!-- oma-docs:ignore-end -->
5. エージェントがチェックリストを実行します。アクセシビリティ（ARIA ラベル、セマンティック HTML、キーボード操作）、モバイルビューポート、パフォーマンス（CLS なし）、エラーバウンダリを確認します。

**期待される結果：** プロジェクトが対応するチェックを実行できる場合、スコープを限定した TypeScript の React コンポーネント、バリデーション、テスト、アクセシビリティの根拠が得られます。実際に実行されるファイルとチェックは、プロンプトと選択したワークフローで決まります。

---

## 例 2：マルチドメインプロジェクト

**入力例：**
```text
Build a TODO app with user authentication, task CRUD, and a mobile companion app
```

**実行されること：**

1. このリクエストはフロントエンド、バックエンド、モバイルにまたがります。その範囲から、ホストエージェントは調整方法を提案できます。
2. キーワード検出フックはこの文からはワークフローを開始しません。起動するのは `orchestrate`、`ultrawork`、`work`、`ralph` のみで、プロンプトにモード名が含まれている場合だけです。リクエストをマルチドメインとして分類することもありません。使いたいワークフローを明示的なコマンドで選んでください。

**`/work` を使う場合（ユーザーが段階ごとに制御）：**

```text
/work Build a TODO app with user authentication, task CRUD, and a mobile app
```

3. **Step 1、PM エージェントが計画します。**
   - ドメインを特定：バックエンド（認証 API、タスク CRUD）、フロントエンド（ログイン、タスクリスト UI）、モバイル（Flutter アプリ）
   - API コントラクトを定義：`POST /auth/register`、`POST /auth/login`、`POST /auth/refresh`、`GET /tasks`、`POST /tasks`、`PUT /tasks/:id`、`DELETE /tasks/:id`
   - 優先度ティアごとのタスク分解を作成（小さいティアから先に実行）：
     - Tier 1：バックエンド認証 API、バックエンドのタスク CRUD API
     - Tier 2：フロントエンドのログイン/登録、フロントエンドのタスクリスト、モバイルの認証画面、モバイルのタスクリスト
     - Tier 3：QA レビュー
   - `.agents/results/plan-{sessionId}.json` に保存

4. **Step 2、プランをレビューします。** エージェントはプランを提示し、既存の承認範囲で続行します。確認するのは、未決定の重要な事項や、新しい承認が必要な操作だけです。

5. **Step 3、優先度ティアごとにエージェントをスポーンします。**
   ```bash
   # Tier 1 (parallel). Task IDs come from .agents/results/plan-session-todo-01.json
   oma agent spawn backend "JWT auth API + task CRUD endpoints" session-todo-01 --task-id api-auth -w ./apps/api &
   oma agent spawn db "User and task schema design" session-todo-01 --task-id db-schema &
   wait

   # Tier 2 (parallel, after tier 1 completes)
   oma agent spawn frontend "Login, register, task list UI" session-todo-01 --task-id web-ui -w ./apps/web &
   oma agent spawn mobile "Auth and task screens" session-todo-01 --task-id mobile-ui -w ./apps/mobile &
   wait
   ```

   `--task-id` はセッションプランのタスク `id` と一致させる必要があります。省略するとタスク ID はエージェント ID になり、プランのあるセッションはプランに含まれない ID を拒否します（`Unknown plan task`）。プランのないアドホックなセッションでは省略できます。

6. **Step 4、QA エージェントがレビューします。**
   - セキュリティ：OWASP Top 10 への準拠（JWT 検証、CSRF、SQL インジェクションの確認）
   - パフォーマンス：N+1 クエリの確認、ページネーションの検証
   - アクセシビリティ：すべてのフロントエンドコンポーネントで WCAG 2.2 AA
   - ドメイン間：フロントエンド、モバイル、バックエンドの API コントラクトの整合性

7. **Step 5、反復します。** QA が CRITICAL な問題を見つけたら、QA レポートを添えて担当エージェントを再スポーンします。

---

## 例 3：バグ修正

**入力例：**
```text
There's a bug. Clicking the save button shows "Cannot read property 'map' of undefined" in the task list
```

**実行されること：**

Serena では、`initial_instructions` でセッション ID を取得し、その ID を `serena_repl` に渡します。

1. 「bug」「error」「Cannot read property」などのキーワードで `oma-debug` が自動的に起動します。
2. **Step 1、収集：** エラーメッセージとコンテキストを取り込みます。
<!-- oma-docs:ignore-start -->
3. **Step 2、再現：** Serena REPL の `s.fs.search_for_pattern` が `src/features/tasks/components/task-list.tsx` の `.map()` 呼び出しを見つけます。
<!-- oma-docs:ignore-end -->
4. **Step 3、診断：** `s.lsp.find_referencing_symbols` でデータの流れを追跡します。
   - `useQuery` フックが API からタスクを取得する
   - データの到着前にコンポーネントが描画される
   - ローディング中は `tasks` が `undefined` になる
   - 根本原因：`.map()` の前にローディング状態を確認していない
5. **Step 4、修正案：** ローディング状態の確認と null ガードを追加する最小変更を提示します。
6. **Step 5、実装：**
   - データ取得中にローディングスケルトンを表示
   - null チェックを追加：`tasks?.map()` またはローディング中の早期 return
   - `tasks` が `undefined` のときも正しく描画できることを確認する回帰テストを作成
7. **Step 6、類似パターンのスキャン：** `s.fs.search_for_pattern` で、`undefined` の可能性がある配列に対する他の `.map()` 呼び出しを検索します。
   - `user-list.tsx`、`comment-list.tsx`、`notification-list.tsx` に似たパターンを 3 件見つける
   - 同じ修正パターンを先回りして適用する
8. **Step 7、記録：** 根本原因、修正、予防策を含むバグレポートを `.agents/results/bugs/` に書き込みます。

---

## 例 4：デザインシステム

**入力例：**
```text
/design Define a dark, premium visual system for my B2B SaaS analytics product. English and Korean, WCAG AA.
```

**実行されること：**

1. **スキルを読み込む：** ワークフローが `oma-design` スキルとその実行プロトコルを読み込みます。サプライヤー選定とプロジェクトのデザインコントラクトはスキルが担います。
2. **スコープとコンテキストを確定する：** リクエストはデザインシステム文書として分類されます。既存の `DESIGN.md`、存在する場合は `.design-context.md`、ブランド資料、対応言語、対象 UI を読み込み、既存の UI ライブラリ、テーマファイル、トークンを探します。既存プロダクトの場合は、まず維持（Preserve）か刷新（Overhaul）かを確定します。結果に大きく影響し、かつリクエストとコードベースから分からない選択肢についてだけ質問します。このプロンプトにはすでに対応言語、対象ユーザー、アクセシビリティ目標が示されているため、追加の質問は行いません。
3. **指針を選び参照を集める：** 作業に応じて外部デザインスキルを 1 つ選択します（ダッシュボードや SaaS プロダクト UI には Interface Design、その他の新規 Web アートディレクションには Taste、既存 UI の講評や仕上げには Impeccable）。指定されたベンダーシード、Stitch 操作、アセット指針、データグリッド規則はタスクで必要な場合のみ読み込みます。
4. **方向性を決める：** 選んだ指針をプロジェクトの根拠に適用します。別案を提示するのは未決定の選択が結果に大きく影響する場合のみで、すでに選ばれている方向性はそのまま使います。どの方向性も、ブランド、韓国語向けの CJK フォント対応、既存の実装スタック、最小対応ビューポートからのレスポンシブ挙動、WCAG AA の範囲に収まります。
5. **成果物を作成する：** セクション 9（Agent Prompt Guide）を含む全 9 セクションで `DESIGN.md` を新規作成または更新します。トークンはプロジェクト既存のトークン体系とテーマ形式へセマンティックロールを対応付け、並立する設定は増やしません。実装コードは書きません。
6. **検証して引き継ぐ：** 該当するチェックリスト項目を確認し、検査した対象を明記します。描画済みの実装が必要なチェックは手順を明記したうえで未実行のままにします。レポートに成果物一覧、選択したルート、検証結果、残る制約を記載し、`oma-frontend`（Web）または `oma-mobile`（ネイティブ）へ実装を引き継ぎます。

---

## 例 5：CLI による並列実行

```bash
# Single agent for a simple task
oma agent spawn frontend "Add dark mode toggle to the header" session-ui-01

# Three agents in parallel for a full-stack feature
oma agent spawn backend "Implement notification API with WebSocket support" session-notif-01 -w ./apps/api &
oma agent spawn frontend "Build notification center with real-time updates" session-notif-01 -w ./apps/web &
oma agent spawn mobile "Add push notification screens and in-app notification list" session-notif-01 -w ./apps/mobile &
wait

# After editing .agents/agents/ or workflows, regenerate vendor-native files
oma link claude codex antigravity

# Monitor while agents work (separate terminal)
oma dashboard terminal        # Terminal UI with live table
oma dashboard web             # Web UI; prints http://127.0.0.1:9847/

# After implementation, run QA
oma agent spawn qa "Review notification feature across all platforms" session-notif-01

# Check session statistics after completion
oma stats get
```

現在のランタイムが `.agents/oma-config.yaml` の対象ベンダーと一致する場合、ワークフローはネイティブサブエージェントを優先します。

- Claude Code -> `.claude/agents/*.md`
- Codex CLI -> `.codex/agents/*.toml`
- Qwen Code -> `.qwen/agents/*.md`（Agent ツールの `subagent_type` で選択）
- Antigravity CLI/IDE -> `agy` 経由の `oma agent spawn`

ベンダーをまたぐタスクと `model_preset: free` では `oma agent spawn` を使います。ネイティブディスパッチでも、検証の証拠を記録するには[結果ライフサイクル](./agent-results-and-resume.md)が必要です。

---

## 例 6：最高品質のための ultrawork

**入力例：**
```text
/ultrawork Build a payment processing module with Stripe integration
```

**実行されること（5 フェーズ、17 ステップ、12 個の分離レビュー）：**

**Phase 1、PLAN（Step 1〜4、PM エージェントがインラインで実行）：**
- Step 1：タスク分解、API コントラクト、依存関係を含むプランを作成
- Step 2：プランレビュー（すべての要件が対応付いているか確認）
- Step 3：メタレビュー（レビューが十分だったかを自己検証）
- Step 4：過剰エンジニアリングレビュー（MVP に集中し、不要な複雑さを避ける）
- PLAN_GATE：プランを文書化し、前提を列挙し、スコープを承認

**Phase 2、IMPL（Step 5、開発エージェントをスポーン）：**
- バックエンドエージェントが Stripe 統合（Webhook、冪等性、エラーハンドリング）を実装
- フロントエンドエージェントがチェックアウトフローと決済状態 UI を作成
- Step 5.2：定義された計測比較が必要な場合だけ、ベースラインを記録
- IMPL_GATE：適用対象のチェックとテストが通り、計画したファイルだけを変更。ビルドチェックは明示的に依頼された場合だけ実行

**Phase 3、VERIFY（Step 6〜8、QA エージェントをスポーン）：**
- Step 6：整合性レビュー（実装がプランに一致するか）
- Step 7：セキュリティ/バグレビュー（OWASP、npm audit、Stripe のセキュリティベストプラクティス）
- Step 8：改善/回帰レビュー（回帰がないか）
- VERIFY_GATE：CRITICAL ゼロ、HIGH ゼロ、適用対象のプロジェクト計測目標を満たす

**Phase 4、REFINE（Step 9〜13、Refactor エージェントをスポーン）：**
- Step 9：大きなファイル（500 行超）と関数（50 行超）を分割
- Step 10：統合/再利用レビュー（重複ロジックをなくす）
- Step 11：副作用レビュー（`s.lsp.find_referencing_symbols` でカスケード影響を追跡）
- Step 12：変更全体のレビュー（命名の一貫性、スタイルの整合性）
- Step 13：デッドコードを整理
- REFINE_GATE：未解決の計測上の回帰がなく、コードが整理されている

**Phase 5、SHIP（Step 14〜17、QA エージェントをスポーン）：**
- Step 14：コード品質レビュー（lint、型、カバレッジ）
- Step 15：UX フロー検証（決済ユーザージャーニーを端から端まで）
- Step 16：関連課題レビュー（最終的なカスケード影響の確認）
- Step 17：デプロイ準備（シークレット管理、マイグレーションスクリプト、ロールバック計画）
- SHIP_GATE：すべてのチェックが通る。既存の承認を引き継ぎ、公開やデプロイにはその操作への承認が必要

---

## すべてのワークフローコマンド

| コマンド | 種類 | 内容 | 使う場面 |
|---------|------|------|---------|
| `/oma-mode` | 永続 | 目標を受け取ってルートを選び、実行し、完了条件が満たされるか上限に達するまで続行 | ワークフローを選ぶ代わりに目標を任せたい場合 |
| `/orchestrate` | 永続 | プランをロードまたは作成し、モニタリングと検証を伴う並列実行を委任 | 自動並列調整に適した独立タスク |
| `/work` | 永続 | 承認済み範囲で、PM のプラン、並列実装、結果全体に対する 1 回の QA を進める | 複数ドメインにまたがる機能で、PM 主導の流れにしたい場合 |
| `/ultrawork` | 永続 | 12 個の分離レビューを含む 5 フェーズ、17 ステップの品質ワークフロー | 最高品質のデリバリー、プロダクションに重要なコード |
| `/plan` | 非永続 | PM 主導のタスク分解、API コントラクト、`docs/plans/work/` の追跡付きプラン成果物（連番 `NNN-name.md`、ライフサイクル用 Status フィールド） | 複雑なマルチエージェント作業の前、追跡が必要な複雑な機能 |
| `/brainstorm` | 非永続 | 2〜3 のアプローチを比較検討し、`docs/decisions/` にドラフトを作成 | 実装方針を決める前 |
| `/deepinit` | 非永続 | プロジェクト全体の初期化（AGENTS.md、ARCHITECTURE.md、docs/） | 既存のコードベースに oh-my-agent を設定するとき |
| `/review` | 非永続 | QA パイプライン（OWASP セキュリティ、パフォーマンス、アクセシビリティ、コード品質）。スコープはリクエストから取得し、指定がなければ現在の変更がデフォルト | マージ前、デプロイ前のレビュー |
| `/security` | 非永続 | `oma-security` を通じて、アプリケーションのソース、エージェントスキル、MCP コンポーネントをスキャンし、指摘を検証してセキュリティゲートを設定。スコープを限定した Web テスト環境へのペネトレーションテストは、レビュー済みのユーザー提供ランタイムプラットフォームに対してのみ実行 | リリース前、またはセキュリティスキャンやゲートが必要な変更のとき |
| `/debug` | 非永続 | 再現、診断、修正、回帰テスト、スキャンを行う構造化デバッグ | バグやエラーの調査 |
| `/design` | 非永続 | デザインタスクのスコープを定め、該当するデザイン指針を選び、`oma-design` を通じて指摘事項、`DESIGN.md`、リデザイン方針、またはデザイントークンを提供 | ビジュアルシステムの定義やレビュー、UI の再設計、デザイン監査 |
| `/scm` | 非永続 | Git（ブランチ、マージ、競合、ワークツリー、ベースライン）と Conventional Commit 生成を自動的に型・スコープ検出して扱う | コード変更後、リポジトリ構成の管理 |
| `/stack-set` | 非永続 | プロジェクトの技術スタックを自動検出し、バックエンド、フロントエンド、またはモバイル（Swift / Kotlin / Flutter / RN）のリファレンスを生成 | 言語固有のコーディング規約を設定するとき |
| `/architecture` | 非永続 | アーキテクチャの診断、比較、意思決定記録 | 境界をレビュー、アーキテクチャを選択するとき |
| `/convert` | 非永続 | ドキュメント変換を適切なスキルへルーティング | HWP/HWPX または PDF の変換 |
| `/docs` | 非永続 | ドキュメントの検証と、差分対象の同期提案 | コードベースに対してドキュメントを確認するとき |
| `/explain` | 非永続 | コード変更またはトピック向けのオフライン HTML 解説を生成し、`oma explain validate` で検証、`oma explain render --open` で開く | 差分、PR、ブランチ、コミット範囲の解説やトピックの説明 |
| `/recap` | 非永続 | 対応する AI ツールの履歴を要約 | 日次または期間の振り返り |
| `/schedule` | 非永続 | エージェントの定期ジョブを登録 | 夜間のリキャップ、スキャン、定期メンテナンス |
| `/video` | 非永続 | スクリプト、ナレーション、映像から再現可能な動画を作成 | ショート、解説、デモ |
| `/ralph` | 永続 | `/oma-mode` の非推奨エイリアス | `/oma-mode` |

---

## 自動検出の例

キーワードフックが起動するのは 5 つの永続モードのみで、プロンプトにモード名が含まれている場合だけです。他のワークフローはそれぞれのスラッシュコマンドから開始します。

| 入力 | 検出されるワークフロー | 言語 |
|------|------------------|------|
| "Orchestrate this deployment." | `/orchestrate` | English |
| "orquestar este trabajo" | `/orchestrate` | Spanish |
| "ultrawork this refactor" | `/ultrawork` | English |
| "ulw로 고쳐줘" | `/ultrawork` | Korean |
| "Switch to work mode for this refactor." | `/work` | English |
| "work workflow로 진행해줘" | `/work` | Korean |
| "ralph this task" | `/ralph` | English |
| "랄프로 끝까지 해줘" | `/ralph` | Korean |

「plan the authentication feature」「fix the login bug」「do everything in parallel」「don't stop until it's done」のような文では、ワークフローは開始しません。

**情報を尋ねる入力は除外されます。**

| 入力 | 結果 |
|------|--------|
| "what is orchestrate?" | ワークフローを起動しない（情報パターン：「what is」） |
| "explain how /plan works" | ワークフローを起動しない（情報パターン：「explain」） |
| "어떻게 사용해?" | ワークフローを起動しない（情報パターン：「어떻게」） |
| "レビューとは何ですか" | ワークフローを起動しない（情報パターン：「とは」） |

---

## 32 スキルのクイックリファレンス

インストーラーの `all` プリセットは、現在のレジストリに従います。この表は各スキルを主な用途で分類しています。境界では別のスキルと連携できます。

| スキル | 得意なこと | 主な出力 |
|-------|---------|---------------|
| **oma-academic-writing** | 学術的な執筆、改稿、アンチ AI レビュー | 出版向けの文章と主張/根拠の改稿 |
| **oma-architecture** | システム境界、トレードオフ、ADR | `.agents/results/architecture/` のレポート、`docs/decisions/` の意思決定記録 |
| **oma-backend** | API、認証、サーバーロジック、マイグレーション | Router / Service / Repository の変更と検証 |
| **oma-brainstorm** | 曖昧なアイデアとアプローチ比較 | `docs/decisions/` の決定ドラフト |
| **oma-db** | スキーマ設計、ERD、クエリ調整、容量計画 | スキーマ文書、マイグレーション、復旧計画 |
| **oma-debug** | バグの再現と根本原因分析 | 最小修正、回帰の根拠、類似パターンスキャン |
| **oma-security** | ソース、エージェントスキル、MCP のセキュリティスキャン。ペネトレーションテストはレビュー済みのユーザー提供ランタイムプラットフォームに対してのみ実施 | 検証済みの指摘とスキャンゲートの設定 |
| **oma-design** | ビジュアルシステム、`DESIGN.md`、リデザイン方針、UI デザインレビュー | デザイン決定または指摘事項、システム変更時の `DESIGN.md`、実装への引き継ぎ |
| **oma-dev-workflow** | CI/CD、モノレポ、マイグレーション、リリース自動化 | ワークフロー設定とリリースチェック |
| **oma-docs** | 壊れた参照とドキュメントドリフト | 検証レポートまたは差分対象の同期候補 |
| **oma-explanation** | 差分、PR、ブランチ、コミットの解説やトピックの説明 | オフライン HTML 解説（変更の場合は Background、Intuition、Code、Quiz） |
| **oma-frontend** | UI コンポーネント、フォーム、ページ、Angular / React のスタイリング | フロントエンドの変更と関連チェック |
| **oma-hwp** | HWP / HWPX / HWPML の変換 | 見出し、表、画像、リンクを含む Markdown |
| **oma-image** | 画像生成とビジュアルアセット | マニフェスト付きの再現可能な画像実行 |
| **oma-market** | ペインポイント、トレンド、競合、発見調査 | フレームワーク付き LAW 準拠の調査ブリーフ |
| **oma-mobile** | Flutter、React Native、Swift iOS、Kotlin Android の作業 | モバイル画面、状態、プラットフォーム統合、テスト |
| **oma-observability** | トレース、メトリクス、ログ、プロファイル、SLO、インシデントフォレンジック | レイヤー化したオブザーバビリティの推奨または実装指針 |
| **oma-orchestration** | 自動並列エージェント実行 | 調整済みプラン、メモリ更新、結果収集 |
| **oma-pdf** | PDF 変換と OCR 対応の抽出 | 読み順、表、リスト、画像を保った Markdown |
| **oma-pm** | 要件、タスク分解、API コントラクト | `.agents/results/plan-{sessionId}.json` とタスクボード |
| **oma-qa** | セキュリティ、パフォーマンス、アクセシビリティ、品質レビュー | 重要度と修正根拠付きの指摘レポート |
| **oma-recap** | ツール横断の作業振り返り | `.agents/results/recap/` の日次または期間リキャップ |
| **oma-refactor** | 挙動を保った再構成 | 特性テストと品質根拠を伴うリファクタリング変更 |
| **oma-scholar** | 学術検索と論文サイドカー | 検証済み `.knows.yaml` サイドカーの操作 |
| **oma-scm** | Git ブランチ、ワークツリー、ベースライン、コミット規約 | SCM プランまたは Conventional Commit の出力 |
| **oma-search** | 外部ドキュメント、Web ソース、リモートコード、既知 URL の読み取り | ルート、プロバイダー、根拠、制約を添えた出典付きソース |
| **oma-skill-creation** | OMA スキルの作成と監査 | SSL-lite 形式のスキルファイルと `oma skill audit` の結果 |
| **oma-slide** | HTML プレゼンテーションとエクスポート | 検証済みのバンドル HTML、PDF、PNG、PPTX |
| **oma-tf-infra** | Terraform インフラ、IAM、Policy-as-Code | Terraform モジュール、プラン、統制 |
| **oma-translation** | UI、ドキュメント、マーケティングのローカライズ | 文脈を保った翻訳コンテンツ |
| **oma-video** | ショート、解説、デモ | アセットとマニフェスト付きの再現可能な動画実行 |
| **oma-voice** | ローカル TTS、STT、ボイスオーバー | マニフェスト付き音声または文字起こし成果物 |

---

## ダッシュボードのセットアップ

```bash
oma dashboard terminal   # live table in this terminal; Ctrl+C to exit
oma dashboard web        # prints http://127.0.0.1:9847/; open it in a browser
```

どちらのコマンドも、カレントディレクトリ配下の進捗用の `.agents/state/memories/` と、`result-*.md` レポート用の `.agents/results/` を監視します。別のプロジェクトを監視するには `--project-root <path>` を渡します。`MEMORIES_DIR` を設定すると、ダッシュボードはその単一のカスタムディレクトリだけを参照します。エージェントの表には 4 つの列があります。

| 列 | ソース |
|--------|--------|
| Agent | `task-board.md`、またはメモリファイルから見つかったエージェント名 |
| Status | ターミナルの記号：● 実行中（緑）、✓ 完了（シアン）、✗ 失敗（赤）、○ ブロック（黄）、◌ 保留（淡色） |
| Turn | エージェントの `progress-<agent>*.md` ファイルにある `turn: N` |
| Task | タスクボードまたはエージェントのファイルにあるタスクの内容 |

表の下には、どちらのダッシュボードも、最近更新された 5 つのメモリファイルから最新のアクティビティを一覧表示します。レイアウト、データソース、復旧手順は[ダッシュボード監視](./dashboard-monitoring.md)を参照してください。

---

## 主要コンセプトの解説

### Progressive disclosure

スキルはトークンを節約するために 2 層でロードされます。Layer 1（`SKILL.md`）はホストがスキルをルーティングしたときにコンテキストへ入り、インジェクターが渡すのは本文ではなくパスです。Layer 2（`resources/`）はタスクに必要なときだけ読まれます。難易度が決めるのはソフトな予算で、読むファイルの一覧ではありません。節約量はスキルとタスクによって変わるため、数値を前提にせず測定してください。スクリプトと、その推定値が何を含むかは[トークン節約の計算](../core-concepts/skills.md#token-savings-math)を参照してください。

### トークン最適化

段階的開示に加えて、oh-my-agent は次の方法でトークンを最適化します。
- `s.lsp.find_symbol(..., include_body=True)` で作業に必要なコードを読みます。
- **遅延リソースロード：** エラープレイブックはエラー時だけ、チェックリストは検証時だけ読む
- **難易度による分岐：** Simple タスクは分析を省略し、最小限のチェックリストを使う
- **進捗追跡：** エージェントが読んだファイルを記録し、再読を防ぐ

### CLI スポーン

`oma agent spawn` を実行すると CLI は次の処理を行います。
1. 明示的なオプション、エージェントのオーバーライド、モデルプリセット、設定済みのフォールバックに基づいてロールのベンダーを解決
2. `.agents/skills/_shared/runtime/execution-protocols/{vendor}.md` からベンダー固有の実行プロトコルを注入
3. SKILL.md のコアルール、実行プロトコル、タスクに関係するリソースを使ってエージェントのプロンプトを構成
4. エージェントを独立した CLI プロセスとしてスポーン
5. `.agents/state/agent-runs/` に構造化された受領記録を保存し、申告パスを注入
6. エージェントが構造化された結果の申告を書き、人間向けの進捗と結果の Markdown は補足として保存

### プロジェクトメモリストア

エージェントは `.agents/state/memories/` の永続ファイル（古いプロジェクトでは `.serena/memories/` にフォールバック）で調整します。このディレクトリにはセッション概要、タスクボード、進捗、教訓、実験記録が保存されます。人間向けの `result-{agentId}-{taskId}-{runId}-{sessionId}.md` レポートは `.agents/results/` に置かれます。CLI スポーンでは `.agents/state/agent-runs/` の構造化された受領記録と申告が引き続き正本であり、凍結された実行プランは `.agents/state/agent-plans/` に残ります。エージェントはネイティブのファイルツールでこれらのファイルを読み書きし、ツールの対応付けは `.agents/mcp.json → memoryConfig.tools` で設定できます。

### ドキュメントとレポート

アプローチの提案や ADR には `docs/decisions/` を使い、`draft`、`accepted`、`superseded` などの `Status` フィールドを付けます。UI デザインは `DESIGN.md` に置きます。作業プランは `docs/plans/work/`、採用された API コントラクトは `docs/plans/contracts/` に置きます。

実行レポートやコントラクトのドラフトは `.agents/results/` に置きます。ドキュメントが保守対象のリファレンスになった場合は、対応する `docs/` ディレクトリへ移動し、元の場所にリンクを残してください。完全な配置と移行コマンドは[成果物の配置](./artifact-layout.md)を参照してください。

### ワークスペース

<!-- oma-docs:ignore-start -->
`agent spawn` の `-w` フラグはエージェントを特定のディレクトリに分離します。これは並列実行で重要です。ワークスペース分離なしに実行すると、2 つのエージェントが同じファイルを同時に変更して競合が起こります。標準的なワークスペース構成は `./apps/api`（バックエンド）、`./apps/web`（フロントエンド）、`./apps/mobile`（モバイル）です。
<!-- oma-docs:ignore-end -->

---

## ヒント

1. **プロンプトを具体的にする。** 「JWT 認証、React フロントエンド、Express バックエンド、PostgreSQL を使う TODO アプリを作る」の方が、「アプリを作って」よりよい結果になります。

2. **並列エージェントにはワークスペースを使う。** 実行中のエージェント間の競合を防ぐため、必ず `-w ./path` を渡します。

3. **実装エージェントをスポーンする前に API コントラクトを固定する。** `/plan` を実行して、フロントエンドとバックエンドがエンドポイントの形に合意できるようにします。

4. **積極的にモニタリングする。** ダッシュボード用ターミナルを開き、すべてのエージェントが終わるまで問題を放置しないようにします。

5. **再スポーンで反復する。** エージェントの出力が不十分なら、元のタスクと修正内容を添えて再スポーンします。最初からやり直しません。

6. **タスクに合わせて調整方法を選ぶ。** 1 つのドメインなら単一スキルから始め、調整や明示的な品質プロセスが必要なら[選択ガイド](/docs/core-concepts/workflows#choosing-a-skill-or-workflow)を使います。

7. **曖昧なアイデアには `/plan` の前に `/brainstorm` を使う。** Brainstorm で意図とアプローチを整理してから、PM エージェントがタスクを分解します。

8. **新しいコードベースでは `/deepinit` を実行する。** AGENTS.md と ARCHITECTURE.md を作成し、すべてのエージェントがプロジェクト構成を理解できるようにします。

9. **`model_preset` を設定する。** `auto` から始めるか、`claude`、`antigravity`、`codex`、`qwen`、`cursor`、`kiro`、`mixed` などの固定プリセットを選びます。ローカルゲートウェイを使う場合は `free` を選び、細かい制御には `agents:` のオーバーライドを追加します。詳しくは[エージェント別モデル](./per-agent-models.md)を参照してください。

10. **完全なレビュー工程を明示的に求めるときは `/ultrawork` を使う。** 5 フェーズのワークフローで 12 個の分離レビューを行います。スキルのロードだけではこれらのチェックは実行されません。

---

## トラブルシューティング {#troubleshooting}

よくある問題を以下にまとめます。エラーメッセージ、実行結果の失敗、スケジュール、フックについては[トラブルシューティング](./troubleshooting.md)を参照してください。

| 問題 | 原因 | 対処 |
|---------|------|-----|
| IDE でスキルが検出されない | `.agents/skills/` がない、または `SKILL.md` ファイルがない | インストーラー（`bunx oh-my-agent@latest`）を実行し、`.claude/skills/` のシンボリックリンクを確認して IDE を再起動 |
| スポーン時に CLI が見つからない | 選択した AI CLI が未インストール、または `PATH` の外にある | `which <selected-cli>`（例：`claude`、`codex`、`agy`、`qwen`、`kiro-cli`）を実行し、新しいシェルを開くかインストールガイドに従ってインストール |
| エージェントが競合するコードを生成する | ワークスペース分離がない | 別々のワークスペースを使う：`-w ./apps/api`、`-w ./apps/web` |
| ダッシュボードに「No agents detected yet」と表示される | エージェントがまだメモリへ書き込んでいない、またはダッシュボードが別のディレクトリを監視している | 最初の進捗ファイルが作られるまで待つ。プロジェクトルートから実行するか、`--project-root <path>` を渡す |
| `oma dashboard web` が「port 9847 is already in use」で終了する | 別のプロセスがポートを使用している | `DASHBOARD_PORT=8080 oma dashboard web` |
| QA レポートに 50 件以上の問題がある | 大きなコードベースの初回レビューでは通常の結果 | まず CRITICAL と HIGH に集中し、MEDIUM / LOW は次のスプリントに記録 |
| 名前を挙げただけで永続モードが開始される | 質問やコードブロックの外で、プロンプトに `oma-mode`、`orchestrate`、`ultrawork`、`work mode`、または `ralph` の名前が含まれている | 「workflow done」と言って解除します。誤トリガーは改善のために報告してください |
| 永続ワークフローを停止できない | 状態ファイルが残っている | チャットで「workflow done」と言うか、`.agents/state/` から状態ファイルを手動で削除 |
| エージェントが HIGH の明確化で停止する | 要件が曖昧すぎる | エージェントが求めた具体的な回答を示し、再実行 |
| MCP ツールが動かない | Serena が設定されていない、または起動していない | `oma doctor` を実行して MCP 設定を確認 |
| エージェントが実行予算を超える | 1 回の実行にはタスクが複雑すぎる | タスクを分解し、明確な境界を持つワークフローを使うか、より狭い受入契約で再試行 |
| エージェントに誤った CLI が使われる | `model_preset` が未設定、またはエージェントのオーバーライドがない | `oma install` を実行して設定するか、`oma-config.yaml` で `model_preset` を設定。詳しくは[エージェント別モデル](./per-agent-models.md)を参照 |

---

## 次のステップ

- 1 つのドメインで 1 つの変更：[単一スキル](./single-skill.md)
- 複数のドメインにまたがる機能：[マルチエージェントプロジェクト](./multi-agent-project.md)
- エラーメッセージが出ているバグ：[バグ修正](./bug-fixing.md)
- 実行を見守る：[ダッシュボード監視](./dashboard-monitoring.md)
- エージェントの結果を監査または再開する：[結果と再開](./agent-results-and-resume.md)
- OMA ドキュメントの検索や移行：[成果物の配置](./artifact-layout.md)
- 何かが失敗した：[トラブルシューティング](./troubleshooting.md)
- プロジェクト統合の詳細：[統合ガイド](./integration.md)
- このガイドで使う用語：[用語集](../getting-started/glossary.md)
