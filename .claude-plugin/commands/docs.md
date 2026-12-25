---
description: Documentation drift detection and sync via `oma-docs`. Verify mode
  finds broken refs in all repo markdown (default glob `**/*.md`), sync mode
  proposes patches for docs affected by a git diff, i18n mode surfaces stale
  translations, and lint mode checks CJK em-dash style plus wrong-language
  placeholders across all locales.
disable-model-invocation: true
---

<!-- oma:generated -->

Read and follow `.agents/skills/docs/SKILL.md` step by step. If that file is missing, the project is not set up yet. The plugin's session-start hook sets it up in the background, so ask the user to run this command again in a minute. When the file is still missing, or `.agents/state/plugin-bootstrap.last-error.log` exists, the user runs `oma install` in the project.
