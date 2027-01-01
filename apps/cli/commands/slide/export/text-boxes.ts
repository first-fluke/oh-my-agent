/**
 * Turns the measured texts of a slide into text boxes of a presentation
 * (DrawingML). Measures come in CSS pixels of the 1920×1080 slide.
 */

import type {
  Background,
  SlideText,
  TextLine,
  TextRun,
  TextStyle,
} from "./text-in-page.js";

/** 1920 px are 13.333 in, so 1 px is half a point. */
const EMU_PER_PX = 6350;
const CENTIPOINTS_PER_PX = 50;

/**
 * Room for a receiver whose font is wider than the one on the slide. A single
 * line does not break in PowerPoint, but some viewers break it at the edge of
 * its box.
 */
const ROOM = 0.1;
const SINGLE_LINE_ROOM = 0.3;
const MIN_ROOM_PX = 8;
/** How far a mixed colour may be from the transparent one, of 255. */
const MAX_COLOR_ERROR = 24;
/** Text that is less opaque than this is meant to be hardly seen. */
const FAINT_ALPHA = 0.5;
/** Edges and lines that differ by less count as equal. */
const TOLERANCE_PX = 2;

/** A font as the presentation names it, with its height for a size of 1. */
export interface BoxFont {
  name: string;
  ascent: number;
  descent: number;
}

export interface BoxStyle extends Omit<TextStyle, "font" | "eastAsianFont"> {
  font: BoxFont;
  eastAsianFont: BoxFont;
}

export type BoxRun = Omit<TextRun, "style"> & { style: BoxStyle };
export type BoxLine = Omit<TextLine, "runs"> & { runs: BoxRun[] };
export type BoxText = Omit<SlideText, "lines"> & { lines: BoxLine[] };

export interface BoxParagraph {
  /** Distance of the lines from the left edge of the box. */
  indent: number;
  /** Fixed height of each line; null takes the height of the font. */
  lineHeight: number | null;
  spaceBefore: number;
  lines: BoxRun[][];
}

export interface TextBox {
  left: number;
  top: number;
  width: number;
  height: number;
  /** False: a line that gets longer grows out of the box and does not break. */
  wraps: boolean;
  align: SlideText["align"];
  lang: string;
  paragraphs: BoxParagraph[];
}

/** The name under which a presentation finds the font that Chrome used. */
export function fontName(
  used: { familyName: string; isCustomFont: boolean } | undefined,
  webFamilies: string[],
): string {
  const plain = (name: string) => name.toLowerCase().replace(/[\s_-]/g, "");
  if (!used || used.isCustomFont) {
    // A web font file often names one weight ("Space Grotesk Light").
    const name = plain(used?.familyName ?? "");
    return (
      webFamilies.find((family) => name.startsWith(plain(family))) ??
      webFamilies[0] ??
      used?.familyName ??
      "Arial"
    );
  }
  // Names with a dot belong to the system and cannot be chosen anywhere.
  return used.familyName.startsWith(".") ? "Arial" : used.familyName;
}

/** The colour that a transparent text gives on a background. */
function mix(color: string, alpha: number, background: number[]): string {
  return background
    .map((under, i) => {
      const over = Number.parseInt(color.slice(i * 2, i * 2 + 2), 16);
      const channel = Math.round(over * alpha + under * (1 - alpha));
      return channel.toString(16).padStart(2, "0").toUpperCase();
    })
    .join("");
}

/**
 * Whether one colour can stand for each transparent one. A text answers as a
 * whole, or its runs would differ in a viewer that ignores transparency.
 */
function mixes(text: SlideText, backgrounds: Background[][]): boolean {
  return text.lines.every((line, l) =>
    line.runs.every(({ style }, r) => {
      const spread = backgrounds[l]?.[r]?.spread ?? Number.POSITIVE_INFINITY;
      return style.alpha === 1 || (1 - style.alpha) * spread <= MAX_COLOR_ERROR;
    }),
  );
}

/**
 * Some viewers draw transparent text as solid (Quick Look on macOS does). A
 * faint number above a photo would stand out there, so it has to stay in the
 * picture.
 */
export function isTooFaint(
  text: SlideText,
  backgrounds: Background[][],
): boolean {
  const faint = text.lines.some((line) =>
    line.runs.some((run) => run.style.alpha < FAINT_ALPHA),
  );
  return faint && !mixes(text, backgrounds);
}

