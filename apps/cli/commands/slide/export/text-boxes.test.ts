import { XMLValidator } from "fast-xml-parser";
import { describe, expect, it } from "vitest";
import {
  addTextBoxes,
  type BoxFont,
  fontName,
  fontNames,
  isTooFaint,
  layoutText,
  resolveText,
  type TextBox,
} from "./text-boxes.js";
import type {
  Background,
  SlideText,
  TextLine,
  TextRun,
  TextStyle,
} from "./text-in-page.js";

const FONTS: BoxFont[] = [
  { name: "Inter", ascent: 0.9, descent: 0.3 },
  { name: "Pretendard", ascent: 0.9, descent: 0.3 },
];

const run = (
  text: string,
  style: Partial<TextStyle> = {},
  place: Partial<TextRun> = {},
): TextRun => ({
  text,
  spacing: 0,
  raise: 0,
  ...place,
  style: {
    size: 40,
    bold: false,
    italic: false,
    color: "112233",
    alpha: 1,
    underline: false,
    underlineColor: null,
    strike: false,
    href: null,
    font: 0,
    eastAsianFont: 1,
    ...style,
  },
});

const line = (
  baseline: number,
  left: number,
  right: number,
  ...runs: TextRun[]
): TextLine => ({ baseline, left, right, runs });

/** A text whose element is not wider than its lines. */
const text = (lines: TextLine[], rest: Partial<SlideText> = {}): SlideText => ({
  id: 0,
  align: "left",
  lang: "en-US",
  container: {
    left: Math.min(...lines.map((one) => one.left)),
    right: Math.max(...lines.map((one) => one.right)),
  },
  lines,
  ...rest,
});

const layout = (one: SlideText, backgrounds: Background[][] = []): TextBox =>
  layoutText(resolveText(one, FONTS, backgrounds));

/** Where each line ends up when its characters stand in the middle of it. */
function baselinesOf(box: TextBox, naturalHeight: number): number[] {
  let bottom = box.top;
  return box.paragraphs.flatMap((paragraph) => {
    bottom += paragraph.spaceBefore;
    return paragraph.lines.map((runs) => {
      const height = paragraph.lineHeight ?? naturalHeight;
      const size = Math.max(...runs.map((one) => one.style.size));
      bottom += height;
      return bottom - height / 2 + size * 0.3;
    });
  });
}

describe("fontName", () => {
  it("names a web font as the slide does, not as one weight of its file", () => {
    const used = { familyName: "Space Grotesk Light", isCustomFont: true };
    expect(fontName(used, ["Pretendard Variable", "Space Grotesk"])).toBe(
      "Space Grotesk",
    );
  });

  it("takes an installed font by the name that the browser used", () => {
    const used = { familyName: "Apple SD Gothic Neo", isCustomFont: false };
    expect(fontName(used, ["Inter"])).toBe("Apple SD Gothic Neo");
  });

  it("replaces a font that only the system can use", () => {
    expect(fontName({ familyName: ".SF NS", isCustomFont: false }, [])).toBe(
      "Arial",
    );
  });
});

describe("resolveText", () => {
  const half = text([line(100, 0, 90, run("Half", { alpha: 0.5 }))]);
  const colorOn = (background: Background) =>
    resolveText(half, FONTS, [[background]]).lines[0]?.runs[0]?.style;

  it("mixes a transparent colour with a plain background", () => {
    expect(colorOn({ color: [255, 255, 255], spread: 0 })).toMatchObject({
      color: "889199",
      alpha: 1,
    });
  });

  it("keeps it transparent above a photo", () => {
    expect(colorOn({ color: [120, 120, 120], spread: 100 })).toMatchObject({
      color: "112233",
      alpha: 0.5,
    });
  });

  it("leaves a faint text above a photo to the picture", () => {
    const faint = text([line(100, 0, 90, run("01", { alpha: 0.2 }))]);
    const above = (spread: number) => [[{ color: [120, 120, 120], spread }]];
    expect(isTooFaint(faint, above(100))).toBe(true);
    expect(isTooFaint(faint, above(5))).toBe(false);
    expect(isTooFaint(half, above(100))).toBe(false);
  });
});

