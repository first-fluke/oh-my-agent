import { mkdtempSync, rmSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  AntigravityProvider,
  buildInstruction,
  classifyAgyError,
  classifyReplyKeyword,
  sniffImageFormat,
} from "./antigravity.js";
import { runCapture } from "./codex.js";

vi.mock("./codex.js", () => ({
  runCapture: vi.fn(),
}));

describe("sniffImageFormat", () => {
  it("detects JPEG from magic bytes", () => {
    const buf = Buffer.from([0xff, 0xd8, 0xff, 0xe0, 0x00, 0x10]);
    expect(sniffImageFormat(buf)).toEqual({ ext: "jpg", mime: "image/jpeg" });
  });

  it("detects PNG from magic bytes", () => {
    const buf = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
    expect(sniffImageFormat(buf)).toEqual({ ext: "png", mime: "image/png" });
  });

  it("detects WebP from RIFF...WEBP header", () => {
    const buf = Buffer.from([
      0x52, 0x49, 0x46, 0x46, 0x00, 0x00, 0x00, 0x00, 0x57, 0x45, 0x42, 0x50,
    ]);
    expect(sniffImageFormat(buf)).toEqual({ ext: "webp", mime: "image/webp" });
  });

  it("detects GIF89a", () => {
    const buf = Buffer.from([0x47, 0x49, 0x46, 0x38, 0x39, 0x61]);
    expect(sniffImageFormat(buf)).toEqual({ ext: "gif", mime: "image/gif" });
  });

  it("defaults to JPEG for unknown signatures (Gemini default)", () => {
    const buf = Buffer.from([0x00, 0x00, 0x00, 0x00]);
    expect(sniffImageFormat(buf)).toEqual({ ext: "jpg", mime: "image/jpeg" });
  });
});

describe("buildInstruction", () => {
  it("lists every target path the agent must write to", () => {
    const out = buildInstruction({
      prompt: "a red apple",
      size: "1024x1024",
      quality: "auto",
      n: 2,
      targets: ["/tmp/a/img-1.img", "/tmp/a/img-2.img"],
      refPaths: [],
    });
    expect(out).toContain("image[0] -> /tmp/a/img-1.img");
    expect(out).toContain("image[1] -> /tmp/a/img-2.img");
    expect(out).toContain("SAVED:/tmp/a/img-1.img");
    expect(out).toContain("SAVED:/tmp/a/img-2.img");
    expect(out).toContain("2 distinct images");
  });

  it("supports native image-generator routing with legacy tool fallback", () => {
    const out = buildInstruction({
      prompt: "a red apple",
      size: "1024x1024",
      quality: "auto",
      n: 1,
      targets: ["/tmp/a/img.img"],
      refPaths: [],
    });
    expect(out).toContain("image-generator");
    expect(out).toContain("otherwise use the `generate_image` tool");
    expect(out).toContain("Wait for all image generation to finish");
    expect(out).toContain("Preserve the original image bytes");
    expect(out).toContain(
      "If neither native image-generation route is available",
    );
    expect(out).not.toMatch(/preferred model/i);
    expect(out).not.toMatch(/nano-banana/i);
    expect(out).not.toMatch(/gemini-\d/i);
  });

  it("inlines reference image paths when provided", () => {
    const out = buildInstruction({
      prompt: "same otter, dramatic lighting",
      size: "auto",
      quality: "auto",
      n: 1,
      targets: ["/tmp/o.img"],
      refPaths: ["/tmp/refs/ref-0.jpg"],
    });
    expect(out).toContain("Reference images");
    expect(out).toContain("ref[0]: /tmp/refs/ref-0.jpg");
  });

  it("emits one-image phrasing for n=1", () => {
    const out = buildInstruction({
      prompt: "x",
      size: "auto",
      quality: "auto",
      n: 1,
      targets: ["/tmp/x.img"],
      refPaths: [],
    });
    expect(out).toContain("one image");
    expect(out).not.toContain("distinct images");
  });
});

