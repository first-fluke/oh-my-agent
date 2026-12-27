---
title: Benchmarks
description: Right answers, time and memory of oma-code, Serena and Gortex on 883 questions about code, and the 5-harness Claude Code MVP build trial.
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

## Code intelligence (`oma-code`)

This is a separate test. On 27 December 2026 three tools answered the same 883 questions about nine public repositories in TypeScript or JavaScript, Python and Dart: `oma-code 0.3.1`, Serena 2.1.0 and Gortex 0.64.14. No tool had been asked one of them before. Each was asked once, and its first answer counts. Serena was asked the Python questions in two set-ups, once each, and the better one counts.

### Right answers

| | Asked | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|---:|
| TypeScript, JavaScript | 291 | 288 | 277 | 214 |
| Python | 297 | 296 | 297 | 240 |
| Dart | 295 | 290 | 295 | 223 of 265 |
| **All** | **883** | **874** | **869** | **677 of 853** |
| Right, without the 30 questions that Gortex does not offer | | 98.9% | 98.4% | 79.4% |
| Right, when each kind counts as often as agents ask it | | 99.2% | **99.97%** | 91.6% |
| Wrong, or incomplete without saying so | | 9 | **7** | 98 |

`oma-code` is ahead in TypeScript and JavaScript, in uses and definitions, where it has everything right. Serena has everything right in Python and in Dart, and it is ahead when each kind counts as often as agents ask it. Over all kinds the two are so close that the difference can be chance. Of 100 of their calls 89 search for text, and there both have everything right. 4 ask for files by name and 4 for errors, and there only Serena has everything right. The nine wrong answers of `oma-code` are eight lists of files with some files too many, and one error that the compiler of the project does not report. `0.3.2` repairs the lists. `0.3.3` repairs that error, which came from a config in another folder.

### Time and memory

The median for one question when everything is warm, and in brackets what 95 of 100 stay below.

| | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|
| Text search | 15 ms (60 ms) | 144 ms (394 ms) | 23 ms (287 ms) |
| Files by name | 13 ms (27 ms) | 115 ms (202 ms) | 4 ms (12 ms) |
| Uses of a symbol | 38 ms (406 ms) | 234 ms (1.6 s) | 6 ms (320 ms) |
| Definition | 21 ms (297 ms) | 140 ms (274 ms) | 16 ms (123 ms) |
| Errors of a file | 178 ms (2.2 s) | 1.7 s (5.1 s) | 377 ms (15 s) |

`oma-code` starts a new process for every question, has no index, and keeps no memory in between. The other two are servers with an index. On three other repositories Serena gave its first answer after 5 to 22 s and Gortex after 16 to 47 s when nothing was prepared, `oma-code 0.3.0` after 0.1 s. In the end the servers held 0.2 to 2.8 GB of memory.

### In the hands of an agent

These questions show whether an answer is right, not whether an agent works better with it. A small trial on 27 December 2026 looked at that: Claude Code with Sonnet 5.6 did three tasks in three public projects, twice each with text search alone, with `oma-code 0.3.1`, with Serena 2.1.0 and with Gortex 0.64.14. All 24 runs solved their task, so the trial says nothing about which tool helps to solve more. No tool lowered the price of the model either. This price comes from how much text the model reads and writes during a task, not from how fast a tool answers. Beside text search alone it was 1.12 times as high with `oma-code`, 1.10 times with Serena and 1.63 times with Gortex. For `oma-code` and Serena this can be chance. Gortex hardly ever reported an error after a change on the Windows computer of the trial, so its number can differ elsewhere.

### What is not fair or not certain

- We wrote the questions and graded the answers ourselves. The questions are not published, because later versions will be asked them again, so nobody else can repeat this test yet.
- Serena and Gortex ran in the best of several documented set-ups, with their index ready and with longer time limits than a user has. For Python, Serena was asked in two: with Pyright it had 297 right, with `ty` 287. The kinds of questions come from agents that had Serena as their tool.
- The right answers for uses, definitions and errors come from the same engines that the tools use. Pyright, `tsserver` and the analysis server of Dart, which Serena runs, gave the first list. TypeScript 7 and `ty`, which `oma-code` has inside, checked it for TypeScript and Python. Where they differed, we read the code.
- `oma-code` had been repaired after an earlier test of the same kind. Only the three languages that it knows were asked. The other two know many more, and they also edit, rename and trace calls.
- The three were not asked in turns, and the computer was busy with other work. Small differences in time mean nothing.

All kinds of questions, the earlier test, and the conditions: [`crates/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/crates/README.md#benchmark). What `oma-code` answers and how to set it up: [Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md#oma-code).
