/**
 * The one place that starts Chrome for validate, export and the editor.
 */

import { join } from "node:path";
import { pathToFileURL } from "node:url";
import color from "picocolors";
import type { Browser, Page, Viewport } from "puppeteer-core";
import { findChromeExecutable } from "../../io/chrome.js";
import { isAllowedFontUrl, isLocalUrl } from "./font-hosts.js";
import type { SlideWorkspace } from "./workspace.js";

const PAGE_LOAD_TIMEOUT_MS = 30_000;
const FONTS_READY_TIMEOUT_MS = 10_000;

export async function withBrowser<T>(
  run: (browser: Browser) => Promise<T>,
): Promise<T> {
  const executablePath = findChromeExecutable();
  if (!executablePath) {
    throw new Error(
      "Chrome/Chromium not found. Install a Chromium-based browser or set OMA_CHROME_PATH.",
    );
  }
  const { default: puppeteer } = await import("puppeteer-core");
  const browser = await puppeteer.launch({
    executablePath,
    headless: true,
    args: [
      "--disable-dev-shm-usage",
      "--no-sandbox",
      "--disable-setuid-sandbox",
    ],
  });
  try {
    return await run(browser);
  } finally {
    await browser.close();
  }
}

/**
 * Open a local HTML file. Requests to other hosts are blocked, except
 * allowlisted font CDNs, so slides are measured and exported with the chosen
 * typeface. `fontsLoaded` is false when fonts did not arrive in time.
 */
export async function openLocalPage(
  browser: Browser,
  path: string,
  viewport: Viewport,
): Promise<{ page: Page; fontsLoaded: boolean }> {
  const page = await browser.newPage();
  await page.setViewport(viewport);
  await page.setRequestInterception(true);
  page.on("request", (req) => {
    const allowed = isLocalUrl(req.url()) || isAllowedFontUrl(req.url());
    (allowed ? req.continue() : req.abort()).catch(() => {});
  });
  await page.goto(pathToFileURL(path).href, {
    waitUntil: "networkidle0",
    timeout: PAGE_LOAD_TIMEOUT_MS,
  });
  const fontsLoaded = await awaitFontsReady(page, FONTS_READY_TIMEOUT_MS);
  await page.evaluate(SETTLE_FN);
  return { page, fontsLoaded };
}

/**
 * Bring the page to rest: entrances and the crossfade between slides at their
 * end, endless animations and videos stopped. Without it a slide is measured
 * and exported in the middle of its entrance, half transparent.
 */
const SETTLE_FN = `(function() {
  document.getAnimations().forEach(function (animation) {
    try {
      animation.finish();
    } catch (e) {
      animation.pause();
    }
  });
  document.querySelectorAll('video').forEach(function (video) {
    try {
      video.pause();
      if (video.currentTime === 0) video.load();
    } catch (e) {}
  });
})()`;

/**
 * Await document.fonts.ready with a timeout guard. Returns true when fonts
 * loaded, false on timeout (callers proceed with fallback-font metrics).
 *
 * page.evaluate("document.fonts.ready") returns the FontFaceSet promise and
 * puppeteer awaits it (page.waitForFunction would NOT — a promise is always
 * truthy). The race timer is cleared in `finally`: an uncleared setTimeout
 * keeps the event loop alive after the last page closes, so the CLI would
 * hang up to the timeout after printing its final output.
 */
export async function awaitFontsReady(
  page: { evaluate(script: string): Promise<unknown> },
  timeoutMs: number,
): Promise<boolean> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    await Promise.race([
      page.evaluate("document.fonts.ready"),
      new Promise<never>((_, reject) => {
        timer = setTimeout(
          () => reject(new Error("fonts.ready timeout")),
          timeoutMs,
        );
      }),
    ]);
    return true;
  } catch {
    return false;
  } finally {
    clearTimeout(timer);
  }
}

/** The slide as PNG (base64). */
export async function screenshotSlide(page: Page): Promise<string> {
  // Clip to the CSS viewport; deviceScaleFactor multiplies the pixels.
  const { width, height } = page.viewport() as Viewport;
  const clip = { x: 0, y: 0, width, height };
  return page.screenshot({ type: "png", encoding: "base64", clip });
}

/**
 * Open every slide in turn. `save` stores what it needs of the page and
 * returns the label to print. A slide that fails is reported and does not stop
 * the others.
 */
export async function exportSlides(
  { dir, meta }: SlideWorkspace,
  viewport: Viewport,
  save: (page: Page, slideFile: string) => Promise<string>,
): Promise<{ written: number; failed: number }> {
  let written = 0;
  await withBrowser(async (browser) => {
    for (const slideFile of meta.order) {
      try {
        const { page } = await openLocalPage(
          browser,
          join(dir, slideFile),
          viewport,
        );
        const label = await save(page, slideFile);
        await page.close();
        console.log(color.green(`  ✓ ${slideFile} → ${label}`));
        written++;
      } catch (err) {
        console.error(color.red(`  ✗ ${slideFile}: ${(err as Error).message}`));
      }
    }
  });
  return { written, failed: meta.order.length - written };
}