describe("classifyReplyKeyword", () => {
  it("maps NO_IMAGE_TOOL to not-installed", () => {
    expect(classifyReplyKeyword("NO_IMAGE_TOOL")?.kind).toBe("not-installed");
  });
  it("maps CONTENT_POLICY_REFUSAL to safety-refused", () => {
    expect(classifyReplyKeyword("CONTENT_POLICY_REFUSAL: explicit")?.kind).toBe(
      "safety-refused",
    );
  });
  it("maps RATE_LIMITED to rate-limit", () => {
    expect(classifyReplyKeyword("RATE_LIMITED")?.kind).toBe("rate-limit");
  });
  it("maps AUTH_REQUIRED to auth-required", () => {
    expect(classifyReplyKeyword("AUTH_REQUIRED")?.kind).toBe("auth-required");
  });
  it("returns null for normal success replies", () => {
    expect(classifyReplyKeyword("SAVED:/tmp/x.jpg")).toBeNull();
  });
});

describe("classifyAgyError", () => {
  it("maps timedOut to timeout", () => {
    expect(
      classifyAgyError({ code: 124, stdout: "", stderr: "", timedOut: true })
        .kind,
    ).toBe("timeout");
  });
  it("maps auth-related stderr to auth-required", () => {
    expect(
      classifyAgyError({
        code: 1,
        stdout: "",
        stderr: "Sign in required to continue",
      }).kind,
    ).toBe("auth-required");
  });
  it("maps 429-style errors to rate-limit", () => {
    expect(
      classifyAgyError({
        code: 1,
        stdout: "HTTP 429 quota exceeded",
        stderr: "",
      }).kind,
    ).toBe("rate-limit");
  });
  it("maps content-policy errors to safety-refused", () => {
    expect(
      classifyAgyError({
        code: 1,
        stdout: "",
        stderr: "Request blocked by content policy",
      }).kind,
    ).toBe("safety-refused");
  });
  it("falls back to other for unknown failures", () => {
    expect(classifyAgyError({ code: 1, stdout: "boom", stderr: "" }).kind).toBe(
      "other",
    );
  });
});

describe("AntigravityProvider.health", () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("reports unhealthy when agy CLI is not installed", async () => {
    vi.mocked(runCapture).mockResolvedValue({
      code: 127,
      stdout: "",
      stderr: "command not found",
    });
    const p = new AntigravityProvider();
    const h = await p.health();
    if (h.ok) throw new Error("expected unhealthy");
    expect(h.reason).toBe("not-installed");
    expect(h.hint).toMatch(/agy/);
  });

  it("reports unhealthy when agy predates ACP background-subagent support", async () => {
    vi.mocked(runCapture).mockResolvedValue({
      code: 0,
      stdout: "1.5.9\n",
      stderr: "",
    });
    const h = await new AntigravityProvider().health();
    if (h.ok) throw new Error("expected unhealthy");
    expect(h.hint).toMatch(/agy update/);
  });

  it("reports healthy when agy CLI is installed and exposes no model list", async () => {
    vi.mocked(runCapture).mockResolvedValue({
      code: 0,
      stdout: "1.5.10\n",
      stderr: "",
    });
    const p = new AntigravityProvider();
    const h = await p.health();
    if (!h.ok) throw new Error(`expected healthy, got: ${h.hint}`);
    expect(h.supportedModels).toEqual([]);
    expect(h.detail).toContain("Antigravity CLI 1.5.10");
    expect(h.detail).toContain("agy");
  });
});

