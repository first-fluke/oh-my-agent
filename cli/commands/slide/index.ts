import type { Command } from "commander";
import color from "picocolors";
import { runSlideBundle } from "./bundle.js";
import { runSlideDoctor } from "./doctor.js";
import { runSlideEdit } from "./editor/server.js";
import { runSlidePdf } from "./export/pdf.js";
import { runSlidePng } from "./export/png.js";
import { runSlidePptx } from "./export/pptx.js";
import { runSlideFetchVideo } from "./fetch-video.js";
import { runSlideImportPptx } from "./import-pptx.js";
import { runStylesGet, runStylesList, runStylesPreview } from "./styles.js";
import { runSlideValidate } from "./validate.js";
import { runSlideViewer } from "./viewer.js";
import { InvalidInputError, runSlideNew } from "./workspace.js";

/** Run a subcommand and turn its result, or its error, into the exit code. */
function action<A extends unknown[]>(run: (...args: A) => Promise<number>) {
  return async (...args: A): Promise<void> => {
    try {
      process.exitCode = await run(...args);
    } catch (err) {
      console.error(color.red((err as Error).message));
      process.exitCode = err instanceof InvalidInputError ? err.exitCode : 1;
    }
  };
}

export function registerSlideCommand(program: Command): void {
  const slide = program
    .command("slide")
    .description(
      "HTML presentation toolkit — scaffold, validate, export, and edit 1920×1080 slide decks",
    )
    .alias("sl");

  // ── new ────────────────────────────────────────────────────────────────────
  slide
    .command("new")
    .description(
      "Scaffold a new slide working directory with starter HTML, assets/, and meta.json",
    )
    .option(
      "--dir <slug>",
      "Working directory name (default: my-deck)",
      "my-deck",
    )
    .option(
      "--force",
      "Renew the stage files of an existing deck (slides and meta.json are kept)",
    )
    .action(
      action((opts: { dir?: string; force?: boolean }) => runSlideNew(opts)),
    );

  // ── validate ───────────────────────────────────────────────────────────────
  slide
    .command("validate")
    .description(
      "Geometric quality gate — renders slides via puppeteer-core and checks overflow/overlap/font-size",
    )
    .requiredOption("--dir <path>", "Slide working directory")
    .option(
      "--format <fmt>",
      "Output format: json | concise (default: concise)",
      "concise",
    )
    .option(
      "--slide <file>",
      "Validate a single slide file (e.g. slide-01.html)",
    )
    .option(
      "--out <file>",
      "Write JSON report to file (only with --format json)",
    )
    .action(
      action(
        (opts: {
          dir: string;
          format?: string;
          slide?: string;
          out?: string;
        }) =>
          runSlideValidate({
            dir: opts.dir,
            format: opts.format === "json" ? "json" : "concise",
            slide: opts.slide,
            outFile: opts.out,
          }),
      ),
    );

  // ── viewer ─────────────────────────────────────────────────────────────────
  slide
    .command("viewer")
    .description(
      "Build viewer.html (deck-stage web component + speaker-notes panel, toggle with `n`)",
    )
    .requiredOption("--dir <path>", "Slide working directory")
    .action(action((opts: { dir: string }) => runSlideViewer(opts)));

  // ── bundle ─────────────────────────────────────────────────────────────────
  slide
    .command("bundle")
    .description(
      "Merge per-slide files into a single self-contained .html deliverable",
    )
    .requiredOption("--dir <path>", "Slide working directory")
    .option("--out <file>", "Output file (default: out/deck.html)")
    .option("--inline-fonts", "Inline font face declarations into the bundle")
    .action(
      action((opts: { dir: string; out?: string; inlineFonts?: boolean }) =>
        runSlideBundle(opts),
      ),
    );

  // ── pdf ────────────────────────────────────────────────────────────────────
  slide
    .command("pdf")
    .description("Export slides to PDF via puppeteer-core")
    .requiredOption("--dir <path>", "Slide working directory")
    .option("--out <file>", "Output PDF file (default: out/deck.pdf)")
    .option(
      "--mode <mode>",
      "Export mode: capture | print (currently identical pipelines; default: capture)",
      "capture",
    )
    .action(action((opts: { dir: string; out?: string }) => runSlidePdf(opts)));

  // ── png ────────────────────────────────────────────────────────────────────
  slide
    .command("png")
    .description("Export each slide as a PNG image via puppeteer-core")
    .requiredOption("--dir <path>", "Slide working directory")
    .option("--out-dir <dir>", "Output directory (default: out/png/)")
    .option(
      "--resolution <res>",
      "Resolution preset: 720p | 1080p | 1440p | 2160p | 4k (default: 1080p)",
      "1080p",
    )
    .action(
      action((opts: { dir: string; outDir?: string; resolution?: string }) =>
        runSlidePng(opts),
      ),
    );

  // ── pptx ───────────────────────────────────────────────────────────────────
  slide
    .command("pptx")
    .description(
      "[EXPERIMENTAL] Export to PPTX: text that can be edited above a picture of each slide",
    )
    .requiredOption("--dir <path>", "Slide working directory")
    .option("--out <file>", "Output PPTX file (default: out/deck.pptx)")
    .option("--pictures-only", "Leave all text in the pictures")
    .action(
      action((opts: { dir: string; out?: string; picturesOnly?: boolean }) =>
        runSlidePptx(opts),
      ),
    );

  // ── import-pptx ────────────────────────────────────────────────────────────
  slide
    .command("import-pptx <file>")
    .description(
      "Import a .pptx file into slide fragments via officeparser (bunx, best-effort)",
    )
    .option("--dir <path>", "Output working directory (default: ./<pptx-name>)")
    .action(
      action((file: string, opts: { dir?: string }) =>
        runSlideImportPptx({ file, dir: opts.dir }),
      ),
    );

  // ── fetch-video ────────────────────────────────────────────────────────────
  slide
    .command("fetch-video <url>")
    .description("Download video via yt-dlp into ./assets/ and print local ref")
    .option("--dir <path>", "Slide working directory")
    .option("--output-name <name>", "Override the output filename")
    .action(
      action((url: string, opts: { dir?: string; outputName?: string }) =>
        runSlideFetchVideo({ url, ...opts }),
      ),
    );

  // ── edit ───────────────────────────────────────────────────────────────────
  slide
    .command("edit")
    .description(
      "Open browser bbox editor (node:http server at 127.0.0.1, dispatches to oma agent runner)",
    )
    .requiredOption("--dir <path>", "Slide working directory")
    .option("--port <n>", "Port to bind (default: auto-probe from 3737)", "0")
    .action(
      action((opts: { dir: string; port?: string }) =>
        runSlideEdit({
          dir: opts.dir,
          port: Number.parseInt(opts.port ?? "0", 10),
        }),
      ),
    );

  // ── styles ─────────────────────────────────────────────────────────────────
  const styles = slide
    .command("styles")
    .description("Browse and fetch design style presets");

  styles
    .command("list")
    .description(
      "Print every style on one line: color scheme, mood, what it suits and what it does not",
    )
    .action(action(() => runStylesList()));

  styles
    .command("preview <slug>")
    .description("Print the colors and fonts of a style")
    .action(action((slug: string) => runStylesPreview(slug)));

  styles
    .command("get <slug>")
    .description(
      "Print one style: a vendored preset, or a bold template's design.md at its pinned commit (cached for offline use)",
    )
    .option("--refresh", "Force re-fetch ignoring local cache")
    .action(
      action((slug: string, opts: { refresh?: boolean }) =>
        runStylesGet({ slug, refresh: opts.refresh }),
      ),
    );

  // ── doctor ─────────────────────────────────────────────────────────────────
  slide
    .command("doctor")
    .description(
      "Probe required deps (chrome, puppeteer-core) and optional deps (yt-dlp, pptxgenjs)",
    )
    .action(action(() => runSlideDoctor()));
}
