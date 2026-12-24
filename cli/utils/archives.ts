import { gunzipSync, inflateRawSync } from "node:zlib";

/** A file of an archive, by its path in it. */
export type PackedFile = [path: string, data: Buffer];

const TAR_BLOCK = 512;

/** The files of a `.tar.gz`, as npm packs them: no path is longer than 255. */
export function readTarGz(archive: Buffer): PackedFile[] {
  const tar = gunzipSync(archive);
  const field = (at: number, length: number) =>
    tar.toString("utf8", at, at + length).replace(/\0.*$/s, "");
  const files: PackedFile[] = [];
  // An empty block ends the archive.
  for (let at = 0; tar[at]; ) {
    const folder = field(at + 345, 155);
    const name = field(at, 100);
    const size = Number.parseInt(field(at + 124, 12), 8);
    const begin = at + TAR_BLOCK;
    if (field(at + 156, 1) === "0")
      files.push([
        folder ? `${folder}/${name}` : name,
        tar.subarray(begin, begin + size),
      ]);
    at = begin + Math.ceil(size / TAR_BLOCK) * TAR_BLOCK;
  }
  return files;
}

/** The files of a ZIP archive, which a Python wheel is, too. */
export function readZip(archive: Buffer): PackedFile[] {
  // The list of the files is at the end, and behind it says a last record where.
  const end = archive.lastIndexOf(Buffer.from("PK\x05\x06"));
  if (end < 0) throw new Error("this is no ZIP archive");
  const count = archive.readUInt16LE(end + 10);
  const files: PackedFile[] = [];
  for (let at = archive.readUInt32LE(end + 16); files.length < count; ) {
    const [name = 0, extra = 0, comment = 0] = [28, 30, 32].map((field) =>
      archive.readUInt16LE(at + field),
    );
    // In front of the data the name stands again, with an extra field of its own.
    const local = archive.readUInt32LE(at + 42);
    const begin =
      local +
      30 +
      archive.readUInt16LE(local + 26) +
      archive.readUInt16LE(local + 28);
    const data = archive.subarray(begin, begin + archive.readUInt32LE(at + 20));
    const isDeflated = archive.readUInt16LE(at + 10) === 8;
    files.push([
      archive.toString("utf8", at + 46, at + 46 + name),
      isDeflated ? inflateRawSync(data) : data,
    ]);
    at += 46 + name + extra + comment;
  }
  return files;
}
