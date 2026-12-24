---
name: oma-recap
description: "Summarize AI conversation histories for a specified date or period. Use for daily work recaps and cross-tool activity summaries."
---

# AI Tool Conversation History Summary

Analyze AI tool conversation histories for a given period and generate themed work summaries.

## Scheduling

### Goal
Collect AI tool conversation history for a date or window and synthesize it into a themed, project-oriented recap with saved Markdown output.

### Intent signature
- User asks for daily recap, weekly/monthly summary, standup notes, work log, tool usage pattern, or AI conversation history analysis.
- User wants conversation histories grouped by work content rather than raw chronological logs.

### When to use
- Summarizing a day or period of work activity
- Understanding the overall flow of work across multiple AI tools
- Analyzing tool-switching patterns between sessions
- Preparing daily standups, weekly retros, or work logs

### When NOT to use
- Git commit-based code change retrospective -> use `oma retro`
- Real-time agent monitoring -> use `oma agent status <session-id> <agent-id>` (inside Orca, its worker list)
- Productivity metrics -> use `oma stats get`

### Expected inputs
- Date, relative date, time window, or tool filter
- Conversation history available through `oma recap --json` or fallback sources
- Desired daily or multi-day recap scope

### Expected outputs
- Markdown recap saved to `.agents/results/recap/{date}.md` or range filename
- TL;DR, overview, themes/projects, miscellaneous or side projects, and tool usage patterns
- User-facing summary in the response language

### Dependencies
- `oma recap --json`
- Optional Claude fallback history at `~/.claude/history.jsonl`, read with `jq` and `date`
- `.agents/oma-config.yaml` for language behavior

## Structural Flow

### Transitions
- If no date is specified, use today via `--date` (bare `--window` is a rolling window ending now, not calendar-aligned).
- If the period is 3 days or longer, group by project instead of day chronology; a shorter one uses the daily format once per calendar day.
- If CLI is unavailable, use Claude fallback only and report scope limits.
- If tasks are under threshold, group them into Miscellaneous or Side Projects.

### Failure and recovery
- If history is unavailable, report missing source and requested range.
- If timestamps are ambiguous, use configured timezone and state assumption.
- If extracted data is sparse, produce a concise recap and note limited coverage.
- If the range has no records at all, write "no activity recorded" in the recap and save it.

### Exit
- Success: recap file exists and summary is displayed.
- Partial success: missing tools/history or fallback-only coverage is explicit.

## Logical Operations

### Canonical command path
1. Resolve the requested date or window per Resolve Date; default to today.
2. Collect normalized conversation history with the matching command. Collect Data covers the tool filter and the fallback when the CLI is not installed.
   ```bash
   oma recap --date YYYY-MM-DD --json
   oma recap --window 7d --json
   oma recap --json  # rolling last 24h, not "today"
   ```
3. Read all extracted records, then group and classify themes or projects per Theme Analysis and Grouping.
4. Write the recap in the daily or multi-day template per Output Format and check it against that template.
5. Save the recap per Save Results and display it.

### Resource scope and effects
Reads local conversation history (prompts and project activity) through `oma recap`, or `~/.claude/history.jsonl` in the fallback. Writes one recap Markdown file under `.agents/results/recap/`.

### Guardrails

1. **Evidence status**: A prompt alone proves a request, not a result. Mark work **completed** only with an explicit completion/result message, a receipt, or an artifact that supports the stated outcome. Mark it **in progress** with progress evidence; otherwise call it **requested**. Do not infer completion from a tool invocation or elapsed time.
2. **TL;DR required**: Top 3 supported outcomes. Use "completed" only when the evidence-status rule permits it; otherwise summarize requested or in-progress work plainly. Project name + status/outcome. No tool names or unnecessary detail.
3. **Overview**: After TL;DR, describe the flow. Start with "I" as subject and preserve evidence status.
4. **Daily (periods under 3 days)**: themes by time block (15+ min), one dated block per calendar day. Rest goes to "Miscellaneous".
5. **Multi-day (3d+)**: sections by project, ordered by activity. Read like a sprint report, not a daily log.
6. **2-4 bullets per theme/project**: Concise essentials only. Don't enumerate every step.
7. **Themes by content**: Group by actual work, not by tool.
8. **Time range (daily only)**: `(AM/PM/Evening HH:MM~HH:MM)`. AM: ~12:00, PM: 12:00~18:00, Evening: 18:00~.
9. **Response language**: the user's prompt language first, then `language` in `.agents/oma-config.yaml`, then English.
10. **No em dashes**: Use commas, periods, or parentheses instead of `—` (em dash).

### Process

### 1. Resolve Date

Determine the target date or window from the user's natural language input. Default is today.

**Resolution rules:**
- Relative day references (today, yesterday, day before yesterday, etc.) → calculate `--date YYYY-MM-DD`
- Specific date mentions (month + day, or full date) → convert to `--date YYYY-MM-DD`
- Relative weekday references (last Monday, this Friday, etc.) → calculate the date
- Calendar periods (this week, last week, this month, etc.) → one `--date YYYY-MM-DD` call for each day of the period up to today, merged into one recap; a week starts on Monday
- Rolling periods (last 3 days, past 2 weeks, etc.) → convert to `--window Nd`
- No date specified → today, resolved to `--date YYYY-MM-DD`
- Conflicting signals ("지난주 어제") → take the more specific one and say which you assumed
- The CLI caps windows at 30 days (longer values are trimmed with a warning) — when a requested period gets capped, say so in the recap

### 2. Collect Data

Extract normalized conversation history via CLI.

```bash
# Today (calendar day, all tools); other date and window forms are in the canonical command path
oma recap --date $(date +%F) --json

# Tool filter (supported: grok, claude, codex, qwen, cursor, antigravity)
oma recap --tool claude,codex --json
```

**Without the CLI**: follow `resources/without-cli.md`. It reads only Claude's history.

### 3. Theme Analysis and Grouping

Read **all** extracted data and analyze with the following criteria:

**Grouping rules:**
- Only classify as a separate theme if the work spans **15+ minutes** (based on timestamp gaps and prompt count)
- Merge consecutive prompts on the same topic into one theme
- Collect sub-15-minute tasks into a "Miscellaneous" section
- Classify each item as requested, in progress, or completed per the evidence-status guardrail

**Cross-tool analysis:**
- Track workflow when multiple tools are used in the same time window
- Example: "Designed in Antigravity -> Implemented in Claude -> Reviewed in Codex"
- Derive insights from tool-switching patterns

**Extract from each theme:**
- Core work performed
- Key decisions made
- Tool combinations used
- Artifacts produced (docs, code, config, etc.)

### 4. Output Format

Use the markdown templates in `resources/output-formats.md`: the daily format
for a single date or a period under 3 days, the multi-day format with its
grouping rules for 3 days or longer.

### 5. Save Results

Save to `.agents/results/recap/{date}.md` and display the recap as well.
For periods of more than one day, use `{start-date}~{end-date}.md` format.

```bash
# Example paths
.agents/results/recap/2026-04-12.md
.agents/results/recap/2026-04-06~2026-04-12.md
```

## References

- Output format templates: `resources/output-formats.md`
- Recap without the `oma` CLI: `resources/without-cli.md`
- Recap CLI: `oma recap --json`
- Language config: `.agents/oma-config.yaml`
- Claude fallback history: `~/.claude/history.jsonl`