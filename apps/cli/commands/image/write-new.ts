import { writeFile } from "node:fs/promises";
import path from "node:path";

/**
 * Writes `<stem>.<ext>` in `dir`, or the next free `<stem>-2.<ext>`,
 * `<stem>-3.<ext>` and so on, and returns the path written. A file that is
 * already there is never replaced.
 */
export async function writeNew(
  dir: string,
  stem: string,
  ext: string,
  data: string | Buffer,
): Promise<string> {
  for (let n = 1; ; n += 1) {
    const suffix = n > 1 ? `-${n}` : "";
    const file = path.join(dir, `${stem}${suffix}.${ext}`);
    try {
      await writeFile(file, data, { flag: "wx" });
      return file;
    } catch (err) {
      if ((err as NodeJS.ErrnoException).code !== "EEXIST") throw err;
    }
  }
}
