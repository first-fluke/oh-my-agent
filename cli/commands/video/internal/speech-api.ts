// REST clients for the two local speech backends of oma-voice.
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
import { http } from "@cli/io/http";
import type { SpokenPiece } from "./narration-timing.js";
import { VOICEBOX_BASE_URL, VOICESTUDIO_BASE_URL } from "./readiness.js";

const SPEECH_TIMEOUT_MS = 600_000;
const TRANSCRIBE_TIMEOUT_MS = 300_000;

interface VerboseTranscription {
  segments?: Array<{
    text?: string;
    start: number;
    end: number;
    words?: Array<{ word: string; start: number; end: number }>;
  }>;
  words?: Array<{ word: string; start: number; end: number }>;
}

export abstract class SpeechClient {
  abstract readonly id: "voicebox" | "voicestudio";

  constructor(readonly baseUrl: string) {}

  async healthy(): Promise<boolean> {
    try {
      const res = await http.get(`${this.baseUrl}/health`, {
        timeout: 1500,
        validateStatus: () => true,
      });
      return res.status >= 200 && res.status < 300;
    } catch {
      return false;
    }
  }

  /**
   * `text` spoken by the saved voice `voice`, as WAV. Throws with the server's
   * own explanation, also when a 2xx body is not WAV (an error body must never
   * be saved as narration audio).
   */
  abstract speech(text: string, voice: string, locale: string): Promise<Buffer>;

  /** What is said in `wav`, and when. */
  async transcribe(wav: Buffer): Promise<SpokenPiece[]> {
    const form = new FormData();
    form.append(
      "file",
      new Blob([new Uint8Array(wav)], { type: "audio/wav" }),
      "narration.wav",
    );
    form.append("model", "whisper-1");
    form.append("response_format", "verbose_json");
    form.append("timestamp_granularities[]", "segment");
    form.append("timestamp_granularities[]", "word");
    const data = (await this.post("/v1/audio/transcriptions", form, {
      timeout: TRANSCRIBE_TIMEOUT_MS,
    })) as VerboseTranscription | undefined;
    // OpenAI lists the words beside the segments; some servers nest them, and
    // Voicebox up to 0.7.3 times no words at all.
    const segments = data?.segments ?? [];
    const words = data?.words?.length
      ? data.words
      : segments.flatMap((segment) => segment.words ?? []);
    return words.length > 0
      ? words.map(({ word, start, end }) => ({ text: word, start, end }))
      : segments.map(({ text = "", start, end }) => ({ text, start, end }));
  }

  protected headers(): Record<string, string> {
    return {};
  }

  protected async postForWav(route: string, body: object): Promise<Buffer> {
    const data = await this.post(route, body, {
      responseType: "arraybuffer",
      timeout: SPEECH_TIMEOUT_MS,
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

  constructor(baseUrl: string = VOICEBOX_BASE_URL) {
    super(baseUrl);
  }

  /** `voice` is the name (in any case) or the id of a Voicebox profile. */
  async speech(text: string, voice: string, locale: string): Promise<Buffer> {
    const res = await http.get(`${this.baseUrl}/profiles`, { timeout: 10_000 });
    const profiles = res.data as Array<{ id: string; name: string }>;
    const profile =
      profiles.find(({ id }) => id === voice) ??
      profiles.find(({ name }) => name.toLowerCase() === voice.toLowerCase());
    if (!profile) {
      const names = profiles.map(({ name }) => name).join(", ") || "none";
      throw new Error(`voicebox: no profile "${voice}" (saved: ${names})`);
    }
    return this.postForWav("/generate/stream", {
      profile_id: profile.id,
      text,
      // Voicebox takes base languages only: "pt", not "pt-BR".
      language: locale.split(/[-_]/)[0]?.toLowerCase(),
      // Null picks the profile's own engine; older releases default to Qwen.
      engine: null,
    });
  }
}

export class VoiceStudioClient extends SpeechClient {
  readonly id = "voicestudio";

  constructor(baseUrl: string = VOICESTUDIO_BASE_URL) {
    super(baseUrl);
  }

  speech(text: string, voice: string): Promise<Buffer> {
    return this.postForWav("/v1/audio/speech", {
      model: "tts-1",
      voice,
      input: text,
      response_format: "wav",
    });
  }

  protected override headers(): Record<string, string> {
    const key = process.env.OMNIVOICE_API_KEY;
    if (!key || !allowsBearer(this.baseUrl)) return {};
    return { authorization: `Bearer ${key}` };
  }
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
