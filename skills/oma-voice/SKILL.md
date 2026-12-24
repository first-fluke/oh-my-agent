---
name: oma-voice
description: Generate or transcribe speech with Voicebox or VoiceStudio, or
  process existing audio locally. Use for narration, transcripts, timed speech,
  and loudness conversion; video editing uses oma-video.
---

# Voice Skill - Speech and Local Audio Processing

## Scheduling

### Goal
Generate and transcribe speech through a local speech backend (the Voicebox app, or VoiceStudio per `voice.backend`), and process existing audio with local media tools. The backend owns synthesis engines and profiles; FFmpeg owns file conversion, duration adjustment, and loudness processing.

### Intent signature
- User asks to generate speech, narrate text, produce a voiceover, create an mp3 or wav from text.
- User wants an audio file transcribed into text, meeting notes, or a transcript.
- User asks for a voice notification when a long task completes or a workflow step is blocked.
- Another skill needs local audio generation infrastructure.
- User needs existing speech fitted to a time window, resampled, converted, or loudness-normalized.

### When to use
- Generating short notification audio for agent task completion or blockers.
- Producing voiceover, narration, or audio assets (mp3 or wav) for apps and content.
- Transcribing local audio files (mp3, wav, m4a, webm, flac) to Markdown.
- Comparing voice profiles by re-running the same text against different profile ids.
- Processing an existing audio asset, including speech used in an `oma-video` dubbing job.

### When NOT to use
- Cloud TTS or high-fidelity multilingual cloud voices -> out of scope; future multi-vendor extension.
- Real-time microphone dictation loop in the terminal -> use Voicebox app's built-in hotkey dictation.
- Cloning a voice without its owner's permission -> refuse. With it, use `voicebox_clone_voice`; for a new voice from a description, `voicebox_design_voice` (both Voicebox 0.7.0 and later, else the app UI).
- Video editing and audio/video placement -> `oma-video`; music and sound design are out of scope.
- Stories Editor multi-voice timeline composition -> use the Voicebox app UI.

### Expected inputs
- TTS: text, optional profile id, optional engine, optional language, optional output path.
- STT: audio file path (absolute or relative to `$CWD`), optional language hint.
- Notification: short message (<= 240 chars), profile id resolved from config.
- Processing: existing audio path, requested operations, and any stated duration, sample rate, channel layout, loudness, or format constraints. Derive targets from the brief, not a universal mastering preset.

