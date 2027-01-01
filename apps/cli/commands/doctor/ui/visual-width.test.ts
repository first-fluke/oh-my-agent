import { stripVTControlCharacters } from "node:util";
import { describe, expect, it } from "vitest";
import { renderTable, visualPadEnd } from "./visual-width.js";

const ESC = "\u001b";

describe("renderTable", () => {
  it("keeps colored cells whole and every column aligned", () => {
    const red = `${ESC}[31m✗ not logged in (run codex login)${ESC}[39m`;
    const table = renderTable(
      ["Role", "Auth"],
      [
        ["architecture (override)", red],
        ["qa", "✅"],
      ],
    );

    expect(table).toContain(red);
    const [top, header, , first] = stripVTControlCharacters(table).split("\n");
    expect(header).toHaveLength(top?.length ?? 0);
    expect(first).toHaveLength(top?.length ?? 0);
  });
});

describe("visualPadEnd", () => {
  it.each([
    ["✓", 1],
    ["✗", 1],
    ["✅", 2],
    ["⚠️", 2],
    ["🔗", 2],
    ["가", 2],
  ])("counts %s as %i column(s)", (symbol, width) => {
    expect(visualPadEnd(symbol, 4)).toBe(symbol + " ".repeat(4 - width));
  });
});
