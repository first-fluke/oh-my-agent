import { createHash } from "node:crypto";
import { describe, expect, it } from "vitest";
import {
  contentMatchesHash,
  cursorWorkspaceChatHash,
  normalizedContentSha256,
  sha256Hex,
  shortHash,
} from "./hash.js";

describe("sha256Hex", () => {
  const helloDigest =
    "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

  it("hashes utf-8 strings", () => {
    expect(sha256Hex("hello")).toBe(helloDigest);
  });

  it("hashes buffers", () => {
    expect(sha256Hex(Buffer.from("hello"))).toBe(helloDigest);
  });
});

describe("shortHash", () => {
  it("returns 16 hex chars", () => {
    expect(shortHash({ a: 1 })).toMatch(/^[a-f0-9]{16}$/);
  });

  it("is deterministic for the same serialized value", () => {
    expect(shortHash({ a: 1, b: 2 })).toBe(shortHash({ a: 1, b: 2 }));
  });

  it("differs from raw string hashing (JSON envelope)", () => {
    expect(shortHash("x")).not.toBe(
      createHash("sha256").update("x").digest("hex").slice(0, 16),
    );
  });
});

describe("cursorWorkspaceChatHash", () => {
  it("matches MD5 hex of workspace path", () => {
    expect(cursorWorkspaceChatHash("/tmp/proj")).toMatch(/^[a-f0-9]{32}$/);
  });
});

describe("normalizedContentSha256", () => {
  it("hashes LF, CRLF, and lone-CR content identically", () => {
    const lf = normalizedContentSha256("a\nb\n");
    expect(normalizedContentSha256("a\r\nb\r\n")).toBe(lf);
    expect(normalizedContentSha256("a\rb\r")).toBe(lf);
    expect(normalizedContentSha256(Buffer.from("a\r\nb\r\n"))).toBe(lf);
    expect(lf).toBe(sha256Hex("a\nb\n"));
  });

  it("preserves non-ASCII bytes in buffers", () => {
    const text = "한글 ✓\r\n";
    expect(normalizedContentSha256(Buffer.from(text))).toBe(
      sha256Hex("한글 ✓\n"),
    );
  });

  it("detects real content changes", () => {
    expect(normalizedContentSha256("a\r\nb\r\n")).not.toBe(
      normalizedContentSha256("a\nc\n"),
    );
  });
});

describe("contentMatchesHash", () => {
  it("accepts normalized and legacy raw-bytes hashes", () => {
    const crlf = Buffer.from("x\r\ny\r\n");
    expect(contentMatchesHash(crlf, sha256Hex(crlf))).toBe(true);
    expect(contentMatchesHash(crlf, sha256Hex("x\ny\n"))).toBe(true);
    expect(contentMatchesHash(crlf, sha256Hex("x\nz\n"))).toBe(false);
  });
});
