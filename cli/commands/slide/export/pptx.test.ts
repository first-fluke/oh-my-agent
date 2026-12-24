import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import JSZip from "jszip";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { findChromeExecutable } from "../../../io/chrome.js";
import { runSlidePptx } from "./pptx.js";

const SLIDE = `<!DOCTYPE html>
<html lang="en"><head><style>
  body { margin: 0; font: 40px/1.4 Arial, sans-serif; color: #111; }
  p { position: absolute; margin: 0; left: 100px; white-space: nowrap; }
  @keyframes enter { from { opacity: 0; transform: translateY(40px); } }
</style></head><body>
<p style="top:40px;animation:enter 5s both">Plain with a <a href="https://example.com/">link</a></p>
<p style="top:140px;width:400px;white-space:normal">Text that is long enough for a second line</p>
<p style="top:300px;transform:rotate(-8deg)">Rotated</p>
<p style="top:400px;width:90px;overflow:hidden">Clipped at the edge</p>
<p style="top:500px">Covered in part</p>
<div style="position:absolute;top:490px;left:180px;width:90px;height:70px;background:#fc0"></div>
<p style="top:600px;background:linear-gradient(90deg,red,blue);background-clip:text;color:transparent">Gradient</p>
<p style="top:700px;text-shadow:3px 3px 0 #0ff">Shadow</p>
<p style="top:800px;visibility:hidden">Invisible</p>
<svg style="position:absolute;top:900px;left:100px" width="400" height="80"><text y="40">Drawing</text></svg>
</body></html>`;

describe.skipIf(!findChromeExecutable())("oma slide export pptx", () => {
  let dir: string;
  let printed: string[];

  beforeEach(() => {
    dir = mkdtempSync(join(tmpdir(), "oma-pptx-"));
    writeFileSync(join(dir, "slide-01.html"), SLIDE);
    writeFileSync(
      join(dir, "meta.json"),
      JSON.stringify({ title: "Deck", order: ["slide-01.html"] }),
    );
    printed = [];
    vi.spyOn(console, "log").mockImplementation((text) => {
      printed.push(String(text));
    });
  });

  afterEach(() => {
    vi.restoreAllMocks();
    rmSync(dir, { recursive: true, force: true });
  });

  async function exportDeck(picturesOnly: boolean) {
    const out = join(dir, "deck.pptx");
    const code = await runSlidePptx({ dir, out, picturesOnly });
    const zip = await JSZip.loadAsync(readFileSync(out));
    const read = (path: string) => zip.file(path)?.async("string");
    const xml = (await read("ppt/slides/slide1.xml")) ?? "";
    return {
      code,
      pictures: xml.match(/<p:pic>/g)?.length,
      texts: [...xml.matchAll(/<p:sp>.*?<\/p:sp>/gs)].map(([shape]) =>
        [...shape.matchAll(/<a:t>(.*?)<\/a:t>|<a:br>/g)]
          .map(([, text]) => text ?? "\n")
          .join(""),
      ),
      rels: await read("ppt/slides/_rels/slide1.xml.rels"),
    };
  }

  it("moves only the texts that look the same as a text box", async () => {
    const { code, pictures, texts, rels } = await exportDeck(false);
    expect(code).toBe(0);
    expect(pictures).toBe(1);
    expect(texts).toHaveLength(2);
    expect(texts[0]).toBe("Plain with a link");
    expect(texts[1]).toMatch(/\n/);
    expect(texts[1]?.replace(/\n/g, " ")).toBe(
      "Text that is long enough for a second line",
    );
    expect(rels).toContain('Target="https://example.com/"');
    expect(printed.join("\n")).toContain(
      "2 text(s) can be edited, 6 stayed in the picture.",
    );
  }, 60_000);

  it("leaves every text in the picture with --pictures-only", async () => {
    const { code, pictures, texts } = await exportDeck(true);
    expect(code).toBe(0);
    expect(pictures).toBe(1);
    expect(texts).toEqual([]);
  }, 60_000);
});
