/** A silent 8 kHz, 16-bit mono wav of `seconds`. */
export function silentWav(seconds: number): Buffer {
  const bytesPerSec = 16_000;
  const data = Buffer.alloc(seconds * bytesPerSec);
  const header = Buffer.alloc(44);
  header.write("RIFF", 0, "ascii");
  header.writeUInt32LE(36 + data.length, 4);
  header.write("WAVEfmt ", 8, "ascii");
  header.writeUInt32LE(16, 16);
  header.writeUInt16LE(1, 20); // PCM
  header.writeUInt16LE(1, 22); // mono
  header.writeUInt32LE(bytesPerSec / 2, 24);
  header.writeUInt32LE(bytesPerSec, 28);
  header.writeUInt16LE(2, 32);
  header.writeUInt16LE(16, 34);
  header.write("data", 36, "ascii");
  header.writeUInt32LE(data.length, 40);
  return Buffer.concat([header, data]);
}
