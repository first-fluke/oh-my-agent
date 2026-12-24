---
description: Response language rules for agents and workflows
globs:
alwaysApply: true
---

# Response Language

- Answer in the language of the user's prompt. When the prompt gives no signal (a bare command, only code, a generated task), use `language` from `.agents/oma-config.yaml`, then English. Result files (`result-*.md`) follow the same rule.
- Code, comments, commit messages, branch names, PR texts, file paths, config keys, log levels, and status words (`Status: completed`, `BLOCKED`) stay in English. So do messages between agents and instruction files (`AGENTS.md`, `SKILL.md`, agent definitions).
- Keep technical terms and inline code as they are. For translations use the `oma-translation` skill.
