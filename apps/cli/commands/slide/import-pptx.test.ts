import { spawn } from "node:child_process";
import { EventEmitter } from "node:events";
import {
  existsSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { PassThrough } from "node:stream";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  extractSlides,
  type OfficeAst,
  type OfficeNode,
  runSlideImportPptx,
} from "./import-pptx.js";

vi.mock("../../utils/config.js", () => ({
  loadOmaConfig: () => ({ language: "ko" }),
}));

vi.mock("node:child_process", async (importOriginal) => ({
  ...(await importOriginal<typeof import("node:child_process")>()),
  spawn: vi.fn(),
}));

// Nodes as officeparser 8.9.1 answers them for a .pptx, without the formatting.
const text = (type: string, value: string, rest: OfficeNode = {}) => ({
  type,
  text: value,
  bounds: { x: 36, y: 126, width: 648, height: 356 },
  ...rest,
});
const item = (value: string, listType: string, indentation = 0, x = 36) =>
  text("list", value, {
    bounds: { x, y: 126, width: 318, height: 356 },
    metadata: { listType, indentation },
  });
const cell = (lines: string[], metadata = {}) => ({
  type: "cell",
  text: lines.join(""),
  metadata,
  children: lines.map((line) => text("paragraph", line)),
});
const slide = (
  slideNumber: number,
  children: OfficeNode[],
  rest: OfficeNode = {},
): OfficeNode => ({
  type: "slide",
  children,
  ...rest,
  metadata: { slideNumber, ...rest.metadata },
});

const DECK: OfficeAst = {
  content: [
    slide(
      1,
      [
        text("drawing", ""),
        text("heading", "분기 실적 <요약>"),
        item("첫째", "ordered"),
        item("하위 가", "unordered", 1),
        item("하위 나", "unordered", 1),
        item("둘째", "ordered"),
      ],
      {
        notes: [
          {
            type: "note",
            children: [text("paragraph", "첫 메모"), text("paragraph", "둘째")],
          },
        ],
      },
    ),
    slide(3, [
      text("heading", "표"),
      {
        type: "table",
        children: [
          {
            type: "row",
            children: [cell(["Region"], { colSpan: 2 }), cell(["a", "b"])],
          },
          {
            type: "row",
            children: [cell(["Seoul"]), cell(["42"]), cell(["7"])],
          },
        ],
      },
      text("paragraph", "한 줄\n두 줄"),
    ]),
    slide(4, [text("image", "")], { metadata: { hidden: true } }),
  ],
};

describe("extractSlides", () => {
  it("keeps the title, lists, tables and paragraphs in their own elements", () => {
    const [first, second, third] = extractSlides(DECK);
    expect(first?.blocks).toEqual([
      "<h1>분기 실적 &lt;요약&gt;</h1>",
      "<ol><li>첫째<ul><li>하위 가</li><li>하위 나</li></ul></li><li>둘째</li></ol>",
    ]);
    expect(second?.blocks).toEqual([
      "<h1>표</h1>",
      '<table><tr><td colspan="2">Region</td><td>a<br />b</td></tr><tr><td>Seoul</td><td>42</td><td>7</td></tr></table>',
      "<p>한 줄<br />두 줄</p>",
    ]);
    expect(third).toMatchObject({ slideNumber: 4, hidden: true, blocks: [] });
  });

  it("reads the speaker notes inside each slide", () => {
    expect(extractSlides(DECK).map(({ notes }) => notes)).toEqual([
      "첫 메모\n둘째",
      "",
      "",
    ]);
  });

  it("leaves out what the file marks as the slide number, and nothing else", () => {
    const run = (value: string, field?: string) => ({
      type: "text",
      text: value,
      metadata: field ? { field } : {},
    });
    const [only] = extractSlides({
      content: [
        slide(1, [
          text("paragraph", "7", { children: [run("7", "page")] }),
          text("paragraph", "Page 7", {
            children: [run("Page "), run("7", "page")],
          }),
          text("paragraph", "2026", { children: [run("2026")] }),
        ]),
      ],
    });
    expect(only?.blocks).toEqual(["<p>Page 7</p>", "<p>2026</p>"]);
  });

  it("keeps a list item whole at a line break, and lists of two shapes apart", () => {
    const broken = {
      ...item("다음 줄", "ordered"),
      type: "paragraph",
      metadata: { paragraphIndentation: { left: 0 } },
    };
    const [only] = extractSlides({
      content: [
        slide(1, [
          item("a", "ordered"),
          broken,
          item("b", "ordered"),
          item("c", "ordered", 0, 366),
        ]),
      ],
    });
    expect(only?.blocks).toEqual([
      "<ol><li>a<br />다음 줄</li><li>b</li></ol>",
      "<ol><li>c</li></ol>",
    ]);
  });
});

