import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import os from "node:os";
import path from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("@cli/io/chrome", () => ({ findChromeExecutable: () => "chrome" }));
vi.mock("../internal/exec.js", () => ({
  resolveOmaInvocation: () => ({ bin: "oma", prefixArgs: [] }),
  runCapture: vi.fn(),
}));

import { runCapture } from "../internal/exec.js";
import { OmaSlideVisualProvider } from "./visual-slide.js";

describe("OmaSlideVisualProvider", () => {
  let runDir: string;

  beforeEach(() => {
    runDir = mkdtempSync(path.join(os.tmpdir(), "oma-slide-frame-"));
    // `oma slide export png`: a frame has the name of its slide file. Each deck
    // here holds one slide, which is named like the deck.
    vi.mocked(runCapture).mockImplementation(async (_bin, args) => {
      const [deck = "", outDir = ""] = ["--workspace", "--output-dir"].map(
        (option) => args[args.indexOf(option) + 1],
      );
      const slide = path.basename(deck);
      mkdirSync(outDir, { recursive: true });
      writeFileSync(path.join(outDir, `${slide}.png`), slide);
      return { code: 0, stdout: "", stderr: "" };
    });
  });
  afterEach(() => rmSync(runDir, { recursive: true, force: true }));

  async function frameOf(sceneId: string, slide: string) {
    const deck = path.join(runDir, "decks", slide);
    mkdirSync(deck, { recursive: true });
    const asset = await new OmaSlideVisualProvider().produce(
      {
        id: sceneId,
        durationSec: 5,
        narration: "",
        onScreenText: [],
        visual: { kind: "slide", ref: deck },
      },
      { runDir, seed: 1, aspect: "16:9", timeoutMs: 1000 },
    );
    return readFileSync(path.join(runDir, asset.path), "utf8");
  }

  // Regression: the frames of all decks went into one folder, and every scene
  // took the first of them.
  it("shows the slide of the scene's own deck", async () => {
    expect(await frameOf("scene-01", "slide-01")).toBe("slide-01");
    expect(await frameOf("scene-02", "slide-02")).toBe("slide-02");
  });
});
