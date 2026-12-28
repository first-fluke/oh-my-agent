---
name: oma-voice
description: Generate or transcribe speech with Voicebox or VoiceStudio, or
  process existing audio locally. Use for narration, transcripts, timed speech,
  and loudness conversion; video editing uses oma-video.
---

# Voice

Turn text into speech and speech into text on this machine with `oma voice` and a local backend (the Voicebox app or VoiceStudio), and process existing audio with the local FFmpeg.

## Modes

| Request | Mode | Result |
|---|---|---|
| "Generate a voiceover", "make an mp3", "narrate this text", text longer than a sentence | file | `wav` (mp3 through a local ffmpeg transcode) and `manifest.json` under `.agents/results/voice/{timestamp}-{id}/` |
| An audio file (mp3, wav, m4a, webm, flac) plus "transcribe", "회의록", "받아 적어" | transcript | `transcript.md` and `manifest.json` under `.agents/results/voice/transcripts/{timestamp}-{id}/` |
| A short message after a long task, "tell me when done", "음성으로 알려줘" | notification | Played on the speakers; no file is written, Voicebox keeps it in Captures |
| Existing audio to convert, resample, normalize, or fit to a time window, also for a dubbing job of `oma-video` | processing | A separate file and `manifest.json` with source and output paths, operations, and measured properties; the source stays intact |

Called as `/oma-voice "<message>"`, `/oma-voice transcribe <audio>`, or `/oma-voice --profile <name> "<text>"`. Other skills may also run `oma voice say` and `oma voice transcribe` themselves.

## Steps

1. Settle the mode, and ask when it is unclear. Ask once for what is missing: a file needs the text and a voice profile or a description of the tone (language and format help too; wav is the default), a transcript needs an audio file that exists. A notification needs no question.
   Processing follows `resources/audio-processing.md`: `ffmpeg` and `ffprobe`, without a backend, profile, or model. Take the targets for duration, sample rate, channels, loudness, and format from the brief, not from a universal mastering preset.
2. Choose voice and language (below).
3. Run it. `say` and `transcribe` pick the backend (`voice.backend`) and write the manifest:
   ```bash
   # A file: plays nothing
   oma voice say "<text>" --profile <name> [--output-file <file.wav>] [--language <code>] [--engine <engine>]
   oma voice transcribe <audio> [--output-file <file.md>] [--language <code>] [--model <whisper size>]
   ```
   A notification goes through MCP instead: `voicebox_speak { text, profile, language?, engine?, personality? }`, with at most 240 characters; cut a longer one with an ellipsis and say so. With VoiceStudio, read `resources/voicestudio.md` first.
4. When `auto` picked the backend, or you chose an engine or profile by use case, record it with subject `voice.route-selection` per `references/_shared/runtime/route-selection.md` (backend, engine or profile, and the health or language fact that decided it).
5. Check that the output exists and that its duration or transcript is plausible. Report the mode, path, duration, warnings, and one state:
   - `completed`: the file or transcript exists with its manifest, or the notification played.
   - `partial`: the output exists, with a warning (text cut, model fallback, disk).
   - `blocked`: no backend, no profile, a missing audio file, or a download that waits for approval.
   - `failed`: invalid input, a required MCP tool missing, a call error, or a timeout.

`127.0.0.1` is the machine or container of the process. Run `oma voice` on the host of the app and move the file into the task container; from inside a container it does not reach the app.

For timed narration, keep the raw generation, choose an available profile that speaks the language, measure the raw duration, and fit it by `resources/audio-processing.md`. A neural engine or correct loudness does not prove natural pronunciation or prosody.

## Voice and language

- The user's profile wins. Without one, a file takes `voice.asset_profile` and a notification `voice.notification_profile`. When that is unset, ask, or skip a notification that you would send on your own. `say` without a usable Voicebox profile fails and lists the saved ones.
- While `voice.backend` is `auto`, a configured profile is a Voicebox profile: with VoiceStudio, ask instead of guessing.
- Without `--language`, `say` speaks the language of the profile: pass it when the text is in another one. For a notification, take the language from the message.
- To choose a new voice or engine, read `resources/voice-matrix.md`. Read `resources/prompt-tips.md` before you send text: with `say` on Voicebox, remove Markdown and emojis yourself.

## MCP tools

