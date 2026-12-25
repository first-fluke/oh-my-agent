---
name: recap
description: Daily or period recap via `oma-recap`. Resolves a date or period from natural language, invokes `oma recap --json`, delegates theme analysis and Markdown formatting to the skill, and reports a TL;DR plus saved path.
disable-model-invocation: true
metadata:
  oma-kind: workflow
---

- Follow `.agents/skills/_shared/core/execution-policy.md` for authorization, clarification, verification, and completion. Execute required steps on the selected path in dependency order; apply documented branch and skip conditions.
- **Never modify `.agents/` definitions.** SSOT protection covers skills, workflows, rules, agents, and config. It does NOT cover this workflow's own output at `.agents/results/recap/` — writing there is the expected behaviour, not a violation.
- **Follow the host-LLM contract** in `.agents/skills/oma-recap/SKILL.md`: theme analysis, grouping rules, and Markdown output format are owned by the skill. This workflow only resolves intent, runs the CLI, and reports.
- **Never auto-translate technical terms** in the saved recap (project names, tool names, CLI flags).

---

> **Vendor note:** This workflow executes inline (no subagent spawning). All vendors invoke `oma recap` directly.

---

1. Turn the request into one of these and run it:
   - a day (without a date: today): `oma recap --date YYYY-MM-DD --json` (always pass the date: the bare command is a rolling 24 hours, not today)
   - a calendar period (this week, last month) or a date range: `oma recap --since YYYY-MM-DD --until YYYY-MM-DD --json`, both days included; a week starts on Monday
   - a rolling period (last 3 days, past 2 weeks): `oma recap --window <N>d --json`; over 30 days, use `--since` the first day instead
   - add `--tool <names>` only when the user names tools (`grok`, `claude`, `codex`, `qwen`, `cursor`, `antigravity`)

   Without `oma`, follow `.agents/skills/oma-recap/resources/without-cli.md`. With neither, name the requested range and the missing sources instead of writing a recap.
2. Group and save the result as `.agents/skills/oma-recap/SKILL.md` says.
3. Show only the three main points and the saved path. Add one line when coverage is limited (no CLI, little or no history) or when you assumed a date or period.
