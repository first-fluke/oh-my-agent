import {
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import os from "node:os";
import path from "node:path";
import { Command } from "commander";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { differences, runEdit } from "./edit.js";
import { registerImageCommand } from "./index.js";
import type { EditInput, VendorError, VendorProvider } from "./types.js";

const state = vi.hoisted(() => ({
  vendors: [] as unknown[],
  checked: [] as string[],
  edits: [] as { vendor: string; input: unknown }[],
}));
vi.mock("./registry.js", () => ({
  defaultRegistry: () => ({ list: () => state.vendors }),
}));

/** The header of a PNG of that size. */
function png(width: number, height: number): Buffer {
  const buf = Buffer.alloc(24);
  buf.write("\x89PNG\r\n\x1a\n", "latin1");
  buf.write("IHDR", 12, "latin1");
  buf.writeUInt32BE(width, 16);
  buf.writeUInt32BE(height, 20);
  return buf;
}

/** Stands in for a vendor that edits, fails at it, or cannot do it. */
function vendor(
  name: string,
  does: "edits" | "cannot" | VendorError = "edits",
): VendorProvider {
  const edit = async (input: EditInput) => {
    state.edits.push({ vendor: name, input });
    if (typeof does !== "string") throw does;
    const filePath = path.join(input.workDir, "edited.png");
    writeFileSync(filePath, png(1536, 1024));
    return {
      vendor: name,
      model: "",
      strategy: "test",
      strategyAttempts: [],
      filePath,
      mime: "image/png" as const,
      durationMs: 1,
    };
  };
  return {
    name,
    capabilities: { maxReferences: 1, size: "hint", models: [] },
    billing: "test",
    health: async () => {
      state.checked.push(name);
      return { ok: true, supportedModels: [] };
    },
    generate: async () => [],
    ...(does !== "cannot" && { edit }),
  };
}

describe("oma image edit", () => {
  let dir: string;
  let picture: string;

  beforeEach(() => {
    dir = mkdtempSync(path.join(os.tmpdir(), "oma-image-edit-test-"));
    picture = path.join(dir, "cup.png");
    writeFileSync(picture, png(1200, 800));
    state.checked = [];
    state.edits = [];
    vi.stubEnv("OMA_IMAGE_DEFAULT_VENDOR", "");
    vi.stubEnv("OMA_IMAGE_DEFAULT_OUT", path.join(dir, "out"));
    vi.spyOn(console, "log").mockImplementation(() => {});
    vi.spyOn(console, "error").mockImplementation(() => {});
  });

  afterEach(() => {
    vi.unstubAllEnvs();
    vi.restoreAllMocks();
    rmSync(dir, { recursive: true, force: true });
  });

  function printed() {
    return JSON.parse(String(vi.mocked(console.log).mock.lastCall?.[0]));
  }

  function refusal(): string {
    return String(vi.mocked(console.error).mock.lastCall?.[0]);
  }

  async function edit(
    vendors: VendorProvider[],
    opts: Record<string, unknown> = {},
  ): Promise<number> {
    state.vendors = vendors;
    return runEdit({
      picture,
      instruction: "make the cup blue",
      opts: {
        vendor: "auto",
        out: path.join(dir, "out"),
        allowExternalOut: true,
        format: "json",
        ...opts,
      },
    });
  }

  it("refuses a vendor that cannot edit before anything is asked or spent", async () => {
    const exitCode = await edit([vendor("a", "cannot"), vendor("b")], {
      vendor: "a",
    });
    expect(exitCode).toBe(4);
    expect(refusal()).toContain("a cannot edit a picture. Use --vendor b.");
    expect(state.checked).toEqual([]);
    expect(state.edits).toEqual([]);
  });

  it.each(["all", "nope"])("refuses --vendor %s", async (name) => {
    expect(await edit([vendor("a"), vendor("b")], { vendor: name })).toBe(4);
    expect(state.edits).toEqual([]);
  });

  it("refuses a file that is not a picture", async () => {
    writeFileSync(picture, "a text");
    expect(await edit([vendor("a")])).toBe(4);
    expect(state.checked).toEqual([]);
  });

  it("saves the result under a new name and leaves the original as it was", async () => {
    const original = readFileSync(picture);
    expect(await edit([vendor("a", "cannot"), vendor("b")])).toBe(0);
    expect(printed().result.path).toBe(path.join(dir, "out", "cup-edit.png"));
    expect(await edit([vendor("b")])).toBe(0);
    expect(printed().result.path).toBe(path.join(dir, "out", "cup-edit-2.png"));
    expect(readFileSync(picture)).toEqual(original);
    expect(readdirSync(path.join(dir, "out")).sort()).toEqual([
      "cup-edit-2.png",
      "cup-edit.png",
      "manifest-2.json",
      "manifest.json",
    ]);
  });

  it("replaces no file that is already there", async () => {
    const taken = path.join(dir, "cup-edit.png");
    writeFileSync(taken, "mine");
    expect(await edit([vendor("a")], { out: dir })).toBe(0);
    expect(printed().result.path).toBe(path.join(dir, "cup-edit-2.png"));
    expect(readFileSync(taken, "utf8")).toBe("mine");
  });

  it("leaves a manifest.json that is there and writes the next one", async () => {
    const taken = path.join(dir, "manifest.json");
    writeFileSync(taken, "of the app");
    expect(await edit([vendor("a")], { out: dir })).toBe(0);
    expect(readFileSync(taken, "utf8")).toBe("of the app");
    expect(printed().manifestPath).toBe(path.join(dir, "manifest-2.json"));
  });

  it("gives the vendor a copy of the picture, not the original", async () => {
    await edit([vendor("a")]);
    const input = state.edits[0]?.input as EditInput;
    expect(input.instruction).toBe("make the cup blue");
    expect(path.dirname(input.picture.path)).toBe(input.workDir);
    expect(input.picture.path).not.toBe(picture);
  });

  it("says the size of the result and what differs from the original", async () => {
    await edit([vendor("a")]);
    expect(printed()).toMatchObject({
      source: { path: picture, width: 1200, height: 800, mime: "image/png" },
      result: { width: 1536, height: 1024, mime: "image/png" },
      differences: ["size changed: 1200x800 to 1536x1024"],
    });
    const manifest = JSON.parse(
      readFileSync(printed().manifestPath as string, "utf8"),
    );
    expect(manifest.source_image).toBe(picture);
  });

  it("goes on to the next vendor when one fails, not when it refuses", async () => {
    await edit([vendor("a", { kind: "other" }), vendor("b")]);
    expect(state.edits.map((e) => e.vendor)).toEqual(["a", "b"]);
    state.edits = [];
    const refused: VendorError = { kind: "safety-refused", message: "no" };
    expect(await edit([vendor("a", refused), vendor("b")])).toBe(2);
    expect(state.edits.map((e) => e.vendor)).toEqual(["a"]);
  });

  it("takes the words after the picture as one instruction", async () => {
    state.vendors = [vendor("a")];
    const program = new Command();
    registerImageCommand(program);
    await program.parseAsync(
      ["image", "edit", picture, "make", "it", "blue", "--allow-external-out"],
      { from: "user" },
    );
    expect(state.edits[0]?.input).toMatchObject({
      instruction: "make it blue",
    });
  });
});

describe("differences", () => {
  const facts = (width: number, height: number, mime = "image/png") => ({
    size: { width, height },
    mime,
  });

  it("is empty for a result of the same size and format", () => {
    expect(differences(facts(800, 600), facts(800, 600))).toEqual([]);
  });

  it("tells a change of shape and of format apart from a change of size", () => {
    expect(
      differences(facts(800, 600), facts(1024, 1024, "image/jpeg")),
    ).toEqual([
      "size changed: 800x600 to 1024x1024",
      "aspect ratio changed: parts may be stretched, cut or added",
      "format changed: PNG to JPEG",
    ]);
  });
});
