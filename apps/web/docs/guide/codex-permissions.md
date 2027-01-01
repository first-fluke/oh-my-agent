---
title: "Guide: Codex Permissions"
sidebar_label: Codex Permissions
description: Why agents cannot save their reports in a Codex session that you start yourself, the setting that allows it, and what else that setting changes.
---

# Guide: Codex Permissions

An agent writes its report to `.agents/results`, and its notes and locks to `.agents/state`. Codex keeps `.agents` read-only. In a Codex session that you start yourself, only a setting in your own Codex configuration opens these two folders. oh-my-agent does not write that setting, because it gives Codex more rights in every project.

Agents that oh-my-agent starts, for example with `oma agent spawn`, need no setting: oh-my-agent opens the two folders for each of them.

---

## What Codex protects

In a project that you trust, agents can change the project and the temporary folders, and their commands have no network. `.agents`, `.codex`, `.git`, and `.aws` stay read-only, with everything below them. The Codex documentation describes this under [Protected paths in writable roots](https://learn.chatgpt.com/docs/agent-approvals-security#protected-paths-in-writable-roots).

Without the setting, this happens when an agent saves its report:

| Codex session | Result |
|:--------------|:-------|
| Interactive | Codex asks you before the agent edits a file there. A shell command that writes there is refused |
| Without questions: `codex exec`, or `approval_policy = "never"` | The write fails, and the report is only in the answer of the agent |

---

## The setting

Add these lines to `~/.codex/config.toml`, or to `$CODEX_HOME/config.toml` if you set `CODEX_HOME`. `default_permissions` has to stand above the first `[table]` of the file.

```toml
default_permissions = "oma"

[permissions.oma]
extends = ":workspace"

[permissions.oma.filesystem.":workspace_roots"]
".agents/results" = "write"
".agents/state" = "write"
```

From the next session on, agents write to the two folders without a question. The rest of `.agents` stays read-only, and so do `.codex`, `.git`, and `.aws`. Commands still have no network.

The lines are a [permission profile](https://learn.chatgpt.com/docs/permissions). Codex marks profiles as beta: they may change.

---

## What else the setting changes

The setting counts in every project, not only in those with oh-my-agent:

- **Projects that you have not decided about.** Without the setting, Codex keeps such a project read-only. With it, agents can change the whole project and the temporary folders, except the protected folders. The interactive Codex first asks whether you trust the folder. `codex exec` does not ask.
- **Projects that you marked `trust_level = "untrusted"`.** Codex still asks before every command. A command that you allow can then write to the two folders too.
- **Your older sandbox settings.** Codex uses either a profile or the older settings, never both. Remove `sandbox_mode` and `[sandbox_workspace_write]` from your file, and move your own folders and network access into the profile:

```toml
[permissions.oma.workspace_roots]
"~/shared" = true

[permissions.oma.network]
enabled = true
```

---

## When the setting does not work

- **The project selects the older sandbox.** `sandbox_mode` in the `.codex/config.toml` of a trusted project switches the profile off, and so does `--sandbox` on the command line.
- **A folder is missing on Linux.** There, Codex opens a folder only if it exists before a command starts. `oma install`, `oma update`, and `oma link` create both folders in a project. Git ignores them, so run `oma link` after a fresh clone. If you only have a global install, create them yourself: `mkdir -p .agents/results .agents/state`.

`oma doctor` shows a hint while a project uses Codex and the two folders are not open. The hint does not change the result of the command.

## See also

- [Codex hook trust](./codex-hook-trust.md): the other approval that Codex needs from you
- [Agent results and resume](./agent-results-and-resume.md): what agents save in the two folders
