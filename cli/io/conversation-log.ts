import { closeSync, openSync, readSync } from "node:fs";
import { StringDecoder } from "node:string_decoder";

/**
 * Primitives for reading vendor conversation logs, shared by `oma recap`,
 * `oma memory import` and `oma state trajectory`.
 */

export function parseTimestampMs(value: unknown): number {
  if (typeof value === "number" && Number.isFinite(value)) return value;
  if (typeof value !== "string") return 0;
  const parsed = Date.parse(value);
  return Number.isNaN(parsed) ? 0 : parsed;
}

/** Read in pieces: one string cannot hold a file of more than about 512 MB. */
function* readLinesSync(path: string, chunkBytes: number): Generator<string> {
  const fd = openSync(path, "r");
  try {
    const buffer = Buffer.alloc(chunkBytes);
    const decoder = new StringDecoder("utf8");
    let rest = "";
    for (;;) {
      const size = readSync(fd, buffer, 0, buffer.length, null);
      if (size === 0) break;
      const lines = (rest + decoder.write(buffer.subarray(0, size))).split(
        "\n",
      );
      rest = lines.pop() ?? "";
      yield* lines;
    }
    yield rest + decoder.end();
  } finally {
    closeSync(fd);
  }
}

/** A missing file has no rows; a file that cannot be read is named. */
export function readJsonlSync<T = unknown>(
  path: string,
  chunkBytes = 1 << 20,
): T[] {
  const rows: T[] = [];
  try {
    for (const line of readLinesSync(path, chunkBytes)) {
      if (!line.trim()) continue;
      try {
        rows.push(JSON.parse(line) as T);
      } catch {
        // skip malformed line
      }
    }
  } catch (error) {
    const { code, message } = error as NodeJS.ErrnoException;
    if (code !== "ENOENT" && code !== "ENOTDIR")
      console.warn(`[oma] Skipping ${path}: ${message}`);
    return [];
  }
  return rows;
}

/** The user's prompt inside a Cursor message, or null for injected context. */
export function extractUserPrompt(content: string): string | null {
  const match = content.match(/<user_query>\s*([\s\S]*?)\s*<\/user_query>/i);
  const raw = (match?.[1] ?? content).trim();
  if (!raw || raw.startsWith("<user_info>")) return null;
  return raw;
}