describe("runSlideImportPptx", () => {
  let dir: string;
  let printed: string[];

  beforeEach(() => {
    dir = mkdtempSync(join(tmpdir(), "oma-import-pptx-"));
    writeFileSync(join(dir, "in.pptx"), "zip");
    printed = [];
    for (const method of ["log", "warn", "error"] as const) {
      vi.spyOn(console, method).mockImplementation((line = "") => {
        printed.push(String(line));
      });
    }
  });

  afterEach(() => {
    vi.restoreAllMocks();
    vi.mocked(spawn).mockReset();
    rmSync(dir, { recursive: true, force: true });
  });

  /** Let `bunx officeparser` answer with this deck, cut inside a character. */
  function answer(ast: OfficeAst): void {
    vi.mocked(spawn).mockImplementation((() => {
      const child = Object.assign(new EventEmitter(), {
        stdout: new PassThrough(),
        stderr: new PassThrough(),
      });
      const bytes = Buffer.from(JSON.stringify(ast));
      const cut = bytes.indexOf(Buffer.from("분")) + 1;
      child.stdout.on("end", () => child.emit("close", 0));
      child.stdout.write(bytes.subarray(0, cut));
      child.stdout.end(bytes.subarray(cut));
      return child;
    }) as unknown as typeof spawn);
  }

  const run = () =>
    runSlideImportPptx({ file: join(dir, "in.pptx"), dir: join(dir, "deck") });

  it("writes every slide, the notes and next commands that run", async () => {
    answer(DECK);
    expect(await run()).toBe(0);

    // The tree that extractSlides() reads belongs to one version.
    expect(vi.mocked(spawn).mock.calls[0]?.[1]?.[0]).toMatch(
      /^officeparser@\d+\.\d+\.\d+$/,
    );
    const meta = JSON.parse(
      readFileSync(join(dir, "deck", "meta.json"), "utf8"),
    );
    expect(meta.order).toEqual([
      "slide-01.html",
      "slide-02.html",
      "slide-03.html",
    ]);
    expect(meta.speakerNotes).toEqual({ "0": "첫 메모\n둘째" });
    const first = readFileSync(join(dir, "deck", "slide-01.html"), "utf8");
    expect(first).toContain("<h1>분기 실적 &lt;요약&gt;</h1>");
    expect(first).toContain('<html lang="ko">');
    // viewer and bundle scope the styles of a slide by this id.
    expect(first).toContain('<section class="slide" id="slide-01">');

    const output = printed.join("\n");
    expect(output).toContain("No text on slide 4 of the .pptx");
    expect(output).toContain("Slide 4 is hidden in the .pptx");
    expect(output).toContain("oma slide validate --workspace ");
    expect(output).toContain("oma slide preview --workspace ");
  });

  it.each([
    ["bunx is missing", "ENOENT", "Missing: `bunx`"],
    ["officeparser fails", undefined, "network access"],
  ])("ends with 1 when %s", async (_, code, hint) => {
    vi.mocked(spawn).mockImplementation((() => {
      const child = Object.assign(new EventEmitter(), {
        stdout: new PassThrough(),
        stderr: new PassThrough(),
      });
      queueMicrotask(() =>
        code
          ? child.emit("error", Object.assign(new Error(code), { code }))
          : child.emit("close", 1),
      );
      return child;
    }) as unknown as typeof spawn);

    expect(await run()).toBe(1);
    expect(printed.join("\n")).toContain(hint);
    expect(existsSync(join(dir, "deck"))).toBe(false);
  });

  it("fails and writes nothing when no slide holds text", async () => {
    answer({ content: [slide(1, [text("image", "")])] });
    expect(await run()).toBe(1);
    expect(printed.join("\n")).toContain("Nothing written");
    expect(existsSync(join(dir, "deck"))).toBe(false);
  });

  it("does not overwrite an existing deck", async () => {
    answer(DECK);
    await run();
    const deck = join(dir, "deck");
    writeFileSync(join(deck, "slide-01.html"), "restyled");
    const files = readdirSync(deck);

    expect(await run()).toBe(4);
    expect(readdirSync(deck)).toEqual(files);
    expect(readFileSync(join(deck, "slide-01.html"), "utf8")).toBe("restyled");
    expect(printed.at(-1)).toContain("already holds a deck");
  });
});