describe("AntigravityProvider.generate", () => {
  let tmp: string;

  beforeEach(() => {
    tmp = mkdtempSync(path.join(os.tmpdir(), "oma-agy-"));
  });

  afterEach(() => {
    rmSync(tmp, { recursive: true, force: true });
    vi.restoreAllMocks();
  });

  it("throws timeout error when runCapture times out", async () => {
    vi.mocked(runCapture).mockResolvedValue({
      code: 124,
      stdout: "",
      stderr: "",
      timedOut: true,
    });
    const p = new AntigravityProvider();
    await expect(
      p.generate({
        prompt: "test",
        size: "auto",
        quality: "auto",
        n: 1,
        outDir: tmp,
        signal: new AbortController().signal,
      }),
    ).rejects.toMatchObject({
      kind: "timeout",
    });
  });

  it("throws classified error when runCapture fails with non-zero code", async () => {
    vi.mocked(runCapture).mockResolvedValue({
      code: 1,
      stdout: "",
      stderr: "Sign in required to continue",
    });
    const p = new AntigravityProvider();
    await expect(
      p.generate({
        prompt: "test",
        size: "auto",
        quality: "auto",
        n: 1,
        outDir: tmp,
        signal: new AbortController().signal,
      }),
    ).rejects.toMatchObject({
      kind: "auth-required",
    });
  });

  it("throws classified reply keyword error if stdout contains NO_IMAGE_TOOL", async () => {
    vi.mocked(runCapture).mockResolvedValue({
      code: 0,
      stdout: "NO_IMAGE_TOOL\n",
      stderr: "",
    });
    const p = new AntigravityProvider();
    await expect(
      p.generate({
        prompt: "test",
        size: "auto",
        quality: "auto",
        n: 1,
        outDir: tmp,
        signal: new AbortController().signal,
      }),
    ).rejects.toMatchObject({
      kind: "not-installed",
    });
  });

  it("throws other error if output file is not written", async () => {
    vi.mocked(runCapture).mockResolvedValue({
      code: 0,
      stdout: "SAVED:/tmp/nonexistent.img\n",
      stderr: "",
    });
    const p = new AntigravityProvider();
    await expect(
      p.generate({
        prompt: "test",
        size: "auto",
        quality: "auto",
        n: 1,
        outDir: tmp,
        signal: new AbortController().signal,
      }),
    ).rejects.toMatchObject({
      kind: "other",
    });
  });

  it("creates the files and returns successful results on success", async () => {
    vi.mocked(runCapture).mockImplementation(async (_bin, args) => {
      const instruction = args[args.length - 1];
      if (typeof instruction === "string") {
        const matches = instruction.matchAll(/image\[\d+\]\s+->\s+(\S+)/g);
        for (const match of matches) {
          const filePath = match[1];
          if (filePath) {
            const fs = await import("node:fs/promises");
            const jpegMagic = Buffer.from([0xff, 0xd8, 0xff, 0xe0, 0x00, 0x10]);
            await fs.writeFile(filePath, jpegMagic);
          }
        }
      }
      return { code: 0, stdout: "SAVED", stderr: "" };
    });

    const p = new AntigravityProvider();
    const results = await p.generate({
      prompt: "test",
      size: "auto",
      quality: "auto",
      n: 2,
      outDir: tmp,
      signal: new AbortController().signal,
    });

    expect(results).toHaveLength(2);
    expect(results[0]?.vendor).toBe("antigravity");
    expect(results[0]?.model).toBe("agy-internal");
    expect(results[0]?.mime).toBe("image/jpeg");
    expect(results[0]?.filePath).toMatch(/\.jpg$/);
    // Filename must not embed a fictional model name; only vendor + runShortid.
    expect(results[0]?.filePath).not.toMatch(/gemini|nano-banana/);
    expect(results[1]?.vendor).toBe("antigravity");
    expect(results[1]?.model).toBe("agy-internal");
    expect(results[1]?.mime).toBe("image/jpeg");
    expect(results[1]?.filePath).toMatch(/\.jpg$/);
  });

  it("generates when the session only exposes the image-generator route", async () => {
    vi.mocked(runCapture).mockImplementation(async (_bin, args) => {
      const instruction = args[args.length - 1] ?? "";
      if (!instruction.includes("image-generator")) {
        return { code: 0, stdout: "NO_IMAGE_TOOL\n", stderr: "" };
      }
      const fs = await import("node:fs/promises");
      for (const match of instruction.matchAll(/image\[\d+\]\s+->\s+(\S+)/g)) {
        if (match[1]) {
          await fs.writeFile(
            match[1],
            Buffer.from([0xff, 0xd8, 0xff, 0xe0, 0x00, 0x10]),
          );
        }
      }
      return { code: 0, stdout: "SAVED", stderr: "" };
    });

    const results = await new AntigravityProvider().generate({
      prompt: "a robot with a blue umbrella",
      size: "auto",
      quality: "auto",
      n: 1,
      outDir: tmp,
      signal: new AbortController().signal,
    });

    expect(results).toHaveLength(1);
    expect(results[0]?.mime).toBe("image/jpeg");
    expect(results[0]?.filePath).toMatch(/\.jpg$/);
  });

  // agy runs over ACP through `oma agent:acp`; the agy argv follows the
  // binary. Regression for 21141241: `-p` is a value flag, so it must sit
  // immediately before the instruction and never lead the agy argv.
  it("runs agy through the ACP driver with -p immediately before the prompt", async () => {
    let captured: readonly string[] = [];
    vi.mocked(runCapture).mockImplementation(async (_bin, args) => {
      captured = args;
      const instruction = args[args.length - 1];
      if (typeof instruction === "string") {
        for (const m of instruction.matchAll(/image\[\d+\]\s+->\s+(\S+)/g)) {
          const filePath = m[1];
          if (filePath) {
            const fs = await import("node:fs/promises");
            await fs.writeFile(
              filePath,
              Buffer.from([0xff, 0xd8, 0xff, 0xe0, 0x00, 0x10]),
            );
          }
        }
      }
      return { code: 0, stdout: "SAVED", stderr: "" };
    });

    const p = new AntigravityProvider();
    await p.generate({
      prompt: "a red apple",
      size: "auto",
      quality: "auto",
      n: 1,
      outDir: tmp,
      signal: new AbortController().signal,
    });

    const driver = captured.indexOf("agent:acp");
    expect(driver).toBeGreaterThanOrEqual(0);
    const agyArgs = captured.slice(driver + 1);
    expect(agyArgs[0]).toBe("agy");
    expect(agyArgs[1]).toBe("--dangerously-skip-permissions");
    expect(agyArgs).not.toContain("--print-timeout");
    const pIndex = agyArgs.indexOf("-p");
    expect(pIndex).toBe(agyArgs.length - 2);
    expect(agyArgs[pIndex + 1]).toContain("a red apple");
  });
});

