---
title: プロジェクト構造
sidebar_label: プロジェクト構造
description: oh-my-agent のインストール結果を読むための案内です。`.agents/` の SSOT、代表的なスキルリソース、ワークフロー、リポジトリ内のエージェント定義、ランタイム状態、ベンダー統合層、ソースリポジトリの構成を説明します。
---

# プロジェクト構造

oh-my-agent をインストールすると、プロジェクトには2つの中心的なディレクトリツリーが追加されます。`.agents/` は単一の信頼できるソースで、`.agents/state/memories/` の調整用ストアも含みます。もう1つは `.claude/`、`.cursor/`、`.codex/` などのランタイム統合層です。

---

## 代表的なディレクトリツリー

次のツリーでは、共有リソースと代表的なドメインスキルを詳しく示します。省略したスキルも、`SKILL.md` と、必要に応じた `resources/`、`stack/`、スキル固有のディレクトリという同じ構成です。生成されたファイルや任意のファイルがない場合は、実際の `.agents/` ツリーを基準にしてください。

```text
your-project/
├── .agents/                          ← Single Source of Truth (SSOT)
│   ├── oma-config.yaml           ← Language, model_preset, providers, agent overrides
│   │
│   ├── skills/
│   │   ├── _shared/                  ← Resources used by ALL agents
│   │   │   ├── README.md
│   │   │   ├── core/
│   │   │   │   ├── execution-policy.md
│   │   │   │   ├── code-intelligence.md
│   │   │   │   ├── skill-routing.md
│   │   │   │   ├── context-loading.md
│   │   │   │   ├── clarification-protocol.md
│   │   │   │   ├── dispatch.md
│   │   │   │   ├── runtime-errors.md
│   │   │   │   ├── test-approach.md
│   │   │   │   ├── anti-ai-prose.md
│   │   │   │   ├── git-signals.md
│   │   │   │   └── api-contracts/
│   │   │   │       ├── README.md
│   │   │   │       └── template.md
│   │   │   ├── runtime/
│   │   │   │   ├── memory-protocol.md
│   │   │   │   ├── result-contract.md
│   │   │   │   └── event-spec.md
│   │   │   └── conditional/
│   │   │       ├── experiments.md
│   │   │       └── diagram-engine.md
│   │   │
│   │   ├── oma-frontend/
│   │   │   ├── SKILL.md
│   │   │   └── resources/              ← execution, stack, Angular, snippets, checks
│   │   │
│   │   ├── oma-backend/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/              ← execution, ORM, checklist, recovery
│   │   │   └── stack/                  ← chosen backend variant (python, node, or rust) or /stack-set output
│   │   │
│   │   ├── oma-mobile/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/              ← execution, tech stack index, checks
│   │   │   ├── variants/               ← platform references (Flutter, React Native, Swift, Kotlin): stack.yaml, tech-stack.md, snippets.md
│   │   │   └── stack/                  ← created by /stack-set from the detected project
│   │   │
│   │   ├── oma-db/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── document-templates.md
│   │   │       ├── anti-patterns.md
│   │   │       ├── vector-db.md
│   │   │       ├── migration-playbook.md
│   │   │       ├── query-tuning.md
│   │   │       ├── iso-controls.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       └── examples.md
│   │   │
│   │   ├── oma-design/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── external-design-skills.md
│   │   │       ├── product-interface-review.md
│   │   │       ├── redesign-protocol.md
│   │   │       ├── design-md-spec.md
│   │   │       ├── design-tokens.md
│   │   │       ├── data-grid.md
│   │   │       ├── asset-strategy.md
│   │   │       ├── getdesign-fetcher.md
│   │   │       ├── stitch-integration.md
│   │   │       ├── checklist.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-pm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── examples.md
│   │   │       ├── iso-planning.md
│   │   │       ├── task-template.json
│   │   │       ├── tracker-template.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-qa/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── iso-quality.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       ├── test-smell-audit.md
│   │   │       └── test-smell-audit.py
│   │   │
│   │   ├── oma-debug/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── bug-report-template.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-tf-infra/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── multi-cloud-examples.md
│   │   │       ├── cost-optimization.md
│   │   │       ├── policy-testing-examples.md
│   │   │       ├── iso-42001-infra.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       └── examples.md
│   │   │
│   │   ├── oma-dev-workflow/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── mise-basics.md
│   │   │       ├── validation-pipeline.md
│   │   │       ├── example-task-wiring.md
│   │   │       ├── release-coordination.md
│   │   │       ├── tooling-profiles.md
│   │   │       ├── affected-checks.py
│   │   │       └── troubleshooting.md
│   │   │
│   │   ├── oma-translation/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── translation-rubric.md
│   │   │       ├── anti-ai-patterns.md
│   │   │       ├── style-skills.md
│   │   │       └── lang/
│   │   │           ├── _template.md
│   │   │           ├── en.md
│   │   │           ├── ja.md
│   │   │           ├── ko.md
│   │   │           └── zh.md
│   │   │
│   │   ├── oma-orchestration/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/
│   │   │   │   └── subagent-prompt-template.md
│   │   │   └── config/
│   │   │       └── cli-config.yaml
│   │   │
│   │   ├── oma-brainstorm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       └── triz-lite.md
│   │   │
│   │   ├── oma-scm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── conventional-commits.md
│   │   │       ├── merge-risk.md
│   │   │       ├── merge-invariants.md
│   │   │       └── ...
│   │   │
│   │   └── work/                      ← One such folder for each workflow
│   │   ├── work/                      ← Workflow folder (`metadata.oma-kind: workflow`)
│   │   │   └── SKILL.md
│   │   ├── oma-mode/                  ← Persistent: autonomous mode with a judge
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   ├── ultrawork/                 ← Persistent: 5-phase quality workflow
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   └── plan/ / brainstorm/ / architecture/ / deepinit/ / review/ / ...
│   │
│   ├── workflows/                    ← Optional: user-created custom workflows (`*.md`)
│   │
│   ├── agents/                        ← Checked-in subagent definitions
│   │   ├── architecture-reviewer.md / backend-engineer.md
│   │   ├── db-engineer.md / debug-investigator.md / design-reviewer.md / docs-curator.md
│   │   ├── engineer.md / frontend-engineer.md / judge.md / mobile-engineer.md / pm-planner.md
│   │   ├── qa-reviewer.md / refactor-engineer.md
│   │   ├── research-explorer.md / tf-infra-engineer.md
│   │   └── variants/                  ← per-vendor generation settings (destination, model, tools)
│   │
│   ├── results/                       ← Plans, claims, reports, and generated artifacts
│   ├── state/                         ← Active workflow state files
│   │   ├── work-state-{sessionId}.json    ← (exists only while the workflow is active)
│   │   ├── ultrawork-state-{sessionId}.json
│   │   └── memories/                  ← Coordination memory store (canonical path)
│   │       ├── task-board-{sessionId}.md          ← Task assignments and status
│   │       ├── progress-{agentId}-{taskId}-{runId}-{sessionId}.md ← Run-scoped progress updates
│   │       ├── session-metrics.md         ← Session evidence and experiment results
│   │       ├── experiment-ledger-{sessionId}.md ← Experiment tracking (conditional)
│   │       ├── lessons-{sessionId}.md     ← Lessons from actual experiments (conditional)
│   │       ├── session-work-{sessionId}.md ← Work workflow session state
│   │       ├── session-ultrawork-{sessionId}.md ← Ultrawork workflow session state
│   │       ├── session-oma-mode-{sessionId}.md ← oma-mode session state
│   │       ├── session-cost-{sessionId}.md ← Per-session spawn cost telemetry
│   │       └── archive/
│   │           └── metrics-{date}.md      ← Archived session metrics
│   └── mcp.json                       ← MCP server configuration
│
├── .claude/                           ← IDE Integration Layer
│   ├── settings.json                  ← Hooks registration and permissions
│   ├── hooks/                         ← Only the variant's runtime-required files (see below)
│   │   └── oma-hook.sh                ← Generated wrapper: resolves oma binary, exec oma hook "$@"
│   ├── skills/                        ← Symlinks → .agents/skills/
│   │   ├── oma-frontend -> ../../.agents/skills/oma-frontend
│   │   ├── oma-backend -> ../../.agents/skills/oma-backend
│   │   └── ...
│   └── agents/                        ← Subagent definitions for Claude Code
│       ├── backend-engineer.md
│       ├── frontend-engineer.md
│       └── ...
│
└── .serena/                           ← Older projects only: the former coordination store, still read
```

