# Vendor Matrix

oma-video is a **key-optional** router (oma-backend core rule 11). Each capability has a
provider `order` (a fallback chain). The orchestrator probes availability and
walks the chain: the first available provider wins; only chain exhaustion is a
stage failure. The stock provider is reached only when it leads the
visual chain (`--visual stock`) and its env key is set; otherwise the
chain falls through to a key-free default.

## Capabilities -> providers

| Capability | order (config) | real (key/resource) | key-free fallback |
|------------|----------------|---------------------|-------------------|
| script | `[agent-script]` | agent-authored script (agent-as-key) | — |
| voice | `[oma-voice]` | Voicebox or VoiceStudio (`voice.backend`): speech and the times of its words | estimated timing (no wav) |
| visual | by `--visual` and mode (see Visual chain) | oma-slide frame · Pexels stock | static oma-image stills, else a placeholder |
| caption | `[oma-captions]` | the text of `script.json` at the times of `timing.json` | — |
| capture | Cap / guided capture | Human-recorded video ingestion | guided protocol + `--capture <path>` |
| compositor | `[hyperframes, mpt]` | HyperFrames live render (default) · MoneyPrinterTurbo | none: missing toolchain, failed render, or invalid output fails with diagnostics |

## Visual chain

`--visual` and the mode pick the order walked for each scene:

| `--visual` | Mode | Order |
|------------|------|-------|
| `auto` (default) | `shorts`, `demo` | `providers.visual.order` (default `[oma-image, pexels]`) |
| `auto` (default) | `explainer` | `[oma-slide, oma-image, …providers.visual.order]` |
| `generate` | any | `[oma-image]` |
| `slide` | any | `[oma-slide, oma-image]` |
| `stock` | any | `[pexels, oma-image]` |

- The chain advances only past a provider that is unavailable or throws.
  oma-image is always available and writes a placeholder instead of throwing,
  so nothing listed after it is reached.
- With the default `providers.visual.order`, oma-image therefore takes every
  scene: Pexels needs `--visual stock` plus `PEXELS_API_KEY`.
- Each scene picks its own provider, so one video can mix slides and stills:
  with oma-slide in the order, a scene whose `visual.ref` names an existing
  deck directory (`script-schema.md`) gets its frame from oma-slide, every
  other scene comes from oma-image. Build the decks with `oma-slide` first.
- A placeholder is recorded in `warnings` as a fallback path for that scene.

## oma-voice (VoiceProvider + timing)

The voice is `--voice`, else `video.default_voice` (`none`: a silent video).
`voice.backend` in oma-config picks the app: `auto` (default) uses Voicebox
when healthy, otherwise VoiceStudio; `voicebox` and `voicestudio` never fall
through.

| Field | Voicebox | VoiceStudio |
|-------|----------|-------------|
| Address | `OMA_VOICEBOX_URL` (default `127.0.0.1:17493`) | `OMA_VOICESTUDIO_URL` / `VOICESTUDIO_URL` (default `127.0.0.1:3900`) |
| Voice | name or id of a saved profile | id of a saved profile |
| Speech | `POST /generate/stream` | `POST /v1/audio/speech` |
| Timing | `POST /v1/audio/transcriptions` -> `source: voicebox-stt` | the same route -> `source: voicestudio-stt` |
| Missing model | refused until the user downloads it in the app | the first use of an engine may download it |
| Auth | none | none on loopback; `OMNIVOICE_API_KEY` bearer only to a loopback or HTTPS backend |

Nothing plays on the speakers. When speech fails, `timing.json` has `source:
estimated` and an empty `audio`; when only its transcript fails, the wav stays
and the caption times are estimated. `warnings` names the reason.

## oma-image (VisualProvider: generate) — default key-free visual

