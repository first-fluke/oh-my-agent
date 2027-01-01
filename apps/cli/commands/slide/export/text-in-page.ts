/**
 * Finds the texts of a slide in the page, and tells which of them look the
 * same when they are drawn again as plain text boxes above the slide.
 *
 * Only such a text may leave the picture. The comparison sees what a list of
 * CSS properties would miss: a text that is rotated, clipped, covered, blended,
 * or filled with a gradient does not come out the same and stays where it is.
 */

/** The look of a run of characters. Sizes are CSS pixels. */
export interface TextStyle {
  size: number;
  bold: boolean;
  italic: boolean;
  /** RRGGBB. */
  color: string;
  /** 0 to 1, with the opacity of the elements around the text. */
  alpha: number;
  underline: boolean;
  /** RRGGBB, when the line has another colour than the text. */
  underlineColor: string | null;
  strike: boolean;
  /** Only addresses that a presentation may open: http(s), mailto, tel. */
  href: string | null;
  /** Index into `SlideTexts.fonts`. */
  font: number;
  /** Index into `SlideTexts.fonts` for Hangul, kana and Han characters. */
  eastAsianFont: number;
}

export interface TextRun {
  text: string;
  style: TextStyle;
  /** Space after each character, on top of the font's own. */
  spacing: number;
  /** How far the run stands above the baseline of its line. */
  raise: number;
}

export interface TextLine {
  /** Left and right edge of the characters. */
  left: number;
  right: number;
  baseline: number;
  runs: TextRun[];
}

/** One paragraph, heading, label or table cell. */
export interface SlideText {
  id: number;
  align: "left" | "center" | "right";
  lang: string;
  /** Content box of the element that holds the text. */
  container: { left: number; right: number };
  lines: TextLine[];
}

export interface SlideTexts {
  texts: SlideText[];
  /**
   * One entry per font list, weight, style and script, with the web fonts of
   * the list. An element with `data-oma-font` holds characters of each entry,
   * so that the browser can be asked which font it used.
   */
  fonts: { webFamilies: string[] }[];
  /** Texts that can never move, like those in SVG and in CSS `content`. */
  pictured: number;
}

export interface Background {
  /** Red, green and blue in the middle of what is there. */
  color: number[];
  /** Largest distance from it in one channel. */
  spread: number;
}

export interface TextComparison {
  /** `same`: may leave the picture. `hidden`: nobody sees it on the slide. */
  verdicts: ("same" | "different" | "hidden")[];
  /** What lies behind each run of each line of each text. */
  backgrounds: Background[][][];
  /** Pixels that changed where no text is. */
  elsewhere: number;
}

/**
 * Defines `window.__omaTexts` with `collect()`, `metrics(fonts)`,
 * `show(ids, boxes)` and `compare([slide, picture, boxes], ids)`.
 */