---

## `.agents/`: 信頼できるソース {#agents-the-source-of-truth}

ここはエージェントの動作を定める中心ディレクトリです。エージェントに必要なものはすべてここにあり、他のディレクトリはここから派生します。

### oma-config.yaml {#oma-configcue-and-oma-configyaml}

**`oma-config.yaml`** は中央設定ファイルです。次を設定できます。
- `language`: 応答言語コード（en、ko、ja、zh、es、fr、de、pt、ru、nl、pl）
- `date_format`: タイムスタンプ形式（`ISO`、`US`、`EU`）。デフォルトは `ISO` です。
- `timezone`: IANA タイムゾーン識別子。省略するとシステムのタイムゾーンを使います。
- `model_preset`: アクティブなモデルプリセットキー（デフォルトは `auto`、または固定の組み込みプリセット）
- `providers`: docs、web、コードインテリジェンス、セマンティックメモリの機能プロバイダー
- `auto_update_cli`: CLI のバックグラウンド更新（デフォルトは `true`、`false` で無効）
- `telemetry`: ベンダーテレメトリーへの同意（デフォルトは `false`）
- `mcp.devtools_browsers`: 任意のブラウザーリスト。未設定なら既存の項目を保持します。
- `agents`: エージェントごとの任意のオーバーライド（オブジェクト型の `AgentSpec` のみ）
- `models`: 任意のユーザー定義モデルスラッグ

