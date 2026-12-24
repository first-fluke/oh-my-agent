// REST clients for the two local speech backends of oma-voice, used by
// `oma voice` and by the narration of `oma video`.
//
// Both answer a speech request with the finished wav and time the words of a
// wav through the OpenAI-compatible POST /v1/audio/transcriptions. They differ
// only in how speech is asked for:
//   Voicebox (jamiepine/voicebox)      : POST /generate/stream. Its /speak and
//     MCP voicebox_speak also play the text on the speakers, and return before
//     there is any audio.
//   VoiceStudio (debpalash/VoiceStudio): POST /v1/audio/speech. Loopback needs
//     no credential; OMNIVOICE_API_KEY (upstream's bearer key) is sent only to
//     a loopback or HTTPS backend and never logged.
// Voicebox refuses when a model is missing. VoiceStudio refuses a transcription
// without a speech-to-text model, but its speech route may download the weights
// of an engine at its first use.
import { http } from "@cli/io/http";
import type { SpokenPiece, VoiceBackend } from "./types.js";

export const VOICEBOX_BASE_URL =
  process.env.OMA_VOICEBOX_URL ?? "http://127.0.0.1:17493";

/** VoiceStudio backend (debpalash/VoiceStudio); upstream's own env var second. */
export const VOICESTUDIO_BASE_URL =
  process.env.OMA_VOICESTUDIO_URL ??
  process.env.VOICESTUDIO_URL ??
  "http://127.0.0.1:3900";

const HEALTH_TIMEOUT_MS = 1500;
const SPEECH_TIMEOUT_MS = 600_000;
const TRANSCRIBE_TIMEOUT_MS = 300_000;

export interface SpeechOptions {
  /** Voicebox only; without it, the language of the voice. */
  language?: string;
  /** Voicebox only; without it, the engine of the voice. */
  engine?: string;
  timeoutMs?: number;
}

export interface Speech {
  wav: Buffer;
  /** The name of the voice that spoke. */
  voice: string;
  /** What the backend was asked for, or uses by the voice's own settings. */
  language?: string;
  engine?: string;
}

export interface TranscriptionOptions {
  /** The file's name: a backend picks its decoder by the extension. */
  name?: string;
  language?: string;
  /** A Whisper size; without it, the one the backend is set to. */
  model?: string;
  timeoutMs?: number;
}

export interface Transcription {
  text?: string;
  duration?: number;
  segments?: Array<{
    text?: string;
    start: number;
    end: number;
    words?: Array<{ word: string; start: number; end: number }>;
  }>;
  words?: Array<{ word: string; start: number; end: number }>;
}

interface VoiceboxProfile {
  id: string;
  name: string;
  language?: string;
  default_engine?: string | null;
  preset_engine?: string | null;
}

/** Both backends take base languages only: "pt", not "pt-BR". */
function baseLanguage(locale: string | undefined): string | undefined {
  return locale?.split(/[-_]/)[0]?.toLowerCase() || undefined;
}

export abstract class SpeechClient {
  abstract readonly id: "voicebox" | "voicestudio";
  /** The backend's name as its app calls itself. */
  abstract readonly label: "Voicebox" | "VoiceStudio";

  constructor(readonly baseUrl: string) {}

  async healthy(timeoutMs = HEALTH_TIMEOUT_MS): Promise<boolean> {
    try {
      const res = await http.get(`${this.baseUrl}/health`, {
        timeout: timeoutMs,
        validateStatus: () => true,
      });
      return res.status >= 200 && res.status < 300;
    } catch {
      return false;
    }
  }

  /**
   * `text` spoken by the saved voice `voice`, as WAV. Nothing is played. Throws
   * with the server's own explanation, also when a 2xx body is not WAV (an
   * error body must never be saved as audio).
   */
  abstract speech(
    text: string,
    voice: string,
    options?: SpeechOptions,
  ): Promise<Speech>;

  /** What the backend hears in `audio`. */
  async transcription(
    audio: Buffer,
    options: TranscriptionOptions = {},
  ): Promise<Transcription> {
    const form = new FormData();
    form.append(
      "file",
      new Blob([new Uint8Array(audio)]),
      options.name ?? "narration.wav",
    );
    form.append("model", options.model ?? "whisper-1");
    form.append("response_format", "verbose_json");
    form.append("timestamp_granularities[]", "segment");
    form.append("timestamp_granularities[]", "word");
    const language = baseLanguage(options.language);
    if (language) form.append("language", language);
    const data = await this.post("/v1/audio/transcriptions", form, {
      timeout: options.timeoutMs ?? TRANSCRIBE_TIMEOUT_MS,
    });
    return (data ?? {}) as Transcription;
  }

  /** What is said in `wav`, and when. */
  async transcribe(wav: Buffer): Promise<SpokenPiece[]> {
    const data = await this.transcription(wav);
    // OpenAI lists the words beside the segments; some servers nest them, and
    // Voicebox up to 0.7.3 times no words at all.
    const segments = data.segments ?? [];
    const words = data.words?.length
      ? data.words
      : segments.flatMap((segment) => segment.words ?? []);
    return words.length > 0
      ? words.map(({ word, start, end }) => ({ text: word, start, end }))
      : segments.map(({ text = "", start, end }) => ({ text, start, end }));
  }

