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
