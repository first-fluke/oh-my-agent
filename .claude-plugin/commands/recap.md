---
description: Daily or period recap via `oma-recap`. Resolves a date or period
  from natural language, invokes `oma recap --json`, delegates theme analysis
  and Markdown formatting to the skill, and reports a TL;DR plus saved path.
disable-model-invocation: true
---

<!-- oma:generated -->

Read and follow `.agents/skills/recap/SKILL.md` step by step. If that file is missing, the project is not set up yet. The plugin's session-start hook sets it up in the background, so ask the user to run this command again in a minute. When the file is still missing, or `.agents/state/plugin-bootstrap.last-error.log` exists, the user runs `oma install` in the project.
