// CaptionProvider — key-free captions built from script text + timing.json
// (design 013 §1.6, §4.5: captions are a first-class, key-free track).
//
// captions.srt + captions.vtt carry the text of script.json as it is. Nothing
// is translated here: the agent translates script.json before the run.
//
// Styles (tiktok / lower-third) only affect render-spec styling downstream;
// the .srt/.vtt content itself is style-independent.
import { writeFile } from "node:fs/promises";
import path from "node:path";
import type {
  Availability,
  CaptionOpts,
  CaptionProvider,
  CostEstimate,
} from "../providers.js";
import type { AudioRef, Captions, Timing } from "../types.js";

export class TimedCaptionProvider implements CaptionProvider {
  readonly id = "oma-captions";

  async available(): Promise<Availability> {
    return { ok: true };
  }

  estimateCost(): CostEstimate {
    return { usd: 0, basis: "key-free captions from timing" };
  }

  async align(
    text: string[],
    timing: Timing,
    _audio: AudioRef,
    opts: CaptionOpts,
  ): Promise<Captions> {
    void _audio;
    const srt = buildSrt(timing, text);
    const vtt = buildVtt(timing, text);
    const srtRel = "captions.srt";
    const vttRel = "captions.vtt";
    await writeFile(path.join(opts.runDir, srtRel), srt, "utf8");
    await writeFile(path.join(opts.runDir, vttRel), vtt, "utf8");
    return {
      path: srtRel,
      vttPath: vttRel,
      style: opts.style,
      locale: opts.locale,
    };
  }
}

/** One cue per scene; a silent scene has none. */
function cues(timing: Timing, lines: string[]) {
  return timing.segments
    .map(({ startSec, endSec }, idx) => ({
      startSec,
      endSec,
      text: lines[idx]?.trim() ?? "",
    }))
    .filter(({ text }) => text.length > 0);
}

export function buildSrt(timing: Timing, lines: string[]): string {
  return cues(timing, lines)
    .map(({ startSec, endSec, text }, idx) =>
      [
        String(idx + 1),
        `${srtTime(startSec)} --> ${srtTime(endSec)}`,
        text,
        "",
      ].join("\n"),
    )
    .join("\n");
}

export function buildVtt(timing: Timing, lines: string[]): string {
  const body = cues(timing, lines)
    .map(({ startSec, endSec, text }) =>
      [`${vttTime(startSec)} --> ${vttTime(endSec)}`, text, ""].join("\n"),
    )
    .join("\n");
  return `WEBVTT\n\n${body}`;
}

function srtTime(sec: number): string {
  const { h, m, s, ms } = splitTime(sec);
  return `${pad(h)}:${pad(m)}:${pad(s)},${pad(ms, 3)}`;
}

function vttTime(sec: number): string {
  const { h, m, s, ms } = splitTime(sec);
  return `${pad(h)}:${pad(m)}:${pad(s)}.${pad(ms, 3)}`;
}

function splitTime(sec: number): {
  h: number;
  m: number;
  s: number;
  ms: number;
} {
  const ms = Math.round(sec * 1000);
  const whole = Math.floor(ms / 1000);
  return {
    h: Math.floor(whole / 3600),
    m: Math.floor((whole % 3600) / 60),
    s: whole % 60,
    ms: ms % 1000,
  };
}

function pad(n: number, width = 2): string {
  return String(n).padStart(width, "0");
}
