---
description: Write the AGENTS.md a project needs (commands, decisions with their
  reasons, what is forbidden), and other harness documents when asked
disable-model-invocation: true
---

<!-- oma:generated -->

Read and follow `.agents/skills/deepinit/SKILL.md` step by step. If that file is missing, the project is not set up yet. The plugin's session-start hook sets it up in the background, so ask the user to run this command again in a minute. When the file is still missing, or `.agents/state/plugin-bootstrap.last-error.log` exists, the user runs `oma install` in the project.
