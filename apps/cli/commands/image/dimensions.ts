export interface Dimensions {
  width: number;
  height: number;
}

/** Pixel size of a PNG, JPEG, GIF or WebP file as it is shown, or null. */
export function imageDimensions(buf: Buffer): Dimensions | null {
  if (buf.length >= 24 && buf.toString("latin1", 1, 4) === "PNG") {
    return { width: buf.readUInt32BE(16), height: buf.readUInt32BE(20) };
  }
  if (buf.length >= 10 && buf.toString("latin1", 0, 3) === "GIF") {
    return { width: buf.readUInt16LE(6), height: buf.readUInt16LE(8) };
  }
  if (buf.length >= 30 && buf.toString("latin1", 8, 12) === "WEBP") {
    return webpDimensions(buf);
  }
  if (buf[0] === 0xff && buf[1] === 0xd8) return jpegDimensions(buf);
  return null;
}

function webpDimensions(buf: Buffer): Dimensions | null {
  switch (buf.toString("latin1", 12, 16)) {
    case "VP8 ":
      return {
        width: buf.readUInt16LE(26) & 0x3fff,
        height: buf.readUInt16LE(28) & 0x3fff,
      };
    case "VP8L": {
      const bits = buf.readUInt32LE(21);
      return {
        width: (bits & 0x3fff) + 1,
        height: ((bits >> 14) & 0x3fff) + 1,
      };
    }
    case "VP8X":
      return {
        width: buf.readUIntLE(24, 3) + 1,
        height: buf.readUIntLE(27, 3) + 1,
      };
    default:
      return null;
  }
}

// Walks the segments up to the frame header. A camera stores a turned photo
// with the width and height of its sensor; Exif orientation 5 to 8 turns it.
function jpegDimensions(buf: Buffer): Dimensions | null {
  let turned = false;
  let at = 2;
  while (at + 9 <= buf.length && buf[at] === 0xff) {
    const marker = buf.readUInt8(at + 1);
    if (marker === 0xff) {
      at += 1;
      continue;
    }
    if (marker === 0x01 || (marker >= 0xd0 && marker <= 0xd9)) {
      at += 2;
      continue;
    }
    const end = at + 2 + buf.readUInt16BE(at + 2);
    if (marker === 0xe1) turned ||= exifTurns(buf.subarray(at + 4, end));
    // C4, C8 and CC are tables, not frame headers.
    if (
      marker >= 0xc0 &&
      marker <= 0xcf &&
      ![0xc4, 0xc8, 0xcc].includes(marker)
    ) {
      const height = buf.readUInt16BE(at + 5);
      const width = buf.readUInt16BE(at + 7);
      return turned ? { width: height, height: width } : { width, height };
    }
    at = end;
  }
  return null;
}

function exifTurns(segment: Buffer): boolean {
  const tiff = segment.subarray(6);
  if (segment.toString("latin1", 0, 4) !== "Exif" || tiff.length < 8) {
    return false;
  }
  const little = tiff.toString("latin1", 0, 2) === "II";
  const u16 = (at: number) =>
    little ? tiff.readUInt16LE(at) : tiff.readUInt16BE(at);
  const directory = little ? tiff.readUInt32LE(4) : tiff.readUInt32BE(4);
  if (directory + 2 > tiff.length) return false;
  for (let i = 0; i < u16(directory); i += 1) {
    const entry = directory + 2 + i * 12;
    if (entry + 12 > tiff.length) return false;
    if (u16(entry) === 0x0112) return u16(entry + 8) >= 5;
  }
  return false;
}
