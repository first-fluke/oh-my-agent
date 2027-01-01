// HTTP clients for knows.academy, OpenAlex, Semantic Scholar (with abstract
// reconstruction), and the DOI registries.

const KNOWS_BASE = "https://knows.academy";
const OPENALEX_BASE = "https://api.openalex.org";
const S2_BASE = "https://api.semanticscholar.org/graph/v1";
const DOI_BASE = "https://doi.org";
const TIMEOUT_MS = 30_000;
const S2_RETRY_DELAY_MS = 1_200;

export interface KnowsHit {
  source: "knows.academy";
  id: string;
  title: string | null;
  year: number | null;
  venue: string | null;
  summary: string | null;
  lint_passed: boolean | null;
  has_sidecar: true;
}

export interface OpenAlexHit {
  source: "openalex";
  id: string | null;
  doi: string | null;
  title: string | null;
  year: number | null;
  venue: string | null;
  authors: string[];
  abstract: string;
  oa_url: string | null;
  cited_by_count: number | null;
  has_sidecar: false;
}

export interface S2Hit {
  source: "semanticscholar";
  id: string | null;
  doi: string | null;
  arxiv: string | null;
  title: string | null;
  year: number | null;
  venue: string | null;
  authors: string[];
  abstract: string;
  tldr: string | null;
  oa_url: string | null;
  cited_by_count: number | null;
  influential_citation_count: number | null;
  has_sidecar: false;
}

export type Hit = KnowsHit | OpenAlexHit | S2Hit;

// OpenAlex only accepts the key as an `api_key` query param, so it must travel
// in the URL — but it must never surface in error messages or logs.
export function redactUrl(url: string): string {
  return url.replace(/([?&]api_key=)[^&]*/gi, "$1***");
}

async function getJson(
  url: string,
  extraHeaders: Record<string, string> = {},
): Promise<unknown> {
  const ctrl = new AbortController();
  const t = setTimeout(() => ctrl.abort(), TIMEOUT_MS);
  try {
    const res = await fetch(url, {
      headers: {
        "User-Agent": "oma-scholar/0.1",
        Accept: "application/json",
        ...extraHeaders,
      },
      signal: ctrl.signal,
    });
    if (!res.ok) {
      throw new Error(`HTTP ${res.status} ${res.statusText}`);
    }
    return await res.json();
  } catch (err) {
    if ((err as Error).name === "AbortError") {
      throw new Error(
        `request timed out after ${TIMEOUT_MS}ms: ${redactUrl(url)}`,
      );
    }
    throw err;
  } finally {
    clearTimeout(t);
  }
}

export function reconstructAbstract(
  inv: Record<string, number[]> | null | undefined,
): string {
  if (!inv) return "";
  const pos = new Map<number, string>();
  for (const [word, idxs] of Object.entries(inv)) {
    for (const i of idxs) pos.set(i, word);
  }
  return [...pos.entries()]
    .sort(([a], [b]) => a - b)
    .map(([, w]) => w)
    .join(" ");
}

function openalexAuthQuery(): URLSearchParams {
  const p = new URLSearchParams();
  if (process.env.OPENALEX_API_KEY)
    p.set("api_key", process.env.OPENALEX_API_KEY);
  return p;
}

export async function searchKnows(
  query: string,
  maxResults = 20,
): Promise<KnowsHit[]> {
  try {
    const url = `${KNOWS_BASE}/api/proxy/search?q=${encodeURIComponent(query)}`;
    const d = (await getJson(url)) as {
      results?: Array<Record<string, unknown>>;
    };
    return (d.results ?? []).slice(0, maxResults).map((r) => ({
      source: "knows.academy" as const,
      id: String(r.record_id ?? ""),
      title: (r.title as string | null) ?? null,
      year: (r.year as number | null) ?? null,
      venue: (r.venue as string | null) ?? null,
      summary: (r.summary as string | null) ?? null,
      lint_passed: (r.lint_passed as boolean | null) ?? null,
      has_sidecar: true,
    }));
  } catch (err) {
    process.stderr.write(
      `knows.academy search failed: ${(err as Error).message}\n`,
    );
    return [];
  }
}

export async function searchOpenAlex(
  query: string,
  options: { yearMin?: number; maxResults?: number } = {},
): Promise<OpenAlexHit[]> {
  const params = openalexAuthQuery();
  params.set("search", query);
  params.set("per_page", String(options.maxResults ?? 20));
  if (options.yearMin !== undefined) {
    params.set("filter", `from_publication_date:${options.yearMin}-01-01`);
  }
  try {
    const d = (await getJson(`${OPENALEX_BASE}/works?${params}`)) as {
      results?: Array<Record<string, unknown>>;
    };
    return (d.results ?? []).map((r) => normalizeOpenAlexWork(r));
  } catch (err) {
    process.stderr.write(`openalex error: ${(err as Error).message}\n`);
    return [];
  }
}

function normalizeOpenAlexWork(r: Record<string, unknown>): OpenAlexHit {
  const primaryLocation = (r.primary_location as Record<string, unknown>) ?? {};
  const source = (primaryLocation.source as Record<string, unknown>) ?? {};
  const oa = (r.open_access as Record<string, unknown>) ?? {};
  const authorships = (r.authorships as Array<Record<string, unknown>>) ?? [];
  return {
    source: "openalex",
    id: (r.id as string | null) ?? null,
    doi: (r.doi as string | null) ?? null,
    title: (r.title as string | null) ?? null,
    year: (r.publication_year as number | null) ?? null,
    venue: (source.display_name as string | null) ?? null,
    authors: authorships
      .map((a) => (a.author as Record<string, unknown> | null)?.display_name)
      .filter((x): x is string => typeof x === "string"),
    abstract: reconstructAbstract(
      r.abstract_inverted_index as Record<string, number[]> | null,
    ),
    oa_url: (oa.oa_url as string | null) ?? null,
    cited_by_count: (r.cited_by_count as number | null) ?? null,
    has_sidecar: false,
  };
}

