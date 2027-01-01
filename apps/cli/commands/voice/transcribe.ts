// `oma voice transcribe`: what is said in an audio file, as Markdown.
import { statSync } from "node:fs";
import { readFile } from "node:fs/promises";
import path from "node:path";
import { loadVoiceConfig } from "@cli/io/speech/config";
import {
  assertWritable,
  connect,
  newRunDir,
  WORK_TIMEOUT_MS,
  writeManifest,
  writeWhole,
} from "./record.js";

export interface TranscribeOptions {
  file: string;
  outputFile?: string;
  language?: string;
  model?: string;
  force?: boolean;
  cwd?: string;
}

export interface TranscribeResult {
  outputFile: string;
  manifestFile: string;
  backend: "Voicebox" | "VoiceStudio";
  durationSec?: number;
}

export async function runTranscribe(
  options: TranscribeOptions,
): Promise<TranscribeResult> {
  const cwd = options.cwd ?? process.cwd();
  const source = path.resolve(cwd, options.file);
  if (!statSync(source, { throwIfNoEntry: false })?.isFile()) {
    throw new Error(`no audio file at ${source}`);
  }

  const config = loadVoiceConfig(cwd);
  const dir = newRunDir(cwd, config, "transcripts");
  const outputFile = options.outputFile
    ? path.resolve(cwd, options.outputFile)
    : path.join(dir, "transcript.md");
  if (outputFile === source) {
    throw new Error("--output-file is the audio file itself");
  }
  assertWritable(outputFile, options.force);

  const client = await connect(config);
  const heard = await client.transcription(await readFile(source), {
    name: path.basename(source),
    language: options.language,
    model: options.model,
    timeoutMs: WORK_TIMEOUT_MS,
  });
  const segments = heard.segments ?? [];
  const transcript = (
    segments.length > 1
      ? segments
          .map(({ text }) => text?.trim())
          .filter(Boolean)
          .join("\n")
      : (heard.text ?? segments[0]?.text ?? "")
  ).trim();
  if (!transcript) {
    throw new Error(`${client.id}: heard no words in ${source}`);
  }
  await writeWhole(outputFile, `${transcript}\n`);

  const manifestFile = await writeManifest(dir, {
    mode: "stt",
    backend: client.id,
    transcript_preview: transcript.slice(0, 200),
    source_path: source,
    output_path: outputFile,
    profile: null,
    // Voicebox transcribes with Whisper; VoiceStudio does not say with what.
    engine: client.id === "voicebox" ? "whisper" : null,
    model: options.model ?? null,
    language: options.language ?? null,
    duration_sec: heard.duration ?? null,
  });
  return {
    outputFile,
    manifestFile,
    backend: client.label,
    durationSec: heard.duration,
  };
}
