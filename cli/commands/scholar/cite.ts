// Reference entries built from the record the DOI's registry holds. A field the
// record lacks is left out; nothing is filled in from anywhere else.

import { fetchDoiRecord } from "./api.js";

const CITE_STYLES = ["bibtex", "apa", "ieee"] as const;
type CiteStyle = (typeof CITE_STYLES)[number];

type Kind = "journal" | "conference" | "chapter" | "book" | "other";

interface CslName {
  family?: string;
  given?: string;
  suffix?: string;
  literal?: string;
  name?: string;
  "non-dropping-particle"?: string;
  "dropping-particle"?: string;
}

/** A person, or a name that is printed as it stands (`given` is empty). */
interface Name {
  family: string;
  given: string;
  suffix: string;
}

interface Work {
  kind: Kind;
  title: string;
  authors: Name[];
  editors: Name[];
  year: string;
  container: string;
  volume: string;
  issue: string;
  pages: string;
  articleNumber: string;
  publisher: string;
  isbn: string;
  doi: string;
}

const CJK =
  /[\p{Script=Hangul}\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}]/u;

/** The DOI of `id`: a DOI itself, or the one arXiv registers for each paper. */
function toDoi(id: string): string | null {
  const arxiv = /^arxiv:(.+?)(v\d+)?$/i.exec(id);
  if (arxiv) return `10.48550/arXiv.${arxiv[1]}`;
  const doi = id.replace(/^(doi:|https?:\/\/(dx\.)?doi\.org\/)/i, "");
  return /^10\.\d{4,9}\/\S+$/.test(doi) ? doi : null;
}

const ENTITIES: Record<string, string> = {
  amp: "&",
  lt: "<",
  gt: ">",
  quot: '"',
  apos: "'",
};

/** Registry text may be a list and may carry markup and HTML entities. */
function plain(value: unknown): string {
  const text = Array.isArray(value) ? value[0] : value;
  if (typeof text !== "string" && typeof text !== "number") return "";
  return String(text)
    .replace(/<\/?[a-z][^>]*>/gi, "")
    .replace(/&(#x[0-9a-f]+|#\d+|amp|lt|gt|quot|apos);/gi, (entity, code) => {
      if (code[0] !== "#") return ENTITIES[code.toLowerCase()] ?? entity;
      const point =
        code[1].toLowerCase() === "x"
          ? Number.parseInt(code.slice(2), 16)
          : Number(code.slice(1));
      return point <= 0x10ffff ? String.fromCodePoint(point) : entity;
    })
    .replace(/\s+/g, " ")
    .trim();
}

function toName(raw: CslName): Name {
  const family = plain(
    [raw["dropping-particle"], raw["non-dropping-particle"], raw.family]
      .filter(Boolean)
      .join(" "),
  );
  const given = plain(raw.given);
  // Korean, Chinese and Japanese names are written family first, unshortened.
  if (CJK.test(family))
    return { family: `${family}${given}`, given: "", suffix: "" };
  if (family) return { family, given, suffix: plain(raw.suffix) };
  return {
    family: plain(raw.literal ?? raw.name ?? given),
    given: "",
    suffix: "",
  };
}

function names(value: unknown): Name[] {
  return Array.isArray(value)
    ? (value as CslName[]).map(toName).filter((name) => name.family)
    : [];
}

function kindOf(type: string): Kind {
  if (/^(journal-article|article-journal)$/.test(type)) return "journal";
  if (/^(proceedings-article|paper-conference)$/.test(type))
    return "conference";
  if (/^(book-chapter|chapter|book-section)$/.test(type)) return "chapter";
  if (/^(book|monograph|edited-book|reference-book)$/.test(type)) return "book";
  return "other";
}

function toWork(record: Record<string, unknown>): Work {
  const issued = record.issued as { "date-parts"?: unknown[][] } | undefined;
  return {
    kind: kindOf(plain(record.type)),
    title: plain(record.title),
    authors: names(record.author),
    editors: names(record.editor),
    year: plain(issued?.["date-parts"]?.[0]?.[0]),
    container: plain(record["container-title"]),
    volume: plain(record.volume),
    issue: plain(record.issue),
    pages: plain(record.page),
    articleNumber: plain(record["article-number"]),
    publisher: plain(record.publisher),
    isbn: plain(record.ISBN),
    doi: plain(record.DOI),
  };
}

