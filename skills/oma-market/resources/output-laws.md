# Output LAWs — oma-market

The upstream `last30days` engine owns the output contract: it emits the badge
as the first line of `--emit=compact` output and its SKILL.md defines numbered
LAWs (no `Sources:` block, no invented title, no em/en-dash, no `##` headers in
a GENERAL-query body, inline `[name](url)` citations, engine footer, …). Read
them there — they are the authority and change with each release.

This file lists only the oma-side obligations that sit on top.

## O1 — Pass the engine's structure through

Badge first line, the prose template, and footer come from the engine. Do not
re-title, re-section, or reorder them. `Ranked Evidence Clusters` is the
engine's working material: cite from it, never copy it into the brief.
Framework sections go **after** the
engine body and **before** the engine footer, so that the footer and what
upstream puts after it stay at the end. Use the exact headers `## SWOT`,
`## Porter's Five Forces`, `## PESTEL` (these `##` headers are the one
sanctioned exception to LAW 4, as COMPARISON sections already are upstream).

## O2 — Frameworks cite clusters, never invent

Every framework cell references a cluster or representative that exists in
the engine output, as `[name](url)`. Missing URL → plain text, never `[name]()`.

## O3 — Coverage transparency

If the engine footer or stderr lists skipped / failed sources, keep that list
visible in the brief and say it in the chat summary.

## O4 — One brief, one date

`.agents/results/market/{topic-slug}-{YYYYMMDD}.md`. Same-day rerun overwrites.

## O5 — Personal-data refuse

Refuse research that targets a private individual's personal data before
running the engine. Founders, creators, and public handles are allowed
(upstream person mode).

## Self-check (after writing the draft)

```bash
# Write the candidate brief first; these checks read its actual bytes.
f=".agents/results/market/<slug>-<date>.md"
head -1 "$f" | grep -q '^🌐 last30days '           || echo "FAIL: badge not first line"
sed -E 's/"[^"]*"//g; s/“[^”]*”//g; s/\[[^]]*\]\([^)]*\)//g' "$f" |
  grep -nE '—|–'                                   && echo "FAIL: em/en-dash outside a quote or title"
grep -niE '^(Sources|References|Citations):' "$f" && echo "FAIL: sources block"
grep -nE '\[[^]]+\]\(\)' "$f"                     && echo "FAIL: empty citation"
awk '/All agents reported back/{seen=1} seen && /^## (SWOT|Porter|PESTEL)/{print "FAIL: framework after the engine footer"}' "$f"
```

Check the newly written draft, not an older output at the same path. Fix and re-check until clean; do not deliver a brief that fails the badge or
empty-citation checks.
