---
title: "ガイド：Codex の権限"
sidebar_label: Codex の権限
description: 自分で開始した Codex セッションでエージェントがレポートを保存できない理由、保存を許可する設定、その設定で変わるほかの点を説明します。
---

# ガイド：Codex の権限

エージェントはレポートを `.agents/results` に、メモとロックを `.agents/state` に書き込みます。Codex は `.agents` を読み取り専用にします。自分で開始した Codex セッションでこの 2 つのフォルダーを開けるのは、自分の Codex 設定だけです。この設定はすべてのプロジェクトで Codex の権限を広げるため、oh-my-agent は書き込みません。

`oma agent spawn` など、oh-my-agent が起動するエージェントに設定は不要です。oh-my-agent がエージェントごとに 2 つのフォルダーを開きます。

---

## Codex が保護するもの

信頼済みのプロジェクトでは、エージェントはプロジェクトと一時フォルダーを変更でき、コマンドはネットワークを使えません。`.agents`、`.codex`、`.git`、`.aws` は、その中のすべてを含めて読み取り専用のままです。詳しくは Codex のドキュメントの [Protected paths in writable roots](https://learn.chatgpt.com/docs/agent-approvals-security#protected-paths-in-writable-roots) を参照してください。

設定がない場合、エージェントがレポートを保存するときの動作は次のとおりです。

| Codex セッション | 結果 |
|:-----------------|:-----|
| 対話型 | エージェントがそこにあるファイルを編集する前に、Codex が確認を求める。そこに書き込むシェルコマンドは拒否される |
| 確認なし：`codex exec`、または `approval_policy = "never"` | 書き込みは失敗し、レポートはエージェントの回答にだけ残る |

---

## 設定

次の行を `~/.codex/config.toml` に追加します。`CODEX_HOME` を設定している場合は `$CODEX_HOME/config.toml` に追加します。`default_permissions` は、ファイル内の最初の `[table]` より上に置く必要があります。

```toml
default_permissions = "oma"

[permissions.oma]
extends = ":workspace"

[permissions.oma.filesystem.":workspace_roots"]
".agents/results" = "write"
".agents/state" = "write"
```

次のセッションから、エージェントは確認なしで 2 つのフォルダーに書き込めます。`.agents` のほかの部分と、`.codex`、`.git`、`.aws` は読み取り専用のままです。コマンドは引き続きネットワークを使えません。

この行は[権限プロファイル](https://learn.chatgpt.com/docs/permissions)です。Codex はプロファイルをベータ版としており、今後変わる可能性があります。

---

## この設定で変わるほかの点

この設定は、oh-my-agent を使うプロジェクトだけでなく、すべてのプロジェクトに適用されます。

- **信頼するかどうかをまだ決めていないプロジェクト。** 設定がなければ、Codex はそのプロジェクトを読み取り専用にします。設定があると、エージェントは保護されたフォルダーを除き、プロジェクト全体と一時フォルダーを変更できます。対話型の Codex は、最初にフォルダーを信頼するかどうかを確認します。`codex exec` は確認しません。
- **`trust_level = "untrusted"` としたプロジェクト。** Codex は引き続き、すべてのコマンドの前に確認を求めます。許可したコマンドは、2 つのフォルダーにも書き込めるようになります。
- **以前からのサンドボックス設定。** Codex はプロファイルか以前の設定のどちらか一方だけを使います。自分のファイルから `sandbox_mode` と `[sandbox_workspace_write]` を削除し、独自のフォルダーとネットワークアクセスはプロファイルに移します。

```toml
[permissions.oma.workspace_roots]
"~/shared" = true

[permissions.oma.network]
enabled = true
```

---

## 設定が効かない場合

- **プロジェクトが以前のサンドボックスを選んでいる。** 信頼済みプロジェクトの `.codex/config.toml` に `sandbox_mode` があると、プロファイルは無効になります。コマンドラインの `--sandbox` でも同じです。
- **Linux でフォルダーがない。** Linux の Codex は、コマンドの開始前に存在するフォルダーだけを開きます。`oma install`、`oma update`、`oma link` は、プロジェクトに 2 つのフォルダーを作成します。Git はこれらを無視するため、新しくクローンした後は `oma link` を実行します。グローバルインストールだけの場合は、`mkdir -p .agents/results .agents/state` で作成します。

プロジェクトが Codex を使い、2 つのフォルダーが開いていない間、`oma doctor` はヒントを表示します。ヒントはコマンドの結果を変えません。

## 関連項目

- [Codex フックの信頼設定](./codex-hook-trust.md)：Codex に必要なもう 1 つの承認
- [エージェントの結果と再開](./agent-results-and-resume.md)：エージェントが 2 つのフォルダーに保存する内容