/**
 * A text with its fonts and with the colours that it has in the presentation:
 * where the background is plain enough, the colour that a transparent one gives
 * there.
 */
export function resolveText(
  text: SlideText,
  fonts: BoxFont[],
  backgrounds: Background[][],
): BoxText {
  const fallback: BoxFont = { name: "Arial", ascent: 0.91, descent: 0.21 };
  const mixed = mixes(text, backgrounds);
  const resolve = (style: TextStyle, background?: Background): BoxStyle => {
    const { alpha, underlineColor } = style;
    const font = fonts[style.font] ?? fallback;
    const resolved = {
      ...style,
      font,
      eastAsianFont: fonts[style.eastAsianFont] ?? font,
    };
    if (!mixed || alpha === 1 || !background) return resolved;
    return {
      ...resolved,
      alpha: 1,
      color: mix(style.color, alpha, background.color),
      underlineColor:
        underlineColor && mix(underlineColor, alpha, background.color),
    };
  };
  return {
    ...text,
    lines: text.lines.map((line, l) => ({
      ...line,
      runs: line.runs.map((run, r) => ({
        ...run,
        style: resolve(run.style, backgrounds[l]?.[r]),
      })),
    })),
  };
}

const sizeOf = (runs: BoxRun[]): number =>
  Math.max(...runs.map((run) => run.style.size));

function heightOf(line: BoxLine): { ascent: number; descent: number } {
  const over = (measure: "ascent" | "descent") =>
    Math.max(
      ...line.runs.flatMap(({ style }) =>
        [style.font, style.eastAsianFont].map(
          (font) => font[measure] * style.size,
        ),
      ),
    );
  return { ascent: over("ascent"), descent: over("descent") };
}

function alignmentOf({ align, lines }: BoxText): SlideText["align"] {
  const edge = (line: BoxLine) =>
    align === "right" ? line.right : (line.left + line.right) / 2;
  const edges = lines.map(edge);
  const straight = Math.max(...edges) - Math.min(...edges) <= TOLERANCE_PX;
  return straight ? align : "left";
}

/**
 * The width of the box: that of the element on the slide when the text leaves
 * room in it, so that an edited text breaks where it would on the slide.
 */
function widthOf(text: BoxText, align: SlideText["align"]) {
  const left = Math.min(...text.lines.map((line) => line.left));
  const right = Math.max(...text.lines.map((line) => line.right));
  const width = right - left;
  const single = text.lines.length === 1;
  const room = Math.max(
    MIN_ROOM_PX,
    width * (single ? SINGLE_LINE_ROOM : ROOM),
  );
  const { container } = text;
  const free = {
    left: right - container.left,
    center: Math.min(
      2 * (container.right - (left + right) / 2),
      2 * ((left + right) / 2 - container.left),
    ),
    right: container.right - left,
  };
  const available =
    align === "left" ? free.right : align === "right" ? free.left : free.center;
  const wraps = !single || available >= width + room;
  const full = Math.max(available, width + room);
  const start = {
    left,
    center: (left + right - full) / 2,
    right: right - full,
  };
  return { left: start[align], width: full, wraps };
}

interface Row {
  line: BoxLine;
  size: number;
  indent: number;
  /** Distance to the line above, when that has the same size. */
  step: number | null;
}

/** Lines of one size, one distance and one left edge. */
interface Block {
  rows: [Row, ...Row[]];
  height: number;
  /** Middle of the first line. */
  middle: number;
  /** False when the slide does not tell the height of the lines. */
  known: boolean;
}

const topOf = (block: Block): number => block.middle - block.height / 2;
const bottomOf = (block: Block): number =>
  topOf(block) + block.height * block.rows.length;

