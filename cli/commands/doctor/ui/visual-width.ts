import { stripVTControlCharacters } from "node:util";
import pc from "picocolors";

// ── Visual-width helpers (ANSI + emoji aware) ────────────────────────

/**
 * Approximate the visual (terminal column) width of a string, without its ANSI
 * codes. Emoji and East Asian text take two columns; text symbols such as `✓`
 * take one, unless Variation Selector-16 turns them into an emoji (`⚠️`).
 */
function visualWidth(s: string): number {
  let width = 0;
  for (const ch of stripVTControlCharacters(s)) {
    const wide =
      /\p{Emoji_Presentation}/u.test(ch) || (ch >= "\u2e80" && ch !== "\ufe0f");
    width += wide ? 2 : 1;
  }
  return width;
}

/** Right-pad a (possibly ANSI-colored) string to `targetWidth` visual columns. */
export function visualPadEnd(s: string, targetWidth: number): string {
  const diff = targetWidth - visualWidth(s);
  return diff > 0 ? s + " ".repeat(diff) : s;
}

/** Boxed table whose columns fit their widest cell; cells may be colored. */
export function renderTable(headers: string[], rows: string[][]): string {
  const widths = headers.map((header, column) =>
    Math.max(
      visualWidth(header),
      ...rows.map((row) => visualWidth(row[column] ?? "")),
    ),
  );
  const rule = (left: string, middle: string, right: string) =>
    left + widths.map((width) => "─".repeat(width + 2)).join(middle) + right;
  const line = (cells: string[]) =>
    `│ ${widths.map((width, column) => visualPadEnd(cells[column] ?? "", width)).join(" │ ")} │`;
  return [
    rule("┌", "┬", "┐"),
    line(headers.map((header) => pc.bold(header))),
    rule("├", "┼", "┤"),
    ...rows.map(line),
    rule("└", "┴", "┘"),
  ].join("\n");
}
