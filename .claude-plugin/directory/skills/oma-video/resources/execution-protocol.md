# Video Agent - Execution Protocol

## Step -1: Clarify / Infer Mode (agent-side, before `oma video generate`)

Apply **Decide and confirm** in `SKILL.md` before shelling out. Infer the
mode from keywords (shorts/reels/쇼츠/릴스 -> shorts; README/code/data/explain/설명
-> explainer; demo/walkthrough/capture/데모 -> demo) and show the user the inferred
plan when the brief is a one-liner.

## Step 0: Parse Request

1. Extract the brief and flags from the invocation.
2. Resolve defaults from shipped code defaults -> the `video:` section of `.agents/oma-config.yaml` -> env vars -> CLI flags (lowest to highest precedence).
3. Validate:
   - `mode` ∈ {`shorts`, `explainer`, `demo`}.
   - `aspect` ∈ {`9:16`, `16:9`, `1:1`, `auto`} (`auto` snaps to the mode default: shorts -> 9:16, explainer/demo -> 16:9).
   - `captions` ∈ {`tiktok`, `lower-third`, `none`}; `visual` ∈ {`auto`, `generate`, `stock`, `slide`}.
   - `music` ∈ {`upbeat`, `calm`, `cinematic`, `lofi`, `piano`, `none`}; `compositor` ∈ {`hyperframes`, `mpt`}.
   - `duration` ≤ `limits.max_duration_sec` (180); resulting `scenes` ≤ `limits.max_scenes` (40).
   - `out` is inside `$PWD` unless `--allow-external-output`.
   - For `demo`: `--capture` (if given) exists, is absolute + `$PWD`-guarded, and is a valid video format.
4. If invalid: exit code 4 with a message identifying the offending field.

## Step 0.5: Mode Routing

- **shorts** (9:16): synthetic from the topic. Default visual = static oma-image stills.
- **explainer** (16:9 / 9:16): from README / code / data. With `--visual auto`, a scene whose `visual.ref` names an existing deck directory shows that slide, every other scene an oma-image still or diagram (visual chain in `vendor-matrix.md`).
- **demo** (16:9): from a screen capture. If no `--capture` and Cap is unavailable -> emit the **guided capture protocol** (Step 4b) and stop. With `--polish` the capture becomes the background of the HyperFrames `Demo` composition; without it the raw, unmasked capture is copied to the output MP4 and no composition runs.

## Step 1: Provider Availability + Selection

1. Call `available()` on every registered provider in parallel (`oma video provider list`).
2. For each capability, walk its order. The visual order comes from `--visual` and the mode (`vendor-matrix.md`); the other capabilities use `providers.<capability>.order`:
   - The first available provider wins. A provider that returns a placeholder has still won; the chain advances only on an unavailable provider or a thrown error.
   - `pexels` is unavailable unless its env key is present.
   - On chain exhaustion for a required capability -> exit 5 naming the capability.
3. Log `using: <provider>` per capability to stderr before generation.

## Step 2: Cost Guardrail

1. Estimate cost = sum of each selected provider's `estimateCost()`. Only oma-image pictures have a price: the one `oma image generate` counts (`image.cost_guardrail`). A vendor with no price there uses the plan, and a picture kept from an earlier run costs nothing.
2. If `--dry-run`: emit `script.json` / `render-spec.json` / `manifest.json`, skip rendering, exit 0.
3. Before a non-dry run whose estimate reaches the guardrail or whose paid-provider choice requires authorization, reuse existing authorization for that provider, amount, and scope. Resolve only missing authorization. In an active OMA video workflow, emit `video.cost-confirmation` with the current script/provider-plan `instanceId`, actual paid/limited/fallback/declined action, rationale, and planning-manifest evidence; verify with `--instance` before the provider action (workflow Step 4 owns the command template).
4. The CLI throws a cost-guardrail error and exits 1 when the cumulative provider estimate reaches the threshold without `--yes`; it does not collect a workflow decision through an interactive prompt. Planning may hit the same guard: retain the error/manifest estimate or rerun with `--dry-run --yes` to finish planning without paid generation or rendering. Keep `--dry-run` on that planning rerun. On a non-dry run, pass `--yes` / `OMA_VIDEO_YES=1` only when the paid action is already authorized. A declined path may be replaced by an authorized key-free plan and re-planned. A new provider or increased estimate must fit current authorization before paid work resumes.

## Step 4: Pipeline (asset bus)

```
brief ─► [ScriptProvider] ─► script.json {scenes[], narration[], onScreenText[]}
script.json ─► parallel:
   ├► [VoiceProvider]   ─► audio/narration-01.wav (single joined track) + timing.json
   ├► [VisualProvider]  ─► visuals/scene-NN.*
   └► [CaptionProvider] ─► captions.srt / captions.vtt
all assets ─► render-spec.json ─► [Compositor: HyperFrames] ─► <mode>-<slug>.mp4
```