export async function fetchKnowsSidecar(
  recordId: string,
  section?: string,
): Promise<unknown> {
  const enc = encodeURIComponent(recordId);
  const url = section
    ? `${KNOWS_BASE}/api/proxy/partial?record_id=${enc}&section=${encodeURIComponent(section)}`
    : `${KNOWS_BASE}/api/proxy/sidecars/${enc}`;
  return getJson(url);
}

// Semantic Scholar authenticates via the x-api-key header (S2_API_KEY).
// Anonymous use shares a global pool and 429s under load, so retry once.
function s2Headers(): Record<string, string> {
  return process.env.S2_API_KEY ? { "x-api-key": process.env.S2_API_KEY } : {};
}

async function s2GetJson(url: string): Promise<unknown> {
  try {
    return await getJson(url, s2Headers());
  } catch (err) {
    if (!/HTTP 429/.test((err as Error).message)) throw err;
    await new Promise((r) => setTimeout(r, S2_RETRY_DELAY_MS));
    return getJson(url, s2Headers());
  }
}

// Maps an identifier to a Semantic Scholar paper path, or null when the id
// belongs to another source (knows record, OpenAlex W-id, bare DOI).
export function s2IdToPath(identifier: string): string | null {
  if (/^arxiv:/i.test(identifier)) {
    return `arXiv:${identifier.slice(identifier.indexOf(":") + 1)}`;
  }
  if (/^corpusid:/i.test(identifier)) {
    return `CorpusId:${identifier.slice(identifier.indexOf(":") + 1)}`;
  }
  if (/^[0-9a-f]{40}$/.test(identifier)) return identifier; // S2 paperId
  return null;
}

const S2_FIELDS =
  "title,year,venue,authors,abstract,tldr,citationCount,influentialCitationCount,externalIds,openAccessPdf";

export function normalizeS2Paper(r: Record<string, unknown>): S2Hit {
  const ext = (r.externalIds as Record<string, unknown>) ?? {};
  const tldr = (r.tldr as Record<string, unknown> | null) ?? null;
  const oa = (r.openAccessPdf as Record<string, unknown> | null) ?? null;
  const authors = (r.authors as Array<Record<string, unknown>>) ?? [];
  return {
    source: "semanticscholar",
    id: (r.paperId as string | null) ?? null,
    doi: (ext.DOI as string | null) ?? null,
    arxiv: (ext.ArXiv as string | null) ?? null,
    title: (r.title as string | null) ?? null,
    year: (r.year as number | null) ?? null,
    venue: (r.venue as string | null) ?? null,
    authors: authors
      .map((a) => a.name)
      .filter((x): x is string => typeof x === "string"),
    abstract: (r.abstract as string | null) ?? "",
    tldr: (tldr?.text as string | null) ?? null,
    oa_url: (oa?.url as string | null) || null,
    cited_by_count: (r.citationCount as number | null) ?? null,
    influential_citation_count:
      (r.influentialCitationCount as number | null) ?? null,
    has_sidecar: false,
  };
}

export async function searchS2(
  query: string,
  options: { yearMin?: number; maxResults?: number } = {},
): Promise<S2Hit[]> {
  const params = new URLSearchParams();
  params.set("query", query);
  params.set("limit", String(options.maxResults ?? 20));
  params.set("fields", S2_FIELDS);
  if (options.yearMin !== undefined) params.set("year", `${options.yearMin}-`);
  try {
    const d = (await s2GetJson(`${S2_BASE}/paper/search?${params}`)) as {
      data?: Array<Record<string, unknown>>;
    };
    return (d.data ?? []).map((r) => normalizeS2Paper(r));
  } catch (err) {
    process.stderr.write(`semanticscholar error: ${(err as Error).message}\n`);
    return [];
  }
}

export async function fetchS2Paper(identifier: string): Promise<S2Hit> {
  const path = s2IdToPath(identifier) ?? identifier;
  const url = `${S2_BASE}/paper/${encodeURIComponent(path)}?fields=${S2_FIELDS}`;
  return normalizeS2Paper((await s2GetJson(url)) as Record<string, unknown>);
}

export async function fetchOpenAlexWork(
  identifier: string,
): Promise<OpenAlexHit> {
  const params = openalexAuthQuery();
  let url: string;
  if (identifier.startsWith("https://doi.org/") || /^10\./.test(identifier)) {
    const doi = identifier.replace(/^https:\/\/doi\.org\//, "");
    url = `${OPENALEX_BASE}/works/doi:${doi}`;
  } else if (identifier.startsWith("https://openalex.org/")) {
    url = identifier;
  } else {
    url = `${OPENALEX_BASE}/works/${identifier}`;
  }
  const qs = params.toString();
  if (qs) url += (url.includes("?") ? "&" : "?") + qs;
  return normalizeOpenAlexWork((await getJson(url)) as Record<string, unknown>);
}

/** The citation record the DOI's registry holds, as CSL JSON. */
export async function fetchDoiRecord(
  doi: string,
): Promise<Record<string, unknown>> {
  const url = `${DOI_BASE}/${encodeURIComponent(doi).replaceAll("%2F", "/")}`;
  return (await getJson(url, {
    Accept: "application/vnd.citationstyles.csl+json",
  })) as Record<string, unknown>;
}
