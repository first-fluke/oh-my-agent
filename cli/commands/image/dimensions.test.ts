import { describe, expect, it } from "vitest";
import { imageDimensions } from "./dimensions.js";

function png(width: number, height: number): Buffer {
  const buf = Buffer.alloc(24);
  buf.write("\x89PNG\r\n\x1a\n", "latin1");
  buf.writeUInt32BE(width, 16);
  buf.writeUInt32BE(height, 20);
  return buf;
}

function gif(width: number, height: number): Buffer {
  const buf = Buffer.alloc(10);
  buf.write("GIF89a", "latin1");
  buf.writeUInt16LE(width, 6);
  buf.writeUInt16LE(height, 8);
  return buf;
}

function webp(chunk: string, write: (buf: Buffer) => void): Buffer {
  const buf = Buffer.alloc(30);
  buf.write("RIFF", "latin1");
  buf.write(`WEBP${chunk}`, 8, "latin1");
  write(buf);
  return buf;
}

function segment(marker: number, payload: Buffer): Buffer {
  const head = Buffer.from([0xff, marker, 0, 0]);
  head.writeUInt16BE(payload.length + 2, 2);
  return Buffer.concat([head, payload]);
}

/** A frame header, after the segments given. */
function jpeg(width: number, height: number, ...before: Buffer[]): Buffer {
  const frame = Buffer.alloc(9);
  frame.writeUInt8(8, 0);
  frame.writeUInt16BE(height, 1);
  frame.writeUInt16BE(width, 3);
  return Buffer.concat([
    Buffer.from([0xff, 0xd8]),
    ...before,
    segment(0xc0, frame),
  ]);
}

/** An Exif segment that holds one tag, the orientation. */
function exif(orientation: number): Buffer {
  const tiff = Buffer.alloc(22);
  tiff.write("MM", "latin1");
  tiff.writeUInt16BE(42, 2);
  tiff.writeUInt32BE(8, 4);
  tiff.writeUInt16BE(1, 8);
  tiff.writeUInt16BE(0x0112, 10);
  tiff.writeUInt16BE(3, 12);
  tiff.writeUInt32BE(1, 14);
  tiff.writeUInt16BE(orientation, 18);
  return segment(0xe1, Buffer.concat([Buffer.from("Exif\0\0"), tiff]));
}

describe("imageDimensions", () => {
  it.each([
    ["PNG", png(1536, 1024)],
    ["GIF", gif(1536, 1024)],
    [
      "lossy WebP",
      webp("VP8 ", (buf) => {
        buf.writeUInt16LE(1536, 26);
        buf.writeUInt16LE(1024, 28);
      }),
    ],
    [
      "lossless WebP",
      webp("VP8L", (buf) => buf.writeUInt32LE(1535 | (1023 << 14), 21)),
    ],
    [
      "extended WebP",
      webp("VP8X", (buf) => {
        buf.writeUIntLE(1535, 24, 3);
        buf.writeUIntLE(1023, 27, 3);
      }),
    ],
    ["JPEG", jpeg(1536, 1024, segment(0xe0, Buffer.alloc(14)))],
  ])("reads the size of a %s", (_format, bytes) => {
    expect(imageDimensions(bytes)).toEqual({ width: 1536, height: 1024 });
  });

  it("gives a turned photo the size it is shown with", () => {
    expect(imageDimensions(jpeg(4000, 3000, exif(6)))).toEqual({
      width: 3000,
      height: 4000,
    });
    expect(imageDimensions(jpeg(4000, 3000, exif(3)))).toEqual({
      width: 4000,
      height: 3000,
    });
  });

  it("gives null for a file it cannot read the size of", () => {
    expect(imageDimensions(Buffer.from("a text"))).toBeNull();
    expect(imageDimensions(Buffer.from([0xff, 0xd8, 0xff, 0xe0]))).toBeNull();
  });
});
