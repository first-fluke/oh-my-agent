// VoiceProvider — oma-voice over a local speech backend (design 013 §5).
//
// `voice.backend` picks the backend: `voicebox`, `voicestudio`, or `auto`
// (the first healthy one, Voicebox before VoiceStudio).
//
// Key-optional, two-branch contract (oma-backend core rule 11):
//   real     : the joined narration lines → one wav in runDir/audio → its
//              transcript, which times the lines (source: voicebox-stt or
//              voicestudio-stt). A failed transcript keeps the wav and spreads
//              the lines over its length.
//   fallback : estimated timing, no audio file (source: estimated)
import { mkdir, writeFile } from "node:fs/promises";
import path from "node:path";
import {
  firstHealthy,
  type SpeechClient,
  speechClients,
  VoiceboxClient,
  VoiceStudioClient,
} from "@cli/io/speech/client";
import type { SpokenPiece, VoiceBackend } from "@cli/io/speech/types";
import { wavSeconds } from "@cli/io/speech/wav";
import { ESTIMATED_SECONDS_PER_WORD, isMockMode } from "../internal/mock.js";
import { splitWords, timeLines } from "../internal/narration-timing.js";
import type {
  Availability,
  CostEstimate,
  Narration,
  VoiceOpts,
  VoiceProvider,
} from "../providers.js";
import {
  type NarrationLine,
  type Timing,
  VIDEO_SCHEMA_VERSION,
} from "../types.js";

export class VoiceboxVoiceProvider implements VoiceProvider {
  readonly id = "oma-voice";

  private readonly clients: SpeechClient[];

  constructor(
    voiceboxUrl?: string,
    backend: VoiceBackend = "auto",
    studio: VoiceStudioClient = new VoiceStudioClient(),
  ) {
    this.clients = speechClients(
      backend,
      new VoiceboxClient(voiceboxUrl),
      studio,
    );
  }

  async available(): Promise<Availability> {
    // The estimated fallback is always reachable; "voice: none" or a down
    // Voicebox must not hard-fail the run, so this provider always reports
    // available and decides real-vs-fallback at synthesis time.
    return { ok: true };
  }

  estimateCost(): CostEstimate {
    // Local on-device TTS — no per-call cost (design §4.5: "oma-voice local").
    return { usd: 0, basis: "oma-voice local TTS" };
  }

  async synthesize(
    lines: NarrationLine[],
    opts: VoiceOpts,
  ): Promise<Narration> {
    if (opts.voice === "none") {
      return estimatedNarration(
        lines,
        "no voice is set (--voice, or video.default_voice)",
      );
    }
    if (isMockMode() || opts.dryRun) return estimatedNarration(lines);
    const client = await firstHealthy(this.clients);
    if (!client) {
      const tried = this.clients.map(
        ({ id, baseUrl }) => `${id} at ${baseUrl}`,
      );
      return estimatedNarration(lines, `no answer from ${tried.join(" or ")}`);
    }
    try {
      return await speak(client, lines, opts);
    } catch (err) {
      // Any failure on the live path degrades to estimated timing rather than
      // aborting the whole run (fallback-chain isolation).
      return estimatedNarration(lines, (err as Error).message);
    }
  }
}

async function speak(
  client: SpeechClient,
  lines: NarrationLine[],
  opts: VoiceOpts,
): Promise<Narration> {
  const { wav } = await client.speech(
    lines.map((line) => line.text).join("\n"),
    opts.voice,
    { language: opts.locale },
  );
  const audio = path.join("audio", "narration-01.wav");
  await mkdir(path.join(opts.runDir, "audio"), { recursive: true });
  await writeFile(path.join(opts.runDir, audio), wav);

  let spoken: SpokenPiece[] = [];
  let reason: string | undefined;
  try {
    spoken = await client.transcribe(wav);
    if (spoken.length < lines.length) {
      reason = `${client.id} did not time the words`;
    }
  } catch (err) {
    reason = (err as Error).message;
  }
  const totalSec =
    wavSeconds(wav) || spoken.at(-1)?.end || estimateSegments(lines).totalSec;
  return {
    audio: { path: audio },
    timing: {
      schemaVersion: VIDEO_SCHEMA_VERSION,
      audio,
      totalSec,
      segments: timeLines(lines, spoken, totalSec),
      source: `${client.id}-stt`,
    },
    reason: reason && `caption times are estimated (${reason})`,
  };
}

/**
 * Deterministic estimated timing, no audio file. Pure function of the lines:
 * each word gets a fixed duration, so timing.json is byte-identical on replay.
 */
function estimatedNarration(
  lines: NarrationLine[],
  reason?: string,
): Narration {
  return {
    audio: { path: "" },
    timing: {
      schemaVersion: VIDEO_SCHEMA_VERSION,
      audio: "",
      ...estimateSegments(lines),
      source: "estimated",
    },
    reason,
  };
}

function estimateSegments(lines: NarrationLine[]): {
  totalSec: number;
  segments: Timing["segments"];
} {
  let cursor = 0;
  const segments = lines.map((line) => {
    const words = splitWords(line.text);
    const estimated = Math.max(1, words.length * ESTIMATED_SECONDS_PER_WORD);
    // Honor the scene's allotted duration when provided so captions stay aligned
    // with the scene visuals; fall back to the word-count estimate otherwise.
    const duration =
      line.durationSec && line.durationSec > 0 ? line.durationSec : estimated;
    const startSec = cursor;
    const endSec = cursor + duration;
    cursor = endSec;
    // Distribute word timings evenly across the (possibly scene-fixed) duration.
    const perWord = words.length > 0 ? duration / words.length : duration;
    return {
      sceneId: line.sceneId,
      startSec,
      endSec,
      words: words.map((t, idx) => ({
        t,
        startSec: startSec + idx * perWord,
        endSec: startSec + (idx + 1) * perWord,
      })),
    };
  });
  return { totalSec: cursor, segments };
}
