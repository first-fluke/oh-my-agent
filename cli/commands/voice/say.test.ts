// `oma voice say` against stubbed backends that answer like Voicebox 0.7.0 and
// later, and like VoiceStudio.
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import os from "node:os";
import path from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("@cli/io/http", () => ({
  http: { get: vi.fn(), post: vi.fn() },
}));

import { http } from "@cli/io/http";
import { silentWav } from "@cli/io/speech/__fixtures__/silent-wav";
import { runSay } from "./say.js";

const VOICEBOX = "http://127.0.0.1:17493";
const STUDIO = "http://127.0.0.1:3900";

const httpGet = vi.mocked(http.get);
const httpPost = vi.mocked(http.post);

describe("runSay", () => {
  let tmp: string;
  let up: { voicebox: boolean; studio: boolean };

  beforeEach(() => {
    tmp = mkdtempSync(path.join(os.tmpdir(), "oma-voice-say-"));
    mkdirSync(path.join(tmp, ".agents"));
    up = { voicebox: true, studio: false };
    vi.clearAllMocks();
    httpGet.mockImplementation(async (url: string) => {
      if (url === `${VOICEBOX}/health`) {
        if (up.voicebox) return { status: 200, data: {} };
        throw new Error("connect ECONNREFUSED");
      }
      if (url === `${STUDIO}/health`) {
        if (up.studio) return { status: 200, data: {} };
        throw new Error("connect ECONNREFUSED");
      }
      if (url === `${VOICEBOX}/profiles`) {
        return {
          data: [
            {
              id: "p-1",
              name: "Narrator",
              language: "ko",
              default_engine: "qwen",
            },
          ],
        };
      }
      throw new Error(`unexpected GET ${url}`);
    });
    httpPost.mockImplementation(async () => ({
      data: new Uint8Array(silentWav(2)).buffer,
    }));
  });

  afterEach(() => {
    rmSync(tmp, { recursive: true, force: true });
  });

  const config = (yaml: string) =>
    writeFileSync(path.join(tmp, ".agents", "oma-config.yaml"), yaml);
  const manifestOf = (file: string | undefined) =>
    JSON.parse(readFileSync(file ?? "", "utf-8"));

  it("writes the file and its manifest, and speaks on no speaker", async () => {
    const result = await runSay({
      text: "빌드가 끝났습니다",
      profile: "narrator",
      outputFile: "done.wav",
      cwd: tmp,
    });

    expect(readFileSync(path.join(tmp, "done.wav"))).toEqual(silentWav(2));
    expect(result).toMatchObject({
      backend: "Voicebox",
      voice: "Narrator",
      durationSec: 2,
    });
    expect(httpPost.mock.calls.map(([url]) => url)).toEqual([
      `${VOICEBOX}/generate/stream`,
    ]);
    // Without --language the profile's own is asked for, not English.
    expect(httpPost.mock.calls[0]?.[1]).toEqual({
      profile_id: "p-1",
      text: "빌드가 끝났습니다",
      language: "ko",
      engine: null,
    });
    expect(manifestOf(result.manifestFile)).toMatchObject({
      skill: "oma-voice",
      mode: "tts",
      backend: "voicebox",
      profile: "Narrator",
      engine: "qwen",
      language: "ko",
      format: "wav",
      duration_sec: 2,
      output_path: path.join(tmp, "done.wav"),
    });
  });

  it("takes the configured profile and writes into a run folder", async () => {
    config("voice:\n  asset_profile: Narrator\n");

    const result = await runSay({
      text: "hello",
      language: "en-US",
      engine: "kokoro",
      cwd: tmp,
    });

    expect(path.relative(tmp, result.outputFile)).toMatch(
      /^\.agents[\\/]results[\\/]voice[\\/]\d{8}-\d{6}-\w{6}[\\/]output\.wav$/,
    );
    expect(httpPost.mock.calls[0]?.[1]).toMatchObject({
      language: "en",
      engine: "kokoro",
    });
  });

  it("replaces no file unless forced, and asks the backend nothing", async () => {
    const file = path.join(tmp, "done.wav");
    writeFileSync(file, "mine");
    const options = {
      text: "hello",
      profile: "narrator",
      outputFile: file,
      cwd: tmp,
    };

    await expect(runSay(options)).rejects.toThrow("pass --force");
    expect(readFileSync(file, "utf-8")).toBe("mine");
    expect(httpGet).not.toHaveBeenCalled();

    await runSay({ ...options, force: true });
    expect(readFileSync(file)).toEqual(silentWav(2));
  });

  it("writes nothing for a profile that is not saved", async () => {
    await expect(
      runSay({
        text: "hi",
        profile: "nobody",
        outputFile: "a.wav",
        cwd: tmp,
      }),
    ).rejects.toThrow('no profile "nobody" (saved: Narrator)');
    expect(existsSync(path.join(tmp, "a.wav"))).toBe(false);
    expect(existsSync(path.join(tmp, ".agents", "results"))).toBe(false);
  });

  it("does not take a Voicebox profile to VoiceStudio under auto", async () => {
    config("voice:\n  asset_profile: Narrator\n");
    up = { voicebox: false, studio: true };

    await expect(runSay({ text: "hi", cwd: tmp })).rejects.toThrow(
      "name a voice with --profile",
    );
    expect(httpPost).not.toHaveBeenCalled();
  });

  it("uses the configured voice when VoiceStudio is chosen", async () => {
    config("voice:\n  backend: voicestudio\n  asset_profile: studio-1\n");
    up = { voicebox: true, studio: true };

    const result = await runSay({ text: "hi", language: "ko", cwd: tmp });

    expect(result).toMatchObject({
      backend: "VoiceStudio",
      voice: "studio-1",
      ignored: ["--language"],
    });
    expect(httpPost.mock.calls[0]?.[0]).toBe(`${STUDIO}/v1/audio/speech`);
  });

  it("names both backends when neither answers", async () => {
    up = { voicebox: false, studio: false };

    await expect(runSay({ text: "hi", cwd: tmp })).rejects.toThrow(
      `Voicebox at ${VOICEBOX} or VoiceStudio at ${STUDIO}`,
    );
  });

  it("writes the audio alone with --no-manifest", async () => {
    const result = await runSay({
      text: "done",
      profile: "narrator",
      outputFile: "clip.wav",
      manifest: false,
      cwd: tmp,
    });

    expect(result.manifestFile).toBeUndefined();
    expect(readdirSync(tmp).sort()).toEqual([".agents", "clip.wav"]);
  });

  it.each([
    [{ text: " " }, "the text is empty"],
    [{ text: "hi", outputFile: "a.mp3" }, "must end in .wav"],
    [{ text: "hi", manifest: false }, "needs --output-file"],
  ])("refuses %o", async (options, message) => {
    await expect(runSay({ ...options, cwd: tmp })).rejects.toThrow(message);
    expect(httpGet).not.toHaveBeenCalled();
  });
});
