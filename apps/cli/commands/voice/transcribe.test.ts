import {
  existsSync,
  mkdirSync,
  mkdtempSync,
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
import { runTranscribe } from "./transcribe.js";

const VOICEBOX = "http://127.0.0.1:17493";

const httpGet = vi.mocked(http.get);
const httpPost = vi.mocked(http.post);

describe("runTranscribe", () => {
  let tmp: string;

  beforeEach(() => {
    tmp = mkdtempSync(path.join(os.tmpdir(), "oma-voice-stt-"));
    mkdirSync(path.join(tmp, ".agents"));
    writeFileSync(path.join(tmp, "standup.m4a"), "audio");
    vi.clearAllMocks();
    httpGet.mockResolvedValue({ status: 200, data: {} });
    httpPost.mockResolvedValue({
      data: { text: "첫 번째 안건", duration: 312 },
    });
  });

  afterEach(() => {
    rmSync(tmp, { recursive: true, force: true });
  });

  it("writes the transcript and its manifest", async () => {
    const result = await runTranscribe({
      file: "standup.m4a",
      outputFile: "회의.md",
      language: "ko-KR",
      cwd: tmp,
    });

    expect(readFileSync(path.join(tmp, "회의.md"), "utf-8")).toBe(
      "첫 번째 안건\n",
    );
    expect(result).toMatchObject({ backend: "Voicebox", durationSec: 312 });
    const [url, form] = httpPost.mock.calls[0] ?? [];
    expect(url).toBe(`${VOICEBOX}/v1/audio/transcriptions`);
    const sent = form as FormData;
    // The backend picks its decoder by the file name.
    expect((sent.get("file") as File).name).toBe("standup.m4a");
    expect(sent.get("language")).toBe("ko");
    expect(sent.get("model")).toBe("whisper-1");
    expect(
      JSON.parse(readFileSync(result.manifestFile, "utf-8")),
    ).toMatchObject({
      mode: "stt",
      transcript_preview: "첫 번째 안건",
      source_path: path.join(tmp, "standup.m4a"),
      output_path: path.join(tmp, "회의.md"),
      profile: null,
      engine: "whisper",
      language: "ko-KR",
      duration_sec: 312,
    });
  });

  it("writes one line per segment into a run folder", async () => {
    httpPost.mockResolvedValue({
      data: {
        text: "one two",
        segments: [
          { start: 0, end: 1, text: " one" },
          { start: 1, end: 2, text: " two" },
        ],
      },
    });

    const result = await runTranscribe({ file: "standup.m4a", cwd: tmp });

    expect(readFileSync(result.outputFile, "utf-8")).toBe("one\ntwo\n");
    expect(path.relative(tmp, result.outputFile)).toMatch(
      /[\\/]voice[\\/]transcripts[\\/][^\\/]+[\\/]transcript\.md$/,
    );
  });

  it.each([
    [{ file: "missing.wav" }, "no audio file"],
    [
      { file: "standup.m4a", outputFile: "standup.m4a", force: true },
      "is the audio file itself",
    ],
  ])("refuses %o", async (options, message) => {
    await expect(runTranscribe({ ...options, cwd: tmp })).rejects.toThrow(
      message,
    );
    expect(httpPost).not.toHaveBeenCalled();
  });

  it("writes nothing when the backend refuses", async () => {
    httpPost.mockRejectedValue(
      Object.assign(new Error("Request failed with status code 400"), {
        response: {
          status: 400,
          data: {
            error: { message: "Whisper model 'base' is not downloaded yet." },
          },
        },
      }),
    );

    await expect(
      runTranscribe({ file: "standup.m4a", outputFile: "a.md", cwd: tmp }),
    ).rejects.toThrow("is not downloaded yet");
    expect(existsSync(path.join(tmp, "a.md"))).toBe(false);
  });

  it("writes nothing when no words were heard", async () => {
    httpPost.mockResolvedValue({ data: { text: "  " } });

    await expect(
      runTranscribe({ file: "standup.m4a", outputFile: "a.md", cwd: tmp }),
    ).rejects.toThrow("heard no words");
    expect(existsSync(path.join(tmp, "a.md"))).toBe(false);
  });
});
