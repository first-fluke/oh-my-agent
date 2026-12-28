---
name: oma-recap
description: "Summarize AI conversation histories for a specified date or period. Use for daily work recaps and cross-tool activity summaries."
---

# Recap of AI conversations

Turns the conversations with AI tools of a day or a period into a summary by theme or project, saved as Markdown.

## Steps
1. Turn the request into a date or a range. Without a date it is today, passed as `--date`; a bare `--window` or no option is a rolling window that ends now.

   | The request | Option |
   |---|---|
   | A day, also a relative one or a weekday (yesterday, last Monday) | `--date YYYY-MM-DD` |
   | A calendar period or a range (this week, last month) | `--since` the first day, `--until` the last; a week starts on Monday |
   | A rolling period (last 3 days, past 2 weeks) | `--window Nd`; over 30 days, `--since` the first day, because `--window` stops at 30 |

   When signals conflict ("지난주 어제"), take the more specific one and say what you assumed.
2. Collect the history. Without the CLI, follow `resources/without-cli.md`; it reads only Claude's history (`~/.claude/history.jsonl`), so report that limit.
   ```bash
   oma recap --date YYYY-MM-DD --json
   oma recap --since YYYY-MM-DD --until YYYY-MM-DD --json  # both days included
   oma recap --window 7d --json
   oma recap --tool claude,codex --json  # also grok, qwen, cursor, antigravity
   ```
3. Read **all** records, then group them as below.
4. Write the recap with the templates of `resources/output-formats.md`: the daily format for a date or a period under 3 days, once per calendar day; the multi-day format from 3 days on.
5. Save it to `.agents/results/recap/{date}.md`, a period to `.agents/results/recap/{start-date}~{end-date}.md`, and display it as well.

## Grouping
- A theme is content, not a tool: consecutive prompts on one topic belong together. A theme of its own spans 15 minutes or more, judged by the gaps between timestamps and the number of prompts. The rest goes under "Miscellaneous".
- From 3 days on, group by project, ordered by activity, and write it like a sprint report. Small projects go under "Side Projects".
- For each theme or project take the core work, the key decisions, the combination of tools, and the artifacts, in 2-4 bullets.
- When several tools were used in one time window, name the path ("Designed in Antigravity -> Implemented in Claude -> Reviewed in Codex") and what the switches show.

## Rules
- **Evidence**: a prompt proves a request, not a result. Work is **completed** only with an explicit completion or result message, a receipt, or an artifact that supports the outcome. It is **in progress** with evidence of progress, otherwise **requested**. A tool call or elapsed time proves no completion.
- **TL;DR** first: the top 3 supported outcomes with project name and status, without tool names. Then the **overview**, which begins with "I" and keeps the status of each item.
- Time ranges only in the daily format: `(AM/PM/Evening HH:MM~HH:MM)`. AM: ~12:00, PM: 12:00~18:00, Evening: 18:00~.
- Write in the language of the prompt, then `language` in `.agents/oma-config.yaml`, then English. No em dashes (`—`): use commas, periods, or parentheses.
- History that is missing or thin: name the source and the range, keep the recap short and note the limited coverage. No record in the whole range: write "no activity recorded" in the recap and save it. An ambiguous timestamp takes the configured timezone, and the recap states that assumption.

## Hand over
- A retrospective of commits: `oma retro`. Productivity metrics: `oma stats get`.
- Watching an agent that runs: `oma agent status <session-id> <agent-id>`, or the worker list inside Orca.
