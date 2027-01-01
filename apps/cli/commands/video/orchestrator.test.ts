import {
  existsSync,
  mkdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { mkdtemp } from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import { silentWav } from "@cli/io/speech/__fixtures__/silent-wav";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { loadVideoConfig } from "./config.js";
import { VideoOrchestrator } from "./orchestrator.js";
import { buildSkeletonScript } from "./providers/script.js";
import { VoiceboxVoiceProvider } from "./providers/voice.js";
import { defaultVideoRegistry } from "./registry.js";
import {
  ManifestSchema,
  parseVideoSchema,
  RenderSpecSchema,
  ScriptSchema,
} from "./types.js";

// The orchestrator suite runs under OMA_VIDEO_MOCK=1 so every provider takes
// its deterministic fallback branch — no subprocess, no network, no clock — and
// the script/render-spec stage is byte-identical and fast.
describe("VideoOrchestrator", () => {
  let tmp: string;
  const originalMock = process.env.OMA_VIDEO_MOCK;

  beforeEach(async () => {
    tmp = await mkdtemp(path.join(os.tmpdir(), "oma-video-run-"));
    process.env.OMA_VIDEO_MOCK = "1";
    delete process.env.PEXELS_API_KEY;
  });

  afterEach(() => {
    rmSync(tmp, { recursive: true, force: true });
    if (originalMock === undefined) delete process.env.OMA_VIDEO_MOCK;
    else process.env.OMA_VIDEO_MOCK = originalMock;
  });

  it("writes a dry-run transaction with script, render-spec, and manifest", async () => {
    const config = await loadVideoConfig(tmp);
    const orchestrator = new VideoOrchestrator(
      config,
      defaultVideoRegistry(config, { cwd: tmp }),
    );
    const result = await orchestrator.generate({
      brief: "explain the local test runner",
      opts: { dryRun: true, format: "json", seed: "42" },
      cwd: tmp,
    });
    expect(result.exitCode).toBe(0);
    expect(result.runDir).toBeDefined();
    expect(existsSync(path.join(result.runDir ?? "", "script.json"))).toBe(
      true,
    );
    expect(existsSync(path.join(result.runDir ?? "", "render-spec.json"))).toBe(
      true,
    );
    expect(existsSync(path.join(result.runDir ?? "", "manifest.json"))).toBe(
      true,
    );

    const script = parseVideoSchema(
      "script.json",
      ScriptSchema,
      JSON.parse(
        readFileSync(path.join(result.runDir ?? "", "script.json"), "utf8"),
      ),
    );
    const renderSpec = parseVideoSchema(
      "render-spec.json",
      RenderSpecSchema,
      JSON.parse(
        readFileSync(
          path.join(result.runDir ?? "", "render-spec.json"),
          "utf8",
        ),
      ),
    );
    const manifest = parseVideoSchema(
      "manifest.json",
      ManifestSchema,
      JSON.parse(
        readFileSync(path.join(result.runDir ?? "", "manifest.json"), "utf8"),
      ),
    );

    expect(script.mode).toBe("shorts");
    expect(renderSpec.seed).toBe(42);
    // The output filename slug is derived from the script title.
    expect(renderSpec.slug).toBe("explain-the-local-test-runner");
    // Without a rendered music file the spec omits music; it never carries a
    // dangling mode-string file ref.
    expect(renderSpec.audio.music).toBeUndefined();
    expect(manifest.exitCode).toBe(0);
    expect(manifest.outputs.video).toBeUndefined();
    expect(manifest.assets.map((asset) => asset.path)).toEqual(
      expect.arrayContaining(["script.json", "render-spec.json"]),
    );
  });

  it("renders the output as <mode>-<slug>.mp4 (full mock run)", async () => {
    const config = await loadVideoConfig(tmp);
    const orchestrator = new VideoOrchestrator(
      config,
      defaultVideoRegistry(config, { cwd: tmp }),
    );
    const result = await orchestrator.generate({
      brief: "jeju coffee",
      opts: { seed: "1", yes: true },
      cwd: tmp,
    });
    expect(result.exitCode).toBe(0);
    expect(result.manifest?.outputs.video).toBe("shorts-jeju-coffee.mp4");
    expect(
      existsSync(path.join(result.runDir ?? "", "shorts-jeju-coffee.mp4")),
    ).toBe(true);
  });

  it("takes the music fallback branch on a dry run (no bed, no dangling ref)", async () => {
    const config = await loadVideoConfig(tmp);
    const orchestrator = new VideoOrchestrator(
      config,
      defaultVideoRegistry(config, { cwd: tmp }),
    );
    const result = await orchestrator.generate({
      brief: "music warning check",
      opts: { dryRun: true, music: "upbeat", seed: "9" },
      cwd: tmp,
    });
    expect(result.exitCode).toBe(0);
    expect(result.warnings.join("\n")).toContain(
      "music provider strudel used fallback path",
    );
    // The fallback branch must never leave a music ref the compositor would
    // then try to resolve with staticFile().
    const spec = JSON.parse(
      readFileSync(path.join(result.runDir ?? "", "render-spec.json"), "utf8"),
    ) as { audio: { music?: string; musicGainDb?: number } };
    expect(spec.audio.music).toBeUndefined();
    expect(spec.audio.musicGainDb).toBeUndefined();
  });

  it("records voice fallback provenance (estimated timing, no audio)", async () => {
    const config = await loadVideoConfig(tmp);
    const orchestrator = new VideoOrchestrator(
      config,
      defaultVideoRegistry(config, { cwd: tmp }),
    );
    const result = await orchestrator.generate({
      brief: "narration provenance check",
      opts: { dryRun: true, seed: "7" },
      cwd: tmp,
    });
    expect(result.exitCode).toBe(0);
    expect(result.manifest?.providers.voice).toBe("oma-voice");
    expect(result.warnings.join("\n")).toContain("source: estimated");
    const timing = JSON.parse(
      readFileSync(path.join(result.runDir ?? "", "timing.json"), "utf8"),
    ) as { source: string; audio: string };
    expect(timing.source).toBe("estimated");
    expect(timing.audio).toBe("");
  });

  /** A dry run of a Korean script with 30 s of scenes, spoken by `voice`. */
  async function runKoreanScript(
    voice: VoiceboxVoiceProvider,
    opts: Record<string, unknown> = {},
  ) {
    const config = await loadVideoConfig(tmp);
    const script = buildSkeletonScript(
      {
        text: "제주 커피",
        mode: "shorts",
        aspect: "9:16",
        locale: "ko",
        seed: 1,
      },
      { maxScenes: 3 },
    );
    const registry = defaultVideoRegistry(config, {
      cwd: tmp,
      scriptInjector: () => script,
    }).register("voice", voice);
    return new VideoOrchestrator(config, registry).generate({
      brief: "jeju coffee",
      opts: { dryRun: true, ...opts },
      cwd: tmp,
    });
  }

  it("speaks the language of the script and says why there is no audio", async () => {
    const voice = new VoiceboxVoiceProvider();
    const synthesize = vi.spyOn(voice, "synthesize");

    const result = await runKoreanScript(voice, { locale: "en" });

    expect(result.exitCode).toBe(0);
    expect(synthesize.mock.calls.map(([, opts]) => opts.locale)).toEqual([
      "ko",
    ]);
    expect(result.warnings).toContain(
      "voice provider oma-voice used fallback path: estimated timing, no audio (source: estimated): no voice is set (--voice, or video.default_voice)",
    );
    // Nothing translates the text, so --locale alone changes no word of it.
    expect(result.warnings.join("\n")).toContain(
      "narration and captions are in ko, the language of script.json, not in en",
    );
  });

  it("makes the scenes in the aspect of the script, like the video", async () => {
    const voice = new VoiceboxVoiceProvider();

    const result = await runKoreanScript(voice, { aspect: "16:9" });

    const card = path.join("visuals", "scene-01-placeholder.svg");
    expect(
      readFileSync(path.join(result.runDir ?? "", card), "utf8"),
    ).toContain('width="1088" height="1920"');
  });

  it("warns when the narration is longer than the scenes", async () => {
    const voice = new VoiceboxVoiceProvider();
    vi.spyOn(voice, "synthesize").mockImplementation(async (_, { runDir }) => {
      const audio = path.join("audio", "narration-01.wav");
      mkdirSync(path.join(runDir, "audio"));
      writeFileSync(path.join(runDir, audio), silentWav(1));
      return {
        audio: { path: audio },
        timing: {
          schemaVersion: "1.0",
          audio,
          totalSec: 45,
          segments: [],
          source: "voicebox-stt",
        },
      };
    });

    const result = await runKoreanScript(voice);

    expect(result.exitCode).toBe(0);
    expect(result.warnings.join("\n")).toContain(
      "the narration lasts 45.0 s but the scenes only 30 s",
    );
  });

  it("writes captions.srt and captions.vtt key-free", async () => {
    const config = await loadVideoConfig(tmp);
    const orchestrator = new VideoOrchestrator(
      config,
      defaultVideoRegistry(config, { cwd: tmp }),
    );
    const result = await orchestrator.generate({
      brief: "caption files check",
      opts: { dryRun: true, captions: "tiktok", seed: "3" },
      cwd: tmp,
    });
    expect(result.exitCode).toBe(0);
    expect(existsSync(path.join(result.runDir ?? "", "captions.srt"))).toBe(
      true,
    );
    expect(existsSync(path.join(result.runDir ?? "", "captions.vtt"))).toBe(
      true,
    );
    expect(result.manifest?.providers.caption).toBe("oma-captions");
  });

  it("falls back from missing stock provider to oma-image", async () => {
    const config = await loadVideoConfig(tmp);
    const orchestrator = new VideoOrchestrator(
      config,
      defaultVideoRegistry(config, { cwd: tmp }),
    );
    const result = await orchestrator.generate({
      brief: "make a stock-backed short",
      opts: { dryRun: true, visual: "stock" },
      cwd: tmp,
    });
    expect(result.exitCode).toBe(0);
    expect(result.warnings.join("\n")).toContain("PEXELS_API_KEY missing");
    expect(result.manifest?.providers.visual).toContain("oma-image");
  });

  it("stops with capture-required for demo mode without --capture", async () => {
    const config = await loadVideoConfig(tmp);
    const orchestrator = new VideoOrchestrator(
      config,
      defaultVideoRegistry(config, { cwd: tmp }),
    );
    const result = await orchestrator.generate({
      brief: "walk through the dashboard",
      opts: { dryRun: true, mode: "demo" },
      cwd: tmp,
    });
    expect(result.exitCode).toBe(3);
    expect(result.manifest?.providers.capture).toBe("cap");
    expect(result.error).toContain("Capture is performed by a human");
    expect(result.warnings.join("\n")).toContain(
      "Capture is performed by a human",
    );
  });
});