function blocksOf(lines: BoxLine[], left: number | null): Block[] {
  const rows = lines.map((line, i): Row => {
    const above = lines[i - 1];
    const size = sizeOf(line.runs);
    const indent = left === null ? 0 : line.left - left;
    return {
      line,
      size,
      indent: indent > TOLERANCE_PX ? indent : 0,
      step:
        above && sizeOf(above.runs) === size
          ? line.baseline - above.baseline
          : null,
    };
  });
  const usualStep = (size: number) =>
    Math.min(
      ...rows.flatMap((row) =>
        row.size === size && row.step !== null ? [row.step] : [],
      ),
    );

  const groups: Block["rows"][] = [];
  for (const row of rows) {
    const group = groups.at(-1);
    const continues =
      group?.[0].indent === row.indent &&
      row.step !== null &&
      row.step <= usualStep(row.size) + TOLERANCE_PX;
    if (group && continues) group.push(row);
    else groups.push([row]);
  }

  return groups.map((rows) => {
    const [{ line, size }] = rows;
    const { ascent, descent } = heightOf(line);
    const step = usualStep(size);
    const known = Number.isFinite(step);
    const inner = rows.slice(1).map((row) => row.step ?? step);
    const mean = inner.reduce((sum, one) => sum + one, 0) / inner.length;
    return {
      rows,
      height: inner.length > 0 ? mean : known ? step : ascent + descent,
      middle: line.baseline + (descent - ascent) / 2,
      known,
    };
  });
}

function paragraphsOf(
  lines: BoxLine[],
  left: number | null,
): { top: number; height: number; paragraphs: BoxParagraph[] } {
  const blocks = blocksOf(lines, left);
  // A line of unknown height gives way where it touches its neighbour.
  blocks.forEach((block, i) => {
    const above = blocks[i - 1];
    const overlap = above ? bottomOf(above) - topOf(block) : 0;
    const yields = [block, above].find((one) => one && !one.known);
    if (overlap > 0 && yields) {
      yields.height = Math.max(1, yields.height - 2 * overlap);
    }
  });
  const paragraphs = blocks.map((block, i): BoxParagraph => {
    const above = blocks[i - 1];
    return {
      indent: block.rows[0].indent,
      lineHeight: lines.length > 1 ? block.height : null,
      spaceBefore: above ? Math.max(0, topOf(block) - bottomOf(above)) : 0,
      lines: block.rows.map((row) => row.line.runs),
    };
  });
  const top = Math.min(...blocks.map(topOf));
  return { top, height: Math.max(...blocks.map(bottomOf)) - top, paragraphs };
}

export function layoutText(text: BoxText): TextBox {
  const align = alignmentOf(text);
  const width = widthOf(text, align);
  const lines = paragraphsOf(text.lines, align === "left" ? width.left : null);
  return { ...width, ...lines, align, lang: text.lang };
}

const escapeXml = (value: string): string =>
  value
    // biome-ignore lint/suspicious/noControlCharactersInRegex: XML forbids them.
    .replace(/[\u0000-\u0008\u000b\u000c\u000e-\u001f\ufffe\uffff]/g, "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");

const emu = (px: number): number => Math.round(px * EMU_PER_PX);
const centipoints = (px: number): number => Math.round(px * CENTIPOINTS_PER_PX);

/** Small raised or lowered characters; a shift that only centres does not count. */
function scriptOf(run: BoxRun, size: number): "super" | "sub" | null {
  if (run.raise > size * 0.15) return "super";
  return run.raise < size * -0.08 ? "sub" : null;
}

/**
 * Text boxes as shapes for the end of a slide, and the links that they use.
 * `linkId` returns the relationship of an address.
 */