### Expected outputs
- TTS: audio file (`wav` — Voicebox's native TTS output format; `mp3` optional via a local ffmpeg transcode) at `.agents/results/voice/{timestamp}-{shortid}/output.{wav|mp3}` plus `manifest.json`.
- STT: `transcript.md` at `.agents/results/voice/transcripts/{timestamp}-{shortid}/` plus `manifest.json`.
- Notification: ephemeral playback through Voicebox; no disk write by default.
- Processing: a separate processed audio file plus `manifest.json` containing source/output paths, operations, and measured audio properties. Keep the source intact. A generation id is present only when Voicebox actually generated the audio.

### Dependencies
- Processing only: installed `ffmpeg` and `ffprobe`; no Voicebox app or voice profile is required.
- Generation/transcription: Voicebox desktop app installed and running locally, or a running VoiceStudio backend selected through `voice.backend` (`resources/voicestudio.md`).
- Generation/transcription only: Voicebox MCP registered in the host's MCP config (Streamable HTTP at `http://127.0.0.1:17493/mcp`).
- TTS only: at least one voice profile (made in the Voicebox app, or designed or cloned through MCP).
- TTS only: optionally pre-downloaded engine models for the selected profile.

## Structural Flow

### Transitions
- For generation/transcription, if Voicebox is unreachable, surface the install or launch hint and stop. Do not attempt auto-relaunch. Existing-file processing continues without it.
- Loopback addresses refer to the process's own host or container. Invoke a host Voicebox service from the host, then transfer the resulting file to the task container; a container's `127.0.0.1` does not probe the host app.
- For timed narration, keep the raw generation. Select a language-capable available profile, measure the raw duration, and use `resources/audio-processing.md` for fitting. A neural engine or correct loudness does not establish natural pronunciation or prosody.
- If a TTS request has no usable profile, offer to design or clone one (or point at the Voicebox app), then stop. A transcription request never needs a profile.
- Send long TTS text as it is; Voicebox splits it. Ask only above 50,000 characters.
- If an STT input exceeds 30 minutes, ask whether to proceed. Do not auto-split.
- If the selected engine model is not loaded, ask the user before triggering a download.

### Failure and recovery
| Failure | Recovery |
|---------|----------|
| No selected backend reachable | Give the Voicebox install/launch hint (and VoiceStudio for `auto`), then stop and report `blocked` |
| No voice profile for TTS | Offer to design or clone one, or give the "create a profile in Voicebox" hint, then stop and report `blocked` |
| Engine model missing | Ask before triggering download |
| Output path outside `$PWD` | Use an explicitly requested path; ask only if the destination is ambiguous or overwrites unrelated data |
| TTS over 50,000 chars | Ask the user to split |
| STT over 30 minutes | Confirm only if the requested duration or resource cost is unresolved |
| MCP tool name drift | Re-run `tools/list` and update the cache |
| Call interrupted | Write no partial output; report the request as not completed |
| Local media executable missing | Report the missing tool for the requested operation; do not start Voicebox or replace audio with a placeholder |
| Speech cannot fit naturally | Retain the raw audio; adjust generation pacing when synthesis is available and authorized, or report the unresolved timing constraint instead of clipping words |

### Exit
- Success: audio file or transcript exists with a complete manifest, and the path is reported.
- Partial success: output exists but a guardrail warning is surfaced (length, disk, model fallback).
- Failure: no output, the blocker (auth, profile, engine, network) is explicit.

## Logical Operations

### Canonical command path

1. Detect the requested mode: notification, asset TTS, transcription, or existing-audio processing. Dispatch existing-audio work to `resources/audio-processing.md` directly, before any Voicebox health, profile, or model lookup. The steps below are for generation/transcription only; timed TTS follows the processing reference after fetching the raw WAV.
2. Resolve `voice.backend` (`auto` tries Voicebox, then VoiceStudio). For VoiceStudio, follow `resources/voicestudio.md` from here; the steps below describe Voicebox. When `auto` resolves the backend, or an engine/profile is chosen by use case, record it with subject `voice.route-selection` per `references/_shared/runtime/route-selection.md` (backend, engine/profile, and the health or language fact that decided it).
3. If a required signal is missing, run the clarification protocol once. For transcription, validate the audio input and continue without a profile.
4. Run the Voicebox call sequence:
   ```text
   # 1. MCP handshake or REST health
   GET http://127.0.0.1:17493/health  ->  200 OK

   # 2. Discover tool names on first run
   MCP tools/list                      ->  cache real names

   # 3. TTS only: resolve profile
   MCP voicebox_list_profiles          ->  pick profile by name or config default

   # 4. Generate or transcribe (STT skips profile lookup and model-status check)
   # A file: quiet, answers with the wav itself (Voicebox 0.7.0+, up to 10,000 characters)
   POST http://127.0.0.1:17493/v1/audio/speech  { model: "tts-1", voice: <profile id>, input, response_format: "wav" }
   # A longer file (up to 50,000), a language other than the profile's, or an older Voicebox: quiet, but queued
   POST http://127.0.0.1:17493/generate  { profile_id, text, language?, engine? }  ->  { id }
   GET  http://127.0.0.1:17493/generate/{id}/status  ->  event stream; wait for "completed" or "failed"
   GET  http://127.0.0.1:17493/audio/{id}  ->  wav bytes
   # A notification: plays on the speakers
   MCP voicebox_speak      { text, profile, language?, engine?, personality? }
   MCP voicebox_transcribe { audio_path | audio_base64, language?, model? }

   # 5. Persist output + manifest
   .agents/results/voice/<timestamp>-<shortid>/output.wav + manifest.json
   .agents/results/voice/transcripts/<timestamp>-<shortid>/transcript.md + manifest.json
   ```
5. Confirm the response carries audio output or transcript content, check output presence and duration, and validate the manifest fields (Guardrail 8).
6. Report the output path or the transcript to the user.

### MCP tools

Call `tools/list` once per session and use the names and parameters it returns; the set grows with Voicebox releases. This skill needs `voicebox_speak`, `voicebox_transcribe`, and `voicebox_list_profiles`.

REST only: the two file routes above (`/v1/audio/speech`, `/generate`), `/generate/{id}/status`, `/audio/{id}`, and model status (`GET /models/status`).

**Notes on `voicebox_speak`:**
- Required: `text`. Optional: `profile`, `engine`, `language`, `personality` (bool). Returns a generation id.
- Audio plays on the user speakers and is saved to the Captures / History panel. Use it for notifications, not for making files.
- Without a default profile set in Voicebox Settings, `profile=` is required.

**Notes on `voicebox_transcribe`:**
- Accepts exactly one of `audio_base64` or `audio_path` (absolute local path; loopback only). Optional `language`, `model`. Returns the transcript text and the detected language.

### Resource scope and effects
- Files: writes audio files, transcripts, and manifests under `.agents/results/voice/`, or to an explicitly requested output path. Existing-audio processing preserves the input file.
- Processes: generation and transcription run in the local Voicebox app, which the user manages; generation consumes CPU or GPU and may trigger an engine model download when the user approves. Processing runs local FFmpeg/ffprobe subprocesses.
- Network: loopback HTTP to Voicebox `127.0.0.1:17493`, or the user's configured VoiceStudio backend (default `127.0.0.1:3900`). No cloud service is called; VoiceStudio cloud features and remote backends run only when the user chooses them.
- Credentials: none for Voicebox. A protected VoiceStudio backend uses the user's `OMNIVOICE_API_KEY`; never print it.

### Guardrails

1. **Voicebox modes**: generation/transcription requires the MCP handshake or `GET /health`. On failure, stop with a one-shot install or launch hint; do not retry or auto-relaunch. Local processing does not require Voicebox.
2. **Profile required for TTS only**: resolve a profile and check the TTS engine only for notification or asset mode. Transcription proceeds with a valid audio input and optional STT model even when no profile exists.
3. **Tool-name discovery**: on the first Voicebox invocation, call MCP `tools/list` and cache the resolved names. Reuse the cache for subsequent calls in the same session.
4. **Length limits**: leave splitting to Voicebox: 10,000 characters per call, 50,000 through `POST /generate`; a `voice.max_tts_chars` set by the user makes the skill ask above it. STT inputs cap at 30 minutes; do not auto-split them.
5. **Auto-invocation transparency**: notifications fire automatically only when the active task exceeds `auto_notify_after_sec` (default 60s). This threshold is agent-enforced guidance — no hook measures task duration — so apply it by judgment when a long task completes or blocks. Always announce intent in one short line before generating audio.
6. **Path safety**: an explicitly requested output path authorizes writing there. Resolve ambiguity or unrelated-data replacement before the dependent write; preserve required CLI path flags.
7. **Interruption**: an interrupted call writes no partial output.
8. **Manifest required for persisted output**: asset TTS and transcription modes write `manifest.json` with at minimum: `skill`, `mode`, `voicebox_generation_id` (when the call returns one; `/v1/audio/speech` does not), `text` (or `transcript_preview`), `profile`, `engine`, `language`, `format` (TTS only), `created_at`. Processing records the source, operations, and measured output properties as specified in `resources/audio-processing.md`; it never invents Voicebox provenance. Notification mode is exempt because Voicebox Captures is its system of record and no disk output is written by default.
9. **Out of scope**: the captures archive, stories editor, microphone dictation loop, and cloud vendors are intentionally not exposed. Voice design runs only on an explicit request; cloning, in Voicebox or VoiceStudio, also needs the voice owner's permission.
10. **No cost guard**: Voicebox is free. The cost guardrail from `oma-image` does not apply.

### Clarification protocol

Before invoking a TTS or STT call, the agent checks the following. If any required signal is missing, clarify with the user first.

**TTS (asset mode) required:**
- [ ] Text content provided?
- [ ] Voice profile id or tone description provided?

**TTS strongly recommended:**
- [ ] Language explicit or detectable from the text?
- [ ] Output format (wav default; mp3 requires a local ffmpeg transcode)?

**STT required:**
- [ ] Audio path provided and the file exists?
- [ ] Duration within 30 minutes, or user approves splitting?

**Notification mode skips clarification.** It uses `notification_profile` from config and language is auto-detected from the message.

### Invocation

#### Standalone
```text
/oma-voice "build succeeded, 4 minor warnings"
/oma-voice transcribe ~/Downloads/standup.m4a
/oma-voice --profile prof_warm_korean "다음 단계 진행 준비됐어요"
```

#### Shared infrastructure (other skills)

Other skills can request audio output by invoking `/oma-voice` with their text, or by making the same calls; for a file, use the quiet REST routes. There is no separate CLI.

## References

- Voice engine matrix: `resources/voice-matrix.md` (TTS profile/engine selection)
- Prompt writing rules: `resources/prompt-tips.md` (TTS text)
- Execution protocol: `resources/execution-protocol.md` (Voicebox generation/transcription)
- VoiceStudio backend: `resources/voicestudio.md` (backend resolution, upstream skill routing, consent)
- Existing audio and timed narration: `resources/audio-processing.md` (processing, duration fitting, or requested loudness conversion)
- Pre-flight checklist: `resources/checklist.md` (Voicebox calls)
- Configuration: read the `voice:` section of `.agents/oma-config.yaml` first, then fall back to `config/voice-config.yaml` for any key it does not set. `voice.backend` (`auto` | `voicebox` | `voicestudio`, default `auto`) lives only in oma-config. Both profiles ship as `null` and must be set per machine — write them to `.agents/oma-config.yaml`, since `oma update` overwrites the skill config.
- Context loading: `references/_shared/core/context-loading.md`
- Quality principles: `references/_shared/core/quality-principles.md`
- Design reference: `../../../docs/decisions/012-oma-voice.md` (source repo only; absent in global-mode installs)