/**
 * export/pdf.ts — oma slide export pdf --dir --out [--mode capture|print]
 *
 * Opens viewer.html and prints it once at the 1920×1080 design size. The
 * @media print CSS in viewport-base.css puts each .slide on its own page.
 * `--mode` is still accepted, but both values have always done the same.
 */

import { writeFileSync } from "node:fs";
import { join } from "node:path";
import color from "picocolors";
import { openLocalPage, withBrowser } from "../browser.js";
import { FRAME_H_PX, FRAME_W_PX } from "../validate/constants.js";
import { runSlideViewer } from "../viewer.js";
import { outputPath, resolveWorkspace } from "../workspace.js";

export async function runSlidePdf(opts: {
  dir: string;
  out?: string;
}): Promise<number> {
  const { dir, meta } = resolveWorkspace(opts.dir);
  const outPath = outputPath(dir, opts.out, "deck.pdf");

  console.log(color.dim("  Building viewer.html…"));
  const viewerCode = await runSlideViewer({ dir: opts.dir });
  if (viewerCode !== 0) {
    console.error(color.red("Failed to build viewer.html for PDF export."));
    return viewerCode;
  }

  console.log(
    color.bold(`Exporting PDF — ${meta.order.length} slide(s) → ${outPath}`),
  );
  const pdf = await withBrowser(async (browser) => {
    const { page } = await openLocalPage(browser, join(dir, "viewer.html"), {
      width: FRAME_W_PX,
      height: FRAME_H_PX,
    });
    // deck-stage.js scales the stage with an inline transform, which only its
    // `beforeprint` handler clears. page.pdf() does not dispatch that event, so
    // without this line every page is cropped.
    await page.evaluate("window.dispatchEvent(new Event('beforeprint'))");
    // Do not set `landscape`: with an explicit size it rotates the page.
    return page.pdf({
      printBackground: true,
      width: `${FRAME_W_PX}px`,
      height: `${FRAME_H_PX}px`,
      margin: { top: "0", right: "0", bottom: "0", left: "0" },
    });
  });
  writeFileSync(outPath, pdf);

  const sizeKb = Math.round(pdf.length / 1024);
  console.log(color.green(`PDF written: ${outPath} (${sizeKb} KB)`));
  return 0;
}
