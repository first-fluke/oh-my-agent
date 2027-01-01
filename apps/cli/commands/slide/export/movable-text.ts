/**
 * Separates a slide into a picture without its texts and the text boxes that
 * belong above it. A text whose box would not look like the slide stays in the
 * picture, so nothing appears twice and nothing vanishes.
 */

import type { Page } from "puppeteer-core";
import { screenshotSlide } from "../browser.js";
import {
  type BoxFont,
  fontName,
  isTooFaint,
  layoutText,
  resolveText,
  type TextBox,
} from "./text-boxes.js";
import {
  type SlideTexts,
  TEXT_IN_PAGE_FN,
  type TextComparison,
} from "./text-in-page.js";

/** More changed pixels than this where no text is: the slide itself changed. */
const MAX_ELSEWHERE = 200;

export interface SeparatedSlide {
  /** PNG as base64. */
  picture: string;
  boxes: TextBox[];
  /** How many texts stayed in the picture. */
  pictured: number;
}

const call = (page: Page, name: string, ...args: unknown[]) =>
  page.evaluate(
    `window.__omaTexts.${name}(${args.map((arg) => JSON.stringify(arg)).join(",")})`,
  );

/** Ask the browser which fonts it used, because a font list only names wishes. */
async function fontsOf(
  page: Page,
  wanted: SlideTexts["fonts"],
): Promise<BoxFont[]> {
  const client = await page.createCDPSession();
  try {
    await client.send("DOM.enable");
    await client.send("CSS.enable");
    const { root } = await client.send("DOM.getDocument");
    const { nodeIds } = await client.send("DOM.querySelectorAll", {
      nodeId: root.nodeId,
      selector: "[data-oma-font]",
    });
    const names: string[] = [];
    for (const [i, nodeId] of nodeIds.entries()) {
      const { fonts } = await client.send("CSS.getPlatformFontsForNode", {
        nodeId,
      });
      const used = fonts.sort((a, b) => b.glyphCount - a.glyphCount)[0];
      names.push(fontName(used, wanted[i]?.webFamilies ?? []));
    }
    const heights = (await call(
      page,
      "metrics",
      names.map((name) => `100px ${JSON.stringify(name)}`),
    )) as Omit<BoxFont, "name">[];
    return heights.map((height, i) => ({ name: names[i] ?? "", ...height }));
  } finally {
    await client.detach();
  }
}

/** `slide` is the picture of the whole slide. */
export async function separateSlide(
  page: Page,
  slide: string,
): Promise<SeparatedSlide> {
  await page.evaluate(TEXT_IN_PAGE_FN);
  const {
    texts,
    pictured,
    fonts: wanted,
  } = (await call(page, "collect")) as SlideTexts;
  const fonts = await fontsOf(page, wanted);

  let moving = texts;
  let stayed = pictured;
  while (moving.length > 0) {
    const ids = moving.map((text) => text.id);
    await call(page, "show", ids, false);
    const picture = await screenshotSlide(page);
    await call(page, "show", ids, true);
    const boxes = await screenshotSlide(page);
    const { verdicts, backgrounds, elsewhere } = (await call(
      page,
      "compare",
      [slide, picture, boxes],
      ids,
    )) as TextComparison;

    const same = moving.filter(
      (text, i) =>
        verdicts[i] === "same" && !isTooFaint(text, backgrounds[i] ?? []),
    );
    if (same.length === moving.length) {
      if (elsewhere > MAX_ELSEWHERE) {
        stayed += moving.length;
        break;
      }
      return {
        picture,
        boxes: moving.map((text, i) =>
          layoutText(resolveText(text, fonts, backgrounds[i] ?? [])),
        ),
        pictured: stayed,
      };
    }
    // The picture changes with every text that goes back, so look again.
    const hidden = verdicts.filter((verdict) => verdict === "hidden").length;
    stayed += moving.length - same.length - hidden;
    moving = same;
  }
  return { picture: slide, boxes: [], pictured: stayed };
}
