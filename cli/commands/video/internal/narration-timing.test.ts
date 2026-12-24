import { describe, expect, it } from "vitest";
import { silentWav } from "../__fixtures__/silent-wav.js";
import {
  type SpokenPiece,
  splitWords,
  timeLines,
  wavSeconds,
} from "./narration-timing.js";

function lines(...texts: string[]) {
  return texts.map((text, index) => ({ sceneId: `scene-${index + 1}`, text }));
}

function heard(...pieces: Array<[string, number, number]>): SpokenPiece[] {
  return pieces.map(([text, start, end]) => ({ text, start, end }));
}

/** `word start-end` for every word, one list per line. */
function words(segments: ReturnType<typeof timeLines>): string[][] {
  return segments.map((segment) =>
    segment.words.map((word) => `${word.t} ${word.startSec}-${word.endSec}`),
  );
}

describe("timeLines", () => {
  it("gives the words of the script their recognised times", () => {
    const segments = timeLines(
      lines("One, two.", "Three"),
      heard([" one", 0, 1], [" two", 1, 2], [" three", 2.5, 3.5]),
      4,
    );

    expect(words(segments)).toEqual([
      ["One, 0-1", "two. 1-2"],
      ["Three 2.5-3.5"],
    ]);
    expect(
      segments.map(({ sceneId, startSec, endSec }) => [
        sceneId,
        startSec,
        endSec,
      ]),
    ).toEqual([
      ["scene-1", 0, 2],
      ["scene-2", 2.5, 3.5],
    ]);
  });

  it("keeps the later lines in place after a word that is heard differently", () => {
    const segments = timeLines(
      lines("Jeju has 3 cafes", "Go now"),
      heard(
        ["Jeju", 0, 1],
        ["has", 1, 2],
        ["three", 2, 3],
        ["cafes", 3, 4],
        ["go", 6, 7],
        ["now", 7, 8],
      ),
      8,
    );

    expect(words(segments)).toEqual([
      ["Jeju 0-1", "has 1-2", "3 2-3", "cafes 3-4"],
      ["Go 6-7", "now 7-8"],
    ]);
  });

  it("puts words that were not heard between their neighbours", () => {
    const segments = timeLines(
      lines("a b c d"),
      heard(["a", 0, 1], ["d", 3, 4]),
      4,
    );

    expect(words(segments)).toEqual([["a 0-1", "b 1-2", "c 2-3", "d 3-4"]]);
  });

  it("finds the lines inside one segment that is as long as the clip", () => {
    // Sixteen letters in sixteen seconds, of which the script knows some.
    const segments = timeLines(
      lines("README를 읽습니다.", "끝"),
      heard(["그리고 제가 오늘 리드미를 읽습니다. 끝", 0, 16]),
      16,
    );

    expect(segments.map(({ endSec }) => endSec)).toEqual([15, 16]);
    expect(words(segments)[1]).toEqual(["끝 15-16"]);
  });

  it("spreads the lines over the clip when nothing was heard", () => {
    const segments = timeLines(lines("one two", "", "three"), [], 11);

    expect(words(segments)).toEqual([
      ["one 0-3", "two 3-6"],
      [],
      ["three 6-11"],
    ]);
    // A silent scene takes no time of its own.
    expect(segments[1]).toMatchObject({ startSec: 6, endSec: 6 });
  });
});

describe("splitWords", () => {
  it("splits at spaces, and Chinese and Japanese at every character", () => {
    expect(splitWords("Jeju 커피는 good.")).toEqual([
      "Jeju",
      "커피는",
      "good.",
    ]);
    expect(splitWords("済州のコーヒー。")).toEqual([
      "済",
      "州",
      "の",
      "コ",
      "ー",
      "ヒ",
      "ー。",
    ]);
  });
});

describe("wavSeconds", () => {
  it("reads the length from the header", () => {
    expect(wavSeconds(silentWav(3))).toBe(3);
  });

  it("counts the bytes when a streamed wav carries a dummy size", () => {
    const wav = silentWav(2);
    wav.writeUInt32LE(0xffffffff, 40);

    expect(wavSeconds(wav)).toBe(2);
  });

  it("returns 0 when there is no format or no data", () => {
    expect(wavSeconds(Buffer.from("RIFF\0\0\0\0WAVEfmt "))).toBe(0);
  });
});
