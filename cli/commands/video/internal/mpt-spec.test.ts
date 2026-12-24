import path from "node:path";
import { describe, expect, it } from "vitest";
import { buildRenderSpec } from "../orchestrator/render-spec.js";
import {
  ScriptSchema,
  type Timing,
  TimingSchema,
  type VisualAsset,
} from "../types.js";
import { buildMptSpec } from "./mpt-spec.js";

const RUN_DIR = path.resolve("/runs/jeju");

const script = ScriptSchema.parse({
  schemaVersion: "1.0",
  mode: "shorts",
  aspect: "9:16",
  locale: "ko",
  title: "제주 커피",
  scenes: [
    {
      id: "scene-01",
      durationSec: 3,
      narration: "제주의 아침입니다.",
      onScreenText: ["아침"],
      visual: { kind: "still", prompt: "sunrise over Jeju" },
    },
    {
      id: "scene-02",
      durationSec: 3,
      narration: "커피를 내립니다.",
      onScreenText: ["Hand drip"],
      visual: { kind: "still" },
    },
  ],
  music: "calm",
});

const timing = TimingSchema.parse({
  schemaVersion: "1.0",
  audio: "audio/narration-01.wav",
  totalSec: 4,
  segments: [
    {
      sceneId: "scene-01",
      startSec: 0,
      endSec: 2,
      words: [{ t: "제주의", startSec: 0, endSec: 1 }],
    },
    {
      sceneId: "scene-02",
      startSec: 2,
      endSec: 4,
      words: [{ t: "커피를", startSec: 2, endSec: 3 }],
    },
  ],
  source: "voicebox-stt",
});

const silent: Timing = { ...timing, audio: "", source: "estimated" };

function visual(sceneId: string, type: VisualAsset["type"]): VisualAsset {
  const real = type !== "placeholder";
  return {
    sceneId,
    type,
    path: `visuals/${sceneId}.${real ? "png" : "svg"}`,
    providerId: "x",
    pathTaken: real ? "real" : "fallback",
  };
}

function build(args: {
  script?: typeof script;
  timing?: Timing;
  visuals: VisualAsset[];
  hasPexelsKey?: boolean;
}) {
  const run = { script, timing, hasPexelsKey: false, ...args };
  return buildMptSpec({
    ...run,
    runDir: RUN_DIR,
    spec: buildRenderSpec({
      script: run.script,
      timing: run.timing,
      audio: { path: run.timing.audio },
      visualAssets: run.visuals,
      compositor: "mpt",
      seed: 1,
      captionStyle: "tiktok",
      music: { mode: "calm", path: "music/bgm.wav", pathTaken: "real" },
    }),
  });
}

describe("buildMptSpec", () => {
  it("hands over what the run made: pictures, narration and music", () => {
    const { spec, warnings } = build({
      visuals: [visual("scene-01", "image"), visual("scene-02", "placeholder")],
    });
    expect(spec).toMatchObject({
      subject: "제주 커피",
      locale: "ko-KR",
      video_source: "local",
      subtitle: true,
      scenes: [
        {
          text: "제주의 아침입니다.",
          search: "sunrise over Jeju",
          file: path.join(RUN_DIR, "visuals/scene-01.png"),
        },
        { text: "커피를 내립니다.", search: "Hand drip", file: null },
      ],
      narration: {
        file: path.join(RUN_DIR, "audio/narration-01.wav"),
        seconds: 4,
        words: [{ t: "제주의" }, { t: "커피를" }],
      },
      music: { file: path.join(RUN_DIR, "music/bgm.wav") },
    });
    // -18 dB, as in a HyperFrames render.
    expect(spec.music?.volume).toBeCloseTo(0.126, 3);
    expect(warnings).toEqual([]);
  });

  it("lets MPT speak when the run has no recorded narration", () => {
    const { spec } = build({
      timing: silent,
      visuals: [visual("scene-01", "image"), visual("scene-02", "image")],
    });
    expect(spec.narration).toBeUndefined();
  });

  it("searches Pexels only when no scene has a picture", () => {
    const placeholders = [
      visual("scene-01", "placeholder"),
      visual("scene-02", "placeholder"),
    ];
    const withKey = build({ visuals: placeholders, hasPexelsKey: true });
    expect(withKey.spec.video_source).toBe("pexels");
    expect(withKey.warnings).toEqual([]);

    const pictures = [visual("scene-01", "image"), visual("scene-02", "slide")];
    const own = build({ visuals: pictures, hasPexelsKey: true });
    expect(own.spec.video_source).toBe("local");

    const withoutKey = build({ visuals: placeholders });
    expect(withoutKey.spec.video_source).toBe("local");
    expect(withoutKey.warnings).toEqual([
      expect.stringContaining("no scene has a picture"),
    ]);
  });

  it("names the scenes that nothing is said in, and leaves them out", () => {
    const [first, second] = script.scenes;
    if (!first || !second) throw new Error("fixture has two scenes");
    const { spec, warnings } = build({
      script: { ...script, scenes: [{ ...first, narration: " " }, second] },
      visuals: [visual("scene-01", "image"), visual("scene-02", "image")],
    });
    expect(spec.scenes.map(({ text }) => text)).toEqual(["커피를 내립니다."]);
    expect(warnings).toEqual([expect.stringContaining("left out scene-01")]);
  });

  it("speaks the on-screen text when no scene has a narration", () => {
    const { spec } = build({
      timing: silent,
      script: {
        ...script,
        scenes: script.scenes.map((scene) => ({ ...scene, narration: "" })),
      },
      visuals: [visual("scene-01", "image"), visual("scene-02", "image")],
    });
    expect(spec.scenes.map(({ text }) => text)).toEqual(["아침", "Hand drip"]);
  });
});
