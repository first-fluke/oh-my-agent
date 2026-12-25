---
title: "指南：Codex 权限"
sidebar_label: Codex 权限
description: "在你自行启动的 Codex 会话中，智能体为什么无法保存报告、哪项设置允许保存，以及该设置还会改变什么。"
---

# 指南：Codex 权限

智能体把报告写入 `.agents/results`，把笔记和锁写入 `.agents/state`。Codex 将 `.agents` 保持为只读。在你自行启动的 Codex 会话中，只有你自己的 Codex 配置才能开放这两个文件夹。这项设置会在每个项目中扩大 Codex 的权限，因此 oh-my-agent 不会替你写入。

由 oh-my-agent 启动的智能体（例如通过 `oma agent spawn`）不需要设置：oh-my-agent 会为每个智能体开放这两个文件夹。

---

## Codex 保护什么

在你信任的项目中，智能体可以更改项目和临时文件夹，其命令没有网络访问权限。`.agents`、`.codex`、`.git` 和 `.aws` 及其全部内容保持只读。Codex 文档在 [Protected paths in writable roots](https://learn.chatgpt.com/docs/agent-approvals-security#protected-paths-in-writable-roots) 中说明了这一点。

没有这项设置时，智能体保存报告的结果如下：

| Codex 会话 | 结果 |
|:-----------|:-----|
| 交互式 | 智能体编辑其中的文件之前，Codex 会询问你。向其中写入的 shell 命令会被拒绝 |
| 不询问：`codex exec` 或 `approval_policy = "never"` | 写入失败，报告只出现在智能体的回答中 |

---

## 设置

把以下几行添加到 `~/.codex/config.toml`；如果你设置了 `CODEX_HOME`，则添加到 `$CODEX_HOME/config.toml`。`default_permissions` 必须位于文件中第一个 `[table]` 之前。

```toml
default_permissions = "oma"

[permissions.oma]
extends = ":workspace"

[permissions.oma.filesystem.":workspace_roots"]
".agents/results" = "write"
".agents/state" = "write"
```

从下一次会话开始，智能体无需询问即可写入这两个文件夹。`.agents` 的其余部分以及 `.codex`、`.git` 和 `.aws` 保持只读。命令仍然没有网络访问权限。

这几行是一个[权限配置文件](https://learn.chatgpt.com/docs/permissions)。Codex 将权限配置文件标为 Beta 功能，今后可能变化。

---

## 这项设置还会改变什么

这项设置在每个项目中都有效，而不仅限于使用 oh-my-agent 的项目：

- **你尚未决定是否信任的项目。** 没有这项设置时，Codex 将此类项目保持为只读。有了这项设置，除受保护的文件夹外，智能体可以更改整个项目和临时文件夹。交互式 Codex 会先询问你是否信任该文件夹。`codex exec` 不会询问。
- **你标记为 `trust_level = "untrusted"` 的项目。** Codex 仍会在每条命令之前询问。你允许的命令此时也可以写入这两个文件夹。
- **你以前的沙箱设置。** Codex 要么使用权限配置文件，要么使用以前的设置，不会同时使用两者。请从你的文件中删除 `sandbox_mode` 和 `[sandbox_workspace_write]`，并把你自己的文件夹和网络访问移到权限配置文件中：

```toml
[permissions.oma.workspace_roots]
"~/shared" = true

[permissions.oma.network]
enabled = true
```

---

## 设置不起作用时

- **项目选择了以前的沙箱。** 受信任项目的 `.codex/config.toml` 中的 `sandbox_mode` 会关闭该权限配置文件，命令行中的 `--sandbox` 也是如此。
- **在 Linux 上缺少文件夹。** 在 Linux 上，Codex 只开放命令启动之前已经存在的文件夹。`oma install`、`oma update` 和 `oma link` 会在项目中创建这两个文件夹。Git 会忽略它们，因此全新克隆之后请运行 `oma link`。如果只有全局安装，请自行创建：`mkdir -p .agents/results .agents/state`。

只要项目使用 Codex 而这两个文件夹尚未开放，`oma doctor` 就会显示一条提示。该提示不会改变命令的结果。

## 另请参阅

- [Codex 钩子信任](./codex-hook-trust.md)：Codex 需要你给出的另一项批准
- [结果与恢复](./agent-results-and-resume.md)：智能体在这两个文件夹中保存的内容