この一覧はよく使うキーだけを示しています。サポートされるキー、その型、デフォルト値は[設定リファレンス](../guide/configuration-reference.md)を、`oma-config.yaml`、ローカルのオーバーレイファイルがどう組み合わさるかは [oma-config のセマンティクス](../guide/oma-config-semantics.md)を参照してください。

### skills/

スキルディレクトリと `_shared` リソースがあります。`all` プリセットはこのライブツリーから生成されます。

**`_shared/`** は全エージェントが使うリソースです。
- `core/`: 実行ポリシー、コードインテリジェンスのルール、ルーティング、コンテキスト読み込み、明確化プロトコル、テストのアプローチ、API コントラクトテンプレート
- `runtime/`: メモリプロトコル、イベント仕様、結果コントラクト
- `conditional/`: 実験と教訓、ダイアグラムエンジン。トリガーされたときだけ読み込みます。

**`oma-{skill}/`** はスキルごとのディレクトリです。それぞれに次があります。
- `SKILL.md`: スキルがルーティングされたときに読み込む Layer 1。役割、ルーティング、コアルールを定義します。
- `resources/`: オンデマンドで読む Layer 2。実行プロトコル、例、チェックリスト、エラー対応手順、技術スタック、スニペット、テンプレートを含みます。
- 一部のスキルには追加のサブディレクトリがあります。`stack/`（インストール時に選んだ backend の variant、または `/stack-set` が生成するリファレンス）、`variants/`（同梱のスタックリファレンス。variant を選ばずにインストールしたスキルには `variants/` ディレクトリが残り、対応するものを読みます）、スキル固有のスクリプトや設定です。

