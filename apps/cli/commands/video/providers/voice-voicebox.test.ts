// Tests for the Voicebox backend of the oma-voice provider. The stubbed routes
// answer like Voicebox 0.7.0 and later (jamiepine/voicebox).
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("@cli/io/http", () => ({
  http: { get: vi.fn(), post: vi.fn() },
}));

import { http } from "@cli/io/http";
import { silentWav } from "@cli/io/speech/__fixtures__/silent-wav";
import { VoiceboxVoiceProvider } from "./voice.js";

const BASE = "http://127.0.0.1:17493";
const SPEECH_URL = `${BASE}/generate/stream`;
const TRANSCRIBE_URL = `${BASE}/v1/audio/transcriptions`;

const httpGet = vi.mocked(http.get);
const httpPost = vi.mocked(http.post);

const LINES = [
  { sceneId: "scene-01", text: "제주 커피" },
  { sceneId: "scene-02", text: "이야기" },
];
const HEARD = {
  words: [
    { word: "제주", start: 0, end: 1 },
    { word: "커피", start: 1, end: 2 },
    { word: "이야기", start: 2.5, end: 3.5 },
  ],
};

/** The error of a request that Voicebox answered with `status` and `body`. */
function refused(status: number, body: object): Error {
  const json = Buffer.from(JSON.stringify(body));
  return Object.assign(new Error(`Request failed with status code ${status}`), {
    response: { status, data: new Uint8Array(json).buffer },
  });
}

describe("VoiceboxVoiceProvider Voicebox backend", () => {
  let tmp: string;
  let speech: () => { data: ArrayBuffer };
  let transcription: () => { data: object };

  beforeEach(() => {
    tmp = mkdtempSync(path.join(os.tmpdir(), "oma-voice-voicebox-"));
    delete process.env.OMA_VIDEO_MOCK;
    vi.clearAllMocks();
    speech = () => ({ data: new Uint8Array(silentWav(4)).buffer });
    transcription = () => ({ data: HEARD });
    httpGet.mockImplementation(async (url: string) => {
      if (url === `${BASE}/health`) return { status: 200, data: {} };
      if (url === `${BASE}/profiles`) {
        return {
          data: [
            { id: "p-1", name: "Jeju Host" },
            { id: "p-2", name: "Narrator" },
          ],
        };
      }
      throw new Error(`unexpected GET ${url}`);
    });
    httpPost.mockImplementation(async (url: string) => {
      if (url === SPEECH_URL) return speech();
      if (url === TRANSCRIBE_URL) return transcription();
      throw new Error(`unexpected POST ${url}`);
    });
  });

  afterEach(() => {
    rmSync(tmp, { recursive: true, force: true });
  });

  function synthesize(voice = "narrator") {
    return new VoiceboxVoiceProvider(BASE, "voicebox").synthesize(LINES, {
      runDir: tmp,
      voice,
      locale: "ko-KR",
    });
  }

  it("saves the spoken wav and times the lines by its transcript", async () => {
    const { audio, timing, reason } = await synthesize();

    expect(audio.path).toBe(path.join("audio", "narration-01.wav"));
    expect(readFileSync(path.join(tmp, audio.path))).toEqual(silentWav(4));
    expect(timing).toMatchObject({
      audio: audio.path,
      totalSec: 4,
      source: "voicebox-stt",
      segments: [
        { sceneId: "scene-01", startSec: 0, endSec: 2 },
        { sceneId: "scene-02", startSec: 2.5, endSec: 3.5 },
      ],
    });
    expect(reason).toBeUndefined();
  });

  it("asks for speech once, in the language of the script, and plays nothing", async () => {
    await synthesize();

    // /speak and the MCP tools play the text on the speakers.
    expect(httpPost.mock.calls.map(([url]) => url)).toEqual([
      SPEECH_URL,
      TRANSCRIBE_URL,
    ]);
    expect(httpPost.mock.calls[0]?.[1]).toEqual({
      profile_id: "p-2",
      text: "제주 커피\n이야기",
      language: "ko",
      engine: null,
    });
  });

  it("accepts the id of a profile", async () => {
    await synthesize("p-1");

    expect(httpPost.mock.calls[0]?.[1]).toMatchObject({ profile_id: "p-1" });
  });

  it("keeps the narration when Voicebox cannot transcribe it", async () => {
    // Releases before 0.7.0 have no such route.
    transcription = () => {
      throw refused(404, { detail: "Not Found" });
    };

    const { audio, timing, reason } = await synthesize();

    expect(existsSync(path.join(tmp, audio.path))).toBe(true);
    expect(timing.audio).toBe(audio.path);
    // Seven letters over the four seconds of the wav.
    expect(timing.segments.map(({ endSec }) => endSec)).toEqual([
      expect.closeTo((4 / 7) * 4, 5),
      expect.closeTo(4, 5),
    ]);
    expect(reason).toBe("caption times are estimated (voicebox: Not Found)");
  });

  it("says that the times are estimated when one segment covers the clip", async () => {
    // Voicebox up to 0.7.3 times no words.
    transcription = () => ({
      data: { segments: [{ text: "제주 커피 이야기", start: 0, end: 4 }] },
    });

    const { timing, reason } = await synthesize();

    expect(timing.segments).toHaveLength(2);
    expect(timing.segments[1]).toMatchObject({
      sceneId: "scene-02",
      endSec: 4,
    });
    expect(reason).toBe(
      "caption times are estimated (voicebox did not time the words)",
    );
  });

  it("names the saved profiles when the voice is unknown", async () => {
    const { audio, timing, reason } = await synthesize("somebody");

    expect(audio.path).toBe("");
    expect(timing.source).toBe("estimated");
    expect(reason).toBe(
      'voicebox: no profile "somebody" (saved: Jeju Host, Narrator)',
    );
    expect(httpPost).not.toHaveBeenCalled();
  });

  it("passes on why Voicebox refused to speak", async () => {
    const detail = "Model kokoro is not downloaded yet.";
    speech = () => {
      throw refused(400, { detail });
    };

    const { audio, reason } = await synthesize();

    expect(audio.path).toBe("");
    expect(existsSync(path.join(tmp, "audio"))).toBe(false);
    expect(reason).toBe(`voicebox: ${detail}`);
  });
});
