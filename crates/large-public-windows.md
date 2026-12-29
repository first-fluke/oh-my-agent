# Large public repositories on Windows

Dated comparison (29 December 2026) of matched local release-profile builds of `oma-code` from the
[`0.3.3` source](https://github.com/first-fluke/oh-my-agent/commit/55765d4d36838b82c575312942d931067fc9fab1) (`55765d4d3`)
and the [`0.3.5` source](https://github.com/first-fluke/oh-my-agent/commit/0dc9dcba0ecf8ca7bff8011fa1b2f1b22ad848f4)
(`0dc9dcba0`). The `0.3.5` build was made from the same code just before its version number was raised, so its crates
differ from that commit only in the version number. These numbers measure matched local builds at those two commits;
they do not measure an npm package, a published release binary, or a moving `main` branch. See
[oma-code README](README.md#benchmark) for the separate comparison with other tools.

Each question started a new process. The first section covers warmed checkouts; fresh worktree observations appear
separately below.

## Warmed checkouts

All cells in the `0.3.3 → 0.3.5` columns compare the local release-profile build of `0.3.3` (`55765d4d3`) against the
local release-profile build of `0.3.5`.

| Repository / language | Question | Wall s (`0.3.3 → 0.3.5`) | Median wall ratio | CPU s (`0.3.3 → 0.3.5`) | Peak commit MB (`0.3.3 → 0.3.5`) | Complete matches |
|---|---|---:|---:|---:|---:|---:|
| PostHog / TypeScript | Definition | 0.134 → 0.036 | 0.302 | 0.490 → 0.055 | 82 → 66 | 3/3 |
| PostHog / TypeScript | Diagnostics | — | — | — | — | 0/3 |
| PostHog / TypeScript | References | 0.014 → 0.014 | 0.999 | 0.015 → 0.013 | 45 → 45 | 3/3 |
| Home Assistant Core / Python | Definition | 0.064 → 0.020 | 0.313 | 0.217 → 0.021 | 32 → 24 | 2/3 |
| Home Assistant Core / Python | Diagnostics | 0.106 → 0.055 | 0.525 | 0.260 → 0.062 | 48 → 37 | 3/3 |
| Home Assistant Core / Python | References | 0.224 → 0.070 | 0.311 | 1.088 → 0.505 | 35 → 34 | 2/3 |
| Flutter / Dart | Definition | 0.051 → 0.022 | 0.432 | 0.202 → 0.025 | 27 → 22 | 3/3 |
| Flutter / Dart | Diagnostics | — | — | — | — | 0/3 |
| Flutter / Dart | References | 0.118 → 0.076 | 0.647 | 0.543 → 0.533 | 32 → 34 | 3/3 |

- **Sampling and aggregation**: Each operation used three fixed questions, one priming pass, and 24 timed passes per
  build, with the build order reversed on each pass (only PostHog diagnostics and Flutter diagnostics, which do not
  qualify, used two timed passes). Only stable, identical, complete JSON answers with successful exits qualify (19/27
  pairs across the nine rows, including 0/3 for PostHog diagnostics and 0/3 for Flutter diagnostics). An identical
  complete answer across the two builds shows output parity between those builds and does not prove the answer is
  correct.
- **Median of paired ratios vs. ratio of rounded medians**: For each qualifying question, the timed passes were
  averaged, and each column shows the median across qualifying questions. `Median wall ratio` is the median of the
  per-question `0.3.5 / 0.3.3` wall-time ratios calculated before rounding — not the ratio of the rounded medians shown
  in `Wall s` (for example, PostHog Definition has rounded medians `0.134 → 0.036` with median wall ratio `0.302`, and
  PostHog References has rounded medians `0.014 → 0.014` with median wall ratio `0.999`).
- **Counters**: Wall time includes process startup, reading the reply, and exit. CPU is process user plus kernel time.
  Memory is process `PeakPagefileUsage` in decimal MB. All counters exclude child processes. Short CPU times reflect
  Windows timer resolution.

## References by question

| Repository / language | Sample | Wall s (`0.3.3 → 0.3.5`) | Ratio | CPU s (`0.3.3 → 0.3.5`) | Peak MB (`0.3.3 → 0.3.5`) |
|---|---:|---:|---:|---:|---:|
| PostHog / TypeScript | 1 | 2.385 → 0.728 | 0.305 | 4.354 → 2.382 | 281 → 296 |
| PostHog / TypeScript | 2 | 0.014 → 0.014 | 0.999 | 0.014 → 0.013 | 45 → 45 |
| PostHog / TypeScript | 3 | 0.014 → 0.014 | 1.005 | 0.015 → 0.012 | 45 → 45 |
| Home Assistant Core / Python | 2 | 0.226 → 0.070 | 0.309 | 1.100 → 0.495 | 35 → 34 |
| Home Assistant Core / Python | 3 | 0.222 → 0.070 | 0.313 | 1.077 → 0.515 | 35 → 34 |
| Flutter / Dart | 1 | 0.116 → 0.075 | 0.646 | 0.542 → 0.508 | 32 → 34 |
| Flutter / Dart | 2 | 0.137 → 0.095 | 0.691 | 0.559 → 0.533 | 41 → 38 |
| Flutter / Dart | 3 | 0.118 → 0.076 | 0.647 | 0.543 → 0.539 | 32 → 34 |

Of the three PostHog reference searches, sample 1 took `0.305` of the time, while its peak commit memory rose from 281
to 296 MB. The two local PostHog searches (samples 2 and 3) each took 14 ms on both builds (`0.014 → 0.014 s`, ratios
`0.999` and `1.005`). Both qualifying Home Assistant Core searches were below `0.32` (`0.309` and `0.313`). None of the
three Flutter searches reached `0.50` (`0.646`–`0.691`); Flutter peak commit memory rose on samples 1 and 3
(`32 → 34 MB`) and fell on sample 2 (`41 → 38 MB`).

## Excluded and nonqualifying cases

- **PostHog diagnostics (`0/3`)**: Sample 1 hit the 1,250 MB memory limit on both builds and took longer to reach
  refusal on `0.3.5` (`0.963 → 1.576 s`, 2 passes). Samples 2 (`0.241 → 0.166 s`, 2 passes) and 3 (`0.208 → 0.119 s`, 2
  passes) returned the same incomplete JSON on both builds.
- **Home Assistant Core definition (`2/3`)**: Sample 3 returned the same incomplete JSON on both builds
  (`0.182 → 0.142 s`).
- **Home Assistant Core references (`2/3`)**: Sample 1 was the only question whose JSON changed between builds. Both
  builds reported zero confirmed uses and marked the answer incomplete. The number of unresolved positions fell from 528
  to 2, and the two remaining positions were in the original set. Its `2.449 → 0.404 s` and `483 → 142 MB` figures stay
  excluded from the speed comparison, with no claim that the removed candidates were safe or that either incomplete
  answer is correct.
- **Flutter diagnostics (`0/3`)**: Required packages were absent from the shallow checkout, so both builds returned the
  same refusal for all three requests (`0.094 → 0.078 s`, `0.095 → 0.079 s`, `0.095 → 0.079 s`, 2 passes). A refusal
  does not measure analysis speed.

## Full repository versus nested app root with `0.3.5`

The same definitions and diagnostics were repeated with `0.3.5` using the nearest nested `tsconfig.json`,
`pyproject.toml`, or `pubspec.yaml` directory as the project root, normalizing only the root prefix of JSON path fields.

- **PostHog**: For complete identical answers, definition 2 took `1.507×` as long in the full repository as in
  `products/desktop/packages/ui`, and definition 3 took `1.026×` as long as in `nodejs`. Definition 1 changed with scope
  and did not qualify.
- **Flutter**: For complete identical answers, definitions 1, 2, and 3 took `1.524×`, `1.562×`, and `1.489×` as long in
  the full repository as in `packages/flutter_tools`.
- **Home Assistant Core**: No nested app root existed for these questions.
- **Diagnostics**: No diagnostics pair qualified. With `products/workflows` as the root, PostHog diagnostics 1 was not
  refused, but its answer was incomplete (`1.457 s`).

## First reference question in a new worktree

| Repository / language | Sample | First wall s (`0.3.3 → 0.3.5`) | Repeat wall s (`0.3.3 → 0.3.5`) | First CPU s (`0.3.3 → 0.3.5`) | First peak MB (`0.3.3 → 0.3.5`) | Status (`0.3.3 → 0.3.5`) |
|---|---:|---:|---:|---:|---:|---|
| PostHog / TypeScript | 1 | 35.825 → 1.451 | 2.367 → 0.720 | 6.66 → 2.42 | 285 → 297 | complete → complete |
| Home Assistant Core / Python | 2 | 17.786 → 0.122 | 0.218 → 0.067 | 1.97 → 0.48 | 36 → 34 | complete → complete |
| Flutter / Dart | 1 | 5.956 → 0.241 | 0.118 → 0.076 | 1.05 → 0.50 | 32 → 34 | complete → complete |

Each first call ran immediately after `git worktree add --detach` in a separate new worktree for each build; the repeat
used the same path. Checkout time is excluded, and the OS file cache was not flushed. `0.3.5` ran first for PostHog
and Flutter, and second for Home Assistant Core. First-call peak commit memory was `285 → 297 MB` for PostHog,
`36 → 34 MB` for Home Assistant Core, and `32 → 34 MB` for Flutter. Each row is a single pair with identical complete
answers across builds and repeats (which does not prove correctness). Three single fresh pairs do not estimate a typical
first-call speedup and do not establish a general 2× speedup.

## Reproduction

- **Environment**: Windows 11 Pro 10.0.26300, AMD Ryzen 5 7500F (6 cores, 12 threads), 16 GB RAM, Git 2.56.1.windows.2,
  `core.autocrlf=true`, Python 3.14.8, Dart SDK 3.14.3 selected via `OMA_CODE_DART`. Use shallow public clones with no
  package installation, and a separate local clone for fresh worktrees. Measurements ran serially at below-normal
  process priority. The fixed sample takes the first three recorded declaration draws per language (Python random seed
  `20261227`).
- **Local release-profile builds**: Rust 1.101.0 (`4fe83d837`), target `x86_64-pc-windows-gnullvm`. Run
  `cargo build --locked --release -p oma-code` in `crates/` at each revision (`55765d4d3` for `0.3.3` and `0dc9dcba0`
  for `0.3.5`) with `CARGO_PROFILE_RELEASE_LTO=off`, `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16`, `CARGO_BUILD_JOBS=4`,
  default features, and no added Rust flags. These timings apply to matched local builds, not published npm or release
  binaries.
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