  protected headers(): Record<string, string> {
    return {};
  }

  protected async postForWav(
    route: string,
    body: object,
    timeoutMs = SPEECH_TIMEOUT_MS,
  ): Promise<Buffer> {
    const data = await this.post(route, body, {
      responseType: "arraybuffer",
      timeout: timeoutMs,
    });
    const wav = Buffer.from(data as ArrayBuffer);
    if (
      wav.subarray(0, 4).toString("ascii") !== "RIFF" ||
      wav.subarray(8, 12).toString("ascii") !== "WAVE"
    ) {
      throw new Error(`${this.id}: speech response is not WAV audio`);
    }
    return wav;
  }

  private async post(
    route: string,
    body: object,
    config: { timeout: number; responseType?: "arraybuffer" },
  ): Promise<unknown> {
    try {
      const res = await http.post(`${this.baseUrl}${route}`, body, {
        ...config,
        headers: this.headers(),
      });
      return res.data;
    } catch (err) {
      throw new Error(`${this.id}: ${serverMessage(err)}`);
    }
  }
}

export class VoiceboxClient extends SpeechClient {
  readonly id = "voicebox";
  readonly label = "Voicebox";

  constructor(baseUrl: string = VOICEBOX_BASE_URL) {
    super(baseUrl);
  }

  /** `voice` is the name (in any case) or the id of a Voicebox profile. */
  async speech(
    text: string,
    voice: string,
    options: SpeechOptions = {},
  ): Promise<Speech> {
    const res = await http.get(`${this.baseUrl}/profiles`, { timeout: 10_000 });
    const profiles = res.data as VoiceboxProfile[];
    const profile =
      profiles.find(({ id }) => id === voice) ??
      profiles.find(({ name }) => name.toLowerCase() === voice.toLowerCase());
    if (!profile) {
      const names = profiles.map(({ name }) => name).join(", ") || "none";
      const problem = voice ? `no profile "${voice}"` : "no voice named";
      throw new Error(`voicebox: ${problem} (saved: ${names})`);
    }
    // The route reads an unnamed language as English.
    const language = baseLanguage(options.language ?? profile.language);
    const wav = await this.postForWav(
      "/generate/stream",
      {
        profile_id: profile.id,
        text,
        language,
        // Null picks the profile's own engine; older releases default to Qwen.
        engine: options.engine ?? null,
      },
      options.timeoutMs,
    );
    const engine =
      options.engine ?? profile.default_engine ?? profile.preset_engine;
    return {
      wav,
      voice: profile.name,
      language,
      engine: engine ?? undefined,
    };
  }
}

export class VoiceStudioClient extends SpeechClient {
  readonly id = "voicestudio";
  readonly label = "VoiceStudio";

  constructor(baseUrl: string = VOICESTUDIO_BASE_URL) {
    super(baseUrl);
  }

  /** The voice decides language and engine; the route takes neither. */
  async speech(
    text: string,
    voice: string,
    options: SpeechOptions = {},
  ): Promise<Speech> {
    if (!voice) {
      throw new Error(
        `voicestudio: no voice named (list them: GET ${this.baseUrl}/v1/audio/voices)`,
      );
    }
    const wav = await this.postForWav(
      "/v1/audio/speech",
      { model: "tts-1", voice, input: text, response_format: "wav" },
      options.timeoutMs,
    );
    return { wav, voice };
  }

  protected override headers(): Record<string, string> {
    const key = process.env.OMNIVOICE_API_KEY;
    if (!key || !allowsBearer(this.baseUrl)) return {};
    return { authorization: `Bearer ${key}` };
  }
}

/** The clients `voice.backend` allows, in the order `auto` tries them. */
export function speechClients(
  backend: VoiceBackend,
  voicebox: VoiceboxClient = new VoiceboxClient(),
  studio: VoiceStudioClient = new VoiceStudioClient(),
): SpeechClient[] {
  return [voicebox, studio].filter(
    (client) => backend === "auto" || client.id === backend,
  );
}

export async function firstHealthy(
  clients: SpeechClient[],
  timeoutMs?: number,
): Promise<SpeechClient | undefined> {
  for (const client of clients) {
    if (await client.healthy(timeoutMs)) return client;
  }
  return undefined;
}

/** A bearer key may travel only over HTTPS or to this host. */
function allowsBearer(baseUrl: string): boolean {
  try {
    const url = new URL(baseUrl);
    if (url.protocol === "https:") return true;
    return ["127.0.0.1", "localhost", "[::1]"].includes(url.hostname);
  } catch {
    return false;
  }
}

/** The error body says what is wrong; axios itself only reports the status. */
function serverMessage(err: unknown): string {
  const { message, response } = err as {
    message?: string;
    response?: { data?: unknown };
  };
  const data = response?.data;
  try {
    const body = (
      data instanceof ArrayBuffer || Buffer.isBuffer(data)
        ? JSON.parse(Buffer.from(data as ArrayBuffer).toString("utf8"))
        : data
    ) as { detail?: unknown; error?: { message?: string } } | undefined;
    const detail = body?.error?.message ?? body?.detail;
    if (detail) {
      return typeof detail === "string" ? detail : JSON.stringify(detail);
    }
  } catch {
    // Not JSON: the status in `message` has to do.
  }
  return message ?? String(err);
}
