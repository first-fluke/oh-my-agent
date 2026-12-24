import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("@cli/io/http", () => ({
  http: { get: vi.fn(), post: vi.fn() },
}));

import { http } from "@cli/io/http";
import { PexelsVisualProvider } from "./visual-stock.js";

const SCENE = {
  id: "scene-01",
  durationSec: 4,
  narration: "",
  onScreenText: [],
  visual: { kind: "clip" as const, prompt: "coffee" },
};

const httpGet = vi.mocked(http.get);

describe("PexelsVisualProvider", () => {
  let runDir: string;

  beforeEach(() => {
    runDir = mkdtempSync(path.join(os.tmpdir(), "oma-pexels-"));
    vi.clearAllMocks();
  });
  afterEach(() => rmSync(runDir, { recursive: true, force: true }));

  /** Offer one clip in `sizes`; the bytes of a file are its size. */
  function offer(...sizes: Array<[number | null, number | null]>) {
    httpGet.mockImplementation(async (url: string) => {
      if (url.startsWith("https://files.test/")) {
        return { data: new URL(url).pathname };
      }
      const video_files = sizes.map(([width, height]) => ({
        link: `https://files.test/${width}x${height}`,
        width,
        height,
      }));
      return { status: 200, data: { videos: [{ video_files }] } };
    });
  }

  async function produce(aspect: "9:16" | "16:9" | "1:1") {
    const asset = await new PexelsVisualProvider().produce(SCENE, {
      runDir,
      seed: 1,
      aspect,
      timeoutMs: 1000,
    });
    return readFileSync(path.join(runDir, asset.path), "utf8");
  }

  it.each([
    ["9:16", "portrait"],
    ["16:9", "landscape"],
    ["1:1", "square"],
  ] as const)(
    "searches a %s video for %s clips",
    async (aspect, orientation) => {
      offer([1920, 1920]);

      await produce(aspect);

      expect(httpGet.mock.calls[0]?.[1]?.params).toMatchObject({
        query: "coffee",
        orientation,
      });
    },
  );

  it("takes the smallest file that fills the frame", async () => {
    offer([640, 338], [4096, 2160], [null, null], [2048, 1080], [1366, 720]);

    expect(await produce("16:9")).toBe("/2048x1080");
  });

  it("takes the largest file when none fills the frame", async () => {
    offer([240, 426], [null, null], [720, 1280], [540, 960]);

    expect(await produce("9:16")).toBe("/720x1280");
  });
});
