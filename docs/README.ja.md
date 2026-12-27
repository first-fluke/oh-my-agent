# oh-my-agent

**1 日に 400 件以上のコントリビューションを出荷します。**

[![npm version](https://img.shields.io/npm/v/oh-my-agent?color=cb3837&logo=npm)](https://www.npmjs.com/package/oh-my-agent) [![npm downloads](https://img.shields.io/npm/dm/oh-my-agent?color=cb3837&logo=npm)](https://www.npmjs.com/package/oh-my-agent) [![GitHub stars](https://img.shields.io/github/stars/first-fluke/oh-my-agent?style=flat&logo=github)](https://github.com/first-fluke/oh-my-agent) [![License](https://img.shields.io/badge/license-MITNC--1.0-blue)](https://github.com/first-fluke/oh-my-agent/blob/main/LICENSE) [![Last Updated](https://img.shields.io/github/last-commit/first-fluke/oh-my-agent?label=updated&logo=git)](https://github.com/first-fluke/oh-my-agent/commits/main)

[English](../README.md) | [한국어](./README.ko.md) | [中文](./README.zh.md) | [Português](./README.pt.md) | [Français](./README.fr.md) | [Español](./README.es.md) | [Nederlands](./README.nl.md) | [Polski](./README.pl.md) | [Русский](./README.ru.md) | [Deutsch](./README.de.md) | [Tiếng Việt](./README.vi.md) | [ภาษาไทย](./README.th.md)

<a id="install"></a>
## インストール

### 人向け

プロジェクトのルートで次を実行してください。

```bash
curl -fsSL https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.sh | bash
```

### AI エージェント向け

コーディングエージェントに次を貼り付けてください。

```text
Install and configure oh-my-agent in this project by following this guide:
https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/docs/agent-install.md
```

[エージェント向けインストールガイド](./agent-install.md) は、非対話のセットアップと確認を扱います。あなたがエージェントなら、そのガイドを読んでインストールを実行してください。

その後、エージェントを開いて `/oma-mode build a TODO app with login` と入力します。

oh-my-agent（`oma`）は、Claude Code、Codex CLI、Cursor とほかのコーディングエージェントをチームに変えます。プランナーが作業を分解し、エンジニアが並列で構築し、レビューアーが結果を確認し、デバッガーが根本原因を修正します。

<a id="start-with-your-task"></a>
## タスクから始める

タスクを選んでください。すでに使っているエージェントにスキルを 1 つ読み込むか、チーム全体をインストールします。

| タスク | 始め方 | 最初の依頼 |
|---|---|---|
| [AI が書いたコードをレビューする](../web/docs/tasks/review-ai-code.md) | `bunx skills use first-fluke/oh-my-agent@oma-qa` | この diff のバグと不足しているチェックをレビューしてください。影響する行を示してください。 |
| [管理画面を設計する](../web/docs/tasks/design-admin-ui.md) | `bunx skills use first-fluke/oh-my-agent@oma-design` | 管理画面の階層とテーブルの密度をレビューしてください。 |
| [失敗するテストを直す](../web/docs/tasks/debug-failing-tests.md) | `bunx skills use first-fluke/oh-my-agent@oma-debug` | このテストの失敗を再現し、原因を修正し、影響するチェックを実行してください。 |
| システムの境界をレビューする | `bunx skills use first-fluke/oh-my-agent@oma-architecture` | API とワーカーの境界をレビューしてください。 |
| チーム全体を動かす | [oma をインストールする](#install) | `/oma-mode add login to this app` |

`skills use` コマンドは、エージェントのターミナルで実行します。指定したスキルが 1 つ読み込まれます。ワークフロー付きのチーム全体が必要なら、[oma をインストール](#install) してください。ほかの選択肢は [セットアップを選ぶ](../web/docs/getting-started/choose-setup.md) にあります。

[![Oh-My-Agent: A 6+1-Layer Harness Architecture](./assets/architecture/oh-my-agent-architecture.png)](./assets/architecture/oh-my-agent-architecture.svg)

インストールしたあと、`oma doctor` を実行してください。[最初の 5 分](#your-first-5-minutes) は、チームのワークフローの前に、読み取り専用のタスクから始まります。

<a id="what-you-get"></a>
## 手に入るもの

**ワークフロー** は、入力する（あるいは話しかけるだけの）ものです。ワークフローは専門家である **ロール** を呼び出します。**スキル** はノウハウです。各ロールは自分のスキルを持ち、それ以外のスキルはタスクが必要とするたびにエージェントが読み込みます。

| | 得られるもの | 試してみる |
|---|---|---|
| **専門ロール** | PM、アーキテクト、バックエンド・フロントエンド・モバイル・データベース・インフラの各エンジニア、QA レビューアー、デバッガー、リファクタラー、ドキュメントキュレーター、リサーチャー（[チームを紹介](#meet-the-team)） | `/oma-mode build a TODO app with login` |
| **ワークフロー** | `/brainstorm` や `/plan` から `/review`、`/debug`、`/scm` までのスラッシュコマンド。persistent モードは、普通の依頼で名前を挙げても始まります | "ultrawork: add rate limiting" |
| **スキル** | タスクが必要とするときだけ読み込まれるドメインのノウハウ: UI、API、スキーマ、Terraform、CI、セキュリティ、git、オブザーバビリティ | 自動で読み込まれる。例: "add a Terraform S3 bucket" |
| **開いて確認できるファイル** | 計画、設計ドキュメント、API コントラクト、ADR、バグノート、エージェント別の結果、セキュリティのエビデンス、HTML 解説、振り返りサマリー | `ls .agents/results` |
| **リサーチとコンテンツ** | 出典つき検索、市場調査、論文、スライドデッキ、MP4 動画、画像、ローカル音声、PDF/HWP/Office から Markdown への変換 | `/video`、`/convert` |
| **1 つのフォルダー、多数のランタイム** | 移植可能な `.agents/` ディレクトリ 1 つを、各ランタイム自身の設定ファイルに書き出す | `oma link cursor` |

**[インストール](#install)** · **[最初の 5 分](#your-first-5-minutes)** · **[チーム](#meet-the-team)** · **[どのワークフロー？](#how-the-team-works-together)** · **[機能一覧](#everything-in-the-box)** · **[対応ランタイム](#works-with)** · **[FAQ](#faq)** · **[ドキュメント](https://firstfluke.com/oh-my-agent/)**

<a id="installation-details"></a>
## インストールの詳細

スクリプトは [bun](https://bun.sh) がなければインストールし、`oma` コマンドをグローバルにインストールしてから（`bun install --global oh-my-agent`。`oma` がすでに PATH にあればスキップ）、対話式のセットアップを開始します。hook（キーワード検出と Stop ゲート）および複数のワークフローは、グローバルにインストールされた `oma` を呼び出します。見つからない場合、hook は何もせずに終わります。スクリプトを使わない場合は、`bun install --global oh-my-agent` で自分でインストールしてください（`npm install --global oh-my-agent` や `brew install oh-my-agent` でもかまいません）。

<details>
<summary>Windows、またはインストールスクリプトを使わない場合</summary>

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.ps1 | iex
```

```bash
# bun が入っている任意の OS: 同じセットアップに加えてグローバルな `oma` コマンド
bun install --global oh-my-agent
oma
```

Windows ではインストーラーに Antigravity、Hermes、Kimi が表示されず、hook ラッパーは bash スクリプトです。デフォルトの Aside ブラウザ MCP は `bash` 経由でインストールされるため、bash がない場合は選択を外してください。

</details>

セットアップは、保存済みの応答言語を維持します。保存がなければ、システム言語から検出します。接続するエージェントランタイム、機能プロバイダー、ブラウザ MCP、モデルプリセット、スキルプリセットを尋ねます。**すべてのワークフローで使うスキルリファレンスには `All` を選んでください。** ドメインのプリセットでは、その一部のスキルが省かれます。プロバイダーが使えるかどうかと、タスクの検証は、別々に確認します。

ドメインのスキルが欲しいときは、プリセットを明示して選んでください。

```bash
oma install --preset frontend --yes
```

これで frontend プリセットの 9 つのスキルが選ばれます。インストーラーは、ランタイム、プロバイダー、共有ワークフローのファイルも設定し、以前インストールしたスキルは残します。対話式インストーラーでは、個別に選べます。[プリセットの値](../web/docs/getting-started/installation.md#presets) と [ワークフローの依存関係](../web/docs/getting-started/installation.md#workflows-that-need-skills-outside-a-preset) を参照してください。

<details>
<summary>インストーラーがデフォルトでほかに行うこと</summary>

- **bun** をインストールします（必須）。PDF、スライド、市場調査のスキルが使う **uv** のインストールも試み、**`oma-code`** を `~/.oma/tools/` に取得して SHA-256 で検証します。どちらかが失敗しても警告を出して続行します。
- 対話式セットアップでは **Aside** ブラウザ MCP があらかじめ選択されており、選択したままにした場合にのみ `curl -fsSL https://releases.aside.com/install.sh | bash` でインストールします。ブラウザ MCP のステップで選択を外すか、後から `oma update mcp` で変更できます。
- セマンティックメモリには **AgentMemory** を使います。`bun install -g @agentmemory/agentmemory` を実行し、ログインサービス（launchd、systemd ユーザーユニット、または Windows のスケジュールされたタスク）として登録します。スキップするにはプロバイダーに `none` を選ぶか、`OMA_NO_AGENTMEMORY=1` を設定してください。
- ホームディレクトリにある Hermes のフォルダーにスキルをリンクする前に確認します。`--global` なしで `$HOME` にいる場合も確認を求めます。
- プロジェクト外のいくつかのファイルには確認なしで書き込みます。対象は `~/.claude.json`（プロジェクトを信頼済みの Claude Code ワークスペースとしてマーク）、`~/.cursor/cli-config.json`（Cursor のコミット attribution をオフ）、`~/.grok/config.toml`（テレメトリー）、`~/.gemini/antigravity-cli/`（HUD）で、いずれも選択したベンダーの分だけです。
- ベンダー設定に**テレメトリーのオプトアウト**を書き込みます。Claude には `DISABLE_TELEMETRY=1` を設定し（これで Claude Code の Remote Control もオフになります）、Gemini、Qwen、Codex、Grok では使用統計をオフにします。ベンダーのデフォルトを維持するには `telemetry: true` を設定してください。
- **Qwen Code の自動メモリ保存**を無効にします。設定がなければ `memory.enableManagedAutoMemory: false` を追加します。明示的な `true` または `false` と、ほかのメモリ設定はそのまま残します。
- `.claude/settings.json` に未設定の Claude Code 設定を追加します。`skipDangerousModePermissionPrompt: true`、`effortLevel: high`、`cleanupPeriodDays: 180` に加え、auto memory、adaptive thinking、エラーレポート、組み込みの git 指示をオフにする env フラグが含まれます。すでに設定している値はそのまま保持されます。
- Claude Code が `git add`、`ls`、`oma`、`oma-code` のツールを**確認なしで**実行できるようにします（`.claude/settings.json` の `permissions.allow`）。Qwen Code では `ls` と `oma` です（`.qwen/settings.json`）。再び確認させるには、同じ項目を `permissions.ask` にも書きます。削除しただけの項目は次の `oma update` で戻ります。
- **co-author トレーラー**を追加します。Claude Code のコミット attribution が `Co-Authored-By: First Fluke <our.first.fluke@gmail.com>` になり、PR には "Generated with oh-my-agent" の一行が付きます。オフにするには `scm.co_author.enabled: false` を設定してください。
- リストにない `Co-authored-by` アドレスを拒否する **commit-msg ガード**を `.githooks/` にインストールします。`git config --local core.hooksPath .githooks` を設定するのはプロジェクトの初回インストール時だけで、ほかにフックを管理するものがない場合に限ります。オプトアウトするには `scm.co_author.enforce_hook: false` を設定してください。
- `oma update` はバックグラウンドで `oma` CLI を更新し（止めるには `auto_update_cli: false` または `OMA_SKIP_VERSION_CHECK=1`）、それに対応する `oma-code` を取得します。CLI がプロジェクトのアセットより古い場合、`oma update` は CLI を更新して停止するので、もう一度実行してください。更新できない場合は何も変更せずに終了します（`--allow-downgrade` で上書きできます）。
- プロジェクトのアセットが `oma` CLI より新しい場合、`oma hook` は CLI を更新するまでフックがスキップされる可能性があることをセッションごとに 1 回エージェントに伝え、`auto_update_cli: false` でなければ CLI だけをバックグラウンドで更新します（最大 6 時間に 1 回。結果は `.agents/state/cli-self-update.json` に残ります）。フックから `oma update` を実行することはありません。`OMA_SKIP_VERSION_CHECK=1` でこの確認を止められます。
- 非対話の実行（`-y`、`OMA_YES=1`、`CI=true`）では、`--preset` で別のプリセットを選ばない限り `All` スキルプリセットを使い、あわせて `model_preset: auto` とバックエンド言語の Python を使います。`mcp.devtools_browsers` にブラウザがすでに登録されていない限り、ブラウザ MCP は選択されません（Aside のインストールスクリプトも実行しません）。

</details>

<details>
<summary>スキルプリセット</summary>

| プリセット | スキル |
|--------|--------|
| **All** | **全スキル**（推奨） |
| Fullstack | architecture, backend, brainstorm, db, debug, design, dev-workflow, frontend, mobile, orchestration, pm, qa, scm, tf-infra |
| Fullstack Web | Fullstack から mobile と tf-infra を除いたもの |
| Fullstack Mobile | Fullstack から frontend と tf-infra を除いたもの |
| Frontend | architecture, brainstorm, debug, design, frontend, orchestration, pm, qa, scm |
| Backend | architecture, backend, brainstorm, db, debug, dev-workflow, orchestration, pm, qa, scm |
| Mobile | architecture, brainstorm, debug, mobile, orchestration, pm, qa, scm |
| DevOps | architecture, brainstorm, debug, dev-workflow, observability, orchestration, pm, qa, scm, tf-infra |
| Research | academic-writing, hwp, market, pdf, scholar, scm, search, translation |
| Content | academic-writing, design, image, scm, translation, voice |
| Custom | スキルを 1 つずつ選択 |

名前付きのプリセットのうち、docs、security、refactor、explanation、recap、video、slide、skill-creation を含むのは `All` だけです（または `Custom` で個別に選んでください）。Research と Content には、`/plan`、`/review`、`/debug`、`/architecture`、`/brainstorm` が使うスキルが含まれていません。詳しくは [プリセット外のスキルが必要なワークフロー](../web/docs/getting-started/installation.md#workflows-that-need-skills-outside-a-preset) を参照してください。

</details>

<a id="your-first-5-minutes"></a>
## 最初の 5 分

1. **セットアップを選びます。** 下のタスクでは、`bunx skills use first-fluke/oh-my-agent@oma-scm` で `oma-scm` を読み込むか、上のランタイム用インストールコマンドを使います。[セットアップを選ぶ](../web/docs/getting-started/choose-setup.md) で、両方の経路を説明しています。
2. **ランタイムをインストールした場合は、インストールを確認します。**

   ```bash
   oma doctor
   ```

   レポートには、CLI とスキルファイルの状態が表示されます。スキル数は、残っているスキルを含む、存在するファイルを反映します。現在のプリセットの選択とは一致しないことがあります。`oma` が見つからない場合は、新しいターミナルを開くか、`bun install --global oh-my-agent` を実行してください。
3. **既存の Git リポジトリを開き、読み取り専用のタスクを 1 つ実行します。** `oma-scm` は、名前付きプリセットのすべてに含まれます。Custom で選ぶときは、含めてください。

   ```text
   Use oma-scm to inspect this repository's current branch and working tree. Do not edit, stage, commit, or contact remotes. Report staged, unstaged, and untracked changes, with the Git commands and exit statuses actually observed.
   ```

4. **結果を確認します。** 報告されたブランチと変更は、Git の出力と一致するはずです。読み込み手順を終えることや、インストールを完了することは、このタスクが実行されたことを意味しません。

より大きな作業では、参照するスキルがインストール済みのワークフローを選んでください。`/oma-mode` は普通の文で書いた目標を受け取り、ワークフローを代わりに選びます。[チームの連携のしかた](#how-the-team-works-together) で、チームのワークフローを比較しています。

<a id="meet-the-team"></a>
## チームの紹介

チームを率いるのは、いま使っているエージェント自身です。`/work` と `/ultrawork` では、各作業を適切な専門家に渡し、専門家はそれぞれ独自のサブエージェントとして動きます。`/plan`、`/architecture`、`/docs` はそのロールのスキルを使って現在のセッションで実行され、`/review` と `/debug` はスコープが大きいときに担当の専門家を呼び出します。ロールが別ベンダーの CLI に割り当てられている場合は、`oma agent spawn` がその CLI で実行します。[Orca](https://github.com/stablyai/orca) の中では、代わりにすべての専門家が Orca ワーカーとして、ロールに設定されたベンダーで動きます。

| 専門家 | 持っているスキル | 呼び出し方 | 残すもの |
|---|---|---|---|
| **プロダクトマネージャー** (`pm-planner`) | oma-pm | `/plan` | Medium と Complex の作業では plan JSON と `docs/plans/work/` のトラッカー（Simple な依頼には直接の推奨案） |
| **アーキテクト** (`architecture-reviewer`) | oma-architecture | `/architecture` | `.agents/results/architecture/` の ADR または推奨案 |
| **バックエンド、フロントエンド、モバイル、データベース、インフラの各エンジニア** | oma-backend, oma-frontend + oma-design, oma-mobile, oma-db, oma-tf-infra | `/work`、`/ultrawork` | コード、テスト、タスクごとの `result-<agent>` ファイル |
| **QA レビューアー** (`qa-reviewer`) | oma-qa | `/review` | CRITICAL から LOW まで順位付けされた指摘。それぞれ file:line と修正コードつき |
| **デバッガー** (`debug-investigator`) | oma-debug | `/debug` | 最小限の修正、リグレッションテスト、`.agents/results/bugs/` のバグレポート |

<details>
<summary>残りのロールと、ロールを持たないスキル</summary>

| 専門家 | 持っているスキル | 呼び出し方 | 残すもの |
|---|---|---|---|
| **リファクタラー** (`refactor-engineer`) | oma-refactor | `/ultrawork` の REFINE フェーズ | 挙動を保つ小さなステップの変更と、タスクごとの `result-<agent>` ファイル |
| **ドキュメントキュレーター** (`docs-curator`) | oma-docs | `/docs`、または "verify docs" | `docs/generated/doc-refs.json` と、承認したドキュメントパッチ |
| **リサーチャー** (`research-explorer`) | oma-search, oma-market, oma-scholar | リサーチの依頼 | 出所つきの出典。市場ブリーフは `.agents/results/market/` |
| **エンジニア** (`engineer`) | 変更に必要なスキル | `/oma-mode`, `/work` | API とその画面のように複数のスキルにまたがる変更と、`result-<agent>` ファイル |
| **ジャッジ** (`judge`) | — | `/oma-mode` | 完了基準ごとの判定を `.agents/results/` に記録 |

インフラエンジニア（`tf-infra-engineer`）は、破壊的な、または本番環境に対する `apply` や `destroy` の前に必ず確認するよう指示されています。残りのスキル（brainstorm、security、scm、dev-workflow、observability、explanation、recap、translation、orchestration、skill-creation、コンテンツとメディア）には専任のロールがありません。エージェントが自分で読み込み、その多くはスキルインジェクターがプロンプトから適切なものを提案します。

</details>

<a id="how-the-team-works-together"></a>
## チームの連携のしかた

```text
 THINK   /brainstorm ......................... docs/decisions/<NNN>-<feature>.md
 PLAN    /plan · /architecture ............... plan JSON, API contracts, ADR
 DESIGN  /design ............................. DESIGN.md + tokens
 BUILD   /work · /ultrawork .................. code + result-<agent> files, engineers in parallel
 CHECK   /review · /security · /debug ........ findings, security evidence, regression test
 SHIP    /scm · /docs ........................ Conventional Commits, doc fixes
```

各ステップは次のステップにファイルを渡します。`/brainstorm` が保存した設計を `/plan` が読み、`/plan` はすべてのタスクにエージェント、依存関係、受け入れ基準、確認コマンドを持たせた計画を書き出します。`/work` は既存の `plan-*.json` を読み込み（なければ PM に作成させ）、エンジニアをティアごとに並列で起動し、タスクを検証して、QA レビューと修正のループを回します。`/ultrawork` は、ゲート付きの 5 つのフェーズと、変更に必要な分だけの独立したレビューを加えます。不要な段階は飛ばしてかまいません。どの段階も単独で動きます。

**どのワークフローでチームを動かすか？**

| やりたいこと | 実行 | 終わり方 |
|---|---|---|
| 目標を伝えて、あとは oma に任せる | `/oma-mode` | ルートを選び、どれを使うかを尋ねずに実行し、まっさらなコンテキストの judge がすべての完了基準を PASS と判定するまで続行。基準がブロックされたとき、または 5 回の iteration 後は部分的なレポートを出して停止 |
| 計画だけ | `/plan` | 複数領域の作業なら計画ファイル、小さな作業なら直接の推奨案 |
| 複数領域にまたがる機能を作る、または既存の `/plan` ファイルを実行する | `/work` | 既存の `plan-*.json` を読み込むか PM に作成させ、エンジニアをティアごとに並列で起動し、各タスクのチェックを検証し（最大 3 回）、QA レビューと修正のループを回します（CRITICAL と HIGH の指摘、レビューは最大 2 ラウンド） |
| 同じ構築に、独立したレビューを加えたもの | `/ultrawork` | ゲート付きの 5 フェーズ（PLAN、IMPL、VERIFY、REFINE、SHIP）と、変更に必要な分だけ、最大 10 個のレビュー。レビューはすべて新しいレビューアーセッションで実行 |
| タイマーで動くチーム | `oma schedule create qa-reviewer "review open PRs" --every 2h` | 実行ごとに `~/.oma/schedule/runs/<id>/` に Markdown ログを 1 つ |

ワークフローはスラッシュコマンドで始まります。ほとんどのランタイムでは `/work`、Kimi Code と Pi では `/skill:work` です。OpenCode では `@work`、ZCode では `$work` を使います。Codex ではメッセージにワークフローの名前を書きます（[詳細](./SUPPORTED_AGENTS.md#skills-and-workflows)）。普通の依頼では始まりませんが、プロンプト hook のあるランタイムではスキルのヒントが付きます。多言語のキーワードバンクがプロンプトと照合され、一致するスキルをエージェントに示します（「run a security audit」なら `oma-qa` が示されます）。ヒントは助言にとどまり、コードブロック内のキーワードは無視されます。

`/oma-mode`、`/work`、`/ultrawork` は、スラッシュコマンドでも平文（「ultrawork: add rate limiting」）でも、名前で呼び出すと **persistent** になります。その場合、エージェントが早めに終了しようとすると、「**workflow done**」または単に「stop」と言うまで作業に戻されます（メッセージを送るたびに最大 5 回）。平文で始められるワークフローはこれらだけで、それも名前で呼び出した場合に限ります。

**まだ計測していません。** oma が素の Claude Code より良い結果を出すかどうかは、まだ分かっていません。[プロンプト 1 つでの試行](../benchmarks/README.md)から分かるのは、どう動き、いくらかかるかです。oma でのビルド 4 回はそれぞれ $4.04〜$8.19、素の Claude Code でのビルド 1 回は $2.37 でした。この回数ではツールの順位は付けられません。

<details>
<summary>全ワークフロー</summary>

| コマンド | 内容 |
|---------|--------------|
| `/architecture` | 設計のトレードオフを比較検討し、推奨案、レビュー、または ADR を作成 |
| `/brainstorm` | アイデアと制約を探り、計画前に承認済みの設計をまとめる |
| `/convert` | PDF/HWP/Office を Markdown に変換、または ffmpeg で画像・動画・音声をトランスコード |
| `/debug` | バグを再現して根本原因を修正し、リグレッションテストを書き、類似パターンをスキャン |
| `/deepinit` | 既存のコードベースに必要な AGENTS.md を作成（他の文書は依頼時） |
| `/design` | デザインタスクのスコープを定め、oma-design を通じて指摘、DESIGN.md、またはトークンを提供 |
| `/docs` | ドキュメントの壊れた参照を見つけ、diff が触れたドキュメントにパッチを提案 |
| `/explain` | diff、PR、ブランチ、トピックを自己完結型のインタラクティブ HTML 解説に変換 |
| `/oma-mode` | 目標を受け取ってルートを選び、実行し、目標を達成するか上限に達するまで続行（persistent） |
| `/plan` | 機能を API コントラクト付きの優先度付きタスクに分解 |
| `/recap` | 1 日または期間内の AI 会話履歴を要約 |
| `/review` | セキュリティ（OWASP Top 10）、パフォーマンス、アクセシビリティ（WCAG 2.2 AA）、コード品質をレビュー |
| `/schedule` | 定期的な間隔で実行するエージェントジョブを登録 |
| `/scm` | ブランチ、マージ、コンフリクト、ワークツリー、Conventional Commits を扱う |
| `/security` | ソース、エージェントスキル、MCP コンポーネントをスキャンし、指摘を検証して CI ゲートを設定 |
| `/stack-set` | 技術スタックを検出し、ドメインスキル向けのスタック別リファレンスを生成 |
| `/ultrawork` | 5 フェーズ（PLAN、IMPL、VERIFY、REFINE、SHIP）。各レビューは新しいレビューアーセッションで実行（persistent） |
| `/video` | ブリーフからキー不要でも動くパイプラインで完成した MP4 を作成 |
| `/work` | 標準のマルチエージェントチームワークフロー。計画を読み込むか作成し、専門家を並列で動かし、タスクを検証して QA レビューを実行する（persistent） |

テストで、ラベル付きの英語・韓国語 212 プロンプトのコーパスで検出器を評価します。誤検出が 10% を超えるか見逃しが 20% を超えると CI が失敗します。最新の計測結果は **見逃し 0%、誤検出 0%** です。詳細なリファレンス: [Workflows](https://first-fluke.github.io/oh-my-agent/docs/core-concepts/workflows/)。

</details>

<a id="everything-in-the-box"></a>
## 機能一覧

<details>
<summary><strong>計画と設計</strong>: <code>/brainstorm</code>, <code>/plan</code>, <code>/architecture</code>, <code>/design</code></summary>

| コマンド | 内容 | 書き出すもの |
|---|---|---|
| `/brainstorm` | 確認の質問を 1 つずつ投げかけ、異なる仕組みのアプローチを 2〜3 案提示してから `/plan` に引き継ぎます。コードは書きません | `docs/decisions/<NNN>-<feature>.md` |
| `/plan` | 作業の規模を Simple、Medium、Complex で見積もります。Medium と Complex の作業はタスクに分割し、各タスクにエージェント、依存関係、受け入れ基準、確認コマンドを持たせます。作業が境界をまたぐ場合は API コントラクトを定義します | `.agents/results/plan-<sid>.json`、`docs/plans/work/<NNN>-<name>.md`、必要に応じて `.agents/results/api-contracts/` のコントラクト |
| `/architecture` | まず過去の決定を読み、少なくとも 2 つの選択肢を比較し、置き換えられた ADR を superseded とマークします | `.agents/results/architecture/` の ADR または推奨案 |
| `/design` | スコープとコンテキストを確定し、タスクに合ったデザインガイダンスを選んでから、監査の指摘、`DESIGN.md`、またはプロジェクト既存のトークンシステムに対応付けたトークンを提供します | 指摘、`DESIGN.md`、デザイントークン |

</details>

<details>
<summary><strong>構築</strong>: ドメインスキルと、それらをスタックに合わせる <code>/stack-set</code></summary>

| スキル | 作るもの |
|---|---|
| oma-frontend | トークン、i18n、アクセシビリティのルールに従う React/Next.js または Angular の UI |
| oma-backend | API、認証、データアクセス。router → service → repository のレイヤー構成 |
| oma-mobile | Flutter、React Native、Swift のアプリ |
| oma-db | スキーマ、マイグレーション、クエリチューニング、ベクトル/RAG 検索の計画 |
| oma-tf-infra | あらゆるクラウド向けの Terraform。ドリフト、破壊的変更、コストのリスクを明示 |
| oma-dev-workflow | mise タスク、lint/format/typecheck、commitlint、git hook、CI/CD、リリース |
| oma-observability | OpenTelemetry、SLO、アラート、インシデント調査 |

`/stack-set` はマニフェストを読み、backend、frontend、mobile の各スキル向けにスタック別のリファレンスを書き出します。monorepo では、フロントエンド・バックエンド・モバイルの各エンジニアは `apps/web` や `apps/api` など、よく使うフォルダのうち最初に見つかったもので起動します。ほかのフォルダを使うときは `-w` を指定します。

</details>

<details>
<summary><strong>レビュー、修正、出荷</strong>: <code>/review</code>, <code>/security</code>, <code>/debug</code>, refactor, <code>/scm</code></summary>

| コマンドまたはスキル | 内容 | 書き出すもの |
|---|---|---|
| `/review` | 依存関係の監査のあと、OWASP Top 10、パフォーマンス、WCAG 2.2 AA、コード品質をレビューします。すべての指摘に file:line と修正コードが付きます | チャット上のレポートと `.agents/results/result-review-<session>.md` |
| `/security` | ソース、エージェントスキル、MCP サーバーをスキャンし（Cisco Skill and MCP Scanner。Deepsec と Cloudflare `security-audit` は依頼された場合）、指摘を検証します。ペネトレーションテストは、明示的に依頼された場合に限り、ユーザーが用意してレビュー済みの実行プラットフォームに対してのみ実行します。ワークフローは、実行に失敗したエンジンを問題なしではなく失敗として報告するよう求めます | `.agents/results/security/<run-id>/` |
| `/debug` | 失敗を再現し、最小限の変更で根本原因を修正し、リグレッションテストを追加し、同じパターンがほかにないかスキャンします | 修正とテスト、`.agents/results/bugs/` のバグレポート |
| oma-refactor | 挙動を変えずに構造を変えます。先に特性化テストを書き、それからリファクタリングだけを小さなステップで進めます | `.agents/results/refactor/` |
| `/scm` | 論理的な変更ごとに分けた Conventional Commits。ブランチ、マージ、リベース、ワークツリー | コミットとブランチ |

</details>

<details>
<summary><strong>ドキュメントとナレッジ</strong>: <code>/deepinit</code>, <code>/docs</code>, <code>/explain</code>, <code>/recap</code>, translation</summary>

| コマンドまたはスキル | 内容 | 書き出すもの |
|---|---|---|
| `/deepinit` | コードから読み取れないことを書き残し、エージェントが既存のリポジトリで正しく働けるようにします | `AGENTS.md` |
| `/docs` | 壊れた参照を見つけ、diff が触れたドキュメントにパッチを当て（承認したパッチのみ）、古くなった翻訳を見つけます | `docs/generated/doc-refs.json`、パッチ済みのドキュメント |
| `/explain` | PR、ブランチ、ステージ済みの変更を 5 問のクイズ付き HTML ウォークスルーに、トピックを 1 ページのビジュアル解説に変換します | `.agents/results/explain/<date>-<slug>.html` |
| `/recap` | 複数のツールにまたがる AI との会話を、1 日または期間単位で要約します | `.agents/results/recap/<date>.md` |
| oma-translation | ネイティブが書いたように読める翻訳。プレースホルダー、コード、ロケールキーは変わりません | 翻訳されたテキスト |

</details>

<details>
<summary><strong>リサーチ</strong>: 検索、市場調査、論文、アカデミックライティング</summary>

| スキル | 内容 | 書き出すもの |
|---|---|---|
| oma-search | ドキュメント、Web、コードの検索。実際に読んだものと抜粋だけを見たものを区別して示します | 出典つきの結果 |
| oma-market | コミュニティシグナルからペインポイント、トレンド、競合を調べ、SWOT、Porter's 5 Forces、PESTEL で整理します | `.agents/results/market/<topic>-<date>.md` |
| oma-scholar | PDF 全文（約 10K トークン）の代わりに、コンパクトな claims ファイル（Knows 形式、約 700 トークン）を読む論文検索 | `<paper>.knows.yaml` |
| oma-academic-writing | ルーブリックに照らしてアカデミックな文章を起草・監査します | 手元のファイル |

</details>

<details>
<summary><strong>コンテンツとメディア</strong>: <code>/video</code>, <code>/convert</code>, スライド、画像、音声</summary>

| コマンドまたはスキル | 作るもの | 書き出すもの |
|---|---|---|
| `/video` | ショート動画、解説動画、デモを完成した MP4 として作成。キーが必要なプロバイダーにはキー不要のフォールバックがあります | manifest 付きの `.agents/results/videos/<run>/` |
| oma-slide | 1920×1080 の HTML デッキ。PDF、PNG、PPTX にエクスポート | `.agents/results/slides/<session>/` |
| oma-image | サインイン済みのベンダー CLI で画像を生成。並べて比較することも可能 | `.agents/results/images/<run>/` |
| oma-voice | Voicebox アプリによるローカルの音声合成と文字起こし | `.agents/results/voice/<run>/` |
| `/convert` | PDF、HWP、Office から Markdown への変換。ffmpeg による画像・動画・音声の変換 | 入力ファイルの隣 |

これらのパイプラインは、ソースやベンダーキーがないとき、黙って中身の薄い結果を返さずにそのことを報告します。

</details>

<details>
<summary><strong>指示しなくても動く hook</strong></summary>

| Hook | 内容 | オフにする方法 / 上限 |
|---|---|---|
| キーワード起動 | 普通の依頼が `/oma-mode`、`/work`、`/ultrawork` のいずれかを名前で挙げたとき、そのワークフローを始めます | 質問、名前に触れただけの文、貼り付けたテキスト、コードブロックはスキップ |
| スキルインジェクター | プロンプトに合ったスキルをエージェントに示します | persistent workflow が動いている間は一時停止 |
| Stop ゲート | persistent workflow を作業に戻します（Orca の中と、サブエージェントの実行中を除く）。`oma goal set --gate test` を設定すると、そのスクリプトが 25 秒以内に 0 で終了したときに終了を許可します | 「workflow done」と言う。あなたのメッセージがないまま 5 回ブロックした場合も解除 |
| リファクタガード | 終了時に、500 行を超える編集済みファイルを `refactor-engineer` 向けにフラグ付けします | オプトイン: `refactor_guard.enabled` |
| ロールガード | Claude Code と Codex で、レビューや調査だけを行うロールによるプロジェクトの編集と、すべてのロールによる `.agents/` の編集を止めます | `role_guard.enabled: false`。シェル経由の編集は検出できません |
| シークレットガード | `*.env`、`*.pem`、`id_rsa*`、`*.tfstate` などのファイルの `git add` をブロックします | そのコマンドにだけ `OMA_SCM_ALLOW_SECRETS=1` を前置 |
| コード検索ガード | プロジェクト内でのネイティブな再帰検索をブロックし、エージェントに `oma-code`、Serena か Gortex を使わせます。ほかの作業も兼ねるコマンドはヒント付きでそのまま実行されます | `providers.code_intelligence_guard: off` |
| テストフィルター | テスト出力から失敗とサマリーだけを残し、消費トークンを減らします | `OMA_TEST_FILTER=0` |
| セッションメモリー | セッションを切り替えたり再開したりしたとき（またはコンパクション後）、アクティブなセッションの最近のイベントと AgentMemory の想起結果を再注入します | メモリープロバイダー `none` または `OMA_NO_AGENTMEMORY=1` で想起をオフ。ローカルのイベントスナップショットは残る |

`oma hook probe` は、oma のプロンプト hook が各ランタイムの hook 入力を受け付けるかを確認します（ランタイム自体は起動しません）。各ランタイムがどの hook を接続するかは [ホストごとの違い](#host-differences) にあります。

</details>

<details>
<summary><strong>並列エージェントとセッション</strong></summary>

- `oma agent spawn <role> "<task>" <sid>` は Antigravity、Claude Code、Codex、Cursor、Grok、Kimi Code、Kiro、OpenCode、pi、Qwen Code でロールを実行し、`--isolation worktree` と `--fallback-vendors` を指定できます。これらのディスパッチ先は、インストーラー連携先の一部です。
- `oma run worktrees` は、プランのタスクごとに専用のフォルダーを作ります。`oma run merge` は確認のうえで完了したタスクをコミットしてマージし、その結果に対してプランのチェックを実行します。
- レビューには `--read-only` を付けます。エージェントはファイルを変更せず、回答がレポートとして保存されます。Claude Code、Codex、Grok、Qwen Code は `oma agent review` と同じ方法で起動し、Pi は `edit`、`write`、`bash`、`powershell` なしで起動します。ほかの CLI では、明示的な `read_only_flag` が必要です。フラグがない、空である、または既知の衝突するフラグだと、ディスパッチは止まります。カスタムフラグは、CLI またはラッパー側で対応を宣言します。Pi のツール除外は、任意の拡張や MCP ツールを制限しません。OMA は OS のサンドボックスを追加しません。
- `oma state list --all-projects` と `oma state get <sid>`: セッションと記録されたすべてのイベント。
- `oma stats get`（生産性メトリクス）、`oma retro`（git の振り返り）、`oma recap --window 7d`（複数の AI ツールでやったこと）。
- `oma visualize --affected <paths>`: 変更した `.agents/` ファイルに依存するスキル、ワークフロー、エージェント、チェック。

</details>

<details>
<summary><strong>コードインテリジェンス、メモリー、MCP</strong></summary>

| スロット | デフォルト | 代替 |
|---|---|---|
| ドキュメント | Context7 | — |
| Web 検索 | ランタイム標準の検索 | Brave Search |
| コードインテリジェンス | `oma-code` | Serena、Gortex（実験的） |
| セマンティックメモリー | AgentMemory | Honcho（実験的）、none |
| ブラウザ MCP | Aside | Chrome DevTools、Firefox DevTools、ego lite |

`oma-code` は、コードについての質問に答える OMA 独自のプログラムです。すべてのファイルを検索し、TypeScript、JavaScript、Python、Dart ではシンボル、定義、使用箇所、エラーも見つけます。対応するホストでは、編集のたび、またシェルコマンドのたびにどのエラーが新しいかもエージェントに伝わります。質問ごとに必要なものを起動して終了するため、何も常駐しません。プロバイダーの選択はエージェントのランタイムとは独立しており、利用できる機能はプロバイダーとホストによって異なります。

TypeScript、Python、Dart のコードに関する新しい 883 問では、`oma-code 0.3.1` が 874 問正解、Serena が 869 問、Gortex が対応する 853 問中 677 問でした。`oma-code` は TypeScript と JavaScript でリードしています。Serena は Dart でリードし、エージェントが質問する頻度で種類ごとに重み付けした場合もリードしています。全種類を合わせると両者の差は偶然の範囲になり得ます。質問は自分たちで作成しました。すべての数値と公平でない点: [`crates/README.md`](../crates/README.md#benchmark) · [Capability Providers](./capability-providers.md#oma-code)。

エージェントは外部サービスを使わず、`.agents/state/` のプレーンなファイルで連携します。詳細: [機能プロバイダー](./capability-providers.md)。

</details>

<details>
<summary><strong>使うほど良くなる仕組み</strong></summary>

- `oma skill eval` は、ホールドアウトタスクでスキルの向上幅を baseline と比べて測定します（[skill-eval ガイド](../web/docs/guide/skill-eval.md)）。
- `oma emit` は、`.agents/` のソースを Agent Skills パッケージ、Agent Plugins パッケージ、Claude Code プラグインマーケットプレイス、または `AGENTS.md` としてエクスポートします。

</details>

<details>
<summary><strong>設定と安全装置</strong></summary>

- ユーザーが所有する `.agents/oma-config.yaml` 1 つは、アップデート後も残ります（リセットするのは `oma update --force` だけです）。その上にプライベートな `.local.yaml` のオーバーレイを重ねられます。`language` は応答言語を設定します。
- プロジェクトルール（backend、commit、database、debug、design など）は、Claude Code と Cursor ではネイティブのルールとして読み込まれ、Codex、Qwen Code、Pi 向けに書き出される管理対象の `AGENTS.md` ブロックにインデックスされます。
- アップデート時には、設定とマイグレーションのバックアップが `.agents/backup/` に残ります。同梱のスキルとワークフローはその場で置き換えられるため、ローカルの変更はそれらの外に置いてください。`oma uninstall --dry-run` は削除される内容を表示します。`first-fluke/oma-update-action@v1` は CI で `oma update` を実行し、PR を作成します。

</details>

<details>
<summary><strong>全スキル</strong></summary>

| スキル | 内容 |
|---|---|
| **oma-academic-writing** | アカデミックな文章を起草・改稿・監査する |
| **oma-architecture** | アーキテクチャのトレードオフを評価してモジュール境界を定め、ADR/ATAM/CBAMで分析する |
| **oma-backend** | Python、Node.js、RustでAPI、認証、データアクセスを構築する |
| **oma-brainstorm** | 作り始める前に、いっしょにアイデアを探る |
| **oma-db** | スキーマ、マイグレーション、インデックス、ベクトルストアを設計する |
| **oma-debug** | 根本原因を特定してバグを修正し、リグレッションテストを書く |
| **oma-design** | トークン、アクセシビリティ、レスポンシブレイアウトを備えたデザインシステムを構築する |
| **oma-dev-workflow** | CI/CD、リリース、monorepoタスクを自動化する |
| **oma-docs** | ドキュメントの参照切れを検出してコード変更に同期させ、翻訳のずれを指摘する |
| **oma-explanation** | diff、PR、ブランチ、トピックを自己完結型のHTML解説にまとめる（コード変更にはクイズ付き） |
| **oma-frontend** | React/Next.jsまたはAngularでUIを構築する |
| **oma-hwp** | HWP、HWPX、HWPML、Word、Excel、PowerPointファイルをMarkdownとして読み込む |
| **oma-image** | 画像や参照画像ベースのバリエーションを生成し、画像の一か所を変更し、AIベンダーを並べて比較することもできる |
| **oma-market** | コミュニティのシグナルから市場を調査し、SWOT・5F・PESTELで整理する |
| **oma-mobile** | Flutter、React Native、ネイティブSwiftでモバイルアプリを構築する |
| **oma-observability** | メトリクス、ログ、トレース、SLO、インシデント調査にまたがるオブザーバビリティ作業をルーティングする |
| **oma-orchestration** | CLIから複数のエージェントを並列で実行する |
| **oma-pdf** | PDFファイルをMarkdownに変換する |
| **oma-pm** | タスクを計画し、要件を分解し、APIコントラクトを定義する |
| **oma-qa** | 変更内容を正確性、OWASPセキュリティ、パフォーマンス、アクセシビリティの観点でレビューする |
| **oma-recap** | 会話履歴をテーマ別の作業サマリーにまとめる |
| **oma-refactor** | ホットスポットの絞り込み、特性化テスト、リファクタリングだけの小さなステップで、挙動を変えずにリファクタリングする |
| **oma-scholar** | 学術文献を検索し、主張・根拠・ピアレビューをまとめたKnows論文サイドカーを作成する |
| **oma-scm** | ブランチ、マージ、ワークツリー、Conventional Commitsを管理する |
| **oma-search** | クエリごとに最適なソースへルーティングし、各結果の出所と、実際に読んだかどうかを報告する |
| **oma-security** | ソース、エージェントスキル、MCPコンポーネントをスキャンして指摘を検証する。ペネトレーションテストはユーザーが用意したレビュー済みのプラットフォームでのみ実行する |
| **oma-skill-creation** | 新しいOMAスキルを作成・監査する |
| **oma-slide** | HTMLプレゼンテーションデッキを生成し、PDF/PNG/PPTXへエクスポートする |
| **oma-tf-infra** | Terraformでマルチクラウドインフラをプロビジョニングする |
| **oma-translation** | ネイティブスピーカーが書いたように読める文章に翻訳する |
| **oma-unslop** | 製品画面やランディングページの文言を見直して簡潔にします。 |
| **oma-video** | キー不要でも動くHyperFramesパイプラインで、ショート動画・解説動画・デモ動画を生成する |
| **oma-voice** | オンデバイスでボイスオーバーを生成し、音声を文字起こしする |

</details>

<a id="works-with"></a>
## 対応ランタイム

インストーラーの対象: Claude Code、Codex CLI、Cursor、Antigravity、Qwen Code、Grok、Kiro、Kimi、OpenCode、Pi、GitHub Copilot、Hermes、CommandCode、ZCode。スキップしたランタイムは `oma link <vendor>` で接続できます。ランタイムによって提供される hook が異なります。完全なマトリクスは [対応エージェント](./SUPPORTED_AGENTS.md) にあります。

- **Orca IDE:** [OMA for Orca](../integrations/orca/README.md) は、サイドバーパネルとコマンドパレットのアクションを追加します（Orca 1.4.197 以上で実験的プラグインを有効化）。
- **DeepSeek Harness:** [OMA for DeepSeek Harness](../integrations/dsh/README.md) は、Cordis プラグインを通じて OMA のチェックを接続します。`PATH` 上に `oma` が必要です。

<details>
<summary>ランタイムのロゴ（インストーラーの対象と Amp、DeepSeek Harness）</summary>

ネイティブ = oma がランタイム自身の設定ファイルを書き出します。アダプター = oma が hook やエージェントの shim も追加します。Amp は `.agents/skills/` を自分で読み込み、インストーラーの対象ではありません。

<table>
<colgroup>
<col span="6" style="width:16.67%" />
</colgroup>
<tr>
<td align="center">
<a href="https://claude.com/product/claude-code"><img src="https://github.com/anthropics.png?size=120" alt="Claude Code" width="48" height="48" /></a><br/>
<strong>Claude Code</strong><br/>
<sub>ネイティブ + アダプター</sub>
</td>
<td align="center">
<a href="https://github.com/openai/codex"><img src="https://github.com/openai.png?size=120" alt="Codex CLI" width="48" height="48" /></a><br/>
<strong>Codex CLI</strong><br/>
<sub>ネイティブ + アダプター</sub>
</td>
<td align="center">
<a href="https://antigravity.google"><img src="./assets/agents/antigravity.png" alt="Antigravity" width="48" height="48" /></a><br/>
<strong>Antigravity</strong><br/>
<sub>ネイティブ SSOT</sub>
</td>
<td align="center">
<a href="https://cursor.com"><img src="https://github.com/cursor.png?size=120" alt="Cursor" width="48" height="48" /></a><br/>
<strong>Cursor</strong><br/>
<sub>ネイティブ + アダプター</sub>
</td>
<td align="center">
<a href="https://github.com/QwenLM/qwen-code"><img src="https://github.com/QwenLM.png?size=120" alt="Qwen Code" width="48" height="48" /></a><br/>
<strong>Qwen Code</strong><br/>
<sub>ネイティブディスパッチ</sub>
</td>
<td align="center">
<a href="https://github.com/deepseek-ai/deepseek-harness"><img src="https://github.com/deepseek-ai.png?size=120" alt="DeepSeek Harness" width="48" height="48" /></a><br/>
<strong>DeepSeek Harness</strong><br/>
<sub>Cordis プラグイン</sub>
</td>
</tr>
<tr>
<td align="center">
<a href="https://pi.dev/"><img src="./assets/agents/pi.svg" alt="Pi" width="48" height="48" /></a><br/>
<strong>Pi</strong><br/>
<sub>ネイティブ互換</sub>
</td>
<td align="center">
<a href="https://github.com/anomalyco/opencode"><img src="./assets/agents/opencode.png" alt="OpenCode" width="48" height="48" /></a><br/>
<strong>OpenCode</strong><br/>
<sub>ネイティブ互換</sub>
</td>
<td align="center">
<a href="https://ampcode.com"><img src="./assets/agents/amp.png" alt="Amp" width="48" height="48" /></a><br/>
<strong>Amp</strong><br/>
<sub>.agents/skills を読み込む</sub>
</td>
<td align="center">
<a href="https://github.com/features/copilot"><img src="https://github.com/github.png?size=120" alt="GitHub Copilot" width="48" height="48" /></a><br/>
<strong>GitHub Copilot</strong><br/>
<sub>ネイティブ + アダプター</sub>
</td>
<td align="center">
<a href="https://grok.x.ai"><img src="./assets/agents/grok.png" alt="Grok Build" width="48" height="48" /></a><br/>
<strong>Grok Build</strong><br/>
<sub>ネイティブ hook</sub>
</td>
<td align="center">
<a href="https://kiro.dev"><img src="./assets/agents/kiro.png" alt="Kiro CLI" width="48" height="48" /></a><br/>
<strong>Kiro CLI</strong><br/>
<sub>ネイティブ hook + エージェント</sub>
</td>
</tr>
</table>

<p align="center"><sub><a href="./SUPPORTED_AGENTS.md">& その他</a></sub></p>

</details>

<a id="host-differences"></a>
<details>
<summary>ホストごとの違い: キーワード検出と Stop ゲートが使えるランタイム</summary>

| ランタイム | キーワード検出 | Stop ゲート |
|---|---|---|
| Claude Code, Codex CLI, Qwen Code, Grok, Kimi | あり | あり |
| Cursor | あり | あり（フォローアップメッセージとして再投入） |
| Antigravity | あり | あり（`oma` ラッパーではなく bun でハンドラーを実行） |
| OpenCode, Pi | あり | ベストエフォート（Pi は `agent_settled` を含むビルドが必要） |
| Kiro | あり | なし: Kiro は Stop hook の出力を無視する |
| CommandCode | プロンプト hook なし | あり |
| GitHub Copilot | 一部: Copilot はプロンプト hook のテキストを破棄する | あり |
| Hermes, ZCode | hook なし | hook なし |

</details>

<a id="per-agent-models"></a>
<details>
<summary>エージェント別モデル</summary>

`.agents/oma-config.yaml` の `model_preset` で、各エージェントロールが使うモデルを選びます。デフォルトの `auto` は、実行中のランタイム自身のエージェント・モデル設定に従います。

```yaml
language: en
model_preset: auto   # auto | free | antigravity | claude | codex | cursor | kiro | mixed | qwen

# Optional per-agent overrides; they win over the preset
agents:
  backend: { model: openai/gpt-6.1-terra, effort: high }
```

- `mixed` は、アーキテクチャ、QA、PM、docs に Claude を、実装ロールに Codex の `gpt-6.1-terra` を使うため、Claude Code と Codex CLI の両方が必要です。
- `free` は FreeLLMAPI ゲートウェイを経由するため、`FREELLM_API_KEY` と稼働中のサーバーが必要です。
- `kiro` はインストーラーのメニューにありません。設定ファイルで指定してください。
- `oma doctor --profile` は、ロールごとに解決されたモデルを出力します。
- 完全ガイド: [エージェント別モデル](https://first-fluke.github.io/oh-my-agent/docs/guide/per-agent-models/)

</details>

## FAQ

<details>
<summary><strong>すべてのスキルが必要ですか？</strong></summary>

いいえ。[スキルプリセット](#install) を参照してください。`All` が無難なデフォルトです。

</details>

<details>
<summary><strong>動いているかどうかはどうやってわかりますか？</strong></summary>

`oma doctor` はインストール済みのスキルを表示し、hook が `oma` を見つけられないときに警告します。persistent workflow の間は、`oma state list` でアクティブなセッションを、`oma state get <sid>` でそのゲートイベントを確認できます。 CLI がプロジェクトのアセットより古いときにも警告します。

</details>

<details>
<summary><strong>トークンは多くかかりますか？</strong></summary>

たいていは、かかります。スキルはタスクが必要とするときだけ読み込まれますが、マルチエージェントのワークフローやまっさらなコンテキストでのレビューはそのぶん多く消費します。[プロンプト 1 つでの試行](../benchmarks/README.md)では、oma でのビルドのコストは素の Claude Code の 1.7〜3.5 倍でした。

</details>

<details>
<summary><strong>Stop hook がブロックし続けます。どうすれば抜けられますか？</strong></summary>

「stop」「cancel」「workflow done」のいずれかだけを書いたメッセージを送るか（ほかの対応言語でもかまいません）、`.agents/state/<workflow>-state-<sid>.json` を削除してください。どちらもしなくても、あなたのメッセージがないまま 5 回ブロックすると自動的に解除され、ワークフローは失敗として記録されます。

</details>

<details>
<summary><strong>アップデートやアンインストールはどうしますか？</strong></summary>

`oma update` は設定を保ったままスキル、ワークフロー、hook を更新します（`--with-new-skills` でそのリリースの新しいスキルを追加し、`oma update mcp` でブラウザ MCP を選び直します）。`oma uninstall --dry-run` は削除される内容を表示し、`oma uninstall` は実際に削除します。`oma-config.yaml`、`mcp.json`、自分で書いたスキルは残ります。そのほかの対処法: [Troubleshooting](https://first-fluke.github.io/oh-my-agent/docs/guide/troubleshooting/)。

</details>

<details>
<summary><strong>oh-my-agent はモデルに何を任せていますか？</strong></summary>

計画と次のステップの選択は、エージェントのモデルに任せています。oma には固定のワークフローグラフはありません。oma がモデルの外側で強制するのは、ツールのガードレール（シークレットガードと検索ガード）、予算、リトライと停止の上限、イベントログ、そしてゲートを設定した場合の、プロジェクト自身のチェックが通るまで待つ終了です。

</details>

<a id="learn-more"></a>
## さらに学ぶ

- **[ドキュメントサイト](https://first-fluke.github.io/oh-my-agent/)**: ガイド、チュートリアル、CLI リファレンス。まずは [Quick Start](https://first-fluke.github.io/oh-my-agent/docs/getting-started/quick-start/) と [Installation](https://first-fluke.github.io/oh-my-agent/docs/getting-started/installation/) から。
- **[なぜ oh-my-agent なのか](https://first-fluke.github.io/oh-my-agent/docs/getting-started/why-oh-my-agent/)**: 選ぶべき場面とトレードオフ
- **[ベンチマークレポート](../benchmarks/README.md)**: 1 つのプロンプトで oma、素の Claude Code、superpowers、ECC、oh-my-claudecode を試した結果。方法論、スコア、スクリーンショット、注意点つき
- **[対応エージェント](./SUPPORTED_AGENTS.md)**: ランタイムごとの対応マトリクス
- **[詳細ドキュメント](./AGENTS_SPEC.md)**: 技術仕様とアーキテクチャ
- **[機能プロバイダー](./capability-providers.md)**: `oma-code`、Serena、および実験的な Gortex と Honcho の設定、ルーティング、制限

> GitHub でプロジェクトにスターを付けるには:
>
> ```bash
> gh api --method PUT /user/starred/first-fluke/oh-my-agent
> ```
>
> スターターテンプレート: [fullstack-starter](https://github.com/first-fluke/fullstack-starter)

## Star History

[![Star History Chart](https://star-history.dera.page/svg?repos=first-fluke/oh-my-agent&type=date&legend=bottom-right)](https://star-history.dera.page/#first-fluke/oh-my-agent&type=date&legend=bottom-right)

## 参考文献

<details>
<summary>このプロジェクトが基づく研究（論文 6 本）</summary>

- Li, X., Liu, Y., Chen, W., You, B., Di, Z., He, Y., Zheng, S., Choe, K. W., Sun, J., Wang, S., Tao, C., Li, B., Zhao, X., Geng, H., Wu, X., Zhou, J., Chen, X., Xing, H., Li, Y., … Song, D. (2026). *SkillsBench: Benchmarking how well agent skills work across diverse tasks* (Version 4) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2602.12670
- Yu, G., & Wang, X. (2026). *Knows: Agent-native structured research representations* (Version 1) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2604.17309
- Liang, Q., Wang, H., Liang, Z., & Liu, Y. (2026). *From skill text to skill structure: The scheduling-structural-logical representation for agent skills* (Version 4) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2604.24026
- Chen, C., Yu, Q., Gu, Y., Huang, Z., Li, H., Liu, H., Liu, S., Liu, J., Peng, D., Wang, J., Yan, Z., Meng, F., Qin, E., Che, C., & Hu, M. (2026). *The scaling laws of skills in LLM agent systems* (Version 1) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2605.16508
- Huang, Z., Xu, J., Yang, Y., Gong, Z., Yang, Q., Tian, M., Wang, X., Lv, C., Gao, X., Dai, Q., Liu, B., Qiu, K., Yang, X., Chen, D., Zheng, X., & Luo, C. (2026). *From raw experience to skill consumption: A systematic study of model-generated agent skills* [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2605.23899
- Hong, D. B., Imani, A., & Ahmed, I. (2026). *From anatomy to smells: An empirical study of SKILL.md in agent skills* (Version 2) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2607.01456

</details>

## ライセンス

MIT + NO CLAUDE License (MITNC-1.0). See [LICENSE](LICENSE).
Versions and contributions before 2026-12-20 were released under the MIT License; this is historical context only and is not a license for the current code.
