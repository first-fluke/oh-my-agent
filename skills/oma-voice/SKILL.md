---
name: oma-voice
description: Generate or transcribe speech with Voicebox or VoiceStudio, or
  process existing audio locally. Use for narration, transcripts, timed speech,
  and loudness conversion; video editing uses oma-video.
---

# Voice Skill - Speech and Local Audio Processing

## Scheduling

### Goal
Turn text into speech and speech into text with a local backend (the Voicebox app, or VoiceStudio per `voice.backend`) through `oma voice`, and process existing audio with local FFmpeg.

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
- TTS: text, optional voice profile, engine, language, and output path.
- STT: audio file path (absolute or relative to `$CWD`), optional language.
- Notification: a message of at most 240 characters; cut a longer one with an ellipsis and say so.
- Processing: existing audio path, requested operations, and any stated duration, sample rate, channel layout, loudness, or format constraints. Derive targets from the brief, not a universal mastering preset.

### Expected outputs
- TTS: a `wav` file (mp3 through a local ffmpeg transcode) and `manifest.json` under `.agents/results/voice/{timestamp}-{id}/`.
- STT: `transcript.md` and `manifest.json` under `.agents/results/voice/transcripts/{timestamp}-{id}/`.
- Notification: played on the speakers; nothing is written, Voicebox keeps it in Captures.
- Processing: a separate processed file and `manifest.json` with source and output paths, operations, and measured audio properties. The source stays intact. A generation id is recorded only when Voicebox returned one.

### Dependencies
- Processing only: installed `ffmpeg` and `ffprobe`; no backend and no voice.
- Files and transcripts: the `oma` CLI, and a running Voicebox app or VoiceStudio backend.
- Notifications and new voices: the Voicebox MCP server in the host's MCP config (Streamable HTTP at `http://127.0.0.1:17493/mcp`).
- TTS only: at least one voice profile (made in the app, or designed or cloned through MCP).

## Structural Flow

### Transitions
- Loopback addresses refer to the process's own host or container. Run `oma voice` on the host of the app, then move the file into the task container; a container's `127.0.0.1` does not probe the host app.
- For timed narration, keep the raw generation. Select a language-capable available profile, measure the raw duration, and use `resources/audio-processing.md` for fitting. A neural engine or correct loudness does not establish natural pronunciation or prosody.

### Failure and recovery
| Failure | Recovery |
|---------|----------|
| No backend answers | Give the install hint below (and VoiceStudio under `auto`), stop, report `blocked`. Do not retry, relaunch, install, or update an app; existing-file processing goes on without one |
| TTS with no usable profile | Offer to design or clone one, or point at the Voicebox app, stop, report `blocked`. A transcription never needs a profile |
| Engine or Whisper model not downloaded | Ask before anything downloads it; after a yes, download it in the app. On Voicebox `say` and `transcribe` never download one (they fail and name it), but `voicebox_speak` does: read `GET http://127.0.0.1:17493/models/status` before a notification. VoiceStudio: `resources/voicestudio.md` |
| Long text | Send it as it is; Voicebox splits it. Ask the user to split only above 50,000 characters, or above `voice.max_tts_chars` if set. VoiceStudio takes 4,096 a call |
| STT input over 30 minutes | Ask whether to proceed. Do not auto-split |
| Output file exists | Choose another name; pass `--force` only when the user means to replace it |
| Output path outside `$PWD` | Use an explicitly requested path; ask only if the destination is ambiguous or overwrites unrelated data |
| MCP tool name drift or missing tool | Re-run `tools/list`; if the tool is gone, stop, report `failed`, and name it |
| Call interrupted | Write no partial output; report the request as not completed |
| Local media executable missing | Report the missing tool for the requested operation; do not start Voicebox or replace audio with a placeholder |
| Speech cannot fit naturally | Retain the raw audio; adjust generation pacing when synthesis is available and authorized, or report the unresolved timing constraint instead of clipping words |

Install hint:
```text
Open the Voicebox app, or install it from https://github.com/jamiepine/voicebox/releases
(it is not in Homebrew): Voicebox_<ver>_aarch64.dmg (Apple Silicon), _x64.dmg (Intel Mac),
_x64-setup.exe (Windows), _amd64.AppImage or .deb (Linux, 0.7.0 and later).
For notifications, register its MCP server (Streamable HTTP): http://127.0.0.1:17493/mcp
```

### Exit
- `completed`: the file or transcript exists with its manifest (a notification: it played), and the report gives mode, path, duration, and warnings.
- `partial`: output exists with a warning (text truncated, model fallback, disk).
- `blocked`: no backend, no profile, a missing audio file, or a download awaiting approval.
- `failed`: invalid input, a required MCP tool missing, a call error, or a timeout.

## Logical Operations

### Canonical command path

