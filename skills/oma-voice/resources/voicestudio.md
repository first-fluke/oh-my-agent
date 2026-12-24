# VoiceStudio Backend

For when `voice.backend` resolves to VoiceStudio
(`https://github.com/debpalash/VoiceStudio`), a local speech backend with
voice cloning, voice design, transcription and dubbing. `oma voice say` and
`oma voice transcribe` work with it; the modes, limits and clarification of
`SKILL.md` stay. This file holds what differs.

## Backend

- `auto` takes Voicebox when it answers, else VoiceStudio. An explicit backend
  never falls through.
- The base URL is `OMA_VOICESTUDIO_URL`, then `VOICESTUDIO_URL`, then
  `http://127.0.0.1:3900`.
- With no healthy backend, give the install hint of `SKILL.md` plus "or open
  the VoiceStudio app". Do not launch, install or update either app.

## What differs

- **Voices**: pass the profile ID that VoiceStudio reports. A
  `notification_profile` or `asset_profile` written for Voicebox does not exist
  there; ask instead of guessing. OpenAI voice names (`alloy`, ...) are
  compatibility aliases, not saved voices; do not use one for repeatable
  narration unless the user accepts it.
- **Language and engine**: the voice decides; `say` takes neither.
- **Length**: one call takes 4,096 characters; for more, use the upstream
  long-form job.
- **Notification**: VoiceStudio does not play on the speakers. Run
  `oma voice say "<message>" --profile <id> --output-file <temporary .wav>
  --no-manifest`, play the clip with an available local player (`afplay`, or
  `ffplay -nodisp -autoexit`), then delete it. Without a player, report that
  playback was unavailable.
- **Manifest**: it records `"backend": "voicestudio"`, with no Voicebox
  generation id.
- **Timed narration**: request `verbose_json` transcription for word timing,
  then fit the raw WAV through `audio-processing.md`.

## Upstream skill

Voice discovery, cloning, design, dubbing and long-form jobs are not in
`oma voice`. For them:

1. Load `voicestudio` as
   [external-skill.md](../references/_shared/runtime/external-skill.md) describes. It is
   one `SKILL.md`; `voicestudio-maintainer` is not part of this route:

   ```bash
   bunx skills@1.12.2 use debpalash/VoiceStudio@ff6506738292e7e176636712f827606db72f66bd --skill voicestudio
   ```

2. Follow it for discovery (`/openapi.json`, `/v1/audio/voices`), endpoints,
   authentication, and the clone, design, dubbing and long-form job operations.
3. With a connected VoiceStudio MCP server, use `say` for a file on disk, unless
   the server runs in `files` mode with `OMNIVOICE_MCP_BASE_PATH` inside `$PWD`.

## Consent and side effects

- Clone a voice only on an explicit request and with the voice owner's
  permission. Cloning and `design_voice` create persistent profiles; confirm
  before creating one.
- First use of an engine may download model weights (OmniVoice is about
  2.3 GB), and `say` starts that without asking. Ask before triggering a
  download. `transcribe` fails instead when no speech-to-text model is
  installed.
- Cloud translation, cloud sync, community features and remote backends run
  only when the user chooses them. Send `OMNIVOICE_API_KEY` or a sharing PIN
  only to the user's configured backend, over HTTPS unless it is loopback or
  an explicitly trusted LAN. Never print a key or PIN. `oma voice` sends the
  key only over HTTPS or loopback.
- VoiceStudio is AGPL-3.0; OMA uses it only through its local API and does not
  vendor or bundle it. Model, voice and output licences are per model in its
  Model Manager; report them when the user asks about reuse.

## References

- [mcp.md](https://github.com/debpalash/VoiceStudio/blob/ff6506738292e7e176636712f827606db72f66bd/docs/mcp.md)
- [speech-platform.md](https://github.com/debpalash/VoiceStudio/blob/ff6506738292e7e176636712f827606db72f66bd/docs/speech-platform.md)