Only notifications and new voices use the Voicebox MCP server of the host (Streamable HTTP at `http://127.0.0.1:17493/mcp`). Call `tools/list` once per session and use the names and parameters it returns; the set grows with Voicebox releases.

- `voicebox_speak`: `text` is required, and `profile` too unless the Voicebox settings have a default. It returns a generation id, plays on the speakers, and saves to Captures. Never use it to make a file.
- `voicebox_list_profiles`: the saved voices.
- `voicebox_design_voice`, `voicebox_clone_voice`: a new voice from a description or a recording, from Voicebox 0.7.0 on; before that, in the app.

## Guardrails

1. **Consent**: design a voice only on an explicit request. Clone one, in Voicebox or VoiceStudio, only with the permission of its owner; refuse without it. Both create a profile that stays: confirm before creating it.
2. **Notifications**: send one on your own only when the task ran longer than `voice.auto_notify_after_sec` (default 60; no hook measures it, so judge), announce it in one short line first, and send none once the user asked you to stop.
3. **Records**: a saved file or transcript keeps its manifest (`skill`, `mode`, text or transcript preview, profile, engine, language, duration, paths). After an mp3 transcode, keep the wav and set `format` and `output_path` in the manifest. Record a generation id only when Voicebox returned one, and never invent a Voicebox field.
4. **Local**: no cloud service is called. VoiceStudio's cloud features and remote backends run only when the user chooses them; a protected backend takes the user's `OMNIVOICE_API_KEY`, which is never printed. Voicebox is free and needs no cost guard.
5. The user manages the app. Never launch, install, or update one.

## When it fails

| Failure | What to do |
|---|---|
| No backend answers | Give the install hint below (and VoiceStudio under `auto`), stop, and report `blocked`. Do not retry. Processing of existing files goes on without one |
| No usable profile for speech | Offer to design or clone one, or point at the Voicebox app, stop, and report `blocked`. A transcription never needs a profile |
| Engine or Whisper model not downloaded | Ask before anything downloads it; after a yes, download it in the app. On Voicebox `say` and `transcribe` never download one (they fail and name it), but `voicebox_speak` does: read `GET http://127.0.0.1:17493/models/status` before a notification. VoiceStudio: `resources/voicestudio.md` |
| Long text | Send it as it is; Voicebox splits it. Ask the user to split only above 50,000 characters, or above `voice.max_tts_chars` when that is set. VoiceStudio takes 4,096 a call |
| Recording over 30 minutes | Ask whether to go on; do not split it on your own |
| Output file exists | Choose another name. `--force` only when the user means to replace it |
| Output path outside `$PWD` | Use a path that was requested explicitly; ask only when the target is ambiguous or overwrites other data |
| MCP tool missing or renamed | Run `tools/list` again. If it is gone, stop, report `failed`, and name it |
| Call interrupted | Write no partial output; report the request as not completed |
| `ffmpeg` or `ffprobe` missing | Name the tool that the operation needs. Do not start Voicebox or deliver a placeholder |
| Speech does not fit its window naturally | Keep the raw audio. Change the pacing when synthesis is available and authorized, or report the open timing problem instead of cutting words |

Install hint:

```text
Open the Voicebox app, or install it from https://github.com/jamiepine/voicebox/releases
(it is not in Homebrew): Voicebox_<ver>_aarch64.dmg (Apple Silicon), _x64.dmg (Intel Mac),
_x64-setup.exe (Windows), _amd64.AppImage or .deb (Linux, 0.7.0 and later).
For notifications, register its MCP server (Streamable HTTP): http://127.0.0.1:17493/mcp
```

## Configuration

Section `voice:`, with the defaults in `config/voice-config.yaml`, read as `references/_shared/core/skill-config.md` says. `voice.backend` (`auto`, `voicebox`, or `voicestudio`; default `auto`) lives only in oma-config. Both profiles ship as `null` and are set per machine. Output goes to `voice.output_dir` (`.agents/results/voice/`) or a requested path.

## Hand over

- Editing a video, or placing audio in it: `oma-video`.
- Dictation from the microphone: the hotkey of the Voicebox app. Stories with several voices: its Stories Editor.
- Out of scope: cloud TTS vendors, the captures archive, music, and sound design.

What to load, and when: `references/_shared/core/context-loading.md`. Why it is built this way: [ADR 012](https://github.com/first-fluke/oh-my-agent/blob/main/docs/decisions/012-oma-voice.md).