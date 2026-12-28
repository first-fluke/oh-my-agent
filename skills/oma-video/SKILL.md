---
name: oma-video
description: Create videos through the OMA video CLI, or analyze and edit
  existing clips with media tools. Use for frame extraction, visual analysis,
  silence cuts, dubbing assembly, sound effects, scripts, and composition;
  audio-only work uses oma-voice.
---

# Video

Create a short, an explainer, or a recorded demo as a playable MP4, or analyze and edit an existing clip without losing its timeline.

## Route

| Request | Mode | Default aspect | Needs |
|---|---|---|---|
| Short, reel, social clip | `shorts` | `9:16` | Topic or brief |
| README, code, data explanation | `explainer` | `16:9` | Topic or source path |
| Demo or walkthrough | `demo` | `16:9` | A human recording, via `--capture` |
| Frames, object counts, pause cuts, dubbing, or any other work on a supplied or already rendered video | None | That of the clip | `resources/existing-media.md`, which loads upstream `kajisho5/ffmpeg-skill` |
| Sound effects, a designed soundtrack, or listening checks, on either kind of video | None | | `resources/sound-design.md`, which loads upstream `Leonxlnx/earshot` |

The last two routes do not pass through `oma video generate`, and the creation limits below do not apply to them. Record the upstream skill and the operation with subject `video.route-selection` per `references/_shared/runtime/route-selection.md`; a creation records `video.mode-selection` through the video workflow.

- `ffmpeg-skill` owns its scripts, flags, templates, dry run, and `project.json`, which is not the project format of a creation. OMA keeps the evidence on the source timeline and the decisions about picture, speech, and cuts. It needs its complete bundle, Python, FFmpeg/FFprobe, and what the operation asks for.
- `earshot` supplies the sounds and the listening evidence. OMA keeps cue times, placement, and delivery. Never install its runtime without consent.
- Your own vision tool looks at the pictures. Report a capability that is missing; never invent a result.

## Decide and confirm

Infer the mode when it is clear: short or reel → `shorts`; README, code, data, or explain → `explainer`; demo, walkthrough, or capture → `demo`.
For a one-line request, state the inferred mode, aspect, duration, visual strategy, captions, locale, and voice or music before you run anything; do not turn clear defaults into a questionnaire. Ask only when it changes the result: an ambiguous mode or source, the recording for a demo, or the cost. An explicit mode, aspect, duration, caption style, or voice is taken as it is.

A human records the screen of a demo and handles the login. `--source web --url` is context only: it automates no login and starts no recorder. Without `--capture`, return the capture instructions and stop.

## Create a video

`resources/execution-protocol.md` has the pipeline, the flags, the exit codes, and the report.

1. Plan. Pass `--script` whenever you wrote the script. Narration is off by default: `--voice` takes a Voicebox or VoiceStudio voice.
   ```bash
   oma video generate "explain this project" --mode explainer --seed 42 --dry-run   # planning files only
   ```
2. Generate the assets:
   ```bash
   oma video generate "Jeju coffee" --mode shorts --aspect 9:16 \
     --captions tiktok --voice "<profile>" --script ./script.json --output json

   # A demo from a human recording. --polish is where personal information is masked;
   # without it the output MP4 is the raw capture.
   oma video generate "feature walkthrough" --mode demo --polish \
     --capture <absolute-path>.mp4
   ```
   It returns `{exitCode, runDir, manifestPath, scriptPath, renderSpecPath, warnings, error}`. There is no `outputs` field: read the paths of the video and the assets from the manifest.
3. Prepare the HyperFrames project, write `<runDir>/hyperframes/index.html` by its generated `AUTHORING.md`, then render. The command lints, renders, and checks the output with ffprobe.
   ```bash
   oma video compose <runDir> --output json
   oma video render <runDir> --output json
   ```
4. Go through `resources/checklist.md` before you hand the video over.

A run lives in `.agents/results/videos/<timestamp>-<shortid>-<mode>/`:

- `script.json`, `timing.json`, and `render-spec.json` are the deterministic asset bus.
- `manifest.json` records captions and assets with hashes, providers, cost, warnings, and exit code.
- `<mode>-<slug>.mp4` is the video. The run succeeded only when all schemas and hashes validate and this file has a video stream and a positive duration. Fallbacks for voice, visuals, timing, captions, or music are a partial success and need the same check.

## Guardrails

1. Output and capture paths stay inside `$PWD` unless external output was allowed explicitly. Validate the format of a capture, copy external assets into the run folder, and mask query and hash tokens of URLs in logs and manifests.
2. No provider key is required: use the configured chain. A paid provider needs its environment key and the cost guardrail. Local fallbacks may replace voice, visuals, captions, or music, and the warnings say so. A compositor failure never turns into a fallback video.
3. Before a paid action or its rerun, compare the estimate with `cost.guardrail_usd` or `--max-usd`, and reuse an authorization that covers it. In a video workflow, record the actual choice (paid, limited, fallback, or declined) before you act on it (execution protocol, Step 2). `--yes` and `OMA_VIDEO_YES=1` are only for a paid action that is already authorized; the record grants nothing.
4. A creation stays within `limits.max_duration_sec` (180) and `limits.max_scenes` (40).
5. Keep run folders; never prune the user's videos. Look through a demo capture for personal information and mask it before rendering (`resources/hyperframes-authoring/demo.md`). Masking happens only in the `--polish` composition: without `--polish`, the raw capture is copied to the MP4, which may be delivered only after that check found nothing to mask.
6. `--dry-run` writes planning files and calls no provider; it does not prove that an MP4 exists.
7. `OMA_VIDEO_MOCK=1` is a test harness. Its files are text with an `.mp4` name and are never a deliverable.

## When it fails

A missing toolchain, a composition that nobody wrote, a render error, or an invalid video fails with diagnostics, writes no placeholder MP4, and keeps the script and the render spec for the next attempt.

- Diagnose without changing the run: `oma video doctor`, `oma video provider list`.
- HyperFrames: fix the reported composition or toolchain problem and render again. Report the failure when it cannot render.
- `--compositor mpt` needs ffmpeg and MoneyPrinterTurbo in the version that oma uses: `oma video doctor --install-mpt`, when setup is authorized.

## When it is needed

- `resources/vendor-matrix.md`: before you change providers, keys, cost, or the fallback order.
- `resources/script-schema.md`: writing or checking the input of `--script`.
- `resources/prompt-tips.md`: turning a brief into scene prompts.
- `resources/motion-principles.md`: writing `script.json` or the composition (cast, motion, text, narration sync, diagrams).
- `resources/hyperframes-authoring/README.md` and the guide of the mode: before you write `index.html`.

## Hand over

- A still image: `oma-image`. A deck: `oma-slide`. An interactive HTML explainer: `oma-explanation`.
- Audio only, transcription, synthesis, and fitting speech to a duration: `oma-voice`. Spoken translation: `oma-translation`. Placing the result in the video belongs here.
- Live streaming is out of scope.