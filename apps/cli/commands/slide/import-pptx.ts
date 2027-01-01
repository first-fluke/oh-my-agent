/**
 * import-pptx.ts — oma slide import pptx <file.pptx> --workspace <dir>
 *
 * Best-effort .pptx → per-slide HTML scaffolds, in pure TypeScript.
 *
 * Parsing is delegated to the `officeparser` CLI (MIT, actively maintained),
 * run on demand via `bunx` — officeparser is intentionally NOT a declared
 * dependency, so its heavy transitive deps (pdfjs-dist, tesseract.js) are only
 * fetched + cached by bunx when a user actually imports a deck. Its default
 * output is the document tree as JSON. A `slide` node holds the text in reading
 * order (`heading`, `list` for one list item, `table`, `paragraph`) and the
 * speaker notes in `notes`; we map one slide node to one `slide-NN.html` in the
 * canonical DOM (.deck-viewport > .deck-stage > .slide).
 *
 * Security / robustness:
 *   - File size capped at 50 MB (statSync gate before parse).
 *   - officeparser parses OOXML with @xmldom/xmldom (no external-entity/DTD
 *     network fetches) — not vulnerable to classic XXE.
 *   - Input path validated against traversal before use.
 *
 * A file that cannot be read (no `bunx`, no network for the first download,
 * not a real .pptx) or that holds no slide text ends the command with 1, so a
 * script does not take a missing deck for a success.
 *
 * Output (best-effort / lossy — TEXT ONLY; layout, fonts, colors, images NOT preserved):
 *   - <dir>/slide-NN.html  (title → <h1>, lists → <ul>/<ol>, tables → <table>, other text → <p>)
 *   - <dir>/{viewport-base.css, deck-stage.js}  (copied from skill resources)
 *   - <dir>/meta.json  (order[] + per-slide speaker notes when present)
 * A slide number the file marks as one is left out.
 * A directory that already holds a deck (meta.json) is refused, not overwritten.
 *
 * Exit codes: 0 ok · 1 error · 4 invalid-input
 */

import { spawn } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { join, resolve } from "node:path";
import color from "picocolors";
import { EXTERNAL_PACKAGES } from "../../constants/external-sources.js";
import { configuredLanguage, resolveAssetsSourceDir } from "./workspace.js";

const MAX_PPTX_BYTES = 50 * 1024 * 1024; // 50 MB

// ─── officeparser via bunx (on-demand CLI, NOT a declared dependency) ────────

/** The version whose answer extractSlides() reads. */
const OFFICEPARSER = `officeparser@${EXTERNAL_PACKAGES.officeparser}`;

/** The part of an officeparser node that the import reads. */
export interface OfficeNode {
  type?: string;
  text?: string;
  /** Box of the shape on the slide: the same for all text of one shape. */
  bounds?: unknown;
  children?: OfficeNode[];
  notes?: OfficeNode[];
  metadata?: {
    slideNumber?: number;
    hidden?: boolean;
    listType?: string;
    /** `page` on the run that prints the slide number. */
    field?: string;
    indentation?: number;
    paragraphIndentation?: unknown;
    colSpan?: number;
    rowSpan?: number;
  };
}

export interface OfficeAst {
  content?: OfficeNode[];
}

interface ParseResult {
  ok: boolean;
  ast?: OfficeAst;
  error?: string;
  /** `bunx` itself could not be started. */
  noRunner?: boolean;
}

/**
 * Parse a .pptx by shelling out to the `officeparser` CLI via `bunx`. Its
 * default output is the full AST as JSON on stdout.
 */
