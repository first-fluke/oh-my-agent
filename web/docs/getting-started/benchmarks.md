---
title: Benchmarks
description: oma-code 0.2.3 benchmark results across 661 code-intelligence questions and the 5-harness Claude Code MVP build trial.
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

---

## Code intelligence (`oma-code 0.2.3`)

Separate from the harness trial above, **661** code-intelligence questions across TypeScript (229), Python (224), and Dart (208) cover `references`, `references (no use)`, `definition`, `definition (many)`, `outline`, `diagnostics`, and `live` edits. The prototype is an unreleased trial version of `oma-code` itself, written in Python with small C++ and JavaScript helpers to test the design before `oma-code` was written in Rust; nobody can install it, and it is not another product. Comparisons with it show how `oma-code` changed and say nothing about other tools, as no other tool has answered these 661 questions. On 25 December 2026, `oma-code 0.2.2` and the prototype ran on them blind: `0.2.2` got 636 right (96.2%) and the prototype got 640 (2 wrong and 15 silent). After repairing what `0.2.2` missed, `oma-code 0.2.3` answered the same 661 questions on 26 December and got **657 right (99.4%)**, so 657 checks those fixes on known questions and is not a blind comparison against the prototype's 640.

### Accuracy

- **657 / 661 (99.4%) right** (up from 636/661 in `0.2.2` with no regressions), **0 wrong**, **0 silently incomplete**, and **49 / 49** batched `definition (many)` answers right.
- Both `open` answers (TypeScript `references`) named all 6 missing places (`why: "undecided"`), while **125 of the 657** right answers also named places in `open` when nothing was missing (76 of 227 TypeScript, 23 of 223 Python, 26 of 207 Dart).
- The 2 `refused` answers are 1 Python query exceeding the 1,000 MB memory ceiling (also refused by the prototype) and 1 Dart `diagnostics` query in a package with an uninstalled dependency (`notInstalled`).

| Language | Asked | Right | Wrong | Silent | Open | Refused |
|---|---:|---:|---:|---:|---:|---:|
| TypeScript | 229 | 227 (99.1%) | 0 | 0 | 2 | 0 |
| Python | 224 | 223 (99.6%) | 0 | 0 | 0 | 1 |
| Dart | 208 | 207 (99.5%) | 0 | 0 | 0 | 1 |
| **Total** | **661** | **657 (99.4%)** | **0** | **0** | **2** | **2** |

### Speed and memory

Measured in 3 interleaved rounds against the prototype (one question at a time, alternating start order). Ratios are per-question medians (`oma-code 0.2.3 / prototype`; lower is better). Because `oma-code` runs no daemon, resident memory between questions is **0 MB**. The time gain comes from Dart (0.56x); in TypeScript `0.2.3` needs more than the prototype (1.08x time, 1.34x memory), and in Python about the same (1.04x time, 1.09x memory).

| Language | Questions | Wall time p50 (p95) | Time ratio | Peak RSS p50 (p95) | Memory ratio | Instructions ratio (with client) |
|---|---:|---:|---:|---:|---:|---:|
| TypeScript | 229 | 52 ms (1,218 ms) | 1.08x | 78 MB (800 MB) | 1.34x | 1.04x |
| Python | 223 | 101 ms (757 ms) | 1.04x | 35 MB (247 MB) | 1.09x | 1.00x |
| Dart | 207 | 93 ms (3,741 ms) | 0.56x | 26 MB (329 MB) | 0.38x | 0.67x |
| **All** | **659** | **89 ms (1,446 ms)** | **0.94x** | **35 MB (613 MB)** | **1.05x** | **0.91x** |

- Overall vs prototype: median wall time **89 ms** vs 116 ms (**0.94x**), median peak RSS **35 MB** vs 42 MB (**1.05x**), and **0.91x** instructions including the prototype's Python client (1.10x server-only). Excluding 6 Dart `diagnostics` questions refused by the frozen prototype (`653` strictly answered by both) gives the same ratios (`0.94x` time, `1.05x` memory, `0.91x` instructions).
- Worst-case TypeScript latency fell from 13.7 s (`0.2.2`) to **2.52 s** (below the prototype's 5.07 s). `outline` queries take 10–12 ms vs 0–2 ms for the prototype due to per-call CLI process startup.

> Conditions: Apple M5 Pro, 24 GB RAM, macOS (`arm64`); `oma-code 0.2.3` with bundled `tsc 7.0.2` and `ty 1.5.0`, plus Dart SDK `3.14.3`. The `0.2.3` grading run (`JOBS=3`, 3m 30s) started with an empty Dart cache; interleaved timing used warm Dart caches on both sides (fastest wall time and median RSS/instructions across 3 rounds).

See [`crates/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/crates/README.md#benchmark-oma-code-023) and [Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md#oma-code) for implementation and setup details.
