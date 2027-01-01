import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import os from "node:os";
import path from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { GenerateInput } from "../types.js";
import {
  AntigravityProvider,
  buildEditInstruction,
  buildInstruction,
  classifyAgyError,
  classifyReplyKeyword,
  sniffImageFormat,
} from "./antigravity.js";
import { runCapture } from "./codex.js";

vi.mock("./codex.js", () => ({
  runCapture: vi.fn(),
}));

const JPEG = [0xff, 0xd8, 0xff, 0xe0, 0x00, 0x10];
const SESSION = "19e6c2c5-0f9c-4941-8684-0c224e6c5c77";

/** Saves a picture as agy does: in the folder that it keeps for a session. */
function agySaves(root: string, name: string, session = SESSION): string {
  const dir = path.join(root, "brain", session);
  mkdirSync(dir, { recursive: true });
  const file = path.join(dir, name);
  writeFileSync(file, Buffer.from([...JPEG, ...Buffer.from(name)]));
  return file;
}

/** What `runCapture` returns for an agy turn: its reply and the driver's log. */
function agyTurn(reply: string, ...log: string[]) {
  return {
    code: 0,
    stdout: `${reply}\n`,
    stderr: [`session ${SESSION}`, ...log]
      .map((line) => `[agy-acp] ${line}\n`)
      .join(""),
  };
}

