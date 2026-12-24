// `oma voice say`: text to a WAV file. It plays nothing: speaking on the
// speakers is the Voicebox MCP tool `voicebox_speak`, not this command.
import path from "node:path";
import { loadVoiceConfig } from "@cli/io/speech/config";
import { wavSeconds } from "@cli/io/speech/wav";
import {
  assertWritable,
  connect,
  newRunDir,
  WORK_TIMEOUT_MS,
  writeManifest,
  writeWhole,
} from "./record.js";

export interface SayOptions {
  text: string;
  profile?: string;
  outputFile?: string;
  language?: string;
  engine?: string;
  force?: boolean;
  /** False writes the audio alone, for a clip that is thrown away. */
  manifest?: boolean;
  cwd?: string;
}

export interface SayResult {
  outputFile: string;
  manifestFile?: string;
  backend: "Voicebox" | "VoiceStudio";
  voice: string;
  durationSec: number;
  /** Options that this backend takes no notice of. */
  ignored: string[];
}

export async function runSay(options: SayOptions): Promise<SayResult> {
  const cwd = options.cwd ?? process.cwd();
  const record = options.manifest !== false;
  if (!options.text.trim()) throw new Error("the text is empty");
  if (options.outputFile && !/\.wav$/i.test(options.outputFile)) {
    throw new Error(
      "--output-file must end in .wav: the backend makes WAV (convert it with ffmpeg)",
    );
  }
  if (!record && !options.outputFile) {
    throw new Error("--no-manifest needs --output-file");
  }

  const config = loadVoiceConfig(cwd);
  const dir = newRunDir(cwd, config);
  const outputFile = options.outputFile
    ? path.resolve(cwd, options.outputFile)
    : path.join(dir, "output.wav");
  assertWritable(outputFile, options.force);

  const client = await connect(config);
  // While the backend is `auto`, a configured profile is a Voicebox profile.
  const ownProfile =
    client.id === "voicebox" || config.backend === "voicestudio";
  const voice =
    options.profile ?? (ownProfile ? config.assetProfile : undefined);
  if (!voice && !ownProfile && config.assetProfile) {
    throw new Error(
      `voicestudio: name a voice with --profile. voice.asset_profile "${config.assetProfile}" is taken for a Voicebox profile while voice.backend is auto`,
    );
  }

  const speech = await client.speech(options.text, voice ?? "", {
    language: options.language,
    engine: options.engine,
    timeoutMs: WORK_TIMEOUT_MS,
  });
  await writeWhole(outputFile, speech.wav);

  const durationSec = Math.round(wavSeconds(speech.wav) * 100) / 100;
  const manifestFile = record
    ? await writeManifest(dir, {
        mode: "tts",
        backend: client.id,
        text: options.text,
        profile: speech.voice,
        engine: speech.engine ?? null,
        language: speech.language ?? null,
        format: "wav",
        duration_sec: durationSec,
        output_path: outputFile,
      })
    : undefined;

  const ignored =
    client.id === "voicestudio"
      ? [
          ...(options.language ? ["--language"] : []),
          ...(options.engine ? ["--engine"] : []),
        ]
      : [];
  return {
    outputFile,
    manifestFile,
    backend: client.label,
    voice: speech.voice,
    durationSec,
    ignored,
  };
}
