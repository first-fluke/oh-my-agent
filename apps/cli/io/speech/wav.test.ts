import { describe, expect, it } from "vitest";
import { silentWav } from "./__fixtures__/silent-wav.js";
import { wavSeconds } from "./wav.js";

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
