// Times the script's own words in a narration wav.
//
// What a recogniser hears never equals the script: it misses words, writes
// "three" for "3" and spells names its own way, and its segments do not follow
// the scenes. A word that both texts have carries its recognised time; the
// words between two of those share the time between them.
import type { NarrationLine, Timing } from "../types.js";

/** A recognised word, or a whole segment when the backend times no words. */
export interface SpokenPiece {
  text: string;
  start: number;
  end: number;
}

type Segment = Timing["segments"][number];
type TimedWord = Segment["words"][number];

/** One segment per line. When nothing was heard, the lines fill `wavSec`. */
export function timeLines(
  lines: NarrationLine[],
  spoken: SpokenPiece[],
  wavSec: number,
): Segment[] {
  const heard = spoken.flatMap(({ text, start, end }) =>
    spread(splitWords(text), start, end),
  );
  const lineWords = lines.map((line) => splitWords(line.text));
  const timed = timeWords(lineWords.flat(), heard, wavSec);
  let cursor = 0;
  return lines.map(({ sceneId }, index) => {
    const words = timed.splice(0, lineWords[index]?.length ?? 0);
    const startSec = words[0]?.startSec ?? cursor;
    cursor = words.at(-1)?.endSec ?? startSec;
    return { sceneId, startSec, endSec: cursor, words };
  });
}

/** Chinese and Japanese write no spaces: there, every character is a word. */
export function splitWords(text: string): string[] {
  return (
    text.match(
      /[\p{sc=Han}\p{sc=Hiragana}\p{sc=Katakana}ー]\p{P}*|[^\s\p{sc=Han}\p{sc=Hiragana}\p{sc=Katakana}ー]+/gu,
    ) ?? []
  );
}

/** Length of a PCM wav from its header; 0 when the header does not tell. */
export function wavSeconds(wav: Buffer): number {
  let bytesPerSec = 0;
  for (let at = 12; at + 8 <= wav.length; ) {
    const id = wav.toString("ascii", at, at + 4);
    const size = wav.readUInt32LE(at + 4);
    if (id === "fmt " && at + 20 <= wav.length) {
      bytesPerSec = wav.readUInt32LE(at + 16);
    }
    if (id === "data") {
      // A streamed wav carries a dummy size that is larger than the file.
      const bytes = Math.min(size, wav.length - at - 8);
      return bytesPerSec > 0 ? bytes / bytesPerSec : 0;
    }
    at += 8 + size + (size % 2);
  }
  return 0;
}

function timeWords(
  written: string[],
  heard: TimedWord[],
  wavSec: number,
): TimedWord[] {
  const timed: TimedWord[] = [];
  const matches = commonWords(written, heard);
  // The end of both texts closes the last gap.
  matches.push([written.length, heard.length]);
  let i = 0;
  let j = 0;
  for (const [nextI, nextJ] of matches) {
    const misheard = heard.slice(j, nextJ);
    timed.push(
      ...spread(
        written.slice(i, nextI),
        misheard[0]?.startSec ?? heard[j - 1]?.endSec ?? 0,
        misheard.at(-1)?.endSec ?? heard[nextJ]?.startSec ?? wavSec,
      ),
    );
    const t = written[nextI];
    const match = heard[nextJ];
    if (t !== undefined && match) timed.push({ ...match, t });
    i = nextI + 1;
    j = nextJ + 1;
  }
  return timed;
}

/** `words` one after another from `startSec` to `endSec`, long ones longer. */
function spread(
  words: string[],
  startSec: number,
  endSec: number,
): TimedWord[] {
  const total = letters(words.join("")).length;
  const perLetter = Math.max(0, endSec - startSec) / Math.max(1, total);
  let count = 0;
  return words.map((t) => {
    const wordStart = startSec + count * perLetter;
    count += letters(t).length;
    return { t, startSec: wordStart, endSec: startSec + count * perLetter };
  });
}

/** Index pairs of a longest common subsequence of the two texts. */
function commonWords(
  written: string[],
  heard: TimedWord[],
): Array<[number, number]> {
  const a = written.map(letters);
  const b = heard.map(({ t }) => letters(t));
  // The table grows with the square of the text. No video is this long.
  if (a.length * b.length > 25_000_000) return [];
  const same = (i: number, j: number) => a[i] !== "" && a[i] === b[j];
  const width = b.length + 1;
  const table = new Uint16Array((a.length + 1) * width);
  /** How many words are common to `a` from `i` on and `b` from `j` on. */
  const common = (i: number, j: number) => table[i * width + j] ?? 0;
  for (let i = a.length - 1; i >= 0; i -= 1) {
    for (let j = b.length - 1; j >= 0; j -= 1) {
      table[i * width + j] = same(i, j)
        ? common(i + 1, j + 1) + 1
        : Math.max(common(i + 1, j), common(i, j + 1));
    }
  }
  const pairs: Array<[number, number]> = [];
  let i = 0;
  let j = 0;
  while (i < a.length && j < b.length) {
    if (same(i, j)) pairs.push([i++, j++]);
    else if (common(i + 1, j) >= common(i, j + 1)) i += 1;
    else j += 1;
  }
  return pairs;
}

/** What is heard of a text: no spaces, punctuation or capitals. */
function letters(text: string): string {
  return text
    .normalize("NFKC")
    .toLowerCase()
    .replace(/[^\p{L}\p{N}]/gu, "");
}