describe("AntigravityProvider.edit", () => {
  let tmp: string;

  beforeEach(() => {
    tmp = mkdtempSync(path.join(os.tmpdir(), "oma-agy-edit-"));
  });

  afterEach(() => {
    rmSync(tmp, { recursive: true, force: true });
    vi.restoreAllMocks();
  });

  function input() {
    return {
      picture: {
        path: path.join(tmp, "source.png"),
        mime: "image/png" as const,
      },
      instruction: "make the cup blue",
      workDir: tmp,
      signal: new AbortController().signal,
    };
  }

  it("passes the picture to the image tool and takes what agy saves", async () => {
    let argv: readonly string[] = [];
    vi.mocked(runCapture).mockImplementation(async (_bin, args) => {
      argv = args;
      const fs = await import("node:fs/promises");
      await fs.writeFile(
        path.join(tmp, "edited.img"),
        Buffer.from([0xff, 0xd8, 0xff, 0xe0, 0x00, 0x10]),
      );
      return { code: 0, stdout: "SAVED", stderr: "" };
    });

    const result = await new AntigravityProvider().edit(input());

    expect(result).toMatchObject({ mime: "image/jpeg", vendor: "antigravity" });
    expect(argv).toContain("--dangerously-skip-permissions");
    expect(argv[argv.indexOf("--add-dir") + 1]).toBe(tmp);
    expect(argv.at(-1)).toContain("ImagePaths");
    expect(argv.at(-1)).toContain(input().picture.path);
    expect(argv.at(-1)).toContain("The change: make the cup blue");
  });

  it("fails when agy saves no picture", async () => {
    vi.mocked(runCapture).mockResolvedValue({
      code: 0,
      stdout: "done",
      stderr: "",
    });
    await expect(new AntigravityProvider().edit(input())).rejects.toMatchObject(
      { kind: "other" },
    );
  });
});
