// What the MoneyPrinterTurbo (MPT) driver is told about a run. The docstring of
// `resources/mpt/driver.py` explains the fields.
import path from "node:path";
import { DEFAULT_MUSIC_GAIN_DB } from "../orchestrator/render-spec.js";
import type { RenderSpec, Script, Timing } from "../types.js";

export interface MptSpec {
  subject: string;
  aspect: Script["aspect"];
  locale: string;
  scenes: Array<{ text: string; search: string; file: string | null }>;
  narration?: {
    file: string;
    seconds: number;
    words: Timing["segments"][number]["words"];
  };
  music?: { file: string; volume: number };
  video_source: "local" | "pexels";
  subtitle: boolean;
}

/** The driver's input, and what the video will lack although it renders. */
export function buildMptSpec(args: {
  spec: RenderSpec;
  script: Script;
  timing: Timing;
  runDir: string;
  hasPexelsKey: boolean;
}): { spec: MptSpec; warnings: string[] } {
  const { spec, script, timing, runDir, hasPexelsKey } = args;
  const narrated = script.scenes.some((scene) => scene.narration.trim());
  const scenes = script.scenes.map(
    ({ id, narration, onScreenText, visual: { prompt } }) => {
      const visual = spec.scenes.find((scene) => scene.id === id)?.visual;
      return {
        id,
        text: (narrated ? narration : onScreenText.join(". ")).trim(),
        search: prompt || onScreenText.join(" ") || script.title,
        // A placeholder card is an SVG file, which MPT cannot show.
        file:
          visual && visual.type !== "placeholder"
            ? path.join(runDir, visual.src)
            : null,
      };
    },
  );
  const spoken = scenes.filter(({ text }) => text);
  const silent = scenes.filter(({ text }) => !text);
  const hasPicture = spoken.some(({ file }) => file);
  const warnings: string[] = [];
  if (silent.length > 0) {
    warnings.push(
      `left out ${silent.map(({ id }) => id).join(", ")}: MoneyPrinterTurbo shows a scene only while its narration is heard`,
    );
  }
  if (!hasPicture && !hasPexelsKey) {
    warnings.push(
      "no scene has a picture or a clip, so the video shows plain cards",
    );
  }
  const { music, musicGainDb = DEFAULT_MUSIC_GAIN_DB } = spec.audio;
  return {
    spec: {
      subject: script.title,
      aspect: script.aspect,
      locale: withRegion(script.locale),
      scenes: spoken.map(({ text, search, file }) => ({ text, search, file })),
      narration: timing.audio
        ? {
            file: path.join(runDir, timing.audio),
            seconds: timing.totalSec,
            words: timing.segments.flatMap(({ words }) => words),
          }
        : undefined,
      music: music
        ? { file: path.join(runDir, music), volume: 10 ** (musicGainDb / 20) }
        : undefined,
      video_source: !hasPicture && hasPexelsKey ? "pexels" : "local",
      subtitle: spec.captions.style !== "none",
    },
    warnings,
  };
}

/** `ko` → `ko-KR`: voices are listed by language and region. */
function withRegion(locale: string): string {
  const { language, region } = new Intl.Locale(
    locale.replaceAll("_", "-"),
  ).maximize();
  return `${language}-${region}`;
}