**`{workflow}/`**: OMA ワークフローごとのフォルダーです（`disable-model-invocation: true` と `metadata.oma-kind: workflow` を含む `SKILL.md`、さらに `oma-mode` と `ultrawork` には任意の `resources/` があります）。`SKILL.md` は実ファイルなので、Codex や Antigravity を含むすべてのホストが重複なくネイティブにワークフローを一覧表示します。OMA はワークフローフォルダーをスキル数に含めません。

### workflows/（任意、カスタムワークフロー） {#workflows}

OMA の組み込みワークフローは `.agents/skills/{workflow}/SKILL.md` に同梱されます。プロジェクト独自のカスタムワークフローを単独の Markdown ファイルとして `.agents/workflows/{name}.md` に置いている場合でも、`oma link` は引き続き `.agents/skills/{name}/SKILL.md` へリンクし、更新やアンインストール時にも保持します。

永続ワークフロー: `oma-mode`、`work`、`ultrawork`。
非永続ワークフローには `plan`、`brainstorm`、`architecture`、`deepinit`、`review`、`security`、`debug`、`design`、`scm`、`stack-set`、`convert`、`docs`、`explain`、`recap`、`schedule`、`unslop`、`video` があります。

### agents/

Agent tool（Claude Code）または CLI からサブエージェントをスポーンするときに使う定義ファイルと、`variants/` にあるベンダーごとの設定です。各ファイルには次を定義します。
- フロントマターの `name`、`description`、`skills`（読み込むスキル）
- 実行プロトコルへの参照（結果コントラクトと実行単位の結果ファイル）
- アーキテクチャ概要
- 番号付きのドメイン固有ルール
- 「`.agents/` ファイルを変更しない」という記載

### plan-\{sessionId\}.json

`/plan` ワークフローが生成するファイルです。エージェントの割り当て、優先度、依存関係、受入基準を含む構造化されたタスク分解で、`/work` が読み取ります。対応する人間向けのトラッカーは `docs/plans/work/{NNN}-{name}.md` にあり、ライフサイクルは `Status` フィールドで管理します。残しておくアプローチの提案と決定は `docs/decisions/{NNN}-{name}.md` に保存します。

### state/

永続ワークフローのアクティブな状態ファイルです。これらの JSON ファイルは永続ワークフローの実行中だけ存在します。削除する（または「workflow done」と伝える）とワークフローは非アクティブになります。

