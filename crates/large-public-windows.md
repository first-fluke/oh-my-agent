# Large public repositories on Windows

Dated comparison (28 December 2026) of matched local release-profile builds of `oma-code` from the
[`0.3.3` source](https://github.com/first-fluke/oh-my-agent/commit/55765d4d36838b82c575312942d931067fc9fab1) (`55765d4d3`)
and commit [`965d67a84`](https://github.com/first-fluke/oh-my-agent/commit/965d67a84fa273d131651a0c27b33e76b3e40ce8).
These numbers measure matched local builds at those two commits; they do not measure an npm package, a published release
binary, or a moving `main` branch. See [oma-code README](README.md#benchmark) for the separate comparison with other
tools.

Each question started a new process. The first section covers warmed checkouts; fresh worktree observations appear
separately below.

## Warmed checkouts

All cells in the `0.3.3 → 965d67a84` columns compare the local release-profile build of `0.3.3` (`55765d4d3`) against
the local release-profile build of commit `965d67a84`.

| Repository / language | Question | Wall s (`0.3.3 → 965d67a84`) | Median wall ratio | CPU s (`0.3.3 → 965d67a84`) | Peak commit MB (`0.3.3 → 965d67a84`) | Complete matches |
|---|---|---:|---:|---:|---:|---:|
| PostHog / TypeScript | Definition | 0.142 → 0.060 | 0.456 | 0.508 → 0.078 | 77 → 69 | 3/3 |
| PostHog / TypeScript | Diagnostics | — | — | — | — | 0/3 |
| PostHog / TypeScript | References | 0.015 → 0.016 | 0.946 | 0.016 → 0.039 | 45 → 45 | 3/3 |
| Home Assistant Core / Python | Definition | 0.070 → 0.043 | 0.625 | 0.223 → 0.039 | 33 → 24 | 2/3 |
| Home Assistant Core / Python | Diagnostics | 0.109 → 0.080 | 0.727 | 0.250 → 0.094 | 48 → 38 | 3/3 |
| Home Assistant Core / Python | References | 0.228 → 0.105 | 0.461 | 1.059 → 0.461 | 36 → 36 | 2/3 |
| Flutter / Dart | Definition | 0.055 → 0.029 | 0.550 | 0.234 → 0.031 | 27 → 23 | 3/3 |
| Flutter / Dart | Diagnostics | — | — | — | — | 0/3 |
| Flutter / Dart | References | 0.137 → 0.103 | 0.813 | 0.609 → 0.492 | 32 → 34 | 3/3 |

- **Sampling and aggregation**: Each operation used three fixed questions, one priming pass, and two timed passes per
  build, with the build order reversed on each pass. Only stable, identical, complete JSON answers with successful exits
  qualify (19/27 pairs across the nine rows, including 0/3 for PostHog diagnostics and 0/3 for Flutter diagnostics). An
  identical complete answer across the two builds shows output parity between those builds and does not prove the answer
  is correct.
- **Median of paired ratios vs. ratio of rounded medians**: For each qualifying question, the two timed passes were
  averaged, and each column shows the median across qualifying questions. `Median wall ratio` is the median of the
  per-question `965d67a84 / 0.3.3` wall-time ratios calculated before rounding — not the ratio of the rounded medians
  shown in `Wall s` (for example, PostHog Definition has rounded medians `0.142 → 0.060` with median wall ratio `0.456`,
  and PostHog References has rounded medians `0.015 → 0.016` with median wall ratio `0.946`).
- **Counters**: Wall time includes process startup, reading the reply, and exit. CPU is process user plus kernel time.
  Memory is process `PeakPagefileUsage` in decimal MB. All counters exclude child processes. Short CPU times reflect
  Windows timer resolution.

## References by question

| Repository / language | Sample | Wall s (`0.3.3 → 965d67a84`) | Ratio | CPU s (`0.3.3 → 965d67a84`) | Peak MB (`0.3.3 → 965d67a84`) |
|---|---:|---:|---:|---:|---:|
| PostHog / TypeScript | 1 | 2.378 → 0.950 | 0.399 | 4.391 → 2.289 | 281 → 289 |
| PostHog / TypeScript | 2 | 0.015 → 0.014 | 0.946 | 0.016 → 0.039 | 45 → 45 |
| PostHog / TypeScript | 3 | 0.015 → 0.016 | 1.045 | 0.016 → 0.016 | 45 → 45 |
| Home Assistant Core / Python | 2 | 0.228 → 0.104 | 0.455 | 1.008 → 0.461 | 36 → 36 |
| Home Assistant Core / Python | 3 | 0.228 → 0.106 | 0.466 | 1.109 → 0.461 | 36 → 36 |
| Flutter / Dart | 1 | 0.123 → 0.100 | 0.813 | 0.609 → 0.445 | 32 → 34 |
| Flutter / Dart | 2 | 0.145 → 0.128 | 0.880 | 0.562 → 0.562 | 41 → 41 |
| Flutter / Dart | 3 | 0.137 → 0.103 | 0.750 | 0.656 → 0.492 | 32 → 33 |

Of the three PostHog reference searches, only sample 1 took half as long or less (`0.399`), while its peak commit memory
rose from 281 to 289 MB. The two local PostHog searches each took about 15 ms on both builds, with sample 3 slightly
slower on `965d67a84` (`0.015 → 0.016 s`, ratio `1.045`) and sample 2 showing `0.016 → 0.039 s` CPU time (within Windows
timer resolution effects). Both qualifying Home Assistant Core searches met the 0.50 ratio threshold (`0.455` and
`0.466`). None of the three Flutter searches did (`0.750`–`0.880`), and Flutter peak commit memory increased slightly on
samples 1 (`32 → 34 MB`) and 3 (`32 → 33 MB`).

## Excluded and nonqualifying cases

- **PostHog diagnostics (`0/3`)**: Sample 1 hit the 1,250 MB memory limit on both builds and took longer to reach
  refusal on `965d67a84` (`1.097 → 1.504 s`). Samples 2 and 3 were incomplete on both builds.
- **Home Assistant Core definition (`2/3`)**: Sample 3 was incomplete on both builds.
- **Home Assistant Core references (`2/3`)**: Sample 1 was the only question whose JSON changed between builds. Both
  builds reported zero confirmed uses and marked the answer incomplete. The number of unresolved positions fell from 528
  to 2, and the two remaining positions were in the original set. Its `2.593 → 0.965 s` timing stays excluded from the
  speed comparison, with no claim that the removed candidates were safe or that either incomplete answer is correct.
- **Flutter diagnostics (`0/3`)**: Required packages were absent from the shallow checkout, so both builds refused all
  three requests. A refusal does not measure analysis speed.

## Full repository versus nested app root at commit `965d67a84`

The same definitions and diagnostics were repeated at commit `965d67a84` using the nearest nested `tsconfig.json`,
`pyproject.toml`, or `pubspec.yaml` directory as the project root, normalizing only the root prefix of JSON path fields.

- **PostHog**: For complete identical answers, definition 2 took `2.214×` as long in the full repository as in
  `products/desktop/packages/ui`, and definition 3 took `0.989×` as long as in `nodejs`. Definition 1 changed with scope
  and did not qualify.
- **Flutter**: For complete identical answers, definitions 1, 2, and 3 took `1.625×`, `1.781×`, and `1.673×` as long in
  the full repository as in `packages/flutter_tools`.
- **Home Assistant Core**: No nested app root existed for these questions.
- **Diagnostics**: No diagnostics pair qualified.

## First reference question in a new worktree

| Repository / language | Sample | First wall s (`0.3.3 → 965d67a84`) | Repeat wall s (`0.3.3 → 965d67a84`) | First CPU s (`0.3.3 → 965d67a84`) | First peak MB (`0.3.3 → 965d67a84`) | Status (`0.3.3 → 965d67a84`) |
|---|---:|---:|---:|---:|---:|---|
| PostHog / TypeScript | 1 | 41.273 → 1.680 | 2.425 → 0.948 | 6.84 → 2.34 | 283 → 290 | complete → complete |
| Home Assistant Core / Python | 2 | 19.411 → 0.165 | 0.364 → 0.118 | 2.52 → 0.62 | 36 → 35 | complete → complete |
| Flutter / Dart | 1 | 6.609 → 0.274 | 0.121 → 0.092 | 1.23 → 0.33 | 31 → 34 | complete → complete |

Each first call ran immediately after `git worktree add --detach` in a separate new worktree for each build; the repeat
used the same path. Checkout time is excluded, and the OS file cache was not flushed. Commit `965d67a84` ran first for
PostHog and Flutter, and second for Home Assistant Core. First-call peak commit memory was slightly higher on
`965d67a84` for PostHog (`283 → 290 MB`) and Flutter (`31 → 34 MB`). Each row is a single pair with identical complete
answers across builds and repeats (which does not prove correctness). Three single fresh pairs do not estimate a typical
first-call speedup and do not establish a general 2× speedup.

## Reproduction

- **Environment**: Windows 11 Pro 10.0.26300, AMD Ryzen 5 7500F (6 cores, 12 threads), 16 GB RAM, Git 2.56.1.windows.2,
  `core.autocrlf=true`, Python 3.14.8, Dart SDK 3.14.3 selected via `OMA_CODE_DART`. Use shallow public clones with no
  package installation, and a separate local clone for fresh worktrees. Measurements ran serially at below-normal
  process priority. The fixed sample takes the first three recorded declaration draws per language (Python random seed
  `20261227`).
- **Local release-profile builds**: Rust 1.101.0 (`4fe83d837`), target `x86_64-pc-windows-gnullvm`. Run
  `cargo build --locked --release -p oma-code` in `crates/` at each revision (`55765d4d3` and `965d67a84`) with
  `CARGO_PROFILE_RELEASE_LTO=off`, `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16`, `CARGO_BUILD_JOBS=4`, default features, and
  no added Rust flags. These timings apply to matched local builds, not published npm or release binaries.
- **Invocation**: Run `oma-code ask --project .` with one JSON request on stdin from the repository root, using default
  limits. Use the first location below for `references` (`path`, `line`, `name`) and `diagnostics` (`paths` containing
  just that file). Use the second location and the same name for `definition` ("Same" repeats the first location). For
  example, send the following JSON for Flutter sample 1 `references`:

```json
{"operation":"references","path":"packages/flutter_tools/lib/src/commands/build_windows.dart","line":22,"name":"BuildWindowsCommand"}
```

### Repositories and samples

**[PostHog / TypeScript](https://github.com/PostHog/posthog/tree/91bf421c3992a75773e7b2a5194978f76b57fa22)** · `91bf421c3992a75773e7b2a5194978f76b57fa22` · 79,232 tracked files

1. `WorkflowsUtmDefaultsSettings` · `products/workflows/frontend/scenes/settings/WorkflowsUtmDefaultsSettings.tsx:15` · `frontend/src/scenes/settings/SettingsMap.tsx:111`
2. `DEFAULT_OPTION_KEY` · `products/desktop/packages/ui/src/features/canvas/components/CanvasFilterMultiSelectSubmenu.tsx:15` · Same
3. `capacityGauge` · `nodejs/src/ingestion/pipelines/sessionreplay/shared/ref-dedup-cache.ts:71` · Same

**[Home Assistant Core / Python](https://github.com/home-assistant/core/tree/a747a9b4a62ce4f93586808124762b86f4078b5e)** · `a747a9b4a62ce4f93586808124762b86f4078b5e` · 32,025 tracked files

1. `async_register` · `homeassistant/components/homeassistant/system_health.py:11` · `homeassistant/components/sonarr/services.py:241`
2. `LD2410BLECoordinator` · `homeassistant/components/ld2410_ble/coordinator.py:25` · `homeassistant/components/ld2410_ble/sensor.py:20`
3. `error_detail` · `homeassistant/components/iaqualink/utils.py:19` · `tests/components/switchbot/test_config_flow.py:1052`

**[Flutter / Dart](https://github.com/flutter/flutter/tree/df2f99c347cf048153998a8066f9884c18d8ab36)** · `df2f99c347cf048153998a8066f9884c18d8ab36` · 16,360 tracked files

1. `BuildWindowsCommand` · `packages/flutter_tools/lib/src/commands/build_windows.dart:22` · `packages/flutter_tools/test/general.shard/windows/build_windows_flavor_test.dart:188`
2. `PlistParser` · `packages/flutter_tools/lib/src/ios/plist_parser.dart:14` · `packages/flutter_tools/lib/src/migrations/uiscene_migration.dart:25`
3. `ReleaseAssetServer` · `packages/flutter_tools/lib/src/isolated/release_asset_server.dart:18` · `packages/flutter_tools/lib/src/isolated/web_asset_server.dart:313`