| Field | Value |
|-------|-------|
| Transport | `oma image generate "<prompt>" --size <16-multiple> --output json --output-dir <runDir>/visuals`; the vendor is `image.default_vendor` |
| Aspect -> size | snapped to nearest 16-multiple: 9:16 -> 1088×1920, 16:9 -> 1920×1088, 1:1 -> 1088×1088 |
| Crop | HyperFrames crops the still to the exact frame; the still stays static |
| Cost | per picture what `oma image generate` counts (`image.cost_guardrail`); a vendor with no price there uses your plan |
| Reuse | a picture whose prompt, size, vendor and model are those of an earlier run in the same output folder is copied; `--force` makes it again |

## oma-slide (VisualProvider: slide, explainer) — key-free

| Field | Value |
|-------|-------|
| Input | `scenes[].visual.ref` = path of an existing deck directory, authored beforehand with `oma-slide`; the provider never generates a deck |
| Transport | `oma slide export png --workspace <visual.ref> --output-dir <runDir>/visuals/slides/<scene>`; the first exported frame becomes the scene visual, so give each slide scene its own single-slide deck |
| Requires | a Chrome/Chromium executable for the headless export |
| Fallback | no `visual.ref`, a missing directory, no browser, or a failed export -> oma-image |
| Use | explainer structure and code frames |

## Pexels (VisualProvider: stock) — free with a key, opt-in

| Field | Value |
|-------|-------|
| Auth | `PEXELS_API_KEY` env var |
| Enabled | the key is present and Pexels leads the chain (`--visual stock`) |
| Choice | the first search result for `visual.prompt`, in the size that fills the frame. Nobody has seen it: look at a frame of each clip before you finish (`checklist.md`) |
| Fallback | absent key -> skip; chain falls to static oma-image stills. A query or download miss writes a placeholder |

## Cap (CaptureProvider, demo) — guided

| Field | Value |
|-------|-------|
| Real | A human records with Cap or any recorder; the CLI detects Cap only to tailor the instructions |
| Fallback | guided protocol: instruct the human to record, then pass `--capture <path>` |
| Path safety | `--capture` is absolutized, `$PWD`-guarded, existence + format validated |

## Compositor: HyperFrames (default)

| Field | Value |
|-------|-------|
| Real | Agent-authored `<runDir>/hyperframes/index.html`; `compose` stages local assets and the authoring contract. `render` runs the cached CLI: lint → strict MP4 render → ffprobe. |
| Requires | Node + Chrome Headless Shell + FFmpeg (bootstrapped once via `oma video doctor --install`) |
| Failure | Missing toolchain, render error, missing video stream, or non-positive duration fails with diagnostics. `OMA_VIDEO_MOCK=1` may write a deterministic placeholder only for tests. |
| Determinism | Saved render spec, local assets, authored HTML, seed, recorded CLI version, and embedded font. Byte identity across different browser/OS versions is not guaranteed. |

## Compositor: MoneyPrinterTurbo (`--compositor mpt`)

| Field | Value |
|-------|-------|
| Real | `generate` renders the MP4 itself; there is no composition to author |
| Requires | `oma video doctor --install-mpt` (the version that oma uses, with its venv) + FFmpeg |
| Picture | the picture or clip of each scene while its narration is heard, a plain card for a scene without one; captions, but no `onScreenText`. A scene without narration is left out |
| Sound | the recorded narration and the music of the run. Without a recorded narration, a free Microsoft Edge voice speaks in the script's `locale`, and the text goes to Microsoft |
| Pexels | only when no scene has a picture and `PEXELS_API_KEY` is set: clips found by `visual.prompt` |

## Error Classification

| Error kind | Retry policy | Exit code when solo |
|------------|-------------|---------------------|
| `provider-unavailable` | try next provider in `order`; chain-exhaustion fails | 5 |
| `auth-required` | fail; hint tells the user how to authenticate | 5 |
| `compositor-bootstrap` | fail; point to `oma video doctor` or `oma video doctor --install-mpt` | 1 |
| `cost-guardrail` | confirm; decline -> stop | 1 |
| `capture-required` | guided protocol; not a hard error | (guided) |
| `schema-validation` | fail; identify the offending field | 4 |
| `safety-refused` | short-circuit (no fallback) | 2 |
| `not-found` | fail; missing profile / asset | 3 |