`state/memories/` サブディレクトリは、調整用メモリの標準のストアです。オーケストレーターのセッション状態、タスクボード、エージェントごとの進捗ファイルと結果ファイル、セッション指標、コストテレメトリーを保存します。CLI が最初に解決するパスです（古いプロジェクトでは従来の `.serena/memories/` にフォールバックします）。下の [.agents/state/memories/: ランタイム状態](#agentsstatememories-runtime-state)を参照してください。

### results/

エージェントの結果ファイルです。完了したエージェントが、ステータス（completed/failed）、サマリー、変更ファイル、受入基準チェックリストを書き込みます。オーケストレーターが収集時に読み取ります。

### mcp.json

MCP サーバー設定です。次を含みます。
- サーバー定義（`oma-code` など）
- メモリ設定：`memoryConfig.provider`、`memoryConfig.basePath`、`memoryConfig.tools`（読み取り／書き込み／編集のツール名）

---

## `.claude/`: IDE 統合

このディレクトリは Claude Code や他の IDE を oh-my-agent に接続します。

### settings.json

Claude Code のフックと権限を登録します。各イベントフックのエントリは、`oma hook run` の正式な ABI を使います。

```json
{
  "hooks": {
    "UserPromptSubmit": [
      {
        "hooks": [{
          "name": "oma-hook-UserPromptSubmit",
          "type": "command",
          "command": "\"$CLAUDE_PROJECT_DIR/.claude/hooks/oma-hook.sh\" --vendor 'claude' --event 'UserPromptSubmit'",
          "timeout": 15
        }]
      }
    ]
  }
}
```

`statusLine` のエントリは、ホットパスの表示を保つため、`oma hook run` を経由しない直接の `bun` パスのままです。

### hooks/

ベンダーの `hooks/` ディレクトリには、ランタイムで実行または読み取りされるファイルだけが入ります。キーワード検出、永続モード、スキル注入などのハンドラーチェーンは、`oma` バイナリ内で `oma hook run` を介してインプロセスで実行されます。ハンドラーの `.ts` ファイルは CLI にバンドルされ、ベンダーのディレクトリには配置されません。

**`oma-hook.sh`** は `oma link`、`oma install`、`oma update` が生成するラッパースクリプトです。すべてのベンダーフックイベントはこのファイルを通ります。ランタイムでの解決順は `$OMA_BIN`（明示的な上書き）、`command -v oma`（PATH）、`$HOME/.bun/bin` や `$HOME/.local/share/mise/shims` などの既知のインストール先（GUI から起動したエージェントは PATH が限定されるため）、`exit 0`（失敗してもエージェントを止めない）です。マシン固有の内容は書き込まれないため、ファイルは開発者ごとに同じで安全にコミットできます。`"$@"` をそのまま渡すので、`--vendor`、`--event`、`--matcher` は `oma hook run` に届きます。

**`hud.ts`** はステータスバーの `[OMA]` インジケーターを描画し、モデル名、コンテキスト使用率（緑／黄／赤）、アクティブなワークフロー状態を表示します。ホットパスの表示遅延を保つため、`oma hook run` ではなく `statusLine` に直接登録します。

**`filter-test-output.sh`**: テストランナーの冗長な出力を切り詰めるシェルフィルターです。インプロセスの test-filter ハンドラーは、検出した Bash テストコマンドをプロジェクトの `.agents/hooks/core/` にあるコピー、またはプロジェクトにない場合はグローバルインストール（`~/.oma`）のコピーへパイプするよう書き換えます。opencode npm パッケージと Command Code mod はそれぞれ同梱のコピーを使います。

#### ハンドラーロジックの実体

ハンドラーのソースは `.agents/hooks/core/` が SSOT で、`oma hook run` を介してインプロセスで実行されます。

**`keyword-detector.ts`** はキーワード検出用の純粋なハンドラー（`run(input, ctx): HandlerResult | null`）です。
1. 入力をサニタイズします（コードブロック、引用文字列、貼り付けたシステムエコーブロックを除去）。
2. クリアした入力をトリガーの `keywords` に照合します。
3. 各マッチの周囲60文字のウィンドウで情報パターンを確認し、文がワークフローを呼び出しているかどうかも確認します（`workflow-call.ts`）。
4. `[OMA WORKFLOW: ...]` をコンテキストへ注入する `context` 結果を返します。


**`persistent-mode.ts`** は `run()` を持つ純粋なハンドラーで、`.agents/state/` のアクティブな状態ファイルを確認し、永続モードを再適用します。`Stop` イベントで `oma hook run` からインプロセスで呼ばれます。

**`scm-guard.ts`**: `PreToolUse`（Bash/シェルツール）で動作する純粋ハンドラー（`run()`）で、シークレットの可能性があるファイルをステージしようとしたときに `git add`、`git stage`、`git commit -a` を拒否します。`.agents/oma-config.yaml` の `scm.forbidden_patterns` から `scm.allowed_exceptions` を除いたルールを適用し（未設定時は組み込みデフォルトを使用）、`*.env.schema`（Varlock）は常に許可します。claude、codex、cursor、grok、kimi、kiro、qwen のチェーンでは `test-filter` より前に実行され、opencode ブリッジ（`tool.execute.before` が例外を投げてブロック）および pi ブリッジ（`tool_call` が `{ block: true, reason }` を返す）でも動作します。ユーザーの明示的な承認後に `OMA_SCM_ALLOW_SECRETS=1` を先頭に付けたコマンドはガードをバイパスします。広範囲なステージング（`git add -A`、`git add .`、`git add <folder>`）は範囲が広いという理由だけではブロックしません。そのルールはフックから観測できないユーザー同意に依存するためです。ガードは Git にどの新規・変更ファイルがステージされるかを問い合わせ、一致するものがあるときだけブロックします。そのようなコマンドを引用しているだけの検索、`echo`、コミットメッセージには触れません。同じハンドラーは、セッションのサブエージェントがまだ実行中の間は `git commit` も拒否します。未ステージの変更を stash する pre-commit フックがサブエージェントの編集中の内容を失わせる恐れがあるためです。実行中のサブエージェントはホストの `SubagentStart` / `SubagentStop` フック（Claude Code、Codex、Copilot）から取得し、`.agents/state/open-subagents/` 配下に 1 件 1 ファイルで記録されます。停止のない開始は 2 時間で期限切れになり、組み込みの読み取り専用 `Explore` と `Plan`、および Claude Code 上で定義から `Write`、`Edit`、`NotebookEdit`、`Agent` を取り除いているセッションのサブエージェント（レビュアー）の 2 種類は無視されます。エージェントがツリーを編集していないことをユーザーが確認したうえで `OMA_SCM_ALLOW_BUSY=1` を先頭に付けたコミットは、このチェックをバイパスします。

**`code-intelligence-guard.ts`**: `PreToolUse` で動作する純粋ハンドラー（`run()`）で、「Code Search」ルールを機械的に適用します。`providers.code_intelligence` が `oma-code`、`gortex` または `serena` に解決され、`providers.code_intelligence_guard` が `off` でない間、ネイティブ検索ツール（Claude Code の `Grep`、`Glob`）とプロジェクトを検索するだけのシェルコマンド（`rg`、`ag`、`ack`、`fd`、`grep -r`、`find -name`/`-path`、`git grep`）を拒否し、拒否理由に代わりに使うプロバイダーツール名（`oma-code` では `code_search`、`code_files`、`code_symbols`）を示します。`npm test && grep -rn total src` のようにほかの作業も兼ねるコマンドでは、拒否するとその作業が無駄になります。そのためコマンドはそのまま実行し、次の検索で使うツール名を示す短いヒントをエージェントに渡します。ファイルの読み取りはほかの作業とみなしますが、`cd`、`echo`、`| head` は含みません。ガードはループ、グループ、`$(…)`、`bash -c '…'` を含めてコマンドライン全体を読み取ります。非再帰の `grep`（パイプフィルター、単一ファイル）、パイプをフィルタする `rg`、名前指定されたファイルだけの検索、出力が別プログラムやファイルへ渡る検索（`| xargs sed -i`、`> list.txt`）、名前条件のない `find`、通常の読み取りには一切触れません。claude、codex、cursor、grok、kimi、kiro、qwen で `scm-guard` の直後に登録され、インストーラーがチェーンの matcher を結合するため、Claude の `PreToolUse` エントリは `Bash|Grep|Glob|Edit|Write|NotebookEdit|MultiEdit|PowerShell` になります。

**`role-guard.ts`** は `PreToolUse` で動く純粋なハンドラー（`run()`）で、イベントにロール名を含めるホスト（Claude Code と Codex）で、サブエージェントに自分のロールの範囲を守らせます。`qa-reviewer`、`design-reviewer`、`judge`、`research-explorer` によるプロジェクトの編集と、インストールが定義するロールによる `.agents/` の編集を拒否します。`.agents/results/`、`.agents/state/`、`.agents/mcp.json` が指定するメモのフォルダー、プロジェクト外のファイルには書き込めます。`.agents/` がインストールされたものではなくソースである場所（`_version.json` に `mode` がない）では、`.agents/` も編集できます。編集ツールと `apply_patch` のパスだけを読むため、シェルコマンドが書き込むファイルは検出できません。`role_guard.enabled: false` で無効になります。

**`triggers.json`** は、ビルド時に `oma` バイナリへ静的にインライン化されるキーワードとワークフローの対応表です（ソースは `.agents/hooks/core/triggers.json`）。次を定義します。
- `workflows`: ワークフロー名から `{ persistent: boolean, keywords: { language: [...] } }` へのマップ。`keywords` は、ワークフローを開始する名前の一覧です。
- `informationalPatterns`: 質問を示す句（自動検出から除外）

`keywords` と `informationalPatterns` の言語セクションは次の規約です。
- `*`: Universal/English。
- `en`: 機能的には `*` と同じです。
- `ko`、`ja`、`zh` など: 言語固有の言い回しです。

すべてのセクションは常に読み込まれます。`.agents/oma-config.yaml` の `language` 設定が制御するのは応答言語だけです。単語境界はキーワード自体で決まります。ASCII のキーワードは単語全体に一致し、非 ASCII のテキストを含むキーワードは部分文字列として一致します。

#### 隔離したハンドラーチェーンのデバッグ

実際のペイロードを使って、エージェントのライブセッションを起動せずに任意のハンドラーチェーンを実行できます。

```bash
# Inspect what keyword-detector injects for a given prompt
echo '{"prompt":"ultrawork the auth feature","cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Test a pre_tool block (Bash tool)
echo '{"tool_name":"Bash","tool_input":{"command":"rm -rf /"},"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event PreToolUse --matcher Bash

# Test persistent-mode Stop enforcement
echo '{"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event Stop
```

`oma hook run` は常に終了コード0（fail-open）で終了します。標準出力が空なら、そのイベントのチェーンは何もしません。ハンドラーが起動すると、ベンダー形式の JSON（または kiro のプロンプトではプレーンテキスト）が標準出力に書かれます。

#### oma 8.43.0 より前のインストールのアップグレード {#migration-from-pre-019-installs}

oma 8.43.0 より前のインストールで、古い `bun "$CLAUDE_PROJECT_DIR/.claude/hooks/keyword-detector.ts"` エントリがあるものは、次に `oma install`、`oma update`、`oma link` を実行したときに自動移行されます。インストーラーはマーカーを使って置き換えます。`name` や `command` のパターンで OMA 管理のフックグループだけを特定して置き換え、追加した独自のフックグループは元の順序のまま保持します。`statusLine` と HUD のパスは変わりません。pi のインプロセスブリッジも影響を受けません。ルーターの実装は `apps/cli/commands/hook/command.ts` を、ベンダーごとの materialization は `apps/cli/platform/hooks-composer/` を参照してください。

### skills/

`.agents/skills/` 内の各スキルと利用可能なワークフローへのシンボリックリンクです。Claude Code はこのフォルダーだけを読み込み、`.agents/` が唯一の信頼できる情報源であり続けます。ほかのほとんどのツールは `.agents/skills/` を直接読むため、このようなフォルダーは不要です。

### agents/

Claude Code の Agent tool 用に整形されたサブエージェント定義で、`.agents/agents/` から生成されます。スキルファイルを参照します。

---

## `.agents/state/memories/`: ランタイム状態 {#agentsstatememories-runtime-state}

オーケストレーション中にエージェントが書き込む場所です。`state/memories/` サブディレクトリが調整用メモリの標準パスで、CLI は最初にここを解決します。古いプロジェクトでは従来の `.serena/memories/` にフォールバックします。セッションとタスクボードのファイルにはセッション ID が付き、進捗と結果のファイルにはエージェント、タスク、実行、セッションの ID が付きます。

| ファイル | 所有者 | 目的 |
|------|-------|---------|
| `task-board-{sessionId}.md` | オーケストレーター | タスクの割り当て、優先度、状態、依存関係 |
| `progress-{agentId}-{taskId}-{runId}-{sessionId}.md` | その実行 | 変化があったときの記録：終わった部分、行き詰まり、別の方法 |
| `.agents/results/result-{agentId}-{taskId}-{runId}-{sessionId}.md` | その実行 | 最終出力、完了状況、変更ファイル、受入基準 |
| `session-metrics.md` | オーケストレーター | 重要な訂正と実験の証拠 |
| `experiment-ledger-{sessionId}.md` | オーケストレーター／QA | 実際の実験の証拠記録 |
| `lessons-{sessionId}.md` | オーケストレーター | 実験の証拠に裏づけられた教訓（条件付き） |
| `session-work-{sessionId}.md` | Work ワークフロー | Work ワークフローのセッション状態 |
| `session-ultrawork-{sessionId}.md` | Ultrawork ワークフロー | Ultrawork 固有のフェーズ追跡 |
| `session-oma-mode-{sessionId}.md` | oma-mode ワークフロー | 1 回の実行の基準、イテレーション記録、judge の結果 |
| `session-cost-{sessionId}.md` | システム | セッションごとのコストテレメトリー |
| `archive/metrics-{date}.md` | システム | アーカイブしたセッション指標（30日保持） |

メモリファイルのパスとツール名は、`.agents/mcp.json` の `memoryConfig` で設定できます。

---

## oh-my-agent ソースリポジトリの構造

oh-my-agent 自体を開発する場合（単に使う場合ではなく）、リポジトリはモノレポです。

```text
oh-my-agent/
├── .agents/              ← EDITABLE in source repo (this IS the source)
├── apps/cli/             ← CLI tool source (TypeScript, run with bun)
│   ├── cli.ts / bin/     ← CLI entry points
│   ├── commands/         ← User-facing command families
│   ├── platform/         ← Agent, vendor, skill, hook, and emit adapters
│   ├── state/ / io/      ← Run receipts, sessions, runtime dispatch
│   ├── vendors/ / utils/ / types/ / dashboard/
│   └── package.json
├── cli/                  ← Public installer URLs
│   ├── install.sh        ← Bootstrap installer (macOS, Linux)
│   └── install.ps1       ← Bootstrap installer (Windows)
├── apps/web/             ← Documentation site (Docusaurus)
│   ├── docs/             ← English documentation pages (base locale)
│   └── i18n/             ← Translated documentation pages
├── apps/update-action/   ← GitHub Action for automated skill updates
├── packages/hook-core/   ← Hook adapters and handler loading
├── packages/config/      ← Domain presets
├── packages/providers/   ← Provider selector choices
├── packages/vendors/     ← OpenCode family metadata
├── action/action.yml     ← Public GitHub Action entry point
├── benchmarks/           ← Benchmark harness and results
├── integrations/         ← dsh, grok-bot, and orca integrations
├── docs/                 ← Translated READMEs and specifications
├── plugin.json / skills/ / mcp.json / com.firstfluke.oma/
│                         ← Agent Plugins package generated from .agents/ by `oma emit` (do not edit)
├── generated/            ← `oma emit` output: agent-skills/, agents-md/ (do not edit)
├── .claude-plugin/       ← Claude Code plugin marketplace generated by `oma emit`
├── .claude/              ← IDE integration
├── AGENTS.md / CLAUDE.md ← Project instructions for agents
└── package.json          ← Root workspace config
```

ソースリポジトリでは `.agents/` の変更が許可されます。これはソース本体だからです。`.agents/` を変更しないというルールは利用側プロジェクトに適用され、oh-my-agent リポジトリには適用されません。

開発コマンドはリポジトリのルートから実行します。
- `bun run test`: CLI テスト（vitest）
- `bun run lint`: CLI と web ワークスペースの lint
- `bun run build`: CLI のビルド
- `bun run typecheck`: CLI と web の型チェック
- コミットは Conventional Commit 形式に従う必要があります（commitlint が強制します）。

---

## 関連項目

- [ワークフロー](./workflows.md)：`.agents/skills/` の各ワークフローの役割
- [並列実行](./parallel-execution.md)：実行単位のメモリファイルがどう作られるか
- [グローバルインストール](../guide/global-install.md)：プロジェクトモードとグローバルモード
- [設定リファレンス](../guide/configuration-reference.md)
- [oma-config のセマンティクス](../guide/oma-config-semantics.md)
- [トラブルシューティング](../guide/troubleshooting.md)
- [用語集](../getting-started/glossary.md)