export const TEXT_IN_PAGE_FN = String.raw`(() => {
  const EAST_ASIAN = /[\p{Script=Hangul}\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}]/u;
  const RIGHT_TO_LEFT = /[\p{Script=Hebrew}\p{Script=Arabic}\p{Script=Syriac}\p{Script=Thaana}\p{Script=Nko}]/u;
  const NO_LETTER = /[\p{Extended_Pictographic}\s\u200d\ufe0f]/u;
  const NO_TEXT = 'script,style,noscript,template,canvas,video,audio,iframe,object,embed,img,picture,input,textarea,select,progress,meter';
  /** Sum of the channel differences that a cell of nothing but noise can have. */
  const NOISE = 3000;
  /** How far a cell may be off (its place, its edges), and its amount of ink (colour, cover). */
  const MOST_OFF = 0.5;
  const MOST_INK = 0.25;
  const graphemes = new Intl.Segmenter(undefined, { granularity: 'grapheme' });
  const context = document.createElement('canvas').getContext('2d', { willReadFrequently: true });

  // The texts are taken out with a highlight, because it changes no element.
  const taken = new CSSStyleSheet();
  taken.replaceSync('::highlight(oma-text){color:transparent;-webkit-text-fill-color:transparent;-webkit-text-stroke-color:transparent;text-shadow:none;text-decoration-color:transparent}');
  const layer = document.createElement('div');
  layer.style.cssText = 'all:initial;position:fixed;inset:0;z-index:2147483647;pointer-events:none';

  const fonts = [];
  const looks = new Map();
  /** For each text the character ranges in the page, and its lines with their look. */
  const sources = [];
  let pictured = 0;

  const fontOf = (style, size) => style.fontStyle + ' ' + style.fontWeight + ' ' + size + ' ' + style.fontFamily;
  const unquoted = (name) => name.trim().replace(/^["']|["']$/g, '');

  function rgba(color) {
    context.clearRect(0, 0, 1, 1);
    context.fillStyle = color;
    context.fillRect(0, 0, 1, 1);
    const [r, g, b, a] = context.getImageData(0, 0, 1, 1).data;
    return { hex: [r, g, b].map((v) => v.toString(16).padStart(2, '0')).join('').toUpperCase(), alpha: a / 255 };
  }

  const leavesFlow = (style) => style.display.startsWith('inline-') || style.float !== 'none' || /absolute|fixed/.test(style.position);

  /** How the characters of an element look, for the slide and for drawing them again. */
  function lookOf(element) {
    if (looks.has(element)) return looks.get(element);
    const style = getComputedStyle(element);
    let opacity = 1;
    let filled = false;
    for (let e = element; e; e = e.parentElement) {
      const around = getComputedStyle(e);
      opacity *= Number(around.opacity);
      filled ||= around.backgroundClip.includes('text');
    }
    // Lines under and through a text come from the elements around it as well.
    const lines = [];
    for (let e = element; e; e = e.parentElement) {
      const around = getComputedStyle(e);
      if (around.textDecorationLine !== 'none') lines.push(around);
      if (leavesFlow(around)) break;
    }
    const has = (name) => lines.find((line) => line.textDecorationLine.includes(name));
    const underline = has('underline');
    const strike = has('line-through');
    const line = underline ?? strike;
    const color = rgba(style.webkitTextFillColor);
    const lineColor = underline && rgba(underline.textDecorationColor).hex;
    const link = element.closest('a[href]')?.href;
    context.font = fontOf(style, style.fontSize);
    const { fontBoundingBoxAscent: ascent, fontBoundingBoxDescent: descent } = context.measureText('x');
    const look = {
      computed: style,
      visible: style.visibility === 'visible' && opacity > 0,
      // A background cut to the letters and a shadow would stay behind the text box.
      stays: filled || style.textShadow !== 'none' || Boolean(has('overline')) || style.writingMode !== 'horizontal-tb' || style.direction === 'rtl',
      spacing: parseFloat(style.letterSpacing) || 0,
      ascent: ascent / (ascent + descent),
      style: {
        size: parseFloat(style.fontSize),
        bold: Number(style.fontWeight) >= 600,
        italic: style.fontStyle !== 'normal',
        color: color.hex,
        alpha: Math.round(color.alpha * opacity * 100) / 100,
        underline: Boolean(underline),
        underlineColor: lineColor && lineColor !== color.hex ? lineColor : null,
        strike: Boolean(strike),
        href: /^(https?:|mailto:|tel:)/i.test(link) ? link : null,
      },
      // What a presentation can hold, and beside it only what it comes close to:
      // the exact weight, the form of the digits, the place of the line.
      css: [
        'font:' + fontOf(style, style.fontSize + '/0'),
        'font-feature-settings:' + style.fontFeatureSettings,
        'font-variation-settings:' + style.fontVariationSettings,
        'font-variant-numeric:' + style.fontVariantNumeric,
        'font-kerning:' + style.fontKerning,
        'text-rendering:' + style.textRendering,
        '-webkit-font-smoothing:' + style.webkitFontSmoothing,
        'color:' + style.webkitTextFillColor,
        'opacity:' + opacity,
        line ? 'text-decoration:' + [underline && 'underline', strike && 'line-through', line.textDecorationColor, line.textDecorationThickness].filter(Boolean).join(' ') : '',
        underline ? 'text-underline-offset:' + underline.textUnderlineOffset : '',
      ].join(';'),
    };
    looks.set(element, look);
    return look;
  }

  function fontIndex(style, characters) {
    const css = fontOf(style, '100px');
    const eastAsian = EAST_ASIAN.test(characters);
    let index = fonts.findIndex((font) => font.css === css && font.eastAsian === eastAsian);
    if (index < 0) index = fonts.push({ css, eastAsian, list: style.fontFamily, sample: '' }) - 1;
    if (fonts[index].sample.length < 60) fonts[index].sample += characters;
    return index;
  }

  /** Every character of a text node with its place on the slide. */
  function glyphsOf(node) {
    const look = lookOf(node.parentElement);
    if (!look.visible) return [];
    const transform = look.computed.textTransform;
    const range = document.createRange();
    const glyphs = [];
    let before = ' ';
    for (const { segment, index } of graphemes.segment(node.data)) {
      const end = index + segment.length;
      range.setStart(node, index);
      range.setEnd(node, end);
      const box = [...range.getClientRects()].findLast((r) => r.width > 0);
      const space = /^[ \t\r\n]+$/.test(segment);
      const upper = transform === 'uppercase' || (transform === 'capitalize' && /\s/.test(before));
      before = segment;
      if (!box) continue;
      const text = space ? ' ' : upper ? segment.toLocaleUpperCase() : transform === 'lowercase' ? segment.toLocaleLowerCase() : segment;
      const { left, right, top, bottom } = box;
      glyphs.push({ text, space, look, node, index, end, left, right, top, bottom, baseline: top + (bottom - top) * look.ascent });
    }
    return glyphs;
  }

  /** The lines as the browser broke them, without the space at their ends. */
  function linesOf(glyphs, block) {
    const rows = [];
    for (const glyph of glyphs) {
      const row = rows.at(-1);
      const last = row?.at(-1);
      const middle = (glyph.top + glyph.bottom) / 2;
      const wentBack = last && glyph.left < last.right - glyph.look.style.size && middle > (last.top + last.bottom) / 2 + glyph.look.style.size / 4;
      if (!row || wentBack || middle > Math.max(...row.map((g) => g.bottom))) rows.push([glyph]);
      else row.push(glyph);
    }
    const keepsIndent = /^(pre|break-spaces)/.test(getComputedStyle(block).whiteSpace);
    return rows
      .map((row) => row.slice(keepsIndent ? 0 : Math.max(0, row.findIndex((g) => !g.space)), row.findLastIndex((g) => !g.space) + 1))
      .filter((row) => row.length > 0);
  }

  function runsOf(glyphs, baseline) {
    const runs = [];
    glyphs.forEach((glyph, i) => {
      // Room that is no character: the padding of a chip, an icon, a margin.
      const gap = i + 1 < glyphs.length ? glyphs[i + 1].left - glyph.right : 0;
      const spacing = glyph.look.spacing + (Math.abs(gap) > 0.75 ? gap : 0);
      const raise = Math.abs(baseline - glyph.baseline) < 1 ? 0 : baseline - glyph.baseline;
      const last = runs.at(-1);
      if (last && last.look === glyph.look && last.spacing === spacing && last.raise === raise) {
        last.text += glyph.text;
        last.right = glyph.right;
      } else runs.push({ text: glyph.text, spacing, raise, look: glyph.look, left: glyph.left, right: glyph.right });
    });
    return runs;
  }

  function add({ block, nodes }, texts) {
    const lines = linesOf(nodes.flatMap(glyphsOf), block);
    if (lines.length === 0) return;
    if (nodes.some((node) => lookOf(node.parentElement).stays || RIGHT_TO_LEFT.test(node.data))) {
      pictured++;
      return;
    }
    const source = { ranges: [], lines: [] };
    for (const glyph of lines.flat()) {
      const last = source.ranges.at(-1);
      if (last?.endContainer === glyph.node && last.endOffset === glyph.index) last.setEnd(glyph.node, glyph.end);
      else {
        const range = document.createRange();
        range.setStart(glyph.node, glyph.index);
        range.setEnd(glyph.node, glyph.end);
        source.ranges.push(range);
      }
    }
    for (const glyphs of lines) {
      const main = glyphs.reduce((largest, g) => (g.look.style.size > largest.look.style.size ? g : largest));
      const runs = runsOf(glyphs, main.baseline);
      const last = glyphs.at(-1);
      source.lines.push({
        runs,
        first: glyphs[0],
        left: glyphs[0].left,
        right: last.right - last.look.spacing,
        top: Math.min(...glyphs.map((g) => g.top)),
        bottom: Math.max(...glyphs.map((g) => g.bottom)),
        size: main.look.style.size,
        baseline: main.baseline,
      });
    }
    const letters = lines.flat().map((g) => g.text).join('');
    const style = getComputedStyle(block);
    const outer = block.getBoundingClientRect();
    const px = (name) => parseFloat(style[name]) || 0;
    const align = style.textAlign.replace('-webkit-', '');
    const page = block.closest('[lang]')?.lang || 'en-US';
    texts.push({
      id: sources.push(source) - 1,
      align: align === 'center' ? 'center' : align === 'right' || align === 'end' ? 'right' : 'left',
      lang: /\p{Script=Hangul}/u.test(letters) ? 'ko-KR'
        : /[\p{Script=Hiragana}\p{Script=Katakana}]/u.test(letters) ? 'ja-JP'
        : EAST_ASIAN.test(letters) ? (/^(zh|ja|ko)/i.test(page) ? page : 'zh-CN')
        : /^(zh|ja|ko)/i.test(page) ? 'en-US' : page,
      container: {
        left: outer.left + px('borderLeftWidth') + px('paddingLeft'),
        right: outer.right - px('borderRightWidth') - px('paddingRight'),
      },
      lines: source.lines.map(({ left, right, baseline, runs }) => ({
        left, right, baseline,
        runs: runs.map(({ text, spacing, raise, look }) => {
          const characters = [...text].filter((c) => !NO_LETTER.test(c));
          const eastAsian = characters.filter((c) => EAST_ASIAN.test(c)).join('');
          const others = characters.filter((c) => !EAST_ASIAN.test(c)).join('');
          const eastAsianFont = eastAsian && fontIndex(look.computed, eastAsian);
          const font = others || !eastAsian ? fontIndex(look.computed, others) : eastAsianFont;
          return { text, spacing, raise, style: { ...look.style, font, eastAsianFont: eastAsian ? eastAsianFont : font } };
        }),
      })),
    });
  }

  /** Text nodes that flow together are one text; every block starts a new one. */
  function gather(parent, block, open, found) {
    for (const node of parent.childNodes) {
      if (node.nodeType === Node.TEXT_NODE) {
        if (!open.nodes) found.push((open.nodes = { block, nodes: [] }));
        open.nodes.nodes.push(node);
      }
      if (node.nodeType !== Node.ELEMENT_NODE || node.matches(NO_TEXT)) continue;
      const style = getComputedStyle(node);
      if (style.display === 'none') continue;
      if (node instanceof SVGElement) {
        pictured += [...node.querySelectorAll('text,foreignObject')].filter((text) => text.textContent.trim()).length;
        continue;
      }
      // A formula is one drawing, not a text box for every sign.
      if (node.matches('math,.katex,mjx-container')) {
        pictured++;
        continue;
      }
      for (const pseudo of ['::before', '::after']) {
        if (/^(counter|"[^"]*[\p{L}\p{N}])/u.test(getComputedStyle(node, pseudo).content)) pictured++;
      }
      if (leavesFlow(style)) gather(node, node, {}, found);
      else if (/^(inline|contents)$/.test(style.display)) gather(node, block, open, found);
      else {
        gather(node, node, {}, found);
        open.nodes = undefined;
      }
    }
    return found;
  }

  function collect() {
    const texts = [];
    for (const flow of gather(document.body, document.body, {}, [])) add(flow, texts);
    document.documentElement.append(layer);
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, taken];
    const loaded = [...document.fonts].filter((face) => face.status === 'loaded').map((face) => unquoted(face.family));
    fonts.forEach((font, i) => {
      const probe = document.createElement('span');
      probe.dataset.omaFont = i;
      probe.style.cssText = 'position:absolute;visibility:hidden;font:' + font.css;
      probe.textContent = font.sample || 'x';
      layer.append(probe);
    });
    return {
      texts,
      pictured,
      fonts: fonts.map(({ list }) => ({ webFamilies: list.split(',').map(unquoted).filter((name) => loaded.includes(name)) })),
    };
  }

  /** Room above and below the baseline that a font takes, for a size of 1. */
  function metrics(list) {
    return list.map((font) => {
      context.font = font;
      const box = context.measureText('x');
      return { ascent: box.fontBoundingBoxAscent / 100, descent: box.fontBoundingBoxDescent / 100 };
    });
  }

  /** Take the texts out of the slide and, with boxes, draw them again above it. */
  function show(ids, boxes) {
    CSS.highlights.set('oma-text', new Highlight(...ids.flatMap((id) => sources[id].ranges)));
    layer.replaceChildren();
    if (!boxes) return;
    for (const { runs, first, left } of ids.flatMap((id) => sources[id].lines)) {
      const line = document.createElement('div');
      line.style.cssText = 'position:absolute;left:0;top:0;white-space:pre;line-height:0';
      for (const run of runs) {
        const span = document.createElement('span');
        span.style.cssText = run.look.css + ';letter-spacing:' + run.spacing + 'px;vertical-align:' + run.raise + 'px';
        span.textContent = run.text;
        line.append(span);
      }
      layer.append(line);
      const range = document.createRange();
      range.selectNodeContents(line.firstChild);
      const box = range.getClientRects()[0];
      line.style.left = left - box.left + 'px';
      line.style.top = first.top - box.top + 'px';
    }
  }

  async function pixels(base64) {
    const bytes = Uint8Array.from(atob(base64), (c) => c.charCodeAt(0));
    const image = await createImageBitmap(new Blob([bytes], { type: 'image/png' }));
    const { width, height } = image;
    const target = new OffscreenCanvas(width, height).getContext('2d', { willReadFrequently: true });
    target.drawImage(image, 0, 0);
    return { width, height, data: target.getImageData(0, 0, width, height).data };
  }

  /**
   * Compare the slide with its picture without the texts and with the texts
   * drawn again. Each line is looked at in cells of about one character: a
   * cell must not differ by more than a part of what the text itself changes.
   */
  async function compare(shots, ids) {
    const [slide, picture, boxes] = await Promise.all(shots.map(pixels));
    const { width, height } = slide;
    const covered = new Uint8Array(width * height);

    function cell(left, right, top, bottom) {
      let was = 0;
      let is = 0;
      let off = 0;
      for (let y = Math.max(0, top); y < Math.min(height, bottom); y++) {
        for (let x = Math.max(0, left); x < Math.min(width, right); x++) {
          const at = y * width + x;
          covered[at] = 1;
          for (let c = at * 4; c < at * 4 + 3; c++) {
            was += Math.abs(slide.data[c] - picture.data[c]);
            is += Math.abs(boxes.data[c] - picture.data[c]);
            off += Math.abs(slide.data[c] - boxes.data[c]);
          }
        }
      }
      return { was, is, off };
    }

    function behind(left, right, top, bottom) {
      const least = [255, 255, 255];
      const most = [0, 0, 0];
      for (let y = Math.max(0, top); y < Math.min(height, bottom); y++) {
        for (let x = Math.max(0, left); x < Math.min(width, right); x++) {
          for (let c = 0; c < 3; c++) {
            const value = picture.data[(y * width + x) * 4 + c];
            least[c] = Math.min(least[c], value);
            most[c] = Math.max(most[c], value);
          }
        }
      }
      return {
        color: least.map((value, c) => Math.round((value + most[c]) / 2)),
        spread: Math.max(...least.map((value, c) => (most[c] - value) / 2)),
      };
    }

    const backgrounds = ids.map((id) => sources[id].lines.map((line) =>
      line.runs.map((run) => behind(...[run.left, run.right, line.top, line.bottom].map(Math.round)))));
    const verdicts = ids.map((id) => {
      let ink = 0;
      let same = true;
      for (const line of sources[id].lines) {
        const step = Math.round(Math.max(12, line.size));
        const [left, right, top, bottom] = [line.left - 4, line.right + 4, line.top, line.bottom].map(Math.round);
        for (let x = left; x < right; x += step) {
          const { was, is, off } = cell(x, x + step, top, bottom);
          const most = Math.max(was, is);
          ink += was;
          if (most > NOISE && (off > most * MOST_OFF || Math.abs(was - is) > most * MOST_INK)) same = false;
        }
      }
      return ink <= NOISE ? 'hidden' : same ? 'same' : 'different';
    });

    let elsewhere = 0;
    for (let at = 0; at < covered.length; at++) {
      const c = at * 4;
      if (!covered[at] && Math.abs(slide.data[c] - boxes.data[c]) + Math.abs(slide.data[c + 1] - boxes.data[c + 1]) + Math.abs(slide.data[c + 2] - boxes.data[c + 2]) > 90) elsewhere++;
    }
    return { verdicts, backgrounds, elsewhere };
  }

  window.__omaTexts = { collect, metrics, show, compare };
})()`;