1. Detect the mode. Existing audio with conversion, loudness, or duration fitting is processing: follow `resources/audio-processing.md`, with no backend, profile, or model check. Otherwise:

   | Signal | Mode |
   |---|---|
   | Short message after a long task, "tell me when done", "음성으로 알려줘" | notification |
   | "Generate a voiceover", "make an mp3", "narrate this text", text longer than a sentence | file |
   | An audio file plus "transcribe", "회의록", "받아 적어" | transcript |

2. If the mode is unclear, ask. Ask once for what is missing: a file needs the text and a voice profile or tone description (language and format, wav by default, are strongly recommended), a transcript needs an existing audio file. A notification needs no clarification.
3. Choose the voice and language (below).
4. Run:
   ```bash
   # A file: plays nothing
   oma voice say "<text>" --profile <name> [--output-file <file.wav>] [--language <code>] [--engine <engine>]
   oma voice transcribe <audio> [--output-file <file.md>] [--language <code>] [--model <whisper size>]
   ```
   A notification plays on the speakers instead: MCP `voicebox_speak { text, profile, language?, engine?, personality? }`. On VoiceStudio, see `resources/voicestudio.md`.
5. Check that the output exists and its duration (or the transcript) is plausible, then report.

`say` and `transcribe` pick the backend (`voice.backend`) and write the manifest. When `auto` picks the backend, or you choose an engine or profile by use case, record it with subject `voice.route-selection` per `references/_shared/runtime/route-selection.md` (backend, engine or profile, and the health or language fact that decided it).

### Voice and language
- The user's profile wins. Without one, a file takes `voice.asset_profile` and a notification `voice.notification_profile`; if that is unset, ask, or skip a notification you would send on your own. `say` without a usable Voicebox profile fails and lists the saved ones.
- While `voice.backend` is `auto`, a configured profile is a Voicebox profile: with VoiceStudio, ask instead of guessing.
- Without `--language`, `say` speaks in the profile's own language: pass it when the text is in another one. For a notification, take the language from the message.
- For a new voice or engine, read `resources/voice-matrix.md`. Read `resources/prompt-tips.md` before sending text: with `say` on Voicebox, remove Markdown and emojis yourself.

### MCP tools
Only notifications and new voices use MCP. Call `tools/list` once per session and use the names and parameters it returns; the set grows with Voicebox releases.

- `voicebox_speak`: `text` is required; `profile` too unless Voicebox Settings has a default one. It returns a generation id, plays on the speakers, and saves to Captures. Never use it to make a file.
- `voicebox_list_profiles`, `voicebox_design_voice`, `voicebox_clone_voice`: list and make voices.

### Guardrails
1. **Consent**: design a voice only on an explicit request; clone one, in Voicebox or VoiceStudio, only with the voice owner's permission. Both create a profile that stays: confirm before creating it.
2. **Notifications**: send one on your own only when the task ran longer than `voice.auto_notify_after_sec` (default 60; no hook measures it, so judge), announce it in one short line first, and send none once the user asked you to stop.
3. **Records**: a saved file or transcript keeps its manifest (`skill`, `mode`, text or transcript preview, profile, engine, language, duration, paths). After an mp3 transcode, keep the wav and set `format` and `output_path` in the manifest. Never invent a Voicebox field.
4. **Out of scope**: the captures archive, the stories editor, the dictation loop, and cloud vendors. Voicebox is free: no cost guard applies.

### Resource scope and effects
- Files: audio, transcripts, and manifests under `voice.output_dir` (`.agents/results/voice/`), or an explicitly requested path. Processing preserves the input file.
- Processes: the local app, which the user manages, uses CPU or GPU; processing runs local FFmpeg.
- Network: loopback HTTP to Voicebox `127.0.0.1:17493`, or the user's VoiceStudio backend (default `127.0.0.1:3900`). No cloud service is called; VoiceStudio cloud features and remote backends run only when the user chooses them.
- Credentials: none for Voicebox. A protected VoiceStudio backend uses the user's `OMNIVOICE_API_KEY`; never print it.

### Invocation

```text
/oma-voice "build succeeded, 4 minor warnings"
/oma-voice transcribe ~/Downloads/standup.m4a
/oma-voice --profile prof_warm_korean "다음 단계 진행 준비됐어요"
```

Other skills request audio by invoking `/oma-voice`, or run `oma voice say` and `oma voice transcribe` themselves.

## References

- Voice engine matrix: `resources/voice-matrix.md` (profile and engine selection)
- Prompt writing rules: `resources/prompt-tips.md` (TTS text)
- VoiceStudio backend: `resources/voicestudio.md` (what differs, upstream skill, consent)
- Existing audio and timed narration: `resources/audio-processing.md` (processing, duration fitting, requested loudness conversion)
- Configuration: section `voice:`, defaults in `config/voice-config.yaml`, read as `references/_shared/core/skill-config.md` says. `voice.backend` (`auto` | `voicebox` | `voicestudio`, default `auto`) lives only in oma-config. Both profiles ship as `null` and must be set per machine.
- Context loading: `references/_shared/core/context-loading.md`
- Design reference: `../../../docs/decisions/012-oma-voice.md` (source repo only; absent in global-mode installs)