function parsePptxViaCli(pptxPath: string): Promise<ParseResult> {
  return new Promise((res) => {
    const child = spawn("bunx", [OFFICEPARSER, pptxPath], {
      stdio: ["ignore", "pipe", "pipe"],
    });
    let stdout = "";
    let stderr = "";
    // Decoded by the stream: a chunk may end in the middle of a character.
    child.stdout.setEncoding("utf8").on("data", (chunk: string) => {
      stdout += chunk;
    });
    child.stderr.setEncoding("utf8").on("data", (chunk: string) => {
      stderr += chunk;
    });
    child.on("error", (err: NodeJS.ErrnoException) =>
      res({ ok: false, error: err.message, noRunner: err.code === "ENOENT" }),
    );
    child.on("close", (code) => {
      if (code !== 0) {
        res({ ok: false, error: stderr.trim() || `exit ${code}` });
        return;
      }
      try {
        res({ ok: true, ast: JSON.parse(stdout) as OfficeAst });
      } catch (e) {
        res({
          ok: false,
          error: `invalid JSON from officeparser: ${(e as Error).message}`,
        });
      }
    });
  });
}

// ─── Input validation ────────────────────────────────────────────────────────

function validatePptxPath(filePath: string): { ok: boolean; reason?: string } {
  if (!filePath?.trim()) {
    return { ok: false, reason: "File path is empty." };
  }
  if (filePath.includes("..") && !filePath.startsWith("/")) {
    return {
      ok: false,
      reason: `Path "${filePath}" contains traversal sequences.`,
    };
  }
  if (!/\.pptx$/i.test(filePath)) {
    return {
      ok: false,
      reason: `File "${filePath}" does not have a .pptx extension.`,
    };
  }
  return { ok: true };
}

// ─── AST → slides ─────────────────────────────────────────────────────────────

interface ExtractedSlide {
  /** Place in the .pptx, 1-based. */
  slideNumber: number;
  hidden: boolean;
  /** The slide's text as HTML elements, in document order. */
  blocks: string[];
  notes: string;
}

interface ListItem {
  html: string;
  ordered: boolean;
  level: number;
  shape: string;
}

/** Text at or below the given nodes, one line per paragraph. */
function linesOf(nodes: OfficeNode[] = []): string[] {
  return nodes
    .flatMap((node) =>
      node.text ? [node.text.trim()] : linesOf(node.children),
    )
    .filter(Boolean);
}

