/**
 * Surgical edits to `[<prefix>."<key>"]` tables in a TOML file another tool
 * owns (Codex `config.toml`, Grok `trusted_folders.toml`, …).
 *
 * Those files are large, hand- or host-edited, and carry comments and layout
 * a parse → stringify round trip would destroy. So only the lines of the
 * affected tables change: `editTomlTables` sets fields of a table, and
 * `editTomlTable` adds, replaces or takes out a whole table with its
 * sub-tables. The result is then parsed again and compared with the original
 * document plus exactly the intended values; any difference (a table spelled
 * as a dotted key or inline table, a value over several lines, …) rejects the
 * edit and the caller leaves the file untouched.
 */

import { isDeepStrictEqual } from "node:util";
import { parse as parseToml, stringify as stringifyToml } from "smol-toml";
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

export interface TomlTableChange {
  /** Path of the table, e.g. `["mcp_servers", "chrome-devtools"]`. */
  path: string[];
  /**
   * The fields the table must have: added when the table is absent, otherwise
   * the table and its sub-tables are replaced. Left out to take them out.
   */
  table?: Record<string, unknown>;
  /** Set this one field and leave the other lines of the table as they are. */
  field?: { name: string; value: string | number | boolean };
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

const isComment = (line: string): boolean => line.trimStart().startsWith("#");

/** A line of a table's own: a field or a header, not a comment or an empty line. */
const isContent = (line: string): boolean =>
  line.trim() !== "" && !isComment(line);

/** Lines of `text` without the line break that ends the last one. */
function splitLines(text: string): string[] {
  const lines = text.split(/\r?\n/);
  if (lines.at(-1) === "") lines.pop();
  return lines;
}

function nodeAt(root: Table, path: string[]): unknown {
  let node: unknown = root;
  for (const segment of path) node = isRecord(node) ? node[segment] : undefined;
  return node;
}

function tableAt(root: Table, path: string[]): Table | undefined {
  const node = nodeAt(root, path);
  return isRecord(node) ? node : undefined;
}

/** The table at `path`, made with the parser's prototype when it is missing. */
function tableFor(root: Table, path: string[]): Table {
  let table = root;
  for (const segment of path) {
    if (!isRecord(table[segment]))
      table[segment] = Object.create(Object.getPrototypeOf(root));
    table = table[segment] as Table;
  }
  return table;
}

const headerOf = (path: string[]): string =>
  `[${path.map((segment) => JSON.stringify(segment)).join(".")}]`;

/** Index of the line that opens `header`, in whatever spelling. */
function headerIndex(lines: string[], header: string): number {
  const wanted = JSON.stringify(parse(header));
  return lines.findIndex(
    (line) => isHeader(line) && JSON.stringify(parse(line)) === wanted,
  );
}

/** Index of the first table header after `from`, or the number of lines. */
function headerAfter(lines: string[], from: number): number {
  const next = lines.findIndex((line, i) => i > from && isHeader(line));
  return next === -1 ? lines.length : next;
}

/** Where the comment block right above a header begins. */
function commentStart(lines: string[], header: number): number {
  let start = header;
  while (start > 0 && isComment(lines[start - 1] ?? "")) start--;
  return start;
}

/**
 * Where the lines of the table at `path` end: after its last field or header
 * and the comments that touch it. Empty lines are not part of it, and neither
 * is a comment that an empty line separates from it.
 */
function tableEnd(lines: string[], path: string[], header: number): number {
  const next = lines.findIndex(
    (line, i) =>
      i > header &&
      isHeader(line) &&
      tableAt(parse(line) ?? {}, path) === undefined,
  );
  const end = next === -1 ? lines.length : commentStart(lines, next);
  let last = end;
  while (last > header && !isContent(lines[last - 1] ?? "")) last--;
  while (last < end && isComment(lines[last] ?? "")) last++;
  return last;
}

/** A copy of `value` in the shape the parser returns: tables without a prototype. */
function asParsed(value: unknown): unknown {
  if (typeof value !== "object" || value === null) return value;
  if (Array.isArray(value)) return value.map(asParsed);
  const prototype = Object.getPrototypeOf(value);
  if (prototype !== Object.prototype && prototype !== null) return value;
  const table = Object.create(Object.getPrototypeOf(parseToml(""))) as Table;
  for (const [key, entry] of Object.entries(value))
    table[key] = asParsed(entry);
  return table;
}

/** The lines of the table at `path` with its sub-tables, as the parser writes them. */
function tableLines(path: string[], table: Table): string[] {
  const nested = path.reduceRight<unknown>(
    (inner, segment) => ({ [segment]: inner }),
    table,
  );
  return splitLines(stringifyToml(nested));
}

/** Add lines at the end, one empty line away from what is there. */
function append(lines: string[], added: string[]): void {
  if (lines.length > 0 && lines.at(-1)?.trim() !== "") lines.push("");
  lines.push(...added);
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
  let start = headerIndex(lines, header);
  if (start === -1) {
    while (lines.at(-1)?.trim() === "") lines.pop();
    if (lines.length > 0) lines.push("");
    start = lines.push(header) - 1;
  }
  let end = headerAfter(lines, start);

  // Tables take the parser's prototype: the comparison below looks at it.
  const table = tableFor(expected, path);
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

/** Apply `change` to the text `lines` and to `expected`, the parsed document. */
function applyChange(
  lines: string[],
  expected: Table,
  change: TomlTableChange,
): TomlEditOutcome {
  const { path, field } = change;
  const header = headerOf(path);
  const index = headerIndex(lines, header);
  const node = nodeAt(expected, path);
  const key = path.at(-1) as string;

  if (field) {
    const { name, value } = field;
    if (isRecord(node) && node[name] === value) return "unchanged";
    const assignment = `${name} = ${JSON.stringify(value)}`;
    if (index === -1) append(lines, [header, assignment]);
    else {
      const end = headerAfter(lines, index);
      const at = lines.findIndex(
        (line, i) =>
          i > index && i < end && Object.hasOwn(parse(line) ?? {}, name),
      );
      if (at === -1) lines.splice(index + 1, 0, assignment);
      else lines[at] = assignment;
    }
    tableFor(expected, path)[name] = value;
    return "changed";
  }

  const parent = tableFor(expected, path.slice(0, -1));
  if (change.table) {
    const wanted = asParsed(change.table);
    if (isRecord(node) && isDeepStrictEqual(node, wanted)) return "unchanged";
    const added = tableLines(path, change.table);
    // The comment above the header stays with the table that is still there.
    if (index === -1) append(lines, added);
    else lines.splice(index, tableEnd(lines, path, index) - index, ...added);
    parent[key] = wanted;
    return "changed";
  }

  if (node === undefined) return "unchanged";
  // Without a header of its own the table stays where it is, and the text
  // below does not match: the caller then writes the file in the old way.
  if (index !== -1) {
    let start = commentStart(lines, index);
    let end = tableEnd(lines, path, index);
    // The empty lines that separated the table from what follows go with it,
    // and those above it when nothing follows.
    while (end < lines.length && lines[end]?.trim() === "") end++;
    if (end === lines.length)
      while (start > 0 && lines[start - 1]?.trim() === "") start--;
    lines.splice(start, end - start);
  }
  delete parent[key];
  // Ancestors that are empty now and have no header of their own go too.
  const ancestors = path.slice(0, -1);
  for (const name of [...ancestors].reverse()) {
    const table = tableAt(expected, ancestors);
    if (
      !table ||
      Object.keys(table).length > 0 ||
      headerIndex(lines, headerOf(ancestors)) !== -1
    )
      break;
    delete tableFor(expected, ancestors.slice(0, -1))[name];
    ancestors.pop();
  }
  return "changed";
}

/** The edited text, when it parses to exactly `expected`; else the original. */
function finish(
  original: string,
  lines: string[],
  expected: Table,
  outcomes: TomlEditOutcome[],
): TomlTableEditResult {
  if (!outcomes.includes("changed"))
    return { ok: true, text: original, outcomes };
  const eol = original.includes("\r\n") ? "\r\n" : "\n";
  const text = `${lines.join(eol)}${eol}`;
  return isDeepStrictEqual(parse(text), expected)
    ? { ok: true, text, outcomes }
    : { ok: false, reason: "edit would not round-trip" };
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
  const lines = splitLines(original);
  const outcomes = edits.map((edit) => applyEdit(lines, expected, edit));
  return finish(original, lines, expected, outcomes);
}

/**
 * Add, replace or take out the table at `change.path` with its sub-tables, or
 * set one field in it. Everything outside of those lines stays as it is.
 */
export function editTomlTable(
  original: string,
  change: TomlTableChange,
): TomlTableEditResult {
  const expected = parse(original);
  if (!expected) return { ok: false, reason: "not valid TOML" };
  if (change.path.length === 0) return { ok: false, reason: "no table named" };
  const lines = splitLines(original);
  const outcomes = [applyChange(lines, expected, change)];
  return finish(original, lines, expected, outcomes);
}
