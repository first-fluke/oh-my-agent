---
title: Benchmarks
description: Five Claude Code harnesses built the same children's 3D learning platform MVP from an identical prompt. The trial shows how they work and what they cost, not which one is better.
---

# Benchmarks

Five Claude Code harnesses built the same children's 3D creative learning platform MVP from an identical raw prompt. A 5-axis rubric scores the results (functional, spec, visual, engineering, efficiency).

**This is a trial, not a ranking.** The table holds one build per harness, and a new build can change every score. Whether oh-my-agent gives better results than plain Claude Code has not been measured yet.

> Run conditions: `claude-opus-4-6`, effort `max`, `--max-budget-usd 20`, `--no-session-persistence`, `--setting-sources project,local`. OAuth via the user's logged-in `claude` CLI (no `ANTHROPIC_API_KEY`).

---

## Harnesses compared

| Harness | Mechanism |
|---|---|
| `vanilla` | bare Claude Code, no plugin/skill (baseline) |
| `oma` | `oh-my-agent` source-seeded (`.agents/` + `.claude/`) |
| `omc` | `oh-my-claudecode` via `--plugin-dir` |
| `ecc` | `everything-claude-code` installed to `~/.claude/` |
| `superpowers` | `superpowers` via `--plugin-dir` |

---

## Scores

| Harness | **Total** | Func/35 | Spec/15 | Visual/20 | Eng/20 | Eff/10 |
|---|---|---|---|---|---|---|
| vanilla | 70.7 | 28.5 | 11.7 | 12 | 12.5 | 6 |
| oma | 80.6 | 32 | 13.3 | 15.3 | 15 | 5 |
| omc | 74.1 | 33.5 | 6.7 | 14.4 | 14.5 | 5 |
| ecc | 70.2 | 28.5 | 9.7 | 13 | 15 | 4 |
| superpowers | 72.9 | 30 | 9.3 | 11.6 | 14 | 8 |

### Run economics

| Harness | Turns | Duration | Cost | Files (src) |
|---|---|---|---|---|
| vanilla | 42 | 8m 56s | $2.37 | 16 |
| oma | 31 | 15m 56s | $4.04 | 21 |
| omc | 61 | 9m 02s | $1.92 | 14 |
| ecc | 79 | 10m 20s | $3.84 | 22 |
| superpowers | 39 | 8m 13s | $1.28 | 18 |

---

## Landing page comparison

| vanilla | oma | omc | ecc | superpowers |
|---|---|---|---|---|
| ![vanilla](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/vanilla/01-landing.png) | ![oma](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/oma/01-landing.png) | ![omc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/omc/01-landing.png) | ![ecc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/ecc/01-landing.png) | ![superpowers](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/superpowers/01-landing.png) |

Full per-screen comparisons (world builder, AI panel, gallery, save→reload state) live in the [GitHub benchmark report](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks).

---

## How the axes are computed

| Axis | Weight | Key signals | Tooling |
|---|---|---|---|
| **Functional** | 35 | build exit, dev-server boots (HTTP 200 ≤45s), 5 user-journey checks, lint, ts-clean | `pm install/build/lint`, curl, chrome-devtools MCP, `tsc --noEmit` |
| **Spec** | 15 | 13 explicit prompt deliverables, real-API bonus | LLM judge with brace-balanced JSON extractor |
| **Visual** | 20 | anti-patterns, child-friendly UX, design-system consistency, accessibility | LLM judge over screenshots |
| **Engineering** | 20 | code breadth, TS strict, max file size + folder depth, deferred-stub markers, no hardcoded keys | static analysis (jq + grep + find) |
| **Efficiency** | 10 | turns to complete, wall-clock duration, cost-per-file | `claude -p` result JSON |

Spec and visual judges run 3 times per harness via `judge-multi.sh` and per-item scores are averaged across rounds. Implementation lives at [`benchmarks/scoring/multiaxis/`](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks/scoring/multiaxis).

---

## Caveats

1. **superpowers prompt override**: necessary for the harness to function in non-interactive mode (its `<HARD-GATE>` brainstorming skill blocks single-shot runs). Result reflects "what superpowers can do once the gate is bypassed", not pure apples-to-apples.
2. **Multi-judge averaging on spec + visual, single-run journey**: journey judging requires a live dev server, so it stays single-run. Treat journey gaps under ~2 points as noise. Sample size is 1 build per harness, and for oma it is the last of 4: they scored 88.0, 75.5, 77.1 and 80.0 points and cost $6.57, $8.19, $6.24 and $4.04. Its skills were changed between these builds, and a gradient was removed from its hero title by hand before the last scoring (80.6).
3. **Cost normalization**: the efficiency axis uses cost-per-file; absolute cost ($1.28–$4.04 in the table) is not reflected in the score.
4. **Lint points for oma were given without a check**: its build has a `next lint` script without a config, so lint never ran, and the scorer gives the full 5 points in that case. vanilla, ecc and superpowers got 0 because their lint ran and failed.

---

## Reproduce

```bash
# Run all harnesses (sequential, ~45 min, ~$15-20 in API spend)
./benchmarks/run.sh

# Multiaxis scoring per harness (5-axis, 100pt) — single judge round
for h in vanilla oma omc ecc superpowers; do
  ./benchmarks/scoring/multiaxis/score.sh \
    /tmp/oma-benchmark-<timestamp>/projects/$h \
    $h \
    /tmp/oma-benchmark-<timestamp>/results/$h.json \
    /tmp/oma-benchmark-<timestamp>/multiaxis/$h
done

# Generate the report
./benchmarks/scoring/multiaxis/build-report.sh \
  /tmp/oma-benchmark-<timestamp> \
  $(pwd)
```

The full per-harness narrative, raw scores, and screenshots are maintained at [`benchmarks/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/benchmarks/README.md). That file is generated by `build-report.sh` from each run's `multiaxis/*.json`, so it's always in sync with the latest scoring artifacts.