function escapeHtml(s: string): string {
  return s
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function toHtml(nodes: OfficeNode[] = []): string {
  return escapeHtml(linesOf(nodes).join("\n")).replace(/\s*\n\s*/g, "<br />");
}

/** Consecutive list items as (nested) lists. */
function listHtml(items: ListItem[]): string {
  const [first] = items;
  if (!first) return "";
  const tag = first.ordered ? "ol" : "ul";
  let html = "";
  let rest = items;
  while (rest[0] && rest[0].ordered === first.ordered) {
    const item = rest[0];
    const next = rest.findIndex((it, i) => i > 0 && it.level <= first.level);
    const end = next === -1 ? rest.length : next;
    html += `<li>${item.html}${listHtml(rest.slice(1, end))}</li>`;
    rest = rest.slice(end);
  }
  return `<${tag}>${html}</${tag}>${listHtml(rest)}`;
}

function tableHtml(table: OfficeNode): string {
  if (linesOf([table]).length === 0) return "";
  const span = (name: string, count = 1) =>
    count > 1 ? ` ${name}="${Number(count)}"` : "";
  const rows = (table.children ?? []).map((row) => {
    const cells = (row.children ?? []).map(
      // A cell's own text runs its paragraphs together.
      ({ children, metadata }) =>
        `<td${span("colspan", metadata?.colSpan)}${span("rowspan", metadata?.rowSpan)}>${toHtml(children)}</td>`,
    );
    return `<tr>${cells.join("")}</tr>`;
  });
  return `<table>${rows.join("")}</table>`;
}

/**
 * A slide number that the file marks as one, with no other text: it stands on
 * every slide. officeparser does not say which placeholder a shape is, so
 * footers and dates cannot be told from other text.
 */
function isSlideNumber(node: OfficeNode): boolean {
  const runs = (node.children ?? []).filter((run) => run.text?.trim());
  return runs.length > 0 && runs.every((run) => run.metadata?.field === "page");
}

/** Title, lists, tables and paragraphs of a slide, in document order. */
function collectBlocks(slide: OfficeNode): string[] {
  const blocks: string[] = [];
  let items: ListItem[] = [];
  const closeList = () => {
    if (items.length > 0) blocks.push(listHtml(items));
    items = [];
  };
  for (const node of slide.children ?? []) {
    if (isSlideNumber(node)) continue;
    const html = node.type === "table" ? tableHtml(node) : toHtml([node]);
    if (!html) continue;
    const shape = JSON.stringify(node.bounds);
    if (items.at(-1)?.shape !== shape) closeList();
    const last = items.at(-1);
    if (node.type === "list") {
      items.push({
        html,
        ordered: node.metadata?.listType === "ordered",
        level: node.metadata?.indentation ?? 0,
        shape,
      });
    } else if (last && node.metadata?.paragraphIndentation) {
      // officeparser cuts a list item in two at a line break.
      last.html += `<br />${html}`;
    } else {
      closeList();
      blocks.push(
        node.type === "table"
          ? html
          : node.type === "heading"
            ? `<h1>${html}</h1>`
            : `<p>${html}</p>`,
      );
    }
  }
  closeList();
  return blocks;
}

export function extractSlides(ast: OfficeAst): ExtractedSlide[] {
  return (ast.content ?? [])
    .filter((node) => node.type === "slide")
    .map((node, idx) => ({
      slideNumber: node.metadata?.slideNumber ?? idx + 1,
      hidden: node.metadata?.hidden === true,
      blocks: collectBlocks(node),
      notes: linesOf(node.notes).join("\n"),
    }));
}

// ─── HTML generation ────────────────────────────────────────────────────────

function buildSlideHtml(
  id: string,
  blocks: string[],
  language: string,
): string {
  return `<!doctype html>
<html lang="${language}">
<head>
  <meta charset="utf-8" />
  <link rel="stylesheet" href="./viewport-base.css" />
  <style>
    .slide {
      display: flex;
      flex-direction: column;
      justify-content: center;
      gap: 32px;
      padding: 96px;
      font-size: 40px;
      line-height: 1.4;
    }
    h1 { font-size: 96px; line-height: 1.1; }
    ul, ol { padding-left: 56px; }
    table { border-collapse: collapse; }
    td { padding: 16px 24px; border: 2px solid currentColor; }
  </style>
</head>
<body>
  <deck-stage>
    <div class="deck-viewport">
      <div class="deck-stage">
        <section class="slide" id="${id}">
${blocks.map((block) => `          ${block}`).join("\n")}
        </section>
      </div>
    </div>
  </deck-stage>
  <script src="./deck-stage.js"></script>
</body>
</html>
`;
}

function copyStageAssets(outDir: string): boolean {
  const assetsDir = resolveAssetsSourceDir();
  if (!assetsDir) return false;
  let copied = false;
  for (const file of ["viewport-base.css", "deck-stage.js"]) {
    const src = join(assetsDir, file);
    if (existsSync(src)) {
      copyFileSync(src, join(outDir, file));
      copied = true;
    }
  }
  return copied;
}

// ─── Main entry ───────────────────────────────────────────────────────────────

export interface ImportPptxOptions {
  file: string;
  dir?: string;
}

export async function runSlideImportPptx(
  opts: ImportPptxOptions,
): Promise<number> {
  const { file } = opts;

  const validation = validatePptxPath(file);
  if (!validation.ok) {
    console.error(color.red(`Invalid input: ${validation.reason}`));
    return 4;
  }

  const pptxPath = file.startsWith("/") ? file : resolve(process.cwd(), file);
  if (!existsSync(pptxPath)) {
    console.error(color.red(`PPTX file not found: "${pptxPath}"`));
    return 4;
  }

  const size = statSync(pptxPath).size;
  if (size > MAX_PPTX_BYTES) {
    console.error(
      color.red(
        `PPTX file is ${(size / 1024 / 1024).toFixed(1)} MB — exceeds the 50 MB import cap.`,
      ),
    );
    return 4;
  }

  // Resolve output dir (default: pptx filename stem)
  const outDir = opts.dir
    ? opts.dir.startsWith("/")
      ? opts.dir
      : resolve(process.cwd(), opts.dir)
    : resolve(
        process.cwd(),
        file.replace(/\.pptx$/i, "").replace(/.*[/\\]/, "") || "imported-deck",
      );

  if (existsSync(join(outDir, "meta.json"))) {
    console.error(
      color.red(
        `"${outDir}" already holds a deck. Import into another directory with --workspace.`,
      ),
    );
    return 4;
  }

  console.log(color.bold(`Importing PPTX: ${pptxPath}`));
  console.log(color.dim(`  Output directory: ${outDir}`));
  console.log(
    color.dim(
      "  Best-effort import: text extracted; layout/fonts/images NOT preserved.",
    ),
  );

  // Parse via the officeparser CLI (bunx, on demand — not a declared dep)
  const parsed = await parsePptxViaCli(pptxPath);
  if (!parsed.ok || !parsed.ast) {
    console.error(
      color.red(
        `\n  Could not read the .pptx via 'bunx ${OFFICEPARSER}': ${parsed.error ?? "unknown error"}`,
      ),
    );
    console.error(
      color.dim(
        parsed.noRunner
          ? "  Missing: `bunx`. Install Bun (https://bun.sh) and run the command again."
          : "  Check that the file opens in PowerPoint. The first run also needs network access, because bunx downloads officeparser then.",
      ),
    );
    console.error(color.red("  No slides were written."));
    return 1;
  }

  const slides = extractSlides(parsed.ast);
  if (slides.every(({ blocks, notes }) => blocks.length === 0 && !notes)) {
    console.error(
      color.red(
        "\n  No slide text extracted (deck may be image-only). Nothing written.",
      ),
    );
    return 1;
  }

  mkdirSync(outDir, { recursive: true });
  if (!copyStageAssets(outDir)) {
    console.warn(
      color.yellow(
        `  Stage assets not found — run \`oma slide create --output-dir "${outDir}" --force\` to add viewport-base.css / deck-stage.js.`,
      ),
    );
  }

  // officeparser does not say which language a .pptx is written in.
  const language = configuredLanguage();
  const order: string[] = [];
  const speakerNotes: Record<string, string> = {};
  slides.forEach(({ slideNumber, hidden, blocks, notes }, idx) => {
    const id = `slide-${String(idx + 1).padStart(2, "0")}`;
    const fileName = `${id}.html`;
    writeFileSync(
      join(outDir, fileName),
      buildSlideHtml(id, blocks, language),
      "utf8",
    );
    order.push(fileName);
    // speakerNotes contract: keyed by 0-based slide index as a string
    // ("0", "1", …) — deck-stage.js looks notes up by index, not filename.
    if (notes) speakerNotes[String(idx)] = notes;
    console.log(
      color.green(`  ✓ ${fileName}`) +
        color.dim(
          ` (${blocks.length} text block(s)${notes ? ", speaker notes" : ""})`,
        ),
    );
    if (blocks.length === 0) {
      console.warn(
        color.yellow(
          `    No text on slide ${slideNumber} of the .pptx: ${fileName} is empty (images and charts are not imported).`,
        ),
      );
    }
    if (hidden) {
      console.warn(
        color.yellow(
          `    Slide ${slideNumber} is hidden in the .pptx, but not in this deck.`,
        ),
      );
    }
  });

  const meta = {
    title: file.replace(/\.pptx$/i, "").replace(/.*[/\\]/, ""),
    order,
    style: "imported",
    // An imported deck is a reading-first document → canonical enum value "dense"
    density: "dense",
    speakerNotes,
  };
  writeFileSync(
    join(outDir, "meta.json"),
    `${JSON.stringify(meta, null, 2)}\n`,
    "utf8",
  );

  console.log(
    color.green(`\nImport complete: ${order.length} slide(s) → ${outDir}`),
  );
  console.log();
  console.log(color.bold("Next steps:"));
  console.log(`  1. Restyle the extracted slides (text-only, lossy import).`);
  console.log(
    `  2. Validate: ${color.cyan(`oma slide validate --workspace "${outDir}"`)}`,
  );
  console.log(
    `  3. Preview: ${color.cyan(`oma slide preview --workspace "${outDir}"`)}`,
  );
  return 0;
}