export function textBoxXml(
  box: TextBox,
  id: number,
  linkId: (href: string) => string,
): string {
  const lang = escapeXml(box.lang);

  const runXml = (run: BoxRun, lineSize: number): string => {
    const { style } = run;
    const script = scriptOf(run, lineSize);
    const fill = (color: string, alpha: number) =>
      `<a:solidFill><a:srgbClr val="${color}">${alpha < 1 ? `<a:alpha val="${Math.round(alpha * 100_000)}"/>` : ""}</a:srgbClr></a:solidFill>`;
    const attributes = [
      `lang="${lang}"`,
      // A presentation makes raised and lowered characters smaller by itself.
      `sz="${centipoints(script ? lineSize : style.size)}"`,
      style.bold ? 'b="1"' : "",
      style.italic ? 'i="1"' : "",
      style.underline ? 'u="sng"' : "",
      style.strike ? 'strike="sngStrike"' : "",
      script ? `baseline="${script === "super" ? 30_000 : -25_000}"` : "",
      centipoints(run.spacing) ? `spc="${centipoints(run.spacing)}"` : "",
    ];
    // PowerPoint 2019 and later keep the colour of a link with `hlinkClr`.
    const link = style.href
      ? `<a:hlinkClick r:id="${linkId(style.href)}"><a:extLst><a:ext uri="{A12FA001-AC4F-418D-AE19-62706E023703}"><ahyp:hlinkClr xmlns:ahyp="http://schemas.microsoft.com/office/drawing/2018/hyperlinkcolor" val="tx"/></a:ext></a:extLst></a:hlinkClick>`
      : "";
    const latin = escapeXml(style.font.name);
    const eastAsian = escapeXml(style.eastAsianFont.name);
    return [
      `<a:r><a:rPr ${attributes.filter(Boolean).join(" ")}>`,
      fill(style.color, style.alpha),
      style.underlineColor
        ? `<a:uFill>${fill(style.underlineColor, style.alpha)}</a:uFill>`
        : "",
      `<a:latin typeface="${latin}"/><a:ea typeface="${eastAsian}"/><a:cs typeface="${latin}"/>`,
      link,
      `</a:rPr><a:t>${escapeXml(run.text)}</a:t></a:r>`,
    ].join("");
  };

  const paragraphXml = (paragraph: BoxParagraph): string => {
    const algn = { left: "l", center: "ctr", right: "r" }[box.align];
    const points = (name: string, px: number) =>
      `<a:${name}><a:spcPts val="${centipoints(px)}"/></a:${name}>`;
    const lines = paragraph.lines.map((runs) => {
      const size = sizeOf(runs);
      return {
        size: centipoints(size),
        xml: runs.map((run) => runXml(run, size)).join(""),
      };
    });
    return [
      `<a:p><a:pPr marL="${emu(paragraph.indent)}" indent="0" algn="${algn}">`,
      paragraph.lineHeight === null
        ? ""
        : points("lnSpc", paragraph.lineHeight),
      points("spcBef", paragraph.spaceBefore),
      "<a:buNone/></a:pPr>",
      lines
        .map(({ size, xml }, i) =>
          i === 0
            ? xml
            : `<a:br><a:rPr lang="${lang}" sz="${size}"/></a:br>${xml}`,
        )
        .join(""),
      "</a:p>",
    ].join("");
  };

  return [
    `<p:sp><p:nvSpPr><p:cNvPr id="${id}" name="Text ${id}"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr>`,
    `<p:spPr><a:xfrm><a:off x="${emu(box.left)}" y="${emu(box.top)}"/><a:ext cx="${emu(box.width)}" cy="${emu(box.height)}"/></a:xfrm>`,
    '<a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:noFill/></p:spPr>',
    `<p:txBody><a:bodyPr wrap="${box.wraps ? "square" : "none"}" lIns="0" tIns="0" rIns="0" bIns="0" rtlCol="0" anchor="t"><a:noAutofit/></a:bodyPr><a:lstStyle/>`,
    box.paragraphs.map(paragraphXml).join(""),
    "</p:txBody></p:sp>",
  ].join("");
}

/** The fonts that a computer needs to show the boxes like the slide. */
export function fontNames(boxes: TextBox[]): string[] {
  const runs = boxes.flatMap((box) =>
    box.paragraphs.flatMap((paragraph) => paragraph.lines.flat()),
  );
  const names = runs.flatMap(({ style }) => [
    style.font.name,
    style.eastAsianFont.name,
  ]);
  return [...new Set(names)].sort();
}

const HYPERLINK =
  "http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink";

/** Put text boxes above the picture of a slide: its XML and its relationships. */
export function addTextBoxes(
  { slide, rels }: { slide: string; rels: string },
  boxes: TextBox[],
): { slide: string; rels: string } {
  const links = new Map<string, string>();
  const linkId = (href: string) => {
    const id = links.get(href) ?? `rIdLink${links.size + 1}`;
    links.set(href, id);
    return id;
  };
  // The shapes that are on the slide already have small numbers.
  const shapes = boxes.map((box, i) => textBoxXml(box, 101 + i, linkId));
  const targets = [...links].map(
    ([href, id]) =>
      `<Relationship Id="${id}" Type="${HYPERLINK}" Target="${escapeXml(href)}" TargetMode="External"/>`,
  );
  return {
    slide: slide.replace("</p:spTree>", () => `${shapes.join("")}</p:spTree>`),
    rels: rels.replace(
      "</Relationships>",
      () => `${targets.join("")}</Relationships>`,
    ),
  };
}
