import { createHash } from "node:crypto";

/** Full SHA-256 hex digest of string or binary content. */
export function sha256Hex(
  value: string | Buffer,
  encoding?: BufferEncoding,
): string {
  const hash = createHash("sha256");
  if (typeof value === "string") {
    hash.update(value, encoding ?? "utf-8");
  } else {
    hash.update(value);
  }
  return hash.digest("hex");
}

/** First 16 hex chars of SHA-256 over JSON-serialized value (stable for plain objects/arrays). */
export function shortHash(value: unknown): string {
  return createHash("sha256")
    .update(JSON.stringify(value))
    .digest("hex")
    .slice(0, 16);
}

/**
 * Cursor stores chat DBs under `~/.cursor/chats/{md5(workspacePath)}/`.
 * Must match Cursor's on-disk layout (MD5, not SHA-256).
 */
export function cursorWorkspaceChatHash(workspacePath: string): string {
  return createHash("md5").update(workspacePath).digest("hex");
}

/** Convert CRLF and lone CR line endings to LF. */
export function normalizeLineEndings(text: string): string {
  return text.replace(/\r\n?/g, "\n");
}

/**
 * SHA-256 over line-ending-normalized content, so the same file checked out
 * with LF (macOS/Linux) or CRLF (Windows `core.autocrlf=true`) hashes the
 * same. Buffers round-trip through latin1, which maps bytes 1:1, so non-text
 * bytes are preserved and only CR/LF bytes are rewritten.
 */
export function normalizedContentSha256(content: string | Buffer): string {
  if (typeof content === "string")
    return sha256Hex(normalizeLineEndings(content));
  return sha256Hex(
    Buffer.from(normalizeLineEndings(content.toString("latin1")), "latin1"),
  );
}

/**
 * Whether `content` matches a recorded ownership hash. Accepts the
 * normalized hash written by current versions and the raw-bytes hash written
 * by older versions (which may have hashed a CRLF working tree).
 */
export function contentMatchesHash(
  content: string | Buffer,
  storedHash: string,
): boolean {
  return (
    normalizedContentSha256(content) === storedHash ||
    sha256Hex(content) === storedHash
  );
}