const pageRange = (pages: string, dash: string) =>
  pages.replace(/\s*[-–—]+\s*/g, dash);

/** `770-778` → `pp. 770–778`, `12` → `p. 12` */
const pageLabel = (pages: string) =>
  `${/[-–—]/.test(pages) ? "pp." : "p."} ${pageRange(pages, "–")}`;

const TEX: Record<string, string> = {
  "\\": "\\textbackslash{}",
  "{": "\\textbraceleft{}",
  "}": "\\textbraceright{}",
  "&": "\\&",
  "%": "\\%",
  $: "\\$",
  "#": "\\#",
  _: "\\_",
  "~": "\\textasciitilde{}",
  "^": "\\textasciicircum{}",
};

const tex = (text: string) =>
  text.replace(/[\\{}&%$#_~^]/g, (c) => TEX[c] ?? c);

/**
 * A title for BibTeX: LaTeX math stays math, and words such as `BERT` are
 * braced so that a style cannot lower their capitals.
 */
function texTitle(title: string): string {
  return title
    .split(/(\$[^$]*[\\^_][^$]*\$)/)
    .map((part, index) =>
      index % 2
        ? part
        : tex(part).replace(
            /(?<![\p{L}\p{N}\\])\p{L}[\p{L}\p{N}]*\p{Lu}[\p{L}\p{N}]*/gu,
            "{$&}",
          ),
    )
    .join("");
}

const texNames = (list: Name[]) =>
  list
    .map(({ family, given, suffix }) =>
      given
        ? [family, suffix, given].filter(Boolean).map(tex).join(", ")
        : `{${tex(family)}}`,
    )
    .join(" and ");

const keyPart = (text: string) =>
  text
    .normalize("NFKD")
    .replace(/[^a-z0-9]/gi, "")
    .toLowerCase();

function citeKey({ authors, editors, year, title }: Work): string {
  const family = (authors[0] ?? editors[0])?.family ?? "";
  const word = title
    .split(/\s+/)
    .map(keyPart)
    .find(
      (part) => part && !/^(a|an|the|on|of|in|for|and|to|with)$/.test(part),
    );
  return `${keyPart(family) || "ref"}${year}${word ?? ""}`;
}

function formatBibtex(work: Work): string {
  const { kind, doi } = work;
  const type = {
    journal: "article",
    conference: "inproceedings",
    chapter: "incollection",
    book: "book",
    other: "misc",
  }[kind];
  const arxiv = /^10\.48550\/arxiv\.(.+)$/i.exec(doi)?.[1];
  const inBook = kind === "conference" || kind === "chapter";
  const fields: [string, string][] = [
    ["title", texTitle(work.title)],
    ["author", texNames(work.authors)],
    ["editor", texNames(work.editors)],
    ["journal", kind === "journal" ? tex(work.container) : ""],
    ["booktitle", inBook ? tex(work.container) : ""],
    ["year", work.year],
    ["volume", tex(work.volume)],
    ["number", tex(work.issue)],
    ["pages", tex(pageRange(work.pages || work.articleNumber, "--"))],
    ["publisher", kind === "journal" ? "" : tex(work.publisher)],
    ["isbn", kind === "book" ? tex(work.isbn) : ""],
    ["eprint", arxiv ?? ""],
    ["archivePrefix", arxiv ? "arXiv" : ""],
    ["doi", doi],
  ];
  const present = fields.filter(([, value]) => value);
  const width = Math.max(...present.map(([field]) => field.length));
  const lines = present.map(
    ([field, value]) => `  ${field.padEnd(width)} = {${value}}`,
  );
  return `@${type}{${citeKey(work)},\n${lines.join(",\n")}\n}`;
}

/** `Hong-Jik` → `H.-J.`, `J.K.` → `J. K.` */
const initials = (given: string) =>
  given
    .replace(/\./g, ". ")
    .replace(/\. -/g, ".-")
    .split(/\s+/)
    .filter(Boolean)
    .map((part) =>
      part
        .split("-")
        .filter(Boolean)
        .map((piece) => `${[...piece][0]}.`)
        .join("-"),
    )
    .join(" ");

/** `text` as a sentence: with a full stop unless it already ends in one. */
const sentence = (text: string) => (/[.?!]$/.test(text) ? text : `${text}.`);

function apaNames(list: Name[]): string {
  const all = list.map(({ family, given, suffix }) =>
    [family, given && initials(given), suffix].filter(Boolean).join(", "),
  );
  if (all.length < 2) return all[0] ?? "";
  if (all.length > 20)
    return `${all.slice(0, 19).join(", ")}, . . . ${all.at(-1)}`;
  return `${all.slice(0, -1).join(", ")}, & ${all.at(-1)}`;
}

function formatApa(work: Work): string {
  const { kind, title, authors, editors, container, publisher, doi } = work;
  const year = `(${work.year || "n.d."}).`;
  const by =
    apaNames(authors) ||
    (editors.length
      ? `${apaNames(editors)} (${editors.length > 1 ? "Eds." : "Ed."})`
      : "");
  const head = by
    ? `${sentence(by)} ${year} ${sentence(title)}`
    : `${sentence(title)} ${year}`;
  const pages = pageRange(work.pages, "–");
  let source = "";
  if (kind === "journal") {
    const number = `${work.volume}${work.issue ? `(${work.issue})` : ""}`;
    source = [
      container,
      number,
      pages || (work.articleNumber && `Article ${work.articleNumber}`),
    ]
      .filter(Boolean)
      .join(", ");
  } else if (kind === "conference" || kind === "chapter") {
    const where = container && `In ${container}`;
    source = [
      pages ? `${where} (${pageLabel(work.pages)})`.trim() : where,
      publisher,
    ]
      .filter(Boolean)
      .map(sentence)
      .join(" ");
  } else {
    source = publisher;
  }
  return [head, source && sentence(source), `https://doi.org/${doi}`]
    .filter(Boolean)
    .join(" ");
}

function ieeeNames(list: Name[]): string {
  const all = list.map(({ family, given, suffix }) =>
    [given && initials(given), family, suffix].filter(Boolean).join(" "),
  );
  if (all.length > 6) return `${all[0]} et al.`;
  if (all.length < 3) return all.join(" and ");
  return `${all.slice(0, -1).join(", ")}, and ${all.at(-1)}`;
}

function formatIeee(work: Work): string {
  const { kind, authors, editors, container, publisher, year, doi } = work;
  const by =
    ieeeNames(authors) ||
    (editors.length
      ? `${ieeeNames(editors)}, ${editors.length > 1 ? "Eds." : "Ed."}`
      : "");
  const title = work.title.replace(/\.$/, "");
  const pages = work.pages
    ? pageLabel(work.pages)
    : work.articleNumber && `Art. no. ${work.articleNumber}`;
  const doiPart = `doi: ${doi}`;
  if (kind === "book") {
    const rest = [publisher, year, doiPart].filter(Boolean).join(", ");
    return `${[by, sentence(title)].filter(Boolean).join(", ")} ${rest}.`;
  }
  const quoted = `"${title}${/[?!]$/.test(title) ? "" : ","}"`;
  const parts =
    kind === "journal"
      ? [
          container,
          work.volume && `vol. ${work.volume}`,
          work.issue && `no. ${work.issue}`,
          pages,
          year,
        ]
      : kind === "other"
        ? [publisher, year]
        : [container && `in ${container}`, year, pages];
  const rest = [...parts, doiPart].filter(Boolean).join(", ");
  return `${[by, quoted].filter(Boolean).join(", ")} ${rest}.`;
}

export async function runCite({
  id,
  style = "bibtex",
}: {
  id: string;
  style?: string;
}): Promise<string> {
  if (!(CITE_STYLES as readonly string[]).includes(style)) {
    throw new Error(
      `invalid --style '${style}'. allowed: ${CITE_STYLES.join(", ")}`,
    );
  }
  const doi = toDoi(id);
  if (!doi) {
    throw new Error(
      `cite takes a DOI or arXiv:<id>, not '${id}'. 'oma scholar get' shows the DOI of a record.`,
    );
  }
  let work: Work;
  try {
    work = toWork(await fetchDoiRecord(doi));
  } catch (err) {
    throw new Error(
      `no citation record for ${doi} at doi.org: ${(err as Error).message}`,
    );
  }
  if (!work.title) throw new Error(`the record for ${doi} has no title`);
  work.doi ||= doi;
  const styles = {
    bibtex: formatBibtex,
    apa: formatApa,
    ieee: formatIeee,
  };
  return styles[style as CiteStyle](work);
}
