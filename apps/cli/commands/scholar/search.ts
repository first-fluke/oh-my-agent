import { type Hit, searchKnows, searchOpenAlex, searchS2 } from "./api.js";
import { titleToTitleSimilarity } from "./similarity.js";

export interface SearchResult {
  query: string;
  primary: "knows.academy";
  fallback: "openalex" | "semanticscholar" | null;
  results: Hit[];
}

// Two sources often return the same paper; the earlier one stays. Only the same
// title counts: a lower threshold would also drop "Part II" of a two-part paper.
function withoutRepeats(hits: Hit[]): Hit[] {
  return hits.filter(
    (hit, index) =>
      !hits
        .slice(0, index)
        .some(
          (seen) =>
            seen.source !== hit.source &&
            titleToTitleSimilarity(seen.title ?? "", hit.title ?? "") === 1,
        ),
  );
}

export async function runSearch({
  query,
  max = 10,
  yearMin,
  alwaysFallback = false,
}: {
  query: string;
  max?: number;
  yearMin?: number;
  alwaysFallback?: boolean;
}): Promise<SearchResult> {
  // knows.academy holds only recent papers, so its hits never replace a search
  // of OpenAlex.
  const [knowsHits, oaHits] = await Promise.all([
    searchKnows(query, max),
    searchOpenAlex(query, { yearMin, maxResults: max }),
  ]);
  // Semantic Scholar (TL;DR and citation counts) only when OpenAlex came up
  // empty or the caller asked for every source.
  const s2Hits =
    oaHits.length === 0 || alwaysFallback
      ? await searchS2(query, { yearMin, maxResults: max })
      : [];
  return {
    query,
    primary: "knows.academy",
    fallback:
      oaHits.length > 0
        ? "openalex"
        : s2Hits.length > 0
          ? "semanticscholar"
          : null,
    results: withoutRepeats([...knowsHits, ...oaHits, ...s2Hits]),
  };
}