const DENIED = "denied permission for cp a.jpg b.jpg (restricted launch)";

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
  it("asks for one line per picture, with the path that the tool saved", () => {
    const out = buildInstruction({
      prompt: "a red apple",
      size: "1024x1024",
      quality: "auto",
      n: 2,
      refPaths: [],
    });
    expect(out).toContain("2 distinct images");
    expect(out).toContain("reply with 2 lines");
    expect(out).toContain("SAVED:<absolute path>");
  });

  it("supports native image-generator routing with legacy tool fallback", () => {
    const out = buildInstruction({
      prompt: "a red apple",
      size: "1024x1024",
      quality: "auto",
      n: 1,
      refPaths: [],
    });
    expect(out).toContain("image-generator");
    expect(out).toContain("otherwise use the `generate_image` tool");
    expect(out).toContain("Wait for all image generation to finish");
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
      refPaths: [],
    });
    expect(out).toContain("one image");
    expect(out).not.toContain("distinct images");
  });

  // Every one of these needs a permission, and a refused one ends the turn.
  it("keeps agy from commands and from moving the pictures", () => {
    const rule =
      /do not copy, move, rename, or convert it, and do not run commands/;
    expect(
      buildInstruction({
        prompt: "x",
        size: "auto",
        quality: "auto",
        n: 1,
        refPaths: [],
      }),
    ).toMatch(rule);
    expect(buildEditInstruction("/tmp/cup.png", "blue")).toMatch(rule);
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
  it("takes no 429 inside a session id for a rate limit", () => {
    expect(
      classifyAgyError({
        code: 1,
        stdout: "",
        stderr: "[agy-acp] session 19e6c429-0f9c-4941-8684-0c224e6c5c77\n",
      }).kind,
    ).toBe("other");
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

  function generate(input: Partial<GenerateInput> = {}) {
    return new AntigravityProvider().generate({
      prompt: "a red apple",
      size: "auto",
      quality: "auto",
      n: 1,
      outDir: tmp,
      runShortid: "abc123",
      signal: new AbortController().signal,
      ...input,
    });
  }

  it("throws timeout error when runCapture times out", async () => {
    vi.mocked(runCapture).mockResolvedValue({
      code: 124,
      stdout: "",
      stderr: "",
      timedOut: true,
    });
    await expect(generate()).rejects.toMatchObject({ kind: "timeout" });
  });

  it("throws classified error when runCapture fails with non-zero code", async () => {
    vi.mocked(runCapture).mockResolvedValue({
      code: 1,
      stdout: "",
      stderr: "Sign in required to continue",
    });
    await expect(generate()).rejects.toMatchObject({ kind: "auth-required" });
  });

  it("throws classified reply keyword error if stdout contains NO_IMAGE_TOOL", async () => {
    vi.mocked(runCapture).mockResolvedValue({
      code: 0,
      stdout: "NO_IMAGE_TOOL\n",
      stderr: "",
    });
    await expect(generate()).rejects.toMatchObject({ kind: "not-installed" });
  });

  it("takes the pictures that the reply names, in its order", async () => {
    const saved = ["second_2.jpg", "first_1.jpg"].map((name) =>
      agySaves(tmp, name),
    );
    vi.mocked(runCapture).mockResolvedValue(
      agyTurn(
        `Generating image...\n\nSAVED:${saved[0]}\nSAVED: \`${saved[1]}\``,
      ),
    );

    const results = await generate({ n: 2 });

    // Filename must not embed a fictional model name; only vendor + runShortid.
    expect(results.map((r) => path.basename(r.filePath))).toEqual([
      "antigravity-abc123-1.jpg",
      "antigravity-abc123-2.jpg",
    ]);
    expect(results.map((r) => readFileSync(r.filePath))).toEqual(
      saved.map((file) => readFileSync(file)),
    );
    expect(results[0]).toMatchObject({
      vendor: "antigravity",
      model: "agy-internal",
      mime: "image/jpeg",
    });
  });

  it("replaces no file of the output folder", async () => {
    const mine = path.join(tmp, "antigravity-abc123.jpg");
    writeFileSync(mine, "mine");
    vi.mocked(runCapture).mockResolvedValue(
      agyTurn(`SAVED:${agySaves(tmp, "apple_1.jpg")}`),
    );

    const [result] = await generate();

    expect(result?.filePath).toBe(path.join(tmp, "antigravity-abc123-2.jpg"));
    expect(readFileSync(mine, "utf8")).toBe("mine");
  });

  // Another agy can be saving pictures at the same moment.
  it("takes no picture from the folder of another session", async () => {
    const foreign = agySaves(tmp, "apple_1.jpg", "another-session");
    vi.mocked(runCapture).mockResolvedValue(agyTurn(`SAVED:${foreign}`));

    await expect(generate()).rejects.toMatchObject({
      kind: "other",
      cause: { message: expect.stringContaining("0 of 1") },
    });
  });

  it("fails when the reply names fewer pictures than asked for", async () => {
    const saved = agySaves(tmp, "apple_1.jpg");
    const missing = path.join(path.dirname(saved), "apple_2.jpg");
    vi.mocked(runCapture).mockResolvedValue(
      agyTurn(`SAVED:${saved}\nSAVED:${saved}\nSAVED:${missing}`),
    );

    await expect(generate({ n: 2 })).rejects.toMatchObject({
      kind: "other",
      cause: { message: expect.stringContaining("1 of 2") },
    });
  });

  // agy ends the turn without a word once a request is denied.
  it.each([
    ["a turn that ends", {}],
    ["a turn that runs into the time limit", { code: 124, timedOut: true }],
  ])("names what agy asked for in vain, after %s", async (_when, end) => {
    vi.mocked(runCapture).mockResolvedValue({ ...agyTurn("", DENIED), ...end });

    await expect(generate()).rejects.toMatchObject({
      kind: "other",
      cause: { message: expect.stringContaining("cp a.jpg b.jpg") },
    });
  });

  it("generates when the session only exposes the image-generator route", async () => {
    const saved = agySaves(tmp, "robot_1.jpg");
    vi.mocked(runCapture).mockImplementation(async (_bin, args) =>
      agyTurn(
        args.at(-1)?.includes("image-generator")
          ? `SAVED:${saved}`
          : "NO_IMAGE_TOOL",
      ),
    );

    expect(await generate()).toHaveLength(1);
  });

  // agy runs over ACP through `oma agent:acp`; the agy argv follows the
  // binary. Regression for 21141241: `-p` is a value flag, so it must sit
  // immediately before the instruction and never lead the agy argv.
  it("starts agy without approvals, in a folder with copies of the references", async () => {
    const reference = path.join(tmp, "cup.jpg");
    writeFileSync(reference, Buffer.from(JPEG));
    let argv: readonly string[] = [];
    let cwd = "";
    let seen: string[] = [];
    vi.mocked(runCapture).mockImplementation(
      async (_bin, args, _signal, _timeoutMs, options) => {
        argv = args;
        cwd = options?.cwd ?? "";
        seen = readdirSync(cwd);
        return agyTurn(`SAVED:${agySaves(tmp, "apple_1.jpg")}`);
      },
    );

    await generate({
      referenceImages: [{ path: reference, mime: "image/jpeg" }],
    });

    expect(argv.slice(argv.indexOf("agent:acp") + 1)).toEqual([
      "agy",
      "--mode",
      "default",
      "--add-dir",
      cwd,
      "-p",
      expect.stringContaining("a red apple"),
    ]);
    expect(seen).toEqual(["ref-0.jpg"]);
    expect(argv.at(-1)).toContain(path.join(cwd, "ref-0.jpg"));
    expect(existsSync(cwd)).toBe(false);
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
    const saved = agySaves(tmp, "cup_blue_1.jpg");
    let argv: readonly string[] = [];
    vi.mocked(runCapture).mockImplementation(async (_bin, args) => {
      argv = args;
      return agyTurn(`SAVED:${saved}`);
    });

    const result = await new AntigravityProvider().edit(input());

    expect(result).toMatchObject({
      filePath: realpathSync.native(saved),
      mime: "image/jpeg",
      vendor: "antigravity",
    });
    expect(argv.slice(argv.indexOf("agent:acp") + 1, -1)).toEqual([
      "agy",
      "--mode",
      "default",
      "--add-dir",
      tmp,
      "-p",
    ]);
    expect(argv.at(-1)).toContain("ImagePaths");
    expect(argv.at(-1)).toContain(input().picture.path);
    expect(argv.at(-1)).toContain("The change: make the cup blue");
  });

  it("fails when agy saves no picture", async () => {
    vi.mocked(runCapture).mockResolvedValue(agyTurn("done"));
    await expect(new AntigravityProvider().edit(input())).rejects.toMatchObject(
      { kind: "other" },
    );
  });

  it("names what agy asked for in vain", async () => {
    vi.mocked(runCapture).mockResolvedValue(agyTurn("", DENIED));
    await expect(new AntigravityProvider().edit(input())).rejects.toMatchObject(
      { cause: { message: expect.stringContaining("cp a.jpg b.jpg") } },
    );
  });
});
