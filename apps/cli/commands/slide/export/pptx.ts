/**
 * export/pptx.ts — oma slide export pptx --dir --out [--pictures-only]
 *
 * [EXPERIMENTAL] Each slide is a 1920×1080 picture on a 13.333in × 7.5in slide,
 * so gradients, fonts and CSS effects survive. Texts that look the same as a
 * text box leave the picture and lie above it, where they can be edited.
 *
 * Exit codes: 0 ok · 1 error (incl. timeouts) · 4 invalid-input
 */

import { statSync, writeFileSync } from "node:fs";
import type JSZip from "jszip";
import color from "picocolors";
import type { Page } from "puppeteer-core";
import { exportSlides, screenshotSlide } from "../browser.js";
import { FRAME_H_PX, FRAME_W_PX } from "../validate/constants.js";
import { outputPath, resolveWorkspace } from "../workspace.js";
import { type SeparatedSlide, separateSlide } from "./movable-text.js";
import { addTextBoxes, fontNames } from "./text-boxes.js";

/** Put the text boxes of each slide into the finished file. */
async function writeTextBoxes(
  zip: JSZip,
  slides: SeparatedSlide[],
): Promise<void> {
  for (const [i, { boxes }] of slides.entries()) {
    if (boxes.length === 0) continue;
    const slidePath = `ppt/slides/slide${i + 1}.xml`;
    const relsPath = `ppt/slides/_rels/slide${i + 1}.xml.rels`;
    const read = async (path: string) =>
      (await zip.file(path)?.async("string")) ?? "";
    const added = addTextBoxes(
      { slide: await read(slidePath), rels: await read(relsPath) },
      boxes,
    );
    zip.file(slidePath, added.slide);
    zip.file(relsPath, added.rels);
  }
}

/** The slide with its texts apart, or as one picture when that is not possible. */
async function readSlide(
  page: Page,
  picturesOnly: boolean,
): Promise<SeparatedSlide> {
  const picture = await screenshotSlide(page);
  const whole = { picture, boxes: [], pictured: 0 };
  if (picturesOnly) return whole;
  try {
    return await separateSlide(page, picture);
  } catch (err) {
    console.log(
      color.yellow(
        `  ! All texts of the next slide stay in the picture: ${(err as Error).message}`,
      ),
    );
    return whole;
  }
}

export async function runSlidePptx(opts: {
  dir: string;
  out?: string;
  picturesOnly?: boolean;
}): Promise<number> {
  const ws = resolveWorkspace(opts.dir);
  const outPath = outputPath(ws.dir, opts.out, "deck.pptx");
  const total = ws.meta.order.length;
  const picturesOnly = opts.picturesOnly ?? false;

  // Optional dependencies, only needed here.
  const [pptxgenjs, jszip] = await Promise.all([
    import("pptxgenjs").catch(() => null),
    import("jszip").catch(() => null),
  ]);
  if (!pptxgenjs || !jszip) {
    console.error(
      color.red(
        "pptxgenjs or jszip not installed. Run: bun add --optional pptxgenjs jszip",
      ),
    );
    return 1;
  }

  console.log(
    color.bold(
      `[EXPERIMENTAL] Exporting PPTX — ${total} slide(s) → ${outPath}`,
    ),
  );

  const slides: SeparatedSlide[] = [];
  const { written, failed } = await exportSlides(
    ws,
    { width: FRAME_W_PX, height: FRAME_H_PX, deviceScaleFactor: 1 },
    async (page) => {
      const slide = await readSlide(page, picturesOnly);
      slides.push(slide);
      return picturesOnly
        ? "picture"
        : `${slide.boxes.length} text(s) to edit, ${slide.pictured} in the picture`;
    },
  );
  if (written === 0) {
    console.error(
      color.red("No slides were rasterized — aborting PPTX write."),
    );
    return 1;
  }

  const pptx = new pptxgenjs.default();
  pptx.defineLayout({ name: "LAYOUT_WIDE", width: 13.333, height: 7.5 });
  pptx.layout = "LAYOUT_WIDE";
  for (const { picture } of slides) {
    const data = `data:image/png;base64,${picture}`;
    pptx.addSlide().addImage({ data, x: 0, y: 0, w: "100%", h: "100%" });
  }
  try {
    const file = await pptx.write({ outputType: "nodebuffer" });
    const zip = await jszip.default.loadAsync(file as Buffer);
    await writeTextBoxes(zip, slides);
    writeFileSync(
      outPath,
      await zip.generateAsync({ type: "nodebuffer", compression: "DEFLATE" }),
    );
  } catch (err) {
    console.error(color.red(`Failed to write PPTX: ${(err as Error).message}`));
    return 1;
  }

  if (failed > 0) {
    console.log(
      color.yellow(
        `\n${failed}/${total} slide(s) failed — partial PPTX written.`,
      ),
    );
  }
  const sizeKb = Math.round(statSync(outPath).size / 1024);
  console.log(
    color.green(
      `\n[EXPERIMENTAL] PPTX written: ${outPath} (${sizeKb} KB, ${written} slide(s))`,
    ),
  );
  if (!picturesOnly) {
    const boxes = slides.flatMap((slide) => slide.boxes);
    const pictured = slides.reduce((sum, slide) => sum + slide.pictured, 0);
    console.log(
      `  ${boxes.length} text(s) can be edited, ${pictured} stayed in the picture.`,
    );
    if (boxes.length > 0) {
      console.log(
        `  Fonts of these texts: ${fontNames(boxes).join(", ")}. Without them a computer shows another font, and lines can break elsewhere.`,
      );
    }
  }
  return failed > 0 ? 1 : 0;
}
