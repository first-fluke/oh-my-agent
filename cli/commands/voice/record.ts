// What `say` and `transcribe` share: finding the backend, and writing files and
// their manifest under `voice.output_dir`.
import { existsSync, statSync } from "node:fs";
import { mkdir, rename, rm, writeFile } from "node:fs/promises";
import path from "node:path";
import {
  firstHealthy,
  type SpeechClient,
  speechClients,
} from "@cli/io/speech/client";
import type { VoiceConfig } from "@cli/io/speech/config";
import {
  formatTimestamp,
  isoWithOffset,
  shortId,
} from "../../utils/run-naming.js";

/** A backend that is busy generating answers its health route late. */
const HEALTH_TIMEOUT_MS = 5000;
/** Long text and long recordings take minutes on a CPU. */
export const WORK_TIMEOUT_MS = 30 * 60_000;

export async function connect(config: VoiceConfig): Promise<SpeechClient> {
  const clients = speechClients(config.backend);
  const client = await firstHealthy(clients, HEALTH_TIMEOUT_MS);
  if (client) return client;
  const tried = clients.map(({ label, baseUrl }) => `${label} at ${baseUrl}`);
  throw new Error(
    `no answer from ${tried.join(" or ")}. Open the app, or set OMA_VOICEBOX_URL / OMA_VOICESTUDIO_URL to its backend.`,
  );
}

/** A folder of its own for one run. */
export function newRunDir(
  cwd: string,
  config: VoiceConfig,
  ...group: string[]
): string {
  const run = `${formatTimestamp()}-${shortId()}`;
  return path.resolve(cwd, config.outputDir, ...group, run);
}

/** Refuse to replace a file unless forced; a folder is never replaced. */
export function assertWritable(file: string, force?: boolean): void {
  if (!existsSync(file)) return;
  if (statSync(file).isDirectory()) throw new Error(`${file} is a folder`);
  if (!force) {
    throw new Error(`${file} exists already; pass --force to replace it`);
  }
}

/** Written beside the target first, so no half file ever carries its name. */
export async function writeWhole(
  file: string,
  data: Buffer | string,
): Promise<void> {
  await mkdir(path.dirname(file), { recursive: true });
  const partial = `${file}.${shortId()}.partial`;
  try {
    await writeFile(partial, data);
    await rename(partial, file);
  } finally {
    await rm(partial, { force: true });
  }
}

export async function writeManifest(
  dir: string,
  fields: Record<string, unknown>,
): Promise<string> {
  const file = path.join(dir, "manifest.json");
  const manifest = {
    skill: "oma-voice",
    ...fields,
    created_at: isoWithOffset(new Date()),
  };
  await writeWhole(file, `${JSON.stringify(manifest, null, 2)}\n`);
  return file;
}