describe("layoutText", () => {
  it("puts a single line where the slide has it, with room at its end", () => {
    const box = layout(text([line(100, 50, 250, run("Title"))]));
    expect(box).toMatchObject({ left: 50, top: 64, height: 48, wraps: false });
    expect(box.width).toBeGreaterThan(200);
    expect(box.paragraphs).toMatchObject([{ lineHeight: null, indent: 0 }]);
  });

  it("keeps the lines of the browser and their distance", () => {
    const lines = [
      line(100, 50, 450, run("one")),
      line(160, 50, 440, run("two")),
      line(220, 50, 200, run("three")),
    ];
    const box = layout(text(lines));
    expect(box.paragraphs).toHaveLength(1);
    expect(box.paragraphs[0]?.lineHeight).toBe(60);
    expect(box.paragraphs[0]?.lines.map((runs) => runs[0]?.text)).toEqual([
      "one",
      "two",
      "three",
    ]);
    expect(box.wraps).toBe(true);
    expect(box.width).toBeGreaterThan(400);
    expect(baselinesOf(box, 48)).toEqual([100, 160, 220]);
  });

  it("starts a paragraph where the size or the distance changes", () => {
    const lines = [
      line(100, 50, 450, run("Big", { size: 90 })),
      line(170, 50, 440, run("small")),
      line(220, 50, 200, run("small")),
      line(320, 50, 200, run("after an empty line")),
    ];
    const box = layout(text(lines));
    expect(box.paragraphs.map((paragraph) => paragraph.lines.length)).toEqual([
      1, 2, 1,
    ]);
    baselinesOf(box, 48).forEach((baseline, i) => {
      expect(baseline).toBeCloseTo(lines[i]?.baseline ?? 0);
    });
  });

  it("moves a line in that starts behind a badge", () => {
    const box = layout(
      text([
        line(100, 140, 450, run("first")),
        line(150, 50, 440, run("next")),
      ]),
    );
    expect(box.left).toBe(50);
    expect(box.paragraphs.map((paragraph) => paragraph.indent)).toEqual([
      90, 0,
    ]);
  });

  it("gives the room to the free sides of centred and right-aligned text", () => {
    const lines = [
      line(100, 200, 400, run("ab")),
      line(150, 250, 350, run("c")),
    ];
    const centered = layout(text(lines, { align: "center" }));
    expect(centered.left + centered.width / 2).toBe(300);
    const right = layout(
      text([line(100, 200, 400, run("ab")), line(150, 300, 400, run("c"))], {
        align: "right",
      }),
    );
    expect(right.left + right.width).toBe(400);
    expect(right.width).toBeGreaterThan(200);
  });

  it("is as wide as the element when the text leaves room in it", () => {
    const box = layout(
      text([line(100, 50, 250, run("Title"))], {
        container: { left: 50, right: 1050 },
      }),
    );
    expect(box).toMatchObject({ left: 50, width: 1000, wraps: true });
  });
});

describe("addTextBoxes", () => {
  const slide = "<p:sld><p:spTree><p:pic/></p:spTree></p:sld>";
  const rels = '<Relationships><Relationship Id="rId1"/></Relationships>';
  const add = (...lines: TextLine[]) =>
    addTextBoxes({ slide, rels }, [layout(text(lines, { lang: "ko-KR" }))]);

  it("adds the boxes after the picture, so they lie above it", () => {
    const added = add(line(100, 0, 90, run("제목 😀")));
    expect(added.slide).toMatch(
      /^<p:sld><p:spTree><p:pic\/><p:sp>.*<\/p:sp><\/p:spTree>/,
    );
    expect(added.slide).toContain("<a:t>제목 😀</a:t>");
    expect(added.slide).toContain('<a:off x="0" y="406400"/>');
    expect(added.rels).toBe(rels);
  });

  it("writes one set of paragraph properties and a break for each line", () => {
    const { slide: xml } = add(
      line(100, 0, 90, run("a"), run("b", { bold: true })),
      line(150, 0, 90, run("c", { italic: true })),
    );
    expect(xml.match(/<a:p>/g)).toHaveLength(1);
    expect(xml.match(/<a:pPr /g)).toHaveLength(1);
    expect(xml.match(/<a:br>/g)).toHaveLength(1);
    expect(xml).toContain('<a:lnSpc><a:spcPts val="2500"/></a:lnSpc>');
    expect(xml).toMatch(/<a:rPr [^>]*b="1"[^>]*>.*<a:t>b<\/a:t>/);
    expect(xml).toMatch(/<a:rPr [^>]*i="1"[^>]*>.*<a:t>c<\/a:t>/);
  });

  it("writes size, spacing, colour, lines and both fonts", () => {
    const { slide: xml } = add(
      line(
        100,
        0,
        90,
        run(
          "가a",
          {
            size: 29,
            alpha: 0.4,
            underline: true,
            underlineColor: "FF0000",
            strike: true,
          },
          { spacing: -1 },
        ),
        run("2", { size: 24 }, { raise: 12 }),
      ),
    );
    expect(xml).toContain(
      'sz="1450" u="sng" strike="sngStrike" spc="-50"><a:solidFill><a:srgbClr val="112233"><a:alpha val="40000"/>',
    );
    expect(xml).toContain('<a:uFill><a:solidFill><a:srgbClr val="FF0000">');
    expect(xml).toContain(
      '<a:latin typeface="Inter"/><a:ea typeface="Pretendard"/>',
    );
    expect(xml).toContain('baseline="30000"');
  });

  it("escapes text and links, and lists each address once", () => {
    const href = "https://example.com/?a=1&b=2";
    const added = add(
      line(100, 0, 90, run("a < b & c\u0007", { href }), run('"d"', { href })),
    );
    expect(added.slide).toContain("<a:t>a &lt; b &amp; c</a:t>");
    expect(added.slide.match(/<a:hlinkClick r:id="rIdLink1">/g)).toHaveLength(
      2,
    );
    expect(added.rels.match(/TargetMode="External"/g)).toHaveLength(1);
    expect(added.rels).toContain('Target="https://example.com/?a=1&amp;b=2"');
    expect(XMLValidator.validate(added.slide)).toBe(true);
    expect(XMLValidator.validate(added.rels)).toBe(true);
  });
});

describe("fontNames", () => {
  it("lists every font once", () => {
    const boxes = [layout(text([line(100, 0, 90, run("a"), run("b"))]))];
    expect(fontNames(boxes)).toEqual(["Inter", "Pretendard"]);
  });
});
