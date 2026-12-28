---
name: oma-market
description: Research customer pain points, trends, and competitors through the
  OMA market engine. Use for market discovery or voice-of-customer analysis.
---

# Market research from community signals

The installed upstream engine `last30days` does the research; this skill checks the topic, frames the result for pain, trend, competitor or discovery, and saves one brief. Never fall back to a synthesis from WebSearch alone and present it as market research.

## Steps
1. Run `oma market detect-trap "<topic>"` before anything else. Exit 2: show the REFUSE reason with its suggested reframing and stop; `--force` only after the user has explicitly confirmed again. Exit 4: the topic is invalid, stop.
2. Run `oma market resolve --json`. It looks for the engine in installed skill folders such as `~/.agents/skills/last30days/` (a `market.path` / `LAST30DAYS_HOME` pin wins) and for Python 3.12 or later on PATH, through `uv`, or pinned with `market.python` / `LAST30DAYS_PYTHON`. `ok: false`: report `reason` and stop.
   - No engine: ask the user, then `oma market update --yes`. It installs the `last30days` version that OMA has reviewed, or moves an installed copy to it. That is another author's program, so it needs the user's yes; without `--yes` the command installs nothing and says what it is about.
   - No Python: relay the install hint, and resolve again once an authorized interpreter is installed. Do not expect the engine's own Python check to install one: it is skipped here.
3. Read the engine's contract at `engine.skillMd` **top to bottom**. It is long by design; do not skim. `engine.root` is its `SKILL_DIR`.
4. Classify the intent by `resources/intent-rules.md`, which maps it to engine flags and frameworks. Record intent, flags and frameworks with subject `market.route-selection` as `references/_shared/runtime/route-selection.md` says, with what decided it: the explicit flag, `--vs`, or the keyword score.
5. Follow the contract exactly: Step 0 (first-run setup wizard, with the user's consent), intent parsing, Step 0.45 (its own check of the query), Step 0.5 / 0.55 (handles, subreddits and hashtags, when WebSearch is available), Step 0.75 (query plan). Skip only its "Runtime Preflight" Python-hunt block: `oma market run` already has the interpreter.
6. Where the contract says `"${LAST30DAYS_PYTHON}" "${SKILL_DIR}/scripts/last30days.py" <args>`, run `oma market run <args>` with the **same arguments**: in the foreground, `--emit=compact`, with 5 minutes of timeout, 10 for the second discovery command. It passes them through to the engine and adds `--save-dir` from `market.save_dir` (default `.agents/results/market/raw/`) unless you pass one.
7. Write the brief to `.agents/results/market/{topic-slug}-{YYYYMMDD}.md` in the order that the upstream OUTPUT CONTRACT sets: the engine's badge line (`🌐 last30days · …`) first, copied as printed, then its prose, then the framework sections, then the engine footer. The ranked clusters stay out of the body; they are the only evidence that a framework section may cite.
8. Run the self-check of `resources/output-laws.md` against the written file, repair and check again, then preview the first 50 lines. Report the path and the sources that the footer lists as skipped; never fill such a gap with other evidence.

```bash
TOPIC="VS Code pain points"
oma market detect-trap "$TOPIC"
oma market resolve --json            # read .engine.skillMd, then follow it
# … upstream Steps 0 / 0.45 / 0.5 / 0.55 / 0.75 …
oma market run "$TOPIC" --plan "$QUERY_PLAN_FILE" --subreddits=vscode --emit=compact --save-suffix=v3
```

```yaml
outputs:
  - name: market-brief
    description: Single LAW-compliant markdown brief with framework sections
    artifact: ".agents/results/market/*.md"
    required: true
```

No CLI gate reads this block for `oma-market` (`oma verify` checks `outputs:` only for agent-type skills); the self-check enforces the brief.

## Intents and flags
- A request may carry `--intent pain|trend|competitor|discovery`, `--vs <entity>` and `--frameworks auto|none|swot,5f,pestel`; they steer this skill. `--days 7|30|90|180` and every other native `last30days` flag of the contract goes to the engine as it is, such as `--discover`, `--hiring-signals`, or `--drill` for a follow-up.
- Frameworks: pain and trend take SWOT; competitor takes SWOT and Porter's 5F; discovery takes SWOT and PESTEL. Load only the chosen ones: `resources/frameworks/swot.md`, `resources/frameworks/porters-5f.md`, `resources/frameworks/pestel.md`.
- `--vs <entity>` or "A vs B" in the request is competitor intent and runs the upstream COMPARISON flow: two passes and the head-to-head.
- A person, a company or a ticker keeps the upstream handling: person mode, hiring signals, StockTwits.

## Sources and failures
- A source without its key or cookies is skipped inside the engine, and the run goes on. Reddit, HN, GitHub, Polymarket and web always run. arXiv, Techmeme and Digg need their helper CLIs on PATH (`arxiv-pp-cli`, `techmeme-pp-cli`, `digg-pp-cli`); the engine's first-run setup installs them.
- The setup wizard may write `~/.config/last30days/.env`, with the user's consent; that folder holds the engine's settings and keys. Relay its messages, and those of its Python check, exactly as the contract says.
- The engine exits non-zero: report stderr word for word. Write nothing from partial stdout unless the contract says that the compact output is still valid.
- Other failures: `resources/error-playbook.md`. The commands and the points to check, step by step: `resources/execution-protocol.md`, `resources/checklist.md`.

## Hand over
- Web research without a market question: `oma-search`. Academic literature: `oma-scholar`.
- Scheduled monitoring or a live dashboard: `oma schedule <action>` around this skill.