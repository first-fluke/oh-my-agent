/**
 * Surgical edits to `[<prefix>."<key>"]` tables in a TOML file another tool
 * owns (Codex `config.toml`, Grok `trusted_folders.toml`, …).
 *
 * Those files are large, hand- or host-edited, and carry comments and layout
 * a parse → stringify round trip would destroy. So only the lines of the
 * affected tables change: a field is replaced or inserted inside its existing
 * table, and a missing table is appended at the end. The result is then
 * parsed again and compared with the original document plus exactly the
 * intended values; any difference (a table spelled as a dotted key or inline
 * table, a value over several lines, …) rejects the edit and the caller leaves
 * the file untouched.
 */

import { isDeepStrictEqual } from "node:util";
import { parse as parseToml } from "smol-toml";
import { isRecord } from "./type-guards.js";

export interface TomlField {
  name: string;
  /** Parsed value the field must end up with. */
  value: string | number | boolean;
  /** Only add the field when absent; never overwrite an existing value. */
  onlyIfMissing?: boolean;
}

export interface TomlTableEdit {
  /** Dotted table prefix of bare keys, e.g. `projects`, `hooks.state`. */
  prefix: string;
  /** Final, quoted key segment. */
  key: string;
  fields: TomlField[];
  /**
   * Leave the table alone when its current fields say so (an explicit user
   * decision). Receives the parsed fields of the existing table.
   */
  skip?: (current: Record<string, unknown>) => boolean;
}

export type TomlEditOutcome = "changed" | "unchanged" | "skipped";

export type TomlTableEditResult =
  | { ok: true; text: string; outcomes: TomlEditOutcome[] }
  | { ok: false; reason: string };

type Table = Record<string, unknown>;

/** Parsed TOML, or undefined when the text is not valid on its own. */
function parse(line: string): Table | undefined {
  try {
    return parseToml(line);
  } catch {
    return undefined;
  }
}

const isHeader = (line: string): boolean =>
  /^\s*\[/.test(line) && parse(line) !== undefined;

function tableAt(root: Table, path: string[]): Table | undefined {
  let node: unknown = root;
  for (const segment of path) node = isRecord(node) ? node[segment] : undefined;
  return isRecord(node) ? node : undefined;
}

/** Apply `edit` to the text `lines` and to `expected`, the parsed document. */
function applyEdit(
  lines: string[],
  expected: Table,
  edit: TomlTableEdit,
): TomlEditOutcome {
  const path = [...edit.prefix.split("."), edit.key];
  const current = tableAt(expected, path);
  if (current && edit.skip?.(current)) return "skipped";
  const fields = edit.fields.filter(({ name, value, onlyIfMissing }) =>
    onlyIfMissing ? current?.[name] === undefined : current?.[name] !== value,
  );
  if (current && fields.length === 0) return "unchanged";

  const header = `[${edit.prefix}.${JSON.stringify(edit.key)}]`;
  const wanted = JSON.stringify(parse(header));
  let start = lines.findIndex(
    (line) => isHeader(line) && JSON.stringify(parse(line)) === wanted,
  );
  if (start === -1) {
    while (lines.at(-1)?.trim() === "") lines.pop();
    if (lines.length > 0) lines.push("");
    start = lines.push(header) - 1;
  }
  let end = lines.findIndex((line, i) => i > start && isHeader(line));
  if (end === -1) end = lines.length;

  // Tables take the parser's prototype: the comparison below looks at it.
  let table = expected;
  for (const segment of path) {
    if (!isRecord(table[segment]))
      table[segment] = Object.create(Object.getPrototypeOf(expected));
    table = table[segment] as Table;
  }
  let insertAt = start + 1;
  for (const { name, value } of fields) {
    const assignment = `${name} = ${JSON.stringify(value)}`;
    const index = lines.findIndex(
      (line, i) =>
        i > start && i < end && Object.hasOwn(parse(line) ?? {}, name),
    );
    if (index === -1) {
      lines.splice(insertAt++, 0, assignment);
      end++;
    } else lines[index] = assignment;
    table[name] = value;
  }
  return "changed";
}

/**
 * Apply `edits` to TOML `original`. Returns the new text and one outcome per
 * edit, or `ok: false` when the original does not parse or the edited text
 * would not equal the original plus exactly the intended values.
 */
export function editTomlTables(
  original: string,
  edits: TomlTableEdit[],
): TomlTableEditResult {
  const expected = parse(original);
  if (!expected) return { ok: false, reason: "not valid TOML" };
  const eol = original.includes("\r\n") ? "\r\n" : "\n";
  const lines = original.split(/\r?\n/);
  if (lines.at(-1) === "") lines.pop();

  const outcomes = edits.map((edit) => applyEdit(lines, expected, edit));
  if (!outcomes.includes("changed"))
    return { ok: true, text: original, outcomes };
  const text = `${lines.join(eol)}${eol}`;
  return isDeepStrictEqual(parse(text), expected)
    ? { ok: true, text, outcomes }
    : { ok: false, reason: "edit would not round-trip" };
}
