/**
 * export/pptx.ts — oma slide export pptx --dir --out
 *
 * [EXPERIMENTAL] Rasterizes each slide at 1920×1080 and places the PNG
 * full-bleed on a 13.333in × 7.5in slide via pptxgenjs. Gradients, custom
 * fonts and CSS effects survive; the text is not selectable.
 *
 * Exit codes: 0 ok · 1 error (incl. timeouts) · 4 invalid-input
 */

import { statSync } from "node:fs";
import color from "picocolors";
import { rasterizeSlides } from "../browser.js";
import { FRAME_H_PX, FRAME_W_PX } from "../validate/constants.js";
import { outputPath, resolveWorkspace } from "../workspace.js";

export async function runSlidePptx(opts: {
  dir: string;
  out?: string;
}): Promise<number> {
  const ws = resolveWorkspace(opts.dir);
  const outPath = outputPath(ws.dir, opts.out, "deck.pptx");
  const total = ws.meta.order.length;

  // Optional dependency, only needed here.
  const pptxgenjs = await import("pptxgenjs").catch(() => null);
  if (!pptxgenjs) {
    console.error(
      color.red("pptxgenjs not installed. Run: bun add --optional pptxgenjs"),
    );
    return 1;
  }

  console.log(
    color.bold(
      `[EXPERIMENTAL] Exporting PPTX (raster-backed) — ${total} slide(s) → ${outPath}`,
    ),
  );
  console.log(
    color.dim(
      "  Each slide becomes one 1920×1080 image: gradients and fonts are kept, text is not selectable.",
    ),
  );

  const pptx = new pptxgenjs.default();
  pptx.defineLayout({ name: "LAYOUT_WIDE", width: 13.333, height: 7.5 });
  pptx.layout = "LAYOUT_WIDE";

  const { written, failed } = await rasterizeSlides(
    ws,
    { width: FRAME_W_PX, height: FRAME_H_PX, deviceScaleFactor: 1 },
    (png) => {
      const data = `data:image/png;base64,${Buffer.from(png).toString("base64")}`;
      pptx.addSlide().addImage({ data, x: 0, y: 0, w: "100%", h: "100%" });
      return "rasterized";
    },
  );
  if (written === 0) {
    console.error(
      color.red("No slides were rasterized — aborting PPTX write."),
    );
    return 1;
  }

  try {
    await pptx.writeFile({ fileName: outPath });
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
  return failed > 0 ? 1 : 0;
}