1. **Script**: AgentScriptProvider writes `script.json` (start of the determinism boundary).
2. **Voice**: with `--voice` or `video.default_voice`, oma-voice speaks the narration on the `voice.backend` speech backend (Voicebox, or VoiceStudio; `auto` tries Voicebox first) -> a **single** `audio/narration-01.wav` (all scene lines joined into one track; per-line offsets live in `timing.json`). Fallback: estimated timing (no wav).
3. **Visuals**: walk the visual chain per scene (`vendor-matrix.md`): oma-image stills (key-free default), an oma-slide frame for a scene whose `visual.ref` names a deck directory, Pexels with `--visual stock`. Aspect -> 16-multiple size; HyperFrames crops to the exact frame.
4. **Captions**: oma-captions builds `captions.srt` + `captions.vtt` from the text of `script.json` and the times of `timing.json`. The CLI translates nothing (Localization in `prompt-tips.md`).
5. **render-spec**: compose `render-spec.json` (the deterministic compute boundary) from the assets + seed.
6. **Render**: the compositor consumes `render-spec.json`.

### Step 4b: Guided Capture Protocol (demo, no capture)

State plainly to the user: **"Demo capture is performed by a human."** Then:
1. Instruct: record the walkthrough with Cap (or any recorder) at 16:9.
2. Ask the user to re-run with `--capture <absolute-path>.mp4`.
3. Stop without rendering (capture-required is a guided stop, not a hard error).

## Step 5: Compositor Render

<!-- oma-docs:ignore-start -->
- **HyperFrames (default, live)**: `generate` emits the asset bus and a pending HTML project at `<runDir>/hyperframes/`. Read its `AUTHORING.md`, the listed upstream API skills, and `resources/hyperframes-authoring/<mode>.md`. Author `index.html` with local assets and seekable animation. Run `oma video render <runDir> --output json`: lint → strict render → ffprobe stream/dimensions/duration checks → manifest update. Fix reported failures and re-render.
<!-- oma-docs:ignore-end -->
- **Failure**: a missing toolchain, render failure, missing video stream, or non-positive duration is a failure with diagnostics. Keep the run directory and recovery artifacts; do not write a placeholder MP4. `OMA_VIDEO_MOCK=1` permits deterministic placeholders for tests only.
- **MoneyPrinterTurbo (`--compositor mpt`)**: `generate` renders the MP4 itself from the pictures, the narration and the music of the run (`vendor-matrix.md`). It requires `oma video doctor --install-mpt` and ffmpeg; setup or render failures fail with diagnostics.

## Step 6: Write Artifacts

1. Copy every external asset into the run dir and hash it (`sha256`); no URL refs.
2. Validate each asset-bus schema (`script` / `timing` / `render-spec` / `manifest`) — `schemaVersion` must be `"1.0"`.
3. Build `manifest.json`: `runId`, `mode`, `providers{...}`, `assets[{path,sha256,bytes,seed}]`, `outputs{video,durationSec,sha256}`, `cost{usd,breakdown}`, `warnings[]`, `exitCode`.
4. If `--no-brief-in-manifest`: replace `prompt` with `promptSha256`.

## Step 7: Report

1. Print a one-line status per capability to stderr:
   - `[oma video] <capability> <provider> ok (Xs)`
   - `[oma video] <capability> <provider> fallback -> <fallback>`
2. Print the run-dir path and, only on success, the validated mp4 path.
3. For `--output json`: write `{exitCode, runDir, manifestPath, scriptPath, renderSpecPath, warnings, error}` to stdout as one JSON object (no `outputs` key — read output/asset paths from the manifest at `manifestPath`).

## Step 8: Exit Code Aggregation (aligned with `oma search fetch`)

- Success (playable mp4 with a video stream and positive duration + valid manifest) -> exit 0. Asset-provider fallbacks are recorded in `warnings`.
- Otherwise pick the most specific code:
  - `safety-refused` -> 2
  - `not-found` (profile/asset) -> 3
  - `schema-validation` / invalid input -> 4
  - `provider-unavailable` / `auth-required` -> 5
  - otherwise -> 1 (a timed-out render or subprocess lands here with its diagnostic)

## On Error

| Situation | Action |
|-----------|--------|
| No provider for a required capability | Exit 5, print `Run: oma video doctor` |
| HyperFrames or MPT toolchain not bootstrapped | Exit 1 + `oma video doctor` remediation; retain render-spec and authored composition for recovery |
| No speech backend reachable, or it cannot speak the text | Fall back to estimated timing; still emit captions; `warnings` names the reason |
| `--visual stock` with the key absent | Skip provider; fall through to oma-image stills; annotate coverage in `warnings` |
| `demo` with no capture + no Cap | Guided protocol (Step 4b); stop without rendering |
| `--capture` outside `$PWD` or wrong format | Exit 4 with the path/format problem |
| Cost over guardrail, declined | Exit 1 |
